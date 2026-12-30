//! Wall-clock watchdog that forcibly aborts the process after a deadline.
//!
//! The existing `stomach::check_timeout()` is a cooperative mechanism — it only
//! fires when the digestion loop polls it. That leaves tight native loops
//! (Marpa precompute / parse, libxml2 post-processing, FFI calls into libxslt,
//! ...) completely unguarded: a 60-second timeout can easily turn into 10
//! minutes if control never returns to the digestion loop.
//!
//! This module provides a main-level `Watchdog` that spawns a dedicated thread
//! at construction, wakes after the specified number of seconds, and — if the
//! watchdog has not yet been cancelled — prints a message and exits the process
//! ([`EXIT_TIMEOUT`]). The process dies within `timeout + poll_interval`,
//! regardless of what the main thread is doing, plus the time one-time setup
//! spent [`off_the_clock`] (the format build): only its own bound ends that setup.
//! `--timeout 0` arms no time guard: no deadline, and no bound on the setup (a non-zero `--max-memory` still starts
//! the watchdog thread for its memory guard).
//!
//! # Design notes
//!
//! - Uses `Arc<AtomicBool>` for cancellation. Polling every 100 ms keeps the cancellation latency
//!   low without burning CPU.
//! - `Drop` on the `Watchdog` handle cancels the watchdog thread, so RAII usage (`let _wd =
//!   Watchdog::new(secs)`) is sufficient.
//! - We exit ([`exit_now`]) rather than `panic!` because panic may unwind or be caught by a
//!   surrounding `catch_unwind`, which would defeat the safety guarantee.
//! - The existing cooperative `stomach::check_timeout()` path is retained: on most conversions it
//!   fires before the hard abort, giving callers a nice `Err(Fatal)` with proper error propagation.
//!   The watchdog is a safety net for the pathological cases where cooperative polling doesn't
//!   happen. While it runs it also keeps the coarse clock that check reads ([`coarse_now_ns`]).
//!
//! # Resource limits
//!
//! [`Watchdog::with_limits`] guards
//! **both** a wall-clock deadline and a
//! resident-memory ceiling — the two defenses any executable that converts
//! arbitrary input needs. It is the shared guard reused by both
//! `cortex_worker` (in-process, one paper per process) and the
//! `latexml_oxide --server` LSP (run inside each forked body child, which
//! self-terminates on breach so the parent reaps it via pipe EOF). The exit
//! codes are distinct so a supervising parent can tell them apart:
//! `124` = wall-clock timeout, `137` = memory ceiling.
//!
//! # Portability
//!
//! The wall-clock guard is portable (`std::thread` + `Instant`).
//!
//! **Portable:** [`total_memory_bytes`] and [`available_disk_bytes`] answer on
//! Linux, macOS and Windows — `sysconf(_SC_PHYS_PAGES)`/`statvfs` are POSIX, and
//! Windows uses `GlobalMemoryStatusEx`/`GetDiskFreeSpaceExW`. They back the
//! machine-derived default ceiling ([`default_ceiling_mib`]) and the
//! spill-headroom check, so those behave identically on every supported OS.
//!
//! **Enforcement, also portable:** [`process_rss_kb`] — the half that actually
//! checks live usage against the ceiling — answers on all three: Linux samples
//! `/proc/self/status`, macOS asks libproc (`proc_pidinfo`), and Windows uses
//! `GetProcessMemoryInfo`. So the memory ceiling is both computed *and* checked
//! on every supported OS; other targets fall back to `None` (time guard only).

use std::{
  cell::{Cell, RefCell},
  sync::{
    Arc,
    atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering},
  },
  thread,
  time::{Duration, Instant},
};

/// Current resident set size of this process in KiB, or `None` if it can't be
/// determined. Linux reads `VmRSS` from `/proc/self/status`; macOS asks
/// libproc (`proc_pidinfo`/`PROC_PIDTASKINFO`) — without it the whole
/// `--max-memory` ceiling silently did not exist on macOS, and the
/// `115_streaming_cli` Fatal-contract guard caught exactly that on macOS CI
/// (an over-budget run exited 0). Cheap enough to poll a few times a second.
#[cfg(target_os = "linux")]
pub fn process_rss_kb() -> Option<u64> {
  let status = std::fs::read_to_string("/proc/self/status").ok()?;
  for line in status.lines() {
    if let Some(rest) = line.strip_prefix("VmRSS:") {
      return rest.split_whitespace().next()?.parse::<u64>().ok();
    }
  }
  None
}

/// macOS: libproc task info; `pti_resident_size` is in BYTES.
#[cfg(target_os = "macos")]
pub fn process_rss_kb() -> Option<u64> {
  let mut info: libc::proc_taskinfo = unsafe { std::mem::zeroed() };
  let size = size_of::<libc::proc_taskinfo>() as libc::c_int;
  // SAFETY: proc_pidinfo fills at most `size` bytes of the zeroed struct we
  // own; a short or negative return is handled below.
  let got = unsafe {
    libc::proc_pidinfo(
      std::process::id() as libc::c_int,
      libc::PROC_PIDTASKINFO,
      0,
      (&raw mut info).cast::<libc::c_void>(),
      size,
    )
  };
  (got == size).then(|| info.pti_resident_size / 1024)
}

/// Windows: `GetProcessMemoryInfo`'s `WorkingSetSize` is this process's resident
/// set — the RSS analog the cooperative ceiling needs. Without it the whole
/// `--max-memory` ceiling silently did not exist on Windows (exactly as it did
/// not on macOS before the libproc arm), and the `115_streaming_cli`
/// Fatal-contract guard caught it: an over-budget run exited 0. `windows-sys` is
/// already linked, and the `K32`-prefixed forwarder lives in kernel32, so this
/// adds no new DLL import to the self-contained release binary.
#[cfg(windows)]
pub fn process_rss_kb() -> Option<u64> {
  use windows_sys::Win32::System::{
    ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
    Threading::GetCurrentProcess,
  };
  let mut counters: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
  counters.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
  // SAFETY: `counters` is a correctly sized, zeroed struct with `cb` set, as the
  // API requires; `GetCurrentProcess` returns a pseudo-handle needing no close.
  if unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) } != 0 {
    return Some(counters.WorkingSetSize as u64 / 1024);
  }
  None
}

/// Other platforms: unknown — the cooperative memory ceiling stays inactive.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn process_rss_kb() -> Option<u64> { None }

/// Kernel-tracked PEAK resident set of this process in KiB (`VmHWM`), or `None`
/// if it can't be determined. Unlike [`process_rss_kb`]'s point-in-time sample,
/// this is the true high-water mark over the whole process lifetime — no
/// sampling cadence can miss a spike — which makes it the honest basis for the
/// end-of-run "this document needed N" report ([`peak_memory_report`]).
#[cfg(target_os = "linux")]
pub fn process_peak_rss_kb() -> Option<u64> {
  let status = std::fs::read_to_string("/proc/self/status").ok()?;
  for line in status.lines() {
    if let Some(rest) = line.strip_prefix("VmHWM:") {
      return rest.split_whitespace().next()?.parse::<u64>().ok();
    }
  }
  None
}

/// macOS: `getrusage(RUSAGE_SELF)`; `ru_maxrss` is in BYTES on Darwin.
#[cfg(target_os = "macos")]
pub fn process_peak_rss_kb() -> Option<u64> {
  rusage(libc::RUSAGE_SELF).map(|usage| usage.ru_maxrss as u64 / 1024)
}

/// `getrusage(who)`, `None` when it fails. The one call site of `getrusage(2)`, which neither `std` nor `rustix`
/// wraps (issue #937).
#[cfg(unix)]
fn rusage(who: libc::c_int) -> Option<libc::rusage> {
  // SAFETY: a zeroed `rusage` is a valid value; getrusage writes only into the struct we own, read after success.
  unsafe {
    let mut usage: libc::rusage = std::mem::zeroed();
    (libc::getrusage(who, &mut usage) == 0).then_some(usage)
  }
}

/// The user and system CPU time of this process's waited-for children (`RUSAGE_CHILDREN`), in microseconds;
/// `(0, 0)` when it cannot be read.
#[cfg(unix)]
pub fn children_cpu_time_us() -> (u64, u64) {
  rusage(libc::RUSAGE_CHILDREN).map_or((0, 0), |ru| {
    let user = (ru.ru_utime.tv_sec as u64) * 1_000_000 + (ru.ru_utime.tv_usec as u64);
    let sys = (ru.ru_stime.tv_sec as u64) * 1_000_000 + (ru.ru_stime.tv_usec as u64);
    (user, sys)
  })
}

/// Other platforms: no children's CPU time.
#[cfg(not(unix))]
pub fn children_cpu_time_us() -> (u64, u64) { (0, 0) }

/// Windows: `PeakWorkingSetSize` from the same `GetProcessMemoryInfo` call that
/// backs [`process_rss_kb`].
#[cfg(windows)]
pub fn process_peak_rss_kb() -> Option<u64> {
  use windows_sys::Win32::System::{
    ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
    Threading::GetCurrentProcess,
  };
  let mut counters: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
  counters.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
  // SAFETY: `counters` is a correctly sized, zeroed struct with `cb` set, as the
  // API requires; `GetCurrentProcess` returns a pseudo-handle needing no close.
  if unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) } != 0 {
    return Some(counters.PeakWorkingSetSize as u64 / 1024);
  }
  None
}

/// Other platforms: no peak available — the report line is simply omitted.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn process_peak_rss_kb() -> Option<u64> { None }

/// Latched by the cooperative memory fuse when it raises its
/// `Timeout:MemoryBudget` Fatal (`stomach::check_timeout`), read at end of run
/// by [`peak_memory_report`]. An `AtomicBool` static, not a thread-local: the
/// fuse fires on the conversion thread while the binary's end-of-run reporting
/// runs on the main thread.
static MEMORY_FATAL_SEEN: AtomicBool = AtomicBool::new(false);

/// Record that a memory-budget Fatal fired, so the end-of-run report knows
/// memory was actually the problem.
pub fn note_memory_fatal() { MEMORY_FATAL_SEEN.store(true, Ordering::Relaxed); }

/// Did a memory-budget Fatal fire since the last `reset_memory_fatal`?
pub fn memory_fatal_seen() -> bool { MEMORY_FATAL_SEEN.load(Ordering::Relaxed) }

/// Forget a memory-budget Fatal: the CLI restarts a fused EAGER conversion
/// under `--streaming`, and the end-of-run report must describe the attempt
/// that produced the output.
pub fn reset_memory_fatal() { MEMORY_FATAL_SEEN.store(false, Ordering::Relaxed); }

