use std::{
  borrow::Cow,
  cell::{Cell, RefCell},
  collections::VecDeque,
  rc::Rc,
  sync::LazyLock,
  time::{Duration, Instant},
};

use crate::{alignment::split_last_row, digested::DigestedData, pin};

mod begin_code;
mod bib_field;
mod environment_group;
mod formula_text_font;
pub mod time_budget;
pub use bib_field::{BIB_ENTRY, digest_bib_field, digest_bib_field_data, digesting_bib_field};
pub(crate) use bib_field::{note_cut_bib_argument, reset_cut_bib_arguments};
pub use environment_group::*;
pub use formula_text_font::*;

/// Cached snapshot of `LXML_TRACE_BOUND_MODE` env var. Like the
/// `TRACE_GROUP_END` cache in gullet.rs, this avoids per-digest
/// `getenv` calls — glibc's `getenv` is unsafe under high-volume
/// concurrent reads from many test threads, manifesting as SIGSEGV
/// in `__GI_getenv` when running `cargo test --release --tests`.
/// Sample once at static-init; subsequent reads are an atomic load.
static TRACE_BOUND_MODE: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LXML_TRACE_BOUND_MODE").is_ok());
/// `LXML_TRACE_FRAMES=1`: one line per stack-frame push/pop with the depth, the
/// owning token and (on pop) the bound mode — the save-stack view of a
/// group/box/mode imbalance.
pub(crate) static TRACE_FRAMES: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LXML_TRACE_FRAMES").is_ok());
/// `LXML_TRACE_TERMINAL=1`: for every bounded body (`digest_next_body` with a
/// terminal), the terminal, each token the loop reads with the boxing depth,
/// and the exit — shows which loop actually digests a token (a brace group is
/// a NESTED body here, so an until-body's terminal inside `{…}` never reaches
/// the outer loop).
static TRACE_TERMINAL: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LXML_TRACE_TERMINAL").is_ok());

// Conversion timeout: thread-local deadline, with the setup time kept off the clock when it was set
// (`watchdog::off_the_clock`). When set, digest loops check it.
thread_local! {
  static CONVERSION_DEADLINE: Cell<Option<ConversionDeadline>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
struct ConversionDeadline {
  at:         Instant,
  off_at_set: Duration,
  /// Until the watchdog's coarse clock reads past this, the deadline has not passed (`watchdog::coarse_now_ns`).
  coarse_ns:  u64,
}

/// Set a conversion timeout (seconds from now). 0 = no timeout.
pub fn set_timeout(seconds: u64) {
  let deadline = (seconds > 0).then(|| {
    let at = Instant::now() + Duration::from_secs(seconds);
    let off_at_set = crate::watchdog::time_off_the_clock();
    let coarse_ns = crate::watchdog::nanos_since_epoch(at);
    ConversionDeadline { at, off_at_set, coarse_ns }
  });
  crate::watchdog::note_cooperative_deadline(deadline.map(|d| (d.at, d.off_at_set)));
  CONVERSION_DEADLINE.with(|d| d.set(deadline));
}

// A logged Fatal raised where no `Result` reaches the caller: [`check_timeout`] raises it at the next step (OD #1028).
thread_local! {
  static STASHED_FATAL: Cell<Option<Error>> = const { Cell::new(None) };
  // (whether one is stashed: a destructor-free read for the checkpoint's hot path)
  static FATAL_STASHED: Cell<bool> = const { Cell::new(false) };
}

/// Keep `fatal` for the next digestion or build step to raise, as Perl's `die` stops there: a register getter's
/// (`Definition::value_of` returns an `Option`), a `fontTest`'s in `Document::set_node`. The first one is kept.
pub fn stash_fatal(fatal: Error) {
  STASHED_FATAL.with(|stashed| {
    let first = stashed.take();
    stashed.set(first.or(Some(fatal)));
  });
  FATAL_STASHED.with(|armed| armed.set(true));
}

/// Whether a Fatal is stashed now: a token list or file being digested ends where one became stashed while it was
/// read, as Perl's input ends on the gullet its `Fatal` emptied (Stomach.pm:141 reads the list as the gullet's
/// pushback, Gullet.pm:124-125, which `hardYankProcessing` empties, Error.pm:345-348); one entered with it stashed is
/// read whole (the `\aftergroup` tokens a speculative run's unwinding digests, astro-ph0203021).
pub fn fatal_stashed() -> bool { FATAL_STASHED.with(Cell::get) }

/// Whether a token list, file or group read since [`fatal_stashed`] was `stashed_before` ends here: where the Fatal was
/// stashed, or at once while more groups are open than allowed (a constructor's next argument, `\frac{\x}{\x}`, which
/// Perl's emptied input never gives). A stashed Fatal that is no resource Fatal is raised ([`check_timeout`]).
pub fn stashed_while_read(stashed_before: bool) -> Result<bool> {
  if !fatal_stashed() {
    return Ok(false);
  }
  if stashed_before {
    return Ok(get_frame_depth() > GROUP_DEPTH_LIMIT);
  }
  check_timeout()?;
  Ok(true)
}

/// Take the stashed Fatal out to raise it, marked as printed (its line is: a Fatal logged since must not make a sink
/// print it again).
pub fn take_stashed_fatal() -> Option<Error> {
  let fatal = set_aside_stashed_fatal()?;
  fatal.mark_logged_fatal();
  Some(fatal)
}

/// Take the stashed Fatal out when it is a resource Fatal (`error::record_last_fatal` stashed it at its raise): where
/// that Fatal ends the digestion or the build, so no later step raises it again. Any other stays stashed.
pub fn take_stashed_resource_fatal() -> Option<Error> {
  let fatal = take_stashed_fatal()?;
  if resource_fatal_copy(&fatal).is_some() {
    return Some(fatal);
  }
  stash_fatal(fatal);
  None
}

/// Set the stashed Fatal aside for a speculative scope to run without it (`logger::DiagnosticsHold`).
pub(crate) fn set_aside_stashed_fatal() -> Option<Error> {
  if !FATAL_STASHED.with(|armed| armed.replace(false)) {
    return None;
  }
  STASHED_FATAL.with(Cell::take)
}

/// Put an enclosing scope's stashed Fatal back: it stays the first; the scope's own is kept when `keep_scope` and
/// there was none.
pub(crate) fn restore_stashed_fatal(outer: Option<Error>, keep_scope: bool) {
  let scope = set_aside_stashed_fatal().filter(|_| keep_scope);
  if let Some(fatal) = outer.or(scope) {
    stash_fatal(fatal);
  }
}

/// Whether the conversion's deadline ([`set_timeout`]) has passed — for a reader that may never return to a digestion
/// loop (the gullet's token reads).
pub fn conversion_deadline_passed() -> bool { deadline_passed_now(false) }

/// The deadline test, on the watchdog's coarse clock when one runs (`coarse_now`), confirmed on the exact clock once
/// that reads past it; `None`: the exact clock only.
fn deadline_passed_on(coarse_now: Option<u64>) -> bool {
  CONVERSION_DEADLINE.with(|d| {
    let Some(mut deadline) = d.get() else {
      return false;
    };
    let passed = || crate::watchdog::deadline_passed(deadline.at, deadline.off_at_set);
    match coarse_now {
      None => passed(),
      Some(now) if now <= deadline.coarse_ns => false,
      Some(_) if passed() => true,
      Some(_) => {
        // Setup run off the clock moved it: wait for the coarse clock to pass the moved deadline.
        deadline.coarse_ns =
          crate::watchdog::deadline_ns_lower_bound(deadline.at, deadline.off_at_set);
        d.set(Some(deadline));
        false
      },
    }
  })
}

// Explicit override for the cooperative soft-RSS budget (bytes). When set it
// takes precedence over the `LATEXML_RSS_CAP_BYTES` env; when `None` the env /
// built-in default applies. The binary sets it from the single `--max-memory`
// knob (via [`soft_cap_from_ceiling`]) so that ONE flag governs the whole
// memory limit — this cooperative fuse rides a fixed fraction below the hard
// Watchdog ceiling rather than being an independent number, and `--max-memory=0`
// disables both (this fuse via a `0` cap → `None`, the Watchdog via
// `max_rss_kb == 0`).
thread_local! {
  static RSS_CAP_OVERRIDE: Cell<Option<u64>> = const { Cell::new(None) };
  /// The `--max-memory` (MiB) the override was derived from ([`apply_memory_ceiling`]), for the fuse's Fatal to name;
  /// `None` when the fuse came from elsewhere (`cortex_worker`'s `--max-rss-mb`, the env, the default).
  static MEMORY_CEILING_MIB: Cell<Option<u64>> = const { Cell::new(None) };
  /// The ceiling (bytes; `0` = off) at which the watchdog ends the process, for [`math_memory_limit`]; `None` where
  /// only a cap is known (the env, the default, an embedder's [`set_memory_cap`]).
  static HARD_CEILING: Cell<Option<u64>> = const { Cell::new(None) };
  /// Whether formulas are being parsed ([`MathStep`]).
  static MATH_STEP: Cell<bool> = const { Cell::new(false) };
}

/// Override the cooperative soft-RSS memory budget, in bytes. `Some(0)`
/// disables the budget; `Some(n)` caps at `n` bytes; `None` restores the
/// `LATEXML_RSS_CAP_BYTES` env / built-in default. Mirrors the `--max-memory`
/// CLI convention where `0` means "no limit". See `resolve_rss_cap` (private)
/// for the precedence order.
pub fn set_memory_cap(bytes: Option<u64>) {
  RSS_CAP_OVERRIDE.with(|c| c.set(bytes));
  MEMORY_CEILING_MIB.set(None);
  HARD_CEILING.set(None);
}

/// [`set_memory_cap`] where the cap is the watchdog's own ceiling (`cortex_worker`'s `--max-rss-mb`; `0` = off).
pub fn set_memory_cap_at_ceiling(ceiling: u64) {
  set_memory_cap(Some(ceiling));
  HARD_CEILING.set(Some(ceiling));
}

/// The memory limit (bytes) of math parsing: 80 % of the hard ceiling where one is known, above the CLI's digestion fuse
/// (75 %) and below `cortex_worker`'s (100 %), so that what follows the formulas (up to a fifth more resident memory)
/// still fits; else the cap as it is. `None` = off.
pub fn math_memory_limit() -> Option<u64> {
  match HARD_CEILING.get() {
    Some(ceiling) => (ceiling > 0).then_some(ceiling / 5 * 4),
    None => resolve_rss_cap(),
  }
}

/// While one lives, formulas are parsed on this thread: its memory checks hold [`math_memory_limit`], not the digestion's
/// fuse, and a watchdog's deadline is the watchdog's (`deadline_passed_now`). A reading digests tokens too.
pub struct MathStep(bool);

impl MathStep {
  pub fn enter() -> Self { MathStep(MATH_STEP.replace(true)) }
}

impl Drop for MathStep {
  fn drop(&mut self) { MATH_STEP.set(self.0); }
}

thread_local! {
  /// The streaming-restart watermark (bytes of RSS): set by the CLI for an
  /// EAGER run that may be rerun under `--streaming`. Crossing it stops
  /// digestion with `ErrorCategory::StreamingRestart` — an Info, not a Fatal —
  /// just below the fuse, so the abandoned attempt leaves no Fatal line and no
  /// salvaged partial document behind (`streaming_restart::restart_watermark`
  /// sets where). `None` (the default, and every path that does not rerun) = no
  /// watermark.
  static STREAMING_RESTART_WATERMARK: Cell<Option<u64>> = const { Cell::new(None) };
}

/// Arm (or clear) the streaming-restart watermark for this thread.
pub fn set_streaming_restart_watermark(bytes: Option<u64>) {
  STREAMING_RESTART_WATERMARK.set(bytes);
}

/// Why eager digestion stopped for memory on this thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestartSignal {
  /// The streaming-restart watermark (an Info, no output lost yet).
  Watermark,
  /// The cooperative memory fuse (a Fatal; the attempt's output is partial).
  Fuse,
}

thread_local! {
  /// Thread-local, so a worker with several conversion threads never restarts
  /// one paper on another's stop (the watchdog's process-wide memory latch is
  /// for the end-of-run report only).
  static STREAMING_RESTART_SIGNAL: Cell<Option<RestartSignal>> = const { Cell::new(None) };
}

/// Record a memory stop for the restart decision (`take_streaming_restart_signal`).
pub fn note_streaming_restart_signal(signal: RestartSignal) {
  STREAMING_RESTART_SIGNAL.set(Some(signal));
}

/// The pending memory stop, cleared by the read.
pub fn take_streaming_restart_signal() -> Option<RestartSignal> { STREAMING_RESTART_SIGNAL.take() }

/// Derive the cooperative soft-RSS budget (bytes) from the hard `--max-memory`
/// ceiling (MiB). The soft fuse sits at 75% of the ceiling, leaving ~25%
/// headroom for the post-processing phase (libxml DOM + XSLT) that runs above
/// digestion and which this cooperative guard cannot see. `0` in → `0` out
/// (disabled), so `--max-memory=0` disables the whole memory limit. This keeps
/// `--max-memory` the single knob: the hard Watchdog rides the ceiling, this
/// fuse rides a fixed fraction below it — no independent second number.
///
/// The 75% factor reproduces the historical ~4.5 GB-under-6 GiB relationship at
/// the 6144 MiB default (→ 4608 MiB) while scaling with any user-chosen ceiling
/// (so a tight `--max-memory` also gets the graceful cooperative failure first,
/// and a generous one raises both guards together).
pub fn soft_cap_from_ceiling(max_memory_mib: u64) -> u64 {
  (max_memory_mib.saturating_mul(3) / 4).saturating_mul(1024 * 1024)
}

/// Minimum boxes that must accumulate before the **soft-RSS** yield branch may
/// fire (the box-budget branch is unaffected and still yields on its own).
///
/// The soft-RSS test is a LEVEL test with no hysteresis: `rss > watermark`. A
/// document whose irreducible resident floor sits above the watermark therefore
/// latches it on permanently and yields at every legal seam, accumulating
/// almost nothing between yields. Measured on the 131 MB witness at
/// `--max-memory 48000` (watermark 12 GB, pass-1 RSS 13.3-14.9 GB — above it
/// for the entire run): **24,051,712 yields** producing **459,579 segments
/// averaging 5.5 KB**, against a box budget of ~2.0 M boxes that would on its
/// own have yielded ~12 times. The same binary on a witness that never crosses
/// its watermark yields **8** times.
///
/// A floor restores the trigger's intent — "respond to memory pressure sooner
/// than the box budget would" — without the degenerate per-seam case. 1024
/// boxes is ~2.5 MB of box memory at the measured 2416 B/box, i.e. negligible
/// against any watermark large enough to matter, so the pressure response stays
/// effectively immediate while the yield count drops by ~3 orders of magnitude.
///
/// **The floor is waived under real pressure** — see `soft_yield_is_urgent`.
/// The soft-RSS branch exists because "the box budget alone assumes a per-box
/// footprint; on content whose real cost per box is higher (math-dense trees),
/// RSS crosses the ceiling long before the box count does". A floor that
/// applied unconditionally would blunt that valve for exactly the pathological
/// input it was added for: 1024 boxes of ordinary content is ~2.5 MB, but 1024
/// boxes of something pathological is unbounded, and the fuse could fire inside
/// one un-yielded window. So above a higher RSS mark the floor is ignored.
///
/// Env-overridable for calibration only (`LATEXML_SOFT_YIELD_MIN_BOXES`),
/// deliberately not a CLI flag — same reasoning as `LATEXML_SPILL_AT_MIB`.
/// Override the soft-RSS floor directly, bypassing the env lookup. For tests
/// that need to drive the degenerate (floor = 1) and fixed (floor = N) regimes
/// in one process — see `115_soft_yield_floor`.
pub fn set_soft_yield_min_boxes(boxes: usize) { SOFT_YIELD_MIN_BOXES.set(Some(boxes)); }

/// Is memory pressure URGENT enough to waive the soft-yield floor?
///
/// Halfway from the spill watermark to the cooperative fuse. Below this the
/// floor applies and yields stay coarse; above it every legal seam yields, as
/// before this floor existed — so a document whose per-box footprint is wildly
/// larger than the 2416 B the box budget assumes still gets the immediate
/// response the soft-RSS branch was introduced to provide, instead of Fatal-ing
/// inside a 1024-box window.
fn soft_yield_is_urgent(rss_kb: u64) -> bool {
  soft_yield_urgency(
    rss_kb,
    spill_mark_kb().map(|kb| kb * 1024),
    resolve_rss_cap(),
  )
}

/// The pure predicate behind [`soft_yield_is_urgent`], split out so the
/// arithmetic is unit-testable (an integration test would need a real RSS cap
/// near the test process's actual footprint — flaky by construction on the
/// 16 GB CI runner). `watermark`/`fuse` in bytes, `rss_kb` in KiB.
fn soft_yield_urgency(rss_kb: u64, watermark: Option<u64>, fuse: Option<u64>) -> bool {
  match (watermark, fuse) {
    (Some(watermark), Some(fuse)) if fuse > watermark => {
      rss_kb.saturating_mul(1024) >= watermark + (fuse - watermark) / 2
    },
    // No fuse to divide (`--max-memory=0`): the floor always applies, matching
    // the watermark fallback's own "no ceiling to race" reasoning.
    _ => false,
  }
}

thread_local! {
  /// Set while a `\left`/`\middle`/`\right` delimiter is digested ([`digest_as_delimiter`]).
  static DIGESTING_DELIMITER: Cell<bool> = const { Cell::new(false) };
}

/// Digests `f`'s token as a delimiter: tex.web §1160 `scan_delimiter` takes a letter or other character by its
/// `\delcode`, never its `\mathcode`, so a math-active character (`\mathcode`(="8000`, the active `(` a `\left(`) is
/// that character, not its active meaning — which, `\left(` itself, recursed without end (2609.40266).
pub fn digest_as_delimiter<T>(f: impl FnOnce() -> T) -> T {
  // Restored on unwind too: a sweep catches a paper's panic and converts the next on this thread.
  struct Restore(bool);
  impl Drop for Restore {
    fn drop(&mut self) { DIGESTING_DELIMITER.set(self.0); }
  }
  let _restore = Restore(DIGESTING_DELIMITER.replace(true));
  f()
}

/// Whether a delimiter is being digested ([`digest_as_delimiter`]).
pub fn digesting_delimiter() -> bool { DIGESTING_DELIMITER.get() }

thread_local! {
  /// RSS (KB) at the last fragment yield (or at digestion start): the soft-RSS
  /// seam's GROWTH floor measures accumulation directly as resident memory
  /// gained since then — the box-count floor never fires for a few huge
  /// top-level bodies (pgf-spectra LSE: ~194 pictures, 6.4 GB, never 1024
  /// boxes), with no fuse (`--max-memory=0`) nothing is ever "urgent", and a
  /// box-tree byte ESTIMATE is a per-box-capped lower bound that undercounts
  /// such pictures ~100× (measured: 6.36 GB, no transition).
  static LAST_YIELD_RSS_KB: Cell<u64> = const { Cell::new(0) };
}

/// The growth floor of the soft-RSS yield, in KB: once over the watermark, a
/// seam yields when at least this much resident memory was gained since the
/// last yield — enough to be worth a spill, and far above the degenerate
/// regime's 5.5 KB segments.
const SOFT_YIELD_MIN_GROWTH_KB: u64 = 64 * 1024;

/// Record the RSS baseline the growth floor measures from (digestion start
/// and every yield).
fn note_yield_rss_baseline(rss_kb: u64) { LAST_YIELD_RSS_KB.set(rss_kb); }

/// Re-baseline the growth floor on the CURRENT resident set — called where the
/// adaptive eager phase arms the soft trigger, i.e. after the engine load, so
/// the first growth window measures the document alone.
pub fn rebaseline_soft_yield_growth() {
  if let Some(rss_kb) = crate::watchdog::process_rss_kb() {
    LAST_SAMPLED_RSS_KB.set(rss_kb);
    note_yield_rss_baseline(rss_kb);
  }
}

/// Cached: this sits on the per-seam yield predicate, which the 131 MB witness
/// evaluates tens of millions of times — an `std::env::var` there would be its
/// own hotspot.
pub fn soft_yield_min_boxes() -> usize {
  const DEFAULT: usize = 1024;
  if let Some(cached) = SOFT_YIELD_MIN_BOXES.get() {
    return cached;
  }
  let resolved = std::env::var("LATEXML_SOFT_YIELD_MIN_BOXES")
    .ok()
    .and_then(|v| v.parse::<usize>().ok())
    .unwrap_or(DEFAULT);
  SOFT_YIELD_MIN_BOXES.set(Some(resolved));
  resolved
}

thread_local! {
  /// In-process override of the spill watermark (bytes), consulted before the
  /// operator-facing `LATEXML_SPILL_AT_MIB` env. The environment is READ-ONLY
  /// for this code base — a test or an embedder that needs a different
  /// watermark sets this knob instead of mutating the process env.
  static SPILL_WATERMARK_OVERRIDE: Cell<Option<u64>> = const { Cell::new(None) };
}

/// See `SPILL_WATERMARK_OVERRIDE`; `None` restores the env/default policy.
pub fn set_spill_watermark_override(bytes: Option<u64>) {
  SPILL_WATERMARK_OVERRIDE.with(|c| c.set(bytes));
}

thread_local! {
  /// Set by `--streaming=false`: the conversion has no spill watermark, so an eager run never turns into
  /// streaming pass 1 (`digest_adaptive` arms its yield only at a watermark).
  static SPILL_DISABLED: Cell<bool> = const { Cell::new(false) };
}

/// See `SPILL_DISABLED`; wins over the override, the env and the default.
pub fn set_spill_disabled(disabled: bool) { SPILL_DISABLED.with(|c| c.set(disabled)); }

/// The RAM watermark, in bytes above the conversion's starting RSS ([`spill_mark_kb`]), at which streaming pass 1
/// begins spilling closed subtrees to disk — the second derived quantity of the single
/// `--max-memory` knob, and deliberately NOT a flag of its own (a watermark a
/// user could raise above the fuse would Fatal before it ever spilled).
///
/// **A third of the cooperative fuse.** Not a half: the yields fire only at
/// legal seams (a large alignment digests straight through any threshold), the
/// RSS sample lags by up to 1024 guard ticks, and per-run bookkeeping creeps
/// monotonically — measured on the 131 MB witness, a half-of-fuse watermark
/// steadied pass 1 around 33 GB and the creep then walked it into the 37.7 GB
/// fuse and died, where a third completed at 28.1 GB peak.
///
/// **With `--max-memory=0` there is no fuse to divide, and the watermark must
/// still exist**: disabling the death ceiling says "do not kill me", not "let
/// the machine run out". Fall back to an eighth of physical RAM, which lands
/// the same 12 GiB on a 96 GB host that the validated 48 GiB ceiling derives.
pub fn spill_watermark_bytes() -> Option<u64> {
  if SPILL_DISABLED.with(Cell::get) {
    return None;
  }
  if let Some(bytes) = SPILL_WATERMARK_OVERRIDE.with(|c| c.get()) {
    return Some(bytes);
  }
  // Calibration override (`LATEXML_SPILL_AT_MIB`), deliberately env-only and
  // NOT a CLI flag: a user-settable watermark could be raised above the fuse,
  // producing a run that Fatals before it ever spills. It exists so the
  // fuse-fraction below can be re-derived by measurement rather than argued.
  if let Some(mib) = std::env::var("LATEXML_SPILL_AT_MIB")
    .ok()
    .and_then(|v| v.parse::<u64>().ok())
  {
    return Some(mib.saturating_mul(1024 * 1024));
  }
  match resolve_rss_cap() {
    Some(fuse) => Some(fuse / 3),
    None => crate::watchdog::total_memory_bytes().map(|ram| ram / 8),
  }
}

thread_local! {
  /// The process's resident set (KB) when this conversion's digestion was set up ([`mark_conversion_rss_baseline`]).
  static CONVERSION_RSS_BASELINE_KB: Cell<u64> = const { Cell::new(0) };
}

/// Record the resident set the spill watermark is measured from: the conversion's own start, so a persistent worker
/// switches a paper to streaming where that paper alone would (ST3b: 2507.13358 after 63 others).
pub fn mark_conversion_rss_baseline() {
  CONVERSION_RSS_BASELINE_KB.set(crate::watchdog::process_rss_kb().unwrap_or(0));
}

/// The resident set (KB) at which this conversion spills: [`spill_watermark_bytes`] above its starting RSS, never
/// closer to the fuse (process RSS, it guards the machine) than two watermarks — the headroom the fuse fraction was
/// calibrated for (a half-of-fuse mark crept into the fuse, [`spill_watermark_bytes`]). With the default third-of-fuse
/// watermark that cap is the watermark itself, so under a fuse the mark is absolute, as before the conversion's
/// baseline (revSTRM: a worker near its recycle threshold must not spill later than the calibration allows); the
/// baseline moves the mark only without a fuse or under a smaller calibration watermark. Order independence rests on a
/// switched conversion writing the eager XML, not on the mark. A zero watermark (a test's or a calibration's
/// `LATEXML_SPILL_AT_MIB=0`) puts every seam over it.
pub fn spill_mark_kb() -> Option<u64> {
  let watermark_kb = spill_watermark_bytes()? / 1024;
  Some(spill_mark(
    CONVERSION_RSS_BASELINE_KB.get(),
    watermark_kb,
    resolve_rss_cap(),
  ))
}

/// The arithmetic of [`spill_mark_kb`] (KB; `fuse` in bytes).
fn spill_mark(baseline_kb: u64, watermark_kb: u64, fuse: Option<u64>) -> u64 {
  if watermark_kb == 0 {
    return 0;
  }
  let mark = baseline_kb.saturating_add(watermark_kb);
  match fuse {
    Some(fuse) => mark.min(
      (fuse / 1024)
        .saturating_sub(2 * watermark_kb)
        .max(watermark_kb),
    ),
    None => mark,
  }
}

/// Apply the single `--max-memory` ceiling (MiB) to this thread's cooperative
/// soft fuse, so the one knob means the same thing on every conversion path.
///
/// **`--max-memory` wins over `LATEXML_RSS_CAP_BYTES`, unconditionally.** The
/// flag is the single knob; an env var must not silently override what the user
/// typed. This deliberately overwrites the env, which is why the env keeps its
/// meaning exactly where no flag exists to contradict it: embedders that never
/// parse CLI arguments and so never reach this function, such as the library
/// test harness (`util::test`, which pins 9 GB). `cortex_worker` sets the fuse
/// from its own `--max-rss-mb` through [`set_memory_cap_at_ceiling`], on every
/// conversion thread.
///
/// Callers must be EVERY conversion path: the plain one, the `--server` forked
/// body child, and the in-process fallback. When only the first called it,
/// `--server --max-memory=0` still ran against a live 4.5 GB fuse while the help
/// text promised the limit was off.
pub fn apply_memory_ceiling(max_memory_mib: u64) {
  set_memory_cap(Some(soft_cap_from_ceiling(max_memory_mib)));
  MEMORY_CEILING_MIB.set(Some(max_memory_mib));
  HARD_CEILING.set(Some(max_memory_mib.saturating_mul(1024 * 1024)));
}

/// Resolve the effective soft-RSS budget: `None` = disabled (no ceiling),
/// `Some(n)` = abort above `n` bytes. Precedence: the explicit
/// [`set_memory_cap`] override, else `LATEXML_RSS_CAP_BYTES`, else the 4.5 GB
/// default. A cap of `0` from EITHER source resolves to `None`, so
/// `--max-memory=0` / `LATEXML_RSS_CAP_BYTES=0` mean "no limit" — not "abort
/// immediately" (a literal `0` compared as `rss_bytes > 0` is always true).
///
/// Note the env is consulted only when nothing set the override — i.e. only for
/// embedders that never call [`apply_memory_ceiling`] or [`set_memory_cap`].
/// Every path in the `latexml_oxide` binary calls the first, so there
/// `--max-memory` always wins; every `cortex_worker` conversion the second (in
/// [`set_memory_cap_at_ceiling`]), from `--max-rss-mb`.
pub fn resolve_rss_cap() -> Option<u64> {
  let cap = RSS_CAP_OVERRIDE.with(|c| c.get()).unwrap_or_else(|| {
    std::env::var("LATEXML_RSS_CAP_BYTES")
      .ok()
      .and_then(|v| v.parse::<u64>().ok())
      .unwrap_or(4_500_000_000)
  });
  (cap > 0).then_some(cap)
}

/// Check if conversion has timed out. Returns Err if deadline exceeded.
///
/// The deadline is read on the watchdog's coarse clock (one atomic load) while a watchdog runs, else on the exact
/// clock; a caller that polls rarely uses [`check_timeout_now`].
///
/// Also samples RSS via /proc/self/status every ~1024 calls and raises
/// `Fatal:oom:memory_budget` if the process is approaching the worker
/// memory cap. R35.A witnesses (plain-TeX `$$\displaylines{ … \picture
/// … }$$`, 7 sandbox papers from 1999–2006) trigger a runaway where
/// `set_alloc_error_hook` fires AFTER the process has already allocated
/// ~5+ GB; that hook can't easily walk back the call site under
/// `panic="unwind"`. Sampling RSS here at well below the OS ulimit
/// gives us a clean diagnostic and a unwound stack via `fatal!`.
pub fn check_timeout() -> Result<()> { check_timeout_on(false, false) }

/// [`check_timeout`] reading the deadline on the exact clock even while a watchdog runs, for a caller that polls rarely
/// (once a page, the render workers' parent at 10 Hz) and so should not wait for the watchdog's next 100 ms publish.
pub fn check_timeout_now() -> Result<()> { check_timeout_on(true, false) }

/// [`check_timeout`] at a step that reads the input (`digest_body`'s): it also raises a resource Fatal its raise
/// stashed (`error::record_last_fatal`), which a binding caught, as Perl's `Fatal` emptied the input it would read.
pub fn check_timeout_reading() -> Result<()> { check_timeout_on(false, true) }

fn check_timeout_on(exact: bool, reading: bool) -> Result<()> {
  if let Some(fatal) = take_stashed_fatal() {
    // A resource Fatal stays armed until the digestion's end takes it (`finish_digestion_fatal`): a binding that
    // catches it again still reads no further. Any other step goes on: a token list being read ends where it was
    // stashed ([`stashed_while_read`]), one entered with it stashed (the `\aftergroup` tokens of a group a
    // speculative run unwinds) is read whole.
    match resource_fatal_copy(&fatal) {
      Some(again) => {
        stash_fatal(again);
        if reading {
          return Err(fatal);
        }
      },
      None => return Err(fatal),
    }
  }
  // Box-list cycle guard fired in `push_box_list` (which cannot unwind) —
  // surface it here, the regular Result-returning digestion checkpoint.
  // (The `stomach_mut!` macro is defined textually below; use STOMACH
  // directly, with a try-borrow so a transient borrow just defers to the
  // next tick.)
  let pending = stomach_root()
    .try_borrow_mut()
    .ok()
    .and_then(|mut s| s.pending_cycle_fatal.take());
  if let Some((category, msg)) = pending {
    use crate::common::error::{Error as LatexmlError, ErrorTarget};
    return Err(LatexmlError::from(ErrorData {
      target: ErrorTarget::Stomach,
      category,
      message: msg,
    }));
  }
  if deadline_passed_now(exact) {
    fatal!(Timeout, Convert, "Conversion timed out!");
  }
  std::thread_local! {
    static MEM_TICK: Cell<usize> = const { Cell::new(0) };
  }
  let tick = MEM_TICK.with(|t| {
    let v = t.get().wrapping_add(1);
    t.set(v);
    v
  });
  // Soft memory budget: every ~1024 calls, peek at our own RSS.
  // 1024-call cadence keeps overhead negligible on the hot path
  // (each call reads /proc/self/statm — a single syscall).
  if tick & 0x3FF == 0 {
    check_memory()?;
  }
  Ok(())
}

/// Whether the conversion's deadline passed, on the watchdog's coarse clock unless `exact`. While formulas are parsed a
/// running watchdog keeps it alone: it ends the process within a poll, with its own Fatal, before a document could be
/// written (math parsing stops earlier, [`time_budget`]).
fn deadline_passed_now(exact: bool) -> bool {
  match crate::watchdog::coarse_now_ns() {
    Some(_) if MATH_STEP.get() => false,
    Some(coarse_now) if !exact => deadline_passed_on(Some(coarse_now)),
    // No watchdog keeps the coarse clock (the LSP server's in-process path, tests, embedders): the exact clock on
    // every call, as before — a gate here could defer the deadline by that many slow steps.
    _ => deadline_passed_on(None),
  }
}

/// The budget before a formula is parsed: the time the document still needs ([`time_budget`]), and the memory. That is
/// read each time, since one formula can take hundreds of MB, but not within 10 ms of the last reading: at some 10 us
/// each, the readings would show on thousands of `$x$`.
pub fn check_math_budget() -> Result<()> {
  std::thread_local! {
    static READ_AT: Cell<Option<Instant>> = const { Cell::new(None) };
  }
  if deadline_passed_now(true) {
    fatal!(Timeout, Convert, "Conversion timed out!");
  }
  time_budget::check()?;
  let now = Instant::now();
  if READ_AT
    .get()
    .is_some_and(|at| now.duration_since(at) < Duration::from_millis(10))
  {
    return Ok(());
  }
  READ_AT.set(Some(now));
  check_memory()
}

/// Reads this process's resident memory and raises the streaming-restart watermark's stop or the memory fuse's Fatal.
fn check_memory() -> Result<()> {
  {
    // Single RSS-reading seam: `watchdog::process_rss_kb` (this was a second
    // hand-rolled /proc parser; PR #249 review P3-12). When the watchdog
    // grows macOS/Windows backends, this cap follows for free.
    {
      {
        if let Some(rss_kb) = crate::watchdog::process_rss_kb() {
          LAST_SAMPLED_RSS_KB.set(rss_kb);
          let rss_bytes = rss_kb * 1024;
          // R35.A safety cap: 4.5 GB RSS. Real documents in the wp5 /
          // canvas3 corpus stay below 1 GB peak RSS, so this is well
          // into pathological territory while leaving headroom for
          // post-processing (XSLT, MathML chain).
          // Override via LATEXML_RSS_CAP_BYTES env or `set_memory_cap`; a
          // value of 0 (or `--max-memory=0`) disables it — see
          // `resolve_rss_cap`.
          //
          // This is a *per-process* fuse, deliberately kept LOW. It must
          // bound ONE conversion: in production the binary is
          // single-conversion (one paper per process), and a massively
          // parallel fleet runs many such processes at once — so the
          // aggregate host RSS is `N_processes × this_cap`. Raising the
          // default would let a busy fleet OOM the machine. The
          // `cortex_worker` fleet OVERRIDES it with its own per-child
          // ceiling (`--max-rss-mb`, from `--child-mem-limit-mb`).
          //
          // The ONE multi-conversion-in-one-process case is the test
          // harness: libtest spawns a thread per test, so at `cargo
          // test`'s default parallelism on a many-core box (e.g. -j128)
          // the process-wide RSS is the *sum* over all in-flight
          // conversions and trips this single-conversion cap on
          // otherwise-fine documents. That is handled NOT by raising this
          // default but by the harness setting LATEXML_RSS_CAP_BYTES at
          // test setup (latexml_oxide `util::test::init_test_rss_cap`).
          // Any other single-process-many-conversion driver should do the
          // same.
          if let Some(watermark) = STREAMING_RESTART_WATERMARK.get()
            && rss_bytes > watermark
          {
            // One stop per arming: the rerun is streaming and never armed.
            STREAMING_RESTART_WATERMARK.set(None);
            note_streaming_restart_signal(RestartSignal::Watermark);
            use crate::common::error::{Error as LatexmlError, ErrorCategory, ErrorTarget};
            return Err(LatexmlError::from(ErrorData {
              target:   ErrorTarget::Timeout,
              category: ErrorCategory::StreamingRestart,
              message:  format!(
                "eager digestion reached the streaming-restart watermark: RSS {} MB > {} MB; \
                 rerunning under --streaming",
                rss_bytes / 1_000_000,
                watermark / 1_000_000
              ),
            }));
          }
          let math_step = MATH_STEP.get();
          let cap = if math_step {
            math_memory_limit()
          } else {
            resolve_rss_cap()
          };
          if let Some(cap) = cap
            && rss_bytes > cap
          {
            // (the build stopped at the fuse already: the document's one Fatal stops its math parsing too)
            if math_step && let Some(fatal) = latched_memory_fatal() {
              return Err(fatal);
            }
            // R35.A debug: when LATEXML_DEBUG_MEMBUDGET=1 is set, dump
            // a stack backtrace before exiting so we can identify the
            // expansion loop responsible. Backtrace allocation is
            // fine here — we haven't hit the OS ulimit yet (we're
            // 1.5 GB below it by default).
            if std::env::var_os("LATEXML_DEBUG_MEMBUDGET").is_some() {
              eprintln!(
                "[membudget] RSS {} MB > cap {} MB — dumping backtrace",
                rss_bytes / 1_000_000,
                cap / 1_000_000
              );
              // Permanent LATEXML_DEBUG_MEMBUDGET diagnostic: which
              // accumulating list is growing? (MEMORY.md's OOM-diagnosis
              // recipe depends on this dump — do not remove as "temp".)
              if let Ok(st) = stomach_root().try_borrow() {
                eprintln!(
                  "[membudget] box_list={} (~{} MB est) token_stack={} boxing={} localized_box_list_total={}",
                  st.box_list.len(),
                  estimate_box_list_bytes(&st.box_list) / 1_000_000,
                  st.token_stack.len(),
                  st.boxing.len(),
                  st.localized_box_list
                    .iter()
                    .map(|level| level.list.len())
                    .sum::<usize>(),
                );
              }
              if let Ok(g) = gullet::gullet_root().try_borrow() {
                let pb = g.runtime.as_ref().map(|r| r.pushback.len()).unwrap_or(0);
                eprintln!("[membudget] gullet pushback={pb} progress={}", g.progress);
              }
              let bt = std::backtrace::Backtrace::force_capture();
              eprintln!("{bt}");
            }
            // The actionable half of the message is a KNOWN NEED, not an
            // anomaly: a document's peak scales with macro expansion and math
            // density (the 131 MB witness needs ~23 GB resident just to
            // stream through core), so the honest advice is "raise the
            // ceiling", plus the derived flag value so the user knows which
            // number they are raising — the cap here is the 75% fuse, not
            // the `--max-memory` figure they typed. The latch lets the
            // binary's end-of-run report add the kernel-tracked peak
            // (`watchdog::peak_memory_report`, emitted only when this fired).
            // A fuse `--max-memory` did not set (`cortex_worker`'s is its `--max-rss-mb`) names no CLI flag.
            crate::watchdog::note_memory_fatal();
            // (a document stopped in math parsing is kept, not converted again)
            if !math_step {
              note_streaming_restart_signal(RestartSignal::Fuse);
            }
            let knob = match MEMORY_CEILING_MIB.get() {
              Some(mib) => format!(
                "the cooperative fuse at {}% of --max-memory={mib}). This document needs a larger \
                 ceiling: rerun with a higher --max-memory on a machine with enough free RAM.",
                if math_step { 80 } else { 75 }
              ),
              None => "the cooperative memory fuse). This document needs a larger ceiling.".into(),
            };
            fatal!(
              Timeout,
              MemoryBudget,
              format!(
                "Memory budget exceeded: RSS {} MB > cap {} MB ({knob}",
                rss_bytes / 1_000_000,
                cap / 1_000_000,
              )
            );
          }
        }
      }
    }
  }
  Ok(())
}

use crate::{
  BoxOps, Digested, TexMode,
  binding::def::dialect::{END_HOOKS_RAN, environment_end_hooks},
  comment::Comment,
  common::{arena, arena::SymHashMap as HashMap, error::*, font, font::Font},
  definition::{
    Definition, ExpansionBody,
    constructor::{Constructor, TexGroup},
    register::RegisterValue,
  },
  gullet,
  list::List,
  mouth::{Mouth, MouthOptions},
  state::*,
  tbox::*,
  token::{Catcode, Token},
  tokens::Tokens,
};

static MAXSTACK: usize = 200;

/// Where the paragraph being built on the box list began: the list's length when horizontal mode was entered from
/// vertical, and whether its indent box is implicit. tex.web §1091 `new_graf` starts the paragraph on a list of its
/// own, so `\lastbox` (§1080) never reaches the vertical material before it; LaTeXML builds the paragraph on the
/// enclosing list, and `index` stands in for that list's bottom. TeX puts an indent box first unless `\noindent`
/// began the paragraph; LaTeXML lists it only for `\indent` (its whatsit), so a paragraph begun by a letter or
/// `\leavevmode` has an `implicit_indent`. Without one, a paragraph with nothing listed is null (§1096): `\noindent\par`,
/// or `\indent\setbox0\lastbox\par` — `\lastbox` takes the implicit one too (`take_implicit_indent`). In a text group
/// opened in the paragraph (`in_group`) the paragraph began below the group's own list, at its bottom.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ParagraphStart {
  index:           usize,
  implicit_indent: bool,
  /// The list is a text group's, opened in the paragraph ([`digest_group_body_in_paragraph`]).
  in_group:        bool,
}

/// How a box list a Fatal leaves pending closes when the salvage keeps it (`salvage_pending_box_lists`, OD #251): the
/// list's boxes in, what goes to the enclosing list out. Set by the construct that opened the list
/// ([`close_pending_list_as`]); a list with none joins the enclosing one as it is (a body, a group).
pub type PendingListCloser = Box<dyn FnOnce(Vec<Digested>) -> Vec<Digested>>;

/// A box list suspended by [`new_local_box_list`]: the enclosing list, where its paragraph began, and how the list
/// opened above it closes on a Fatal.
#[derive(Default)]
struct SuspendedList {
  list:            Vec<Digested>,
  paragraph_start: Option<ParagraphStart>,
  closer:          Option<PendingListCloser>,
  /// The list opened above lies in a formula: its closer's construct is in math or digests math.
  in_formula:      bool,
  /// The list opened above was opened in a vertical mode, which can hold paragraphs.
  vertical:        bool,
}

/// The Stomach is responsible for digesting tokens into boxes, lists, etc.
#[derive(Default)]
pub struct Stomach {
  /// currently invoked tokens
  pub token_stack:     Vec<Token>,
  /// tracks the tokens of boxing groups(?)
  pub boxing:          Vec<Token>,
  /// localized box lists for stacked digestion calls, each with its `paragraph_start`
  localized_box_list:  Vec<SuspendedList>,
  /// collects the intermediate boxes resulting from a `digest` call.
  pub box_list:        Vec<Digested>,
  /// Where the paragraph being built on `box_list` began ([`ParagraphStart`]).
  paragraph_start:     Option<ParagraphStart>,
  /// `\endX` ended X under the boxes X's begin hook left open: the body read now, X's, is over (environment_group.rs).
  body_over:           bool,
  /// Windowed cycle detector over the accumulated digest list — the stomach
  /// analog of the gullet's expansion-stream guard. Catches box-accumulation
  /// runaways (a recursive macro/path that digests the same boxes forever, e.g.
  /// pgf's `to [loop]` arc on a pathological picture, 2201.09268) that bypass
  /// the gullet read loop entirely. Engaged only once `box_list` has grown far
  /// past any flushed-document size. See [`crate::cycle_guard`].
  cycle_guard:         crate::cycle_guard::CycleGuard,
  /// The gullet's token progress at the last box the cycle guard recorded.
  cycle_progress:      u64,
  /// The tokens read for each recorded box ([`crate::cycle_guard::SpanHistory`]):
  /// a box period is a loop only when its input repeats too.
  cycle_spans:         crate::cycle_guard::SpanHistory,
  /// The same spans without the register values read: a loop whose counters move repeats these (OD #538).
  cycle_spans_raw:     crate::cycle_guard::SpanHistory,
  /// Boxes the cycle guard has recorded this conversion, the clock `cycle_stuck` is measured on.
  cycle_records:       u64,
  /// How long a box period whose spans repeat with their register values has held (`STOMACH_CYCLE_HOLD_STUCK`).
  cycle_stuck:         crate::cycle_guard::Persistence,
  /// How long, in tokens read, a box period whose spans repeat register values aside has held
  /// (`STOMACH_CYCLE_HOLD_MOVING`).
  cycle_moving:        crate::cycle_guard::Persistence,
  /// The least input pending in memory while a period held: a new low starts both holds again.
  cycle_pending:       crate::cycle_guard::PendingLow,
  /// Set by the guarded box appenders when a stomach guard fires; consumed
  /// and turned into a `Fatal` by `check_timeout` (the next
  /// `Result`-returning checkpoint — `push_box_list` itself returns `()` and
  /// cannot unwind). Carries the structured category so size/byte/depth
  /// breaches report as `Stomach:MemoryBudget` while only genuine detected
  /// cycles report as `Stomach:Recursion` — canvas/telemetry clustering on
  /// `target:category` can tell them apart (PR #249 review P2-8).
  pending_cycle_fatal: Option<(ErrorCategory, String)>,
}

thread_root! {
pub fn stomach_root() -> RefCell<Stomach> = RefCell::new(Stomach::default());
}

// ---- Fragment yield (streaming mode) -------------------------------------
//
// Deliberately OUTSIDE the `Stomach` struct: these are driver-level
// configuration, like the RSS cap — `initialize_stomach` resets the digestion
// state between documents but must not forget that the driver asked for
// fragmented digestion.

thread_local! {
  /// When `Some(n)`, `digest_next_body` may YIELD — return the boxes accumulated
  /// so far, gullet and State untouched — once the current level holds `n` boxes
  /// AND the position is a legal fragment seam. `None` (default) = eager.
  static FRAGMENT_YIELD_BUDGET: Cell<Option<usize>> = const { Cell::new(None) };
}
thread_local! {
  /// Set on yield; read-and-cleared by the streaming driver to distinguish
  /// "more to come" from EOF.
  static FRAGMENT_YIELDED: Cell<bool> = const { Cell::new(false) };
}
thread_local! {
  /// A binding's request to yield at the NEXT legal seam regardless of the box
  /// budget (`request_fragment_yield`): the end of a picture. A tikzpicture's
  /// tens of thousands of path, coordinate and scope boxes sit at a deep group
  /// level with no seam until it closes, then reach the body as ONE box — the
  /// budget's count never sees them, and the RSS branch waits for its floor
  /// (pgf-PeriodicTable: ~47,000 boxes and ~106 MB per table on the release
  /// binary; the manual's 53 redraws peak at 24.8 GB eager, and an eight-table
  /// document streamed under a 1 GB cap tripped the fuse mid-table with a
  /// 39-byte output). The completed picture is the natural absorb-and-free
  /// unit. Cleared on yield and whenever a driver sets the budget; inert
  /// without a budget.
  static FRAGMENT_YIELD_REQUESTED: Cell<bool> = const { Cell::new(false) };
}
thread_local! {
  /// Serial of the last stack frame pushed (`lx@frame@id`): the identity a
  /// box reader keys its terminal on (tex.web §1068 dispatches `}` on
  /// `cur_group`, the group itself, never on the save-stack depth).
  static FRAME_SERIAL: Cell<u64> = const { Cell::new(0) };
}
thread_local! {
  /// Total yields this conversion (telemetry + test probe).
  static FRAGMENT_YIELD_COUNT: Cell<usize> = const { Cell::new(0) };
}
thread_local! {
  /// Soft RSS threshold (KiB) above which the yield predicate fires regardless
  /// of the box count. The box budget alone assumes a per-box footprint; on
  /// content whose real cost per box is higher (math-dense trees, debug
  /// builds), RSS crosses the ceiling long before the box count does —
  /// measured on the 19.8 MB witness at cap 24 GB, where the fuse fired
  /// during early fragments while the 2.6M-box budget sat untouched.
  static FRAGMENT_YIELD_RSS_SOFT_KB: Cell<Option<u64>> = const { Cell::new(None) };
}
thread_local! {
  /// Resolved-once floor for the soft-RSS branch — see [`soft_yield_min_boxes`].
  static SOFT_YIELD_MIN_BOXES: Cell<Option<usize>> = const { Cell::new(None) };
}
thread_local! {
  /// The most recent RSS sample from `check_timeout`'s 1024-call cadence, so
  /// the yield predicate reads a cell instead of `/proc`.
  static LAST_SAMPLED_RSS_KB: Cell<u64> = const { Cell::new(0) };
}

/// Set (or clear) the soft-RSS yield threshold, in KiB.
pub fn set_fragment_yield_rss_soft_kb(kb: Option<u64>) { FRAGMENT_YIELD_RSS_SOFT_KB.set(kb); }
/// The armed soft-RSS yield watermark (KB), if any — see `set_fragment_yield_rss_soft_kb`.
pub fn fragment_yield_rss_soft_kb() -> Option<u64> { FRAGMENT_YIELD_RSS_SOFT_KB.get() }

/// The most recent sampled RSS in KiB — seeded with the real RSS at
/// `initialize_stomach` / `rebaseline_soft_yield_growth`, then refreshed by the
/// periodic sampler in `check_timeout`.
pub fn last_sampled_rss_kb() -> u64 { LAST_SAMPLED_RSS_KB.get() }

/// Ask digestion to yield at legal fragment seams once `budget` boxes have
/// accumulated at the current level (`None` restores eager digestion). Set by
/// the streaming pass-1 driver; the budget is a box COUNT — the driver derives
/// it from the byte ceiling via the measured per-box footprint, the same basis
/// as the box-list guards.
pub fn set_fragment_yield_budget(budget: Option<usize>) {
  let enabling = budget.is_some();
  FRAGMENT_YIELD_BUDGET.set(budget);
  FRAGMENT_YIELDED.set(false);
  // An eager conversion raises requests it never honors (the clearing site
  // is inside the budgeted branch); a later streaming conversion on the same
  // thread must not inherit one.
  FRAGMENT_YIELD_REQUESTED.set(false);
  // The count is a per-conversion probe: reset when a driver ENABLES
  // yielding, and preserved when it disables at end-of-digestion (the driver
  // clears the budget before the tail phases, and telemetry/tests read the
  // count after the conversion returns).
  if enabling {
    FRAGMENT_YIELD_COUNT.set(0);
  }
}
/// The armed fragment-yield box budget, if any — see `set_fragment_yield_budget`.
pub fn fragment_yield_budget() -> Option<usize> { FRAGMENT_YIELD_BUDGET.get() }

/// Did the last `digest_next_body` return because of the yield budget (rather
/// than EOF / terminal / depth-drop)? Read-and-clear.
pub fn take_fragment_yielded() -> bool { FRAGMENT_YIELDED.replace(false) }

/// Ask digestion to yield at the next legal fragment seam whatever the box
/// count — a binding's signal that a large self-contained unit (a picture)
/// just closed. Inert under eager digestion.
pub fn request_fragment_yield() { FRAGMENT_YIELD_REQUESTED.set(true); }

/// How many times digestion has yielded since the budget was last set.
pub fn fragment_yield_count() -> usize { FRAGMENT_YIELD_COUNT.get() }

macro_rules! stomach {
  () => {
    stomach_root().borrow()
  };
}
macro_rules! stomach_mut {
  () => {
    stomach_root().borrow_mut()
  };
}

/// Initialize various stomach parameters, preload, etc.
pub fn initialize_stomach() {
  // The soft-RSS growth floor measures from digestion start: sample the real
  // RSS now (nothing has sampled it yet), else the first seam over the
  // watermark would read the whole resident set as "growth" and yield once
  // regardless of the box-count floor (115_soft_yield_floor).
  let baseline = crate::watchdog::process_rss_kb().unwrap_or_else(|| LAST_SAMPLED_RSS_KB.get());
  LAST_SAMPLED_RSS_KB.set(baseline);
  note_yield_rss_baseline(baseline);
  EVERYPAR_FIRING.with(|f| f.set(false));
  let mut stomach = stomach_mut!();
  stomach.boxing = Vec::new();
  stomach.token_stack = Vec::new();
  stomach.box_list = Vec::new();
  stomach.localized_box_list = Vec::new();
  stomach.paragraph_start = None;
  stomach.cycle_guard.reset();
  stomach.cycle_progress = 0;
  stomach.cycle_spans.reset();
  stomach.cycle_spans_raw.reset();
  stomach.cycle_records = 0;
  stomach.cycle_stuck.reset();
  stomach.cycle_moving.reset();
  stomach.cycle_pending.reset();
  stomach.pending_cycle_fatal = None;
  set_aside_stashed_fatal();
  time_budget::reset();

  assign_value("BOUND_MODE", "vertical", Some(Scope::Global));
  assign_value("MODE", "vertical", Some(Scope::Global));
  assign_value("IN_MATH", false, Some(Scope::Global));
  assign_value("PRESERVE_NEWLINES", 1, Some(Scope::Global));
  assign_value(
    "afterGroup",
    Stored::VecDequeStored(VecDeque::new()),
    Some(Scope::Global),
  );
  assign_value("afterAssignment", Stored::None, Some(Scope::Global)); // undef ???
  assign_value_sym(
    crate::pin!("groupInitiator"),
    "Initialization",
    Some(Scope::Global),
  );
  // Setup default fonts.
  assign_value("font", Font::text_default(), Some(Scope::Global));
  assign_value("mathfont", Font::math_default(), Some(Scope::Global));
}

/// steal the previously digested boxes from the current level.
pub fn regurgitate() -> Vec<Digested> {
  let mut stomach = stomach_mut!();
  stomach.paragraph_start = None;
  std::mem::take(&mut stomach.box_list)
}

//**********************************************************************
// Maintaining state
//**********************************************************************
// state changes that the Stomach needs to moderate and know about (?)

//======================================================================
// Dealing with TeX's bindings & grouping.
// Note that lookups happen more often than bgroup/egroup (which open/close frames).

/// Adds a new stack frame for a TeX group.
pub fn push_stack_frame(nobox: bool) {
  let current_token = get_current_token().unwrap_or_else(|| T_CS!("\\relax"));
  if *TRACE_FRAMES {
    eprintln!(
      "[frames] push nobox={nobox} id={} depth {} -> {} at {current_token}",
      FRAME_SERIAL.get() + 1,
      get_frame_depth(),
      get_frame_depth() + 1
    );
  }
  push_frame();
  let serial = FRAME_SERIAL.get() + 1;
  FRAME_SERIAL.set(serial);
  if *TRACE_FRAMES && (get_prefix("global") || get_prefix("long")) {
    eprintln!("[frames] push id={serial} with a prefix pending at {current_token}");
  }
  assign_frame_value_sym(
    crate::pin!("lx@frame@id"),
    Stored::Number(crate::common::number::Number(serial as i64)),
  );
  // ALWAYS bind these!
  assign_frame_value_sym(
    crate::pin!("beforeAfterGroup"),
    Stored::VecDequeStored(VecDeque::new()),
  );
  assign_frame_value_sym(
    crate::pin!("afterGroup"),
    Stored::VecDequeStored(VecDeque::new()),
  );
  assign_frame_value_sym(crate::pin!("afterAssignment"), Stored::None);
  assign_frame_value_sym(crate::pin!("groupNonBoxing"), nobox); // ALWAYS bind this!
  assign_frame_value_sym(crate::pin!("groupInitiator"), current_token);
  assign_frame_value_sym(crate::pin!("groupInitiatorLocator"), gullet::get_locator());
  if !nobox {
    // For begingroup/endgroup
    stomach_mut!().boxing.push(current_token)
  }
}
/// Execute tokens stored on beforeAfterGroup (if any); done before popping a stack frame.
/// Perl: sub executeBeforeAfterGroup (Stomach.pm lines 286-295)
pub fn execute_before_after_group() -> Result<()> {
  match remove_value_sym(crate::pin!("beforeAfterGroup")) {
    Some(Stored::VecDequeStored(beforeafter)) => digest_before_after_group(beforeafter),
    _ => Ok(()),
  }
}

/// Digests a frame's `beforeAfterGroup` tokens into the current box list ([`execute_before_after_group`]).
fn digest_before_after_group(beforeafter: VecDeque<Stored>) -> Result<()> {
  if !beforeafter.is_empty() {
    let mut result = Vec::with_capacity(beforeafter.len());
    for beforeafter_frame in beforeafter.into_iter() {
      match beforeafter_frame {
        Stored::Tokens(frametoks) => result.push(frametoks.be_digested()?),
        Stored::Token(frametok) => result.push(frametok.be_digested()?),
        _ => {
          // Unexpected value type in beforeAfterGroup — skip silently
          // rather than panic (could occur with non-standard TeX constructs)
        },
      }
    }
    // Perl Stomach.pm:182-183 — every digested item must be Box-like
    // (TBox / List / Whatsit / Alignment); anything else is a binding
    // bug. Emit Error per offender; the Box-like items still flow
    // through to box_list so partial output is preserved.
    // Perl additionally calls `@result = (makeMisdefinedError(@result))`
    // collapsing everything to a single error sentinel — we keep
    // the partial-output behaviour (Rust-side divergence; surfacing
    // *the* offending item via Error! is what the harness needs to
    // report, while the rest of the box stream is still useful).
    //
    // Implementation note: walk the result list with an index loop
    // rather than `retain(|d| {…})`. The Error! macro can `return
    // Err(…)` on the max-errors / runaway-loop guards, and a closure
    // returning `bool` can't propagate that out — only an explicit
    // for-loop in the surrounding `Result<()>` body can.
    let mut filtered = Vec::with_capacity(result.len());
    for d in result {
      let is_box = matches!(
        d.data(),
        DigestedData::TBox(_)
          | DigestedData::List(_)
          | DigestedData::Whatsit(_)
          | DigestedData::Alignment(_)
      );
      if is_box {
        filtered.push(d);
      } else {
        let kind_label = match d.data() {
          DigestedData::Postponed(_) => "Postponed",
          DigestedData::KeyVals(_) => "KeyVals",
          DigestedData::RegisterValue(_) => "RegisterValue",
          DigestedData::Comment(_) => "Comment",
          _ => "non-Box",
        };
        Error!(
          "misdefined",
          "<beforeAfterGroup>",
          format!(
            "Expected a Box|List|Whatsit, but got '{}' — dropping",
            kind_label
          )
        );
      }
    }
    // Route the group's digested boxes through the GUARDED appender (not a
    // raw `box_list.extend`) so the stomach's cycle / count / byte-budget
    // runaway guards see them. This is the path a grouped drawing loop
    // (`\@whiledim{…\hbox{…}…}`) flushes through, so bypassing it let a
    // heavy-box runaway accumulate unguarded until only the Linux RSS cap
    // caught it. Witness math0102053.
    extend_box_list(filtered);
  }
  Ok(())
}

/// Removes the last/current stack frame, ending a TeX group
pub fn pop_stack_frame(nobox: bool) -> Result<()> { pop_stack_frame_with(nobox, true) }

fn pop_stack_frame_with(nobox: bool, run_after_group: bool) -> Result<()> {
  if *TRACE_FRAMES {
    let current_token = get_current_token().unwrap_or_else(|| T_CS!("\\relax"));
    eprintln!(
      "[frames] pop  nobox={nobox} id={} depth {} -> {} at {current_token} (bound_mode={})",
      current_frame_id(),
      get_frame_depth(),
      get_frame_depth().saturating_sub(1),
      lookup_string_from_sym(crate::pin!("BOUND_MODE"))
    );
  }
  let mut after = remove_value_sym(crate::pin!("afterGroup"));
  let depth_before = get_frame_depth();
  execute_before_after_group()?;
  if *TRACE_FRAMES && get_frame_depth() != depth_before {
    eprintln!(
      "[frames] beforeAfterGroup changed the depth {depth_before} -> {} (top id {} now)",
      get_frame_depth(),
      current_frame_id()
    );
  }
  // Guard: `perfect_kernel_batch64zf::setspace_switch_in_a_plain_group_rearms_on_the_enclosing_group`.
  // Perl Stomach.pm:308-314 takes the frame's afterGroup list by REFERENCE before
  // the beforeAfterGroup hooks run, and pushValue (State.pm:218-223) appends to that
  // same array, so an `\aftergroup` a hook performs is honoured after the pop. Here
  // the list was taken by value, and a hook's push re-created the frame's slot,
  // which the pop then discarded: append what the hooks queued on this frame.
  if get_frame_depth() == depth_before
    && let Some(Stored::VecDequeStored(queued)) = remove_value_sym(crate::pin!("afterGroup"))
    && !queued.is_empty()
  {
    match after {
      Some(Stored::VecDequeStored(ref mut entries)) => entries.extend(queued),
      _ => after = Some(Stored::VecDequeStored(queued)),
    }
  }
  // The closers this frame still owes move to the frame now innermost ([`OWED_BRACES`]).
  let owed = if closers_owed() {
    [OWED_BRACES, OWED_ENDGROUPS].map(owed_closers)
  } else {
    [0, 0]
  };
  pop_frame()?;
  for (key, debt) in [OWED_BRACES, OWED_ENDGROUPS].into_iter().zip(owed) {
    if debt > 0 {
      assign_frame_value(key, Stored::Int(owed_closers(key) + debt));
    }
  }
  if !nobox {
    {
      stomach_mut!().boxing.pop(); // For begingroup/endgroup
    }
  }
  if !run_after_group {
    after = None;
  }
  if let Some(Stored::VecDequeStored(after_entries)) = after {
    for entry in after_entries.into_iter().rev() {
      match entry {
        Stored::Tokens(t) => gullet::unread(t),
        Stored::Token(t) => gullet::unread_one(t),
        other => panic!(r"\aftergroup should be used with tokens, got instead: {other:?}"),
      };
    }
  }
  Ok(())
}

/// explain the current frame
/// `LXML_TRACE_FRAMES` helper: which group bindings each of the top `n`
/// frames carries — a frame without `groupInitiator` is a bare `push_frame`
/// (construct-time scope, `\protected@edef`, semiverbatim), invisible to the
/// `[frames]` push/pop trace.
pub fn dump_frame_bindings(n: usize) -> String {
  s!(
    "  depth {}\n  ids   {:?}\n  init  {:?}\n  nobox {:?}\n  mode  {:?}\n",
    get_frame_depth(),
    value_history("lx@frame@id", n),
    value_history("groupInitiator", n),
    value_history("groupNonBoxing", n),
    value_history("BOUND_MODE", n)
  )
}

pub fn current_frame_message() -> String {
  let target = if is_value_bound("MODE", Some(0)) {
    // SET mode in CURRENT frame ?
    Cow::Owned(s!(
      "mode-switch to {}",
      lookup_string_from_sym(crate::pin!("MODE"))
    ))
  } else if lookup_bool_sym(crate::pin!("groupNonBoxing")) {
    // Current frame is a non-boxing group?
    Cow::Borrowed("non-boxing group")
  } else {
    Cow::Borrowed("boxing group")
  };

  let initiator = if let Some(t) = lookup_token_sym(crate::pin!("groupInitiator")) {
    t.stringify()
  } else {
    String::new()
  };
  // Render the initiator's source locator as a readable "file; line N"
  // (the raw Stored Debug is redacted to `Stored::Locator[[...]]`, which is
  // useless for diagnosing where an unbalanced group opened).
  let locator = match lookup_value("groupInitiatorLocator") {
    Some(Stored::Locator(loc)) => s!("at {}", loc),
    Some(other) => other.to_string(),
    None => String::new(),
  };
  s!(
    "current frame is {} due to {} {}",
    target,
    initiator,
    locator
  )
}

//======================================================================
// Grouping pushes a new stack frame for binding definitions, etc.
//======================================================================

/// Begin a new level of binding by pushing a new stack frame,
/// and a new level of boxing the digested output.
/// The serial of the stack frame on top (`lx@frame@id`, written by
/// [`push_stack_frame`]); 0 below the first frame.
pub fn current_frame_id() -> u64 {
  match lookup_value("lx@frame@id") {
    Some(Stored::Number(n)) => n.0 as u64,
    _ => 0,
  }
}

/// A group closer `closer` (`}`/`\egroup`, or `\endgroup` when `semi_simple`)
/// meeting the frame of an environment: end the environment first, as its own
/// closer would. Returns true when it acted.
///
/// LaTeX's `\begin` is `\begingroup` + `\X` (latex.ltx:15346-15355) and its
/// `\end` is `\endX` + `\endgroup` (latex.ltx:15386-15393); the environment's
/// local state goes with whichever closer ends that group. LaTeXML keeps a
/// mode frame for the environment's body (Perl Package.pm:1919-1925 `bgroup`
/// then `beginMode`, :1972 `beginMode` for the bare `\X`), which a plain
/// closer cannot pop (Perl Stomach.pm:343-375 errors and keeps the frame), so
/// the body swallowed the rest of the document. The recovery is tex.web
/// §1064-1065 `off_save`'s shape — back-input the closer, insert what the
/// innermost group expects:
/// * a bare `\X` frame (`{\thm …}`, `{\quote …}`, `\begingroup\rem …\endgroup`):
///   insert `\endX` and re-read the closer, which then ends the enclosing group
///   (or meets that group's own mismatch, reported there);
/// * a `\begin{X}` frame met by `\endgroup` (the ALICE author block): that
///   `\endgroup` closes `\begin`'s group (tex.web §1063 `end_group` against a
///   `semi_simple_group`: `unsave`), so the environment's own `\end{X}` takes
///   its place and pops the frame — the group is closed once.
///
/// What TeX itself reports decides the diagnostic, by the kind of group the
/// environment's begin code leaves open (`lx@env@tex@group`, a [`TexGroup`]
/// name; tex.web §269 group codes):
/// * none (`\trivlist`, `\list`): TeX has no mismatch at all (a bare `\X` opens
///   no group; `\begin`'s group is any `\endgroup`'s) — an Info;
/// * a `semi_simple_group` (`\begingroup` or a nested `\begin`: setspace,
///   lscape, multicols, beamer's blocks): `}` is §1068-1069 `extra_right_brace`
///   — an Error; `\endgroup` just unsaves it (§1063), which is clean for a bare
///   `\X` (`\begingroup\multicols{2} …\endgroup` — an Info: `\endX` takes the
///   `\endgroup`'s place and the enclosing group stays open, as in TeX) but
///   leaves `\begin`'s own group open for a `\begin{X}`, reported at the next
///   `\end` — an Error;
/// * a box or colour group (a float's `\@xfloat`, a minipage's `\vbox\bgroup`):
///   §1064 `off_save` "Missing } inserted" for `\endgroup`, the box ended early
///   for `}` (§1068 `handle_right_brace`) — an Error.
///
/// The kind is a frame value that follows TeX's group state: raw end code that
/// closes the box group without the binding's own closer (floatrow's
/// `\float@end` calling latex.ltx's `\@endfloatbox` against the bound `\@float`)
/// sets it to none (sect09.rs `\lx@endfloatbox@close`), so a closer that meets
/// the frame afterwards is clean in TeX and logs the Info. A `}` against a
/// `\begin{X}` frame (§1068-1069 `extra_right_brace`, "Extra }, or forgotten
/// \endgroup", the brace deleted) and any closer against an environment in math
/// mode (its `$` or `$$` opened a `math_shift_group`, §1064/§1069) are not
/// recovered here: both stay with the caller's Error. One attempt per frame:
/// the marker is taken, so a redefined `\endX` that does not close the frame
/// falls back to the Error. The frame is flagged (`environment_ended_by_group`) so that end
/// code TeX would not run — `\end`'s hooks, a theorem's end mark — is skipped.
/// Witnesses: 1210.5866 1111.2539 2405.03639 1703.03321 2202.11643 0812.1147
/// 1009.2722 1312.6689 1905.06220 2207.12734 2308.09714 2503.00772 1403.7312
/// 2104.03038 (`{\thm …}`), 2412.14057 (`{\quote …}`), 1702.01612 1909.03158
/// (`\begin{flushleft} … \endgroup`). A REVTeX 3 `\figure{N}` caption line
/// opens no group without the `floats` option (aps.sty:614-630, revtex3_support
/// overrides the flag): cond-mat9607130 is pdflatex-clean and gets the Info.
fn close_environment_frame(closer: Token, semi_simple: bool) -> Result<bool> {
  // Only the closer itself is re-read: a binding that calls `egroup()` /
  // `endgroup()` from its own code (a cell, a box argument) keeps the Error.
  let is_closer = if semi_simple {
    x_equals(&closer, &T_CS!("\\endgroup"))
  } else {
    gullet::is_right_brace(&closer)
  };
  if !is_closer {
    return Ok(false);
  }
  if matches!(lookup_mode(), m if m == crate::pin!("math") || m == crate::pin!("display_math")) {
    return Ok(false);
  }
  if !semi_simple && in_group_of_begin() {
    return Ok(false);
  }
  let (end, bare) = if is_value_bound("lx@env@bare@end", Some(0)) {
    (remove_value("lx@env@bare@end"), true)
  } else if semi_simple && is_value_bound("lx@env@begin@end", Some(0)) {
    (remove_value("lx@env@begin@end"), false)
  } else {
    return Ok(false);
  };
  let Some(Stored::Token(end)) = end else {
    return Ok(false);
  };
  // A bare frame's end is the binding's `\endX` under its private alias (dialect.rs `def_environment`), and any bare
  // start may be one too (a `\let` copy, a theorem's private constructor); the messages name them as `\X`/`\endX`.
  let environment = bare
    .then(|| lookup_token("lx@env@bare@shown"))
    .flatten()
    .or_else(|| lookup_token_sym(crate::pin!("groupInitiator")))
    .map(|t| t.to_string())
    .unwrap_or_default();
  let shown_end = bare.then(bare_end_shown).flatten().unwrap_or(end);
  assign_frame_value_sym(crate::pin!("lx@env@ended@by@group"), true);
  let kind = if is_value_bound("lx@env@tex@group", Some(0)) {
    TexGroup::from_name(&lookup_string("lx@env@tex@group")).unwrap_or(TexGroup::None)
  } else {
    TexGroup::None
  };
  let tex_error = match kind {
    TexGroup::None => None,
    TexGroup::SemiSimple if !semi_simple => Some(
      "TeX: Extra }, or forgotten \\endgroup (the } meets the \\begingroup the begin code opened)",
    ),
    TexGroup::SemiSimple if !bare => Some(
      "TeX: the \\endgroup closes the \\begingroup the begin code opened; \\begin's own group stays open \
       and TeX reports the mismatch at the next \\end",
    ),
    TexGroup::SemiSimple => None,
    TexGroup::Box if semi_simple => Some(
      "TeX: the \\endgroup meets the box group the begin code opened, and TeX reports a group mismatch \
       (Missing } inserted, or a later error once the group is gone)",
    ),
    TexGroup::Box => Some(
      "TeX: the } ends the box group the begin code opened, not the enclosing one, and TeX reports a mismatch later",
    ),
  };
  if let Some(tex) = tex_error {
    Error!(
      "unexpected",
      closer,
      s!("Environment {environment} opened a TeX group of its own: ending it with {shown_end}"),
      tex
    );
  } else {
    Info!(
      "unexpected",
      closer,
      s!("ends the group around environment {environment}: inserting {shown_end}")
    );
  }
  // A bare `\X` frame normally re-reads the closer for the enclosing group;
  // but an `\endgroup` against the `\begingroup` a bare `\X` opened only unsaves
  // that group (§1063), so `\endX` takes its place and the enclosing group
  // stays open, as in TeX (`{\multicols{2} …\endgroup}`).
  let reread = bare && !(semi_simple && kind == TexGroup::SemiSimple);
  if reread {
    gullet::unread(Tokens::new(vec![end, closer]));
  } else {
    gullet::unread_one(end);
  }
  Ok(true)
}

/// Whether the environment whose frame is on top is being ended by a plain
/// group closer (`close_environment_frame`) rather than by its own `\end`:
/// end code TeX never runs then (`\end`'s hooks, latex.ltx:15386-15393; a
/// theorem's end mark and postwork) is skipped by the bindings that emit it.
pub fn environment_ended_by_group() -> bool { is_value_bound("lx@env@ended@by@group", Some(0)) }

/// The innermost frame recording an open environment (`\@currenvir`): the one `\begin` opened for the environment the
/// next `\end` checks against, whatever plain groups stand above it.
fn open_environment_frame() -> Option<usize> {
  (0..get_frame_depth()).find(|&frame| is_value_bound("current_environment", Some(frame)))
}

/// Whether the open environment's end hooks ran already, before the end of a command-form environment left open in it
/// (`end_command_form_before_enclosing_end`): read on that environment's own frame, so a `\begingroup` left above
/// it (raa.cls) does not hide the flag, and an environment begun and ended inside a hook does not see it.
pub fn environment_end_hooks_ran() -> bool {
  open_environment_frame().is_some_and(|open| is_value_bound(END_HOOKS_RAN, Some(open)))
}

/// `\end{Y}` read with a bare `\X` (command form) left open in Y (`\begin{claim}\enumerate\item a\end{claim}`, ar5iv
/// #158, math9706207): Y's end hooks, X's end, then `\end{Y}`, as TeX's `\end{Y}` ends X with Y's group
/// (latex.ltx:15386-15393). OXIDIZED_DESIGN_DIVERGENCES #1252; guard `guard_rows::boxes_groups`.
fn end_command_form_before_enclosing_end(end: &Token) -> Result<bool> {
  if !is_value_bound("lx@env@bare@end", Some(0))
    || is_value_bound("lx@env@tex@group", Some(0))
      && lookup_string("lx@env@tex@group") != TexGroup::None.as_str()
    || matches!(lookup_mode(), m if m == crate::pin!("math") || m == crate::pin!("display_math"))
  {
    return Ok(false);
  }
  // Y is the environment open (`\@checkend`): the innermost frame recording one is the frame `\begin{Y}` opened for
  // this `\end{Y}`, below X's. An X opened by Y's own begin code (`\AtBeginEnvironment{Y}{\itemize}`) holds Y's record
  // in its frame and is left alone (row QA47REB).
  let Some(open) = open_environment_frame() else {
    return Ok(false);
  };
  let marked = |key: &str| {
    is_value_bound(key, Some(open))
      && matches!(value_in_frame(key, open), Some(Stored::Token(t)) if t == *end)
  };
  // (a theorem's `\endY`, which `\end{Y}` runs after the hooks, over an X that is no Y)
  let by_command = marked("lx@env@bare@end") && lookup_token("lx@env@bare@end") != Some(*end);
  if open == 0 || !(marked("lx@env@begin@end") || by_command) {
    return Ok(false);
  }
  let current = lookup_string("current_environment");
  // `\end{Y}`'s hooks run before its `\endgroup`, so they are read here as input, in X's last item, then `\end{Y}`
  // again; once (Y's end constructor skips them), as a hook may end X itself (`{…\enditemize}`) or open another.
  if !by_command && !is_value_bound(END_HOOKS_RAN, Some(open)) {
    bind_value_in_frame(END_HOOKS_RAN, open, Stored::Bool(true));
    let mut input: Vec<Token> = environment_end_hooks(&current, None)
      .into_iter()
      .flat_map(Tokens::unlist)
      .collect();
    input.push(*end);
    gullet::unread(Tokens::new(input));
    return Ok(true);
  }
  let Some(Stored::Token(bare_end)) = remove_value("lx@env@bare@end") else {
    return Ok(false);
  };
  let shown_end = bare_end_shown().unwrap_or(bare_end);
  assign_frame_value_sym(crate::pin!("lx@env@ended@by@group"), true);
  Info!(
    "unexpected",
    *end,
    s!(
      "ends environment {current} with a command-form environment open in it: inserting {shown_end}"
    )
  );
  gullet::unread(Tokens::new(vec![bare_end, *end]));
  Ok(true)
}

/// A bare frame's `\endX` as the document knows it (`\end{X}`; `\endlx@list` for a raw `\list`), not the binding's
/// private alias: only the frame on top's own record, never an enclosing bare frame's.
fn bare_end_shown() -> Option<Token> {
  is_value_bound("lx@env@bare@end@shown", Some(0))
    .then(|| lookup_token("lx@env@bare@end@shown"))
    .flatten()
}

/// `\end{X}` met while plain `\begingroup` groups opened inside X stand above X's own frame — raa.cls:322-349
/// `\institutename`: `\begin{flushleft}\begingroup … \end{flushleft}\endgroup`. That is TeX's scoping, not an error:
/// groups are untyped between `\begingroup` and `\endgroup` (tex.web §1063-1069), so `\end{X}`'s `\endgroup`
/// (latex.ltx:15384-15393 `\end` = `\endX` + `\@checkend` + `\endgroup`; `\@checkend` reads `\@currenvir`, still X)
/// closes the innermost one, and the class's own `\endgroup` closes the group `\begin{X}` opened. Here, as there:
/// * the innermost plain group is popped, its local values undone (`\end`'s `\endgroup`);
/// * X ends: its open paragraph, its mode and its boxing level end here, so its element ends where `\end{X}` stands
///   and its own `beforeAfterGroup` work (an alignment, `\@add@centering`) acts on its body;
/// * X's frame stays open as a plain `\begingroup` group, keeping X's other local values (its `\@currenvir`, `\\`, a
///   value set before the class's `\begingroup`) until the `\endgroup` that closes it.
///
/// Perl ends the mode against the plain group instead and errors (Stomach.pm:544-550 "Attempt to end mode"); with
/// the error a raw class's title-page deposit was dropped — title, authors, abstract and keywords (KNOWN_PERL_ERRORS
/// #1207, OXIDIZED_DESIGN_DIVERGENCES #965). Only that shape acts: every frame above X a plain `\begingroup` group
/// (no mode, no box, no environment marker, and no environment recorded but X's own — not a raw `\newenvironment`'s
/// `\begin{Y}`; an X this branch ended earlier, its group still open, records X), the environment open X itself
/// (`\@checkend`), X's frame the `\begin{X}` of this very `\end{X}`, and X neither a math environment nor one whose
/// begin code opened a box group — where TeX itself errs (`\@badend`, or the box's own group). Otherwise false, and
/// the caller's `end_mode` raises today's Error. Witnesses 1404.3644, 1304.5354, 1508.02561, 1509.00139, 2004.06992,
/// 2110.11117, 2306.16795, 1604.05586, 2003.13998, 2102.01352, 2511.10805 (raa, raa_twocolumn). Guards
/// `perfect_kernel_batch98d::*`.
pub fn end_environment_over_plain_groups(name: &str, end: Token) -> Result<bool> {
  // The `\@checkend` the caller's `unexpected_end_closure` just ran: the environment open is X, and no group above
  // X's frame records another (a raw `\newenvironment`'s `\begin{Y}`) — else LaTeX's `\@badend`. A group recording X
  // is an X this branch ended earlier (`\begin{X}\begin{X}\begingroup … \end{X}…\end{X}`), as TeX's `\@currenvir`.
  if lookup_string("current_environment") != name {
    return Ok(false);
  }
  let depth = get_frame_depth();
  let records_only_x = |frame: usize| {
    !is_value_bound("current_environment", Some(frame))
      || matches!(value_in_frame("current_environment", frame),
        Some(Stored::String(open)) if arena::with(open, |open| open == name))
  };
  let plain_group = |frame: usize| {
    matches!(
      value_in_frame("groupNonBoxing", frame),
      Some(Stored::Bool(true))
    ) && is_value_bound("groupNonBoxing", Some(frame))
      && records_only_x(frame)
      && [
        "BOUND_MODE",
        "lx@env@begin@end",
        "lx@env@bare@end",
        "lx@env@ended@by@group",
      ]
      .iter()
      .all(|key| !is_value_bound(key, Some(frame)))
  };
  let mut frame = 0;
  while frame < depth && plain_group(frame) {
    frame += 1;
  }
  if frame == 0 || frame >= depth {
    return Ok(false);
  }
  let own_frame = is_value_bound("lx@env@begin@end", Some(frame))
    && matches!(value_in_frame("lx@env@begin@end", frame), Some(Stored::Token(t)) if t == end);
  let frame_string = |key: &str| match value_in_frame(key, frame) {
    Some(Stored::String(value)) if is_value_bound(key, Some(frame)) => {
      arena::with(value, str::to_string)
    },
    _ => String::new(),
  };
  let bound_mode = frame_string("BOUND_MODE");
  let box_group = frame_string("lx@env@tex@group") == TexGroup::Box.as_str();
  if !own_frame || bound_mode.is_empty() || bound_mode.ends_with("math") || box_group {
    return Ok(false);
  }
  Info!(
    "unexpected",
    end,
    s!(
      "{end} closes the \\begingroup opened inside the environment ({frame} open above it); the environment's own \
       group stays open for the next \\endgroup"
    )
  );
  if bound_mode.ends_with("vertical") {
    leave_horizontal_internal();
  }
  // `\end`'s `\endgroup`: the innermost group only.
  pop_stack_frame(true)?;
  // X ends; its frame is now a plain group's.
  unbind_value_in_frame("lx@env@begin@end", frame - 1);
  end_environment_in_open_group(frame - 1)?;
  Ok(true)
}

pub fn bgroup() {
  push_stack_frame(false);
  record_group_depth();
  // Perl's bgroup does NOT touch $ALIGN_STATE — it's tracked only at the scan level
  // (in read_token/read_x_token). The scan-level tracking in gullet.rs is sufficient.
}
/// End a level of binding by popping the last stack frame,
/// undoing whatever bindings appeared there, and also
/// decrementing the level of boxing.
pub fn egroup() -> Result<()> {
  if get_current_token().is_some_and(|t| gullet::is_right_brace(&t)) && close_template_brace() {
    return Ok(());
  }
  if is_value_bound("BOUND_MODE", Some(0)) {
    // Diagnostic for cluster investigation (project_explsyntax_midload.md).
    if *TRACE_BOUND_MODE {
      let mode = lookup_string_from_sym(crate::pin!("MODE"));
      let bound = lookup_string_from_sym(crate::pin!("BOUND_MODE"));
      let cur_tok = get_current_token()
        .map(|t| t.to_string())
        .unwrap_or_default();
      eprintln!(
        "[trace] egroup ERROR: cur_tok={cur_tok} BOUND_MODE={bound} MODE={mode}\n{}",
        std::backtrace::Backtrace::force_capture()
      );
    }
    // Last stack frame was a mode switch!?!?!
    // A bare `\X` environment inside the closed group ends first.
    if let Some(closer) = get_current_token()
      && close_environment_frame(closer, false)?
    {
      return Ok(());
    }
    // Don't pop if there's an error; maybe we'll recover?
    // Perl Stomach.pm:347-349 passes currentFrameMessage as a SEPARATE
    // Error detail (its own line), not merged into the primary message.
    // After a resource Fatal the recovery pass only drains pending closers:
    // that noise is not reported — `error::emit_record` drops every Error
    // once `resource_fatal_latched()`.
    Error!(
      "unexpected",
      get_current_token().unwrap_or_else(|| T_CS!("\\?")),
      s!(
        "Attempt to close a group that switched to mode {}",
        lookup_string_from_sym(crate::pin!("MODE"))
      ),
      current_frame_message()
    );
  } else if lookup_bool_sym(crate::pin!("groupNonBoxing")) {
    // or group was opened with \begingroup
    Error!(
      "unexpected",
      get_current_token().unwrap_or_else(|| T_CS!("\\?")),
      "Attempt to close boxing group",
      current_frame_message()
    );
  } else {
    // A `}` that closes a `\left` group (its group code, latexml_engine tex_math.rs `\lx@math@left@group`): tex.web
    // §1069 `extra_right_brace` reports "Extra }, or forgotten \right." and deletes the brace; here the group closes,
    // as Perl closes it, so the formula stays well nested — a Warning (user ruling 2026-10-11 on TeX-only errors).
    // Deleting it as TeX does leaves the enclosing `{` group open, which our `$` defers to rather than closing
    // (65d round 7, h1/e1: open, SYNC row MS). OXIDIZED_DESIGN #530. Guard
    // `perfect_kernel_batch65d::brace_closing_a_left_group_warns`.
    if in_left_group() && get_current_token().is_some_and(|t| gullet::is_right_brace(&t)) {
      Warn!(
        "unexpected",
        "}",
        "Extra }, or forgotten \\right.",
        "A } closed the group of a \\left; the group ends without its \\right."
      );
    }
    // Don't pop if there's an error; maybe we'll recover?
    pop_stack_frame(false)?;
  }
  // Perl's egroup does NOT touch $ALIGN_STATE — tracked at scan level only.
  Ok(())
}
/// Begin a new level of binding by pushing a new stack frame.
pub fn begingroup() {
  if *TRACE_BOUND_MODE {
    let depth = get_frame_depth();
    let loc = gullet::get_locator();
    let tok = get_current_token().unwrap_or_else(|| T_CS!("\\?"));
    eprintln!("[trace] begingroup pre-depth={depth} tok={tok} at {}", loc);
  }
  push_stack_frame(true);
  record_group_depth();
}
/// End a level of binding by popping the last stack frame,
/// undoing whatever bindings appeared there.
pub fn endgroup() -> Result<()> {
  if *TRACE_BOUND_MODE {
    let depth = get_frame_depth();
    let bound = is_value_bound("BOUND_MODE", Some(0));
    let loc = gullet::get_locator();
    let tok = get_current_token().unwrap_or_else(|| T_CS!("\\?"));
    if depth == 0 {
      eprintln!(
        "[trace] endgroup at locked frame: tok={} at {}\n{}",
        tok,
        loc,
        std::backtrace::Backtrace::force_capture()
      );
    } else {
      eprintln!(
        "[trace] endgroup pre-depth={depth} bound_top={bound} tok={} at {}",
        tok, loc
      );
    }
  }
  if get_current_token().is_some_and(|t| is_endgroup(&t)) {
    // The author's `\endgroup` whose place an inserted one took ([`OWED_ENDGROUPS`]), met where it cannot close a
    // group: deleted, as tex.web deletes an extra closer ("Extra \endgroup."), a Warning (65d review r3, b3).
    if closers_owed()
      && owed_closers(OWED_ENDGROUPS) > 0
      && !lookup_bool_sym(crate::pin!("groupNonBoxing"))
    {
      assign_frame_value(
        OWED_ENDGROUPS,
        Stored::Int(owed_closers(OWED_ENDGROUPS) - 1),
      );
      Warn!(
        "unexpected",
        "\\endgroup",
        "Extra \\endgroup.",
        "The \\endgroup of a group closed earlier by an inserted \\endgroup is deleted."
      );
      return Ok(());
    }
    // tex.web §1065 `off_save`: an `\endgroup` inside an open `\left` group gets `\right.` first.
    if in_left_group() {
      insert_missing_right(T_CS!("\\endgroup"));
      return Ok(());
    }
  }
  // No exemption for raw `.sty`/`.tex` loading (INTERPRETING_DEFINITIONS): a
  // band-aid once popped the frame silently there, for 19 latent errors of the
  // expl3-code.tex raw load (`#` reaching the stomach, `\q_stop` recursion,
  // `\group_end:`); both `--init`s now log zero errors without it, with the
  // same dumps. A raw file's `\endgroup` against an `\hbox` frame is Perl's
  // Error at that line (Stomach.pm:363-372), and the frame stays (mybad.sty
  // probe: one Error, where the silent pop cost three later ones).
  if is_value_bound("BOUND_MODE", Some(0)) {
    // Diagnostic: dump BOUND_MODE binding context for cluster investigation.
    if *TRACE_BOUND_MODE {
      let mode = lookup_string_from_sym(crate::pin!("MODE"));
      let bound = lookup_string_from_sym(crate::pin!("BOUND_MODE"));
      eprintln!(
        "[trace] endgroup ERROR: BOUND_MODE={bound} MODE={mode}\n{}",
        std::backtrace::Backtrace::force_capture()
      );
    }
    // Last stack frame was a mode switch!?!?!
    // An environment's frame: a bare `\X` ends inside the group, a
    // `\begin{X}` ends with it.
    if let Some(closer) = get_current_token()
      && close_environment_frame(closer, true)?
    {
      return Ok(());
    }
    let mode = lookup_string_from_sym(crate::pin!("MODE"));
    if mode == "math" || mode == "display_math" {
      // tex.web §1063/§1064 `off_save`: `\endgroup` against a math_shift_group
      // inserts the missing `$` ("Missing $ inserted"), closes the math and
      // re-reads the `\endgroup`. Perl (Stomach.pm:367-369) only reports the
      // mismatch and leaves the math frame on the stack, so every later closer
      // re-errors and `<ltx:Math>` leaks to the document root — tikz calc's
      // bailout `\tikz@cc@end$` (tikzlibrarycalc.code.tex:118-129) eats the
      // injected `$` and `\tikz@finish` (tikz.code.tex:2500-2508) re-inserts
      // the orphaned one as real math (calc_fraction_partway_bailout_mode_frame:
      // pdflatex 3 / Perl 24 / Rust 23; kblocks-doc, ozguide, nathguide,
      // chemobabel carry the cascade). `}`/`\egroup` keep TeX's §1069 shape
      // (the brace is dropped, math stays open). OXIDIZED_DESIGN_DIVERGENCES
      // #195. Guard: `perfect_kernel_batch56::endgroup_against_open_math_inserts_the_missing_dollar`.
      let closer = get_current_token().unwrap_or_else(|| T_CS!("\\endgroup"));
      Error!(
        "expected",
        "$",
        "Missing $ inserted",
        s!("I've inserted an end-math symbol before {closer}.")
      );
      let mut toks = vec![T_MATH!()];
      if mode == "display_math" {
        toks.push(T_MATH!());
      }
      toks.push(closer);
      gullet::unread(Tokens::new(toks));
      return Ok(());
    }
    // tex.web §1064-1065: a box whose reader invoked this `\endgroup` gets its `}` where only read boxes and `{`
    // groups stand above a `\begingroup` (2109.10302, 1709.04302, 2010.06992: pgf's empty legend `\matrix`); for a
    // nested consumer it doubled the count (modernposter, dsptricks; msc's root was `\globaldefs`, state.rs).
    if insert_missing_brace_before_endgroup()? {
      return Ok(());
    }
    // Don't pop if there's an error; maybe we'll recover?
    // Perl Stomach.pm:367-369: currentFrameMessage is a SEPARATE detail.
    Error!(
      "unexpected",
      get_current_token()
        .map(|t| t.to_string())
        .unwrap_or_else(|| String::from("\\?")),
      s!("Attempt to close a group that switched to mode {mode}"),
      current_frame_message()
    );
  } else if !lookup_bool_sym(crate::pin!("groupNonBoxing")) {
    // A bare environment whose body is read in a boxing frame of its own — a brace-less `\abstract`'s
    // capture (`\lx@add@frontmatter@until`, marked by sect05.rs `\lx@abstract@bare@frame`) — ends as any
    // bare `\X` does (witness 2305.17823).
    if let Some(closer) = get_current_token()
      && close_environment_frame(closer, true)?
    {
      return Ok(());
    }
    // A `{`/`\bgroup` group the document opened: its `}` first (tex.web §1064-1065).
    if insert_missing_brace_before_endgroup()? {
      return Ok(());
    }
    // or group was opened with \bgroup
    Error!(
      "unexpected",
      get_current_token()
        .map(|t| t.to_string())
        .unwrap_or_else(|| String::from("\\?")),
      "Attempt to close non-boxing group",
      current_frame_message()
    );
  } else {
    pop_stack_frame(true)?;
  }
  Ok(())
}

//======================================================================
// Mode (minimal so far; math vs text)
// Could (should?) be taken up by Stomach by building horizontal, vertical or math lists ?

/// Sets the mode without doing any grouping (NOR does it stack the modes!!)
///
/// Useful for environments, where the group has already been established.
/// (presumably, in the long run, modes & groups should be much less coupled)
pub fn set_mode(mode: &str) -> Result<()> {
  let prevbound = lookup_string_from_sym(crate::pin!("BOUND_MODE"));
  set_mode_from(mode, &prevbound)
}

/// [`set_mode`] with the bound mode that was in force before the caller bound
/// the new one: [`begin_mode_opt`] binds `BOUND_MODE` first and reads the
/// previous value before it does (Perl `beginMode` reads `$prevbound` before
/// its `assignValue`, Stomach.pm:503-507).
fn set_mode_from(mode: &str, prevbound: &str) -> Result<()> {
  // Perl reads `$wasmath` from MODE (Stomach.pm:504); there MODE differs from
  // BOUND_MODE only by the vertical/horizontal toggle, never in math. Rust
  // forces MODE to `internal_vertical` inside a math-level `\noalign`
  // (tex_tables.rs), so the bound mode is the faithful test: an `\hbox` in
  // `$$\eqalignno{…\noalign{\hbox{where}}…}$$` gets the pre-math font back.
  let wasmath = prevbound.ends_with("math");
  let ismath = mode.ends_with("math");
  // Perl: beginMode maps to internal mode names, but set_mode stores as-is
  // We also set BOUND_MODE so end_mode can find it
  let bound_mode = bindable_mode(mode).unwrap_or(mode);
  // Diagnostic
  if *TRACE_BOUND_MODE {
    eprintln!(
      "[trace] set_mode mode={mode} bound_mode={bound_mode}\n{}",
      std::backtrace::Backtrace::force_capture()
    );
  }
  assign_frame_value("BOUND_MODE", arena::pin(bound_mode));
  assign_frame_value("MODE", arena::pin(bound_mode));
  assign_value("IN_MATH", ismath, Some(Scope::Local));
  // Perl Stomach.pm:514-535: nothing when the bound mode is unchanged; the
  // math font on entering math; and the pre-math text font back ONLY when
  // leaving math (`elsif ($wasmath)`). Restoring it on every other change
  // undid a text font switch at the next `\hbox` inside a `\vbox` inside
  // math: fancyvrb's `BVerbatim[baseline=c]` (`$\vcenter\bgroup`,
  // fancyvrb.sty:1103-1105) lost its `\ttfamily` (cascade-french).
  if bound_mode == prevbound {
  } else if ismath {
    let curfont = lookup_font().unwrap();
    // When entering math mode, we set the font to the default math font,
    // and save the text font for any embedded text.
    assign_value("savedfont", curfont.clone(), Some(Scope::Local));
    // see get_script_level()
    assign_value("script_base_level", stomach!().boxing.len(), None);
    let isdisplay = mode.starts_with("display");
    let new_font = Rc::new(lookup_mathfont().unwrap().merge(Font {
      color: curfont.color,
      bg: curfont.bg,
      size: curfont.size,
      mathstyle: if isdisplay {
        Some("display".into())
      } else {
        Some("text".into())
      },
      ..Font::default()
    }));
    assign_value(
      "initial_math_font",
      Stored::Font(new_font.clone()),
      Some(Scope::Local),
    );
    assign_font(new_font, Some(Scope::Local));
    // Perl Stomach.pm:505 — `$STATE->assignValue(fontfamily => -1, 'local');`
    // Resets `\fam` (whose getter reads `fontfamily`) on math entry so that
    // text-mode `\rm` (which sets `fontfamily=0`) doesn't leak into math.
    assign_value("fontfamily", -1_i64, Some(Scope::Local));
  } else if wasmath {
    start_text_of_formula();
  }
  Ok(())
}

/// Map user-facing mode names to internal bound mode names.
/// Perl: our %bindable_mode = (text => 'restricted_horizontal', ...)
fn bindable_mode(umode: &str) -> Option<&'static str> {
  match umode {
    "text" | "restricted_horizontal" => Some("restricted_horizontal"),
    "vertical" | "internal_vertical" => Some("internal_vertical"),
    // Perl #2798: inline_internal_vertical binds to internal_vertical but does
    // NOT leaveHorizontal (inline blocks: \vbox/\vtop/\parbox/minipage/picture/
    // footnotes) — see begin_mode_opt.
    "inline_internal_vertical" => Some("internal_vertical"),
    "math" | "inline_math" => Some("math"),
    "display_math" => Some("display_math"),
    _ => None,
  }
}

/// Run `f`, the digestion of a list of its own whose `\vadjust` material never reaches the paragraph around it: a
/// restricted horizontal box's contents (`\hbox`, `\mbox`, `\sbox`, calc's `\widthof`, pgfmath's `width()`), where it
/// stays in the box and prints nothing (tex.web §655 migrates it only when the packer is handed an adjust list: a
/// paragraph's lines §889, an alignment's cells §796), and a `\vadjust`'s own material, whose paragraph sets what it
/// queued. The list starts with an empty queue and the paragraph's is put back after (KNOWN_PERL_ERRORS #441; guard
/// `box_primitives::vadjust`). Residuals: a vertical-mode `\hbox` (§1076 `adjusted_hbox_group`) drops it too, where
/// TeX sets it after the box; a tabular's cells inside the box lose theirs (§799 sets it after the row); hboxes built
/// outside the box reader (`\phantom`, `\text`, `\resizebox`, `\underline`) keep printing theirs (RED
/// boxes-groups/vadjust_material_stays_in_its_hbox).
pub fn with_own_adjust_queue<R>(f: impl FnOnce() -> R) -> R {
  let outer = take_pushed("vAdjust");
  let result = f();
  restore_pushed("vAdjust", outer);
  result
}

/// The frame value a mode-less binding environment records: whether the mode it was begun in is vertical
/// ([`display_bound_vertical`]).
pub const DISPLAY_BOUND: &str = "lx@display@bound";

/// Whether a second `$` opens a display (tex.web §1138: only when `mode>0`, vertical; Perl TeX_Math.pool.ltxml:65
/// reads `BOUND_MODE`), for the primitive `$` and `\[` alike. A mode-less binding environment's body has no mode of
/// its own in TeX (Perl Package.pm:1902 binds restricted horizontal there): it reads the mode the environment was
/// begun in (OXIDIZED_DESIGN_DIVERGENCES #1284). Read in the frame binding `BOUND_MODE` only, so a box inside such a
/// body keeps its own mode (`\mbox{\[x\]}`).
pub fn display_bound_vertical() -> bool {
  if arena::with(
    lookup_string_sym_from_sym(crate::pin!("BOUND_MODE")),
    |bound| bound.ends_with("vertical"),
  ) {
    return true;
  }
  mode_binding_frame(0).is_some_and(binds_display)
}

/// [`display_bound_vertical`] once the formula being read has ended: asked of the mode around it.
pub fn display_bound_vertical_outside_formula() -> bool {
  let around = mode_binding_frame(0).and_then(|formula| mode_binding_frame(formula + 1));
  around.is_some_and(|frame| {
    binds_display(frame)
      || matches!(value_in_frame("BOUND_MODE", frame),
        Some(Stored::String(mode)) if arena::with(mode, |mode| mode.ends_with("vertical")))
  })
}

/// The innermost stack frame from `first` outwards that binds `BOUND_MODE`.
fn mode_binding_frame(first: usize) -> Option<usize> {
  (first..undo_depth()).find(|&frame| is_value_bound("BOUND_MODE", Some(frame)))
}

/// Whether the mode-less environment whose frame is `frame` was begun in vertical mode ([`DISPLAY_BOUND`]).
fn binds_display(frame: usize) -> bool {
  is_value_bound(DISPLAY_BOUND, Some(frame))
    && matches!(
      value_in_frame(DISPLAY_BOUND, frame),
      Some(Stored::Bool(true))
    )
}

/// The frame value beside a vertical mode in which a binding digests a line TeX builds as an `\hbox` ([`in_hbox_line`]).
pub const HBOX_LINE: &str = "lx@hbox@line";

/// Whether the innermost mode is that of such a line: not of a box begun inside it, but of a mode-less environment's
/// body there, which reads the line's own ([`DISPLAY_BOUND`]).
pub fn in_hbox_line() -> bool {
  (0..undo_depth())
    .find(|&frame| {
      is_value_bound("BOUND_MODE", Some(frame)) && !is_value_bound(DISPLAY_BOUND, Some(frame))
    })
    .is_some_and(|frame| is_value_bound(HBOX_LINE, Some(frame)))
}

/// Begin processing in `mode`; one of "text", "display-math" or "inline-math".
/// This also begins a new level of grouping and switches to a font
/// appropriate for the mode.
/// If `noframe` is true, skip pushing a stack frame (e.g. for \begin{document}).
/// Perl: sub beginMode (Stomach.pm lines 474-517)
pub fn begin_mode(mode: &str) -> Result<()> { begin_mode_opt(mode, false) }
/// Like `begin_mode`, but with an explicit `noframe` option.
/// When `noframe` is true, no stack frame is pushed (the caller already did bgroup).
pub fn begin_mode_opt(mode: &str, noframe: bool) -> Result<()> {
  begin_mode_for(mode, noframe, &[])
}
/// [`begin_mode_opt`] for an environment whose begin code TeX finds under one of `names`.
pub(crate) fn begin_mode_for(mode: &str, noframe: bool, names: &[Token]) -> Result<()> {
  if let Some(bound_mode) = bindable_mode(mode) {
    // Perl #2798: beginning a vertical or display-math mode ends the current
    // paragraph first (leaveHorizontal), UNLESS the *user* mode is an inline
    // form (inline_internal_vertical / inline_math) — inline blocks must not
    // break the surrounding paragraph. `leave_horizontal` is itself a no-op
    // unless mid-paragraph (MODE==horizontal), so this only fires when a
    // vertical/display construct is encountered inside a paragraph.
    let is_display = bound_mode.starts_with("display");
    let is_vertical = is_display || bound_mode.contains("vertical");
    let is_inline = mode.contains("inline");
    if is_display {
      // tex.web §1145 `init_math`: a display ends the paragraph by `line_break`, never by the `\par` meaning, which
      // Perl expands here (Stomach.pm:501, :436-446; OXIDIZED_DESIGN_DIVERGENCES #1206; witness 2106.02379).
      leave_horizontal_with(T_CS!("\\lx@normal@par"))?;
    } else if is_vertical && !is_inline {
      leave_horizontal()?;
    }
    if !noframe {
      push_stack_frame(false); // Effectively bgroup
    }
    // Diagnostic: tracking who binds BOUND_MODE during raw .sty load
    // (gated by LXML_TRACE_BOUND_MODE env var to avoid noise in normal runs).
    // See project_explsyntax_midload.md memory for the active investigation.
    if *TRACE_BOUND_MODE {
      eprintln!(
        "[trace] begin_mode_opt mode={mode} noframe={noframe} bound_mode={bound_mode}\n{}",
        std::backtrace::Backtrace::force_capture()
      );
    }
    let prevbound = lookup_string_from_sym(crate::pin!("BOUND_MODE"));
    // Perl: $STATE->assignValue(BOUND_MODE => $mode, 'local');
    assign_frame_value("BOUND_MODE", arena::pin(bound_mode));
    // tex.web §211's inner sign, kept as a frame-bound flag: a FRAMED mode
    // switch is a box or math interior (`\hbox`/`\vbox`/`\parbox`/minipage,
    // `$…$`), where `\ifinner` is true; display math is positive `mmode`
    // (outer); the document body's frameless `internal_vertical` and plain
    // `{…}` groups bind nothing, so the main galley stays outer. The mode
    // STRINGS serve both galley and box (`internal_vertical`), so `\ifinner`
    // on them said inner at the body top after `\par` — paracol.sty:1996
    // `\ifinner\@parmoderr` (tidyres); Perl identical. The binding is
    // undone with the frame at `end_mode`. Guard:
    // `perfect_kernel_batch54::ifinner_is_the_box_frame_sign`.
    if !noframe {
      assign_frame_value_sym(crate::pin!("INNER_BOX"), bound_mode != "display_math");
    }
    set_mode_from(bound_mode, &prevbound)?;
    // Perl Stomach.pm lines 527-530: inject \everymath or \everydisplay tokens
    // Display math gets \everydisplay, inline math gets \everymath (not both). Perl reads them
    // only when they are registers (`$ereg->isRegister`), quietly: a package that redefines
    // `\everymath` as a macro does not warn at every formula.
    // Only on a change of the bound mode (Stomach.pm:514; tex.web §1145, at `$$`, never inside the display): AMS-TeX's
    // `\multline` binds display math in its display (math0409607, math9906120).
    if prevbound != bound_mode && bound_mode.contains("math") {
      let is_display = bound_mode == "display_math";
      let reg_name = if is_display {
        "\\everydisplay"
      } else {
        "\\everymath"
      };
      if let Some(RegisterValue::Tokens(toks)) = lookup_register_quiet(reg_name) {
        let toks = toks.unlist();
        // (left out for this display alone, the register kept: a `$$` nested in it runs the list; KNOWN_PERL_ERRORS 1781)
        if !toks.is_empty() && !(is_display && begin_code::opens_inline_math(names)) {
          gullet::unread(Tokens::new(toks));
        }
      }
    }
    Ok(())
  } else {
    Warn!("unexpected", mode, s!("Cannot enter {mode} mode"));
    Ok(())
  }
}
/// End processing in `mode`; an error is signalled if `stomach` is not
/// currently in `mode`.  This also ends a level of grouping.
/// Perl: sub endMode (Stomach.pm lines 522-541)
pub fn end_mode(mode: &str) -> Result<()> { end_mode_opt(mode, false) }
/// Like `end_mode`, but with an explicit `noframe` option.
/// When `noframe` is true, executeBeforeAfterGroup is run but the stack frame is not popped.
pub fn end_mode_opt(mode: &str, noframe: bool) -> Result<()> {
  if let Some(bound_mode) = bindable_mode(mode) {
    // Perl Stomach.pm L527-528:
    //   if ((!$STATE->isValueBound('BOUND_MODE', 0))     # Last stack frame was NOT a mode switch
    //     || ($STATE->lookupValue('BOUND_MODE') ne $mode))  # OR switch to a different mode
    // Strict Perl-faithful: error if BOUND_MODE is not bound on the top
    // frame, OR if its value doesn't match the mode being closed. (Earlier
    // versions of this file used a lax value-only check as a workaround
    // for the 1112.6246 halign frame-balance issue, since fixed in
    // d162803d2.)
    let current_bound = lookup_string_from_sym(crate::pin!("BOUND_MODE"));
    let bound_on_top = is_value_bound("BOUND_MODE", Some(0));
    let make_mode_error = || {
      // Perl Stomach.pm:550: Error('unexpected', $CURRENT_TOKEN, $self,
      //   "Attempt to end mode $mode", currentFrameMessage($self)) — where
      // $mode is the BOUND (bindable) mode, and currentFrameMessage is a
      // SEPARATE detail (added at the call sites below). The earlier Rust
      // wording ("...mode `X` in `Y`") was not Perl-faithful.
      let message = s!("Attempt to end mode {}", bound_mode);
      let category = match get_current_token() {
        Some(ref token) => token.to_string(),
        None => String::from("mode"),
      };
      (category, message)
    };
    if !bound_on_top || current_bound != bound_mode {
      // Last stack frame was NOT a mode switch, or was a switch to a different mode.
      // Perl: Don't pop if there's an error; maybe we'll recover?
      if *TRACE_BOUND_MODE {
        let cur_tok = get_current_token()
          .map(|t| t.to_string())
          .unwrap_or_default();
        eprintln!(
          "[trace] end_mode ERROR: mode={mode} cur_tok={cur_tok} bound_on_top={bound_on_top} current_bound={current_bound} depth={}\n  {}\n{}",
          get_frame_depth(),
          current_frame_message(),
          std::backtrace::Backtrace::force_capture()
        );
      }
      let (category, message) = make_mode_error();
      Error!("unexpected", category, &message, current_frame_message());
    } else {
      // Perl: leaveHorizontal_internal($self) if $mode =~ /vertical$/;
      if bound_mode.ends_with("vertical") {
        leave_horizontal_internal();
      }
      if noframe {
        // No pop, but at least do beforeAfterGroup
        execute_before_after_group()?;
      } else if in_group_of_begin() {
        end_environment_in_open_group(0)?;
      } else if current_frame_locked() {
        // After `leave_horizontal_internal` the only frame left is the LOCKED
        // bottom frame — there is no mode-switch frame to pop, so
        // `pop_stack_frame` → `pop_frame` would FATAL ("pop last locked stack
        // frame"). This happens on a STRAY mode-ender with no matching begin:
        // e.g. `$Proof.$ … \quad \endproof` (no `\begin{proof}`) leaves
        // BOUND_MODE bound on the bottom frame, so the value-guard above passes
        // but the pop is illegal. Emit a recoverable Error and DON'T pop (Perl's
        // "maybe we'll recover" intent — Perl completes such papers; Rust used
        // to crash). Note the check is HERE (after `leave_horizontal_internal`,
        // which can repack a horizontal frame that legitimately becomes the
        // pop target — e.g. a normal document's `\end{document}`), not at the
        // value-guard above. Witness 1703.05010 (svjour3 + bare `\endproof`).
        let (category, message) = make_mode_error();
        Error!("unexpected", category, &message);
      } else {
        pop_stack_frame(false)?;
      }
    }
  } else {
    Warn!("unexpected", mode, s!("Cannot end {mode} mode"));
  }
  Ok(())
}

thread_local! {
  // Re-entrancy guard so `\everypar`'s own digestion can't recursively re-fire it.
  static EVERYPAR_FIRING: Cell<bool> = const { Cell::new(false) };
  // How many paragraphs were begun or ended so far: where TeX runs its page builder (tex.web §1091, §1094).
  static PARAGRAPH_COUNT: Cell<u64> = const { Cell::new(0) };
  // How many isolated argument digestions (`digest(tokens)`) are open, with
  // `digest_next_body` resetting the count to 0 for the list it captures.
  // tex.web §1091 `new_graf` fires `\everypar` when a *list* — the main
  // vertical list or a `\vbox`'s internal one — starts a paragraph; a
  // constructor's digested `{}` argument is macro-parameter text that TeX
  // never typesets as such, so a paragraph "started" while reverting it is
  // not a `new_graf`. An armed `\everypar` (latex.ltx `\@afterheading`'s
  // `{\setbox\z@\lastbox}`, left by ltugboat.cls:1214 `\aftergroup
  // \@afterheading` in `\@maketitle`) used to fire inside
  // `\@@numbered@section`'s *type* argument and revert into it as
  // `{}section` — counter `\c@{}section`, tag `ltx:{}section` (lazylist,
  // parnotes; guard
  // `perfect_kernel_batch54::everypar_does_not_fire_inside_a_constructor_argument`).
  static ARG_DIGEST_DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// RAII bookkeeping for `ARG_DIGEST_DEPTH`: restores the saved depth on
/// drop, so early `?` returns inside a digestion loop cannot leave the count
/// skewed.
struct ArgDigestScope(u32);

impl ArgDigestScope {
  /// Enter an isolated argument digestion (depth + 1).
  fn enter_argument() -> Self {
    let saved = ARG_DIGEST_DEPTH.with(|d| d.replace(d.get() + 1));
    ArgDigestScope(saved)
  }

  /// Enter a body capture: the captured material is a list of its own
  /// (a box, an environment body), so `new_graf` applies again inside it.
  fn enter_body() -> Self {
    let saved = ARG_DIGEST_DEPTH.with(|d| d.replace(0));
    ArgDigestScope(saved)
  }
}

impl Drop for ArgDigestScope {
  fn drop(&mut self) { ARG_DIGEST_DEPTH.with(|d| d.set(self.0)); }
}

/// Fire `\the\everypar` when a paragraph enters horizontal mode, the way tex.web's
/// `new_graf` (background/tex.web L21117) does `begin_token_list(every_par)`.
///
/// Guarded two ways, because LaTeXML's `\everypar` is not TeX's:
/// * `\everypar` is empty for most paragraphs (`\begin{document}` clears it — see
///   `latex_constructs/sect02.rs`), so this is a cheap early return except where a document or
///   package populates it (algorithm2e line numbering sets `\everypar`→`\algocf@everypar`→`\nl`
///   inside a listing; a preamble chain such as arabicore's keeps its own hook there).
/// * We fire ONLY in the document body. In the preamble the list holds
///   latex.ltx:9137's `\@nodocument` ("Missing \begin{document}"); `\begin{document}`
///   lets `\@nodocument`→`\relax`, so "document started" is exactly that test.
///
/// The digested boxes are pushed to the current box list BEFORE the triggering box
/// (the caller `extend_box_list`s that after), so `\nl`'s tag lands at the head of
/// the listingline. Errors are swallowed (this rides the infallible mode-switch
/// path); a genuine fatal is re-detected at the next digest-loop checkpoint.
fn fire_everypar() {
  let Some(toks) = pending_everypar() else {
    return;
  };
  struct ResetEverypar;
  impl Drop for ResetEverypar {
    fn drop(&mut self) { EVERYPAR_FIRING.with(|f| f.set(false)); }
  }
  EVERYPAR_FIRING.with(|f| f.set(true));
  let _guard = ResetEverypar;
  if let Ok(digested) = digest(toks) {
    // A List box is unwound (flattened) on absorption, so `\nl`'s tag-whatsit runs
    // inline in the current listingline rather than under a wrapper.
    push_box_list(digested);
  }
}

/// The `\everypar` a paragraph started here would fire (see `fire_everypar` for
/// the two guards), or `None`.
fn pending_everypar() -> Option<Tokens> {
  if EVERYPAR_FIRING.with(|f| f.get()) || ARG_DIGEST_DEPTH.with(|d| d.get()) > 0 {
    return None;
  }
  // tex.web §1091: `new_graf` runs the every_par slot, whatever `\everypar` means now. Under
  // LaTeX that slot is the para hook, which runs the register latex.ltx:9070 allocated, named by
  // number (:9072-9077) — `\lx@para@everypar` (latex_constructs_rust_only.rs) — so a package's
  // `\def\everypar` (rlbicig.sty:62-64, witness: montex manual) or `\let\everypar\othertoks`
  // leaves it in place. Without LaTeX there is no document body (the `\@nodocument` test below),
  // so nothing fires.
  let register = lookup_register_definition(&T_CS!("\\lx@para@everypar"))?;
  let Some(RegisterValue::Tokens(toks)) = register.value_of(Vec::new()) else {
    return None;
  };
  if toks.is_empty() {
    return None; // empty \everypar — the normal body paragraph
  }
  // Skip the preamble/kernel-load para-hook \everypar (see doc comment).
  if !x_equals(&T_CS!("\\@nodocument"), &T_CS!("\\relax")) {
    return None;
  }
  Some(toks)
}

/// tex.web §1090-1091: a character in vertical mode is backed up (`back_input`)
/// and `new_graf` inserts `\everypar` IN FRONT of it, so the paragraph hook reads
/// the very token that started the paragraph, its catcode already fixed.
/// syntax.sty:264-274's grammar relies on it — `\everypar{…\catcode`\<\active
/// \gr@implitem}` whose `\gr@implitem<#1> #2 ` then reads the catcode-12 `<`
/// that began the line; digesting `\everypar` beside an already-absorbed `<` left
/// the macro nothing to match (`¡ab¿`). Returns whether it backed the token up: the
/// mode is horizontal, and `\everypar` then `token` are the next input.
/// `\indent`/`\noindent` unread `\everypar` after their listed indent box
/// ([`enter_horizontal_listed_indent`]); other paragraph starters (constructors,
/// `\leavevmode`) still fire it in place (`fire_everypar`). OXIDIZED_DESIGN #267; guard
/// `perfect_kernel_batch56::everypar_reads_the_token_that_started_the_paragraph`.
fn back_input_for_new_graf(token: Token) -> bool {
  if !mode_ends_with("vertical") {
    return false;
  }
  let Some(toks) = pending_everypar() else {
    return false;
  };
  assign_value_inplace_sym(crate::pin!("MODE"), crate::pin!("horizontal"));
  mark_paragraph_start(true);
  gullet::unread_one(token);
  gullet::unread(toks);
  true
}

/// tex.web §1090: the commands that, met in vertical mode, are backed up while `new_graf` (§1091) puts `\everypar`
/// in front of them, as a character is ([`back_input_for_new_graf`]) — `hskip` (`\hskip`, `\hfil`, `\hfill`, `\hss`,
/// `\hfilneg`), `un_hbox` (`\unhbox`, `\unhcopy`, and `\leavevmode`, plain's and LaTeX's `\unhbox\voidb@x`), `vrule`,
/// `char_num`, `accent`, `discretionary` (`\-`), `ex_space` (`\ `), `valign`, `no_boundary`. A hook that opens a box
/// for the paragraph's material — a Maple session transcript's `\everypar{\setbox0=\hbox\bgroup}`, closed by its
/// active end of line (`\leavevmode\egroup\box0\par`) — then holds the command too; digested in place, ahead of the
/// command's own mode switch, it left the box's group under the paragraph's ("Attempt to close a group that switched to
/// mode horizontal" at every line opening with a space, gr-qc9505014: 100 errors and a Fatal). `\indent`/`\noindent`
/// (`start_par`) list their indent box first ([`enter_horizontal_listed_indent`]); math shift and the constructors keep
/// the in-place hook ([`fire_everypar`]), as does the rule a `\leaders` reads. Matched by the definition's own name, so
/// a `\let` copy is the same command.
/// Guard `perfect_kernel_batch80a::everypar_box_holds_a_line_opened_by_a_control_space`.
fn starts_new_graf(cs: &Token) -> bool {
  mode_ends_with("vertical")
    && cs.with_str(|name| {
      matches!(
        name,
        "\\hskip"
          | "\\hfil"
          | "\\hfill"
          | "\\hss"
          | "\\hfilneg"
          | "\\unhbox"
          | "\\unhcopy"
          | "\\leavevmode"
          | "\\vrule"
          | "\\char"
          | "\\accent"
          | "\\discretionary"
          | "\\-"
          | "\\ "
          | "\\valign"
          | "\\noboundary"
      )
    })
    // the rule `\leaders` reads is a rule specification, not a command (tex.web §1078, §1084: `scan_box` reads it, and
    // it starts no paragraph); `\leaders` marks it (tex_box.rs)
    && !lookup_bool("lx@leaders@rule")
}

/// The paragraphs begun or ended so far: a binding compares two readings to tell whether TeX's page builder ran between
/// them (REVTeX's grid turns the columns there, not at its command: latex_constructs `note_column_turned`).
pub fn paragraph_count() -> u64 { PARAGRAPH_COUNT.with(Cell::get) }

/// Sets the count back past the paragraphs of a float, an internal list of its own.
pub fn set_paragraph_count(count: u64) { PARAGRAPH_COUNT.with(|c| c.set(count)); }

/// Counts a paragraph's beginning or end ([`paragraph_count`]); one in a box, a footnote or a margin note runs no page
/// builder (tex.web §1091 `if nest_ptr=1 then build_page`).
pub fn count_paragraph() {
  if !lookup_bool_sym(crate::pin!("INNER_BOX")) {
    PARAGRAPH_COUNT.with(|c| c.set(c.get() + 1));
  }
}

/// Switch to horizontal mode without stacking the mode.
/// Can only switch from vertical|internal_vertical to horizontal.
/// Perl: sub enterHorizontal.
/// tex.web `new_graf` (L21117) fires `\everypar` here (`begin_token_list`).
pub fn enter_horizontal() { enter_horizontal_graf(true, true) }

/// [`enter_horizontal`] for `\noindent` and `\indent`: a paragraph whose indent box, if any, is on the list — none for
/// `\noindent` (tex.web §1091 `new_graf(false)`), `\indent`'s own whatsit — with `\everypar` read after it.
pub fn enter_horizontal_listed_indent() { enter_horizontal_graf(false, true) }

/// [`enter_horizontal`] without `\everypar`, as Perl's `enterHorizontal` (Stomach.pm:422-433): the paragraph of a
/// box LaTeX resets `\everypar` in, a float's caption (`PBoxContents`; latex.ltx `\@floatboxreset` → `\@setminipage`
/// leaves only `\@minipagefalse` there), where a hook an enclosing list armed — aasms4's `\references`, whose
/// paragraphs are entries — does not run.
pub fn enter_horizontal_without_everypar() { enter_horizontal_graf(true, false) }

fn enter_horizontal_graf(implicit_indent: bool, everypar: bool) {
  let mode = lookup_mode();
  if arena::with(mode, |mode| mode.ends_with("vertical")) {
    assign_value_inplace_sym(crate::pin!("MODE"), crate::pin!("horizontal"));
    mark_paragraph_start(implicit_indent);
    count_paragraph();
    if everypar && implicit_indent {
      fire_everypar();
    } else if everypar && let Some(toks) = pending_everypar() {
      // `\indent`/`\noindent` (tex.web §1088 `start_par`): `new_graf` lists the indent box, if any, and THEN
      // `begin_token_list(every_par)`, so the hook is the next input, read after the command — its whatsit precedes
      // the hook's material, and `\noindent` finds the paragraph it marks `ltx_noindent` (digested here, the hook's
      // text opened the `ltx:p` first and the class was lost). Repro block-model/noindent_class_survives_everypar.
      gullet::unread(toks);
    }
  } else if arena::with(mode, |mode| {
    !mode.ends_with("horizontal") && !mode.ends_with("math")
  }) {
    // Perl L420-422: warn on unexpected mode
    Warn!(
      "unexpected",
      "enterHorizontal",
      s!(
        "Unexpected mode '{}' for enterHorizontal",
        arena::to_string(mode)
      )
    );
  }
  // else: already horizontal or math — fine
}

/// Resume vertical mode by executing \par, in TeX-like fashion.
/// Perl: sub leaveHorizontal
pub fn leave_horizontal() -> Result<()> { leave_horizontal_with(T_CS!("\\par")) }

fn leave_horizontal_with(par: Token) -> Result<()> {
  if lookup_mode() == crate::pin!("horizontal")
    && arena::with(
      lookup_string_sym_from_sym(crate::pin!("BOUND_MODE")),
      |bound| bound.ends_with("vertical"),
    )
  {
    // This needs to be an invisible, and slightly gentler, \par
    assign_value("INTERNAL_PAR", true, Some(Scope::Local));
    if matches!(lookup_meaning(&par), Some(Stored::Expandable(_))) {
      // tex.web §1094 `head_for_vmode`: TeX backs the vertical command up and
      // inserts `\par` in front of it, so a redefined `\par` runs its WHOLE
      // body before the command reads its arguments. `invoke_token` stops at
      // the macro's first primitive and leaves the rest in the gullet, where
      // `\vskip`'s glue scan read it: syntax.sty:264-273's grammar `\par`
      // (`\parshape…\@@par \catcode`\<12 \everypar{…}`) lost `\@@par` to the
      // scan ("Missing number"), and the glue's stray digit then started a
      // paragraph that fired the re-armed `\everypar`, whose `\gr@implitem`
      // never found its catcode-12 `<` (2605.07451: `\grammarShrink` =
      // `\vspace` between productions). The body is read from a mouth of its
      // own, in no group (its assignments stand), and invoked against the
      // CURRENT box list, so `\@@par`'s repack still sees the paragraph and
      // the vertical-mode `\par` whatsit stays a bare paragraph boundary. The
      // one departure from §1094: a body that reads past its own end finds
      // end of input here, not the vertical command behind it.
      gullet::reading_from_mouth(Mouth::default(), || {
        gullet::unread(Tokens!(par));
        let stashed_before = fatal_stashed();
        while let Some(token) = gullet::read_x_token(Some(true), false, None)? {
          check_timeout()?;
          // (a Fatal stashed while it was read ends it: `fatal_stashed`)
          if stashed_while_read(stashed_before)? {
            break;
          }
          let invoked = invoke_token(&token)?;
          extend_box_list(invoked);
          if stashed_while_read(stashed_before)? {
            break;
          }
        }
        Ok(())
      })?;
    } else {
      let par_result = invoke_token(&par)?;
      push_box_list_vec(par_result);
    }
    assign_value("INTERNAL_PAR", false, Some(Scope::Local));
  }
  Ok(())
}

/// Resume vertical mode internally: reset mode without firing \par.
/// Used within argument digestion, e.g. endMode for vertical modes.
/// Perl: sub leaveHorizontal_internal
pub fn leave_horizontal_internal() {
  if lookup_mode() != crate::pin!("horizontal") {
    return;
  }
  let bound = lookup_string_sym_from_sym(crate::pin!("BOUND_MODE"));
  if arena::with(bound, |bound| bound.ends_with("vertical")) {
    repack_horizontal();
    assign_value_inplace_sym(crate::pin!("MODE"), bound);
  }
}

/// Resume the bound vertical mode after a paragraph on a list that is not the current one: [`leave_horizontal_internal`]
/// without its repacking.
pub fn resume_bound_mode() {
  let bound = lookup_string_sym_from_sym(crate::pin!("BOUND_MODE"));
  if lookup_mode() == crate::pin!("horizontal")
    && arena::with(bound, |bound| bound.ends_with("vertical"))
  {
    assign_value_inplace_sym(crate::pin!("MODE"), bound);
  }
}

/// Repack recently digested horizontal items into single horizontal List.
/// Note that TeX would have done paragraph line-breaking, resulting in essentially
/// a vertical list.
/// Perl: sub repackHorizontal (Stomach.pm lines 440-454)
pub fn repack_horizontal() { repack_paragraph(false) }

/// tex.web §1096 `end_graf`, for an explicit `\par`: the paragraph ends and its material goes on the vertical list as
/// its line ([`repack_horizontal`]). A paragraph that holds nothing still makes a line — `\leavevmode\par` an indent box
/// alone, which `\lastbox` takes and `\unskip` cannot reach past (Rust kept nothing, so `\vskip3pt
/// \leavevmode\par\unskip` removed the `\vskip`) — unless it is null: no indent box and nothing listed
/// (`\noindent\par`, `\indent\setbox0\lastbox\par`; `ParagraphStart`). Only spaces are kept out of the line (Perl
/// `repackHorizontal`: they would make an empty `ltx:p`), so it absorbs to nothing; the sizing pass gives it a line's
/// height (font.rs). Every `\par` that `leave_horizontal` inserts only repacks: before a block LaTeXML sets apart (a
/// minipage), where TeX's paragraph goes on, and also TeX's own §1094 `head_for_vmode` `\par` (`\vskip`, `\hrule`,
/// `\unvbox` in a paragraph), which does end it — residual: `\vbox{\leavevmode\vskip3pt\hbox{B}}` is 9.83pt high, TeX
/// 15pt. The end of a box's contents (`leave_horizontal_internal`, §1085) only repacks too. Residual: LaTeX's `\par`
/// (`\para_end:`, latex.ltx:9088) `\unskip`s first, so `\noindent\hfill\par` is null there too; here it makes a line.
pub fn end_graf() { repack_paragraph(true) }

fn repack_paragraph(end_graf: bool) {
  let in_float = lookup_bool_sym(crate::pin!("lx@in@float"));
  let mut stomach = stomach_mut!();
  // `\par` in a box ends its paragraph, a list of its own (§1091, §1096): the boxes above are none of it, and a null
  // one makes no line (0805.0686 rebuilds an `\halign` cell by cell in paragraphs). A character just above the start is
  // the paragraph's: `\#`, `\&` and `~` list theirs before the mode changes (2506.15211).
  let mut floor = 0;
  if let Some(start) = stomach.paragraph_start
    && end_graf
    && !start.in_group
    && lookup_bool_sym(crate::pin!("INNER_BOX"))
  {
    let above = stomach.box_list.iter().take(start.index).rev();
    let is_character =
      |item: &&Digested| matches!(item.data(), DigestedData::TBox(_)) && !prints_nothing(item);
    let characters = above.take_while(is_character);
    floor = start.index - characters.count().min(start.index);
    let mut own = stomach.box_list.iter().skip(floor);
    if !start.implicit_indent && own.all(is_list_tail_transparent) {
      return;
    }
  }
  let mut para: Vec<Digested> = Vec::new();
  let mut keep = false;

  loop {
    let should_pop = if stomach.box_list.len() <= floor {
      false
    } else if let Some(item) = stomach.box_list.last() {
      let of_a_line = is_of_a_line(item);
      let (is_horiz_family, is_plain_horizontal) = (of_a_line.is_some(), of_a_line == Some(true));
      // In its line whatever its own mode (`in_hlist`, tex.web §1076): a note, an inline minipage (`digest_to_whatsit`),
      // what `\unhbox` put here (tex_box.rs `hlist_of`; 2605.11712, 2605.31228) — while in this paragraph: a box that
      // `\lastbox` took is no item of the next. (Not every item: `\caption` lists its block without ending the paragraph.)
      let own_item = stomach
        .paragraph_start
        .is_some_and(|start| stomach.box_list.len() > start.index);
      // (and in a float a tabular in the paragraph another box began, whose lines are its rows)
      let later_box = in_float
        && stomach
          .paragraph_start
          .is_some_and(|start| stomach.box_list.len() > start.index + 1);
      let in_line =
        item.get_property_bool("in_hlist") || later_box && item.get_property_bool("in_paragraph");
      if is_horiz_family || (own_item && in_line) {
        // (nor does a penalty, or what TeX lists between two boxes of a float and prints nothing: 1503.07490)
        if !is_plain_horizontal
          || !(item.get_property_bool("isSpace")
            || item.get_property_bool("isPenalty")
            || in_float && prints_nothing(item))
        {
          keep = true;
        }
        true
      } else {
        false
      }
    } else {
      false
    };

    if should_pop {
      para.push(stomach.box_list.pop().unwrap());
    } else {
      break;
    }
  }

  // Items were popped in reverse order, so reverse them back
  para.reverse();
  // tex.web §816 `line_break`: a glue that ends the paragraph goes, so a note before it ends the line (elsewhere the
  // paragraph's element drops it, or keeps it as Perl does: a `\bibitem`'s text).
  if end_graf
    && let [.., item, glue] = para.as_slice()
    && item.get_property_bool("in_hlist")
    && matches!(glue.data(), DigestedData::TBox(_))
    && glue.get_property_bool("isSpace")
  {
    para.pop();
  }
  // Run off the bottom of a text group's list: Perl's pop goes on to the group's open-brace box, which is no space, so
  // the paragraph is kept (`x{\phantom{Ca}\par Cb}`; 2410.06985 `\node{\phantom{Cpd}\\…}`) — unless the group added
  // only spaces, glue and kerns (1602.08755 `x\footnotesize{⏎`): no box, so nothing that gives x's line, the one line
  // TeX makes, height or depth (§816 deletes a final glue; a kern stays, a float's penalty has no size).
  if !keep
    && stomach.box_list.is_empty()
    && stomach.paragraph_start.is_some_and(|start| start.in_group)
    && !para
      .iter()
      .all(|item| adds_no_line_material(item) || in_float && prints_nothing(item))
  {
    keep = true;
  }

  // A paragraph that kept nothing but owns the list's tail (no vertical-mode item of its own stands for its line),
  // unless it is null: begun by `\noindent` with nothing in it (§1096 `head=tail`). A text group's list owns no line:
  // its paragraph's line is in the list outside the group (`\vbox{x{ \par}}` is 4.31pt high).
  let empty_line = !keep
    && end_graf
    && stomach.paragraph_start.is_some_and(|start| {
      !start.in_group
        && stomach.box_list.len() <= start.index
        && (start.implicit_indent || !para.iter().all(is_list_tail_transparent))
    });
  if in_float
    && !keep
    && let Some(before) = stomach.box_list.last()
  {
    crate::line_breaks::note_dropped_glue(before, &para);
  }
  if keep || empty_line {
    let mut list = List::new(if keep { para } else { Vec::new() });
    list.mode = Some(TexMode::Text); // "horizontal" in Perl
    // Perl: List(@para, mode => 'horizontal') — set mode property string
    // This is needed for compute_boxes_size vertical layout to detect paragraph Lists
    list.set_property("mode", Stored::String(pin!("horizontal")));
    // Perl #2798 (S4): a finished paragraph List records BOTH the fill width
    // (\hsize) and the \baselineskip, so the sizing pass (compute_boxes_size)
    // can line-break and stack with the right inter-line spacing.
    //   $list->setProperty(width    => LookupDimension('\hsize'));
    //   $list->setProperty(baseline => LookupDimension('\baselineskip', 1));
    if let Some(hsize) = lookup_dimension("\\hsize") {
      list.set_property("width", hsize);
    }
    if let Some(baseline) = lookup_dimension("\\baselineskip") {
      list.set_property("baseline", baseline);
    }
    if let Some(size) = lookup_font().and_then(|font| font.get_size()) {
      list.set_property(
        crate::document::LINE_SIZE,
        Stored::Float(crate::common::float::Float(size)),
      );
    }
    // (the box that began it stands before it, its own mode vertical: its first line, and a float's, counts from it)
    let own_box = (stomach.paragraph_start)
      .is_none_or(|start| stomach.box_list.len() > start.index)
      && stomach.box_list.last().is_some_and(stands_in_a_paragraph);
    if own_box {
      list.set_property(crate::line_breaks::AFTER_A_BOX, true);
    }
    stomach.box_list.push(Digested::from(list));
  }
}

pub fn new_local_box_list() {
  let mut buffer = Vec::new();
  let mut stomach = stomach_mut!();
  // Guard the OTHER aberrant accumulation path: the boxing stack. When a loop
  // builds *inside* boxes (`\setbox`/`\hbox`), each nesting suspends the partial
  // outer list here and opens a fresh `box_list`; an unbounded `\hbox{\hbox{…}}`
  // nest grows this stack without ever touching the byte/cycle guards on the
  // (small, innermost) `box_list`. A depth cap is O(1) and safe — no real
  // document nests boxes anywhere near this deep (typical depth is tens; the
  // math0102053 line-drawing loop sits at 13). Platform-independent, fires long
  // before any RSS/OOM ceiling.
  if stomach.localized_box_list.len() > STOMACH_BOXING_DEPTH_CAP
    && stomach.pending_cycle_fatal.is_none()
  {
    stomach.pending_cycle_fatal = Some((
      ErrorCategory::MemoryBudget,
      s!(
        "Boxing-stack runaway: box nesting depth exceeded {} \
         (unbounded \\hbox/\\setbox nesting)",
        STOMACH_BOXING_DEPTH_CAP
      ),
    ));
  }
  std::mem::swap(&mut stomach.box_list, &mut buffer);
  let paragraph_start = stomach.paragraph_start.take();
  stomach.localized_box_list.push(SuspendedList {
    list: buffer,
    paragraph_start,
    closer: None,
    in_formula: false,
    vertical: mode_ends_with("vertical"),
  });
}

/// Hard cap on box-nesting depth (the `localized_box_list` boxing stack). No
/// real document nests `\hbox`/`\setbox` more than tens deep; a runaway nest
/// grows this without bound while the per-level `box_list` stays small, evading
/// the byte/cycle guards. Platform-independent.
const STOMACH_BOXING_DEPTH_CAP: usize = 100_000;
pub fn expire_local_box_list() -> Vec<Digested> {
  let mut stomach = stomach_mut!();
  let SuspendedList {
    list: mut buffer,
    paragraph_start,
    ..
  } = stomach.localized_box_list.pop().unwrap_or_default();
  std::mem::swap(&mut stomach.box_list, &mut buffer);
  stomach.paragraph_start = paragraph_start;
  buffer
}

/// The depth of the box lists suspended by [`new_local_box_list`] and of the boxing stack: a mark for
/// [`unwind_box_lists_to`].
pub fn box_lists_mark() -> (usize, usize) {
  let stomach = stomach!();
  (stomach.localized_box_list.len(), stomach.boxing.len())
}

/// Back to the box lists and boxing depth of `mark` ([`box_lists_mark`]), what was digested since discarded: the
/// lists a failed digestion left suspended (an `Err` leaves each `new_local_box_list` it was in unexpired) for a run
/// that is undone (sect05.rs `title_page_probe_run`).
pub fn unwind_box_lists_to(mark: (usize, usize)) {
  let mut stomach = stomach_mut!();
  while stomach.localized_box_list.len() > mark.0
    && let Some(parent) = stomach.localized_box_list.pop()
  {
    stomach.box_list = parent.list;
    stomach.paragraph_start = parent.paragraph_start;
  }
  stomach.boxing.truncate(mark.1);
}

/// Recover the boxes a failed `digest_next_body` left stranded, in document
/// order, and reset the accumulation stack.
///
/// `digest_next_body` accumulates into `box_list` (with outer levels suspended
/// on `localized_box_list`) and only hands them back via `expire_local_box_list`
/// on the SUCCESS path — so a mid-body Fatal drops every box digested during
/// that call. `digest_internal` is written to keep partial output after a
/// recoverable Fatal ("Perl finishDigestion L219-220: loop consuming input even
/// after errors"), but that intent was defeated whenever the failure landed in
/// the FIRST body: the caller's `boxes` was still empty, so the run produced a
/// 39-byte empty document instead of the text preceding the bad construct.
/// Witness arXiv:2508.07407 (ar5iv #556) — its whole document was lost, though
/// only one `\tikz` picture is pathological.
///
/// `drop_innermost` is for the runaway guards (`Stomach:Recursion`), where the
/// innermost level IS the pathology — a 50k-box repeating window. Salvaging it
/// would graft the garbage into the document, so drop that level and keep the
/// suspended outer ones, which is precisely "drop the offending construct, keep
/// the document". For every other recoverable Fatal the current level is honest
/// content and is kept.
///
/// Each level closes as the construct that opened it would ([`close_pending_list_as`]: a constructor's argument or
/// body as its whatsit, an `\author` as its frontmatter entry), innermost first; a level with no closer joins its
/// enclosing list (a body, a group). Returns the boxes and how many levels a construct closed.
pub fn salvage_pending_box_lists(drop_innermost: bool) -> (Vec<Digested>, usize) {
  let (mut acc, mut levels) = {
    let mut stomach = stomach_mut!();
    stomach.paragraph_start = None;
    (
      std::mem::take(&mut stomach.box_list),
      std::mem::take(&mut stomach.localized_box_list),
    )
  };
  if drop_innermost {
    acc.clear();
    // (the construct the runaway window was in goes with it)
    if let Some(innermost) = levels.last_mut() {
      innermost.closer = None;
      innermost.in_formula = false;
    }
  }
  // Refuse a salvage that is itself pathological. `drop_innermost` removes the
  // runaway level for the STOMACH box-cycle guard, where that level is the
  // pathology — but the GULLET cycle guard (`Timeout:Recursion`) fires on the
  // token stream, and there the bloated boxes can sit in the suspended outer
  // levels instead, so dropping the innermost does not bound anything.
  //
  // `STOMACH_CYCLE_ACTIVATE` is exactly the engine's own "no honest document
  // accumulates this many undrained boxes" line, so reuse it rather than invent
  // a second threshold: a salvage at or past it is runaway output, and handing
  // it to the builder is worse than handing over nothing. Measured on
  // arXiv:2605.25400, where an unbounded salvage turned a 9.7 s fatal into a
  // 120 s wall-clock timeout that wrote a ZERO-byte file — strictly worse than
  // the 39-byte stub it replaced. (Counted before any closer wraps a level.)
  if acc.len() + levels.iter().map(|level| level.list.len()).sum::<usize>()
    >= STOMACH_CYCLE_ACTIVATE
  {
    return (Vec::new(), 0);
  }
  // Unwind the suspended levels innermost-parent first, each time closing the level above and prefixing the parent's
  // own content, so the result stays in document order. (A closer may digest: no stomach borrow is held.) A list in a
  // formula that cannot hold paragraphs closes over what precedes its first paragraph end; that and the rest are
  // carried past every level of the formula and follow it ([`split_off_vertical_material`]).
  let outermost_formula = levels.iter().position(|level| level.in_formula);
  let mut carried = Vec::new();
  let mut closed = 0;
  while let Some(SuspendedList {
    list: mut parent,
    closer,
    vertical,
    ..
  }) = levels.pop()
  {
    if outermost_formula.is_some_and(|outermost| levels.len() >= outermost) && !vertical {
      let mut rest = split_off_vertical_material(&mut acc);
      rest.append(&mut carried);
      carried = rest;
    }
    if let Some(close) = closer {
      acc = close(acc);
      closed += 1;
      if vertical {
        for item in &acc {
          if let DigestedData::Whatsit(whatsit) = item.data()
            && whatsit.borrow().get_property_bool(SALVAGED)
          {
            whatsit.borrow_mut().set_property(SALVAGED_VERTICAL, true);
          }
        }
      }
    }
    parent.append(&mut acc);
    if outermost_formula == Some(levels.len()) {
      parent.append(&mut carried);
    }
    acc = parent;
  }
  (acc, closed)
}

/// The boxes a list in a formula hands on from its first box that ends the paragraph in TeX ([`ends_paragraph`]): a
/// formula holds no paragraphs (tex.web §1094: a `\par` in a box is ignored; §1047: in math it ends the formula), so
/// the list swallowed the text after an unfinished construct (2508.07005's `\xymatrix` in `align`, 2512.02946). A
/// salvaged math construct among them opens into what it digested ([`open_for_text`]).
fn split_off_vertical_material(boxes: &mut Vec<Digested>) -> Vec<Digested> {
  let Some(at) = boxes.iter().position(ends_paragraph) else {
    return Vec::new();
  };
  let mut rest = Vec::new();
  for item in boxes.split_off(at) {
    open_for_text(item, &mut rest);
  }
  rest
}

/// Whether a box ends the paragraph: a non-noop `\lx@normal@par`, a display, or a group, unfinished part or text
/// between two math shifts holding one; a finished box's own `\par`s are its own (OD #251).
fn ends_paragraph(item: &Digested) -> bool {
  if let DigestedData::List(list) = item.data()
    && !is_math_material(item)
    && !is_vertical_list(&list.borrow())
    && list.borrow().boxes.iter().any(ends_paragraph)
  {
    return true;
  }
  if let DigestedData::Whatsit(whatsit) = item.data() {
    let whatsit = whatsit.borrow();
    // (the box is a paragraph end by what built it, as `is_list_tail_transparent` reads it)
    if whatsit.get_definition().get_cs_name() == "\\lx@normal@par" {
      return !whatsit.get_property_bool("noop");
    }
    let part = if is_math_shift_text(&whatsit) {
      BoxOps::get_body(&*whatsit).ok().flatten()
    } else if whatsit.get_property_bool(SALVAGED) && !keeps_its_paragraphs(&whatsit) {
      match whatsit.properties.get(SALVAGED_PART) {
        Some(Stored::String(part)) if *part == pin!("body") => {
          BoxOps::get_body(&*whatsit).ok().flatten()
        },
        Some(Stored::String(part)) if *part == pin!("argument") => {
          whatsit.args.last().cloned().flatten()
        },
        _ => None,
      }
    } else {
      None
    };
    if part.is_some_and(|part| match part.data() {
      DigestedData::List(list) => list.borrow().boxes.iter().any(ends_paragraph),
      _ => ends_paragraph(&part),
    }) {
      return true;
    }
  }
  holds_display(item)
}

/// Whether a box is a display or holds one outside math (or in the text between two math shifts) and outside a
/// vertical list. A display interrupts the paragraph in TeX (tex.web §1145, `line_break(display_widow_penalty)`):
/// latex.ltx's displays and its and amsmath's display alignments are `$$` ([`is_display`]); a construct outside math
/// may wrap one (`\@@eqnarray`'s argument).
fn holds_display(item: &Digested) -> bool {
  match item.data() {
    DigestedData::Whatsit(whatsit) => {
      let whatsit = whatsit.borrow();
      is_display(&whatsit)
        || ((!whatsit.is_math() || is_math_shift_text(&whatsit))
          && !keeps_its_paragraphs(&whatsit)
          && (whatsit.args.iter().flatten().any(holds_display)
            || BoxOps::get_body(&*whatsit)
              .ok()
              .flatten()
              .is_some_and(|body| holds_display(&body))))
    },
    DigestedData::Alignment(alignment) => is_display_alignment(alignment),
    DigestedData::List(list) => {
      !is_math_material(item) && {
        let list = list.borrow();
        !is_vertical_list(&list) && list.boxes.iter().any(holds_display)
      }
    },
    _ => false,
  }
}

/// Whether a list was digested in a vertical mode: its paragraphs are its own.
fn is_vertical_list(list: &List) -> bool {
  matches!(list.properties.get("mode"), Some(Stored::String(mode))
    if arena::with(*mode, |mode| mode.ends_with("vertical")))
}

/// Whether a whatsit is a display: its definition begins display math (`{equation}`, `{displaymath}`), it began
/// display math outside math (`\lx@begin@display@math`, which begins its mode in its own code), or its alignment is a
/// display by itself ([`crate::alignment::ALIGNMENT_IS_DISPLAY`]: `eqnarray`, `align`). Not an inline math alignment
/// (`aligned`, `cases`, `array`).
fn is_display(whatsit: &crate::whatsit::Whatsit) -> bool {
  let display_math = pin!("display_math");
  whatsit
    .get_definition()
    .declared_mode()
    .and_then(|declared| declared.mode)
    .is_some_and(|mode| mode == display_math)
    || (!whatsit.is_math()
      && matches!(whatsit.properties.get("mode"), Some(Stored::String(mode)) if *mode == display_math))
    || matches!(whatsit.properties.get("alignment"), Some(Stored::Digested(alignment))
      if alignment.alignment_cell().is_some_and(is_display_alignment))
}

fn is_display_alignment(alignment: &RefCell<crate::alignment::Alignment>) -> bool {
  matches!(
    alignment
      .borrow()
      .get_property(crate::alignment::ALIGNMENT_IS_DISPLAY)
      .as_deref(),
    Some(Stored::Bool(true))
  )
}

/// Whether a whatsit is the text a `$` opened in math (`\lx@begin@inmath@text`, alias `$`), in a math alignment cell or
/// an `\lx@math@in@hbox` frame: restricted horizontal in TeX too, which ignores its `\par` (§1094), but the salvage reads
/// a stray `$` as the author's paragraphs, which follow the formula as text (2512.02946's items).
fn is_math_shift_text(whatsit: &crate::whatsit::Whatsit) -> bool {
  whatsit.get_definition().get_cs_name() == "\\lx@begin@inmath@text"
}

/// Whether a whatsit's paragraphs are its own: it was digested in a vertical mode, as declared (a `\parbox`) or as the
/// salvage found its unfinished part ([`SALVAGED_VERTICAL`]).
fn keeps_its_paragraphs(whatsit: &crate::whatsit::Whatsit) -> bool {
  whatsit.get_property_bool(SALVAGED_VERTICAL)
    || whatsit
      .get_definition()
      .declared_mode()
      .and_then(|declared| declared.mode)
      .is_some_and(|mode| arena::with(mode, |mode| mode.ends_with("vertical")))
}

/// A box handed on out of a formula into text: the text between two math shifts opens into its body, and a salvaged
/// math construct that ends the paragraph into every argument, in order, then its body (an `<ltx:XMText>` cannot be
/// built outside its formula); any other box as one the salvage closed does ([`unclose_salvaged`]). A finished math
/// construct never ends the paragraph: it stays whole.
fn open_for_text(item: Digested, into: &mut Vec<Digested>) {
  let parts: Option<Vec<Digested>> = match item.data() {
    DigestedData::Whatsit(whatsit) => {
      let whatsit = whatsit.borrow();
      (is_math_shift_text(&whatsit)
        || (is_math_material(&item)
          && whatsit.get_property_bool(SALVAGED)
          && ends_paragraph(&item)))
      .then(|| {
        whatsit
          .args
          .iter()
          .flatten()
          .cloned()
          .chain(BoxOps::get_body(&*whatsit).ok().flatten())
          .collect()
      })
    },
    _ => None,
  };
  match parts {
    Some(parts) => {
      for part in parts {
        match part.data() {
          DigestedData::List(list) => {
            let boxes = list.borrow().boxes.clone();
            for inner in boxes {
              open_for_text(inner, into);
            }
          },
          _ => open_for_text(part, into),
        }
      }
    },
    None => unclose_salvaged(item, into),
  }
}

/// Drop every pending box list unclosed: a run abandoned for a rerun (`streaming_restart::release_before_rerun`).
pub fn drop_pending_box_lists() {
  let mut stomach = stomach_mut!();
  stomach.box_list.clear();
  stomach.localized_box_list.clear();
  stomach.paragraph_start = None;
}

/// Is a space listed now a tie? After a penalty that forbids a break no line ends at it (tex.web §831, §868): so `~` is
/// defined (`\nobreak\ `, latex.ltx:9411, babel.def's `~`).
pub fn space_is_tie() -> bool {
  stomach!().box_list.last().is_some_and(|item| {
    item.get_property_bool("isPenalty")
      && matches!(item.get_property("penalty").as_deref(), Some(Stored::Int(penalty)) if *penalty >= 10_000)
  })
}

/// The depth at which a box list opened now is suspended: the mark a construct takes before it digests, for
/// [`close_pending_list_as`].
pub fn pending_list_mark() -> usize { stomach!().localized_box_list.len() }

/// As a Fatal leaves the construct that took `mark` ([`pending_list_mark`]): how the box list it opened there, still
/// pending, closes if a salvage keeps it ([`salvage_pending_box_lists`]). A closer a construct inside it set on the same
/// list (one that opened none of its own) runs first. Nothing when no list is pending at `mark`.
pub fn close_pending_list_as(
  mark: usize,
  in_formula: bool,
  closer: impl FnOnce(Vec<Digested>) -> Vec<Digested> + 'static,
) {
  let mut stomach = stomach_mut!();
  if let Some(level) = stomach.localized_box_list.get_mut(mark) {
    level.in_formula |= in_formula;
    level.closer = Some(match level.closer.take() {
      Some(inner) => Box::new(move |boxes| closer(inner(boxes))),
      None => Box::new(closer),
    });
  }
}

/// As a Fatal leaves a construct that took `mark` ([`pending_list_mark`]) and closes nothing of its own: the closers
/// set inside it go, so its text joins the enclosing list as it is (an `\item`'s label, digested in its properties: a
/// tag closed there landed in the item before it).
pub fn clear_pending_list_closers(mark: usize) {
  let mut stomach = stomach_mut!();
  for level in stomach.localized_box_list.iter_mut().skip(mark) {
    level.closer = None;
    level.in_formula = false;
  }
}

/// Whether a box is math material: Perl's `isMath` (Box.pm:81 the box's mode, Whatsit.pm:51 its `isMath`), a list by
/// its mode (List.pm:39) or else by its boxes. A comment, a register value, keyvals or postponed tokens have no mode.
fn is_math_material(item: &Digested) -> bool {
  match item.data() {
    DigestedData::TBox(tbox) => tbox.borrow().is_math(),
    DigestedData::Whatsit(whatsit) => whatsit.borrow().is_math(),
    DigestedData::Alignment(alignment) => alignment.borrow().is_math(),
    DigestedData::List(list) => {
      let list = list.borrow();
      match (list.properties.get("mode"), &list.mode) {
        (Some(Stored::String(mode)), _) => arena::with(*mode, |mode| mode.ends_with("math")),
        (_, Some(mode)) => *mode == TexMode::Math,
        (_, None) => list.boxes.iter().all(is_math_material),
      }
    },
    _ => true,
  }
}

/// The boxes of an unfinished math list a Fatal left pending that its construct does not own (OD #251): from the first
/// box that is not math material on, when the list leads with math. A math construct whose ender failed (a stray `$`, an
/// `\end` against an open group) takes in the text, displays and sections after it, where the formula drops them
/// (2203.12624, cond-mat9807003); they go back to the enclosing list, in order, as the salvage did before closers.
pub fn split_off_after_leading_math(boxes: &mut Vec<Digested>) -> Vec<Digested> {
  if !boxes.first().is_some_and(is_math_material) {
    return Vec::new();
  }
  let owned = boxes
    .iter()
    .position(|item| !is_math_material(item))
    .unwrap_or(boxes.len());
  let mut rest = Vec::new();
  for item in boxes.split_off(owned) {
    unclose_salvaged(item, &mut rest);
  }
  rest
}

/// A construct the salvage closed among the boxes a math construct hands back opens into the part its closer took
/// ([`SALVAGED_PART`]; 2203.12624, 1903.08357); an alignment stays closed, and a math construct too, as a formula of its
/// own (`constructor::salvaged_formula`), unless it ends the paragraph (OD #251).
fn unclose_salvaged(item: Digested, into: &mut Vec<Digested>) {
  let mut formula = false;
  let part = match item.data() {
    DigestedData::Whatsit(whatsit) => {
      let whatsit = whatsit.borrow();
      formula = whatsit.get_property_bool(SALVAGED)
        && whatsit.is_math()
        && !is_math_shift_text(&whatsit)
        && !ends_paragraph(&item);
      if whatsit.get_property_bool(SALVAGED)
        && !whatsit.properties.contains_key("alignment")
        && !formula
      {
        match whatsit.properties.get(SALVAGED_PART) {
          Some(Stored::String(part)) if *part == pin!("body") => {
            BoxOps::get_body(&*whatsit).ok().flatten()
          },
          Some(Stored::String(part)) if *part == pin!("argument") => {
            whatsit.args.last().cloned().flatten()
          },
          _ => None,
        }
      } else {
        None
      }
    },
    _ => None,
  };
  match part {
    Some(part) => match part.data() {
      DigestedData::List(list) => {
        let boxes = list.borrow().boxes.clone();
        for inner in boxes {
          unclose_salvaged(inner, into);
        }
      },
      _ => unclose_salvaged(part, into),
    },
    None if formula => into.push(crate::definition::constructor::salvaged_formula(item)),
    None => into.push(item),
  }
}

/// Empty the stack of tokens being invoked, after a recovered Fatal (Perl `hardYankProcessing`, Common/Error.pm:329
/// `$$stomach{token_stack} = []`, run for every Fatal). `invoke_token` pops its entry only on a normal exit, so every
/// `?` exit between the push and the pop leaves one: a `Stomach:Recursion` Fatal leaves the whole `MAXSTACK` of them,
/// and the next digestion after the recovery — the build's own, a frontmatter name read at insert time — failed its
/// first push with a second, ghost Fatal and stopped the build (2410.07647: 886 words to 96; 2105.02599). Called by the
/// recovery arms beside [`salvage_pending_box_lists`], after the Fatal is logged (the message lists the stack).
pub fn clear_token_stack() { stomach_mut!().token_stack.clear(); }

/// Whether a token with a field provenance (`Token::prov`) is being invoked around the one on top of the stack, from
/// `depth` up, a box made of what it digests (its argument, an environment's body); a group's opening is none, though `{`
/// digests up to its `}` too.
pub fn field_token_encloses(depth: usize) -> bool {
  let stomach = stomach!();
  let stack = &stomach.token_stack;
  stack
    .get(depth..stack.len().saturating_sub(1))
    .is_some_and(|below| {
      below
        .iter()
        .any(|t| t.prov != 0 && t.get_catcode() != Catcode::BEGIN && !t.defined_as(&T_BEGIN!()))
    })
}

/// Whether a token of field position `pos` is being invoked around the one on top of the stack, from `depth` up
/// ([`field_token_encloses`]): a call at that position still digesting what it reads (an environment's `\begin`, its body).
pub fn field_position_encloses(depth: usize, pos: u16) -> bool {
  let stomach = stomach!();
  let stack = &stomach.token_stack;
  stack
    .get(depth..stack.len().saturating_sub(1))
    .is_some_and(|below| {
      below
        .iter()
        .any(|t| t.prov != 0 && crate::token::field_prov_pos(t.prov) == pos)
    })
}

/// The depth of the stack of tokens being invoked, for [`truncate_token_stack`] to put back.
pub fn token_stack_depth() -> usize { stomach!().token_stack.len() }

/// Drop the tokens above `depth` ([`token_stack_depth`]) that failed invocations left on the stack of tokens being
/// invoked (see [`clear_token_stack`]).
pub fn truncate_token_stack(depth: usize) { stomach_mut!().token_stack.truncate(depth); }

/// What a speculative digestion — one whose output is discarded and whose assignments its journal undoes (the
/// frontmatter's title-page runs, rehearsals and label reads) — must leave as it found it besides its assignments: the
/// stack of tokens being invoked and the active conditionals. Taken before the run, put back however it ends
/// ([`StomachMark::restore`]): the document never runs the run's tokens. A runaway Fatal the run raised and discarded
/// (a `Stomach:Recursion`) left the whole `MAXSTACK` of tokens on the stack, and the document's next digestion failed
/// its first push with a ghost Fatal of its own (2502.10606's `\thanks` inside a `\thanks`, all 8,054 words lost, as
/// [`clear_token_stack`]'s 2410.07647); a `\fi` of the run's closing a conditional the document opened before it left
/// that conditional closed for the document, whose own `\fi` then had none (2003.03814: CUP-JNL-DCE.cls:505 `\keywords`
/// leaves its `\ifx` open, `\fi` inside `\@keywords`, which `\printkeywords` balances; the title-page run's
/// `\printkeywords` closed it and the class's real `\maketitle` raised "Didn't expect a \fi"). Runs that read one text
/// in pieces share its conditionals as TeX reads it, in one pass: the observer rehearses an author list block by block,
/// a conditional opened in one block's run closed in the next's (2606.17718's `\IEEEauthorblockA{… \if… E-mail: …}
/// \else … \fi`), so its shadow takes the mark around the whole sequence and each rehearsal puts back only its token
/// stack ([`truncate_token_stack`]).
/// Put back on drop too, so every exit restores — a `?` that propagates a run's Fatal included (review rev135c S1) —,
/// except while a panic unwinds (the state may be borrowed).
pub struct StomachMark {
  saved: Option<(usize, StackedConditionals)>,
}

/// The active conditionals, each with its state ([`if_stack_snapshot`]).
type StackedConditionals = Vec<(
  Rc<RefCell<crate::definition::conditional::IfFrame>>,
  crate::definition::conditional::IfFrame,
)>;

impl StomachMark {
  /// The stack of tokens being invoked and the active conditionals as they are now.
  pub fn take() -> StomachMark {
    StomachMark {
      saved: Some((token_stack_depth(), if_stack_snapshot())),
    }
  }

  /// Put both back as [`StomachMark::take`] found them: the tokens a failed invocation left on the stack dropped, the
  /// conditionals the run opened dropped and those it closed open again.
  pub fn restore(mut self) { self.put_back(); }

  /// Keep both as they are now: nothing is put back, on drop either (a run that is kept).
  pub fn keep(mut self) { self.saved = None; }

  fn put_back(&mut self) {
    if let Some((tokens, conditionals)) = self.saved.take() {
      truncate_token_stack(tokens);
      restore_if_stack(conditionals);
    }
  }
}

impl Drop for StomachMark {
  fn drop(&mut self) {
    if !std::thread::panicking() {
      self.put_back();
    }
  }
}

/// What [`digest_speculatively`] read of its run.
pub struct SpeculativeDigest<T> {
  /// What `read` made of the digested boxes; `None` when the run raised an error it undid.
  pub read:   Option<T>,
  /// Errors the run raised (held, never reported when the run was undone).
  pub errors: usize,
  /// Whether the run's assignments were all undone (a journal that could not roll back keeps them, and its diagnostics).
  pub undone: bool,
}

/// `tokens` digested in a run of their own, in a group, from a mouth of their own (an argument read past their end reads
/// nothing of the document's), the boxes read by `read`; nothing else of the run stays — its assignments undone, local
/// and global, its diagnostics held and discarded, the frames it left open popped, the tokens being invoked and the
/// conditionals put back ([`StomachMark`]), the field ledger too ([`crate::token::FieldLedgerScope`]). `None` when no
/// journal opens (journals do not nest); a resource Fatal, or an error a run that could not be undone raised, propagates
/// (Fatal stays Fatal). The frontmatter's label reads (queue_digest.rs
/// `speculative_label_ink`) and the reference forms of a label the document wrote (`\lx@reread@speculative`).
pub fn digest_speculatively<T>(
  tokens: Tokens,
  read: impl FnOnce(&Digested) -> T,
) -> Result<Option<SpeculativeDigest<T>>> {
  let Some(journal) = begin_assignment_journal() else {
    return Ok(None);
  };
  let _speculative = gullet::speculative_digestion();
  let hold = crate::util::logger::DiagnosticsHold::begin();
  let resource_fatal_before = resource_fatal_latched();
  let muted = SuppressLogOutputGuard::new(true);
  let depth = get_frame_depth();
  let align = mark_align_group_count();
  let boxes = box_lists_mark();
  let stomach_mark = StomachMark::take();
  // (the field ledger put back and the boxes it stamped unstamped, as the observer's rehearsal does: a `\usebox` in
  // the tokens hands back a register's box, which the run's serial would otherwise stay on)
  let ledger_scope = crate::token::FieldLedgerScope::begin();
  let result = gullet::reading_from_mouth(Mouth::default(), || -> Result<Digested> {
    bgroup();
    let digested = digest(tokens)?;
    // (a Fatal stashed while they were read ended them, `fatal_stashed`: the run's)
    check_timeout_reading()?;
    egroup()?;
    Ok(digested)
  });
  let unwound = pop_frames_to(depth);
  stomach_mark.restore();
  let read = result.as_ref().ok().map(read);
  drop(ledger_scope);
  drop(muted);
  let errors = hold.errors_raised();
  let undone = journal.rollback();
  if let Err(err) = result {
    if !undone || (resource_fatal_latched() && !resource_fatal_before && !unlatch_runaway_fatal()) {
      hold.commit();
      return Err(err);
    }
    hold.discard();
    unwound?;
    unwind_box_lists_to(boxes);
    restore_align_group_count(align);
    return Ok(Some(SpeculativeDigest { read: None, errors, undone }));
  }
  if undone {
    hold.discard();
  } else {
    hold.commit();
  }
  unwound?;
  Ok(Some(SpeculativeDigest { read, errors, undone }))
}

/// Pop the frames a run left open above `depth`, whatever they print dropped.
pub(crate) fn pop_frames_to(depth: usize) -> Result<()> {
  gullet::reading_from_mouth(Mouth::default(), || {
    new_local_box_list();
    while get_frame_depth() > depth {
      let before = get_frame_depth();
      let nobox = lookup_bool("groupNonBoxing");
      if pop_stack_frame(nobox).is_err() || get_frame_depth() >= before {
        break;
      }
    }
    expire_local_box_list();
    Ok(())
  })
}

/// [`digest`], unless the run never ends (a runaway Fatal: pushback, recursion, open groups): then `None`, the frames and
/// boxes it left open dropped and its diagnostics discarded. A run that ends is an ordinary one: its assignments stay, which its boxes
/// may name by number when the document is built (a formula's `\lx@xmref`, an `\index` entry), and a journal is free for
/// the runs inside it (a sub-caption's tags), unlike [`digest_speculatively`]'s.
pub fn digest_if_it_ends(tokens: Tokens) -> Result<Option<Digested>> {
  let resource_fatal_before = resource_fatal_latched();
  run_unless(
    // (a Fatal stashed while they were read ended them, `fatal_stashed`: the run's)
    || digest(tokens).and_then(|digested| check_timeout_reading().map(|()| digested)),
    |result, _| {
      let runaway = result.as_ref().is_err_and(|err| {
        matches!(
          err.category,
          ErrorCategory::PushbackLimit | ErrorCategory::Recursion | ErrorCategory::GroupLimit
        )
      });
      if runaway && !resource_fatal_before {
        unlatch_runaway_fatal();
      }
      runaway && !resource_fatal_before
    },
  )
}

/// `run`, of TeX the document can do without (what a `.bst` wrote), unless it reads more than `reads` tokens or raises a
/// Fatal: then `None`, undone as in [`digest_if_it_ends`]. A limit of the conversion (its memory, its deadline) stays
/// the document's Fatal.
pub fn run_dispensable<T>(reads: usize, run: impl FnOnce() -> Result<T>) -> Result<Option<T>> {
  let resource_fatal_before = resource_fatal_latched();
  run_unless(
    || {
      let budget = gullet::read_budget(reads);
      let result = run();
      budget.end();
      result
    },
    |result, hold| {
      (result.is_err() || hold.fatal_raised())
        && !resource_fatal_before
        && (!resource_fatal_latched() || unlatch_runaway_fatal())
    },
  )
}

/// `run`, or `None` where `failed` says so of its result: the frames, boxes, conditionals and diagnostics it left dropped.
fn run_unless<T>(
  run: impl FnOnce() -> Result<T>,
  failed: impl FnOnce(&Result<T>, &crate::util::logger::DiagnosticsHold) -> bool,
) -> Result<Option<T>> {
  let hold = crate::util::logger::DiagnosticsHold::begin();
  let (depth, align, boxes) = (
    get_frame_depth(),
    mark_align_group_count(),
    box_lists_mark(),
  );
  let mark = StomachMark::take();
  let result = run();
  if failed(&result, &hold) {
    let unwound = pop_frames_to(depth);
    mark.restore();
    unwind_box_lists_to(boxes);
    restore_align_group_count(align);
    hold.discard();
    unwound?;
    Ok(None)
  } else {
    mark.keep();
    hold.commit();
    result.map(Some)
  }
}

/// Stomach-level cycle guard: only once `box_list` has grown far past any
/// flushed-document size (a normal `box_list` is drained as paragraphs/boxes
/// complete and stays small) do we record the digest-push stream and look for
/// a short repeating window — a box-accumulation infinite loop. Cuts it off
/// with a clean Fatal long before the RSS soft cap. Caller must already hold
/// the stomach borrow and have appended past the activation size.
#[inline]
fn cycle_guard_record(
  st: &mut Stomach,
  d: &Digested,
  progress: u64,
  (position, pending): (u64, usize),
) {
  // Once a fatal is pending, further detection work is pointless — the raise
  // happens at the NEXT `check_timeout` tick, which (since PR #249 review
  // P2-6) every digestion loop runs per iteration (`digest_next_body`,
  // `digest`, `raw_tex`), so the window between detection and raise is at
  // most one `invoke_token`. (Before that fix, a runaway confined to
  // `digest()` set the flag and the guards then self-disabled while the list
  // grew unbounded — the flag was never raised on that path.)
  if st.pending_cycle_fatal.is_none() {
    // Hard size backstop — platform-INDEPENDENT (the RSS soft cap in
    // `check_timeout` reads `/proc/self/statm` and is therefore Linux-only;
    // on macOS/Windows it is inactive). This bounds `box_list` everywhere and
    // also catches APERIODIC runaways the windowed cycle detector cannot
    // (boxes that vary per iteration, e.g. a `\@whilenum` loop with a
    // counter, or period > MAX_WINDOW). 40× the validated cycle-activation
    // size, far past any flushed-document list. Analogous to the gullet's
    // platform-independent `token_limit`.
    if let Some(cap) = box_count_cap()
      && st.box_list.len() > cap
    {
      st.pending_cycle_fatal = Some((
        ErrorCategory::MemoryBudget,
        box_count_runaway_message(st.box_list.len(), cap),
      ));
      return;
    }
    // Portable, BYTE-based memory guard. The count caps above are a proxy for
    // memory, but per-box weight varies several-fold (a bare text box vs a
    // deeply nested `\hbox{\raise…\hbox{…}}`), so a count calibrated for light
    // boxes lets a HEAVY-box runaway sail past it — only the Linux-only RSS cap
    // in `check_timeout` (4.5 GB) then catches it, late and non-portably.
    // Here we estimate the box list's actual heap footprint (by sampling, so
    // it stays O(1) amortised) and `Fatal` once it crosses a budget set BELOW
    // the RSS cap. This fires EARLIER than the external RSS guard AND works on
    // macOS/Windows where `/proc/self/statm` is unavailable. Driver:
    // math0102053 (plain-TeX `\@whiledim` line-drawing loop — Perl OOMs too;
    // ~1.87 M heavy line-segment boxes reached 4.5 GB RSS before the 2 M count
    // cap could fire).
    let len = st.box_list.len();
    if let Some(budget) = box_bytes_budget()
      && len >= BYTE_CHECK_ACTIVATE
      && len.is_multiple_of(BYTE_CHECK_EVERY)
    {
      let est = estimate_box_list_bytes(&st.box_list);
      if est > budget {
        st.pending_cycle_fatal = Some((
          ErrorCategory::MemoryBudget,
          box_bytes_runaway_message(est, len, budget),
        ));
        return;
      }
    }
    // A repeating box window is a loop only when the input behind it repeats
    // too: every point of a pgf `plot[smooth]` digests the same content-free
    // boxes (empty `\pgf@process` groups, a stray space;
    // pgflibraryplothandlers.code.tex:37-77) from coordinates of varying
    // length, so an 11,000-point plot is no cycle (tkz-grapheur-doc-en/-fr,
    // sweep #126), where ` {}\x` reads the same tokens each time. The box
    // window keeps its uniform-run exemption (a finite `\loop` printing one
    // letter). Excluding content-free boxes instead blinded the guard to that
    // runaway and to 2508.07407's cloud loop; mixing the span into the box
    // fingerprint defeated the uniform-run exemption. DIVERGENCES #326.
    //
    // A period is a loop only once it has held (OD #538): for `STOMACH_CYCLE_HOLD_STUCK` boxes when the spans repeat
    // with the register values read for them (a finite run of repeated data shorter than the hold ends first:
    // 2210.07754's pgfplots table repeats one row), for `STOMACH_CYCLE_HOLD_MOVING` tokens read when they repeat only
    // without them, and then only in a window of at most `STOMACH_CYCLE_MOVING_MAX_WINDOW` boxes, where 0.8.0 called it
    // a loop at once: a moving counter cannot tell a finite `\loop` from Paul Taylor's diagram macros'
    // `\advance\cdbfl1 \repeat` (0805.0686, 0808.1477, 1812.11491, math0609583), so a longer finite loop is left to run.
    // A line read by `\read`/`\readline` moves both spans, so a loop over a file's equal lines is no loop
    // (repro expansion-primitives/cycle_guard_read_loop_lines), and so does the place the Mouths have read to: a
    // file's equal lines are input that advances (2212.12207, 2412.12807, 2110.10556; OD #1648).
    // Both holds count only from the last new low of the input pending in memory, so data stored there is read to its
    // end however equal it is (2610.13704's path of 12,616 equal points); `PendingLow` says why a loop is still stopped.
    // (a box's span past `usize::MAX` tokens is the longest one, on a 32-bit target)
    let span = usize::try_from(progress.saturating_sub(st.cycle_progress)).unwrap_or(usize::MAX);
    st.cycle_spans
      .push(span, crate::cycle_guard::take_span_salt() ^ position);
    st.cycle_spans_raw
      .push(span, crate::cycle_guard::take_input_salt() ^ position);
    st.cycle_progress = progress;
    st.cycle_records += 1;
    st.cycle_pending.sample(pending);
    let period = st.cycle_guard.push(d.cycle_fingerprint(), 0);
    if st.cycle_guard.checked() {
      let stuck = period.and_then(|w| st.cycle_spans.input_period(w));
      let moving = period
        .filter(|&w| w <= STOMACH_CYCLE_MOVING_MAX_WINDOW)
        .and_then(|w| stuck.or_else(|| st.cycle_spans_raw.input_period(w)));
      let now = st.cycle_records;
      // Before the notes: a hold that ended at this low is not counted once more.
      if st.cycle_pending.fell(stuck.or(moving).is_some()) {
        st.cycle_stuck.reset();
        st.cycle_moving.reset();
      }
      let stuck_for = st.cycle_stuck.note(stuck.is_some(), now);
      let moving_for = st.cycle_moving.note(moving.is_some(), progress);
      let verdict = if stuck_for >= STOMACH_CYCLE_HOLD_STUCK {
        stuck.map(|p| (p, "", stuck_for, "boxes"))
      } else if moving_for >= STOMACH_CYCLE_HOLD_MOVING {
        moving.map(|p| {
          (
            p,
            " but for the register values read",
            moving_for,
            "tokens read",
          )
        })
      } else {
        None
      };
      if let (Some(period), Some((input_period, moving, held, unit))) = (period, verdict) {
        st.pending_cycle_fatal = Some((
          ErrorCategory::Recursion,
          s!(
            "Infinite digestion loop: a window of {} box(es) repeated {}+ times from \
             input that repeats every {} box(es){}, for {} {}, while the box list grew past {}",
            period,
            crate::cycle_guard::REPEAT,
            input_period,
            moving,
            held,
            unit,
            STOMACH_CYCLE_ACTIVATE
          ),
        ));
      }
    }
  }
}

/// How to raise the memory ceiling the box caps ride: `--max-memory` only when that flag set the fuse
/// (`MEMORY_CEILING_MIB`); `cortex_worker`'s fuse is its `--max-rss-mb`, an embedder's the env (row R CORTEXRSS).
fn memory_ceiling_advice() -> &'static str {
  match MEMORY_CEILING_MIB.get() {
    Some(_) => "raise --max-memory, or --max-memory=0 to lift the ceiling",
    None => "the cap rides the cooperative memory fuse; raise that ceiling",
  }
}

fn box_count_runaway_message(len: usize, cap: usize) -> String {
  format!(
    "Box-list runaway: {len} accumulated boxes exceeded the hard cap of {cap} (unbounded digestion with no \
     detectable cycle); {}",
    memory_ceiling_advice()
  )
}

fn box_bytes_runaway_message(est: usize, len: usize, budget: usize) -> String {
  format!(
    "Box-list memory runaway: ~{} MB estimated across {len} boxes exceeded the {} MB budget (unbounded \
     accumulation); {}. NOTE: the estimate is a LOWER BOUND (each box is walked at most {} nodes deep), so true \
     RSS at this point is typically several times larger",
    est / 1_000_000,
    budget / 1_000_000,
    memory_ceiling_advice(),
    crate::digested::EB_BUDGET
  )
}

/// Hard, platform-independent ceiling on `box_list` length — `None` when the
/// memory limit is disabled. A normal list is flushed continuously and stays
/// tiny; reaching this is an unbounded accumulation. The backstop for
/// very-LIGHT-box runaways, which the byte budget below can under-weigh.
///
/// **Rides `--max-memory`**, like every other memory ceiling: the resolved soft
/// cap divided by [`BYTES_PER_LIGHT_BOX`], which reproduces the historical fixed
/// 2 M at the stock `--max-memory=6144` (soft cap 4608 MiB), scales linearly
/// with the flag, and is `None` at `--max-memory=0`.
///
/// It used to be a hardcoded `const`, which made `--max-memory=0` a documented
/// lie: the binary prints "memory limiting disabled entirely" and then Fatal'd
/// on a memory ceiling anyway, with no flag able to raise it. Witness: a
/// ~10 000-page notes document (Nasser Abbasi, rc4 report 2026-07-28) died on
/// the byte budget below after 8 h at ~58 GB RSS having explicitly passed
/// `--max-memory=0`. Guard: `box_ceilings_follow_the_memory_knob`.
fn box_count_cap() -> Option<usize> {
  resolve_rss_cap().map(|cap| (cap / BYTES_PER_LIGHT_BOX) as usize)
}

/// Calibration for [`box_count_cap`]: the per-box footprint of a *light* box,
/// chosen so the stock ceiling yields the validated 2 M-box cap.
const BYTES_PER_LIGHT_BOX: u64 = 2_416;

/// Portable byte-budget for the accumulated `box_list` — `None` when the memory
/// limit is disabled. `estimate_bytes` counts each box's OWNED heavy data (the
/// `properties` HashMap, the `Tbox` `tokens` source-TeX vector, args/children
/// vectors + nested children). Works on macOS/Windows, where the `/proc` RSS
/// check is inactive and this is the ONLY memory guard for a heavy-box runaway.
///
/// **Rides `--max-memory`** (see [`box_count_cap`]): two thirds of the resolved
/// soft cap, i.e. 3.22 GB at the stock `--max-memory=6144` — the historical
/// fixed 3.2 GB — so on Linux it still `Fatal`s well before the RSS fuse, and
/// `None` at `--max-memory=0`.
///
/// **The estimate is a LOWER BOUND, not an RSS prediction.**
/// [`Digested::estimate_bytes`] walks at most `EB_BUDGET` (256) nodes per box,
/// so a deep document tree is undercounted by however much hangs below that
/// horizon — and the shortfall is content-dependent, not a constant. Measured:
/// a flat 600 k-paragraph synthetic crosses the 3.2 GB budget at 5.8 GB true RSS
/// (est ≈ 58 % of RSS), while Nasser's deeply-nested notes crossed the *same*
/// budget at ~58 GB (est ≈ 6 %). A ~10× spread — so do not read the budget as a
/// megabyte ceiling on the process. (The "tracks true RSS within ~10 %" claim
/// this doc used to carry held only for its calibration paper, math0102053: a
/// plain-TeX `\@whiledim` line-drawing loop whose ~1.87 M boxes are shallow.)
///
/// A budget past `usize::MAX` (a 32-bit build on a large host) is one no estimate can reach, so it saturates rather
/// than wrapping to a tiny or zero budget (issue 1326).
fn box_bytes_budget() -> Option<usize> {
  resolve_rss_cap().map(|cap| usize::try_from(cap / 3 * 2).unwrap_or(usize::MAX))
}
/// Don't bother byte-sampling until the list is already well past the cycle
/// activation size (a normal list never gets here).
const BYTE_CHECK_ACTIVATE: usize = 200_000;
/// Re-estimate the box-list footprint every this-many boxes (amortises the
/// sampling cost to O(1) per push).
const BYTE_CHECK_EVERY: usize = 50_000;
/// Boxes sampled per byte estimate. Box weights are bimodal (light text
/// segments vs heavy nested structures), so a *dense* sample is needed to keep
/// the extrapolation from aliasing against the heavy-box stride.
const BYTE_SAMPLE_N: usize = 8192;

/// Cost-bounded estimate of the heap bytes held by `list`, via even sampling +
/// extrapolation (each sampled box is itself depth-bounded — see
/// [`crate::digested::Digested::estimate_bytes`]). O(`BYTE_SAMPLE_N`) regardless
/// of list length. The sample is taken as contiguous *blocks* spread across the
/// list rather than a single large stride, which is far more robust to clustered
/// heavy boxes than evenly-strided point sampling.
fn estimate_box_list_bytes(list: &[Digested]) -> usize {
  let len = list.len();
  if len == 0 {
    return 0;
  }
  if len <= BYTE_SAMPLE_N {
    return list.iter().map(Digested::estimate_bytes).sum();
  }
  // 32 blocks of (BYTE_SAMPLE_N/32) contiguous boxes, evenly spaced — captures
  // local clustering of heavy boxes that point sampling misses.
  const BLOCKS: usize = 32;
  let block = (BYTE_SAMPLE_N / BLOCKS).max(1);
  let gap = len / BLOCKS;
  let mut sum = 0usize;
  let mut n = 0usize;
  for b in 0..BLOCKS {
    let start = b * gap;
    let end = (start + block).min(len);
    for d in &list[start..end] {
      sum += d.estimate_bytes();
      n += 1;
    }
  }
  // average-per-box × len; usize (64-bit) cannot overflow at realistic sizes.
  (sum / n.max(1)) * len
}

pub fn extend_box_list<I>(arg: I)
where I: IntoIterator<Item = Digested> {
  let mut st = stomach_mut!();
  // Fast path (the overwhelming common case): box list still small — just
  // extend, no per-box fingerprinting.
  if st.box_list.len() <= STOMACH_CYCLE_ACTIVATE {
    st.box_list.extend(arg);
    return;
  }
  // Runaway territory: record each appended box into the cycle guard, with
  // the gullet's progress (read outside the stomach borrow).
  drop(st);
  let (progress, position) = (gullet::token_progress(), gullet::read_position());
  let mut st = stomach_mut!();
  for d in arg {
    cycle_guard_record(&mut st, &d, progress, position);
    st.box_list.push(d);
  }
}
pub fn push_box_list(arg: Digested) {
  let mut st = stomach_mut!();
  if st.box_list.len() > STOMACH_CYCLE_ACTIVATE {
    drop(st);
    let (progress, position) = (gullet::token_progress(), gullet::read_position());
    st = stomach_mut!();
    cycle_guard_record(&mut st, &arg, progress, position);
  }
  st.box_list.push(arg);
}
fn push_box_list_vec(args: Vec<Digested>) { extend_box_list(args) }

/// Engage the stomach's box-list cycle guard only once the (normally
/// flushed-small) `box_list` has grown past this. A real document's list is
/// drained continuously; a runaway accumulates boxes without bound. Keeps the
/// guard inert for every ordinary conversion. (~50k boxes is already well past
/// any sane un-flushed list yet ~30× below the 4.5 GB OOM ceiling.)
const STOMACH_CYCLE_ACTIVATE: usize = 50_000;
/// How long, in boxes recorded, a box period from repeating input — register values and all — must hold before it
/// is a loop: as long again as the activation size, so a finite run of repeated data (2210.07754's pgfplots table,
/// a thousand equal rows of 13 boxes) ends first, and a loop that changes nothing still stops near 100k boxes.
const STOMACH_CYCLE_HOLD_STUCK: u64 = STOMACH_CYCLE_ACTIVATE as u64;
/// How long, in tokens read, a box period from input that repeats only register values aside must hold: a counter
/// moves, so the period cannot tell a finite `\loop` from a runaway (TeX itself stops an unshipped list only at main
/// memory, "TeX capacity exceeded"). Measured in work, not boxes: a finite loop printing letters reads ~3 tokens a box
/// (190k tokens for 66k boxes, `cycle_guard_counter_loop_boxes`), Taylor's `\reformatrow` ~150 and its cost grows
/// with the list (150k boxes took 100 s), so a box count long enough for the one kept the other past the deadline.
const STOMACH_CYCLE_HOLD_MOVING: u64 = 2_000_000;
/// The longest box window the moving class looks at: 0.8.0's `cycle_guard::MAX_WINDOW`, where every such period was
/// a loop at once, so the hold only makes it later. Past it a finite counter loop of 12 boxes can run past both
/// the activation and the hold (30,000 × 12 boxes) and end. A finite 2-box counter loop still Fatals past about
/// 85,000 iterations (80,000 end clear), where 0.8.0 Fatalled it at activation, 25,000 (OD #538).
const STOMACH_CYCLE_MOVING_MAX_WINDOW: usize = 10;
pub fn pop_box_list() -> Option<Digested> { stomach_mut!().box_list.pop() }

/// Items the list-tail primitives see through, being no node in TeX: a comment, a paragraph's closing `\par`
/// marker (`\lx@normal@par`) — `\lastbox` after a paragraph takes its line ([`end_graf`]), and `\unskip`,
/// `\lastskip` and the rest act on what came before the marker —, `\noindent`, which only starts a paragraph
/// (tex.web §1091), and the boundary marks of a list `\unvbox` spliced (`\lx@splice@begin`, `\lx@splice@end`;
/// tex_box.rs `vlist_of`): `\lastbox` after `\unvbox` takes the list's last box (§1080, §1110). Nor is a brace, an empty
/// box here (algcom.sty's `\setbox2\vbox\bgroup\bgroup…`, 1703.08658); a penalty or a special is one too, but a node.
pub fn is_list_tail_transparent(item: &Digested) -> bool {
  match item.data() {
    DigestedData::Comment(_) => true,
    DigestedData::TBox(_) => {
      item.get_property_bool("isEmpty")
        && !item.get_property_bool("isPenalty")
        && !item.get_property_bool("isWhatsit")
    },
    // (a `{…}` that holds nothing else; a paragraph's line has a width)
    DigestedData::List(list) => list.try_borrow().is_ok_and(|list| {
      !list.boxes.is_empty()
        && !list.properties.contains_key("width")
        && list.boxes.iter().all(is_list_tail_transparent)
    }),
    DigestedData::Whatsit(w) => w.try_borrow().is_ok_and(|w| {
      matches!(
        w.get_definition().get_cs_name().as_ref(),
        "\\lx@normal@par" | "\\noindent" | "\\lx@splice@begin" | "\\lx@splice@end"
      )
    }),
    _ => false,
  }
}

/// A space character, glue (`isSkip`: `\hskip`, `\quad`), a kern (`isKern`) or a penalty, not an `isSpace` box like
/// `\phantom`'s (math_common.pool.ltxml:645-648): an item with no height or depth of its own in a line.
fn adds_no_line_material(item: &Digested) -> bool {
  item.get_property_bool("isPenalty")
    || item.get_property_bool("isSpace")
      && (matches!(item.data(), DigestedData::TBox(_))
        || item.get_property_bool("isSkip")
        || item.get_property_bool("isKern"))
}

/// Is this an item of a line by its mode (none said is `horizontal`)? With whether it is the paragraph's own
/// `horizontal`, not a box's or a formula's.
pub fn is_of_a_line(item: &Digested) -> Option<bool> {
  let of_mode = |mode: &str| match mode {
    "horizontal" => Some(true),
    "restricted_horizontal" | "math" => Some(false),
    _ => None,
  };
  match item.get_property("mode").as_deref() {
    None => Some(true),
    // (read in the arena, as every item of a paragraph asks)
    Some(Stored::String(mode)) => arena::with(*mode, of_mode),
    Some(mode) => of_mode(&mode.to_string()),
  }
}

/// Did this box of a vertical mode of its own begin or continue the paragraph around it (`\leavevmode`: a tabular, a
/// minipage, a `\parbox` in its hidden group)?
pub fn stands_in_a_paragraph(item: &Digested) -> bool {
  item.get_property_bool("in_paragraph") || ends_in_a_box_of_a_paragraph(item)
}

/// Whether an item is a group that shares its list (`\parbox`'s `\lx@hidden@bgroup`) and ends with a box that began or
/// continued the paragraph.
fn ends_in_a_box_of_a_paragraph(item: &Digested) -> bool {
  let DigestedData::Whatsit(whatsit) = item.data() else {
    return false;
  };
  let Ok(whatsit) = whatsit.try_borrow() else {
    return false;
  };
  whatsit
    .get_definition()
    .declared_mode()
    .is_none_or(|declared| declared.mode.is_none())
    && matches!(whatsit.get_property("body").as_deref(), Some(Stored::Digested(body)) if body
      .unlist()
      .iter()
      .rfind(|item| !prints_nothing(item))
      .is_some_and(|item| item.get_property_bool("in_paragraph")))
}

/// A penalty, a discretionary (we do not hyphenate), a brace's marker: a box here for what is none in TeX.
fn prints_nothing(item: &Digested) -> bool {
  matches!(item.data(), DigestedData::TBox(_))
    && (item.get_property_bool("isEmpty")
      || item.get_property_bool(crate::line_breaks::DISCRETIONARY))
}

/// The lowest index of the current list the list-tail primitives may reach: in a paragraph, only what it added
/// (tex.web §1080, §1105: TeX's list holds only the paragraph's own nodes, `paragraph_start`).
fn own_list_floor(stomach: &Stomach) -> usize {
  let in_paragraph = lookup_mode() == crate::pin!("horizontal");
  match stomach.paragraph_start {
    Some(start) if in_paragraph => start.index.min(stomach.box_list.len()),
    _ => 0,
  }
}

/// The index of the last item the list-tail primitives act on: past transparent items
/// ([`is_list_tail_transparent`]), never below [`own_list_floor`].
fn last_own_index(stomach: &Stomach) -> Option<usize> {
  let floor = own_list_floor(stomach);
  stomach.box_list[floor..]
    .iter()
    .rposition(|item| !is_list_tail_transparent(item))
    .map(|i| floor + i)
}

/// Puts what a finished `\halign` or `\valign` at the current list's end leaves there last in its place on the list:
/// a `\noalign`'s material, and for `\lastbox` (`rows`) the last row or column ([`split_last_row`]).
pub fn expose_last_row(rows: bool) {
  loop {
    let last = {
      let stomach = stomach!();
      last_own_index(&stomach).map(|index| (index, stomach.box_list[index].clone()))
    };
    let Some((index, items)) =
      last.and_then(|(index, item)| Some((index, split_last_row(&item, rows)?)))
    else {
      return;
    };
    stomach_mut!().box_list.splice(index..=index, items);
  }
}

/// The last item of the current list for `\lastbox`, `\unskip`, `\unkern` and `\unpenalty` (tex.web §1080, §1105
/// `delete_last`), left in place: they look first and remove it only when it is theirs, so nothing they pass over
/// moves. reledmac's `\autopar` does `\everypar{\setbox0=\lastbox …}` to drop the indent box TeX puts there;
/// reaching past the paragraph's start took the previous paragraph's line instead (reledmac.sty:2179; reledmac and
/// eledmac 2-line_numbers_in_header lost 1,448 of ~1,600 words; KNOWN_PERL_ERRORS #401), and `\everypar{\unskip}`
/// removed the `\vskip` before the paragraph.
pub fn peek_own_box() -> Option<Digested> {
  expose_last_row(false);
  let stomach = stomach!();
  last_own_index(&stomach).map(|i| stomach.box_list[i].clone())
}

/// Remove the item [`peek_own_box`] returns; transparent items after it stay where they are.
pub fn pop_own_box() -> Option<Digested> {
  let mut stomach = stomach_mut!();
  let index = last_own_index(&stomach)?;
  Some(stomach.box_list.remove(index))
}

/// The current list's own items, as [`pop_own_box`] sees them: in a paragraph only what the paragraph added. What
/// `\lastpenalty`, `\lastkern` and `\lastskip` read (tex.web §424, the tail of the current list) must be what
/// `\unpenalty`, `\unkern` and `\unskip` can remove: reading a vertical penalty from before the paragraph that
/// `\unpenalty` could not remove looped diagram.sty's `\ifnum\lastpenalty…\unpenalty` (2605.02221, 2605.25087).
/// The readers skip [`is_list_tail_transparent`] items.
pub fn with_own_box_list<R, FnR>(caller: FnR) -> R
where FnR: FnOnce(&[Digested]) -> R {
  let stomach = stomach!();
  let floor = own_list_floor(&stomach);
  caller(&stomach.box_list[floor..])
}

/// `\lastbox` at the start of a paragraph begun by a letter or `\leavevmode` takes its indent box (tex.web §1080),
/// which LaTeXML does not list: the paragraph is then without one, and null if nothing follows (§1096). True when
/// there was one to take.
pub fn take_implicit_indent() -> bool {
  let there = at_implicit_indent();
  if there && let Some(start) = stomach_mut!().paragraph_start.as_mut() {
    start.implicit_indent = false;
  }
  there
}

/// Whether the paragraph begun holds its indent box only ([`take_implicit_indent`]).
pub fn at_implicit_indent() -> bool {
  let in_paragraph = lookup_mode() == crate::pin!("horizontal");
  let stomach = stomach!();
  let implicit = |start: &ParagraphStart| start.implicit_indent;
  in_paragraph
    && last_own_index(&stomach).is_none()
    && stomach.paragraph_start.as_ref().is_some_and(implicit)
}

/// Note that a paragraph begins here (tex.web §1091 `new_graf`): see [`ParagraphStart`].
fn mark_paragraph_start(implicit_indent: bool) {
  let mut stomach = stomach_mut!();
  let index = stomach.box_list.len();
  stomach.paragraph_start = Some(ParagraphStart {
    index,
    implicit_indent,
    in_group: false,
  });
}
pub fn with_box_list<R, FnR>(caller: FnR) -> R
where FnR: FnOnce(&[Digested]) -> R {
  let stomach = stomach!();
  let list = &stomach.box_list;
  caller(list)
}
/// The box lists being built, innermost first: the current `box_list`, then each outer one suspended on
/// `localized_box_list` (by `new_local_box_list`), outward. A binding asking what an enclosing construct has digested so
/// far (sect11.rs `holds_nothing_yet`) reads them from where it is, inside an environment's or a box's own list.
pub fn with_box_list_levels<R, FnR>(caller: FnR) -> R
where FnR: FnOnce(&[&[Digested]]) -> R {
  let stomach = stomach!();
  let mut levels: Vec<&[Digested]> = Vec::with_capacity(stomach.localized_box_list.len() + 1);
  levels.push(&stomach.box_list);
  levels.extend(
    stomach
      .localized_box_list
      .iter()
      .rev()
      .map(|level| level.list.as_slice()),
  );
  caller(&levels)
}
pub fn with_box_list_mut<R, FnR>(caller: FnR) -> R
where FnR: FnOnce(&mut [Digested]) -> R {
  let mut stomach = stomach_mut!();
  let list = &mut stomach.box_list;
  caller(list)
}
/// Access to the current box_list as a `&mut Vec` — allows push/pop operations.
pub fn with_box_list_mut_vec<R, FnR>(caller: FnR) -> R
where FnR: FnOnce(&mut Vec<Digested>) -> R {
  let mut stomach = stomach_mut!();
  caller(&mut stomach.box_list)
}

// **********************************************************************
// Deferred printing (OXIDIZED_DESIGN_DIVERGENCES #738)
// **********************************************************************

/// Material TeX writes out raw for a later run to print — an `\index` phrase (latex.ltx:17713-17726 `\@sanitize` and
/// `\protected@write` to the `.idx`), a `\nomenclature` entry (nomencl.sty:208-219, the `.nlo`) — is typeset only when
/// the document prints that list (`\printindex`, `\printnomenclature`); without one it is never typeset, and its
/// errors are never TeX's. `defer_print` keeps the entry's tokens (already expanded as the write expands them) under a
/// fresh id and returns that id for the anchor (`\lx@deferred@print{id}`, which marks the entry's place);
/// [`resolve_deferred_prints`] digests them when the list is printed, and the anchor absorbs what was digested.
/// Witnesses 1112.3972, 2506.02168 (user ruling 2026-10-18).
pub fn defer_print(list: &str, tokens: Tokens) -> i64 {
  let id = lookup_int("lx@deferred@print@count") + 1;
  assign_value(
    "lx@deferred@print@count",
    Stored::Int(id),
    Some(Scope::Global),
  );
  let unresolved = lookup_int("lx@deferred@print@unresolved") + 1;
  assign_value(
    "lx@deferred@print@unresolved",
    Stored::Int(unresolved),
    Some(Scope::Global),
  );
  assign_value(
    &s!("lx@deferred@print@tokens@{id}"),
    Stored::Tokens(tokens),
    Some(Scope::Global),
  );
  assign_value(
    &s!("lx@deferred@print@list@{id}"),
    Stored::String(arena::pin(list)),
    Some(Scope::Global),
  );
  let pending = lookup_int(&s!("lx@deferred@print@pending@{list}")) + 1;
  assign_value(
    &s!("lx@deferred@print@pending@{list}"),
    Stored::Int(pending),
    Some(Scope::Global),
  );
  id
}

/// Whether the list `list` has been printed: an entry made after that is typeset at once (TeX's `.ind` of the earlier
/// run holds every entry of the document, the later ones too).
pub fn deferred_list_is_printed(list: &str) -> bool {
  lookup_bool(&s!("lx@deferred@print@printed@{list}"))
}

/// What the deferred entry `id` digested to, once its list was printed (`None` while it is not).
pub fn deferred_print_content(id: &str) -> Option<Digested> {
  match lookup_value(&s!("lx@deferred@print@content@{id}")) {
    Some(Stored::Digested(content)) => Some(content),
    _ => None,
  }
}

/// Print the list `list`: digest every entry deferred for it, in document order, and mark it printed. With `None`, digest
/// every deferred entry of every list without marking any printed — the streaming yield's fallback (an anchor is built
/// and spilled with the fragment it is in, before a later `\printindex` could fill it), where the entries are typeset
/// as Perl typesets them, at once.
pub fn resolve_deferred_prints(list: Option<&str>) -> Result<()> {
  if let Some(list) = list {
    assign_value(
      &s!("lx@deferred@print@printed@{list}"),
      Stored::Bool(true),
      Some(Scope::Global),
    );
  }
  if lookup_int("lx@deferred@print@unresolved") <= 0 {
    return Ok(());
  }
  // A list with nothing pending has nothing to scan for: a `\cite` of a key whose `\bibitem` comes later (70c's
  // `b@<key>` lists), with a document's unprinted `\index` entries pending, would otherwise rescan them all, once per
  // cite (40k entries and 5k cites, release build: 20.9 s → 0.99 s).
  if let Some(list) = list
    && lookup_int(&s!("lx@deferred@print@pending@{list}")) <= 0
  {
    return Ok(());
  }
  // The entries below the low-water mark are all resolved: a scan starts at the first one still pending, so the
  // streaming yields, which resolve every list, scan each entry once; one list's scan stops at its last entry.
  let count = lookup_int("lx@deferred@print@count");
  let low = lookup_int("lx@deferred@print@low").max(1);
  let mut first_pending: Option<i64> = None;
  let mut scanned_to = count;
  for id in low..=count {
    let key = s!("lx@deferred@print@tokens@{id}");
    let Some(Stored::Tokens(tokens)) = lookup_value(&key) else {
      continue;
    };
    let entry_list = lookup_string(&s!("lx@deferred@print@list@{id}"));
    if let Some(list) = list
      && entry_list != list
    {
      first_pending.get_or_insert(id);
      continue;
    }
    assign_value(&key, Stored::None, Some(Scope::Global));
    let unresolved = lookup_int("lx@deferred@print@unresolved") - 1;
    assign_value(
      "lx@deferred@print@unresolved",
      Stored::Int(unresolved),
      Some(Scope::Global),
    );
    let pending_key = s!("lx@deferred@print@pending@{entry_list}");
    let pending = lookup_int(&pending_key) - 1;
    assign_value(&pending_key, Stored::Int(pending), Some(Scope::Global));
    let content = digest(tokens)?;
    assign_value(
      &s!("lx@deferred@print@content@{id}"),
      Stored::Digested(content),
      Some(Scope::Global),
    );
    if list.is_some() && pending <= 0 {
      scanned_to = id;
      break;
    }
  }
  assign_value(
    "lx@deferred@print@low",
    Stored::Int(first_pending.unwrap_or(scanned_to + 1)),
    Some(Scope::Global),
  );
  Ok(())
}

// **********************************************************************
// Digestion
// **********************************************************************

/// Digest a list of tokens independent from any current Gullet.
/// Typically used to digest arguments to primitives or constructors.
/// Returns a List containing the digested material.
pub fn digest<T: Into<Tokens>>(tokens: T) -> Result<Digested> {
  digest_tokens::<true>(tokens.into())
}

/// [`digest`] a hook's code as the plain input it is in TeX: a group it closes that was opened before it (an end
/// hook's `\egroup` closing its begin hook's `\bgroup`) does not end the digestion; the rest of the code is digested
/// in the enclosing group (Perl's `digest` stops there, Stomach.pm:150; OD #1248).
pub fn digest_hook_code<T: Into<Tokens>>(tokens: T) -> Result<Digested> {
  digest_tokens::<false>(tokens.into())
}

fn digest_tokens<const STOP_AT_OUTER_CLOSE: bool>(tokens: Tokens) -> Result<Digested> {
  if tokens.is_empty() {
    return Ok(Digested::default());
  }
  // Digestion is no part of an enclosing number scan (calc's `\widthof`
  // inside `\makebox[…]`'s width; see `gullet::NumberScan::suspend`).
  let _outside_scan = gullet::NumberScan::suspend();
  gullet::reading_from_mouth(Mouth::default(), || {
    gullet::unread(tokens);
    clear_prefixes(); // prefixes shouldn't apply here.
    let _arg_scope = ArgDigestScope::enter_argument();
    let mode = if lookup_bool_sym(crate::pin!("IN_MATH")) {
      TexMode::Math
    } else {
      TexMode::Text
    };
    let mut initdepth = stomach!().boxing.len();
    new_local_box_list();
    let stashed_before = fatal_stashed();
    while let Some(token) = match gullet::get_pending_comment() {
      Some(comment) => Some(comment),
      None => gullet::read_x_token(Some(true), false, None)?,
    } {
      // Raise any pending stomach-guard fatal + deadline/RSS checks. This
      // loop is a digestion path of its own — without a tick here, a runaway
      // confined to constructor-argument digestion set `pending_cycle_fatal`
      // at detection but nothing ever RAISED it (check_timeout's only call
      // site was digest_next_body), and the RSS soft cap / wall-clock
      // deadline were equally dead on this path. PR #249 review P2-6.
      check_timeout()?;
      // (a Fatal stashed while the list was read ends it, before and after the token: `fatal_stashed`)
      if stashed_while_read(stashed_before)? {
        break;
      }
      if delete_extra_brace(&token)? {
        continue;
      }
      // Done if we run out of tokens
      let invoked = invoke_token(&token)?;
      extend_box_list(invoked);
      if stashed_while_read(stashed_before)? {
        break;
      }

      let now = stomach!().boxing.len();
      if initdepth > now {
        // if we've closed the initial mode.
        if STOP_AT_OUTER_CLOSE {
          break;
        }
        initdepth = now;
      }
    }

    let mut digested_list = List::new(expire_local_box_list());
    digested_list.mode = Some(mode);
    digested_list.into()
  })
}

/// Whether the open until-body's own loop reads the next token: no group of the body is open inside it (an
/// unbalanced `\abstract{` has its `{` open), so its terminal ends it without closing one ([`until_terminal_inside_group`]).
pub fn until_body_at_own_level() -> bool {
  match lookup_value("lx@until@depth") {
    Some(Stored::Number(n)) => stomach!().boxing.len() <= n.0 as usize,
    _ => false,
  }
}

/// The current boxing level, as `lx@until@depth` records it.
pub fn boxing_depth() -> usize { stomach!().boxing.len() }

/// The environment begun with `\begin` that the open until-body is read in — LaTeX's `\@currenvir`, whose end
/// `\@checkend` checks — or `None` when the body is a begin code called as a command: a bare begin code
/// (`lx@env@bare@end`), or one whose innermost recorded environment is `{document}` (mn2e `\keywords{…}`,
/// mn2e.cls:993-1003, opens its body in the document's own environment, which LaTeX never checks against it). The
/// innermost frame that records an environment names it: `\begin`'s `current_environment`, or `lx@until@begun`, which
/// the kernel's `\begin{abstract}` (no environment frame of its own) leaves in its body's frame.
pub fn begun_environment() -> Option<String> {
  if lookup_value("lx@env@bare@end").is_some() || !until_body_at_own_level() {
    return None;
  }
  for frame in 0..=get_frame_depth() {
    if is_value_bound("lx@until@begun", Some(frame)) {
      return Some(lookup_string("lx@until@begun"));
    }
    if is_value_bound("current_environment", Some(frame)) {
      let open = lookup_string("current_environment");
      return (!open.is_empty() && open != "document").then_some(open);
    }
  }
  None
}

/// Return the digested `List` after reading and digesting a body from the its Gullet.
/// The body extends until the current level of boxing or environment is closed.
/// A bounded body's terminal token (`\lx@add@frontmatter@until`'s
/// `\lx@end@abstract`…) invoked INSIDE a group opened within that body — a
/// `{` group is a nested digest body here (and in Perl, TeX_Box.pool.ltxml:
/// 30-41), so the body's own loop never sees the token. LaTeX's rule for an
/// environment end met inside an open group is `\@checkend`'s "\begin{X}
/// ended by \end{Y}" (latex.ltx:15394) with the groups closed by the error
/// recovery; here the groups above the body are abandoned ([`abandon_stack_frame`]:
/// popped, `\aftergroup` discarded) with a Warning, and the body's
/// loop is told its terminal arrived (`lx@until@terminal@hit`). Returns true
/// when it acted. Witness: screenplay-pkg.tex:67 `\abstract{…\section` —
/// the section then lands at document level, as the brace-less form does.
pub fn until_terminal_inside_group(terminal: &Token) -> Result<bool> {
  if lookup_token("lx@until@terminal").as_ref() != Some(terminal) {
    return Ok(false);
  }
  let depth = match lookup_value("lx@until@depth") {
    Some(Stored::Number(n)) => n.0 as usize,
    _ => return Ok(false),
  };
  if stomach!().boxing.len() <= depth {
    return Ok(false); // the body's own loop will see it
  }
  let mut popped = 0usize;
  while !is_value_bound("lx@until@terminal", Some(0)) && get_frame_depth() > 0 && popped < 64 {
    abandon_stack_frame()?;
    popped += 1;
  }
  Warn!(
    "unexpected",
    terminal,
    s!(
      "{} inside {popped} open group(s): closing them (LaTeX: environment ended inside a group)",
      terminal.stringify()
    )
  );
  assign_value(
    "lx@until@terminal@hit",
    Stored::Token(*terminal),
    Some(Scope::Global),
  );
  Ok(true)
}

thread_local! {
  /// How many stack frames [`abandon_stack_frame`] has popped on this thread: a body whose
  /// boxing level was popped by an abandonment ends as at end of input (`digest_next_body`).
  static ABANDONED_FRAMES: Cell<u64> = const { Cell::new(0) };
}

/// Abandons the current group, tex.web §1335 `final_cleanup` style: the stack frame (and its
/// `boxing` entry, unless the group is non-boxing) is popped and its `\aftergroup` list is
/// discarded, never run. Used where open groups are unwound wholesale — `\end{document}`
/// (`\lx@finalize@document`, Perl latex_constructs.pool.ltxml:353-386) and a bounded body's
/// terminal met inside a group ([`until_terminal_inside_group`]).
///
/// Every body digesting inside an abandoned group then ends the way Perl's does: Perl pops only
/// the undo frame (`$STATE->popFrame`, latex_constructs.pool.ltxml:373) and flushes the gullet
/// (:386), so each enclosing `digestUntil` reads END OF INPUT (Stomach.pm:111) and pushes a dummy
/// trailer (Stomach.pm:130) — every body keeps its boxes. Here the `boxing` entry goes too (an
/// unbalanced `\abstract{…` otherwise leaves a bounded primitive closing the document frame,
/// screenplay-pkg.tex:67), so the bodies stop on the depth check instead; `digest_next_body`
/// counts that exit as running out, not as a close whose last box is the closer. Without it the
/// trailer split took each enclosing body's LAST REAL BOX: two nested environments open at
/// `\end{document}` lost the inner one whole (`\begin{quote}Q1. \begin{quote}Q2. After.`), and a
/// list or math left open by an upstream defect lost the rest of the document. Witnesses: the
/// powerdotDE manual (recall 26% → 98%), arXiv 1902.00853 (27,484 words), 2110.01778.
///
/// The frame's beforeAfterGroup hooks still run, and what they queue on `\aftergroup` is
/// discarded with the rest (setspace's `\lx@setspace@rearm`). This is a LaTeXML recovery
/// modelled on §1335 (groups left open, `\aftergroup` never run); TeX itself recovers a closer
/// met inside a group by `off_save`, whose inserted closer runs `unsave` and so does run
/// `\aftergroup`. Guard: `perfect_kernel_batch64zf::abandoned_group_discards_hook_queued_aftergroup`.
pub fn abandon_stack_frame() -> Result<()> {
  let nonboxing = lookup_bool_sym(crate::pin!("groupNonBoxing"));
  pop_stack_frame_with(nonboxing, false)?;
  ABANDONED_FRAMES.with(|count| count.set(count.get() + 1));
  Ok(())
}

fn abandoned_frame_count() -> u64 { ABANDONED_FRAMES.with(Cell::get) }

/// Runs `digestion` in a group of its own, as a text built ahead of its use and not read from the document: a tag a
/// reference prints (latexml_engine tags_refnums.rs `\lx@tag@intags@held`), a form cleveref typesets only at a reference
/// (latexml_package cleveref_sty.rs `\lx@cref@docformat`), whose text need not
/// close what it opens — the derived `\Cref` format `\MakeUppercase#2\color{blue}…`, whose `\MakeUppercase` takes
/// `\color` alone (2008.12750, 2604.24399). Whatever the digestion leaves is undone, so the document reads on as it
/// was: the groups it left open are popped as [`abandon_stack_frame`] pops one, their `\aftergroup` discarded, but not
/// counted as an abandonment, and the group is closed; the alignment brace count (tex.web's `align_state`, §789) is put
/// back, as the `{` such a text scanned is not the document's — left counted, a figure's tabular of two captioned
/// minipages read its next `&` as text and moved the following cell into the row above ("Missing } inserted",
/// "Extra alignment tab"; guards `perfect_kernel_batch78j::cleveref_format_form_keeps_the_alignment_brace_count`,
/// `::cleveref_format_form_keeps_an_alignment_row_end`). Returns the digestion's result and the group balance: the
/// groups it left open, or, negative, how many it closed that it did not open.
pub fn digest_in_own_group<T>(digestion: impl FnOnce() -> Result<T>) -> Result<(Result<T>, isize)> {
  let depth = get_frame_depth();
  let align = mark_align_group_count();
  bgroup();
  let value = digestion();
  let after = get_frame_depth();
  let balance = after as isize - (depth + 1) as isize;
  let closed = if after > depth {
    unwind_stack_frames_to(depth + 1).and_then(|_| egroup())
  } else {
    Ok(())
  };
  restore_align_group_count(align);
  closed?;
  Ok((value, balance))
}

/// Pops the groups above frame depth `depth` ([`digest_in_own_group`]). Returns how many it popped.
fn unwind_stack_frames_to(depth: usize) -> Result<usize> {
  let mut popped = 0;
  while get_frame_depth() > depth {
    let before = get_frame_depth();
    let nonboxing = lookup_bool_sym(crate::pin!("groupNonBoxing"));
    pop_stack_frame_with(nonboxing, false)?;
    popped += 1;
    if get_frame_depth() >= before {
      break;
    }
  }
  Ok(popped)
}

thread_local! {
  /// How many times the document ended inside open groups on this thread ([`end_inside_groups`]).
  static ENDS_INSIDE_GROUPS: Cell<u64> = const { Cell::new(0) };
}

/// The whatsit property of a construct a Fatal left unfinished, made by the salvage with what it had digested
/// ([`close_pending_list_as`], OD #251): a binding whose element the HTML does not show counts the words it keeps there.
/// The list a constructor's last argument closed carries it too, for the constructor's properties (OD #1185).
pub const SALVAGED: &str = "lx@salvaged";
/// Which part of a [`SALVAGED`] whatsit its closer filled with the boxes digested before the Fatal: `"argument"` (its
/// last) or `"body"`; none where its after-digest code failed (its arguments are whole).
pub const SALVAGED_PART: &str = "lx@salvaged@part";
/// A [`SALVAGED`] whatsit whose part was digested in a vertical mode: its paragraphs are its own ([`ends_paragraph`]).
const SALVAGED_VERTICAL: &str = "lx@salvaged@vertical";

/// The whatsit property of a construct the document ended inside of: `\end{document}` came while
/// its arguments or body were still being digested and abandoned their groups (tex.web §1335), so
/// it never ended — whatever came after the defect that left it open (a section, a bibliography)
/// is inside it. `Constructor::digest_to_whatsit` sets it ([`ends_inside_groups`] moved during the
/// digestion); the document lets every element such a whatsit opens auto-close
/// (`Document::open_element`), Perl's per-node `_autoclose` (Document.pm `canAutoClose`), so that
/// structure closes it instead of being held inside as `malformed:*` (1611.05714, 1101.1959,
/// physics0505113, math9805003). OXIDIZED_DESIGN #542.
pub const UNENDED: &str = "lx@unended";

/// Records that the document ended inside open groups (`\lx@finalize@document`): every
/// construct still digesting is [`UNENDED`].
pub fn end_inside_groups() { ENDS_INSIDE_GROUPS.with(|count| count.set(count.get() + 1)); }

/// How many times the document ended inside open groups on this thread, for [`UNENDED`].
pub fn ends_inside_groups() -> u64 { ENDS_INSIDE_GROUPS.with(Cell::get) }

/// The closers a frame owes: `off_save` (tex.web §1064-1065, latexml_engine tex_math.rs `left_right_group`) inserted
/// a `}` or `\endgroup` for a `\right`/`\middle` (or a `}` for an `\endgroup`, [`endgroup`]) that met this group, so
/// the author's own closer, when it comes, has already been used. The debt is a frame value; at every pop it moves to
/// the frame then innermost ([`pop_stack_frame`]), so it follows the stack to wherever that closer arrives.
/// OXIDIZED_DESIGN #530.
pub const OWED_BRACES: &str = "lx@owed@braces";
/// Bound in an alignment cell's frame while its template's `{` (`$\displaystyle{##}$`) is open — latexml_engine
/// tex_box.rs `\lx@template@bgroup`/`\lx@template@egroup`; a `}` that would close the frame closes it
/// ([`close_template_brace`]).
pub const TEMPLATE_BRACE_OPEN: &str = "lx@template@brace@open";
/// Beside [`TEMPLATE_BRACE_OPEN`]: whether the cell's template writes that `{` and its `}` (`\lx@template@bgroup`); where
/// it does not (`array`, `tabular`), no `}` of the template closes what the cell leaves open.
pub const TEMPLATE_HAS_BRACES: &str = "lx@template@has@braces";

/// A `}` met at the frame of an alignment cell whose template's `{` is open (`$\displaystyle{##}$`, [`TEMPLATE_BRACE_OPEN`]):
/// it closes that `{` (tex.web §789, the u-part's brace), the frame stays — `G_t(h)=}\det…` in an eqnarray cell
/// (2207.06932, 1912.10594). Whether it did.
pub fn close_template_brace() -> bool {
  if is_value_bound(TEMPLATE_BRACE_OPEN, Some(0)) && lookup_bool(TEMPLATE_BRACE_OPEN) {
    assign_value(TEMPLATE_BRACE_OPEN, false, None);
    true
  } else {
    false
  }
}
/// Whether `token`, read by the digestion loop, is a `}` — or a control sequence `\let` to one, `\egroup` — that
/// closes the template's `{` ([`close_template_brace`]); TeX makes no difference between them (tex.web §1067
/// `right_brace` is the command, whatever the token), so `$\displaystyle{a\egroup}$` closes the template's `{` and
/// meets the v-part's `}` at the math shift: "Extra }, or forgotten $", deleted (latexml_engine tex_box.rs
/// `\lx@template@egroup`). The common case — no mark live — costs one value lookup per control sequence.
pub fn closes_template_brace(token: &Token) -> bool {
  match token.get_catcode() {
    Catcode::END => close_template_brace(),
    cc if cc.is_active_or_cs() => {
      lookup_bool_sym(crate::pin!("lx@template@brace@open"))
        && gullet::is_right_brace(token)
        && close_template_brace()
    },
    _ => false,
  }
}
/// How many boxes of the cell's list came before the template's `{` (`\lx@template@bgroup`).
pub const TEMPLATE_BRACE_AT: &str = "lx@template@brace@at";

/// The cell's `}` closed the template's `{` ([`closes_template_brace`]): write the pair into the reversion, the `{` where
/// the template has it. So `tex=` is balanced (the template's `}` closes the cell's `{`), a font switch ends where TeX
/// ends it (`\bf a}b+w^{z`), and a script after the `}` is the group's, not a second one (`a^{2}}^{3}+{v`).
pub fn write_template_braces() {
  let brace = |token: Token| {
    let properties = stored_map!("isEmpty" => true);
    Digested::from(Tbox::new(
      pin!(""),
      lookup_font(),
      None,
      Tokens!(token),
      properties,
    ))
  };
  let (open, close) = (brace(T_BEGIN!()), brace(T_END!()));
  let at = lookup_int(TEMPLATE_BRACE_AT) as usize;
  with_box_list_mut_vec(|list| {
    list.insert(at.min(list.len()), open);
    list.push(close);
  });
}

/// The `\endgroup` twin of [`OWED_BRACES`].
pub const OWED_ENDGROUPS: &str = "lx@owed@endgroups";

/// The debt `key` bound on the innermost frame (0 when none).
pub fn owed_closers(key: &str) -> i64 {
  if is_value_bound(key, Some(0)) {
    lookup_int(key)
  } else {
    0
  }
}

/// Whether any frame open here owes a closer: without one, [`owed_closers`] is 0 on the innermost.
fn closers_owed() -> bool {
  lookup_int_sym(crate::pin!("lx@owed@braces")) != 0
    || lookup_int_sym(crate::pin!("lx@owed@endgroups")) != 0
}

/// Whether the innermost group is the `math_left_group` a `\left` opened (its group code, latexml_engine tex_math.rs
/// `\lx@math@left@group`).
pub fn in_left_group() -> bool {
  lookup_token_sym(crate::pin!("lx@group@code")) == Some(T_CS!("\\left"))
    && is_value_bound("lx@group@code", Some(0))
}

/// Whether the innermost group is the formula's own math shift (a frame that switched to math mode).
fn in_math_shift_group() -> bool {
  is_value_bound("MODE", Some(0))
    && matches!(lookup_mode(), m if m == crate::pin!("math") || m == crate::pin!("display_math"))
}

/// The closer a `}` is missing in the innermost group when that group is one `}` cannot close (tex.web §1069
/// `extra_right_brace`) — any group not opened by a begin-group token: the formula's math shift (`$`), the `\left`
/// group (`\right.`), a `\begingroup` group (`\endgroup`), and an argument group the engine opens to digest a
/// constructor's argument (a K9 group code: `\frac`, `\sqrt`, `\mathbf`), whose closer is its constructor's own. TeX
/// has no such group: LaTeX's `\frac` digests its argument inside `\begingroup…\endgroup`, so the message is TeX's for
/// that (`\endgroup`), where for `\sqrt`/`\mathbf` TeX's group is a math group its `}` would close. `None` for a group
/// `}` closes. OXIDIZED_DESIGN #530.
fn brace_cannot_close() -> Option<&'static str> {
  if in_math_shift_group() {
    Some("$")
  } else if in_left_group() {
    Some("\\right.")
  } else if (lookup_bool_sym(crate::pin!("groupNonBoxing"))
    && lookup_token_sym(crate::pin!("groupInitiator")).is_some_and(|t| is_begingroup(&t)))
    || is_value_bound("lx@group@code", Some(0))
  {
    Some("\\endgroup")
  } else {
    None
  }
}

/// Whether stack frame `n` (0 = innermost) is a group the document opened that tex.web §1064-1065 `off_save` closes:
/// a `{`/`\bgroup` group (`simple_group`, closer `}`), a `\begingroup` group (`semi_simple_group`, `\endgroup`) or a
/// `\left` group (`math_left_group`, `\right.`). The closer, or `None` for a frame LaTeXML's machinery opened — a
/// mode switch (box, formula, cell), an environment, a constructor's argument (a K9 group code) — which TeX has no
/// such group for. OXIDIZED_DESIGN #553.
fn off_save_closer_at(n: usize) -> Option<Token> {
  if is_value_bound("BOUND_MODE", Some(n)) {
    return None;
  }
  if is_value_bound("lx@group@code", Some(n)) {
    return value_in_frame("lx@group@code", n)
      .is_some_and(|code| matches!(code, Stored::Token(t) if t == T_CS!("\\left")))
      .then(|| T_CS!("\\right"));
  }
  if !is_value_bound("groupInitiator", Some(n)) {
    return None;
  }
  match value_in_frame("groupInitiator", n) {
    Some(Stored::Token(opener))
      if opener.get_catcode() == Catcode::BEGIN || opener.defined_as(&T_BEGIN!()) =>
    {
      Some(T_END!())
    },
    Some(Stored::Token(opener)) if is_begingroup(&opener) => Some(T_CS!("\\endgroup")),
    _ => None,
  }
}

/// The closer tex.web §1064-1065 `off_save` inserts for the innermost group when the document opened it: `}` for a
/// `{`/`\bgroup` group, `\endgroup` for a `\begingroup` group (`off_save_closer_at`; the `\left` group's `\right.`
/// has its own callers, `insert_missing_right_before`). OXIDIZED_DESIGN #553.
pub fn off_save_closer() -> Option<Token> { group_closer_at(0) }

/// [`off_save_closer`] of stack frame `n` (0 = innermost).
fn group_closer_at(n: usize) -> Option<Token> {
  off_save_closer_at(n).filter(|closer| *closer != T_CS!("\\right"))
}

/// The token that opened stack frame `n` (0 = innermost), when the frame is a group the document's tokens opened, `{`, `\bgroup`
/// or `\begingroup` (a `\left` group is a formula's), and the command that closes it.
pub fn group_commands_at(n: usize) -> Option<(Token, Token)> {
  let closer = group_closer_at(n)?;
  let command = if is_endgroup(&closer) {
    closer
  } else {
    T_CS!("\\egroup")
  };
  match value_in_frame("groupInitiator", n) {
    Some(Stored::Token(opener)) => Some((opener, command)),
    _ => None,
  }
}

/// [`Token::group_step`] by the token's meaning: 1 for `{`, `\bgroup`, `\begingroup`, -1 for what closes one, else 0.
pub fn group_step_as_meant(t: &Token) -> i32 {
  match t.group_step() {
    0 if t.defined_as(&T_BEGIN!()) || is_begingroup(t) => 1,
    0 if t.defined_as(&T_END!()) || is_endgroup(t) => -1,
    step => step,
  }
}

fn is_begingroup(t: &Token) -> bool { t.defined_as(&T_CS!("\\begingroup")) }

fn is_endgroup(t: &Token) -> bool { t.defined_as(&T_CS!("\\endgroup")) }

/// Marks a box's own frame, opened by the box reader (latexml_engine base_utilities boxes_lists.rs), with the depth of
/// the stack of tokens being invoked there, the depth of the box's reader, for the `}` an `\endgroup` gets ([`endgroup`]).
pub const BOX_GROUP: &str = "lx@box@group";
/// The depth of the stack of tokens being invoked when a `{`/`\bgroup` or `\begingroup` group opened, the token itself
/// on top ([`endgroup_inserts_brace`]).
const GROUP_DEPTH: &str = "lx@group@depth";
/// Bound on a frame for which an `\endgroup` has had its `}` inserted ([`endgroup`]): one insertion per group.
const OFF_SAVE_BRACE_INSERTED: &str = "lx@off@save@brace";

fn record_group_depth() {
  // GROUP_DEPTH, pinned.
  assign_frame_value_sym(
    crate::pin!("lx@group@depth"),
    Stored::Int(token_stack_depth() as i64),
  );
}

/// The depth a frame's group recorded under `key` ([`BOX_GROUP`], [`GROUP_DEPTH`]).
fn frame_depth(key: &str, n: usize) -> Option<usize> {
  if !is_value_bound(key, Some(n)) {
    return None;
  }
  match value_in_frame(key, n) {
    Some(Stored::Int(depth)) => usize::try_from(depth).ok(),
    _ => None,
  }
}

/// Whether frames `n` and `n + 1` are one box's: its reader's own frame ([`BOX_GROUP`]) inside the mode frame of the box
/// command that opened it.
pub fn frames_are_a_box(n: usize) -> bool {
  let initiator = value_in_frame("groupInitiator", n);
  is_value_bound("BOUND_MODE", Some(n))
    && is_value_bound(BOX_GROUP, Some(n))
    && initiator.is_some()
    && n + 1 < get_frame_depth()
    && is_value_bound("BOUND_MODE", Some(n + 1))
    && !is_value_bound(BOX_GROUP, Some(n + 1))
    && value_in_frame("groupInitiator", n + 1) == initiator
}

/// Whether an `\endgroup` met now gets the `}` tex.web §1064-1065 `off_save` inserts (once per frame): from the
/// innermost frame out, `{` groups and boxes ([`BOX_GROUP`]) whose `}` returns to the reader of the next frame, down to
/// the `\begingroup` group. Otherwise Perl's Error: a frame LaTeXML's machinery opened, or a binding's reader, is between.
fn endgroup_inserts_brace() -> bool {
  if is_value_bound(OFF_SAVE_BRACE_INSERTED, Some(0)) {
    return false;
  }
  // The depth of the reader that met the `\endgroup`, then of the one each closed group returns to; past a box only
  // an upper bound (the box command's own reader is below its box's, `\setbox0\hbox{…}`).
  let Some(mut reader) = token_stack_depth().checked_sub(1) else {
    return false;
  };
  let mut exact = true;
  let reads_here = |depth: usize, reader: usize, exact: bool| {
    if exact {
      depth == reader
    } else {
      depth <= reader
    }
  };
  let mut reaches = false;
  let mut n = 0;
  while n < get_frame_depth() {
    if is_value_bound("BOUND_MODE", Some(n)) {
      // A box the reader reads, inside its box command's own mode frame; a constructor's box argument (`\caption`'s
      // `\@@toccaption`) has none: TeX reads it as a macro's, which no `}` ends (endgroup_in_caption_keeps_one_error).
      let Some(depth) = frame_depth(BOX_GROUP, n).filter(|d| reads_here(*d, reader, exact)) else {
        break;
      };
      if !frames_are_a_box(n) {
        break;
      }
      (reader, exact) = (depth.saturating_sub(1), false);
      n += 2;
      continue;
    }
    // A `{` group reads its material at its own depth; a `\begingroup` group's is read by the reader below it.
    let Some(below) = frame_depth(GROUP_DEPTH, n).and_then(|depth| depth.checked_sub(1)) else {
      break;
    };
    match off_save_closer_at(n) {
      Some(closer) if gullet::is_right_brace(&closer) && reads_here(below + 1, reader, exact) => {
        (reader, exact) = (below, true);
      },
      Some(closer) if is_endgroup(&closer) => {
        // Not across math: the author's own `\endgroup` would then meet the math shift, where it closed the
        // `\begingroup` before (`x\begingroup{a\endgroup b}c\endgroup` in a formula); a box in math still reaches.
        reaches = reads_here(below, reader, exact) && !mode_outside_is_math(n);
        break;
      },
      _ => break,
    }
    n += 1;
  }
  if reaches {
    assign_frame_value(OFF_SAVE_BRACE_INSERTED, true);
  }
  reaches
}

/// Whether the innermost frame outside frame `n` that binds a mode binds math or display math.
fn mode_outside_is_math(n: usize) -> bool {
  (n + 1..get_frame_depth())
    .find(|m| is_value_bound("BOUND_MODE", Some(*m)))
    .is_some_and(|m| {
      matches!(value_in_frame("BOUND_MODE", m),
        Some(Stored::String(mode)) if arena::with(mode, |mode| mode.ends_with("math")))
    })
}

/// tex.web §1064-1065 `off_save`: an `\endgroup` that meets a group `}` closes gets that `}` first ("Missing }
/// inserted", an Error as TeX's) and is read again (Perl Stomach.pm:363-376 reports and pops nothing). OXIDIZED_DESIGN
/// #195.
fn insert_missing_brace_before_endgroup() -> Result<bool> {
  // Only the `\endgroup` read itself: a binding calling `endgroup()` from its own code keeps the Error.
  let Some(closer) = get_current_token().filter(is_endgroup) else {
    return Ok(false);
  };
  if !endgroup_inserts_brace() {
    return Ok(false);
  }
  Error!(
    "expected",
    "}",
    "Missing } inserted",
    s!("I've inserted a }} to close the group {closer} met.")
  );
  gullet::unread(Tokens::new(vec![T_END!(), closer]));
  // The author's own `}` is now surplus: where it meets a binding's frame it is deleted ([`delete_extra_brace`]).
  owe_inserted_closer(&T_END!());
  Ok(true)
}

/// Record that an inserted `closer` (`}` or `\endgroup`) took the place of the author's own: the innermost group owes
/// it ([`OWED_BRACES`] / [`OWED_ENDGROUPS`]), so that closer, when it comes and meets a group it cannot close, is
/// deleted as tex.web §1069 deletes it. OXIDIZED_DESIGN #530.
pub fn owe_inserted_closer(closer: &Token) {
  let owed = if *closer == T_END!() {
    OWED_BRACES
  } else {
    OWED_ENDGROUPS
  };
  assign_frame_value(owed, Stored::Int(owed_closers(owed) + 1));
}

/// Marks the frame of a formula `$…$` (or `\(…\)`) opened by `\lx@begin@inline@math` (latexml_engine tex_math.rs):
/// the inline formula tex.web §1046-1047 `insert_dollar_sign` ends. OXIDIZED_DESIGN #553.
pub const INLINE_FORMULA: &str = "lx@inline@formula";

/// Whether the innermost mode is an inline formula ([`INLINE_FORMULA`]) that a math shift read now would end: every
/// group opened inside it is one `off_save` closes on the way (`off_save_closer_at`), so the `$` tex.web §1047
/// inserts closes those groups (§1193 + §1064-1065) and then the formula. A formula held by a frame LaTeXML's
/// machinery opened (a constructor's argument, an environment, an alignment inside it) is not reached, nor is a
/// formula in an alignment, unmarked (latexml_engine tex_math.rs `\lx@begin@inline@math`).
pub fn inline_formula_reachable() -> bool { formula_reachable(INLINE_FORMULA) }

/// Marks the frame of a display `$$…$$` opened by `\lx@begin@display@math` outside an alignment (latexml_engine
/// tex_math.rs, latex_constructs sect07.rs): the display a math shift ends through the groups opened in it (tex.web
/// §1193 + §1064-1065), as [`INLINE_FORMULA`] marks an inline formula.
pub const DISPLAY_FORMULA: &str = "lx@display@formula";

/// Whether the innermost mode is a formula whose frame carries `flag` ([`INLINE_FORMULA`], [`DISPLAY_FORMULA`]) and
/// every group opened inside it is one `off_save` closes on the way (`off_save_closer_at`).
pub fn formula_reachable(flag: &str) -> bool {
  let depth = get_frame_depth();
  for n in 0..depth {
    if is_value_bound("BOUND_MODE", Some(n)) {
      return is_value_bound(flag, Some(n));
    }
    if off_save_closer_at(n).is_none() {
      return false;
    }
  }
  false
}

/// tex.web §1193 `cur_group=math_shift_group` for a `$$`/`\[` display: its own frame is on top ([`DISPLAY_FORMULA`],
/// its value the body's boxing level), no group open (math0612850, math0309133), no constructor argument (math0110279,
/// 2207.12569). Rule: cond-mat0304477, quant-ph0007032, 2110.14271; not reached: alg-geom9411003, 1212.6151, and a
/// bibliography entry ([`BIB_ENTRY`]). OD 1625.
pub fn display_ends_at_shift() -> bool {
  is_value_bound("BOUND_MODE", Some(0))
    && is_value_bound(DISPLAY_FORMULA, Some(0))
    && get_boxing_level() as i64 <= lookup_int(DISPLAY_FORMULA)
    && !lookup_bool(BIB_ENTRY)
}

/// The inserted ender of the formula `insert_dollar_sign` ends now: an inline formula a math shift reaches
/// ([`inline_formula_reachable`]) or a `$$`/`\[` display whose own frame is on top ([`display_ends_at_shift`]).
fn inserted_math_ender() -> Option<&'static str> {
  let mode = lookup_mode();
  if mode == crate::pin!("math") && inline_formula_reachable() {
    Some("\\lx@end@inline@math@inserted")
  } else if mode == crate::pin!("display_math") && display_ends_at_shift() {
    Some("\\lx@end@display@math@inserted")
  } else {
    None
  }
}

/// tex.web §1046-1047 `insert_dollar_sign` (§1064-1065 for a group's end): what an open formula cannot hold ends it —
/// "Missing $ inserted", its end read first and `again` after it; returns whether inserted. Perl has no such recovery
/// (OXIDIZED_DESIGN #553, OD 1625; 65d review f4, a18, a19). Guards `perfect_kernel_batch65n::*`, rows `display_*`.
pub fn insert_dollar_sign(again: Tokens) -> Result<bool> {
  let Some(ender) = inserted_math_ender() else {
    return Ok(false);
  };
  let held = if again.is_empty() {
    "the end of its input".to_string()
  } else {
    again.to_string()
  };
  Error!(
    "expected",
    "$",
    "Missing $ inserted",
    s!("I've inserted an end-math symbol before {held}, which the open formula cannot hold.")
  );
  let mut tokens = vec![T_CS!(ender)];
  tokens.extend(again.unlist());
  gullet::unread(Tokens::new(tokens));
  Ok(true)
}

/// The reading context a formula was opened in ([`gullet::reading_context`]), bound on its frame by its begin
/// (latexml_engine tex_math.rs, sect07.rs) through [`record_formula_input`].
const FORMULA_INPUT: &str = "lx@formula@input";
/// The depth half of [`FORMULA_INPUT`].
const FORMULA_INPUT_DEPTH: &str = "lx@formula@input@depth";
/// Set in a formula's frame once input ending in it has had its `$` inserted.
const FORMULA_DOLLAR_INSERTED: &str = "lx@formula@dollar@inserted";

/// Record on the innermost frame — the formula's, just begun — the reading context it was opened in.
pub fn record_formula_input() {
  let (serial, depth) = gullet::reading_context();
  assign_frame_value(FORMULA_INPUT, Stored::Int(serial as i64));
  assign_frame_value(FORMULA_INPUT_DEPTH, Stored::Int(depth as i64));
}

/// The input of an argument digested on its own (`\footnote{note $ a = b}`) ending inside the formula opened in it: the
/// `$` of [`insert_dollar_sign`], once per formula. Not for a formula opened outside that input (as
/// [`left_group_input_ended`]), the document's own input (`\end`'s rule, sect13.rs) or a `.bib` field (its own bound).
fn close_formula_at_input_end() -> Result<bool> {
  let (current, current_depth) = gullet::reading_context();
  if current_depth == 0 || digesting_bib_field() {
    return Ok(false);
  }
  let Some(frame) = (0..get_frame_depth()).find(|n| is_value_bound("BOUND_MODE", Some(*n))) else {
    return Ok(false);
  };
  let (Some(Stored::Int(serial)), Some(Stored::Int(depth))) = (
    value_in_frame(FORMULA_INPUT, frame),
    value_in_frame(FORMULA_INPUT_DEPTH, frame),
  ) else {
    return Ok(false);
  };
  if (serial != current as i64 && depth <= current_depth as i64)
    || value_in_frame(FORMULA_DOLLAR_INSERTED, 0).is_some()
    || inserted_math_ender().is_none()
  {
    return Ok(false);
  }
  assign_frame_value(FORMULA_DOLLAR_INSERTED, Stored::Int(1));
  insert_dollar_sign(Tokens!())
}

/// Whether an open formula ends at `token`, a constructor by meaning: one that opens display math — the `$$`/`\[` one,
/// `\lx@begin@display@math`, or an environment's declared in `display_math` (`salvage_end` marks an opener) — or the end
/// code of the environment around it ([`is_end_code_around_formula`]). Mode first: text pays one value read per token.
fn ends_open_formula(token: &Token) -> bool {
  let mode = lookup_mode();
  if mode != crate::pin!("math") && mode != crate::pin!("display_math") {
    return false;
  }
  opens_display_environment(token).is_some_and(|opens| {
    opens
      || token.defined_as(&T_CS!("\\lx@begin@display@math"))
      || is_end_code_around_formula(token)
  })
}

/// Whether the constructor `token` is an environment's `\begin{X}` declared in `display_math`; `None` if no constructor.
fn opens_display_environment(token: &Token) -> Option<bool> {
  let display = Some(crate::pin!("display_math"));
  with_meaning(token, |meaning| match meaning {
    Some(Stored::Constructor(d)) => {
      Some(d.salvage_end.is_some() && d.declared_mode.and_then(|declared| declared.mode) == display)
    },
    _ => None,
  })
}

/// Whether `token` ends a display environment ([`ended_environment`]) and is met in a display: `\endX` holds its own `$$`,
/// which ends whatever display is open (`$$a+b\]` under amsmath, whose `\]` is `\end{equation*}`): no `$` is missing.
fn ends_display_itself(token: &Token) -> bool {
  lookup_mode() == crate::pin!("display_math")
    && ended_environment(token)
      .is_some_and(|name| opens_display_environment(&T_CS!(s!("\\begin{{{name}}}"))) == Some(true))
}

/// Whether the constructor `token` is what `\end{X}` runs (latex.ltx:15384 `\csname end#1\endcsname`) for the
/// environment X begun before the open formula: `\endX` itself (amsthm's `\endproof`), no math ender. A macro `\endX`
/// is not looked into: its one command may be `\\`, legal in a formula (1602.01187; row INLINEPFEND).
fn is_end_code_around_formula(token: &Token) -> bool {
  let Some(formula) = (0..get_frame_depth()).find(|n| is_value_bound("BOUND_MODE", Some(*n)))
  else {
    return false;
  };
  if open_environment_frame().is_none_or(|environment| environment <= formula) {
    return false;
  }
  *token == T_CS!(s!("\\end{}", lookup_string("current_environment")))
    && !token.defined_as(&T_CS!("\\lx@end@display@math"))
    && !token.defined_as(&T_CS!("\\lx@end@inline@math"))
}

/// How many source lines past a `\par` read in an inline formula [`formula_continues_past_par`] looks at.
const PAR_LOOKAHEAD_LINES: usize = 40;
/// How many tokens past such a `\par` it looks at.
const PAR_LOOKAHEAD_TOKENS: usize = 2000;
/// How many characters of source text it copies to tokenize (a one-line source holds the whole document on its
/// current line), so that a `\par` costs at most this much however long the line.
const PAR_LOOKAHEAD_CHARS: usize = 16_000;
/// How deep it follows a macro into the macros of its body ([`lookahead_command`]).
const PAR_LOOKAHEAD_DEPTH: usize = 3;
/// How many body tokens it examines in all, following macros.
const PAR_LOOKAHEAD_BODY_TOKENS: usize = 512;

/// The primitives tex.web §1046 makes a non-math mode meet with `insert_dollar_sign` — math-only commands, whatever
/// LaTeXML defines them as: `\left`/`\middle`/`\right` (`left_right`), the generalized fractions (`above`),
/// `\mathchar`, `\delimiter`, `\radical`, `\mathaccent`, the math classes (`math_comp`; not `\underline`, which LaTeX
/// makes good in text), `\mathchoice`, `\vcenter`, `\nonscript`, `\mkern`, `\mskip`, the limit switches and the
/// styles. A token is matched by its meaning's own name, so `\let\lft\left` is one too.
const MATH_ONLY_PRIMITIVES: &[&str] = &[
  "\\left",
  "\\middle",
  "\\right",
  "\\over",
  "\\atop",
  "\\above",
  "\\overwithdelims",
  "\\atopwithdelims",
  "\\abovewithdelims",
  "\\mathchar",
  "\\delimiter",
  "\\radical",
  "\\mathaccent",
  "\\mathord",
  "\\mathop",
  "\\mathbin",
  "\\mathrel",
  "\\mathopen",
  "\\mathclose",
  "\\mathpunct",
  "\\mathinner",
  "\\overline",
  "\\mathchoice",
  "\\vcenter",
  "\\nonscript",
  "\\mkern",
  "\\mskip",
  "\\limits",
  "\\nolimits",
  "\\displaylimits",
  "\\displaystyle",
  "\\textstyle",
  "\\scriptstyle",
  "\\scriptscriptstyle",
];

/// What the look-ahead past a `\par` stops at undecided, by name or by meaning (`\let\endgraf\par`, a macro whose
/// body holds one — `\medskip`'s `\vskip`, `\section`'s `\par`): a paragraph's end, or a command inline math cannot
/// hold (tex.web §1046 `mmode+par_end`, `stop`, `vskip`, `hrule`, `un_vbox`, `valign`; an environment's end or begin;
/// an alignment's `\cr`), or a formula's opener. And `\catcode`: TeX tokenizes what follows it under the new codes,
/// so the look-ahead's tokens past it are not the ones TeX reads (`\catcode`\_=12 a_b`; a macro whose body holds one).
/// A primitive that changes codes in its closure (`\makeatletter`, `\obeylines`) is not seen; only `\catcode` is.
const PAR_LOOKAHEAD_STOPS: &[&str] = &[
  "\\par",
  "\\lx@normal@par",
  "\\endgraf",
  "\\end",
  "\\begin",
  "\\vskip",
  "\\vfil",
  "\\vfill",
  "\\vss",
  "\\vfilneg",
  "\\hrule",
  "\\unvbox",
  "\\unvcopy",
  "\\valign",
  "\\cr",
  "\\crcr",
  "\\(",
  "\\[",
  "\\]",
  "\\catcode",
];

/// What a control sequence met by the look-ahead past a `\par` tells it ([`lookahead_command`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum LookaheadCommand {
  /// Math-only by its current meaning — what tex.web §1046 meets with `insert_dollar_sign` outside math: a control
  /// sequence (`\let` to a sub- or superscript mark included) whose definition is LaTeXML's for math only (a DefMath
  /// symbol; a constructor or primitive that requires math, Perl's `requireMath`) or one of TeX's math-only
  /// primitives ([`MATH_ONLY_PRIMITIVES`]).
  MathOnly,
  /// Neither: typeset in text, its arguments (if any) braced or bracketed groups the look-ahead steps over.
  Neutral,
  /// The look-ahead cannot go past it: it ends the paragraph or the formula ([`PAR_LOOKAHEAD_STOPS`], a definition
  /// that leaves horizontal mode), or it reads what follows in a way the look-ahead cannot follow — a verbatim,
  /// semi-verbatim or delimited parameter (`\url`, `\ref`, `\def\a#1.{…}`), a macro whose expansion is code
  /// (`\verb`, whose argument's delimiter is any character), a `$` or `&` in its body, or bounds run out.
  GiveUp,
}

/// What the control sequence or active character `token` tells the look-ahead past a `\par`, by its current meaning
/// ([`LookaheadCommand`]), nothing expanded. A definition's parameters are read from its parameter list: any verbatim,
/// semi-verbatim or delimited one gives up. A macro whose body is tokens is followed into the control sequences of
/// that body, `depth` levels deep, for what it stops at or cannot follow (`\lstinline` = `\leavevmode\lx@lstinline`,
/// whose code reads a verbatim argument; `\medskip` = `\vskip…`); `budget` bounds the body tokens examined.
fn lookahead_command(token: &Token, depth: usize, budget: &mut usize) -> LookaheadCommand {
  use LookaheadCommand::*;
  if token.with_str(|name| PAR_LOOKAHEAD_STOPS.contains(&name)) {
    return GiveUp;
  }
  let defn: Rc<dyn Definition> = match lookup_meaning(token) {
    None => return Neutral,
    Some(Stored::Token(t)) => {
      return match t.get_catcode() {
        Catcode::SUPER | Catcode::SUB => MathOnly,
        Catcode::MATH | Catcode::ALIGN => GiveUp,
        _ => Neutral,
      };
    },
    Some(Stored::MathPrimitive(_)) => return MathOnly,
    Some(Stored::Constructor(d)) => d,
    Some(Stored::Primitive(d)) => d,
    Some(Stored::Expandable(d)) => d,
    Some(Stored::Conditional(d)) => d,
    Some(_) => return Neutral,
  };
  if defn
    .get_cs()
    .with_str(|name| PAR_LOOKAHEAD_STOPS.contains(&name))
  {
    return GiveUp;
  }
  let mode = defn.declared_mode();
  if mode.as_ref().is_some_and(|mode| mode.leave_horizontal) {
    return GiveUp;
  }
  if defn.get_parameters().is_some_and(|params| {
    params.get_parameters().iter().any(|param| {
      param.semiverbatim.is_some()
        || arena::with(param.name, |name| {
          name.contains("erbatim") || name.contains("Until") || name == "Match"
        })
    })
  }) {
    return GiveUp;
  }
  if mode.is_some_and(|mode| mode.require_math)
    || defn
      .get_cs()
      .with_str(|name| MATH_ONLY_PRIMITIVES.contains(&name))
  {
    return MathOnly;
  }
  match defn.get_expansion() {
    Some(ExpansionBody::Closure(_)) => GiveUp,
    Some(ExpansionBody::Tokens(body)) => {
      if depth >= PAR_LOOKAHEAD_DEPTH {
        return GiveUp;
      }
      for inner in body.unlist_ref() {
        if *budget == 0 {
          return GiveUp;
        }
        *budget -= 1;
        match inner.get_catcode() {
          Catcode::MATH | Catcode::ALIGN => return GiveUp,
          code
            if code.is_active_or_cs()
              && inner != token
              && lookahead_command(inner, depth + 1, budget) == GiveUp =>
          {
            return GiveUp;
          },
          _ => {},
        }
      }
      Neutral
    },
    None => Neutral,
  }
}

/// Whether the inline formula a `\par` is read in goes on past it: OXIDIZED_DESIGN #553 as narrowed (66w). The
/// input is looked at, not read ([`gullet::peek_upcoming_tokens`], unexpanded, each token by its current meaning),
/// as far as the formula's would-be closer — the next `$` or `\)` — within the paragraph after the `\par`. The
/// formula continues when the material before that closer holds a math-only token (a `_`/`^`, or a command that is
/// `LookaheadCommand::MathOnly`): the author split the formula with a blank line and the math goes on (hep-th9402135
/// `$Z_{YM}(\epsilon) =` ⏎⏎ `\int_{\cal A} … D A$`, whose ending put every later `$` of the paragraph out of step,
/// Fatal TooManyErrors). It does not when no math-only token comes first — that `$` opens the next paragraph's own
/// formula, and the `\par` ends this one (tex.web §1047, a forgotten `$`) — nor on any doubt: no closer before the
/// paragraph's end (`PAR_LOOKAHEAD_STOPS`), the bounds (`PAR_LOOKAHEAD_LINES`, `PAR_LOOKAHEAD_TOKENS`,
/// `PAR_LOOKAHEAD_CHARS`), a closer inside a group, a bracket or a `$$`, a `}` closing a group the look-ahead did not
/// see open, an `&`, a command it cannot follow (`LookaheadCommand::GiveUp`: `\verb|make_all|`, `\lstinline`, `\url`).
/// The arguments of a command that is not math-only are not looked into: a `*` right after it, then every `[…]` and
/// `{…}` group in a row (`\cite[p.~2]{smith_2001}`, `\ref*{eq_1}`, `\includegraphics[width=1cm]{fig_1}`,
/// `\citep[e.g.][]{a_b}`) — their scripts may be a key's or a file name's, never typeset; any other group is
/// (`{\cf^{1}/G}$`, `\left[0,1\right)`). The look-ahead starts after the judged `\par`, its leading `\par`s and spaces
/// skipped — an `\obeylines` line end's active `^^M` among them (hep-ph9809328).
pub fn formula_continues_past_par() -> bool {
  if lookup_mode() != crate::pin!("math") || !inline_formula_reachable() {
    return false;
  }
  let upcoming = gullet::peek_upcoming_tokens(
    PAR_LOOKAHEAD_LINES,
    PAR_LOOKAHEAD_CHARS,
    PAR_LOOKAHEAD_TOKENS,
  );
  par_lookahead_verdict(upcoming) == Some(true)
}

/// Whether `token` is `\par` or means it (`\endgraf`, an active `^^M` under plain's `\obeylines`).
fn means_par(token: &Token) -> bool {
  *token == T_CS!("\\par")
    || matches!(lookup_meaning(token), Some(Stored::Constructor(d))
      if d.get_cs().with_str(|name| name == "\\lx@normal@par"))
}

/// Where the look-ahead past a `\par` is relative to a command's arguments.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ArgumentPosition {
  /// Not after a command.
  None,
  /// Right after a control sequence that is not math-only: a `*`, a `[…]` or a `{…}` is its argument.
  Command,
  /// Right after such an argument: a `[…]` or a `{…}` is its next one.
  Argument,
}

/// [`formula_continues_past_par`]'s decision over the `upcoming` tokens: `Some(math_only_seen)` at the closer,
/// `None` when undecided.
fn par_lookahead_verdict(upcoming: impl Iterator<Item = Token>) -> Option<bool> {
  let mut tokens = upcoming.peekable();
  let mut math_only = false;
  let mut depth = 0usize;
  // The brace depth below which every group is an argument, not looked into (`None`: none open).
  let mut opaque_from: Option<usize> = None;
  // The brace depth of an open bracketed argument `[…]`, not looked into.
  let mut bracket_at: Option<usize> = None;
  let mut position = ArgumentPosition::None;
  let mut leading = true;
  let mut budget = PAR_LOOKAHEAD_BODY_TOKENS;
  // The commands already classified, so a repeated macro costs its body once.
  let mut seen: Vec<(Token, LookaheadCommand)> = Vec::new();
  while let Some(token) = tokens.next() {
    let code = token.get_catcode();
    // The `\par`s and spaces of the blank lines themselves (an active `^^M` let to `\par` under `\obeylines`).
    if leading && (code == Catcode::SPACE || means_par(&token)) {
      continue;
    }
    leading = false;
    let opaque = opaque_from.is_some() || bracket_at.is_some();
    let after_command = position != ArgumentPosition::None;
    match code {
      Catcode::SPACE | Catcode::COMMENT | Catcode::MARKER => continue,
      // TeX's alphabetic constant: a `_` or `^` after a `` ` `` is a character code (`\char`_`, `\lccode`^`),
      // inert. Only those two are stepped over: a quoted `` `$x_1$' `` or `` `\ref{a_b}' `` keeps its `$` or its
      // command, which decide as they would anywhere else.
      Catcode::OTHER if token == T_OTHER!("`") => {
        if tokens
          .peek()
          .is_some_and(|next| matches!(next.get_catcode(), Catcode::SUB | Catcode::SUPER))
        {
          tokens.next();
        }
        position = ArgumentPosition::None;
        continue;
      },
      Catcode::MATH => {
        let display = tokens
          .peek()
          .is_some_and(|next| next.get_catcode() == Catcode::MATH);
        return (depth == 0 && !opaque && !display).then_some(math_only);
      },
      Catcode::ALIGN => return None,
      Catcode::BEGIN => {
        if after_command && !opaque {
          opaque_from = Some(depth);
        }
        depth += 1;
        position = ArgumentPosition::None;
        continue;
      },
      Catcode::END => {
        depth = depth.checked_sub(1)?;
        if bracket_at.is_some_and(|at| at > depth) {
          return None;
        }
        position = ArgumentPosition::None;
        if opaque_from == Some(depth) {
          opaque_from = None;
          position = ArgumentPosition::Argument;
        }
        continue;
      },
      Catcode::OTHER if !opaque && after_command => {
        if position == ArgumentPosition::Command && token == T_OTHER!("*") {
          continue;
        }
        if token == T_OTHER!("[") {
          bracket_at = Some(depth);
          position = ArgumentPosition::None;
          continue;
        }
      },
      Catcode::OTHER if bracket_at == Some(depth) && token == T_OTHER!("]") => {
        bracket_at = None;
        position = ArgumentPosition::Argument;
        continue;
      },
      _ => {},
    }
    position = ArgumentPosition::None;
    if code.is_active_or_cs() {
      if token == T_CS!("\\)") {
        return (depth == 0 && !opaque).then_some(math_only);
      }
      let command = match seen.iter().find(|(known, _)| *known == token) {
        Some((_, command)) => *command,
        None => {
          let command = lookahead_command(&token, 0, &mut budget);
          seen.push((token, command));
          command
        },
      };
      match command {
        LookaheadCommand::GiveUp => return None,
        LookaheadCommand::MathOnly => math_only |= !opaque,
        // A math-only command's groups and brackets are math, looked into (`\left[0,1\right)`, `\in [0,1)`).
        LookaheadCommand::Neutral if code == Catcode::CS => position = ArgumentPosition::Command,
        LookaheadCommand::Neutral => {},
      }
    } else if !opaque && matches!(code, Catcode::SUPER | Catcode::SUB) {
      math_only = true;
    }
  }
  None
}

/// The `}` a `\left`/`\middle`/`\right` delimiter scan put back after "Missing delimiter" (latexml_engine tex_math.rs
/// `missing_delimiter`, [`mark_put_back_brace`]). The mark lives as long as that brace: a serial bound on the frame
/// innermost when it was put back — inside the formula, so it dies with the formula at the latest — and valid only
/// while it equals the live serial ([`PUT_BACK_LIVE`]), which the next `}` digested anywhere clears
/// (`take_put_back_mark` in `delete_extra_brace` and at [`invoke_token`]). OXIDIZED_DESIGN #530.
pub const PUT_BACK_BRACE: &str = "lx@putback@brace";
/// The serial of the one live put-back mark (0: none), global.
pub const PUT_BACK_LIVE: &str = "lx@putback@live";

/// Mark the `}` a delimiter scan is putting back ([`PUT_BACK_BRACE`]).
pub fn mark_put_back_brace() {
  let serial = lookup_int("lx@putback@serial") + 1;
  assign_value(
    "lx@putback@serial",
    Stored::Int(serial),
    Some(Scope::Global),
  );
  assign_value(PUT_BACK_LIVE, Stored::Int(serial), Some(Scope::Global));
  assign_frame_value(PUT_BACK_BRACE, Stored::Int(serial));
}

/// Whether `token` is the `}` a delimiter scan put back; any `}` clears the mark.
fn take_put_back_mark(token: &Token) -> bool {
  // The hottest digestion path: no live mark (almost always) answers before the brace test's meaning lookup.
  let live = lookup_int_sym(crate::pin!("lx@putback@live"));
  if live == 0 || !gullet::is_right_brace(token) {
    return false;
  }
  assign_value(PUT_BACK_LIVE, Stored::Int(0), Some(Scope::Global));
  lookup_int(PUT_BACK_BRACE) == live
}

/// The put-back `}` meeting the formula's own math shift: deleted per §1069, "Extra }, or forgotten $", an Error, as TeX
/// and Perl err there.
fn delete_put_back_brace() -> Result<bool> {
  if !in_math_shift_group() {
    return Ok(false);
  }
  Error!(
    "unexpected",
    "}",
    "Extra }, or forgotten $",
    "The } a delimiter scan put back has no group to close in the formula; it is deleted."
  );
  Ok(true)
}

/// Whether a `}` would close a frame its reader did not open (a binding's argument, another reader's `{`); a mode
/// frame is egroup's, an open template `{` the cell's ([`close_template_brace`]), and in math the `}` closes the TeX
/// math field (`$\sqrt{\left[ {x \right]} y}$`).
fn brace_meets_foreign_frame() -> bool {
  if is_value_bound("BOUND_MODE", Some(0))
    || (is_value_bound(TEMPLATE_BRACE_OPEN, Some(0)) && lookup_bool(TEMPLATE_BRACE_OPEN))
    || arena::with(lookup_mode(), |mode| mode.ends_with("math"))
  {
    return false;
  }
  off_save_closer_at(0).is_none_or(|closer| !gullet::is_right_brace(&closer))
    || frame_depth(GROUP_DEPTH, 0) != Some(token_stack_depth())
}

/// An author's `}` that tex.web §1069 `extra_right_brace` deletes:
/// * one whose place an inserted one took (frame debt [`OWED_BRACES`]) meeting a group `}` cannot close — "Extra },
///   or forgotten $" / "\right." / "\endgroup" — or a frame its reader did not open ("Too many }'s"), a Warning
///   (user ruling 2026-10-11: TeX-only, and the deletion is TeX's recovery for our own insertion);
/// * the `}` a delimiter scan put back ([`PUT_BACK_BRACE`]: `$\left\{ x \right}$`, `\mbox{$\left\{ x \right}$}`)
///   meeting the formula's own math shift — "Extra }, or forgotten $", an Error, as TeX and Perl err there.
///
/// Any other `}` at the formula's frame is `digest_next_body`'s (the general §1069 deletion of an inline formula's stray
/// brace, OXIDIZED_DESIGN #553). Checked before the digestion loops could take the brace for a group end (65d reviews
/// r1/r3/r5). OXIDIZED_DESIGN #530.
fn delete_extra_brace(token: &Token) -> Result<bool> {
  if !gullet::is_right_brace(token) {
    return Ok(false);
  }
  let put_back = take_put_back_mark(token);
  if owed_closers(OWED_BRACES) > 0
    && let Some(message) = brace_cannot_close()
      .map(|forgotten| s!("Extra }}, or forgotten {forgotten}"))
      .or_else(|| brace_meets_foreign_frame().then(|| s!("Too many }}'s")))
  {
    assign_frame_value(OWED_BRACES, Stored::Int(owed_closers(OWED_BRACES) - 1));
    Warn!(
      "unexpected",
      "}",
      message,
      "The } of a group closed earlier by an inserted } is deleted."
    );
    return Ok(true);
  }
  if put_back {
    return delete_put_back_brace();
  }
  Ok(false)
}

/// The reading context a `\left` was read in ([`gullet::reading_context`]: serial and depth), bound on its group's
/// frame by `\lx@math@left@group` (latexml_engine tex_math.rs) through [`record_left_group_input`].
const LEFT_INPUT: &str = "lx@left@input";
/// The depth half of [`LEFT_INPUT`].
const LEFT_INPUT_DEPTH: &str = "lx@left@input@depth";
/// Set in a `\left` group's frame once input ending in it has had its `\right.` inserted.
const LEFT_RIGHT_INSERTED: &str = "lx@left@right@inserted";

/// Record on the innermost frame — the `\left` group, whose group code `\lx@math@left@group` has just set — the reading
/// context the `\left` was read in, for `close_left_group_at_input_end`.
pub fn record_left_group_input() {
  let (serial, depth) = gullet::reading_context();
  assign_frame_value(LEFT_INPUT, Stored::Int(serial as i64));
  assign_frame_value(LEFT_INPUT_DEPTH, Stored::Int(depth as i64));
}

/// Whether the input that just ran out is the one the innermost `\left` group was opened in, or encloses it: the
/// group's recorded reading context ([`record_left_group_input`]) is the current one, or one nested in it that has
/// ended. Not when the `\left` was read outside the input that ended — a binding's `\left( \lx@xmarg{…}{#1} \right)`
/// (physics.sty's `\left(#1\right)`, 2605.02768 `\cosh(a\over 2)`, 2606.01486 `\expval{a \over b}`) digests its
/// argument from a mouth of its own, and that argument's end is no end of the `\left`'s input. A group without a
/// record (none bound on its frame) counts as opened here.
fn left_group_input_ended() -> bool {
  let (Some(Stored::Int(serial)), Some(Stored::Int(depth))) = (
    value_in_frame(LEFT_INPUT, 0),
    value_in_frame(LEFT_INPUT_DEPTH, 0),
  ) else {
    return true;
  };
  let (current, current_depth) = gullet::reading_context();
  serial == current as i64 || depth > current_depth as i64
}

/// Input ending inside a `\left` group (its group code, latexml_engine tex_math.rs `\lx@math@left@group`) that was
/// opened in that input ([`left_group_input_ended`]) — an argument such as `\frac{\left( a}{b}`, whose digestion reads
/// its own tokens only, or the document's end: tex.web §1065 `off_save` inserts `\right.` ("Missing \right. inserted"),
/// which closes the group where it stands; without it the group stayed open past the argument and the formula
/// swallowed the paragraphs after it. A `\left` read outside the ending input stays open: tex.web §1191-1192, only its
/// `\right` or an error closes the `math_left_group`, and an argument's end is no end of input for TeX at all — the
/// argument is a `{…}` group inside the `\left` group (physics.sty's `\left(#1\right)`: closing the outer group there
/// made the binding's own `\right` "Extra \right.", 2605.02768, or a later `\lx@hidden@egroup` meet an `aligned` row's
/// `\begingroup`, 2606.01486). A Warning: TeX errs, Perl reports the open group only at the document's end, and the
/// inserted `\right.` is TeX's recovery (user ruling 2026-10-11 on TeX-only errors). Returns whether `\right.` was
/// inserted. OXIDIZED_DESIGN #530. Guards `perfect_kernel_batch65d::formula_end_closes_an_open_left`,
/// `perfect_kernel_batch66g::*`.
fn close_left_group_at_input_end() -> bool {
  if !in_left_group()
    || !left_group_input_ended()
    || value_in_frame(LEFT_RIGHT_INSERTED, 0).is_some()
  {
    return false;
  }
  // Once per group: a `\left` read in text (a document's `\newcommand\at[2]{\left.#1\right|_{#2}}` met outside math:
  // svjour3 1404.4148 and 8 more) opens a group the inserted `\right.` cannot close, which then met every later end of
  // input and inserted it again without end (Fatal Stomach:Recursion after 25,640 Warnings).
  assign_frame_value(LEFT_RIGHT_INSERTED, Stored::Int(1));
  insert_missing_right_before(Tokens!());
  true
}

/// tex.web §1065 `off_save` for the `\left` group: "Missing \right. inserted", and `\right.` read before `again` (the
/// primitive that met the group, read again). A Warning: TeX errs, Perl does not model it, and the inserted `\right.`
/// is TeX's recovery (user ruling 2026-10-11). OXIDIZED_DESIGN #530.
pub fn insert_missing_right_before(again: Tokens) {
  Warn!(
    "expected",
    "\\right",
    "Missing \\right. inserted",
    "A \\left group ended without its \\right; a null \\right. closes it."
  );
  let mut tokens = vec![T_CS!("\\right"), T_OTHER!(".")];
  tokens.extend(again.unlist());
  gullet::unread(Tokens::new(tokens));
}

/// Whether a `}` meeting the formula's math shift group closes a construct digested as a unit that holds the formula:
/// a box body (the mode frame just outside the formula, frame 1, switched by a command on its own `{` — `\mbox{$x}`,
/// `\hbox{$x}`, `\fbox{$x}`; not an environment `\begin{X}`) or an argument digested on its own (`\caption{$x} cap}`,
/// `\section{$x} sec}`: the `}` is the argument's own closing brace, [`gullet::isolated_input_ends_here`]). The formula
/// cannot escape such a construct, so it ends at the `}` with it. Any other `}` there — at the paragraph's level, in an
/// environment, in a plain `{…}` group (`{\bf $x} y$`) — is the extra brace tex.web §1069 deletes, and the formula goes on.
/// OXIDIZED_DESIGN #553.
fn formula_ends_with_its_unit() -> bool {
  let box_body = get_frame_depth() > 1
    && is_value_bound("BOUND_MODE", Some(1))
    && match value_in_frame("groupInitiator", 1) {
      Some(Stored::Token(opener)) => !opener.with_str(|name| name.starts_with("\\begin{")),
      // A mode frame with no recorded opener: machinery's, ended with the formula as before.
      _ => true,
    };
  box_body || gullet::isolated_input_ends_here()
}

/// The `X` of the DefEnvironment whose own end `token` is: the constructor `\end{X}` that pops the environment's frame, or
/// the one a theorem's `\endX` expands to.
fn ended_environment(token: &Token) -> Option<String> {
  let ended = |name: &str| {
    ["\\end{", "\\lx@env@bare@end@"]
      .iter()
      .find_map(|end| name.strip_prefix(end))
      .map(|rest| rest.strip_suffix('}').unwrap_or(rest).to_string())
  };
  let name = (token.get_catcode() == Catcode::CS)
    .then(|| token.with_str(ended))
    .flatten()?;
  with_meaning(token, |meaning| {
    matches!(meaning, Some(Stored::Constructor(_)))
  })
  .then_some(name)
}

/// Whether `token` is a DefEnvironment's own end ([`ended_environment`]).
fn is_environment_end(token: &Token) -> bool { ended_environment(token).is_some() }

/// [`insert_missing_right_before`] the one token `again`.
fn insert_missing_right(again: Token) { insert_missing_right_before(Tokens!(again)); }

pub fn digest_next_body(terminal_opt: Option<Token>) -> Result<Vec<Digested>> {
  let level = stomach!().boxing.len();
  digest_body(terminal_opt, false, level)
}

/// The body of a text-mode `{` opened in a paragraph. Perl digests it flat into the paragraph's list, after an open-brace
/// box (TeX_Box.pool.ltxml:30-42); here it has a list of its own, continuing the paragraph (`ParagraphStart::in_group`).
pub fn digest_group_body_in_paragraph() -> Result<Vec<Digested>> {
  let level = stomach!().boxing.len();
  digest_body(None, true, level)
}

/// (`init_depth`: the boxing level the body ends below)
fn digest_body(
  terminal_opt: Option<Token>,
  in_paragraph: bool,
  init_depth: usize,
) -> Result<Vec<Digested>> {
  let start_location = { gullet::get_locator() };
  // A box body digested for a binding in mid-scan runs outside the scan
  // (`gullet::NumberScan::suspend`).
  let _outside_scan = gullet::NumberScan::suspend();

  // Every bounded body records its terminal and depth on the current frame
  // (the caller's own `bounded => true` frame), for
  // `until_terminal_inside_group`; a terminal primitive that never calls it
  // (`\endgroup` for url.sty's body) leaves the record inert.
  if let Some(ref terminal) = terminal_opt {
    assign_frame_value("lx@until@terminal", Stored::Token(*terminal));
    assign_frame_value(
      "lx@until@depth",
      Stored::Number(crate::common::number::Number(init_depth as i64)),
    );
  }
  if *TRACE_TERMINAL {
    eprintln!("[terminal] enter body terminal={terminal_opt:?} init_depth={init_depth}");
  }
  // Did the loop end because the INPUT RAN OUT (as opposed to reaching the
  // terminal or closing the initial mode)? Perl `Stomach.pm` L130 keys the
  // trailer box on `unless $token`, and `$token` is undef exactly when the
  // `while (defined($token = ...))` condition failed — i.e. on EOF, whether or
  // not tokens were read before it. See the trailer push below.
  let mut ran_out = true;
  let mut found_terminal = false;
  let _body_scope = ArgDigestScope::enter_body();
  new_local_box_list();
  if in_paragraph {
    stomach_mut!().paragraph_start = Some(ParagraphStart {
      index:           0,
      implicit_indent: false,
      in_group:        true,
    });
  }
  let alignment_opt = lookup_alignment();
  // TODO: bookkeep for "expected" warning
  //let mut aug = Vec::new();

  // try reading a executable token
  while let Some(token) = match gullet::get_pending_comment() {
    Some(comment) => Some(comment),
    None => match gullet::read_x_token(Some(true), false, None)? {
      None if close_left_group_at_input_end() => gullet::read_x_token(Some(true), false, None)?,
      // (the input a formula was opened in ends with it open: its `$` is inserted and read, tex.web §1047)
      None if close_formula_at_input_end()? => gullet::read_x_token(Some(true), false, None)?,
      next => next,
    },
  } {
    // Check conversion timeout (and a caught resource Fatal: the input stops here)
    check_timeout_reading()?;
    if delete_extra_brace(&token)? {
      continue;
    }
    if closes_template_brace(&token) {
      write_template_braces();
      continue;
    }
    if align_error(&token)? {
      continue;
    }
    // A DefEnvironment's own end (`\end{X}`, the constructor that pops the environment's frame; no TeX-level `\endX`
    // exists to read again) met inside an open `\left` group: §1065 `off_save` at the primitive that mismatches —
    // "Missing \right. inserted", `\right.` read first (`\begin{equation}\left( x \end{equation}`). Before, the end met
    // the `\left` group ("Attempt to end mode display_math") and the formula ran on through the document. Guard
    // `perfect_kernel_batch65d::environment_end_closes_an_open_left`.
    let environment_end = is_environment_end(&token);
    if environment_end && in_left_group() {
      insert_missing_right(token);
      continue;
    }
    // The same end met inside an open formula (`\begin{center}Before $x} after.\end{center}`, 65d review a12), a
    // binding's `\endX`, and a display opener: the formula ends first, "Missing $ inserted" (tex.web §1064, §1046,
    // §1193; latex.ltx's `\[` there is `\@badmath`, ours would nest an equation in the formula). OD 1625.
    if (environment_end && !ends_display_itself(&token) || ends_open_formula(&token))
      && insert_dollar_sign(Tokens!(token))?
    {
      continue;
    }
    // The end of the environment around a bare `\X` left open ends X first, as TeX's group does
    // ([`end_command_form_before_enclosing_end`]).
    if environment_end && end_command_form_before_enclosing_end(&token)? {
      continue;
    }
    // first, check for alignment case
    // Perl #2775: only fire at the original alignment nesting level,
    // not inside deeper boxing groups (e.g. \vbox inside a tabular cell).
    // The tokens themselves, as Perl's `Equals` (Stomach.pm:114-116).
    if alignment_opt.is_some()
      && !stomach!().box_list.is_empty()
      && (stomach!().boxing.len() <= init_depth)
      && (token == T_ALIGN!()
        || token == T_CS!("\\cr")
        || token == T_CS!("\\lx@hidden@cr")
        || token == T_CS!("\\lx@hidden@crcr"))
    {
      gullet::unread_one(token);
      return Ok(expire_local_box_list());
    }
    // A `}` meeting the formula's own math shift group (tex.web §1069 "Extra }, or forgotten $") — one Error, TeX's
    // message, and one rule for an author's inline formula outside alignments:
    // * the `}` closes a construct digested as a unit ([`formula_ends_with_its_unit`]: a box body `\mbox{$x}`,
    //   `\hbox{$}`, `\fbox{$x}`; an argument digested on its own `\caption{$x} cap}`, `\section{$x} sec}`): the formula
    //   cannot escape the construct, so it ends at the `}` (its end inserted, the `}` read again) and the text after the
    //   construct stays text (65d review a6, a7, a9, a10, a14). pdflatex deletes the `}` and lets the box swallow the
    //   following text up to a later `}` (`\mbox{$x}`: "Before xafterone.Second para.") — the content-first divergence
    //   of OXIDIZED_DESIGN #553. Perl (Stomach.pm digestNextBody + egroup :339-349) reported the mismatch and read on,
    //   the math swallowing the rest of the document (`\hbox{$}`: Perl 7 errors + Fatal, `<ltx:Math>` at the root).
    //   Guard `perfect_kernel_batch56::box_end_over_leaked_math_closes_it_into_the_box`.
    // * every other `}` (`$x}$ text`, `{\it a $x}$ y}`, `{\bf $x} y$`, `Before $x} after.`): deleted as TeX deletes it;
    //   the formula goes on to its own `$` — or, missing that, to the `\par` or environment end where §1047 inserts it
    //   ([`insert_dollar_sign`]), keeping a wrong guess inside the paragraph (65d review a1, a2, a8, a11, a12, a16,
    //   a17, a18, f4). Guard `perfect_kernel_batch65n::stray_brace_in_a_formula_is_deleted`.
    // Display math (§1047 reaches only a `$$`/`\[`: a blank line in an `equation` is common and tolerated; a deleted brace
    // would run `{\equation x=1}` on through the document) and a formula in an alignment cell (its `$` may be the cell
    // template's; RED paragraph-mode/cell_end_in_inline_math_inserts_dollar) end at the `}` whatever it closes.
    if gullet::is_right_brace(&token) && is_value_bound("BOUND_MODE", Some(0)) {
      let mode = lookup_string_from_sym(crate::pin!("MODE"));
      let ender = match mode.as_str() {
        "math" => Some("\\lx@end@inline@math"),
        "display_math" => Some("\\lx@end@display@math"),
        _ => None,
      };
      if let Some(ender) = ender {
        let deleted = is_value_bound(INLINE_FORMULA, Some(0)) && !formula_ends_with_its_unit();
        Error!(
          "unexpected",
          "}",
          "Extra }, or forgotten $",
          if deleted {
            "I've deleted a group-closing symbol because it seems to be spurious, as in `$x}$'."
              .to_string()
          } else {
            s!("I've ended the {mode} formula before this group-closing symbol.")
          }
        );
        if !deleted {
          gullet::unread(Tokens::new(vec![T_CS!(ender), token]));
        }
        continue;
      }
    }
    // normal case
    if *TRACE_TERMINAL && terminal_opt.is_some() {
      eprintln!(
        "[terminal] read {token:?} depth={} init={}",
        stomach!().boxing.len(),
        init_depth
      );
    }
    if *TRACE_TERMINAL
      && let Some(ref terminal) = terminal_opt
      && token.get_catcode() == Catcode::CS
      && token.with_str(|a| terminal.with_str(|b| a == b))
    {
      eprintln!(
        "[terminal] candidate {token:?} vs {terminal:?} eq={} depth={} init={}",
        &token == terminal,
        stomach!().boxing.len(),
        init_depth
      );
    }
    let abandoned_before = abandoned_frame_count();
    let invoked = invoke_token(&token)?;
    extend_box_list(invoked);

    if let Some(ref terminal) = terminal_opt
      && &token == terminal
    {
      found_terminal = true;
      ran_out = false;
      break;
    }
    // The terminal arrived inside a nested group and ended the body from
    // there (`until_terminal_inside_group`).
    if let Some(ref terminal) = terminal_opt
      && lookup_token("lx@until@terminal@hit").as_ref() == Some(terminal)
    {
      assign_value("lx@until@terminal@hit", Stored::None, Some(Scope::Global));
      found_terminal = true;
      ran_out = false;
      break;
    }
    if std::mem::take(&mut stomach_mut!().body_over) || init_depth > stomach!().boxing.len() {
      if *TRACE_TERMINAL && terminal_opt.is_some() {
        eprintln!(
          "[terminal] EXIT depth {} < init {} after {token:?}",
          stomach!().boxing.len(),
          init_depth
        );
      }
      // A level popped by an abandonment during THIS token (`\end{document}` with the
      // environment still open, a bounded terminal inside a group) did not close the body: it
      // ends as Perl's does at end of input, with the dummy trailer below
      // (`abandon_stack_frame`; witnesses powerdotDE, arXiv 1902.00853). Keyed on the token, so
      // a body that merely ran BEFORE an abandonment elsewhere (a `{quote}` around a runaway
      // `\abstract{…`, screenplay-pkg.tex:67) still ends on its own `\end`, its trailer the
      // closer.
      // Nor is a last item with a body of its own the closer: a theorem begun in a hook's `\begin{center}`.
      ran_out = abandoned_frame_count() != abandoned_before
        || stomach!().box_list.last().is_some_and(|item| {
          matches!(item.data(), DigestedData::List(_)) || item.get_property("body").is_some()
        });
      break;
    }
    // Fragment yield (streaming pass 1): between top-level constructs, at a
    // legal seam, hand back the boxes accumulated so far so the driver can
    // build + spill and re-enter. Everything digestion carries — gullet mouth
    // stack, State undo frames, mode, fonts — is thread-local and survives
    // between `digest_next_body` calls by construction, so resuming is the
    // same operation `digest_internal`'s outer loop already performs; the
    // alignment early-return above is the established precedent for
    // returning early with a partial list.
    //
    // Seam legality (probed 2026-07-29 on a real conversion, not assumed):
    // only the DRIVER call — `digest_internal` is the one caller that enters
    // with an empty boxing stack (`init_depth == 0`); constructor argument
    // digests also pass `None` but always sit inside an open box. The boxing
    // stack must be back at 0, and the mode VERTICAL-family: the document
    // body runs in `internal_vertical` (the `\begin{document}` environment's
    // mode — plain `vertical` occurs only before it), and at depth 0 that
    // cannot be a vbox/minipage interior, which always sits at deeper boxing.
    // A horizontal-mode cut would split the run `repack_horizontal` folds
    // into one paragraph; alignment, math, and open conditionals must all be
    // closed. A single construct larger than the whole budget simply digests
    // through — the existing hard ceilings still protect.
    //
    // Checked AFTER the terminal/depth exits so a real exit always wins, and
    // before the next `read_x_token` so nothing is consumed-then-unread.
    if (FRAGMENT_YIELD_BUDGET.get().is_some() || FRAGMENT_YIELD_RSS_SOFT_KB.get().is_some())
      && init_depth == 0
      && terminal_opt.is_none()
      && alignment_opt.is_none()
      && {
        // The box budget yields on its own, and so does a construct's seam
        // request (`\pgfsys@endpicture`) — both only while a box budget is
        // armed (streaming pass 1). The soft-RSS branch is armed on its own by
        // the adaptive eager phase (`digest_adaptive`): there, a picture seam
        // with room to spare must NOT yield, only crossing the watermark does.
        // The soft branch additionally requires a MINIMUM accumulation: it is
        // a level test (`rss > soft`) with no hysteresis, so a document whose
        // resident floor sits above the watermark latches it on for the whole
        // run and yields at every seam with nothing accumulated — see
        // `soft_yield_min_boxes` for the measured degeneracy (24 M yields /
        // 5.5 KB segments on the witness).
        let accumulated = stomach!().box_list.len();
        let rss_kb = LAST_SAMPLED_RSS_KB.get();
        let budget = FRAGMENT_YIELD_BUDGET.get();
        budget.is_some_and(|b| accumulated >= b)
          || (budget.is_some() && FRAGMENT_YIELD_REQUESTED.get() && accumulated > 0)
          || (FRAGMENT_YIELD_RSS_SOFT_KB
            .get()
            .is_some_and(|soft| rss_kb > soft)
            // The floor is waived once pressure is urgent, so pathological
            // per-box footprints keep the immediate response this branch
            // exists to give (`soft_yield_is_urgent`) — and once the
            // accumulation is WORTH a spill by size: a few huge top-level
            // bodies (pgf-spectra LSE: ~194 pictures, 6.4 GB) never reach a
            // box-count floor, and with no fuse (`--max-memory=0`) nothing
            // is ever "urgent", so the adaptive transition never fired on
            // its own witness. The GROWTH floor (resident memory gained since
            // the last yield) keeps the degenerate regime out (5.5 KB segments
            // ≪ 64 MB) and measures the retention a spill would free.
            && (accumulated >= soft_yield_min_boxes()
              || soft_yield_is_urgent(rss_kb)
              || rss_kb.saturating_sub(LAST_YIELD_RSS_KB.get()) >= SOFT_YIELD_MIN_GROWTH_KB))
      }
      && stomach!().boxing.is_empty()
      && lookup_alignment().is_none()
      && !lookup_bool_sym(crate::pin!("IN_MATH"))
      && open_conditional_count() == 0
      && matches!(lookup_mode(), m if m == crate::pin!("vertical") || m == crate::pin!("internal_vertical"))
    {
      FRAGMENT_YIELDED.set(true);
      FRAGMENT_YIELD_REQUESTED.set(false);
      FRAGMENT_YIELD_COUNT.set(FRAGMENT_YIELD_COUNT.get() + 1);
      note_yield_rss_baseline(LAST_SAMPLED_RSS_KB.get());
      // A deferred `\index`/`\nomenclature` entry is built with this fragment: typeset now, as Perl does
      // (`resolve_deferred_prints`; OXIDIZED_DESIGN_DIVERGENCES #738).
      resolve_deferred_prints(None)?;
      // No EOF trailer (`ran_out` stays true only through the loop's own
      // exhaustion path — we return before reaching it), and no
      // `gullet::flush()`: both are end-of-input actions, and input remains.
      return Ok(expire_local_box_list());
    }
  }

  if let Some(ref terminal) = terminal_opt
    && !found_terminal
  {
    let message = s!(
      "body should have ended with {:?}. current body started at {:?}",
      terminal,
      start_location
    );
    Warn!("expected", terminal, message);
  }
  // and add a Dummy `trailer' if none explicit — Perl `Stomach.pm` L130,
  // `push(@LaTeXML::LIST, Box()) unless $token;`.
  //
  // This was mistranslated as "if we never read ANY token", which is a strictly
  // narrower condition: it agrees with Perl only on a body that was empty from
  // the start. The case it missed is a body that read content and THEN hit EOF —
  // and that is the case the trailer exists for. `readDigested`
  // (`Base_ParameterTypes.pool.ltxml` L374, ported in `base_parameter_types.rs`)
  // does `push(@list, digestNextBody()); pop(@list);` to strip the closing `}`
  // box; with no trailer pushed, that `pop` silently ate a box of REAL CONTENT.
  // Concretely: one runaway `.bib` field swallowed the rest of the entry into
  // its own argument, and the `pop` then removed the boxes carrying every
  // following entry — an empty bibliography where Perl renders all of them.
  if ran_out {
    push_box_list(Digested::from(Tbox::default()));
  }
  Ok(expire_local_box_list())
}

/// Perl `RawTeX` (Package.pm:981-997): a convenience function for including chunks of raw TeX (or LaTeX) code
/// It is useful for copying portions of the normal
/// implementation that can be handled simply using macros and primitives.
///
/// The text is ours: a character from U+0080 up in it is that character, whatever byte of the document's encoding has its
/// number ([`Mouth::with_own_characters`]). Text of the paper's own files, unless in UTF-8, goes through [`raw_tex_of_file`].
pub fn raw_tex(text: &str) -> Result<()> {
  digest_raw_tex(raw_tex_mouth(&crate::mouth::kernel_tests(text))?.with_own_characters())
}

/// [`raw_tex`] of code copied from a file: its own `\@ifundefined` is kept, as a binding compares the file's macro with
/// it (cleveref_sty.rs), and its characters have the document's catcodes, as the file's have.
pub fn raw_tex_of_file(text: &str) -> Result<()> { digest_raw_tex(raw_tex_mouth(text)?) }

/// (with options: [`Mouth::new`] without any would spell the characters in bytes under kotex and CJK)
fn raw_tex_mouth(text: &str) -> Result<Mouth> {
  // It could be as simple as this, except if catcodes get changed, it's too late!!!
  //  Digest(TokenizeInternal($text));
  Mouth::new(
    text,
    Some(MouthOptions {
      fordefinitions: true,
      at_letter: true,
      ..MouthOptions::default()
    }),
  )
}

fn digest_raw_tex(mouth: Mouth) -> Result<()> {
  gullet::reading_from_mouth(mouth, || -> Result<()> {
    let stashed_before = fatal_stashed();
    while let Some(token) = gullet::read_x_token(Some(false), false, None)? {
      // Same per-iteration guard tick as digest()/digest_next_body — see the
      // comment in `digest` (PR #249 review P2-6): raw-loaded .sty/.cls
      // digestion must raise pending stomach fatals and honor the deadline
      // and RSS caps too.
      check_timeout()?;
      // (a Fatal stashed while the file was read ends it: `fatal_stashed`)
      if stashed_while_read(stashed_before)? {
        break;
      }
      if token.get_catcode() != Catcode::SPACE {
        invoke_token(&token)?;
      }
      if stashed_while_read(stashed_before)? {
        break;
      }
    }
    Ok(())
  })?;
  // Perl Package.pm:996: RawTeX ends in vertical mode, whatever mode it began in (mid-paragraph too); a caller that
  // runs inside a paragraph digests through `Digest` instead, which leaves only a horizontal mode it entered.
  leave_horizontal_internal();
  Ok(())
}

/// The token that takes the place of an expansion made here, in the stomach (Perl Stomach.pm:204-209 `invokeToken`
/// re-reads with `readXToken` and invokes what it finds), unless that token ends the alignment cell being read.
///
/// A tab or `\cr` that an expansion yields at `align_state` 0 ends the cell (tex.web §789 `insert_v_part`): the gullet
/// takes it as the column's end, raises the count to 1000000, and puts it back behind the column's v-part
/// (`handle_template`). The cell's own reader then meets the v-part and, after it, the end. When the column has no
/// v-part (`\omit`, so every `\multicolumn` cell), the end itself is the next token, and it comes back to this
/// re-read instead: it goes back to the cell's reader, which ends the column on it, rather than being digested as a
/// stray `&`. A cell reader hands a protected macro to the stomach unexpanded (it reads as Perl's `readXToken(0)`
/// does), so `\protected\def\cellx#1{& #1}` after a `\multicolumn` (sgamex.sty:56-58) reaches this path; pdflatex
/// gives three cells (witness 2410.16600), and Perl too only because its `\multicolumn` keeps a v-part
/// (OXIDIZED_DESIGN_DIVERGENCES #474). Guard:
/// `perfect_kernel_batch63::protected_tab_after_multicolumn_ends_the_cell`.
fn read_x_token_after_expansion() -> Result<Option<Token>> {
  let next = gullet::read_x_token(None, false, None)?;
  if let Some(token) = next
    && align_group_count() == 1_000_000
    && has_reading_alignment()
    && gullet::is_column_end(&token).is_some()
  {
    gullet::unread_one(token);
    return Ok(None);
  }
  Ok(next)
}

/// tex.web §1127 `align_error`: a tab, `\cr` or `\span` that reaches the stomach while the alignment count is not 0
/// — the cell left a brace unbalanced, so the gullet did not take it for the cell's end (§342) — gets the brace TeX
/// supposes was omitted: count −1 or −2 (the cell's `}` closed one more group than it opened, `a} &=& b`) inserts a
/// `{` ("Missing { inserted"), count +1 or +2 (`{a & b}`, `\textbf{a & b}`) a `}` ("Missing } inserted"), and the
/// column end is read again behind it, now at count 0, so the v-part runs and the cell ends as the template says
/// (§789). The ledger moves as TeX's does: `align_error` steps the count towards 0 and `ins_error`'s `back_input`
/// (§325) retracts the inserted brace, which counts again when it is read. A larger count (`abs(align_state)>2`,
/// "Misplaced &") is left to the cell's reader, as is a count past the v-part's 1000000 (the column's own end).
/// Before, the column end was taken for the cell's end with no v-part: an eqnarray/amsmath cell left its template's
/// math open (pdflatex 1 error, ours 17: "Attempt to close a group that switched to mode math"), and a tabular cell's
/// `{a & b}` lost `a` without a word. Perl has no `align_error` (KNOWN_PERL_ERRORS #923). Whether it fired. Guards
/// `perfect_kernel_batch70b::{eqnarray_stray_close_brace_inserts_a_left_brace,
/// tabular_open_brace_at_a_cell_end_inserts_a_right_brace}`.
pub fn align_error(token: &Token) -> Result<bool> {
  let count = align_group_count();
  if count == 0
    || count.abs() > 2
    || !has_reading_alignment()
    || gullet::is_column_end(token).is_none()
    || !is_tab_mark_command(token)
  {
    return Ok(false);
  }
  if count < 0 {
    Error!(
      "expected",
      "{",
      "Missing { inserted",
      "I've put in what seems to be necessary to fix the current column of the current alignment."
    );
    set_align_group_count(count + 1);
    gullet::unread_one(*token);
    gullet::unread_one(T_BEGIN!());
  } else {
    Error!(
      "expected",
      "}",
      "Missing } inserted",
      "I've put in what seems to be necessary to fix the current column of the current alignment."
    );
    set_align_group_count(count - 1);
    gullet::unread_one(*token);
    gullet::unread_one(T_END!());
  }
  Ok(true)
}

/// Whether a column-end token reaches the stomach as the tab-mark command (tex.web's `cur_cmd=tab_mark`): an `&`
/// character means one unless a binding gave the character another meaning (LaTeXML lets non-active characters have
/// one): `\@index`'s entry, read as `\@wrindex` writes it under `\@sanitize`, lets `&` to `\&` (sect11.rs; TeX's
/// `&` is catcode 12 there), and a stray `&` deactivates itself to `\relax`. A control sequence is a column end only
/// by its meaning already (`gullet::is_column_end`).
fn is_tab_mark_command(token: &Token) -> bool {
  token.get_catcode() != Catcode::ALIGN
    || match lookup_digestable_definition(token) {
      None | Some(Stored::None) => true,
      Some(Stored::Constructor(defn)) => defn.cs == *token,
      Some(Stored::Token(meaning)) => meaning.get_catcode() == Catcode::ALIGN,
      Some(_) => false,
    }
}

/// A token of a frontmatter field's stored value (its out-of-band provenance, `Token::prov`) was invoked: what it digests to
/// is that field's ink (`Document::absorb`'s field runs, OXIDIZED_DESIGN #715). What it consumed of the value is covered by
/// them (its arguments; a font switch or `\relax` before it that made no box), recorded in digestion order
/// (`token::field_ledger_push`, the box's `fieldSerial`), so a whole print is told from a fragment by every position of the
/// value (`gullet::field_cover_of`). Only while the field ledger is live: nothing is marked once the frontmatter placement
/// settled the field ink (`token::field_ledger_live`). Out of line: no token of a paper's body is a field's, so
/// [`invoke_token`] pays one test for it.
#[cold]
#[inline(never)]
fn note_field_token(token: &Token, result: &[Digested]) {
  let cover = if matches!(
    token.get_catcode(),
    Catcode::LETTER | Catcode::OTHER | Catcode::SPACE
  ) {
    let pos = crate::token::field_prov_pos(token.prov);
    crate::token::FieldCover {
      field: crate::token::field_prov_field(token.prov),
      start: pos,
      end:   pos + 1,
    }
  } else {
    gullet::field_cover_of(token.prov)
  };
  // (a rehearsal's notes on what its boxes do not hold: `token::FieldNotesHook`)
  if let Some(notes) = crate::token::field_notes_hook() {
    notes(
      token,
      cover,
      crate::token::FieldInvocation::Digested(result),
    );
  }
  if result.is_empty() {
    crate::token::field_cover_set_pending(cover);
  } else {
    let serial = crate::token::field_ledger_push(crate::token::field_cover_pending_merge(cover));
    for digested in result {
      if !digested.has_property(crate::document::FIELD_PROV_PROPERTY) {
        digested.try_set_property(crate::document::FIELD_PROV_PROPERTY, i64::from(token.prov));
        if let Some(serial) = serial {
          digested.try_set_property(crate::document::FIELD_SERIAL_PROPERTY, i64::from(serial));
        }
        crate::token::field_stamp_noted(digested);
      }
    }
  }
}

/// Invoke a token
///
/// If it is a primitive or constructor, the definition will be invoked,
/// possibly arguments will be parsed from the Gullet.
/// Otherwise, the token is simply digested: turned into an appropriate box.
/// Returns a list of boxes/whatsits.
pub fn invoke_token(input_token: &Token) -> Result<Vec<Digested>> {
  // The choke point: a cell's `}` and any `}` inside a `\noalign` body pass it, clearing the live put-back mark, and a
  // put-back `}` is deleted here at the formula's own math shift ([`PUT_BACK_BRACE`]). A loop's own closing `}` (the
  // `\noalign` loop, tex_tables.rs:1291; the box-body loop, base_utilities.rs:7083) does not pass it and leaves the
  // live serial set, which is harmless: the frame holding the mark closes with that `}` (probe B1).
  if take_put_back_mark(input_token) && delete_put_back_brace()? {
    return Ok(Vec::new());
  }
  // Perf: Token is Copy (SymStr + Catcode, ~5 bytes), so we pass by value
  // directly instead of wrapping in Cow<Token>.
  let mut maybe_token: Option<Token> = Some(*input_token);
  let mut result: Vec<Digested> = Vec::new();
  // INVOKE:
  while let Some(token) = maybe_token.take() {
    if align_error(&token)? {
      return Ok(Vec::new());
    }
    // RAII guard: auto-pops current_token on scope exit (even on early return/panic)
    let _token_guard = local_current_token_guard(token);
    {
      stomach_mut!().token_stack.push(token);
    }
    if { stomach!().token_stack.len() } > MAXSTACK {
      fatal!(
        Stomach,
        Recursion,
        s!(
          "Excessive recursion(?): Tokens on stack: {:?}",
          stomach!().token_stack
        )
      );
    }
    result.clear();

    // Rust notes: It would be ideal if we could unify the cases for (Primtive, Constructor,
    // MathPrimitive), as well as (Expandable, Conditional) since the
    // API is identical. However, as the types are different, Rust
    // constrains us here, we need separate match arms for each
    // distinctly typed enum case.
    let digestable_def = match lookup_digestable_definition(&token) {
      None | Some(Stored::None) => undefined_token_definition(&token)?,
      Some(Stored::Token(meaning)) if meaning.get_catcode() == Catcode::CS => {
        undefined_token_definition(&token)?
      },
      defined => defined,
    };
    match digestable_def {
      None | Some(Stored::None) => {}, // (read again)
      Some(Stored::Token(meaning)) => {
        // Common case
        let cc = meaning.get_catcode();
        if cc.is_absorbable() {
          let starts_paragraph = matches!(cc, Catcode::LETTER | Catcode::OTHER)
            && !lookup_bool_sym(crate::pin!("IN_MATH"));
          if starts_paragraph && back_input_for_new_graf(token) {
            // `\everypar`, then this token again, in horizontal mode.
          } else if let Some(digested) = invoke_token_simple(meaning)? {
            result.push(digested);
          }
        } else {
          // Perl L187-189: deactivate T_ALIGN to prevent error flood in tables
          if token.get_catcode() == Catcode::ALIGN
            && let Some(relax_meaning) = lookup_meaning(&T_CS!("\\relax"))
          {
            assign_meaning(&token, relax_meaning, Some(Scope::Local));
          }
          let message = s!(
            "The token {:?} (catcode {:?}) should never reach Stomach!",
            token,
            cc
          );
          Error!("misdefined", token, &message);
          if let Some(digested) = invoke_token_simple(meaning)? {
            result.push(digested);
          }
        }
      },
      Some(Stored::Expandable(meaning)) => {
        // A math-active character will (typically) be a macro,
        // but it isn't expanded in the gullet, but later when digesting, in math mode
        // (? I think)
        let mut invoked_meaning = meaning.invoke(false)?;
        crate::token::inherit_field_prov(token.prov, &mut invoked_meaning);
        if !invoked_meaning.is_empty() {
          {
            gullet::unread(invoked_meaning);
          }
        }
        // replace the token by it's expansion!!!
        maybe_token = read_x_token_after_expansion()?;
        {
          stomach_mut!().token_stack.pop();
        }
        drop(_token_guard); // expire current token via RAII
        continue;
      },
      Some(Stored::Conditional(meaning)) => {
        // Conditionals are "expandable", use the regular invoke.
        let invoked_meaning = meaning.invoke(false)?;
        gullet::unread(invoked_meaning);
        maybe_token = read_x_token_after_expansion()?;
        {
          stomach_mut!().token_stack.pop();
        }
        drop(_token_guard); // expire current token via RAII
        continue;
      },
      Some(Stored::Constructor(meaning))
        if starts_new_graf(&meaning.get_cs()) && back_input_for_new_graf(token) =>
      {
        // `\hskip`, `\vrule`, `\valign`: `\everypar`, then this token again, in horizontal mode (tex.web §1090).
      },
      Some(Stored::Constructor(meaning)) => {
        // Perl Stomach.pm L187-189: deactivate T_ALIGN to `\relax` LOCAL
        // on first non-table encounter, to prevent error flood. The
        // existing guard at the Stored::Token branch (above) only fires
        // when `&` has been Let'd to another token, but the `&`
        // CC_ALIGN char-token is bound to a Constructor (TeX_Tables.pool
        // L49: `DefConstructorI('&', undef, sub { Error('unexpected', '&',
        // $_[0], "Stray alignment \"&\"") })`), so it falls into THIS
        // branch instead. Without this guard, papers with multiple stray
        // `&` (e.g. astro-ph0107583's bibitem with unescaped `Hirose &
        // Osaki`) emit one Error per occurrence; Perl emits ONE total
        // because of the LOCAL `\relax` rebinding. Self-deactivate here
        // too so subsequent `&` invocations no-op.
        if token.get_catcode() == Catcode::ALIGN
          && let Some(relax_meaning) = lookup_meaning(&T_CS!("\\relax"))
        {
          assign_meaning(&token, relax_meaning, Some(Scope::Local));
        }
        // `meaning` IS the state table's `Rc<Constructor>`, so hand it to the
        // Whatsit rather than letting `invoke_primitive` deep-clone the
        // definition once per invocation (see `Constructor::invoke_primitive_shared`).
        result = Constructor::invoke_primitive_shared(&meaning)?;
        if !meaning.is_prefix() {
          clear_prefixes(); // Clear prefixes unless we just set one.
        }
      },
      Some(Stored::Primitive(meaning))
        if starts_new_graf(&meaning.get_cs()) && back_input_for_new_graf(token) =>
      {
        // `\everypar`, then this token again, in horizontal mode (tex.web §1090).
      },
      Some(Stored::Primitive(meaning)) => {
        // Otherwise, a normal primitive or constructor
        result = meaning.invoke_primitive()?;
        // After a prefix TeX reads on to the next non-blank non-relax token
        // (tex.web §1211, §404), so a `\relax` there keeps the prefixes:
        // catoptions' `\protected\relax\def` (its `\robust@def*`, :375-381)
        // defines a protected macro. Perl clears them (Stomach.pm:212), and the
        // unprotected `\cpt@newv@riables` ran inside an `\edef`: 70 errors per
        // `\usepackage{catoptions}` (keyval2e, concepts, ltxkeys). KPE #223.
        if !meaning.is_prefix() && !(has_tex_prefixes() && *meaning.get_cs() == T_CS!("\\relax")) {
          clear_prefixes(); // Clear prefixes unless we just set one.
        }
      },
      Some(Stored::MathPrimitive(meaning)) => {
        // Copy of regular Primitive
        // Otherwise, a normal primitive or constructor
        result = meaning.invoke_primitive()?;
        if !meaning.is_prefix() {
          clear_prefixes(); // Clear prefixes unless we just set one.
        }
      },
      Some(Stored::Register(meaning)) => {
        // Registers are special primitives
        result = meaning.invoke_primitive()?;
        if !meaning.is_prefix() {
          clear_prefixes(); // Clear prefixes unless we just set one.
        }
      },
      meaning => {
        // Perl: Error + makeMisdefinedError (non-fatal). Don't crash.
        Error!(
          "misdefined",
          token,
          s!("Unexpected object in Stomach: {:?}", meaning)
        );
      },
    }
    if token.prov != 0 && crate::token::field_ledger_live() {
      note_field_token(&token, &result);
    }
    // _token_guard drops here, auto-expiring current token
    break;
  }
  stomach_mut!().token_stack.pop();
  Ok(result)
}

/// What the undefined `token` is digested as ([`generate_error_stub`]), or `None`: the input holds what to read
/// instead. Perl Stomach.pm:234-238 `invokeToken_undefined`.
#[cold]
#[inline(never)]
fn undefined_token_definition(token: &Token) -> Result<Option<Stored>> {
  // The LaTeX format may not be loaded yet (a document may use a kernel CS
  // before `\documentclass` — real LaTeX has no "before the kernel"). If this
  // is a kernel CS, pull the format in and re-digest instead of stubbing it as
  // `<ltx:ERROR/>`. Fires at most once per session; see
  // `binding::kernel_autoload`. Same retry shape as the `\ifsomething` arm below.
  if crate::binding::kernel_autoload::try_autoload(token) {
    gullet::unread_one(*token); // Retry, now that the kernel is in state.
    return Ok(None);
  }
  // An environment the class redefined, whose begin defines this command for its body, but whose definition the
  // kernel's lock refused (`kernel_autoload::try_refused_environment_definition`).
  if crate::binding::kernel_autoload::try_refused_environment_definition(token) {
    gullet::unread_one(*token);
    return Ok(None);
  }
  // a stand-in named for the undefined name (`kernel_autoload::undefined_fallback`, OXIDIZED_DESIGN #734)
  if let Some(stand_in) = crate::binding::kernel_autoload::undefined_fallback(token) {
    gullet::unread_one(stand_in);
    return Ok(None);
  }
  // a family the ar5iv preload provides on first use (`kernel_autoload::provide_on_first_use`)
  if crate::binding::kernel_autoload::provide_on_first_use(token)? {
    gullet::unread_one(*token);
    return Ok(None);
  }
  generate_error_stub(token, StubSite::Input).map(Some)
}

fn invoke_token_simple(meaning: Token) -> Result<Option<Digested>> {
  let cc = meaning.get_catcode();
  let font = lookup_font();
  // token-locators: the leaf char box's exact source position comes from the
  // token's origin handle — the position that survived expansion to digestion
  // (Experiments 1–3 showed it cannot be re-derived from the mouth here, which
  // is past the construct). `None` → `Tbox::new` falls back to the gullet's
  // current locator (the eating-disorder heuristic). See SOURCE_PROVENANCE §3.1.1.
  // Stamp a leaf box only from a *genuine* (read-from-source) origin. An
  // inherited origin — a macro's expansion attributed to its call site, e.g.
  // `\section`'s structural body literals at the `\section` column — must not
  // become a located leaf, or box-level `get_locator()` aggregation would widen
  // a construct past its content (the `\section{Intro}` title would start at the
  // command, not at "Intro"). The inherited origin still rides the token, so
  // `constructor::child_span`'s genuine-first scan can recover it as the
  // fallback for the origin-less case (`\today`). See SOURCE_PROVENANCE §3.1.3.
  #[cfg(feature = "token-locators")]
  let origin_loc: Option<crate::common::locator::Locator> =
    crate::token::get_token_origin(meaning.loc)
      .filter(|o| !o.inherited)
      .map(|o| {
        arena::with(o.source, |s| {
          crate::common::locator::Locator::new(s, o.line, o.col, o.line, o.col)
        })
      });
  #[cfg(not(feature = "token-locators"))]
  let origin_loc: Option<crate::common::locator::Locator> = None;
  match cc {
    Catcode::SPACE => {
      // A space after a prefix is skipped, not typeset (tex.web §1211, §404).
      if has_tex_prefixes() {
        return Ok(None);
      }
      clear_prefixes(); // Perl Stomach.pm line 234: prefixes shouldn't apply here.
      // Perl: if($STATE->lookupValue('MODE') =~ /(?:math|vertical)$/) { return (); }
      if arena::with(lookup_mode(), |mode| {
        mode.ends_with("math") || mode.ends_with("vertical")
      }) {
        // (after a sub-float, a block here, TeX has the space: a line can end at it)
        if lookup_bool_sym(crate::pin!("lx@in@float"))
          && let Some(before) = stomach!().box_list.last()
        {
          before.try_set_property(crate::line_breaks::MAY_END_AFTER, true);
        }
        Ok(None)
      } else {
        enter_horizontal();
        // An interword space is glue (tex.web §1041 `app_space`): `\unskip` removes it, `\lastskip` reads it
        // (KNOWN_PERL_ERRORS #436). Perl's space box carries no `isSkip` (Stomach.pm:244-250), so `a \unskip,`
        // kept the space before the comma (witness 2605.02925, its `\and` author list).
        let mut properties = HashMap::default();
        properties.insert("isSkip", Stored::Bool(true));
        Ok(Some(Digested::from(Tbox::new(
          if space_is_tie() {
            crate::pin!("\u{00A0}")
          } else {
            meaning.get_sym()
          },
          font,
          origin_loc,
          Tokens!(meaning),
          properties,
        ))))
      }
    },
    Catcode::COMMENT => {
      // Perl Stomach.pm lines 241-244: decode comment via font encoding
      let decoded = font::decode_string(meaning.get_sym(), None, true);
      let comment = arena::with(decoded, |s| {
        // However, spaces normally would have be digested away as positioning...
        // Replace NBSP + combining strikethrough (OT1 space position) with actual space
        s.replace("\u{00A0}\u{0335}", " ")
      });
      // Perl: returns LaTeXML::Core::Comment->new($comment)
      // which gets absorbed as an XML comment node via Document::insertComment
      Ok(Some(Digested::from(Comment(comment))))
    },
    _ => {
      clear_prefixes(); // Perl Stomach.pm line 247: prefixes shouldn't apply here.
      // Perl: check mathcode for IN_MATH characters (Stomach.pm lines 248-251)
      // In Perl, all math chars go through decodeMathChar which decodes via
      // the font encoding. In Rust, Tbox::new already handles IN_MATH:
      // it sets mode="math", looks up math_token_attributes for role/meaning/name,
      // and specializes the font. This produces the correct LaTeXML-level properties.
      // The mathchar parsing handles non-ASCII chars needing font map lookup.
      // TODO: Use for chars where font-encoding glyph differs from input.
      // Perl L248-257: if IN_MATH && mathcode → decodeMathChar (math box)
      // else → enterHorizontal + text box (covers non-math AND math-but-no-mathcode)
      // A math-active character ("8000) digested as itself has no math character to decode; it is the plain character:
      // a delimiter (`digest_as_delimiter`), or one whose active meaning is undefined and self-inserts
      // (`lookup_digestable_definition`, braket's `\Pr{A|B}`, 1602.01342). `decode_math_char` of "8000 is class 8, which
      // dropped the character here before, and is Γ in Perl (KNOWN_PERL_ERRORS #495).
      if lookup_bool_sym(crate::pin!("IN_MATH"))
        && let Some(mathcode) = lookup_mathcode_sym(meaning.get_sym())
        && mathcode != 0x8000
      {
        return crate::common::mathchar::decode_math_char_for_stomach(mathcode, meaning);
      }
      // Fallthrough: either not in math, or in math but no mathcode
      enter_horizontal();
      let text = font::decode_string(meaning.get_sym(), None, true);
      // A raw `\font`'s slot is measured from its TFM (`Tbox::with_tfm_slot`).
      let slot = meaning.with_str(|s| {
        let mut chars = s.chars();
        match (chars.next(), chars.next()) {
          (Some(c), None) => u32::from(c),
          _ => u32::MAX,
        }
      });
      Ok(Some(Digested::from(
        Tbox::new(
          text,
          None,
          origin_loc,
          Tokens!(meaning),   // tokens
          HashMap::default(), // properties
        )
        .with_tfm_slot(slot),
      )))
    },
  }
}

pub fn set_stomach(new_stomach: Stomach) {
  let mut singleton = stomach_mut!();
  *singleton = new_stomach;
}
pub fn clone_box_list() -> Vec<Digested> { stomach!().box_list.clone() }

/// get the current boxing level
pub fn get_boxing_level() -> usize { stomach!().boxing.len() }

/// ScriptLevel is similar to boxing level, but relative to current Math mode's level
///
/// This is used for the scriptpos attribute to recognize overlapping sccripts.
/// Making it relative to the math's level avoids unnecessary changes
pub fn get_script_level() -> usize {
  let boxlevel = get_boxing_level();
  with_value("script_base_level", |val_opt| {
    if let Some(Stored::Int(prevlevel)) = val_opt {
      boxlevel - (*prevlevel as usize) + 1
    } else {
      boxlevel
    }
  })
}

#[cfg(test)]
mod resource_fatal_teardown_tests {
  use super::{egroup, endgroup};
  use crate::{
    common::error::{LogStatus, Result, get_status, initialize_report, resource_fatal_latched},
    state::{Scope, assign_value, push_frame},
  };

  /// Once a resource Fatal is latched the document is aborted and the
  /// recovery pass only drains what is pending; the group closers it meets
  /// on a mode-switch frame (a box body the fuse interrupted) must not be
  /// reported — 11-13 non-deterministic `Attempt to close a group that
  /// switched to mode` lines after glossaries-user's MemoryBudget Fatal
  /// (sweep 82) made a phantom regression. Before the latch the same closer
  /// IS an error (Perl Stomach.pm:347-349).
  #[test]
  fn group_closers_are_silent_once_a_resource_fatal_is_latched() {
    initialize_report();
    // The shape the fuse leaves behind: a mode-switch frame on top.
    push_frame();
    assign_value("BOUND_MODE", "restricted_horizontal", Some(Scope::Local));
    let before = get_status(LogStatus::Error);
    let _ = egroup();
    assert_eq!(
      get_status(LogStatus::Error),
      before + 1,
      "a closer on a mode-switch frame is an error before any Fatal"
    );
    fn raise() -> Result<()> {
      Fatal!(Timeout, MemoryBudget, "Memory budget exceeded (synthetic)");
    }
    let _ = raise();
    assert_eq!(
      get_status(LogStatus::Fatal),
      1,
      "the Fatal itself is reported"
    );
    let after_fatal = get_status(LogStatus::Error);
    let _ = egroup();
    let _ = endgroup();
    assert_eq!(
      get_status(LogStatus::Error),
      after_fatal,
      "post-Fatal draining of the closers reports nothing"
    );
    initialize_report();
  }

  /// A non-resource Fatal (a Stomach-target box ceiling) does not set the resource latch the frontmatter probes
  /// unlatch, but it mutes the closers all the same: Perl ignores every Error after any Fatal (Common/Error.pm:315,
  /// :362; 1702.08816's 96 closer Errors after `Fatal:Stomach:Recursion`).
  #[test]
  fn non_resource_fatals_mute_closers_too() {
    initialize_report();
    push_frame();
    assign_value("BOUND_MODE", "restricted_horizontal", Some(Scope::Local));
    fn raise() -> Result<()> {
      Fatal!(Stomach, Recursion, "Infinite digestion loop (synthetic)");
    }
    let _ = raise();
    assert!(
      !resource_fatal_latched(),
      "a Stomach-target Fatal is not a resource Fatal"
    );
    let before = get_status(LogStatus::Error);
    let muted_before = crate::common::error::muted_errors();
    let _ = egroup();
    assert_eq!(
      (
        get_status(LogStatus::Error),
        crate::common::error::muted_errors()
      ),
      (before, muted_before + 1),
      "the closer errs, silently, after any Fatal"
    );
    initialize_report();
  }
}

#[cfg(test)]
mod memory_cap_tests {
  use std::time::{Duration, Instant};

  use super::{
    CONVERSION_DEADLINE, ConversionDeadline, MathStep, apply_memory_ceiling, box_bytes_budget,
    box_bytes_runaway_message, box_count_cap, box_count_runaway_message, check_timeout,
    check_timeout_now, math_memory_limit, resolve_rss_cap, set_memory_cap,
    set_memory_cap_at_ceiling, set_timeout, soft_cap_from_ceiling, soft_yield_urgency, spill_mark,
    take_streaming_restart_signal,
  };
  use crate::common::error::initialize_report;

  // The box-list ceilings are memory ceilings, so they must ride the SAME
  // `--max-memory` knob as the RSS fuse — including its "0 = no limit" meaning.
  // They were hardcoded `const`s (2 M boxes / 3.2 GB estimate) read
  // unconditionally, which made `--max-memory=0` a documented lie: the binary
  // prints "memory limiting disabled entirely" and then Fatal'd on a memory
  // ceiling no flag could raise. Witness: a ~10 000-page notes document
  // (Nasser Abbasi, rc4 report 2026-07-28) died on the byte budget after 8 h at
  // ~58 GB RSS having explicitly passed `--max-memory=0`.
  #[test]
  fn box_ceilings_follow_the_memory_knob() {
    // Stock ceiling reproduces the historical fixed values.
    apply_memory_ceiling(6144);
    assert_eq!(
      box_count_cap(),
      Some(1_999_933),
      "≈ the validated 2 M boxes"
    );
    let budget = box_bytes_budget().expect("stock ceiling has a byte budget");
    assert_eq!(budget, 3_221_225_472, "≈ the historical 3.2 GB");

    // `--max-memory=0` lifts BOTH — that is the whole point of the flag.
    apply_memory_ceiling(0);
    assert_eq!(box_count_cap(), None, "--max-memory=0 lifts the count cap");
    assert_eq!(
      box_bytes_budget(),
      None,
      "--max-memory=0 lifts the byte budget"
    );

    // A tighter ceiling scales them down rather than leaving them at the
    // stock value (which would sit far ABOVE the requested ceiling).
    apply_memory_ceiling(2000);
    assert!(box_count_cap().unwrap() < 1_999_933);
    assert!(box_bytes_budget().unwrap() < budget);

    // The byte budget stays UNDER the RSS fuse, so on Linux the portable
    // estimate still fires first for an accurately-estimated runaway.
    assert!(box_bytes_budget().unwrap() < resolve_rss_cap().unwrap() as usize);

    set_memory_cap(None);
  }

  // The single knob must reach the fuse through `apply_memory_ceiling`, which is
  // what every conversion path calls. `--max-memory=0` has to leave NO ceiling:
  // the plain path, the `--server` forked body child and the in-process fallback
  // all rely on this one function, and the LSP pair used to skip it entirely.
  //
  // The env-precedence half is deliberately NOT asserted here: proving it needs
  // `set_var`, and this workspace has a standing rule against touching the
  // process env from tests (a concurrent read races glibc's getenv). It holds by
  // construction instead — `apply_memory_ceiling` sets the override
  // unconditionally, and `resolve_rss_cap` only consults the env when no
  // override is present.
  #[test]
  fn apply_memory_ceiling_drives_the_fuse() {
    apply_memory_ceiling(6144);
    assert_eq!(resolve_rss_cap(), Some(4608 * 1024 * 1024));

    // 0 means "no limit", not "abort immediately".
    apply_memory_ceiling(0);
    assert_eq!(resolve_rss_cap(), None, "--max-memory=0 leaves no ceiling");

    // A tight ceiling is honored rather than ignored in favour of the old
    // built-in 4.5 GB default, which sat far ABOVE such a ceiling.
    apply_memory_ceiling(2000);
    assert_eq!(resolve_rss_cap(), Some(1500 * 1024 * 1024));

    set_memory_cap(None);
  }

  /// Math parsing's own limit: four fifths of a known ceiling (the CLI's `--max-memory`, a worker's `--max-rss-mb`),
  /// above the CLI's digestion fuse; a bare cap (an embedder's, the env's or the default) as it is; `0` = off.
  #[test]
  fn math_parsing_has_four_fifths_of_a_known_ceiling() {
    const MIB: u64 = 1024 * 1024;
    apply_memory_ceiling(8000);
    assert_eq!(
      (resolve_rss_cap(), math_memory_limit()),
      (Some(6000 * MIB), Some(6400 * MIB))
    );
    set_memory_cap_at_ceiling(8000 * MIB);
    assert_eq!(
      (resolve_rss_cap(), math_memory_limit()),
      (Some(8000 * MIB), Some(6400 * MIB))
    );
    set_memory_cap(Some(1000));
    assert_eq!(math_memory_limit(), Some(1000), "never above the cap");
    for off in [
      || apply_memory_ceiling(0),
      || set_memory_cap_at_ceiling(0),
      || set_memory_cap(Some(0)),
    ] {
      off();
      assert_eq!(math_memory_limit(), None);
    }
    set_memory_cap(None);
    assert_eq!(math_memory_limit(), resolve_rss_cap(), "the env or default");
  }

  /// What a formula's reading digests is held to math parsing's limit too: between the digestion's fuse and it, the
  /// same check raises outside a [`MathStep`] and not inside.
  #[test]
  fn a_reading_digests_under_math_parsings_limit() {
    let _ballast = std::hint::black_box(vec![1u8; 400 << 20]);
    let Some(rss_kb) = crate::watchdog::process_rss_kb() else {
      crate::util::test_skip::skip_this("this platform states no resident set size");
      return;
    };
    initialize_report();
    // The resident memory at 77.5 % of the ceiling.
    apply_memory_ceiling(rss_kb * 40 / 31 / 1024);
    let polled = || (0..1024).try_for_each(|_| check_timeout());
    let inside = {
      let _step = MathStep::enter();
      polled()
    };
    assert!(inside.is_ok(), "{inside:?}");
    assert!(polled().is_err(), "the digestion's fuse holds again");
    set_memory_cap(None);
    initialize_report();
  }

  /// A rare poller's check (once a page, the render workers' parent at 10 Hz) reads the exact clock even while a
  /// watchdog keeps the coarse one: just past the deadline, before the watchdog's next publish, `check_timeout` (coarse)
  /// still passes and `check_timeout_now` stops, but not while formulas are parsed ([`MathStep`]: the watchdog's own
  /// Fatal is the one). Run here, it is the child (a watchdog of its own).
  #[test]
  fn check_timeout_now_stops_on_its_first_call_past_the_deadline() {
    const CHILD: &str = "LATEXML_CHECK_TIMEOUT_NOW_CHILD";
    if std::env::var_os(CHILD).is_some() {
      initialize_report();
      let _watchdog = crate::watchdog::Watchdog::new(60);
      let started = Instant::now();
      while crate::watchdog::coarse_now_ns().is_none() {
        assert!(started.elapsed() < Duration::from_secs(10), "no watchdog");
        std::thread::sleep(Duration::from_millis(1));
      }
      // Set behind the watchdog's back (no wake at it); retried when a publish lands between, at most once a poll.
      for _ in 0..20 {
        let published = crate::watchdog::coarse_now_ns();
        let at = Instant::now() + Duration::from_millis(1);
        CONVERSION_DEADLINE.with(|d| {
          d.set(Some(ConversionDeadline {
            at,
            off_at_set: crate::watchdog::time_off_the_clock(),
            coarse_ns: crate::watchdog::nanos_since_epoch(at),
          }))
        });
        std::thread::sleep(Duration::from_millis(5));
        let coarse = check_timeout().map_err(|e| format!("{e:?}"));
        let parsing = {
          let _step = MathStep::enter();
          check_timeout_now().map_err(|e| format!("{e:?}"))
        };
        let exact = check_timeout_now().map_err(|e| format!("{e:?}"));
        set_timeout(0);
        if crate::watchdog::coarse_now_ns() == published {
          assert!(coarse.is_ok(), "the coarse check stopped early: {coarse:?}");
          assert!(
            parsing.is_ok(),
            "not while formulas are parsed: {parsing:?}"
          );
          assert!(
            exact
              .as_ref()
              .is_err_and(|e| e.contains("Conversion timed out")),
            "{exact:?}"
          );
          eprintln!("checked: coarse passes, exact stops");
          return;
        }
      }
      panic!("the coarse clock moved under every try");
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
      .args([
        "stomach::memory_cap_tests::check_timeout_now_stops_on_its_first_call_past_the_deadline",
        "--exact",
        "--nocapture",
        "--test-threads=1",
      ])
      .env(CHILD, "1")
      .output()
      .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    assert!(
      stderr.contains("checked: coarse passes, exact stops"),
      "{stderr}"
    );
  }

  /// The fuse's Fatal names `--max-memory` only when that flag set the fuse: `cortex_worker`'s fuse is its
  /// `--max-rss-mb` (`set_memory_cap`), where "75% of --max-memory=N" was wrong arithmetic (row R CORTEXRSS).
  #[test]
  fn the_fuse_fatal_names_the_knob_that_set_it() {
    initialize_report();
    let fuse_message = || {
      (0..2048)
        .find_map(|_| check_timeout().err())
        .map(|e| format!("{e:?}"))
        .expect("an RSS above a 1 MiB fuse stops within two samples")
    };
    apply_memory_ceiling(2); // a 1 MiB fuse
    let cli = fuse_message();
    assert!(
      cli.contains("> cap 1 MB (the cooperative fuse at 75% of --max-memory=2)"),
      "{cli}"
    );
    set_memory_cap(Some(1024 * 1024));
    let worker = fuse_message();
    assert!(
      worker.contains(
        "> cap 1 MB (the cooperative memory fuse). This document needs a larger ceiling."
      ) && !worker.contains("--max-memory"),
      "{worker}"
    );
    set_memory_cap(None);
    take_streaming_restart_signal();
    crate::watchdog::reset_memory_fatal();
  }

  /// The box-list caps ride the same fuse, so their Fatals name `--max-memory` only when that flag set it too.
  #[test]
  fn the_box_cap_fatals_name_the_knob_that_set_it() {
    const CLI_ADVICE: &str = "raise --max-memory, or --max-memory=0 to lift the ceiling";
    apply_memory_ceiling(6144);
    assert_eq!(
      box_count_runaway_message(2_000_000, 1_999_933),
      format!(
        "Box-list runaway: 2000000 accumulated boxes exceeded the hard cap of 1999933 (unbounded digestion with \
         no detectable cycle); {CLI_ADVICE}"
      )
    );
    let lower_bound = format!(
      "NOTE: the estimate is a LOWER BOUND (each box is walked at most {} nodes deep), so true RSS at this point is \
       typically several times larger",
      crate::digested::EB_BUDGET
    );
    assert_eq!(
      box_bytes_runaway_message(3_300_000_000, 250_000, 3_221_225_472),
      format!(
        "Box-list memory runaway: ~3300 MB estimated across 250000 boxes exceeded the 3221 MB budget (unbounded \
         accumulation); {CLI_ADVICE}. {lower_bound}"
      )
    );
    set_memory_cap(Some(5376 * 1024 * 1024)); // cortex_worker's --max-rss-mb
    const FUSE_ADVICE: &str = "the cap rides the cooperative memory fuse; raise that ceiling";
    assert_eq!(
      box_count_runaway_message(2_333_158, 2_333_157),
      format!(
        "Box-list runaway: 2333158 accumulated boxes exceeded the hard cap of 2333157 (unbounded digestion with \
         no detectable cycle); {FUSE_ADVICE}"
      )
    );
    assert_eq!(
      box_bytes_runaway_message(3_800_000_000, 250_000, 3_758_096_384),
      format!(
        "Box-list memory runaway: ~3800 MB estimated across 250000 boxes exceeded the 3758 MB budget (unbounded \
         accumulation); {FUSE_ADVICE}. {lower_bound}"
      )
    );
    set_memory_cap(None);
  }

  // The override path is thread-local (race-free across libtest threads) and
  // never reads the process-global env, so these assertions are deterministic.
  #[test]
  fn override_zero_disables_budget() {
    // `--max-memory=0` maps to `set_memory_cap(Some(0))`, which must resolve
    // to "no ceiling" — NOT a 0-byte cap that fatals every conversion.
    set_memory_cap(Some(0));
    assert_eq!(resolve_rss_cap(), None, "cap 0 disables the soft budget");
    // A positive override is honored verbatim.
    set_memory_cap(Some(1_000));
    assert_eq!(resolve_rss_cap(), Some(1_000));
    // Restore the default so we don't leak state onto other tests sharing
    // this thread.
    set_memory_cap(None);
  }

  #[test]
  fn soft_cap_tracks_the_single_knob() {
    // 0 in → 0 out: `--max-memory=0` disables the soft fuse (and, via
    // resolve_rss_cap, the whole memory limit).
    assert_eq!(soft_cap_from_ceiling(0), 0);
    // The soft fuse always sits strictly below the hard ceiling (graceful
    // cooperative failure fires first), and reproduces the historical
    // ~4.5 GB-under-6 GiB relationship at the 6144 MiB default.
    let hard = 6144u64 * 1024 * 1024;
    let soft = soft_cap_from_ceiling(6144);
    assert_eq!(soft, 4608u64 * 1024 * 1024);
    assert!(soft < hard, "soft fuse must be below the hard ceiling");
    // It scales with the knob, so a tight ceiling still gets a cooperative
    // guard below it (fixing the old fixed-4.5 GB decoupling).
    assert!(soft_cap_from_ceiling(2000) < 2000 * 1024 * 1024);
    assert!(soft_cap_from_ceiling(20000) > 6144 * 1024 * 1024);
  }

  /// The soft-yield floor waiver: waived at/above the watermark→fuse midpoint,
  /// applied below it, and never waived when either bound is absent or
  /// degenerate. Guards the safety valve `soft_yield_min_boxes` sits on — a
  /// pathological per-box footprint must regain per-seam yielding before the
  /// fuse fires inside one un-yielded window.
  #[test]
  fn soft_yield_floor_waiver_boundaries() {
    const MB: u64 = 1024 * 1024;
    let wm = Some(12_000 * MB); // the witness's watermark at --max-memory 48000
    let fuse = Some(36_000 * MB); // and its fuse; midpoint = 24_000 MB
    let mark_kb = 24_000 * 1024;
    assert!(
      !soft_yield_urgency(mark_kb - 1, wm, fuse),
      "below the midpoint the floor applies"
    );
    assert!(
      soft_yield_urgency(mark_kb, wm, fuse),
      "at the midpoint the floor is waived"
    );
    assert!(soft_yield_urgency(mark_kb + 1, wm, fuse), "above it too");
    // --max-memory=0 shapes: no fuse, no watermark, or fuse <= watermark
    // (a calibration LATEXML_SPILL_AT_MIB above the fuse) — never urgent.
    assert!(!soft_yield_urgency(u64::MAX / 1024, wm, None));
    assert!(!soft_yield_urgency(u64::MAX / 1024, None, fuse));
    assert!(
      !soft_yield_urgency(u64::MAX / 1024, fuse, wm),
      "fuse below watermark is degenerate"
    );
    // saturating_mul: an absurd rss_kb must not overflow into false.
    assert!(soft_yield_urgency(u64::MAX, wm, fuse));
  }

  /// STRM: the spill mark is the watermark above the conversion's starting RSS, so a paper switches where it would
  /// alone; a grown process keeps a watermark below the fuse; a zero watermark marks every seam.
  #[test]
  fn spill_mark_is_the_watermark_above_the_conversions_start() {
    const GB: u64 = 1024 * 1024; // in KB
    let fuse = Some(36 * GB * 1024); // bytes; watermark a third, 12 GB
    assert_eq!(
      spill_mark(200 * 1024, 12 * GB, fuse),
      12 * GB,
      "under a fuse, the default watermark is the cap: two watermarks of headroom"
    );
    assert_eq!(spill_mark(0, 12 * GB, fuse), 12 * GB);
    assert_eq!(
      spill_mark(20 * GB, 12 * GB, fuse),
      12 * GB,
      "two watermarks below the fuse"
    );
    assert_eq!(
      spill_mark(200 * 1024, 4 * GB, fuse),
      4 * GB + 200 * 1024,
      "a smaller watermark moves with the conversion's start"
    );
    assert_eq!(
      spill_mark(20 * GB, 12 * GB, None),
      32 * GB,
      "no fuse, no cap"
    );
    assert_eq!(
      spill_mark(1024, 30 * GB, fuse),
      30 * GB,
      "a watermark past half the fuse stays itself"
    );
    assert_eq!(spill_mark(5 * GB, 0, fuse), 0);
  }
}