/// The end-of-run memory report — emitted ONLY when a memory-budget Fatal
/// fired during the run (user directive 2026-08-03: alert when needed, stay
/// quiet on clean runs). `None` otherwise, or when no peak is measurable.
///
/// It reports the kernel-tracked peak and says the document needs MORE — never
/// a specific sufficient figure, because none is knowable from a truncated
/// run: the fuse clamped the peak at 75% of the ceiling, and the streaming
/// spill watermark itself derives from the ceiling, so the true requirement
/// can only be found by rerunning higher. A document's need scales with macro
/// expansion and math density, not source bytes (the 131 MB math-dense
/// witness needs ~23 GB resident just to stream through core), so this
/// measured figure is the only honest lower bound there is.
pub fn peak_memory_report() -> Option<String> {
  if !MEMORY_FATAL_SEEN.load(Ordering::Relaxed) {
    return None;
  }
  let peak_kb = process_peak_rss_kb()?;
  Some(format!(
    "peak memory {} MB was not enough: this document needs a higher --max-memory ceiling \
     (0 disables the limit) and enough free RAM",
    peak_kb / 1024,
  ))
}

/// Total physical RAM on this machine in bytes, or `None` if it cannot be
/// determined.
///
/// Portable by construction: `sysconf(_SC_PHYS_PAGES) * sysconf(_SC_PAGE_SIZE)`
/// is POSIX and answers on both Linux and macOS, and Windows has
/// `GlobalMemoryStatusEx`. No new dependency — `libc` and `windows-sys` are
/// already in the tree.
///
/// Deliberately NOT `/proc/meminfo`: that would repeat the Linux-only mistake
/// this module already carries in [`process_rss_kb`], which returns `None`
/// everywhere else and so silently deactivates the memory ceiling on
/// macOS/Windows.
pub fn total_memory_bytes() -> Option<u64> {
  #[cfg(unix)]
  {
    // SAFETY: `sysconf` is a pure query with no pointer arguments; a negative
    // return means "unavailable", which we map to `None` rather than trusting.
    let pages = unsafe { libc::sysconf(libc::_SC_PHYS_PAGES) };
    // `sysconf(_SC_PAGESIZE)` itself: latexml_core enables rustix's `use-libc-auxv`, so `page_size` reads the libc
    // auxiliary vector and cannot fail (the raw backend would read `/proc/self/auxv` before Linux 6.4 and panic
    // without it).
    let page_size = rustix::param::page_size();
    if pages > 0 {
      return (pages as u64).checked_mul(page_size as u64);
    }
    None
  }
  #[cfg(windows)]
  {
    // `MEMORYSTATUSEX` is what windows-sys calls this, mirroring the Win32
    // header. This arm originally said `GLOBAL_MEMORY_STATUS_EX` — a spelling
    // from a different generation of the bindings — while Cargo.toml pinned
    // `windows-sys = "0.61"`, so it never matched the version it declared and
    // has NEVER compiled. It survived because CI builds Linux and macOS only:
    // the first Windows compile of this file was the 0.7.5-rc4 RELEASE
    // workflow, on a tag, days after the code landed. See task #164.
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: `status` is a correctly sized, zeroed struct with `dwLength` set,
    // exactly as the API requires.
    if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 {
      return Some(status.ullTotalPhys);
    }
    None
  }
  #[cfg(not(any(unix, windows)))]
  {
    None
  }
}

/// The default per-conversion memory ceiling in MiB, derived from the machine
/// **as it is right now**.
///
/// `min(64 GiB, 90 % of AVAILABLE RAM at startup)`, never above the
/// cgroup-capped total, floored at [`MIN_DEFAULT_CEILING_MIB`]. When
/// availability cannot be probed the rule falls back to half of the
/// (cgroup-capped) total, and to [`FALLBACK_CEILING_MIB`] when nothing can be
/// probed at all. One sentence for users: *a conversion may use most of the
/// RAM that is actually free when it starts, never more than 64 GiB.*
///
/// History of the rule (each step measured, none guessed):
/// - flat 6144 MiB — absurd on a 256 GB host, over-generous on a laptop;
/// - 90 % of TOTAL RAM — laptop-hostile: blind to what the session already
///   uses, it let one conversion push a busy 16 GB machine deep into swap;
/// - half of TOTAL RAM — laptop-safe but wasteful the other way: on the 31 GB
///   witness laptop it derives ~15.5 GiB while the machine sits idle with
///   ~28 GB free, and the 131 MB witness (24.2 GB core peak) then dies at a
///   fuse it did not need to meet (user directive 2026-08-01: "we can
///   comfortably use up to 24 GB here");
/// - 90 % of AVAILABLE — self-adjusting: on that idle laptop it derives
///   ~25 GiB, and on the same laptop with a browser session holding 6 GB it
///   derives roughly what the half-of-total rule chose. `MemAvailable` is the
///   kernel's own estimate of what is reclaimable without swapping, so "the
///   session starts swapping long before the guard fires" — the failure that
///   killed the 90 %-of-total rule — cannot recur by construction.
///
/// The **64 GiB cap** is not about this machine but about the *others*: in a
/// parallel fleet the aggregate is `N_processes x ceiling`, so an uncapped
/// fraction-of-RAM rule on a big host would let a busy fleet OOM it. The
/// `cortex_worker` fleet overrides this with its own per-child ceiling anyway;
/// the cap keeps the single-process default from being reckless.
///
/// Startup-derived, deliberately: the figure is resolved once and becomes the
/// run's `--max-memory`, so a neighbours' later allocations cannot move a
/// running conversion's fuse mid-flight.
pub fn default_ceiling_mib() -> u64 {
  derive_ceiling_mib(available_memory_bytes(), effective_memory_bytes())
}

/// The pure arithmetic behind [`default_ceiling_mib`], split out so the rule
/// is unit-testable without controlling the test host's actual memory state.
fn derive_ceiling_mib(available: Option<u64>, effective_total: Option<u64>) -> u64 {
  const MIB: u64 = 1024 * 1024;
  let candidate = match (available, effective_total) {
    // Headroom rule: 90 % of what is free right now, never above what the
    // process may use at all (the cgroup-capped total).
    (Some(avail), Some(total)) => (avail / MIB * 9 / 10).min(total / MIB),
    (Some(avail), None) => avail / MIB * 9 / 10,
    // Availability unknown (exotic platform): the conservative half-of-total
    // rule this default previously shipped.
    (None, Some(total)) => total / MIB / 2,
    (None, None) => return FALLBACK_CEILING_MIB,
  };
  candidate.clamp(MIN_DEFAULT_CEILING_MIB, MAX_DEFAULT_CEILING_MIB)
}

/// RAM available for new allocations right now, in bytes, or `None` when the
/// platform offers no honest answer.
///
/// "Available" here means the OS's own estimate of what a new consumer can
/// take **without pushing the machine into swap** — not merely "free", which
/// undercounts by excluding reclaimable caches:
/// - Linux: `MemAvailable` from `/proc/meminfo`, the kernel's purpose-built
///   estimate (free + reclaimable page cache − watermarks). This is the one
///   legitimate use of `/proc/meminfo` in this module — availability has no
///   `sysconf` spelling — and it degrades safely: `None` on any other Unix,
///   which the ceiling rule answers with the half-of-total fallback.
/// - Windows: `GlobalMemoryStatusEx`'s `ullAvailPhys`, the direct analog.
/// - macOS: `host_statistics64` free + inactive pages — inactive is macOS's
///   reclaimable class, the moral equivalent of Linux's page cache share.
pub fn available_memory_bytes() -> Option<u64> {
  #[cfg(target_os = "linux")]
  {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;
    for line in meminfo.lines() {
      if let Some(rest) = line.strip_prefix("MemAvailable:") {
        let kb = rest.split_whitespace().next()?.parse::<u64>().ok()?;
        return kb.checked_mul(1024);
      }
    }
    None
  }
  #[cfg(target_os = "macos")]
  {
    let mut stats: libc::vm_statistics64 = unsafe { std::mem::zeroed() };
    let mut count = (size_of::<libc::vm_statistics64>() / size_of::<libc::integer_t>())
      as libc::mach_msg_type_number_t;
    // SAFETY: `stats` is a correctly sized, zeroed struct and `count` names
    // its capacity in `integer_t` units, exactly as the API requires;
    // `mach_host_self` returns a send right that need not be deallocated for
    // a one-shot query in a short-lived process. (`mach2`, not libc's deprecated
    // `mach_host_self`: libc points Mach APIs to that crate.)
    let kr = unsafe {
      libc::host_statistics64(
        mach2::mach_init::mach_host_self(),
        libc::HOST_VM_INFO64,
        (&raw mut stats).cast::<libc::integer_t>(),
        &mut count,
      )
    };
    if kr != libc::KERN_SUCCESS {
      return None;
    }
    let page_size = rustix::param::page_size();
    (stats.free_count as u64 + stats.inactive_count as u64).checked_mul(page_size as u64)
  }
  #[cfg(windows)]
  {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: `status` is a correctly sized, zeroed struct with `dwLength`
    // set, exactly as the API requires.
    if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 {
      return Some(status.ullAvailPhys);
    }
    None
  }
  #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
  {
    None
  }
}

/// Memory this PROCESS may actually use: physical RAM, capped by the cgroup
/// limit when one is in force.
///
/// `total_memory_bytes` reports the HOST's RAM (`sysconf(_SC_PHYS_PAGES)`),
/// which is blind to containers — so `docker run -m 4g` on a 258 GB host chose
/// a 64 GiB ceiling and a 48 GiB cooperative fuse, neither of which the process
/// could ever reach. The kernel killed it at 4 GB instead: exit 137, no output,
/// no `Fatal:` line — exactly the failure the graceful guard exists to replace.
/// The cortex fleet is only accidentally safe here, because it pins every child
/// with `--max-rss-mb`; a plain containerized CLI user is not.
fn effective_memory_bytes() -> Option<u64> {
  let physical = total_memory_bytes();
  match (physical, cgroup_limit_bytes()) {
    (Some(p), Some(c)) => Some(p.min(c)),
    (p, None) => p,
    (None, c) => c,
  }
}

/// The cgroup memory limit, v2 then v1, or `None` when unlimited/unreadable.
///
/// Both spell "unlimited" in their own way: v2 writes the literal `max`, v1
/// writes a huge sentinel (`u64::MAX` rounded down to a page multiple), so a
/// value at or above the host's RAM is treated as no limit rather than as a
/// bound worth honouring.
fn cgroup_limit_bytes() -> Option<u64> {
  let v2 = std::fs::read_to_string("/sys/fs/cgroup/memory.max").ok();
  let v1 = || std::fs::read_to_string("/sys/fs/cgroup/memory/memory.limit_in_bytes").ok();
  let raw = v2.or_else(v1)?;
  interpret_cgroup_limit(&raw, total_memory_bytes())
}

/// Decide what a cgroup limit file MEANS. Split out from the file read so the
/// rules are testable without a container: the reachable spellings of
/// "unlimited" are what make this subtle.
fn interpret_cgroup_limit(raw: &str, physical: Option<u64>) -> Option<u64> {
  let text = raw.trim();
  // cgroup v2 spells unlimited literally.
  if text == "max" {
    return None;
  }
  let limit = text.parse::<u64>().ok()?;
  // cgroup v1 spells it as a huge sentinel, and a "limit" at or above the
  // host's RAM bounds nothing — treat both as no limit rather than as a
  // ceiling worth honouring.
  if limit == 0 || physical.is_some_and(|phys| limit >= phys) {
    return None;
  }
  Some(limit)
}

/// Floor for the machine-derived default, so a small container still gets a
/// workable budget rather than a ceiling no conversion can fit under.
pub const MIN_DEFAULT_CEILING_MIB: u64 = 2048;

/// Upper bound on the machine-derived default ceiling (64 GiB in MiB).
pub const MAX_DEFAULT_CEILING_MIB: u64 = 64 * 1024;

/// Ceiling used when the machine's RAM cannot be probed — the historical flat
/// default, kept so an unprobeable platform behaves exactly as before rather
/// than losing its guard entirely.
pub const FALLBACK_CEILING_MIB: u64 = 6144;

/// Free space in bytes on the filesystem holding `path`, or `None` if it cannot
/// be determined. Used to check headroom before spilling intermediates to disk.
pub fn available_disk_bytes(path: &std::path::Path) -> Option<u64> {
  #[cfg(unix)]
  {
    // (a path holding a NUL is an `Err`, as `CString::new` refused it)
    let stat = rustix::fs::statvfs(path).ok()?;
    // `f_bavail` is blocks available to unprivileged users — the honest figure,
    // as `f_bfree` includes the root-reserved slice we cannot use.
    stat.f_bavail.checked_mul(stat.f_frsize)
  }
  #[cfg(windows)]
  {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    let mut free_to_caller: u64 = 0;
    // SAFETY: `wide` is NUL-terminated and outlives the call; the two unused
    // out-parameters are passed as null, which the API permits.
    let ok = unsafe {
      GetDiskFreeSpaceExW(
        wide.as_ptr(),
        &mut free_to_caller,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
      )
    };
    (ok != 0).then_some(free_to_caller)
  }
  #[cfg(not(any(unix, windows)))]
  {
    let _ = path;
    None
  }
}

/// Exit code used when the wall-clock deadline is exceeded (standard `timeout`).
pub const EXIT_TIMEOUT: i32 = 124;
/// Exit code used when the memory ceiling is exceeded (128 + SIGKILL).
pub const EXIT_OOM: i32 = 137;

/// Handle to a watchdog thread. Cancels on drop.
///
/// `Watchdog::new(0)` is a no-op — produces a handle that does nothing. This
/// lets call-sites set a watchdog conditionally without special-casing the
/// "no timeout" branch.
/// Optional hook to run from the watchdog thread immediately before its
/// exit, called with the exit code it is about to take ([`EXIT_TIMEOUT`] or
/// [`EXIT_OOM`]). Used by `cortex_worker --standalone` to write a
/// structured `Status:conversion:3` placeholder to `--output` so the
/// exit produces a usable failure artifact instead of a missing
/// file, and by a `cortex_worker` harness child to record the cause of its
/// exit for the harness. Set once at startup via `set_pre_exit_hook`; the hook is
/// invoked exactly once. Zero overhead on the happy path — only the
/// watchdog firing reads it. The process then ends through [`exit_now`], which flushes
/// nothing: the hook writes, finishes and closes what it leaves before it returns.
type PreExitHook = Box<dyn FnOnce(i32) + Send + 'static>;

static PRE_EXIT_HOOK: std::sync::OnceLock<std::sync::Mutex<Option<PreExitHook>>> =
  std::sync::OnceLock::new();

pub fn set_pre_exit_hook(hook: PreExitHook) {
  let cell = PRE_EXIT_HOOK.get_or_init(|| std::sync::Mutex::new(None));
  if let Ok(mut guard) = cell.lock() {
    *guard = Some(hook);
  }
}

/// The verbatim `Fatal:` line the watchdog just printed to stderr, recorded immediately before
/// invoking the pre-exit hook so the CLI's breach log matches stderr byte-for-byte.
static LAST_BREACH_LINE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The verbatim `Fatal:` line emitted by the watchdog on a timeout or RSS breach, if one fired.
pub fn last_breach_line() -> Option<&'static str> { LAST_BREACH_LINE.get().map(String::as_str) }

fn run_pre_exit_hook(code: i32) {
  if let Some(cell) = PRE_EXIT_HOOK.get()
    && let Ok(mut guard) = cell.lock()
    && let Some(hook) = guard.take()
  {
    hook(code);
  }
}

/// Paths a run created that an exit skipping destructors would leave behind — an unpacked archive (a `TempDir`), the
/// destination, the post page-spill directory: the watchdog's `exit(124)`/`exit(EXIT_OOM)` and the binaries'
/// allocation-failure hooks call [`remove_registered_paths`] first. On the normal path a path's owner removes it, and
/// its [`RemoveOnExit`] guard unregisters it. (A `panic = "abort"` build of `cortex_worker` still leaves them on a
/// panic; `latexml_oxide`'s panic hook removes them.)
static REMOVE_ON_EXIT: std::sync::Mutex<Vec<(u64, std::path::PathBuf)>> =
  std::sync::Mutex::new(Vec::new());
static NEXT_REMOVE_ON_EXIT: AtomicU64 = AtomicU64::new(0);

/// Keeps a path registered with [`remove_registered_paths`]; unregisters it when dropped.
#[must_use = "the path is unregistered when this guard is dropped"]
pub struct RemoveOnExit(u64);

impl Drop for RemoveOnExit {
  fn drop(&mut self) { registry().retain(|(id, _)| *id != self.0); }
}

/// The registry, its lock poison-tolerant: no critical section can leave it inconsistent.
fn registry() -> std::sync::MutexGuard<'static, Vec<(u64, std::path::PathBuf)>> {
  REMOVE_ON_EXIT
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Registers `path` for removal by [`remove_registered_paths`] while the returned guard lives. Once an exit has begun,
/// its sweep takes the path and this thread parks: it makes nothing more there.
pub fn remove_on_exit(path: &std::path::Path) -> RemoveOnExit {
  let id = NEXT_REMOVE_ON_EXIT.fetch_add(1, Ordering::Relaxed);
  registry().push((id, path.to_path_buf()));
  park_if_exiting();
  RemoveOnExit(id)
}

/// Child processes a run started that an exit skipping destructors would orphan: a document's `texlua` spinning in
/// `while true do end` outlived a `Fatal:timeout:wallclock` at 100 % CPU (OXIDIZED_DESIGN_DIVERGENCES #1081). The exits
/// kill them ([`kill_registered_children`]); on the normal path the [`KillOnExit`] guard ends and reaps its child.
static KILL_ON_EXIT: std::sync::Mutex<Vec<(u64, std::process::Child)>> =
  std::sync::Mutex::new(Vec::new());

/// Holds a child registered with [`kill_registered_children`]; dropping it kills, reaps and unregisters the child.
#[must_use = "the child is killed when this guard is dropped"]
pub struct KillOnExit(u64);

/// Registers `child` to be killed by the exits that skip destructors, for as long as the returned guard lives.
pub fn kill_on_exit(child: std::process::Child) -> KillOnExit {
  let id = NEXT_REMOVE_ON_EXIT.fetch_add(1, Ordering::Relaxed);
  children().push((id, child));
  KillOnExit(id)
}

impl KillOnExit {
  /// Ends the child and says how it ended: its own exit status when it exits within `grace` (a child whose pipe
  /// closed is ending), `None` when it is still running then (the guard's drop kills it) or is already gone.
  pub fn finish(self, grace: Duration) -> Option<std::process::ExitStatus> {
    let deadline = Instant::now() + grace;
    loop {
      let status = {
        let mut children = children();
        let (_, child) = children.iter_mut().find(|(id, _)| *id == self.0)?;
        child.try_wait().ok().flatten()
      };
      if status.is_some() || Instant::now() >= deadline {
        return status;
      }
      thread::sleep(Duration::from_millis(5));
    }
  }
}

impl Drop for KillOnExit {
  fn drop(&mut self) {
    let child = {
      let mut children = children();
      let index = children.iter().position(|(id, _)| *id == self.0);
      index.map(|index| children.swap_remove(index).1)
    };
    if let Some(mut child) = child {
      let _ = child.kill();
      let _ = child.wait();
    }
  }
}

fn children() -> std::sync::MutexGuard<'static, Vec<(u64, std::process::Child)>> {
  KILL_ON_EXIT
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Child PIDs registered by callers that must retain ownership of `Child` (for
/// piped `wait_with_output`, e.g. parallel page-render workers, graphics
/// converters, Rhai `Command::output`). `kill_group = true` signals the child's
/// process group on Unix (`setsid`-detached converters like `graphics.rs`).
static KILL_PIDS_ON_EXIT: std::sync::Mutex<Vec<(u64, u32, bool)>> =
  std::sync::Mutex::new(Vec::new());

/// Keeps a child PID registered with [`kill_registered_children`]; dropping it
/// unregisters the PID (the owner is responsible for normal waiting/reaping).
#[must_use = "the child PID is unregistered when this guard is dropped"]
pub struct KillPidOnExit(u64);

impl Drop for KillPidOnExit {
  fn drop(&mut self) {
    let mut pids = kill_pids();
    if let Some(index) = pids.iter().position(|(id, ..)| *id == self.0) {
      pids.swap_remove(index);
    }
  }
}

fn kill_pids() -> std::sync::MutexGuard<'static, Vec<(u64, u32, bool)>> {
  KILL_PIDS_ON_EXIT
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Registers `pid` to be killed by exits that skip destructors (watchdog
/// timeout/OOM, allocation failure), for as long as the returned guard lives.
/// Set `kill_group = true` when the child is a Unix process-group leader.
pub fn kill_pid_on_exit(pid: u32, kill_group: bool) -> KillPidOnExit {
  let id = NEXT_REMOVE_ON_EXIT.fetch_add(1, Ordering::Relaxed);
  kill_pids().push((id, pid, kill_group));
  KillPidOnExit(id)
}

/// Best-effort graceful `SIGTERM` to a Unix child's process group (no-op on
/// non-Unix). Safe wrapper over `rustix::process::kill_process_group`.
pub fn signal_group_term(pid: u32) {
  #[cfg(unix)]
  {
    use rustix::process::{Pid, Signal, kill_process_group};
    if let Some(pid) = i32::try_from(pid).ok().and_then(Pid::from_raw) {
      let _ = kill_process_group(pid, Signal::TERM);
    }
  }
  #[cfg(not(unix))]
  {
    let _ = pid;
  }
}

/// Best-effort immediate termination of a child PID (or its Unix process group
/// when `kill_group` is true). Portable across Unix and Windows, with zero
/// `unsafe` (uses `rustix::process` on Unix and `taskkill /T /F` on Windows).
pub fn kill_pid(pid: u32, kill_group: bool) {
  if pid == 0 {
    return;
  }
  #[cfg(unix)]
  {
    use rustix::process::{Pid, Signal, kill_process, kill_process_group};
    if let Some(pid) = i32::try_from(pid).ok().and_then(Pid::from_raw) {
      if kill_group {
        let _ = kill_process_group(pid, Signal::KILL);
      }
      let _ = kill_process(pid, Signal::KILL);
    }
  }
  #[cfg(windows)]
  {
    let _ = kill_group;
    let _ = std::process::Command::new("taskkill")
      .args(["/PID", &pid.to_string(), "/T", "/F"])
      .stdin(std::process::Stdio::null())
      .stdout(std::process::Stdio::null())
      .stderr(std::process::Stdio::null())
      .output();
  }
  #[cfg(not(any(unix, windows)))]
  {
    let _ = (pid, kill_group);
  }
}

/// Kills every registered child (the exiting process does not wait for them; they are reparented and reaped).
pub fn kill_registered_children() {
  for (_, child) in children().iter_mut() {
    let _ = child.kill();
  }
  for &(_, pid, kill_group) in kill_pids().iter() {
    kill_pid(pid, kill_group);
  }
}

/// [`kill_registered_children`] for an allocation-failure or panic hook: it gives up rather than wait for the lock.
pub fn try_kill_registered_children() {
  if let Ok(mut children) = KILL_ON_EXIT.try_lock() {
    for (_, child) in children.iter_mut() {
      let _ = child.kill();
    }
  }
  if let Ok(pids) = KILL_PIDS_ON_EXIT.try_lock() {
    for &(_, pid, kill_group) in pids.iter() {
      kill_pid(pid, kill_group);
    }
  }
}

/// How long an exit's sweep goes on while files come back, and the empty passes in a row that end it.
const SWEEP_BOUND: Duration = Duration::from_secs(2);
const SWEEP_QUIET: u32 = 5;

/// Removes every registered path, directories with their contents: for the exits that skip destructors. In an exit that
/// has been claimed the other threads still run, and one unpacking an archive makes a directory again until it parks
/// ([`park_if_exiting`]): the sweep then repeats until nothing comes back.
pub fn remove_registered_paths() {
  let mut paths = std::mem::take(&mut *registry());
  if EXITING.load(Ordering::Acquire) <= 0 {
    remove_paths(&paths);
    return;
  }
  let deadline = Instant::now() + SWEEP_BOUND;
  let mut quiet = 0;
  while quiet < SWEEP_QUIET && Instant::now() < deadline {
    quiet = if remove_paths(&paths) { 0 } else { quiet + 1 };
    thread::sleep(Duration::from_millis(5));
    paths.append(&mut registry());
  }
}

/// [`remove_registered_paths`] (after [`try_kill_registered_children`]) for an allocation-failure hook, which may have
/// interrupted the registry's holder: it gives up rather than wait for the lock. It claims the exit first, as the watchdog does: in a worker pool the sweep
/// takes every job's trees, and the other threads must not hand on results built over them.
pub fn try_remove_registered_paths() {
  let _ = try_claim_exit(EXIT_OOM);
  try_kill_registered_children();
  let paths = match REMOVE_ON_EXIT.try_lock() {
    Ok(mut paths) => std::mem::take(&mut *paths),
    Err(_) => return,
  };
  remove_paths(&paths);
}

/// Removes `paths`; whether any was there.
fn remove_paths(paths: &[(u64, std::path::PathBuf)]) -> bool {
  let mut found = false;
  for (_, path) in paths {
    // (of a link, the link itself)
    let Ok(metadata) = path.symlink_metadata() else {
      continue;
    };
    found = true;
    let _ = if metadata.is_dir() {
      std::fs::remove_dir_all(path)
    } else {
      std::fs::remove_file(path)
    };
  }
  found
}

/// Set by the first allocation failure that reaches a binary's allocation-failure hook.
static ALLOC_FAILURE: AtomicBool = AtomicBool::new(false);

/// The binary's allocation-failure hook, which ends the process. Stable Rust has no `set_alloc_error_hook`, so the
/// binaries' global allocator (`latexml::alloc_hook::HookedAlloc`) calls it through [`alloc_failed`].
static ALLOC_FAILURE_HOOK: std::sync::OnceLock<fn(std::alloc::Layout) -> !> =
  std::sync::OnceLock::new();

/// Registers the binary's allocation-failure hook, first thing in `main`; a second registration is ignored.
pub fn set_alloc_failure_hook(hook: fn(std::alloc::Layout) -> !) {
  let _ = ALLOC_FAILURE_HOOK.set(hook);
}

/// Ends the process for an allocation of `layout` that failed: through the registered hook, or where none is (a test
/// binary, an embedder) through std's default (`handle_alloc_error`: one line, then abort). Allocates nothing. Never
/// inlined: every allocation failure passes this frame (the global allocator's and libxml2's XPath one), so the hooks'
/// line names it as the debugger breakpoint.
#[cold]
#[inline(never)]
pub fn alloc_failed(layout: std::alloc::Layout) -> ! {
  match ALLOC_FAILURE_HOOK.get() {
    Some(hook) => hook(layout),
    None => std::alloc::handle_alloc_error(layout),
  }
}

std::thread_local! {
  /// Whether this thread is inside the allocation-failure hook (const-initialized, no destructor:
  /// reading it allocates nothing).
  static IN_ALLOC_FAILURE_HOOK: Cell<bool> = const { Cell::new(false) };
}

/// The first call of a binary's allocation-failure hook. The hook then runs alone and without
/// allocating: it writes its line ([`write_stderr_unlocked`]), sweeps the run's trees
/// ([`try_remove_registered_paths`]) and ends the process ([`exit_now`]).
///
/// When memory is spent, anything the hook allocates fails as well and calls the hook again, on the
/// same thread. Run again, it would allocate again: a fleet child printed 6,048 nested
/// `Fatal:oom:alloc_failed` lines in a millisecond (each re-entry failing at reading
/// `RUST_BACKTRACE`, 1 byte). Or it would wait forever. The old hook formatted a backtrace while
/// holding the standard library's backtrace lock and the stderr lock. Symbolizing the backtrace
/// allocated, the re-entered hook waited on the backtrace lock, and the watchdog's own
/// `Fatal:timeout` waited on stderr. The child stayed parked until the harness killed it as
/// unresponsive and re-leased its paper (run 351, 2026-10-14; 1804.07640 among the papers). So a
/// re-entry on the same thread ends the process at once. An allocation failure on another thread
/// meanwhile waits for the first thread's exit, and exits itself if that has not come in ten seconds.
pub fn enter_alloc_failure_hook() {
  if IN_ALLOC_FAILURE_HOOK
    .try_with(|inside| inside.replace(true))
    .unwrap_or(true)
  {
    exit_now(EXIT_OOM);
  }
  if ALLOC_FAILURE.swap(true, Ordering::AcqRel) {
    for _ in 0..10 {
      thread::sleep(Duration::from_secs(1));
    }
    exit_now(EXIT_OOM);
  }
}

/// Ends the process now with `code`: `_exit`, without the atexit handlers, destructors and stream
/// flushes of [`std::process::exit`], any of which can allocate or wait on a lock held by a thread
/// that will never release it. Every exit taken while another thread may still run goes through it:
/// `exit` runs the libraries' destructors under that thread (libxml2's `.fini_array` calls
/// `xmlCleanupParser`, freeing the catalog, encoding aliases, dict mutexes and global-state key a
/// running render reads: a render worker's SIGSEGV with ip == fault address in freed heap, on Nasser's
/// 2,400-problem slice under concurrent load, issue #777, not reproduced). What
/// must land is written first, unbuffered: the stderr line ([`write_stderr_unlocked`]), the log
/// mirror (an unbuffered `write(2)`), a pre-exit hook's file. Only a partial line still in stdout's
/// line buffer is lost.
pub fn exit_now(code: i32) -> ! {
  #[cfg(unix)]
  // SAFETY: `_exit` takes no pointers and does not return.
  unsafe {
    libc::_exit(code)
  }
  #[cfg(not(unix))]
  std::process::exit(code)
}

/// Writes `args` to standard error in one `write(2)`, formatted into a stack buffer (cut at 1 KiB).
/// Unlike `eprintln!` it neither allocates nor takes the standard library's stderr lock. That makes
/// it safe in an allocation-failure hook, and for the watchdog when a stuck thread holds that lock.
/// It opens a fresh line when a progress note left stderr mid-line, as the logger's records do: a
/// `Fatal:timeout:wallclock` glued onto `(Processing definitions …l3backend-pdftex.def... )` escaped
/// every `^Fatal:` count.
pub fn write_stderr_unlocked(args: std::fmt::Arguments) {
  struct StackLine {
    bytes: [u8; 1024],
    len:   usize,
  }
  impl std::fmt::Write for StackLine {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
      let take = text.len().min(self.bytes.len() - self.len);
      self.bytes[self.len..self.len + take].copy_from_slice(&text.as_bytes()[..take]);
      self.len += take;
      Ok(())
    }
  }
  let mut line = StackLine { bytes: [0; 1024], len: 0 };
  if !crate::util::logger::stderr_at_line_start() {
    line.bytes[0] = b'\n';
    line.len = 1;
  }
  let _ = std::fmt::write(&mut line, args);
  if line.len > 0 {
    crate::util::logger::set_stderr_at_line_start(line.bytes[line.len - 1] == b'\n');
  }
  #[cfg(unix)]
  let _ = rustix::io::write(rustix::stdio::stderr(), &line.bytes[..line.len]);
  #[cfg(not(unix))]
  {
    use std::io::Write;
    let _ = std::io::stderr().write_all(&line.bytes[..line.len]);
  }
}

/// The exit code claimed when the watchdog (or an allocation-failure hook) begins to exit, 0 while none is. Its sweep
/// deletes the run's trees while the other threads still run, and one finishing in that window must neither exit first
/// with its own code (the first `exit` wins) nor hand on output built over the deleted trees: [`park_if_exiting`] holds
/// it until the claimed exit ends the process. [`NORMAL_END`] while the normal path hands on its result.
static EXITING: AtomicI32 = AtomicI32::new(0);

/// [`EXITING`] once the normal path has claimed the process's end ([`claim_normal_end`]).
const NORMAL_END: i32 = -1;

/// Set once a thread parks for a claimed exit ([`park_if_exiting`]).
static PARKED: AtomicBool = AtomicBool::new(false);

/// How long past the deadline the last write of a normal end may take: one to a pipe nobody reads never returns.
const LAST_WRITE_GRACE: Duration = Duration::from_secs(10);

/// How long an interrupt waits for that last write.
const INTERRUPT_GRACE: Duration = Duration::from_secs(1);

/// Atomically claims the process's exit for `code` if no other exit (watchdog, signal, allocation
/// failure, or normal end) has already claimed it. Returns `true` iff this caller won the claim.
pub fn try_claim_exit(code: i32) -> bool {
  EXITING
    .compare_exchange(0, code, Ordering::AcqRel, Ordering::Acquire)
    .is_ok()
}

/// Claims the process's end for the normal path before a single-run binary hands on its result: a breach after it
/// stands down, as its pre-exit hook would overwrite that result (cortex_worker `--standalone --output`), and ends only
/// a last write that blocks (`LAST_WRITE_GRACE`). Parks where a breach claimed first ([`park_if_exiting`]).
pub fn claim_normal_end() {
  if EXITING
    .compare_exchange(0, NORMAL_END, Ordering::AcqRel, Ordering::Acquire)
    .is_err()
  {
    park_if_exiting();
  }
}

/// Takes the process's end over from the normal path that claimed it ([`claim_normal_end`]), for an interrupt: the last
/// write may finish within `INTERRUPT_GRACE`, its thread then parking instead of exiting. `false` where the normal
/// path has not claimed it.
pub fn take_over_normal_end(code: i32) -> bool {
  if EXITING
    .compare_exchange(NORMAL_END, code, Ordering::AcqRel, Ordering::Acquire)
    .is_err()
  {
    return false;
  }
  let deadline = Instant::now() + INTERRUPT_GRACE;
  while !PARKED.load(Ordering::Acquire) && Instant::now() < deadline {
    thread::sleep(Duration::from_millis(5));
  }
  true
}

/// Parks the calling thread once the watchdog has begun to exit, until that exit ends the process. Called before every
/// exit and result hand-off a timed-out run could race (the binaries' final exits, cortex_worker's results). Bounded: if
/// the exit has not come within a minute (a pre-exit hook that blocked, or a sweep slower than that, which it then cuts
/// short) the thread exits itself, with the claimed code, through [`exit_now`]: the watchdog thread still runs.
pub fn park_if_exiting() {
  let code = EXITING.load(Ordering::Acquire);
  if code > 0 {
    PARKED.store(true, Ordering::Release);
    let deadline = Instant::now() + Duration::from_secs(60);
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
      thread::park_timeout(left);
    }
    exit_now(code);
  }
}

/// The memory breach's line. The fleet classifies on its `Fatal:oom:rss` prefix; the advice names the flag that set
/// the ceiling (`cortex_worker` has no `--max-memory`, row R CORTEXRSS), or none.
fn oom_rss_message(rss_kb: u64, max_rss_kb: u64, memory_knob: Option<&str>) -> String {
  let advice = match memory_knob {
    Some(knob) => format!(": rerun with a higher {knob} on a machine with enough free RAM"),
    None => String::new(),
  };
  format!(
    "Fatal:oom:rss latexml-oxide: resident memory {}MB exceeded the {}MB ceiling — exiting process. This document \
     needs a larger ceiling{advice}.",
    rss_kb / 1024,
    max_rss_kb / 1024
  )
}

/// Setup kept off every deadline ([`off_the_clock`]), read without a lock (`stomach::check_timeout` is on the hot path):
/// the time the finished setups took, and the running one's start (nanoseconds from [`epoch`], plus one; 0: none).
static SETUP_DONE_NS: AtomicU64 = AtomicU64::new(0);
static SETUP_SINCE_NS: AtomicU64 = AtomicU64::new(0);

/// The running setup's nesting depth, what it is and its bound (the outermost call's): taken by the setup's calls and
/// the watchdog's poll, never by a deadline check.
static SETUP_RUNNING: std::sync::Mutex<(u32, &str, Duration)> =
  std::sync::Mutex::new((0, "", Duration::ZERO));

fn setup_running() -> std::sync::MutexGuard<'static, (u32, &'static str, Duration)> {
  SETUP_RUNNING
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn epoch() -> Instant {
  static EPOCH: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
  *EPOCH.get_or_init(Instant::now)
}

pub(crate) fn nanos_since_epoch(at: Instant) -> u64 {
  u64::try_from(at.saturating_duration_since(epoch()).as_nanos()).unwrap_or(u64::MAX)
}

/// The coarse clock running watchdogs keep for `stomach::check_timeout`, which reads it on its hot path instead of
/// `Instant::now` (a vDSO call): nanoseconds from [`epoch`], published at each poll while [`ACTIVE_WATCHDOGS`] > 0.
static WATCHDOG_NOW_NS: AtomicU64 = AtomicU64::new(0);
static ACTIVE_WATCHDOGS: AtomicUsize = AtomicUsize::new(0);
/// The cooperative deadline last set (`stomach::set_timeout`) and the time off the clock then: the watchdog publishes
/// the clock as it passes (moved by setup since, as `stomach` reads it) and gives the cooperative check a poll before
/// it breaches the same deadline. Taken by `set_timeout` and the poll, never by a check.
static COOPERATIVE_DEADLINE: std::sync::Mutex<Option<(Instant, Duration)>> =
  std::sync::Mutex::new(None);

/// The coarse clock's last reading, at most one poll old, while a watchdog runs; `None` without one (the LSP
/// server's in-process path, the tests, an embedder), where the caller reads `Instant::now`.
pub fn coarse_now_ns() -> Option<u64> {
  (ACTIVE_WATCHDOGS.load(Ordering::Acquire) > 0).then(|| WATCHDOG_NOW_NS.load(Ordering::Relaxed))
}

/// Records the cooperative deadline, set when [`time_off_the_clock`] read `off_at_set`, for the watchdog's poll; `None`
/// clears it.
pub(crate) fn note_cooperative_deadline(deadline: Option<(Instant, Duration)>) {
  *COOPERATIVE_DEADLINE
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner) = deadline;
}

/// The cooperative deadline as the check reads it now, moved by the setup since it was set ([`deadline_ns_lower_bound`]).
fn cooperative_deadline_ns() -> Option<u64> {
  let deadline = *COOPERATIVE_DEADLINE
    .lock()
    .unwrap_or_else(std::sync::PoisonError::into_inner);
  deadline.map(|(at, off_at_set)| deadline_ns_lower_bound(at, off_at_set))
}

/// Publishes the clock; returns the coarse clock's reading after it.
fn publish_now() -> u64 {
  let now = nanos_since_epoch(Instant::now());
  WATCHDOG_NOW_NS.fetch_max(now, Ordering::Relaxed).max(now)
}

/// One running watchdog's share of the coarse clock: it publishes before it counts (a reader that sees the count
/// sees a reading), and stops counting on its return. (No watchdog runs across a `fork`: the LSP server's parent
/// arms none, its body child its own.)
struct CoarseClock;

impl CoarseClock {
  fn keep() -> Self {
    publish_now();
    ACTIVE_WATCHDOGS.fetch_add(1, Ordering::Release);
    CoarseClock
  }
}

impl Drop for CoarseClock {
  fn drop(&mut self) { ACTIVE_WATCHDOGS.fetch_sub(1, Ordering::Release); }
}

/// Sleeps one poll, publishing the clock on the way as the (moved) cooperative deadline `cooperative_ns` passes.
fn sleep_one_poll(poll_interval: Duration, cooperative_ns: Option<u64>) {
  let wake = Instant::now() + poll_interval;
  if let Some(ns) = cooperative_ns {
    let at = epoch() + Duration::from_nanos(ns);
    let now = Instant::now();
    if now < at && at < wake {
      thread::sleep(at - now);
      publish_now();
    }
  }
  thread::sleep(wake.saturating_duration_since(Instant::now()));
}

/// Runs `work`, one-time setup that is not the conversion's (`what`: the format build for the host's TeX tree), off
/// every deadline: the watchdog's and the cooperative one (`stomach::set_timeout`) move back by the time it takes,
/// and while it runs only `bound` ends it, a watchdog's breach (exit 124). Calls nest: the outermost one's time and
/// bound count. Without a watchdog (`--timeout 0`) nothing bounds it.
pub fn off_the_clock<T>(what: &'static str, bound: Duration, work: impl FnOnce() -> T) -> T {
  let _running = OffTheClock::enter(what, bound);
  work()
}

/// One [`off_the_clock`] call's share of the running setup; its drop ends the setup when it is the outermost, a
/// panic's unwinding included.
struct OffTheClock;

impl OffTheClock {
  fn enter(what: &'static str, bound: Duration) -> Self {
    let mut running = setup_running();
    if running.0 == 0 {
      *running = (0, what, bound);
      SETUP_SINCE_NS.store(nanos_since_epoch(Instant::now()) + 1, Ordering::Release);
    }
    running.0 += 1;
    OffTheClock
  }
}

impl Drop for OffTheClock {
  fn drop(&mut self) {
    let mut running = setup_running();
    running.0 -= 1;
    if running.0 == 0 {
      let since = SETUP_SINCE_NS.load(Ordering::Acquire).saturating_sub(1);
      let took = nanos_since_epoch(Instant::now()).saturating_sub(since);
      // Added before the start is cleared: a reader that sees no running setup sees its time (one between may count
      // it twice, a later deadline, never an early one).
      SETUP_DONE_NS.fetch_add(took, Ordering::AcqRel);
      SETUP_SINCE_NS.store(0, Ordering::Release);
    }
  }
}

/// The time [`off_the_clock`] setup has taken in this process so far, the running one's included.
pub fn time_off_the_clock() -> Duration {
  let since = SETUP_SINCE_NS.load(Ordering::Acquire);
  let done = SETUP_DONE_NS.load(Ordering::Acquire);
  let running = since.checked_sub(1).map_or(0, |since| {
    nanos_since_epoch(Instant::now()).saturating_sub(since)
  });
  Duration::from_nanos(done.saturating_add(running))
}

/// Whether `deadline`, set when [`time_off_the_clock`] read `off_at_set`, has passed once the setup since is taken off
/// the clock: the one test of both the watchdog and the cooperative deadline.
pub fn deadline_passed(deadline: Instant, off_at_set: Duration) -> bool {
  let now = Instant::now();
  // The setup only defers a deadline: before it, no atomic is read.
  now > deadline && now > deadline + time_off_the_clock().saturating_sub(off_at_set)
}

/// The earliest the coarse clock can show `deadline` (as [`deadline_passed`] reads it) passed: moved by the setup so
/// far, which only grows.
pub(crate) fn deadline_ns_lower_bound(deadline: Instant, off_at_set: Duration) -> u64 {
  let moved = time_off_the_clock().saturating_sub(off_at_set);
  nanos_since_epoch(deadline).saturating_add(u64::try_from(moved.as_nanos()).unwrap_or(u64::MAX))
}

/// The running setup and its bound, once it has run past that bound (what the watchdog's breach line names).
pub fn setup_past_bound() -> Option<(&'static str, Duration)> {
  let (depth, what, bound) = *setup_running();
  let since = SETUP_SINCE_NS.load(Ordering::Acquire).checked_sub(1)?;
  let ran = Duration::from_nanos(nanos_since_epoch(Instant::now()).saturating_sub(since));
  (depth > 0 && ran >= bound).then_some((what, bound))
}

/// A watchdog's deadline: when it ends the process.
#[derive(Clone, Copy)]
struct Deadline {
  at:           Instant,
  /// [`time_off_the_clock`] when it was set.
  off_at_set:   Duration,
  timeout_secs: u64,
}

impl Deadline {
  /// `timeout_secs` from now; `None` for 0.
  fn after(timeout_secs: u64) -> Option<Self> {
    (timeout_secs > 0).then(|| Deadline {
      at: Instant::now() + Duration::from_secs(timeout_secs),
      off_at_set: time_off_the_clock(),
      timeout_secs,
    })
  }

  fn passed(&self) -> bool { deadline_passed(self.at, self.off_at_set) }

  fn left(&self) -> Duration {
    (self.at + time_off_the_clock().saturating_sub(self.off_at_set))
      .saturating_duration_since(Instant::now())
  }
}

thread_local! {
  /// The deadline of the watchdog this thread armed for its conversion, and whether that watchdog was cancelled.
  static MY_DEADLINE: RefCell<Option<(Deadline, Arc<AtomicBool>)>> = const { RefCell::new(None) };
  /// A test's clock in place of [`MY_DEADLINE`]'s.
  static TIME_LEFT_OVERRIDE: Cell<Option<fn() -> Duration>> = const { Cell::new(None) };
}

/// The time until the watchdog this thread armed ends the process; `None` where none runs, or with no time limit.
pub fn time_left() -> Option<Duration> {
  if let Some(clock) = TIME_LEFT_OVERRIDE.get() {
    return Some(clock());
  }
  MY_DEADLINE.with_borrow(|armed| {
    armed
      .as_ref()
      .filter(|(_, cancelled)| !cancelled.load(Ordering::Relaxed))
      .map(|(deadline, _)| deadline.left())
  })
}

/// Let `clock` answer [`time_left`] on this thread, so that a test depends on no host's speed; `None`: the watchdog.
pub fn set_time_left_override(clock: Option<fn() -> Duration>) { TIME_LEFT_OVERRIDE.set(clock); }

pub struct Watchdog {
  cancelled: Arc<AtomicBool>,
}

impl Watchdog {
  /// Create a wall-clock-only watchdog. `timeout_secs = 0` disables it.
  /// Equivalent to [`Watchdog::with_limits(timeout_secs, 0, None)`].
  pub fn new(timeout_secs: u64) -> Self { Self::with_limits(timeout_secs, 0, None) }

  /// Create a watchdog guarding a wall-clock deadline **and** a resident-memory
  /// ceiling. `timeout_secs = 0` disables the time guard; `max_rss_kb = 0`
  /// disables the memory guard. With both `0` this is a no-op handle. `memory_knob` is the flag that set the
  /// ceiling (`--max-memory`, `cortex_worker`'s `--max-rss-mb`), for the breach's Fatal to name; `None` names none.
  ///
  /// The thread polls `cancelled`, the deadline, and RSS every `poll_interval`.
  /// On a time breach it exits [`EXIT_TIMEOUT`]; on a memory breach,
  /// [`EXIT_OOM`]. The memory guard is inactive where [`process_rss_kb`]
  /// returns `None` (non-Linux); see the module portability note.
  ///
  /// It is armed on the thread that converts, which reads the deadline ([`time_left`]).
  pub fn with_limits(
    timeout_secs: u64,
    max_rss_kb: u64,
    memory_knob: Option<&'static str>,
  ) -> Self {
    let cancelled = Arc::new(AtomicBool::new(false));
    let deadline = Deadline::after(timeout_secs);
    MY_DEADLINE.set(deadline.map(|deadline| (deadline, cancelled.clone())));
    if deadline.is_some() || max_rss_kb > 0 {
      let c = cancelled.clone();
      thread::Builder::new()
        .name("latexml-watchdog".to_string())
        .spawn(move || Self::run(c, deadline, max_rss_kb, memory_knob))
        .expect("watchdog thread spawn failed");
    }
    Self { cancelled }
  }

  fn run(
    cancelled: Arc<AtomicBool>,
    deadline: Option<Deadline>,
    max_rss_kb: u64,
    memory_knob: Option<&'static str>,
  ) {
    let poll_interval = Duration::from_millis(100);
    let poll_ns = u64::try_from(poll_interval.as_nanos()).unwrap_or(u64::MAX);
    let _clock = CoarseClock::keep();
    let mut cooperative_was_past = false;
    let mut last_write_since = None;
    loop {
      let now_ns = publish_now();
      if cancelled.load(Ordering::Relaxed) {
        return; // cancelled: graceful exit.
      }
      // The cooperative check gets a full poll on the published clock before a breach of a deadline it shares
      // (cortex_worker, the LSP child): no breach while it is passing, by the next poll, and was not at the last one.
      let cooperative_ns = cooperative_deadline_ns();
      let cooperative_grace = cooperative_ns
        .is_some_and(|ns| !cooperative_was_past && ns <= now_ns.saturating_add(poll_ns));
      cooperative_was_past = cooperative_ns.is_some_and(|ns| now_ns > ns);
      let breach = deadline.and_then(|deadline| match setup_past_bound() {
        Some((what, bound)) => Some(format!(
          "{what} ran past its own bound of {}s (kept off the {}s timeout)",
          bound.as_secs(),
          deadline.timeout_secs
        )),
        None => (deadline.passed() && !cooperative_grace).then(|| {
          format!(
            "main-level wall-clock timeout after {}s",
            deadline.timeout_secs
          )
        }),
      });
      if let Some(breach) = breach {
        if cancelled.load(Ordering::Relaxed) {
          return;
        }
        // Claimed first: a normal end claimed before it has its last write's grace, another exit ends the process.
        let in_time = try_claim_exit(EXIT_TIMEOUT);
        if !in_time {
          let since = *last_write_since.get_or_insert_with(Instant::now);
          if since.elapsed() < LAST_WRITE_GRACE {
            sleep_one_poll(poll_interval, cooperative_ns);
            continue;
          }
          if EXITING
            .compare_exchange(
              NORMAL_END,
              EXIT_TIMEOUT,
              Ordering::AcqRel,
              Ordering::Acquire,
            )
            .is_err()
          {
            return;
          }
        }
        // Unlocked: a thread stuck while holding the stderr lock must not hold up the exit.
        let line = format!("Fatal:timeout:wallclock latexml-oxide: {breach} — exiting process");
        write_stderr_unlocked(format_args!("{line}\n"));
        let _ = LAST_BREACH_LINE.set(line);
        // Run the optional pre-exit hook (e.g. CLI finalizing its mirrored --log, or cortex_worker
        // writing a structured Status:conversion:3 placeholder to its --output path) BEFORE exiting.
        // The hook is invoked at most once per process, and not over a result already handed on.
        if in_time {
          run_pre_exit_hook(EXIT_TIMEOUT);
        }
        kill_registered_children();
        remove_registered_paths();
        // Exit 124 (the standard timeout code), not `abort()`: the worker thread is presumed wedged
        // and won't observe a cancel, and a SIGABRT reads to the harness as a crash ("Aborted (core
        // dumped)"; witnesses 2602.11915, 2604.11500, 2604.13944, hep-ph9205242, q-alg9604005,
        // q-alg9605003, q-alg9605028, the 7 "Aborted" rows of the 2026-05-13 588-paper sweep).
        // Through `exit_now`, as that thread still runs: `exit`'s library destructors would free
        // libxml2's globals under it (issue #777's render-worker SIGSEGV, not reproduced).
        exit_now(EXIT_TIMEOUT);
      }
      if max_rss_kb > 0
        && let Some(rss) = process_rss_kb()
        && rss > max_rss_kb
        && !cancelled.load(Ordering::Relaxed)
        && try_claim_exit(EXIT_OOM)
      {
        let line = oom_rss_message(rss, max_rss_kb, memory_knob);
        write_stderr_unlocked(format_args!("{line}\n"));
        let _ = LAST_BREACH_LINE.set(line);
        run_pre_exit_hook(EXIT_OOM);
        kill_registered_children();
        remove_registered_paths();
        exit_now(EXIT_OOM);
      }
      sleep_one_poll(poll_interval, cooperative_ns);
    }
  }

  /// Explicitly cancel the watchdog. Idempotent.
  pub fn cancel(&self) { self.cancelled.store(true, Ordering::Relaxed); }
}

impl Drop for Watchdog {
  fn drop(&mut self) { self.cancel(); }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The memory breach names the flag that set the ceiling, or none: `cortex_worker` has no `--max-memory`.
  #[test]
  fn the_oom_fatal_names_the_knob_that_set_it() {
    let head = "Fatal:oom:rss latexml-oxide: resident memory 5400MB exceeded the 5376MB ceiling — exiting process. \
                This document needs a larger ceiling";
    let (rss, ceiling) = (5400 * 1024, 5376 * 1024);
    assert_eq!(
      oom_rss_message(rss, ceiling, Some("--max-rss-mb")),
      format!("{head}: rerun with a higher --max-rss-mb on a machine with enough free RAM.")
    );
    assert_eq!(
      oom_rss_message(rss, ceiling, Some("--max-memory")),
      format!("{head}: rerun with a higher --max-memory on a machine with enough free RAM.")
    );
    assert_eq!(oom_rss_message(rss, ceiling, None), format!("{head}."));
  }

  /// A breach ends the process through `_exit`, as its pre-exit work leaves it: no exit handler runs under the threads
  /// still converting (libxml2's `.fini_array` `xmlCleanupParser` freed the globals a render worker read: its SIGSEGV).
  /// The child plants two markers only `exit` would act on: a thread-local destructor of the breaching thread (glibc's
  /// exit handlers) and a line left in stdout's buffer (`std::process::exit`'s flush). Run here, it is the child.
  #[test]
  fn a_breach_ends_the_process_without_exit_handlers() {
    const CHILD: &str = "LATEXML_WATCHDOG_BREACH_CHILD";
    struct Marker;
    impl Drop for Marker {
      fn drop(&mut self) { write_stderr_unlocked(format_args!("exit-handler-ran\n")); }
    }
    std::thread_local!(static MARKER: Marker = const { Marker });
    if let Ok(breach) = std::env::var(CHILD) {
      MARKER.with(|_| {});
      use std::io::Write;
      let _ = std::io::stdout().write_all(b"buffered-stdout");
      let cancelled = Arc::new(AtomicBool::new(false));
      match breach.as_str() {
        "timeout" => Watchdog::run(cancelled, Deadline::after(1), 0, None),
        _ => Watchdog::run(cancelled, None, 1, Some("--max-memory")),
      }
      unreachable!("the breach exits");
    }
    let mut breaches = vec![("timeout", EXIT_TIMEOUT, "Fatal:timeout:wallclock")];
    if process_rss_kb().is_some() {
      breaches.push(("rss", EXIT_OOM, "Fatal:oom:rss"));
    }
    for (breach, code, line) in breaches {
      let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
          "watchdog::tests::a_breach_ends_the_process_without_exit_handlers",
          "--exact",
          "--nocapture",
          "--test-threads=1",
        ])
        .env(CHILD, breach)
        .output()
        .unwrap();
      let (stdout, stderr) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
      );
      assert_eq!(out.status.code(), Some(code), "{breach}: {stderr}");
      assert!(
        stderr.contains(line),
        "{breach}: the breach's line: {stderr}"
      );
      // `exit_now` is `_exit` on Unix only; elsewhere it is `std::process::exit`, which runs the thread-local
      // destructors and flushes stdout by design (the hazard it avoids, libxml2's `.fini_array` under a running
      // render thread, is ELF's). On Windows the breach's code and line are what this guard holds.
      if cfg!(unix) {
        assert!(
          !stderr.contains("exit-handler-ran"),
          "{breach}: the thread's destructor ran: exit, not _exit"
        );
        assert!(
          !stdout.contains("buffered-stdout"),
          "{breach}: stdout was flushed: std::process::exit, not _exit"
        );
      }
    }
  }

  /// A breach after the normal path claimed the end (cortex_worker's result written to `--output`) stands down: no
  /// Fatal line, no pre-exit hook (its placeholder would overwrite the result), no exit. Run here, it is the child.
  #[test]
  fn a_breach_after_the_normal_end_stands_down() {
    const CHILD: &str = "LATEXML_WATCHDOG_NORMAL_END_CHILD";
    if let Ok(last_write) = std::env::var(CHILD) {
      set_pre_exit_hook(Box::new(|_| {
        write_stderr_unlocked(format_args!("hook-ran\n"))
      }));
      claim_normal_end();
      let _watchdog = Watchdog::with_limits(1, 1, None);
      if last_write == "blocks" {
        thread::sleep(LAST_WRITE_GRACE * 3);
      }
      thread::sleep(Duration::from_millis(1500));
      write_stderr_unlocked(format_args!("stood-down\n"));
      park_if_exiting();
      exit_now(0);
    }
    let run = |last_write: &str| {
      let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
          "watchdog::tests::a_breach_after_the_normal_end_stands_down",
          "--exact",
          "--nocapture",
          "--test-threads=1",
        ])
        .env(CHILD, last_write)
        .output()
        .unwrap();
      let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
      assert!(!stderr.contains("hook-ran"), "the hook ran: {stderr}");
      (out.status.code(), stderr)
    };
    let (code, stderr) = run("ends");
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stderr.contains("stood-down"), "{stderr}");
    assert!(!stderr.contains("Fatal:"), "{stderr}");
    // A last write that blocks (`--log=` a pipe nobody reads) is ended all the same, its grace past the deadline.
    let (code, stderr) = run("blocks");
    assert_eq!(code, Some(EXIT_TIMEOUT), "{stderr}");
    assert!(stderr.contains("Fatal:timeout:wallclock"), "{stderr}");
  }

  /// Setup run [`off_the_clock`] moves a breach back by its time, not off: the watchdog armed before a 2 s setup ends the
  /// process at its 1 s deadline plus the setup's 2 s; and a setup past its own bound ends it then, saying so (exit
  /// 124 both). Run here, it is the child.
  #[test]
  fn a_setup_moves_the_breach_back_and_runs_under_its_own_bound() {
    const CHILD: &str = "LATEXML_WATCHDOG_SETUP_CHILD";
    if let Ok(mode) = std::env::var(CHILD) {
      let _watchdog = Watchdog::new(1);
      let (bound, setup) = match mode.as_str() {
        "moved" => (60, 2),
        _ => (2, 20),
      };
      off_the_clock("the test setup", Duration::from_secs(bound), || {
        thread::sleep(Duration::from_secs(setup))
      });
      thread::sleep(Duration::from_secs(10));
      exit_now(0);
    }
    for (mode, line, at_least, below) in [
      ("moved", "main-level wall-clock timeout after 1s", 3, 12),
      (
        "bound",
        "the test setup ran past its own bound of 2s",
        2,
        15,
      ),
    ] {
      let started = Instant::now();
      let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
          "watchdog::tests::a_setup_moves_the_breach_back_and_runs_under_its_own_bound",
          "--exact",
          "--nocapture",
          "--test-threads=1",
        ])
        .env(CHILD, mode)
        .output()
        .unwrap();
      let took = started.elapsed();
      let stderr = String::from_utf8_lossy(&out.stderr);
      assert_eq!(out.status.code(), Some(EXIT_TIMEOUT), "{mode}: {stderr}");
      assert!(stderr.contains(line), "{mode}: {stderr}");
      assert!(
        took >= Duration::from_secs(at_least) && took < Duration::from_secs(below),
        "{mode}: the breach came after {took:?}"
      );
    }
  }

  /// The cooperative check reads the deadline on the coarse clock a running watchdog keeps, not on a call count: a
  /// caller polling at 20 Hz (some 20 calls, far below a 1024-call gate) stops within a poll or two of its deadline.
  /// With the watchdog on the same deadline (cortex_worker, the LSP child), the watchdog gives the check a full poll
  /// before its breach: a hot loop raises the graceful Fatal, also after a setup run off the clock (a format build)
  /// has moved both deadlines, where the poll that first published the moved deadline was the one that breached it.
  /// Each "step" there spins 200 µs, a digestion step's work between checks. Run here, it is the child; the children
  /// run one at a time, so two spinning ones never starve each other's watchdog on a small CI runner.
  #[test]
  fn the_cooperative_check_fires_on_the_watchdog_clock() {
    const CHILD: &str = "LATEXML_WATCHDOG_COARSE_CHILD";
    const SETUP_MS: u64 = 300;
    if let Ok(mode) = std::env::var(CHILD) {
      crate::common::error::initialize_report();
      let _watchdog = Watchdog::new(if mode == "slow" { 60 } else { 1 });
      let started = Instant::now();
      crate::stomach::set_timeout(1);
      if mode == "setup" {
        off_the_clock("the test setup", Duration::from_secs(60), || {
          thread::sleep(Duration::from_millis(SETUP_MS))
        });
      }
      let stop = loop {
        match mode.as_str() {
          "slow" => thread::sleep(Duration::from_millis(50)),
          "setup" => {
            let step = Instant::now();
            while step.elapsed() < Duration::from_micros(200) {
              std::hint::spin_loop();
            }
          },
          _ => {},
        }
        if let Err(stop) = crate::stomach::check_timeout() {
          break stop;
        }
      };
      claim_normal_end();
      write_stderr_unlocked(format_args!(
        "stopped after {}ms: {stop:?}\n",
        started.elapsed().as_millis()
      ));
      exit_now(0);
    }
    for (mode, from) in [("slow", 1000), ("hot", 1000), ("setup", 1000 + SETUP_MS)] {
      let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
          "watchdog::tests::the_cooperative_check_fires_on_the_watchdog_clock",
          "--exact",
          "--nocapture",
          "--test-threads=1",
        ])
        .env(CHILD, mode)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .output()
        .unwrap();
      let stderr = String::from_utf8_lossy(&out.stderr);
      assert_eq!(out.status.code(), Some(0), "{mode}: {stderr}");
      assert!(stderr.contains("Conversion timed out"), "{mode}: {stderr}");
      let ms: u128 = stderr
        .split("stopped after ")
        .nth(1)
        .and_then(|rest| rest.split("ms").next())
        .and_then(|ms| ms.parse().ok())
        .unwrap_or_else(|| panic!("{mode}: {stderr}"));
      let from = u128::from(from);
      assert!(
        (from..from + 500).contains(&ms),
        "{mode}: stopped after {ms}ms"
      );
    }
  }

  /// The cooperative deadline (`stomach::set_timeout`), set before a setup (cortex_worker, the LSP server), moves back
  /// by it too; nested calls count their time once; a panic ends the setup.
  #[test]
  fn a_setup_moves_the_cooperative_deadline_once_and_ends_on_a_panic() {
    crate::stomach::set_timeout(1);
    off_the_clock("the test setup", Duration::from_secs(60), || {
      thread::sleep(Duration::from_secs(2))
    });
    assert!(
      !crate::stomach::conversion_deadline_passed(),
      "the setup counted towards the deadline"
    );
    thread::sleep(Duration::from_millis(1200));
    assert!(
      crate::stomach::conversion_deadline_passed(),
      "the deadline was dropped, not moved"
    );
    crate::stomach::set_timeout(0);

    let (before, started) = (time_off_the_clock(), Instant::now());
    off_the_clock("outer", Duration::from_secs(60), || {
      thread::sleep(Duration::from_millis(200));
      off_the_clock("inner", Duration::from_secs(1), || {
        thread::sleep(Duration::from_millis(200))
      });
      assert_ne!(
        SETUP_SINCE_NS.load(Ordering::Acquire),
        0,
        "the inner call ended the outer one"
      );
      assert_eq!(*setup_running(), (1, "outer", Duration::from_secs(60)));
      thread::sleep(Duration::from_millis(200));
    });
    let (took, wall) = (time_off_the_clock() - before, started.elapsed());
    assert!(
      took >= Duration::from_millis(600) && took <= wall,
      "{took:?} off the clock in {wall:?}"
    );

    let panicked = std::panic::catch_unwind(|| {
      off_the_clock("panicking", Duration::from_secs(60), || {
        panic!("the setup panicked")
      })
    });
    assert!(panicked.is_err());
    assert_eq!(
      SETUP_SINCE_NS.load(Ordering::Acquire),
      0,
      "the panic left the setup running"
    );
    assert_eq!(setup_running().0, 0);
  }

  /// A registered path is removed by the sweep an exit runs; one whose guard was dropped (its owner removed it, or
  /// keeps it) is not.
  #[test]
  fn registered_paths_are_removed_before_an_exit() {
    let base = std::env::temp_dir().join(format!("lx-remove-on-exit-{}", std::process::id()));
    let (kept, swept) = (base.join("kept"), base.join("swept"));
    std::fs::create_dir_all(&kept).unwrap();
    std::fs::create_dir_all(swept.join("inner")).unwrap();
    std::fs::write(swept.join("inner").join("file.tex"), "x").unwrap();
    drop(remove_on_exit(&kept));
    let guard = remove_on_exit(&swept);
    remove_registered_paths();
    assert!(kept.is_dir(), "an unregistered path stays");
    assert!(
      !swept.exists(),
      "a registered path is removed with its contents"
    );
    drop(guard);
    std::fs::remove_dir_all(&base).unwrap();
  }

  /// A claimed exit sweeps again what a thread still running makes after the first pass, before it parks (an archive's
  /// next entry). The test reruns itself as that process, up to three times: a loaded host may hold the thread back
  /// longer than the sweep goes on.
  #[test]
  fn a_claimed_exit_sweeps_what_comes_back() {
    const CHILD: &str = "LATEXML_WATCHDOG_SWEEP_CHILD";
    if let Some(tree) = std::env::var_os(CHILD) {
      let tree = std::path::PathBuf::from(tree);
      let _on_exit = remove_on_exit(&tree);
      assert!(try_claim_exit(EXIT_TIMEOUT));
      thread::spawn(move || {
        while tree.exists() {
          thread::yield_now();
        }
        let _ = std::fs::create_dir_all(tree.join("entry"));
        park_if_exiting();
      });
      remove_registered_paths();
      while !PARKED.load(Ordering::Acquire) {
        thread::yield_now();
      }
      exit_now(0);
    }
    let swept = (0..3).any(|run| {
      let tree = std::env::temp_dir().join(format!("lx-sweep-{}-{run}", std::process::id()));
      std::fs::create_dir(&tree).unwrap();
      let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
          "watchdog::tests::a_claimed_exit_sweeps_what_comes_back",
          "--exact",
          "--test-threads=1",
        ])
        .env(CHILD, &tree)
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap();
      assert_eq!(status.code(), Some(0));
      std::fs::remove_dir_all(&tree).is_err()
    });
    assert!(swept, "the tree a thread made again is left");
  }

  /// The cgroup limit decides the ceiling in a container, so each way of
  /// spelling "unlimited" has to be recognised — otherwise a sentinel is
  /// mistaken for a 8 EiB budget, or `max` for a parse failure.
  #[test]
  fn cgroup_limit_recognises_every_unlimited_spelling() {
    const PHYS: Option<u64> = Some(258 * 1024 * 1024 * 1024);

    // cgroup v2: the literal word.
    assert_eq!(interpret_cgroup_limit("max\n", PHYS), None);
    // cgroup v1: a huge sentinel (u64::MAX rounded to a page multiple).
    assert_eq!(interpret_cgroup_limit("9223372036854771712", PHYS), None);
    // A limit at or above physical RAM bounds nothing (258 GiB exactly, and
    // above).
    assert_eq!(interpret_cgroup_limit("277025390592", PHYS), None);
    assert_eq!(interpret_cgroup_limit("281474976710656", PHYS), None);
    // Garbage is not a limit.
    assert_eq!(interpret_cgroup_limit("", PHYS), None);
    assert_eq!(interpret_cgroup_limit("nonsense", PHYS), None);
    assert_eq!(interpret_cgroup_limit("0", PHYS), None);

    // A REAL limit is honoured — this is the `docker run -m 4g` case that was
    // being ignored, leaving the process to be OOM-killed at 4 GB while its
    // cooperative fuse sat at 48 GiB.
    let four_gib = 4 * 1024 * 1024 * 1024;
    assert_eq!(
      interpret_cgroup_limit(&four_gib.to_string(), PHYS),
      Some(four_gib)
    );
    // …and trailing whitespace from the sysfs read must not defeat it.
    assert_eq!(
      interpret_cgroup_limit(&format!("{four_gib}\n"), PHYS),
      Some(four_gib)
    );
  }

  #[test]
  fn watchdog_zero_timeout_is_noop() {
    // timeout_secs=0 should NOT spawn a thread and NOT abort.
    let w = Watchdog::new(0);
    assert!(
      !w.cancelled.load(Ordering::Relaxed),
      "initial cancelled state is false"
    );
    // Dropping is safe — there's no live thread to interact with.
    drop(w);
  }

  #[test]
  fn watchdog_cancel_is_idempotent() {
    let w = Watchdog::new(60);
    w.cancel();
    assert!(w.cancelled.load(Ordering::Relaxed));
    // Calling again is a no-op.
    w.cancel();
    assert!(w.cancelled.load(Ordering::Relaxed));
  }

  #[test]
  fn watchdog_drop_cancels() {
    let cancelled_ref = {
      let w = Watchdog::new(60);
      // Grab a reference to the atomic so we can inspect post-drop.
      w.cancelled.clone()
    }; // w dropped here
    assert!(
      cancelled_ref.load(Ordering::Relaxed),
      "drop should set cancelled=true"
    );
  }

  #[test]
  fn watchdog_explicit_cancel_before_drop() {
    // Pre-drop cancellation is also reflected on the clone.
    let w = Watchdog::new(60);
    let cancelled_ref = w.cancelled.clone();
    w.cancel();
    assert!(cancelled_ref.load(Ordering::Relaxed));
    // Explicit drop after cancel remains idempotent.
    drop(w);
    assert!(cancelled_ref.load(Ordering::Relaxed));
  }

  /// Each thread reads the deadline of the watchdog it armed last, and none once that is cancelled or has no limit:
  /// `cortex_worker` converts paper after paper on several threads.
  #[test]
  fn the_time_left_is_the_threads_own_watchdogs() {
    let whole = |left: Option<Duration>| left.map(|left| left.as_secs() / 100);
    assert_eq!(time_left(), None);
    let first = Watchdog::new(1099);
    assert_eq!(whole(time_left()), Some(10));
    thread::spawn(|| assert_eq!(time_left(), None))
      .join()
      .unwrap();
    drop(first);
    assert_eq!(time_left(), None, "cancelled");
    let _second = Watchdog::new(2099);
    assert_eq!(whole(time_left()), Some(20), "the next conversion's own");
    let _third = Watchdog::with_limits(0, u64::MAX, None);
    assert_eq!(time_left(), None, "no time limit");
  }

  #[test]
  fn watchdog_long_timeout_doesnt_fire_quickly() {
    // 60-second timeout shouldn't fire during a 50 ms sleep.
    let _w = Watchdog::new(60);
    thread::sleep(Duration::from_millis(50));
    // If the watchdog had fired, we'd be dead. We made it here → fine.
  }

  /// The ceiling is derived from the machine, so the machine must be probeable
  /// on every platform we ship. A `None` here means the default silently falls
  /// back to a flat number and the ceiling stops tracking the host — the exact
  /// failure `process_rss_kb` already has on non-Linux.
  #[test]
  #[cfg(any(unix, windows))]
  fn total_memory_is_probeable_and_plausible() {
    let total = total_memory_bytes().expect("physical RAM must be probeable on unix/windows");
    // No real machine we support has under 256 MiB, and none has over 100 TiB;
    // a value outside that says the units are wrong, not that the host is odd.
    assert!(
      total > 256 * 1024 * 1024,
      "implausibly small total RAM ({total} bytes) — check the unit conversion"
    );
    assert!(
      total < 100 * 1024 * 1024 * 1024 * 1024,
      "implausibly large total RAM ({total} bytes) — check the unit conversion"
    );
  }

  /// The live probes compose sanely: never zero (a zero ceiling would mean
  /// "no limit" downstream, `resolve_rss_cap`), never above the fleet cap,
  /// never above what the process may use at all. The exact fraction is
  /// asserted on the pure function below, not here — the live machine's
  /// availability moves between the probe and any re-probe.
  #[test]
  fn default_ceiling_respects_both_halves_of_the_rule() {
    let ceiling = default_ceiling_mib();
    assert!(
      ceiling > 0,
      "a derived ceiling of 0 would read as 'unlimited'"
    );
    assert!(
      ceiling <= MAX_DEFAULT_CEILING_MIB,
      "derived {ceiling} MiB exceeds the {MAX_DEFAULT_CEILING_MIB} MiB cap; on a \
       large host an uncapped fraction-of-RAM default would let a parallel fleet \
       (N_processes x ceiling) OOM the machine"
    );
    if let Some(total) = total_memory_bytes() {
      assert!(
        ceiling <= (total / (1024 * 1024)).max(MIN_DEFAULT_CEILING_MIB),
        "the ceiling ({ceiling} MiB) cannot exceed physical RAM"
      );
    }
    if total_memory_bytes().is_none() && available_memory_bytes().is_none() {
      assert_eq!(ceiling, FALLBACK_CEILING_MIB);
    }
  }

  /// The headroom rule, case by case (user directive 2026-08-01: default to
  /// actual machine headroom — the 26000-vs-32000 hand-tuning episode on the
  /// 131 MB witness showed how sharp the manual edge is).
  #[test]
  fn ceiling_rule_is_ninety_percent_of_available_with_fallbacks() {
    const GIB: u64 = 1024 * 1024 * 1024;
    // Idle 31 GB laptop, ~28 GB available: 90 % of available, NOT half of
    // total — the difference is the witness converting by default or dying.
    assert_eq!(derive_ceiling_mib(Some(28 * GIB), Some(31 * GIB)), 25804);
    // Busy 16 GB laptop with ~9 GB available: the rule self-adjusts to
    // roughly what half-of-total used to choose.
    assert_eq!(derive_ceiling_mib(Some(9 * GIB), Some(16 * GIB)), 8294);
    // Availability above the cgroup-capped total (host-wide MemAvailable seen
    // from inside a small container): the total binds.
    assert_eq!(derive_ceiling_mib(Some(28 * GIB), Some(4 * GIB)), 4 * 1024);
    // No availability probe: the conservative half-of-total fallback.
    assert_eq!(derive_ceiling_mib(None, Some(16 * GIB)), 8 * 1024);
    // Huge host: the 64 GiB fleet cap binds.
    assert_eq!(
      derive_ceiling_mib(Some(200 * GIB), Some(256 * GIB)),
      MAX_DEFAULT_CEILING_MIB
    );
    // Tiny container: the floor binds rather than deriving an unusable sliver.
    assert_eq!(
      derive_ceiling_mib(Some(GIB), Some(2 * GIB)),
      MIN_DEFAULT_CEILING_MIB
    );
    // Nothing probeable: the historical flat default.
    assert_eq!(derive_ceiling_mib(None, None), FALLBACK_CEILING_MIB);
  }

  /// The availability probe answers on every CI platform (Linux, macOS,
  /// Windows) and the figure is plausible: nonzero, and no more than total.
  #[test]
  fn available_memory_probe_is_plausible() {
    let Some(avail) = available_memory_bytes() else {
      panic!("availability probe must answer on Linux/macOS/Windows CI");
    };
    assert!(avail > 0, "zero available RAM on a running machine");
    if let Some(total) = total_memory_bytes() {
      assert!(
        avail <= total,
        "available ({avail}) cannot exceed total ({total})"
      );
    }
  }

  /// Free-disk probing backs the spill-headroom check; if it cannot answer we
  /// would have to spill blind.
  #[test]
  #[cfg(any(unix, windows))]
  fn available_disk_is_probeable() {
    let free = available_disk_bytes(std::path::Path::new("."))
      .expect("free space must be probeable on unix/windows");
    assert!(
      free > 0,
      "reported zero free space on the working directory"
    );
  }
}
