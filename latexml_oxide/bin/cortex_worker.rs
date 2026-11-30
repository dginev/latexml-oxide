//! CorTeX Worker for latexml-oxide
//!
//! Implements the pericortex Worker trait to integrate latexml_oxide
//! with the CorTeX distributed processing framework.
//!
//! Two modes:
//! - Worker mode (default): connects to CorTeX dispatcher via ZMQ
//! - Standalone mode (--standalone): single ZIP-to-ZIP conversion

use std::{
  alloc::{GlobalAlloc, Layout},
  borrow::Cow,
  cell::{Cell, RefCell},
  error::Error,
  ffi::OsString,
  fs::{self, File},
  io::{Read, Write},
  panic::AssertUnwindSafe,
  path::{Path, PathBuf},
  sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

use latexml::alloc_hook::HookedAlloc;
use latexml_core::common::error::{emit_error, emit_warn};

/// Per-process allocator. Default is **mimalloc** (lock-free per-thread heaps,
/// avoids glibc's arena-mutex contention). Building with `--features jemalloc`
/// swaps in **jemalloc**, whose decay-based background purging returns freed
/// pages to the OS so a long-lived worker's RSS tracks the *current* paper
/// rather than retaining the high-water of the heaviest paper it has processed —
/// the disposition a persistent one-conversion-per-process worker needs (tune
/// the decay via `_RJEM_MALLOC_CONF`, set on children by `run_harness`).
/// Either way a null result ends in [`custom_alloc_error_hook`] ([`HookedAlloc`]).
#[cfg(not(feature = "jemalloc"))]
#[global_allocator]
static GLOBAL: HookedAlloc<mimalloc::MiMalloc> = HookedAlloc::new(mimalloc::MiMalloc);
#[cfg(feature = "jemalloc")]
#[global_allocator]
static GLOBAL: HookedAlloc<tikv_jemallocator::Jemalloc> =
  HookedAlloc::new(tikv_jemallocator::Jemalloc);
use std::{process, rc::Rc};

use clap::Parser;
use latexml::converter::Converter;
use latexml_core::common::{
  Config, DataSize, OutputFormat, RUNAWAY_ABSORB_LIMIT, RUNAWAY_IF_LIMIT,
};
use pericortex::worker::Worker;
use tempfile::TempDir;

#[path = "cortex_worker/exit_report.rs"]
mod exit_report;

/// CorTeX worker for LaTeXML-Oxide: distributed TeX-to-HTML conversion
#[derive(Parser, Debug)]
#[command(name = "cortex-worker", about = "CorTeX worker for latexml-oxide")]
struct Cli {
  /// Dispatcher ventilator address
  #[arg(long, default_value = "tcp://localhost:51695")]
  source_address: String,

  /// Dispatcher sink address
  #[arg(long, default_value = "tcp://localhost:51696")]
  sink_address: String,

  /// Service name as registered in CorTeX. Must match the service's `name`
  /// **exactly**: the dispatcher's ventilator leases tasks for this name, and
  /// the sink re-validates each returned result's service name against the
  /// task's service id (`src/dispatcher/sink.rs`) — a mismatch silently
  /// discards the result. The CorTeX preview registers this service as
  /// `oxidized_tex_to_html` (underscored — names use underscores consistently,
  /// matching the `oxidized_tex_to_html.zip` result bundle), so that is the
  /// default.
  #[arg(long, default_value = "oxidized_tex_to_html")]
  service: String,

  /// Number of parallel worker threads
  #[arg(long, default_value = "1")]
  pool_size: usize,

  /// Stable harness slot index, set internally by `--harness` on each child it spawns. When present
  /// it replaces the PID in the worker's ZMQ identity, so a slot keeps the SAME `worker_metadata`
  /// name across respawns and runs (the harness keeps exactly one live process per slot, so it can't
  /// collide under `router_handover`). Not for manual use.
  #[arg(long, hide = true)]
  worker_slot: Option<u32>,

  /// The harness's exit-report directory, set internally by `--harness` on each child it spawns:
  /// the child keeps a claim on its in-flight task there, so the harness can return a result for
  /// a task whose child died mid-conversion (`exit_report`). Not for manual use.
  #[arg(long, hide = true)]
  exit_report_dir: Option<PathBuf>,

  /// ZMQ message frame size in bytes
  #[arg(long, default_value = "100000")]
  message_size: usize,

  /// Maximum number of tasks to process before exiting
  #[arg(long)]
  limit: Option<usize>,

  /// Run in standalone mode (single conversion, no dispatcher)
  #[arg(long)]
  standalone: bool,

  /// Input ZIP file (requires --standalone: without it the worker would join the dispatcher)
  #[arg(long, requires = "standalone")]
  input: Option<String>,

  /// Output ZIP file (requires --standalone; default: stdout)
  #[arg(long, requires = "standalone")]
  output: Option<String>,

  /// Conversion profile: ar5iv, generic
  #[arg(long, default_value = "ar5iv", value_parser = ["ar5iv", "generic"])]
  profile: String,

  /// Additional packages to preload
  #[arg(long)]
  preload: Vec<String>,

  /// Additional search paths (repeatable). Mirrors Perl LaTeXML's --path.
  /// Each entry is searched after the per-job source directory, so
  /// e.g. `--path=ar5iv-bindings/originals` makes raw .tex files in
  /// the ar5iv repo available to InputDefinitions.
  #[arg(long = "path")]
  search_paths: Vec<String>,

  /// Per-document timeout in seconds. Default 180s.
  ///
  /// **Canvas/benchmark runs MUST use a `--release` (or `maxperf`) build.**
  /// In release, even the xy-pic / pgfplots-heavy long-tail (witness
  /// 2308.16841: 3 large xymatrix diagrams) completes in <10s; the
  /// budget then catches genuine infinite loops. Debug builds are ~12×
  /// slower (61s for the same paper) and will approach it — that is a
  /// tooling/profile issue, not a reason to widen the timeout.
  ///
  /// **Coupled to the dispatcher lease** (`cortex.toml lease_timeout_seconds`):
  /// the lease MUST stay above this with margin, so a lease expiry reliably
  /// means a *dead* worker (not a slow-but-live one) — otherwise the reaper
  /// double-leases a paper still being converted. At 180s here the lease is
  /// 240s (60s margin). Move the two together. One paper may outlive it: when
  /// no dump matches the worker's TeX tree, its first paper builds the formats
  /// off this clock (`watchdog::off_the_clock`): its bound is the timeout plus
  /// the build's own (`format_dumps`: the lock's 300 s wait and 300 s for the
  /// build), 180 + 600 s, and only that paper is re-leased. The image's prebuilt dumps
  /// (Dockerfile `--init`, `tools/make_formats.sh`) keep it from happening.
  ///
  /// History: 60s→120s (8-way contention pushed 21-48s standalone runs past
  /// 60s: 2306.16591, 2307.05570, 2312.13092, 2404.17751, 2311.03376,
  /// 2307.10800). 120s→180s (2026-06-18: genuine 120-180s *converging* papers
  /// — e.g. 1810.05740 @131s produces valid output — were lost to the 120s
  /// wall; the deeper >180s tail goes to the quarantine lane, not a wider
  /// global budget).
  #[arg(long, default_value = "180")]
  timeout: u64,

  /// Per-document resident-memory ceiling in MiB (0 disables). The shared
  /// `Watchdog` exits with code 137 if RSS exceeds this, giving a clean
  /// `Fatal:oom:rss` artifact instead of relying solely on the external
  /// `ulimit -v` (which the OS enforces by failing an allocation, harder to
  /// attribute). Defaults to 6 GiB; the fleet's harness children run at 5376 MiB
  /// and `tools/benchmark_canvas.sh` passes the same, under its 8 GiB `ulimit -v`. The same
  /// value is the cooperative memory fuse (a located `Fatal`, polled during
  /// digestion) and sets the streaming watermarks, in every mode; a harness
  /// sets its children's to `--child-mem-limit-mb` − 256 MiB, else the harness's
  /// own `--max-rss-mb`.
  #[arg(long, default_value = "6144")]
  max_rss_mb: u64,

  /// Disable Presentation MathML
  #[arg(long)]
  no_pmml: bool,

  /// Disable TeX annotations in MathML
  #[arg(long)]
  no_mathtex: bool,

  /// Verbose output
  #[arg(short, long)]
  verbose: bool,

  /// Quiet output
  #[arg(short, long)]
  quiet: bool,

  /// Run as a process-supervising **harness**: spawn and keep alive a fleet of
  /// single-conversion (`--pool-size 1`) worker child processes — respawning
  /// any that exit — instead of converting in this process. This is the robust
  /// deployment model: one conversion per process gives each paper its own RAM
  /// ceiling and wall-clock timeout, so a timeout / OOM / panic / segfault
  /// kills only that one worker (the dispatcher's lease reaper recovers its
  /// task) and the harness respawns a fresh process. A single `--pool-size N`
  /// process would instead share one RAM ceiling across N concurrent
  /// conversions, false-positiving the memory guards on every paper.
  #[arg(long)]
  harness: bool,

  /// Harness mode: number of worker child processes to keep alive. Default:
  /// CPU-derived, reserving 1–4 logical cores for the OS + dispatcher.
  #[arg(long)]
  workers: Option<usize>,

  /// Harness mode: per-child **address-space** ceiling in MiB, enforced via
  /// `setrlimit(RLIMIT_AS)` before each child execs (0 disables). Default 5632
  /// (5.5 GiB) — chosen for a **per-worker ~4 GB RSS ceiling**: this bounds
  /// address space (VSZ), and with mimalloc VSZ runs ~1–1.5 GiB above true RSS,
  /// so a 5632 MiB VSZ cap clears a ~4 GB-RSS job and trips at ~4 GB resident.
  /// The derived soft RSS guard and cooperative fuse sit at 5376 MiB (`child_mem_limit_mb - 256`) and
  /// the recycle threshold at 1408 MiB (25%). This cap contains a **single**
  /// runaway job; the fleet-wide `--mem-pressure-floor-mb` governor contains the
  /// **aggregate** (a cluster of concurrently-heavy jobs). A breach makes the
  /// child's next allocation fail with `ENOMEM`, which `custom_alloc_error_hook`
  /// turns into a clean `Fatal:oom` + exit 137, and the harness respawns it.
  ///
  /// History: was 8192 (8 GiB, ~6.5–7 GB RSS) until a 72-worker tikz-cd/xy sweep
  /// let workers reach ~6 GB and the aggregate spiked to 207 GB, tripping the
  /// kernel global OOM-killer (it sacrificed an expendable browser tab; the fleet
  /// survived). The tighter 4 GB-RSS cap keeps the worst-case aggregate well under
  /// box RAM. A genuinely 4–6 GB paper now fails with `Fatal:oom` rather than
  /// risking the box — the deliberate trade behind the lower default.
  #[arg(long, default_value = "5632")]
  child_mem_limit_mb: u64,

  /// Harness mode: fleet **memory-pressure governor** floor in MiB. Omit for
  /// auto (`max(one per-child cap, 10% of RAM)`); `0` disables the governor;
  /// a positive value sets an explicit floor. While system `MemAvailable` is
  /// below the floor, the harness sheds its **largest-RSS** worker (its task is
  /// reported `Fatal:oom:shed`) and pauses respawns until memory recovers past 1.5× the floor —
  /// so the fleet may safely over-commit (the common case runs the full worker
  /// count) yet survives a rare cluster of heavy jobs with a deliberate,
  /// attributable shed instead of an uncontrolled kernel OOM-kill. Pair with an
  /// outer cgroup `memory.max` for a hard backstop.
  #[arg(long)]
  mem_pressure_floor_mb: Option<u64>,

  /// Per-worker memory-based **recycle** threshold in MiB (0 disables). After each
  /// conversion — with the result already returned to the dispatcher, so nothing is
  /// lost — if the worker's RSS exceeds this, it exits cleanly and the harness forks
  /// a fresh one. This reclaims the engine's accumulated interner/arena (a
  /// thread-local that is never reset mid-process — it assumes a short-lived,
  /// one-conversion-per-process model) by process replacement, without failing a
  /// paper, while keeping startup amortized for the common case of light papers. In
  /// harness mode it auto-sets to **25% of `--child-mem-limit-mb`** (= 1408 MiB at the
  /// 5632 MiB default — the validated value: a fresh worker keeps the *full* ceiling for any
  /// single — even aberrant — paper, then retires once it has consumed a quarter of it). This
  /// keeps the fleet's aggregate RSS clear of the mem-pressure governor floor on a full-corpus
  /// sweep (~125 GB vs ~188 GB at 50%), so the governor does not shed workers and produce
  /// transient `never_completed_with_retries` Fatals; with `--child-mem-limit-mb 0`, to 25% of
  /// `--max-rss-mb`. A worker started without `--harness` (standalone or pool) leaves it 0.
  #[arg(long, default_value = "0")]
  allocation_limit_mb: u64,
}

/// Conversion profile presets
#[allow(dead_code)] // Fields used when post-processing is enabled
#[derive(Clone, Debug)]
struct ConversionProfile {
  preloads:          Vec<String>,
  pmml:              bool,
  mathtex:           bool,
  noinvisibletimes:  bool,
  default_resources: bool,
  timeout:           u64,
  /// Resident-memory ceiling in KiB for the shared `Watchdog` (0 = disabled).
  max_rss_kb:        u64,
  /// Pass the CLI's defaults, raw `.sty`/`.cls` loading and ar5iv.sty's runaway limits, to the core (OD #1080);
  /// the ar5iv profile leaves them to its ar5iv.sty preload.
  cli_defaults:      bool,
}

impl ConversionProfile {
  /// The profile `--profile` names (clap admits only `ar5iv` and `generic`), with the command line's limits.
  fn of(cli: &Cli) -> Self {
    let new = if cli.profile == "generic" {
      Self::generic
    } else {
      Self::ar5iv
    };
    new(
      &cli.preload,
      cli.timeout,
      cli.max_rss_mb,
      cli.no_pmml,
      cli.no_mathtex,
    )
  }

  /// Set this thread's cooperative memory fuse from `--max-rss-mb`, and with it the streaming watermarks
  /// (`streaming_restart::restart_watermark`, `stomach::spill_watermark_bytes`), as the CLI does from `--max-memory`
  /// (`stomach::apply_memory_ceiling`). The fuse is thread-local, so each conversion arms it on its own thread; without
  /// this a standalone or pool worker kept the 4.5 GB library default whatever its flag said (row R CORTEXRSS).
  fn arm_memory_fuse(&self) {
    latexml_core::stomach::set_memory_cap(Some(rss_fuse_bytes(self.max_rss_kb / 1024)));
  }

  fn ar5iv(
    extra_preloads: &[String],
    timeout: u64,
    max_rss_mb: u64,
    no_pmml: bool,
    no_mathtex: bool,
  ) -> Self {
    // Preload only ar5iv.sty (which RequirePackages latexml.sty). LaTeX.pool
    // is loaded lazily by \documentclass / \documentstyle digestion. Eagerly
    // preloading LaTeX.pool here previously clobbered plain-TeX papers'
    // primitives (`\magnification`, `\end`, `\bye`) — Perl LaTeXML matches
    // this lazy-load policy.
    let mut preloads = vec!["ar5iv.sty".to_string()];
    preloads.extend(extra_preloads.iter().cloned());
    ConversionProfile {
      preloads,
      pmml: !no_pmml,
      mathtex: !no_mathtex,
      noinvisibletimes: true,
      default_resources: false,
      timeout,
      max_rss_kb: max_rss_mb * 1024,
      cli_defaults: false,
    }
  }

  fn generic(
    extra_preloads: &[String],
    timeout: u64,
    max_rss_mb: u64,
    no_pmml: bool,
    no_mathtex: bool,
  ) -> Self {
    ConversionProfile {
      preloads: extra_preloads.to_vec(),
      pmml: !no_pmml,
      mathtex: !no_mathtex,
      noinvisibletimes: false,
      default_resources: true,
      timeout,
      max_rss_kb: max_rss_mb * 1024,
      cli_defaults: true,
    }
  }
}

/// The CorTeX worker implementation for latexml-oxide
#[derive(Clone)]
struct LatexmlWorker {
  service:               String,
  source_address:        String,
  sink_address:          String,
  identity:              String,
  msg_size:              usize,
  threads:               usize,
  profile:               ConversionProfile,
  verbosity:             i32,
  /// Extra --path search dirs from CLI, prepended to per-job source_dir.
  search_paths:          Vec<String>,
  /// Recycle the worker after a conversion once RSS exceeds this many MiB (0 = no RSS
  /// recycle). See `--allocation-limit-mb` and `Worker::recycle_after_task`.
  alloc_limit_mb:        u64,
  /// Stable harness slot index (`--worker-slot`), if launched by the `--harness`
  /// supervisor. When set, it replaces the PID in the ZMQ identity so a slot keeps
  /// the SAME `worker_metadata` name across respawns and runs (the harness keeps one
  /// live process per slot, so it can't collide under `router_handover`). `None` for
  /// a standalone/pooled worker → the globally-unique PID is used. See
  /// `Worker::stable_identity_suffix`.
  worker_slot:           Option<u32>,
  /// Recycle after a conversion once the address space nears its `RLIMIT_AS` cap
  /// ([`address_space_near_cap`]): set for a harness child (`--worker-slot`, which the
  /// harness respawns) whose cap leaves the headroom above a fresh worker's address space
  /// ([`address_space_recycle_fits`]).
  address_space_recycle: bool,
}

impl LatexmlWorker {
  /// Run the conversion pipeline on an input ZIP archive.
  /// Returns the path to the output ZIP file.
  /// The output zip, with its `remove_on_exit` registration: the caller keeps it until it has consumed and removed the
  /// file, so a watchdog exit meanwhile still sweeps it.
  fn convert_archive(
    &self,
    input_path: &Path,
  ) -> Result<(PathBuf, latexml_core::watchdog::RemoveOnExit), Box<dyn Error>> {
    let wall_start = std::time::Instant::now();
    let arxiv_id = input_path
      .file_stem()
      .and_then(|s| s.to_str())
      .unwrap_or("")
      .to_string();
    // Per-document timeout: two-layer guard.
    //   1. Watchdog thread forcibly aborts after profile.timeout seconds. Catches tight native
    //      loops (Marpa, libxml2, libxslt) that never return to the Rust digestion loop.
    //   2. Cooperative stomach::set_timeout gives a graceful Err(Fatal) for the common case where
    //      digestion polls check_timeout.
    // Watchdog cancels automatically on drop at end of this function.
    let _watchdog = latexml_core::watchdog::Watchdog::with_limits(
      self.profile.timeout,
      self.profile.max_rss_kb,
      Some("--max-rss-mb"),
    );
    if self.profile.timeout > 0 {
      latexml_core::stomach::set_timeout(self.profile.timeout);
    }
    self.profile.arm_memory_fuse();
    #[cfg(debug_assertions)]
    inject_test_fault()?;

    // 1. Unpack the input archive
    // Removed by the watchdog's and the allocation hook's exits too, which skip the `TempDir`'s drop: a timed-out
    // paper left its source tree in the worker's scratch directory for the life of the container.
    let (tempdir, _sources_on_exit, main_tex) = unpack_archive(input_path)?;
    // The paper's date (`latexml::source_date`), ar5iv's archival clock for `\today`: read from the archive's entries,
    // as the CLI does, since the extracted files carry the extraction's clock.
    let main_in_archive = Path::new(&main_tex)
      .strip_prefix(tempdir.path())
      .ok()
      .map(|p| p.to_string_lossy().into_owned());
    let bundle_date = latexml::source_date::of_archive(input_path, main_in_archive.as_deref());
    let source_dir = tempdir.path().to_string_lossy().to_string();
    // The destination, made now so the confinement knows it: a paper reads only from its tree, its destination, the
    // worker's --path directories and the TeX installation (OXIDIZED_DESIGN_DIVERGENCES #1183).
    let dest_dir = TempDir::new()?;
    let _dest_on_exit = latexml_core::watchdog::remove_on_exit(dest_dir.path());
    let dest = dest_dir.path().to_string_lossy().into_owned();
    let confinement = latexml_core::util::pathname::InputConfinement {
      source:      Some(source_dir.clone()),
      destination: Some(dest.clone()),
      site:        Some(dest),
      paths:       self.search_paths.clone(),
    };
    let _confined = latexml_core::util::pathname::confine(confinement.clone());

    // 2. Set up the converter with the profile
    // Source dir first (per-job temp), then user --path entries.
    let mut search_paths = vec![source_dir.clone()];
    search_paths.extend(self.search_paths.iter().cloned());

    let cli_defaults = self.profile.cli_defaults;
    let opts = Config {
      verbosity:               self.verbosity,
      format:                  OutputFormat::HTML5,
      whatsin:                 DataSize::Document,
      whatsout:                DataSize::Document,
      preamble:                None,
      postamble:               None,
      mode:                    None,
      bindings_dispatch:       Some(Rc::new(latexml_package::dispatch)),
      extra_bindings_dispatch: Some(Rc::new(latexml_contrib::dispatch)),
      preload:                 Some(self.profile.preloads.clone()),
      search_paths:            Some(search_paths),
      include_comments:        Some(false),
      strict:                  None,
      include_styles:          cli_defaults.then_some(true),
      if_limit:                cli_defaults.then_some(RUNAWAY_IF_LIMIT),
      absorb_limit:            cli_defaults.then_some(RUNAWAY_ABSORB_LIMIT),
      nomathparse:             None,
      // Corpus/parity sweeps never emit locators — keep the zero-cost path.
      source_map:              None,
      // Corpus sweeps don't override input decoding — default (UTF-8) applies.
      inputencoding:           None,
      streaming:               None,
      source_date_epoch:       bundle_date,
      handoff_file:            None,
      documentid:              None,
      confinement:             Some(confinement),
    };

    let mut converter = Converter::from_config(opts.clone());
    converter.note_main_source(&main_tex);
    if let Err(e) = converter.prepare_session(&opts) {
      return Err(format!("Failed to prepare converter: {}", e).into());
    }

    // 3. Convert — eager first; a memory stop (the restart watermark or the
    // fuse) reruns the paper under --streaming in a fresh session, as the CLI
    // does (batches 56dw/56dz). The watermark is thread-local and re-armed per
    // paper; the stop signal is taken by the decision, so a persistent thread
    // starts the next paper clean.
    // Persistent pool thread: a prior paper whose streaming rerun ITSELF
    // fused leaves a stale `Fuse` signal (the rerun has no take after it).
    // Clear it before arming so this paper is judged on its own memory, and
    // so a panic between arm and decide (caught below) cannot carry one over.
    latexml_core::stomach::take_streaming_restart_signal();
    latexml_core::stomach::set_streaming_restart_watermark(
      latexml::streaming_restart::restart_watermark(),
    );
    let mut response = converter.convert(main_tex.clone());
    latexml_core::stomach::set_streaming_restart_watermark(None);
    let ceiling_mib = self.profile.max_rss_kb / 1024;
    if let Some(budget) = latexml::streaming_restart::restart_budget(ceiling_mib, &main_tex) {
      let (rss_mb, cap_mb) = latexml::streaming_restart::release_before_rerun();
      // The refusal guard trusts post-release RSS to tell a futile rerun (the
      // memory is held by something streaming won't bound) from a worthwhile
      // one. mimalloc's `mi_collect` returns the freed pages so the reading is
      // honest; jemalloc holds them under decay, so RSS reads high even after
      // the boxes are gone — trusting it would refuse exactly the memory-heavy
      // papers the jemalloc harness build targets. Under jemalloc, always
      // attempt the rerun; its own fuse is the backstop.
      let refuse = cfg!(not(feature = "jemalloc")) && cap_mb > 0 && rss_mb >= cap_mb;
      if refuse {
        emit_error(
          "streaming",
          "restart",
          &format!(
            "the eager conversion stopped for memory and {rss_mb} MB stay resident after \
             releasing it (cap {cap_mb} MB): not restarting under --streaming"
          ),
        );
      } else {
        latexml_core::watchdog::reset_memory_fatal();
        let mut streaming_opts = opts.clone();
        streaming_opts.streaming = Some(budget);
        let mut restarted = Converter::from_config(streaming_opts.clone());
        restarted.note_main_source(&main_tex);
        if let Err(e) = restarted.prepare_session(&streaming_opts) {
          return Err(format!("Failed to prepare the streaming restart session: {}", e).into());
        }
        latexml_core::common::error::emit_info(
          "streaming",
          "restart",
          &format!(
            "the eager conversion stopped for memory; restarting under --streaming (fragment \
             budget {budget} boxes, {rss_mb} MB resident after release) on the remaining \
             wall-clock allowance"
          ),
        );
        response = restarted.convert(main_tex.clone());
      }
    }
    let xml = response
      .result
      .ok_or_else(|| format!("Conversion failed for {}", main_tex))?;

    // 4. Create destination directory for images/resources Perl LaTeXML.pm L200-205: derive HTML
    //    name from source TeX name e.g., 9256.tex → 9256.html (format "html5" → extension "html")
    let source_name = Path::new(&main_tex)
      .file_stem()
      .and_then(|s| s.to_str())
      .unwrap_or("document");
    let html_filename = format!("{}.html", source_name);
    let dest_html = dest_dir.path().join(&html_filename);
    let dest_html_str = dest_html.to_string_lossy().to_string();

    // 5. Post-process: MathML + XSLT (matching CorTeX tex_to_html settings)
    let post = latexml::post::run_post_processing_logged(&xml, &latexml::post::PostOptions {
      pmml:                      self.profile.pmml,
      // Presentation MathML only — matches Perl LaTeXML's CorTeX `tex_to_html`
      // (whose output carries zero Content MathML) and the ar5iv profile, whose
      // sole math tweak is ar5iv.sty's `intent=":literal"` on the presentation
      // tree. Emitting Content MathML here was wrong on two counts: (1) it is
      // not part of this profile, and (2) the pmml+cmml two-pass chain never
      // folds the content tree into `<m:annotation-xml>` (combine_parallel is
      // unwired in latexml_post), so it leaked as an orphan `<apply>` sibling of
      // `<m:semantics>` that browsers render as stray text after every formula.
      cmml:                      false,
      keep_xmath:                false,
      stylesheet:                latexml::post::default_stylesheet(Some("html5")),
      destination:               Some(&dest_html_str),
      source_directory:          Some(&source_dir),
      site_directory:            None,
      search_paths:              &[],
      default_resources:         self.profile.default_resources,
      css_files:                 &[],
      js_files:                  &[],
      noinvisibletimes:          self.profile.noinvisibletimes,
      plane1:                    true,
      hackplane1:                false,
      mathtex:                   self.profile.mathtex,
      unicodemath:               false,
      url_style:                 latexml_post::crossref::UrlStyle::File,
      navigationtoc:             None,
      is_html:                   Some(true),
      split:                     false,
      split_xpath:               None,
      split_naming:              None,
      xslt_parameters:           &[],
      schemadocs:                false,
      // Vector-SVG fast path. 0 = auto: every PDF at most 500 KiB, raster-bearing
      // ones included (PR 816), goes through the vector-SVG converters (mutool →
      // pdftocairo), PNG on failure or an enlarged raster (PERFORMANCE.md §"Vector-SVG
      // fast path").
      // A positive integer is an explicit KB threshold;
      // `LATEXML_GRAPHICS_VECTOR_AUTO_OFF=1` disables the auto default.
      graphics_svg_threshold_kb: 0,
      // Canvas-bulk path: always convert graphics; no favicon/timestamp.
      graphicimages:             true,
      timestamp:                 None,
      icon:                      None,
      // cortex_worker is the canvas-bulk path — always emit the full
      // document, never the fragment / math extraction variants.
      whatsout:                  latexml_post::extract::Whatsout::Document,
      // Every paper gets a fresh, packed directory: its cache stays in memory.
      nocache:                   true,
    });

    // 6. Get log and status (Perl: status line is last line of log).
    //
    // Fold the post-processing status into the verdict — Perl LaTeXML reports `max(core, post)`
    // (LaTeXML.pm L631-634), so a post-only fatal (a Graphics/MathML/XSLT failure on a cleanly
    // digested core) marks the document fatal instead of passing as the core's status. The
    // `PostOutcome.status_code` is already the combined core+post code (the REPORT counter is not
    // reset between phases); `max()` with the core code is the documented belt-and-suspenders.
    let status_code = response.status_code.max(post.status_code);
    let status_str = latexml_core::common::error::conversion_status_line(status_code);
    let html = post.html;
    // Emit the total job wall-time as a CorTeX log message so the dispatcher persists it: CorTeX
    // parses `Info:runtime_ms:<N>` into log_infos (category=runtime_ms, what=N, details=empty), so
    // the conversion time surfaces as its own report category whose drill-down subreport is the
    // per-value distribution — and still gives a per-paper handle for ranking the slowest
    // conversions. Captured for graceful conversion-fatals too (TokenLimit/PushbackLimit/… still
    // come through here). Placed before the Status line, which must remain the last line of the log.
    let runtime_ms = wall_start.elapsed().as_millis();
    // Append the post-processing log (Graphics/MathML/XSLT `Info!`/`Warn!`/`post_error` lines,
    // incl. silent EPS→PNG failures) after the core conversion log so post-phase messages reach
    // cortex.log and the dashboard reports — the Rust equivalent of Perl LaTeXML's single
    // `flush_log()` after `convert_post`. Omit the segment (no blank line) when post logged nothing.
    // Trim trailing newlines before joining so already-terminated segments
    // don't produce blank separator lines (cosmetic, but the log-noise class
    // 5f3c4a0566 removed).
    // A document's own `<severity>:cortex:` lines (a `\message`) must not read as CorTeX's tags.
    let core_log = defuse_cortex_tags(response.log.trim_end_matches('\n'));
    let log = if post.log.is_empty() {
      format!("{core_log}\nInfo:runtime_ms:{runtime_ms}\n{status_str}")
    } else {
      let post_log = defuse_cortex_tags(post.log.trim_end_matches('\n'));
      format!("{core_log}\n{post_log}\nInfo:runtime_ms:{runtime_ms}\n{status_str}")
    };

    // 7. Finalize per-job telemetry. Phase counters were populated by the converter/post guards;
    //    here we fill in identifiers, wall, and resource peaks before serializing.
    let telemetry_json = {
      use latexml_core::{
        common::error::{LogStatus, get_status},
        telemetry,
      };
      telemetry::set_paper_id(&arxiv_id);
      telemetry::set_wall_us(wall_start.elapsed().as_micros() as u64);
      telemetry::set_category(match status_code {
        0 | 1 => "ok",
        2 => "conversion_error",
        _ => "conversion_fatal",
      });
      telemetry::set_exit_code(status_code as i32);
      telemetry::set_output_bytes(html.len() as u64);
      telemetry::set_max_rss_kb(read_max_rss_kb_proc());
      let (cu, cs) = latexml_core::watchdog::children_cpu_time_us();
      telemetry::set_child_rusage_us(cu, cs);
      // Snapshot Error!/Warn!/Fatal! counts from common::error::REPORT
      // (the canonical counter populated by note_status). Without this
      // copy the telemetry `errors`/`warnings`/`fatal_errors` fields
      // stay 0 even when the log shows hundreds of errors — observed
      // across stages 01-10 (190k jobs).
      telemetry::set_status_counts(
        get_status(LogStatus::Warning) as u32,
        get_status(LogStatus::Error) as u32,
        get_status(LogStatus::Fatal) as u32,
      );
      telemetry::take().to_json_line()
    };

    // 8. Pack output ZIP: HTML (named after source) + images + log + status + telemetry.
    //    The path must be UNIQUE per task, not just per process: with `--pool-size N`
    //    (N worker threads sharing one PID) a PID-only name would have every thread
    //    write the same `/tmp/cortex_output_<pid>.zip` concurrently — interleaved
    //    writes corrupt the archive and threads stream each other's bytes back. A
    //    process-wide atomic sequence makes it collision-free across threads + papers.
    let output_path = unique_output_path();
    // A watchdog exit while packing, or before the caller removes it, would leave the zip.
    let output_on_exit = latexml_core::watchdog::remove_on_exit(&output_path);
    latexml_post::pack::pack_archive(&latexml_post::pack::PackOptions {
      zip_path:          &output_path.to_string_lossy(),
      html_filename:     &html_filename,
      html:              &html,
      log_filename:      Some("cortex.log"),
      log:               &log,
      status:            &status_str,
      resource_dir:      Some(dest_dir.path()),
      telemetry_json:    Some(&telemetry_json),
      // Canvas bundles are ephemeral (extracted then discarded); leave
      // member timestamps at the crate default.
      source_date_epoch: None,
    })?;

    Ok((output_path, output_on_exit))
  }
}

/// The harness tests' way to make a child look reused: with `CORTEX_WORKER_TEST_GROW_MB` set, the
/// first conversion first reserves that much address space (`PROT_NONE`, never touched), as a
/// long-lived child's allocator reservations grow it. Debug-assertion builds only.
#[cfg(debug_assertions)]
fn grow_address_space_for_test() {
  static GROWN: std::sync::Once = std::sync::Once::new();
  GROWN.call_once(|| {
    let Some(mb) = std::env::var("CORTEX_WORKER_TEST_GROW_MB")
      .ok()
      .and_then(|value| value.parse::<usize>().ok())
    else {
      return;
    };
    // SAFETY: an anonymous `PROT_NONE` mapping, never accessed and never unmapped.
    unsafe {
      libc::mmap(
        std::ptr::null_mut(),
        mb << 20,
        libc::PROT_NONE,
        libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_NORESERVE,
        -1,
        0,
      );
    }
  });
}

/// The harness tests' way to make a child die mid-conversion, as production children do: with
/// `CORTEX_WORKER_TEST_FAULT` set, a conversion (its watchdog armed) logs one warning (the
/// partial log the harness returns), then sleeps until the watchdog ends it (`sleep`), allocates
/// past any address-space limit (`alloc`), exhausts the address space before one allocation fails
/// (`alloc_exhausted`, so the hook's own allocations fail too), raises SIGSEGV (`segv`), overflows its stack
/// (`stack`), or fails cleanly with an `Err` (`fail`, the worker's own Fatal result). Compiled into
/// builds with debug assertions only — never a release worker.
#[cfg(debug_assertions)]
fn inject_test_fault() -> Result<(), String> {
  let Ok(fault) = std::env::var("CORTEX_WORKER_TEST_FAULT") else {
    return Ok(());
  };
  latexml_core::util::logger::bind_log();
  emit_warn(
    "cortex_worker",
    "test_fault",
    &format!("injecting the test fault {fault}"),
  );
  match fault.as_str() {
    "sleep" => loop {
      std::thread::sleep(std::time::Duration::from_secs(3600));
    },
    "alloc" => {
      let huge: Vec<u8> = Vec::with_capacity(1 << 40);
      std::hint::black_box(huge);
    },
    "alloc_exhausted" => {
      // Fill the address space under `RLIMIT_AS` through the wrapped allocator, which returns null
      // rather than calling the allocation-failure hook, down to its smallest blocks; then fail
      // one allocation through the hook, which now fails every allocation of its own too.
      let mut size = 1usize << 26;
      while size >= 16 {
        let layout = Layout::from_size_align(size, 16).unwrap();
        // SAFETY: a layout of non-zero size; the blocks are leaked on purpose.
        while !unsafe { GLOBAL.inner().alloc(layout) }.is_null() {}
        size /= 2;
      }
      let last: Vec<u8> = Vec::with_capacity(64);
      std::hint::black_box(last);
    },
    "segv" => {
      // SAFETY: raising a signal; the recorder handler records it and the default action ends the
      // process.
      unsafe {
        libc::raise(libc::SIGSEGV);
      }
    },
    "stack" => {
      /// Recurse until the thread's stack guard page stops it.
      fn deeper(depth: u64) -> u64 {
        let frame = std::hint::black_box([depth; 64]);
        if depth == u64::MAX {
          return frame[0];
        }
        deeper(depth + 1).wrapping_add(frame[1])
      }
      std::hint::black_box(deeper(0));
    },
    "fail" => return Err("the test fault `fail`".to_string()),
    _ => {},
  }
  Ok(())
}

/// `log` with every line shaped like a CorTeX message in the `cortex` category —
/// `<severity>:cortex:…`, any severity in any case, as CorTeX's parser lowercases the severity and
/// files an unknown one as `Info` — indented by one space, so the line-anchored parser reads it as
/// plain text: such lines in a conversion log come from the document (a `\message`), never from
/// latexml-oxide, and must not pose as CorTeX's own tags (`Info:cortex:retryable`, which the
/// harness's exit reports carry).
fn defuse_cortex_tags(log: &str) -> String {
  if !log.to_ascii_lowercase().contains(":cortex:") {
    return log.to_string();
  }
  let mut defused = String::with_capacity(log.len() + 16);
  for (index, line) in log.split('\n').enumerate() {
    if index > 0 {
      defused.push('\n');
    }
    if is_cortex_message_line(line) {
      defused.push(' ');
    }
    defused.push_str(line);
  }
  defused
}

/// Whether `line` has CorTeX's message shape in the `cortex` category: `^[^ :]+:cortex:` — the
/// severity is anything but a space or a colon (a tab included), as CorTeX's own `^([^ :]+):`.
fn is_cortex_message_line(line: &str) -> bool {
  line.split_once(':').is_some_and(|(severity, rest)| {
    !severity.is_empty()
      && !severity.contains(' ')
      && rest
        .get(..7)
        .is_some_and(|category| category.eq_ignore_ascii_case("cortex:"))
  })
}

/// Read peak RSS in KB from /proc/self/status's VmHWM. 0 on failure.
fn read_max_rss_kb_proc() -> u64 {
  fs::read_to_string("/proc/self/status")
    .ok()
    .and_then(|content| {
      content
        .lines()
        .find(|l| l.starts_with("VmHWM:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|n| n.parse::<u64>().ok())
    })
    .unwrap_or(0)
}

/// Maximum number of *consecutive* caught panics before the worker process
/// recycles (a clean exit, after returning the paper's Fatal result) for a fresh
/// supervisor restart. A single poison paper among healthy
/// ones never trips this (the streak resets on the next success); a sustained
/// run of panics means the thread-local engine state is likely corrupted
/// (an unwind left a lock/`RefCell` mid-mutation), so a fresh process is safer
/// than risking silently-wrong output on subsequent papers. (It used to `exit(70)`
/// before returning the result, which left the task to the lease reaper.)
const MAX_CONSECUTIVE_PANICS: u32 = 5;

/// Set once a worker thread reaches [`MAX_CONSECUTIVE_PANICS`]: every worker thread recycles
/// after returning its current result ([`Worker::recycle_after_task`]).
static RECYCLE_AFTER_PANICS: AtomicBool = AtomicBool::new(false);

thread_local! {
  /// Consecutive caught-panic counter for *this* worker thread (each pool
  /// thread keeps its own engine state, hence its own streak).
  static PANIC_STREAK: Cell<u32> = const { Cell::new(0) };

  /// Detail of the most recent panic on this thread — the panic **location**
  /// (`file:line:col`) plus message — stashed by the panic hook
  /// ([`install_panic_hook`]) at unwind time, then consumed by [`Worker::convert`]
  /// for the failure artifact. `catch_unwind` only hands back the payload (the
  /// bare message, e.g. "called `Option::unwrap()` on a `None` value"), which has
  /// no location; capturing it in the hook is the only way to record *where* a
  /// conversion panicked. The full backtrace is emitted to stderr by the hook.
  static LAST_PANIC_DETAIL: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Install a process-wide panic hook that records, for every panic, the panic
/// **location** + message (into [`LAST_PANIC_DETAIL`] for the failing task's
/// artifact) and prints the **full backtrace** to stderr (captured in the
/// worker/harness log) so a caught conversion panic is debuggable. Uses
/// `Backtrace::force_capture`, so a backtrace is taken regardless of
/// `RUST_BACKTRACE`; the panic location is present even in a stripped release
/// build (panic-location strings survive `strip`), while symbolicated frames
/// need a build with debug info.
fn install_panic_hook() {
  std::panic::set_hook(Box::new(|info| {
    let loc = info
      .location()
      .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
      .unwrap_or_else(|| "<unknown location>".to_string());
    let payload = info.payload();
    let msg = payload
      .downcast_ref::<&str>()
      .map(|s| (*s).to_string())
      .or_else(|| payload.downcast_ref::<String>().cloned())
      .unwrap_or_else(|| "<non-string panic payload>".to_string());
    let bt = std::backtrace::Backtrace::force_capture();
    // Full backtrace → stderr (captured in the worker/harness log) for debugging.
    eprintln!("Fatal:panic:backtrace panicked at {loc}: {msg}\n{bt}");
    // Under `panic = "abort"` this panic ends the process: a harness child tells the harness.
    if cfg!(panic = "abort") {
      exit_report::record_panic(&format!("panicked at {loc}: {msg}"));
      // The abort runs no destructor: a document's texlua would outlive it.
      latexml_core::watchdog::try_kill_registered_children();
    }
    // Bounded location+message → the per-task failure artifact (parser-safe).
    LAST_PANIC_DETAIL.with(|p| *p.borrow_mut() = Some(format!("panicked at {loc}: {msg}")));
  }));
}

impl Worker for LatexmlWorker {
  /// Convert one task archive, **isolating every failure mode of the
  /// latexml-oxide conversion call** so a single paper can never take the
  /// worker down (the "anything that can go wrong will go wrong" contract):
  ///
  /// * A returned `Err` (unpack failure, disk-write failure, …) → a structured
  ///   `Status:conversion:3` archive carrying a `Fatal:conversion:*` log line.
  /// * A **panic** inside digestion/post-processing (the most dangerous case:
  ///   it would otherwise unwind through `pericortex`'s loop and kill the
  ///   process) → caught here (release builds use `panic = "unwind"`), turned
  ///   into a `Fatal:panic:*` archive, and counted toward [`MAX_CONSECUTIVE_PANICS`].
  ///
  /// Either way the dispatcher receives an attributable result for the paper
  /// instead of losing the task (and the worker), and the next paper proceeds.
  /// Timeouts / OOM are handled out-of-band by the `Watchdog` + alloc hook
  /// (they exit the process); a harness child's task then gets its result from
  /// the harness (`exit_report`), any other's is recovered by the dispatcher's lease reaper.
  fn convert(&self, path: &Path) -> Result<File, Box<dyn Error>> {
    let arxiv_id = path
      .file_stem()
      .and_then(|s| s.to_str())
      .unwrap_or("document")
      .to_string();
    // pericortex names the leased archive `<taskid>.zip`: claim that task, so a death from here on
    // still returns a result for it (a harness child only). The claim ends when `convert` returns,
    // on every path: the task then has its result (or pericortex's empty reply).
    #[cfg(debug_assertions)]
    grow_address_space_for_test();
    let _claimed = exit_report::claim_task(self.get_identity(), &arxiv_id);
    // pericortex receives the archive into its own per-task `cortex_task*` directory, a `TempDir` that its loop drops
    // after the reply. An exit that skips destructors (the watchdog's, the allocation-failure hook's) left it behind:
    // 565,483 of them, 434 GB, in the fleet's scratch directory by 2026-10-14. Sweep it with the run's own trees.
    let _input_on_exit = path
      .parent()
      .filter(|dir| {
        dir
          .file_name()
          .and_then(|name| name.to_str())
          .is_some_and(|name| name.starts_with("cortex_task"))
      })
      .map(latexml_core::watchdog::remove_on_exit);

    // `AssertUnwindSafe`: the engine state is a thread-local singleton rebuilt
    // per paper (`prepare_session`), so a caught unwind does not hand a logically
    // half-updated value across the boundary — the next paper re-initialises it.
    let outcome = std::panic::catch_unwind(AssertUnwindSafe(|| self.convert_archive(path)));
    // A paper the watchdog is ending hands on no result built over its deleted trees. (A claim landing just after this
    // check can leave one failure zip, registered after the sweep emptied the registry: accepted.)
    latexml_core::watchdog::park_if_exiting();

    let (output_path, _output_on_exit) = match outcome {
      Ok(Ok((path, on_exit))) => {
        PANIC_STREAK.with(|s| s.set(0));
        (path, on_exit)
      },
      Ok(Err(e)) => {
        // The conversion failed cleanly (returned `Err`). Not a panic, so don't
        // touch the streak — produce an attributable Fatal result and continue.
        //
        // An *unprocessable input* (no convertible TeX source) is sentinel-prefixed
        // `invalid:<what>: <message>` (find_main_tex / PDF-magic / binary). Route it to
        // the `invalid` category — Perl emits `Fatal('invalid', …)` for the same cases,
        // and the dispatcher maps a fatal/`invalid`-category message to the **Invalid**
        // status (its own report row, discounted from the total) rather than a plain
        // Fatal. Anything else is a genuine conversion failure: `conversion:caught`.
        let es = e.to_string();
        let (category, what, message) = match es.strip_prefix("invalid:") {
          Some(rest) => {
            let (what, msg) = rest.split_once(": ").unwrap_or((rest, ""));
            ("invalid", what, msg)
          },
          None => ("conversion", "caught", es.as_str()),
        };
        emit_warn(
          "cortex_worker",
          "failed",
          &format!(
            "conversion of {arxiv_id} failed ({category}:{what}): {message}; returning a Fatal result archive"
          ),
        );
        failure_zip_on_exit(write_failure_zip(&arxiv_id, category, what, message)?)
      },
      Err(panic) => {
        // Prefer the panic hook's captured detail (location + message); fall back
        // to the bare payload if the hook didn't run for some reason.
        let msg = LAST_PANIC_DETAIL
          .with(|p| p.borrow_mut().take())
          .unwrap_or_else(|| panic_message(&*panic));
        let streak = PANIC_STREAK.with(|s| {
          let n = s.get() + 1;
          s.set(n);
          n
        });
        emit_error(
          "cortex_worker",
          "panic",
          &format!(
            "PANIC caught converting {arxiv_id} (consecutive: {streak}/{MAX_CONSECUTIVE_PANICS}): {msg}"
          ),
        );
        if streak >= MAX_CONSECUTIVE_PANICS {
          emit_error(
            "cortex_worker",
            "panic",
            &format!(
              "{MAX_CONSECUTIVE_PANICS} consecutive panics — engine state is likely corrupted; \
               returning this paper's Fatal result, then recycling the worker (a clean exit) for \
               a fresh process."
            ),
          );
          RECYCLE_AFTER_PANICS.store(true, Ordering::Release);
        }
        failure_zip_on_exit(write_failure_zip(&arxiv_id, "panic", "caught", &msg)?)
      },
    };

    let file = File::open(&output_path)?;
    // Clean up temp file after opening (the open fd keeps the bytes readable).
    let _ = fs::remove_file(&output_path);
    // NB: do NOT reset the thread engine here. The persistent worker relies on
    // the dump definitions (loaded once) PERSISTING across papers — `prepare_session`
    // re-initialises only the ephemeral per-conversion state. Returning memory to
    // the OS between papers is the **allocator's** job (jemalloc decay under
    // `--features jemalloc`), not an explicit engine reset: an earlier attempt to
    // call `reset_thread_engine()` here wiped the persisted definitions and made
    // every subsequent conversion panic (`unwrap() on None`). See the harness
    // validation, 2026-06-17.
    Ok(file)
  }

  fn message_size(&self) -> usize { self.msg_size }

  fn get_service(&self) -> &str { &self.service }

  fn get_source_address(&self) -> Cow<'_, str> { Cow::Borrowed(&self.source_address) }

  fn get_sink_address(&self) -> Cow<'_, str> { Cow::Borrowed(&self.sink_address) }

  fn pool_size(&self) -> usize { self.threads }

  fn set_identity(&mut self, identity: String) { self.identity = identity; }

  fn get_identity(&self) -> &str { &self.identity }

  /// A harness child (`--worker-slot N`) reports its stable slot so pericortex uses
  /// `<host>:<service>:<slot>` instead of the PID — the slot's `worker_metadata` row is then reused
  /// across respawns/runs. Safe because the harness keeps one live process per slot (no concurrent
  /// `router_handover` collision). A standalone/pooled worker returns `None` → PID (globally unique).
  fn stable_identity_suffix(&self) -> Option<String> {
    self.worker_slot.map(|slot| format!("{slot:02}"))
  }

  /// Recycle this worker (clean exit → fresh respawn) after [`MAX_CONSECUTIVE_PANICS`],
  /// once its resident memory has
  /// grown past `--allocation-limit-mb`, or once its address space nears its
  /// `RLIMIT_AS` cap ([`address_space_near_cap`]). Called by `start_single` AFTER the
  /// result is returned, so no paper is lost. Reads current `VmRSS` (one cheap `/proc`
  /// read); `0` disables the RSS test. Bounds the engine's never-reset thread-local
  /// interner/arena by process replacement rather than a fragile mid-life reset.
  fn recycle_after_task(&self) -> bool {
    if RECYCLE_AFTER_PANICS.load(Ordering::Acquire) {
      eprintln!("recycle: {MAX_CONSECUTIVE_PANICS} consecutive panics");
      return true;
    }
    if self.alloc_limit_mb > 0
      && let Some(rss_kb) = latexml_core::watchdog::process_rss_kb()
      && rss_kb / 1024 > self.alloc_limit_mb
    {
      eprintln!(
        "recycle: RSS {rss_kb} kB past --allocation-limit-mb {}",
        self.alloc_limit_mb
      );
      return true;
    }
    if self.address_space_recycle
      && let Some((size_kb, limit_kb)) = address_space_kb()
      && (address_space_near_cap(size_kb, limit_kb) || size_kb > RECYCLE_ADDRESS_SPACE_KB)
    {
      eprintln!(
        "recycle: address space VmSize {size_kb} kB past {RECYCLE_ADDRESS_SPACE_KB} kB or within the \
         headroom of RLIMIT_AS {limit_kb} kB"
      );
      return true;
    }
    false
  }
}

/// A harness child's address space once the engine is loaded: 2,693 MB for a 12 s old child
/// in run 336.
const FRESH_ADDRESS_SPACE_KB: u64 = 2_760_000;

/// Address space a large paper may still need above a worker's current size: 1106.3786
/// peaks at 3,612 MB of address space (`VmPeak`) in a fresh process, about 1 GB above a
/// fresh worker's 2.7 GB.
const ADDRESS_SPACE_HEADROOM_KB: u64 = 1536 * 1024;

/// Address space past which a worker recycles whatever its cap (user ruling 2026-10-15, "recycle
/// earlier"): a child the allocator's reservations had grown to 3-4 GB still took the next paper,
/// and a paper that fits a fresh worker failed its allocations there — 53 of run 353's 59
/// Error→Fatal `oom:alloc_failed` papers convert cleanly in a fresh process under the same
/// `RLIMIT_AS` (hep-ph0006359, math0111204, math0305067). 3 GiB is a fresh worker's
/// [`FRESH_ADDRESS_SPACE_KB`] plus about 0.5 GB.
const RECYCLE_ADDRESS_SPACE_KB: u64 = 3 * 1024 * 1024;

/// True when an address space of `size_kb` is within [`ADDRESS_SPACE_HEADROOM_KB`] of the
/// `RLIMIT_AS` cap `limit_kb`. The harness caps each child's address space
/// (`--child-mem-limit-mb`), and the allocator's reservations grow it far past the
/// resident set: in run 336 workers at about 1 GB RSS sat at 4.8-5.6 GB of a 5.5 GiB cap,
/// so the RSS recycle never fired while libxml2's `malloc` failed. Post-processing's XPath
/// evaluation then returned nothing — a hundred `Error:post:xpath` and a
/// `Fatal:TooManyErrors` on papers that convert cleanly in a fresh process (math0005012,
/// 1209.0448, 1310.4783).
fn address_space_near_cap(size_kb: u64, limit_kb: u64) -> bool {
  size_kb.saturating_add(ADDRESS_SPACE_HEADROOM_KB) > limit_kb
}

/// Whether this process's `RLIMIT_AS` leaves [`ADDRESS_SPACE_HEADROOM_KB`] above a fresh
/// worker's address space. Below that (a `--child-mem-limit-mb` under about 4.1 GiB) the
/// recycle would follow every paper, so such a child keeps the RSS recycle alone and says
/// so once. The cap is set before `exec`, so this is decided at start.
fn address_space_recycle_fits() -> bool {
  let Some((_, limit_kb)) = address_space_kb() else {
    return false;
  };
  let fits = limit_kb >= FRESH_ADDRESS_SPACE_KB + ADDRESS_SPACE_HEADROOM_KB;
  if !fits {
    eprintln!(
      "address-space recycle off: RLIMIT_AS {limit_kb} kB leaves less than {ADDRESS_SPACE_HEADROOM_KB} kB \
       above a fresh worker's {FRESH_ADDRESS_SPACE_KB} kB"
    );
  }
  fits
}

/// This process's address space (`VmSize`) and its soft `RLIMIT_AS`, both in KiB; `None`
/// when there is no cap or `/proc` is unreadable (Linux-only).
fn address_space_kb() -> Option<(u64, u64)> {
  #[cfg(target_os = "linux")]
  {
    parse_address_space(
      &fs::read_to_string("/proc/self/status").ok()?,
      &fs::read_to_string("/proc/self/limits").ok()?,
    )
  }
  #[cfg(not(target_os = "linux"))]
  {
    None
  }
}

/// [`address_space_kb`] on the text of `/proc/self/status` and `/proc/self/limits`:
/// `VmSize` (KiB) and the soft `Max address space` (bytes; `unlimited` is no cap).
#[cfg(any(target_os = "linux", test))]
fn parse_address_space(status: &str, limits: &str) -> Option<(u64, u64)> {
  let size_kb = status
    .lines()
    .find_map(|line| line.strip_prefix("VmSize:"))
    .and_then(|rest| rest.split_whitespace().next()?.parse::<u64>().ok())?;
  let limit_bytes = limits
    .lines()
    .find_map(|line| line.strip_prefix("Max address space"))
    .and_then(|rest| rest.split_whitespace().next()?.parse::<u64>().ok())?;
  Some((size_kb, limit_bytes / 1024))
}

// --- Helper functions (shared with latexml_oxide.rs) ---

/// The unpacked tree, registered for removal by the exits that skip its drop from its creation on (an extraction or
/// `source_date::of_archive` the watchdog ends must not leave it), and the main `.tex` in it.
fn unpack_archive(
  archive_path: &Path,
) -> Result<(TempDir, latexml_core::watchdog::RemoveOnExit, String), Box<dyn Error>> {
  // The previous job's held archive warnings, when it failed before its report, are not this paper's.
  latexml_core::common::error::clear_session_warnings();
  let tempdir = TempDir::new()?;
  let on_exit = latexml_core::watchdog::remove_on_exit(tempdir.path());
  let dest = tempdir.path();

  let path_str = archive_path.to_string_lossy();
  if path_str.ends_with(".zip") {
    let file = File::open(archive_path)?;
    let archive = zip::ZipArchive::new(file)?;
    latexml::util::unpack_zip(archive, dest)?;
  } else if path_str.ends_with(".tar.gz") || path_str.ends_with(".tgz") {
    let file = File::open(archive_path)?;
    let gz = flate2::read::GzDecoder::new(file);
    latexml::util::unpack_tar(tar::Archive::new(gz), dest)?;
  } else if path_str.ends_with(".tar") {
    let file = File::open(archive_path)?;
    latexml::util::unpack_tar(tar::Archive::new(file), dest)?;
  } else {
    return Err(format!("Unsupported archive format: {}", path_str).into());
  }

  let main_tex = find_main_tex(dest)?;
  Ok((tempdir, on_exit, main_tex))
}

/// Faithful port of Perl Pack.pm detect_source / arXiv::FileGuess. A sibling of `latexml::main_tex::find_main_tex`, not
/// a copy: it has no `ignore` directive and its own `invalid:` messages; the `00README` entries share its guard.
fn find_main_tex(dir: &Path) -> Result<String, Box<dyn Error>> {
  use std::sync::LazyLock;

  use regex::Regex;

  // Phase I.1: Check 00README.json (2025 arXiv format)
  if let Some(main_path) =
    parse_readme_json(dir).and_then(|name| latexml::main_tex::readme_entry(dir, &name))
  {
    return Ok(main_path.to_string_lossy().to_string());
  }

  // Phase I.1.2: Check 00README.XXX (legacy arXiv format)
  if let Some(content) = latexml::main_tex::readme_text(dir, "00README.XXX", true) {
    for line in content.lines() {
      let parts: Vec<&str> = line.split_whitespace().collect();
      if parts.len() >= 2
        && parts[1] == "toplevelfile"
        && let Some(main_path) = latexml::main_tex::readme_entry(dir, parts[0])
      {
        return Ok(main_path.to_string_lossy().to_string());
      }
    }
  }

  // Phase I.2: Heuristic detection (ported from arXiv::FileGuess via Pack.pm)
  // Perl Pack.pm L25 TEX_EXT = qr/\.(?:[tT](:?[eE][xX]|[xX][tT])|ltx|LTX)$/
  // → .tex, .txt, .ltx (case-insensitive).
  fn collect_tex_files(dir: &Path, files: &mut Vec<PathBuf>, fallback: bool) {
    if let Ok(entries) = fs::read_dir(dir) {
      for entry in entries.flatten() {
        let path = entry.path();
        // Real directories only, as Perl's walk does (Util/Pack/Dir.pm:45, File::Find without `follow`): a link to
        // a directory (an archive's `a -> .`) would cycle without end.
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
          collect_tex_files(&path, files, fallback);
        } else if path.is_dir() {
          continue;
        } else if !fallback {
          if path.extension().is_some_and(|e| {
            let e = e.to_ascii_lowercase();
            e == "tex" || e == "txt" || e == "ltx"
          }) {
            files.push(path);
          }
        } else {
          // Perl Pack/Dir.pm L47 fallback: `!/\./ || /\.[^.]{4,}$/`
          //   → files with no extension, or with extension ≥4 chars.
          // arxiv 0908.4110 ships a bare "birkhoffproofrev1" LaTeX source.
          let ext_opt = path.extension().and_then(|e| e.to_str());
          let keep = match ext_opt {
            None => true,
            Some(ext) => ext.len() >= 4,
          };
          if keep {
            files.push(path);
          }
        }
      }
    }
  }

  // Skip files whose magic bytes identify them as PDF (e.g. arXiv source
  // archives that contain a PDF mis-named with a `.tex` extension). Perl
  // Pack.pm doesn't probe for this, but treating a PDF as TeX produces
  // thousands of spurious parse errors, so emit the Perl-canonical
  // `Fatal:invalid:not_tex_source` (status 3) and bail.
  fn is_pdf_magic(path: &Path) -> bool {
    let mut buf = [0u8; 5];
    if let Ok(mut f) = File::open(path) {
      use std::io::Read;
      if f.read(&mut buf).is_ok_and(|n| n == 5) {
        return &buf == b"%PDF-";
      }
    }
    false
  }

  // (a link leading out of the source is no candidate, as `latexml::main_tex`'s collection rules)
  let inside = |file: &PathBuf| latexml_core::util::pathname::opens_inside(file, dir) == Some(true);
  let mut tex_files: Vec<PathBuf> = Vec::new();
  collect_tex_files(dir, &mut tex_files, false);
  tex_files.retain(inside);
  let candidates_before_pdf_filter = tex_files.len();
  tex_files.retain(|p| !is_pdf_magic(p));
  if tex_files.is_empty() && candidates_before_pdf_filter > 0 {
    return Err(
      "invalid:not_tex_source: PDF magic detected in source file (no TeX-format files in archive)"
        .into(),
    );
  }
  if tex_files.is_empty() {
    collect_tex_files(dir, &mut tex_files, true);
    tex_files.retain(|p| inside(p) && !is_pdf_magic(p));
  }
  if tex_files.is_empty() {
    return Err("invalid:no_tex_source: no .tex files found in archive".into());
  }

  // Regexes for content-based detection (Perl Pack.pm L116-166)
  static RE_AUTOIGNORE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"%auto-ignore").unwrap());
  static RE_TEXINFO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\input texinfo").unwrap());
  static RE_AUTOINCLUDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"%auto-include").unwrap());
  static RE_FORMAT_HINT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\r?%&(\S+)").unwrap());
  static RE_DOCCLASS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|\r)\s*\\document(?:style|class)").unwrap());
  static RE_MAYBE_TEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|\r)\s*\\(?:font|magnification|input|def|special|baselineskip|begin)").unwrap()
  });
  static RE_INPUT_INCLUDE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\(?:input|include)(?:\s+|\{)([^ \}]+)").unwrap());
  static RE_END_BYE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|\r)\s*\\(?:end|bye)(?:\s|$)").unwrap());
  static RE_END_BYE2: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\(?:end|bye)(?:\s|$)").unwrap());
  static RE_BEGIN_DOCUMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\begin\s*\{document\}").unwrap());
  static RE_MAC_TEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\input *(?:harv|lanl)mac|\\input\s+phyzzx").unwrap());
  static RE_METAFONT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"beginchar\(").unwrap());
  static RE_BIBTEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:^|\r)@(?:book|article|inbook|unpublished)\{").unwrap());
  static RE_UUENCODE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^begin \d{1,4}\s+\S+\r?$").unwrap());
  static RE_WITHDRAWN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"paper deliberately replaced by what little").unwrap());
  static RE_AMSTEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^amstex$").unwrap());
  // Perl Pack.pm L128: `s/\%[^\r]*//`. Strip a single `%`-comment, stopping at
  // the next `\r` (or string end). \r-aware so bare-\r-line-ended files (Mac
  // classic) — which Perl reads as one big <$fh> "line" — still expose any
  // `\documentclass` that follows a stripped comment. A naive
  // `raw_line.find('%').map(|p| &raw_line[..p])` truncates everything past
  // the first `%`, hiding post-comment `\documentclass` on \r-only files.
  // Witness: cond-mat0002096, 0708.2784 in 100k canvas.
  static RE_STRIP_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"%[^\r]*").unwrap());

  // Score each file: likelihood 0-3 (Perl: Main_TeX_likelihood)
  let mut likelihood: rustc_hash::FxHashMap<PathBuf, f32> = rustc_hash::FxHashMap::default();
  // Each entry is (vetoed_path, vetoer_path). A veto from a low-score
  // wrapper file (e.g. a 2-line `\input{main}` shim) MUST NOT remove a
  // high-score documentclass-bearing file from the candidate pool. The
  // vetoer's score is known only after the scoring loop completes, so
  // we record the vetoer and apply the veto post-loop with the score
  // comparison. Witness 2307.13586.
  let mut vetoed: Vec<(PathBuf, PathBuf)> = Vec::new();
  // A driver with a `\begin{document}` line vetoes whatever the scores, as Perl's every veto does (Pack.pm:180-182):
  // its `\input{preamble}` names the `\documentclass` file, which outscores it (1402.3465, 2503.12837, 1505.07539,
  // hep-th0609123). Kept in step with `latexml::main_tex::find_main_tex` (guard
  // `main_tex::tests::driver_vetoes_the_preamble_it_inputs`).
  let mut drivers: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
  // Phase D pre-screen: track sentinel reasons so the empty-candidates
  // branch can return a categorized `Fatal:invalid:<reason>` (per
  // SYNC_STATUS.md "Phase E asymptote: convert intractable papers to
  // Fatal:invalid:<reason> via Phase D pre-screen"). Witness:
  // 0903.3183.tex contains exactly `%auto-ignore` (12 bytes) — Perl
  // skips, Rust pre-fix returned a generic "No viable .tex files"
  // error indistinguishable from real failures.
  let mut had_auto_ignore = false;

  for tex_file in &tex_files {
    if !tex_file.exists() {
      continue;
    }
    let Ok(raw) = fs::read(tex_file) else {
      continue;
    };
    let content = String::from_utf8_lossy(&raw);
    let mut maybe_tex = false;
    let mut maybe_tex_priority = false;
    let mut maybe_tex_priority2 = false;
    let mut determined = false;

    for (lineno, raw_line) in content.lines().enumerate() {
      let lineno1 = lineno + 1;
      if lineno1 <= 10
        && (RE_AUTOIGNORE.is_match(raw_line)
          || RE_TEXINFO.is_match(raw_line)
          || RE_AUTOINCLUDE.is_match(raw_line))
      {
        likelihood.insert(tex_file.clone(), 0.0);
        if RE_AUTOIGNORE.is_match(raw_line) {
          had_auto_ignore = true;
        }
        determined = true;
        break;
      }
      if lineno1 <= 12
        && let Some(cap) = RE_FORMAT_HINT.captures(raw_line)
      {
        let fmt = &cap[1];
        if fmt == "latex209" || fmt == "biglatex" || fmt == "latex" || fmt == "LaTeX" {
          likelihood.insert(tex_file.clone(), 3.0);
        } else {
          likelihood.insert(tex_file.clone(), 1.0);
        }
        determined = true;
        break;
      }
      // Perl L128: strip ONE `%`-comment up to the next `\r`. `\r`-aware
      // so bare-`\r` line-ended files (read as one big "line" in Perl
      // because `$/=\n`) preserve subsequent `\r\documentclass` chunks.
      let stripped: Cow<str> = RE_STRIP_COMMENT.replacen(raw_line, 1, "");
      let line: &str = &stripped;

      if RE_DOCCLASS.is_match(line) {
        likelihood.insert(tex_file.clone(), 3.0);
        determined = true;
        break;
      }
      if RE_MAYBE_TEX.is_match(line) {
        maybe_tex = true;
      }
      if RE_BEGIN_DOCUMENT.is_match(line) {
        drivers.insert(tex_file.clone());
      }
      if let Some(cap) = RE_INPUT_INCLUDE.captures(line) {
        maybe_tex = true;
        let mut vetoed_name = cap[1].to_string();
        if RE_AMSTEX.is_match(&vetoed_name) {
          likelihood.insert(tex_file.clone(), 2.0);
          determined = true;
          break;
        }
        if !vetoed_name.contains('.') {
          vetoed_name = vetoed_name.trim_end().to_string() + ".tex";
        }
        let base_dir = tex_file.parent().unwrap_or(dir);
        // Tag veto with vetoer's path; we'll only honor the veto when
        // the vetoer's eventual score >= vetee's score. Prevents a tiny
        // wrapper file (`\input{main}`) from removing a documentclass-
        // bearing main.tex from the candidate set. Witness 2307.13586.
        vetoed.push((base_dir.join(&vetoed_name), tex_file.clone()));
      }
      if RE_END_BYE.is_match(line) {
        maybe_tex_priority = true;
      }
      if RE_END_BYE2.is_match(line) {
        maybe_tex_priority2 = true;
      }
      if RE_MAC_TEX.is_match(line) {
        likelihood.insert(tex_file.clone(), 1.0);
        determined = true;
        break;
      }
      if RE_METAFONT.is_match(line) {
        likelihood.insert(tex_file.clone(), 0.0);
        determined = true;
        break;
      }
      if RE_BIBTEX.is_match(raw_line) {
        likelihood.insert(tex_file.clone(), 0.0);
        determined = true;
        break;
      }
      if RE_UUENCODE.is_match(raw_line) {
        if maybe_tex_priority {
          likelihood.insert(tex_file.clone(), 2.0);
        } else if maybe_tex {
          likelihood.insert(tex_file.clone(), 1.0);
        } else {
          likelihood.insert(tex_file.clone(), 0.0);
        }
        determined = true;
        break;
      }
      if RE_WITHDRAWN.is_match(line) {
        likelihood.insert(tex_file.clone(), 0.0);
        determined = true;
        break;
      }
    }
    if !determined {
      let score = if maybe_tex_priority {
        2.0
      } else if maybe_tex_priority2 {
        1.5
      } else if maybe_tex {
        1.0
      } else {
        0.0
      };
      likelihood.insert(tex_file.clone(), score);
    }
  }

  // Apply each veto only if the vetoer's score >= vetee's score.
  // Honors the wrapper-vs-main-doc case (see `vetoed` declaration).
  for (vetee, vetoer) in &vetoed {
    let vetee_score = likelihood.get(vetee).copied().unwrap_or(0.0);
    let vetoer_score = likelihood.get(vetoer).copied().unwrap_or(0.0);
    if vetoer_score >= vetee_score || drivers.contains(vetoer) {
      likelihood.remove(vetee);
    }
  }

  // Filter to score > 0, sort by score descending
  let mut candidates: Vec<PathBuf> = likelihood
    .keys()
    .filter(|f| likelihood[*f] > 0.0)
    .cloned()
    .collect();
  candidates.sort_by(|a, b| likelihood[b].partial_cmp(&likelihood[a]).unwrap());
  if candidates.is_empty() {
    if had_auto_ignore {
      // Perl-faithful: an arxiv `%auto-ignore` source still gets opened
      // — the `%` line is a comment, the rest is empty, and Perl
      // happily reports "Conversion complete: No obvious problems" with
      // an empty XML body. Witness: 2307.10758 (a 12-byte `%auto-ignore`
      // .tex). We were emitting `Fatal:invalid:auto-ignore` here, but
      // that turned 90 wp4 corpus entries into hard failures vs Perl's
      // OK. Fall through to pick the auto-ignore file and let the
      // normal pipeline produce an empty document.
      //
      // File-pick: prefer the dirname-matching file (arxiv convention is
      // `<id>/<id>.tex`); else the first listed file.
      let dir_name = dir.file_name().and_then(|s| s.to_str()).unwrap_or_default();
      let auto_ignore_main = tex_files
        .iter()
        .find(|p| {
          p.file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|stem| stem == dir_name)
        })
        .cloned()
        .or_else(|| tex_files.first().cloned());
      if let Some(p) = auto_ignore_main {
        return Ok(p.to_string_lossy().to_string());
      }
    }
    return Err("invalid:no_viable_tex: .tex file(s) present but none is convertible LaTeX (PostScript/binary/encrypted source)".into());
  }

  // Keep only max-scoring candidates
  let max_score = likelihood[&candidates[0]];
  candidates.retain(|f| (likelihood[f] - max_score).abs() < f32::EPSILON);

  // Heuristic 1: prefer shallowest path
  if candidates.len() > 1 {
    let min_depth = candidates
      .iter()
      .map(|f| f.strip_prefix(dir).unwrap_or(f).components().count())
      .min()
      .unwrap_or(0);
    candidates.retain(|f| f.strip_prefix(dir).unwrap_or(f).components().count() == min_depth);
  }

  // NOTE: Perl Pack.pm L196-218 only applies these heuristics in this
  // exact order: shallowest-path → PDF-like \includegraphics → .bbl →
  // common-name (`main`/`ms`/`paper`.tex) → lexicographic. A previous
  // "Heuristic 1.5" filtered candidates by filename keywords (template,
  // elsdoc, readme) — but Perl doesn't have that filter, and the Perl-
  // equivalent lexicographic tiebreaker handles the class-self-docs
  // case correctly (e.g. 2107.07756: `quantum-template.tex` <
  // `quantumarticle.tex` so the user's paper wins by lex order).
  // Reverting to strict Perl-parity per feedback_prefer_root_cause
  // guidance: prefer matching upstream heuristics over a hand-curated
  // SURPASS-PERL filter that diverges from arXiv::FileGuess.

  // Heuristic 2: prefer files with a matching .bbl file
  // (.bbl is the strongest "this is the main file" signal — present
  // only when the user has compiled the doc through bibtex/biber.)
  // Was H3, swapped before .includegraphics: 2011.11637 ships
  // arxiv_paper.tex (with arxiv_paper.bbl) AND cvpr.tex (CVPR template
  // with .includegraphics + .pdf refs). The .pdf-includegraphics
  // heuristic was eliminating arxiv_paper.tex and leaving the template
  // cvpr.tex — which doesn't define `\eg` etc., causing R=many.
  if candidates.len() > 1 {
    let bbl_candidates: Vec<PathBuf> = candidates
      .iter()
      // (a `.bbl` that opens outside the tree is none: its existence there never picks the main file)
      .filter(|f| inside(&f.with_extension("bbl")))
      .cloned()
      .collect();
    if !bbl_candidates.is_empty() {
      candidates = bbl_candidates;
    }
  }

  // Heuristic 3: prefer files with PDF-like \includegraphics
  // Perl Pack.pm L222-244 heuristic_check_for_pdftex: requires the
  // strict form `\includegraphics[^%]*\.(pdf|png|gif|jpg)\s?\}` on a
  // non-commented line, OR `\pdfoutput=1` in the first 5 such lines.
  // The previous substring-based check (`contains("\\includegraphics")
  // && contains(".pdf")`) was too lax: elsdoc.tex (1907.06674) has both
  // tokens — `\includegraphics` examples in code samples, `.pdf` in
  // unrelated discussion text — without any actual `\includegraphics
  // {file.pdf}` invocation. Strict regex eliminates the false positive
  // and aligns with arXiv::FileGuess.
  static RE_INCLUDEGRAPHICS_PDF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?im)^[^%\n\r]*\\includegraphics[^%\n\r]*\.(?:pdf|png|gif|jpg)\s?\}").unwrap()
  });
  static RE_PDFOUTPUT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[^%\n\r]*\\pdfoutput(?:\s+)?=(?:\s+)?1").unwrap());
  if candidates.len() > 1 {
    let pdf_candidates: Vec<PathBuf> = candidates
      .iter()
      .filter(|f| {
        fs::read(f).ok().is_some_and(|raw| {
          let c = String::from_utf8_lossy(&raw);
          if RE_INCLUDEGRAPHICS_PDF.is_match(&c) {
            return true;
          }
          // Perl: $pdfoutput_checks >= 0 limits to first 5 matching candidate
          // lines (any line matching `\pdfoutput=1`). Approximate by scanning
          // the whole file — the regex requires non-commented context already.
          RE_PDFOUTPUT.is_match(&c)
        })
      })
      .cloned()
      .collect();
    if !pdf_candidates.is_empty() {
      candidates = pdf_candidates;
    }
  }

  // Heuristic 4: prefer common main file names
  if candidates.len() > 1 {
    let common: Vec<PathBuf> = candidates
      .iter()
      .filter(|f| {
        f.file_name().is_some_and(|n| {
          let n = n.to_str().unwrap_or("");
          n == "main.tex" || n == "ms.tex" || n == "paper.tex"
        })
      })
      .cloned()
      .collect();
    if !common.is_empty() {
      candidates = common;
    }
  }

  // Final tiebreaker: lexicographic order
  candidates.sort();
  Ok(candidates[0].to_string_lossy().to_string())
}

/// Parse 00README.json for toplevel source filename.
fn parse_readme_json(dir: &Path) -> Option<String> {
  let content = latexml::main_tex::readme_text(dir, "00README.json", true)?;
  let sources_start = content.find("\"sources\"")?;
  let rest = &content[sources_start..];
  let arr_start = rest.find('[')?;
  let arr_end = rest.find(']')?;
  let arr = &rest[arr_start + 1..arr_end];
  for obj_str in arr.split('}') {
    if !obj_str.contains("\"toplevel\"") {
      continue;
    }
    if let Some(fn_pos) = obj_str.find("\"filename\"") {
      let after_key = &obj_str[fn_pos + 10..];
      let after_key = after_key.trim_start();
      let after_key = after_key.strip_prefix(':')?;
      let after_key = after_key.trim_start();
      let after_key = after_key.strip_prefix('"')?;
      let mut result = String::new();
      for ch in after_key.chars() {
        match ch {
          '"' => break,
          '\\' => continue,
          c => result.push(c),
        }
      }
      if !result.is_empty() {
        return Some(result);
      }
    }
  }
  None
}

/// A process-unique temp path for a packed result archive. Combines the PID
/// (distinguishes concurrent worker *processes* on a shared `/tmp`) with a
/// monotonic per-process counter (distinguishes pool *threads* and successive
/// papers within one process), so no two in-flight conversions ever target the
/// same file. Replaces the former PID-only name that pooled threads raced on.
fn unique_output_path() -> PathBuf {
  static OUTPUT_SEQ: AtomicU64 = AtomicU64::new(0);
  let seq = OUTPUT_SEQ.fetch_add(1, Ordering::Relaxed);
  std::env::temp_dir().join(format!("cortex_output_{}_{}.zip", process::id(), seq))
}

/// Extract a human-readable message from a caught-panic payload — the usual
/// `&str` / `String` cases, else a generic label.
fn panic_message(panic: &(dyn std::any::Any + Send)) -> String {
  if let Some(s) = panic.downcast_ref::<&str>() {
    (*s).to_string()
  } else if let Some(s) = panic.downcast_ref::<String>() {
    s.clone()
  } else {
    "<non-string panic payload>".to_string()
  }
}

/// Build a minimal, **attributable** failure archive at a unique temp path and
/// return that path. Carries exactly what the dispatcher needs to record a hard
/// failure for a paper whose conversion `Err`'d or panicked: a `status` member
/// (`Status:conversion:3`), a `cortex.log` with one `Fatal:<category>:<what> …`
/// line (so the dispatcher's log parse + telemetry count it as a fatal, never a
/// silent "0 errors"), and a minimal `telemetry.json`. Mirrors the member shape
/// of [`write_exit_placeholder_zip`] so the same parser handles both. For an
/// unprocessable input (no convertible TeX source) the caller passes
/// `category = "invalid"` with a specific `what` (e.g. `no_tex_source`), mirroring
/// Perl's `Fatal('invalid', …)` — the dispatcher maps a fatal/`invalid`-category
/// message to the **Invalid** status (own report row, discounted from the total).
fn write_failure_zip(
  arxiv_id: &str,
  category: &str,
  what: &str,
  message: &str,
) -> Result<PathBuf, Box<dyn Error>> {
  let output_path = unique_output_path();
  // Single-line + length-bounded so a giant or newline-laden panic payload can
  // neither bloat the archive nor smuggle a fake `Status:`/`Fatal:` line into
  // the log parser.
  let sanitized: String = message
    .replace(['\n', '\r'], " ")
    .chars()
    .take(2000)
    .collect();
  let log = format!(
    "Fatal:{category}:{what} latexml-oxide failed to convert {arxiv_id}: {sanitized}\n\
     Status:conversion:3\n"
  );
  // `serde_json` so a hostile filename can't break the JSON (robustness).
  let telemetry = serde_json::json!({
    "paper_id": arxiv_id,
    "category": "conversion_fatal",
    "exit_code": 3,
  });

  write_failure_archive(File::create(&output_path)?, &log, &telemetry)?;
  Ok(output_path)
}

/// Write a failure archive's members to `writer`: `status` (`Status:conversion:3`), the
/// `cortex.log` the dispatcher parses, and `telemetry.json`. Shared by the worker's own failure
/// results and the harness's exit reports (`exit_report`), so the dispatcher parses both alike.
fn write_failure_archive<W: Write + std::io::Seek>(
  writer: W,
  log: &str,
  telemetry: &serde_json::Value,
) -> std::io::Result<()> {
  let mut zip = zip::ZipWriter::new(writer);
  let options =
    zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
  zip.start_file("status", options)?;
  zip.write_all(b"Status:conversion:3")?;
  zip.start_file("cortex.log", options)?;
  zip.write_all(log.as_bytes())?;
  zip.start_file("telemetry.json", options)?;
  zip.write_all(telemetry.to_string().as_bytes())?;
  zip.finish()?;
  Ok(())
}

/// A failure zip with its `remove_on_exit` registration, as `convert_archive` returns its output.
fn failure_zip_on_exit(path: PathBuf) -> (PathBuf, latexml_core::watchdog::RemoveOnExit) {
  let on_exit = latexml_core::watchdog::remove_on_exit(&path);
  (path, on_exit)
}

/// Minimal "the watchdog ended this run" placeholder zip. Written only from the
/// watchdog's pre-exit hook (`set_pre_exit_hook` in `latexml_core::
/// watchdog`), so the happy-path overhead is zero. Contains just
/// two members: `status` (`Status:conversion:3`) and `cortex.log`
/// (a single `Fatal:timeout:wallclock …` line for the wall-clock exit, `exit_code`
/// [`EXIT_TIMEOUT`](latexml_core::watchdog::EXIT_TIMEOUT), or `Fatal:oom:rss …` for the
/// resident-memory one). The parent harness
/// can stat the output file and parse `status` exactly as for any
/// other failed conversion, instead of seeing a missing file plus
/// an `Aborted (core dumped)` shell message.
fn write_exit_placeholder_zip(
  output_path: &str,
  input_path: &str,
  timeout_secs: u64,
  exit_code: i32,
) -> Result<(), Box<dyn Error>> {
  let file = File::create(output_path)?;
  let mut zip = zip::ZipWriter::new(file);
  let options =
    zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
  zip.start_file("status", options)?;
  zip.write_all(b"Status:conversion:3")?;
  zip.start_file("cortex.log", options)?;
  let log = if exit_code == latexml_core::watchdog::EXIT_TIMEOUT
    && let Some((what, bound)) = latexml_core::watchdog::setup_past_bound()
  {
    format!(
      "Fatal:timeout:wallclock latexml-oxide: the {what} ran past its own bound of {}s (kept off the \
       {timeout_secs}s timeout) converting {input_path}; the watchdog exited with code 124. No output \
       produced.\n\
       Status:conversion:3\n",
      bound.as_secs()
    )
  } else if exit_code == latexml_core::watchdog::EXIT_TIMEOUT {
    format!(
      "Fatal:timeout:wallclock latexml-oxide hit the {timeout_secs}s \
       main-level wall-clock timeout converting {input_path}; the worker \
       thread was presumed wedged in a tight native loop and the watchdog \
       exited with code 124. No output produced.\n\
       Status:conversion:3\n"
    )
  } else {
    format!(
      "Fatal:oom:rss latexml-oxide: resident memory exceeded the ceiling converting \
       {input_path}; the watchdog exited with code {exit_code}. No output \
       produced.\n\
       Status:conversion:3\n"
    )
  };
  zip.write_all(log.as_bytes())?;
  zip.finish()?;
  Ok(())
}

// `pack_output_zip_with_resources` + `add_dir_to_zip` moved into
// `latexml_post::pack::pack_archive` (2026-05-18) — single source of
// truth shared with `latexml_oxide --post`. Perl analog: `LaTeXML::Post::Pack`.

// --- Main ---

/// Custom allocation-failure hook: detects the runaway-macro-expansion
/// pathology at the moment it manifests (an allocation returning null, handed here by [`HookedAlloc`])
/// and emits a `Fatal:` line matching the project's logging convention so
/// aggregation tooling (`grep Fatal:`, `tools/parity_stats.sh`,
/// `tools/benchmark_canvas.sh`, telemetry's `fatal_errors` field) records
/// it. Exits with code 137 → canvas categorises as `oom_or_kill` rather
/// than `abort`.
///
/// Witness pathology: paper 2305.16331 + `\u\i` under `mathtext + T2A`
/// drives `gullet::pushback` into runaway growth via repeated unread of
/// growing-each-cycle invoked-Tokens; the next `Vec::reserve` doubles
/// capacity past the 4 GiB / 8 GB ulimit boundary and fails.
///
/// No overhead on the normal digestion path — fires only when the
/// allocator returns null. The memory is spent, so the hook allocates nothing and takes no lock:
/// its line is formatted on the stack and written straight to the descriptor, and it prints no
/// backtrace (capturing one allocates under the standard library's backtrace lock). A re-entry —
/// the sweep of the run's trees failing to allocate — ends the process at once
/// (`watchdog::enter_alloc_failure_hook`, which records the fleet's re-entry deadlock).
fn custom_alloc_error_hook(layout: Layout) -> ! {
  latexml_core::watchdog::enter_alloc_failure_hook();
  // A harness child tells the harness why it is exiting (allocation-free).
  exit_report::record_cause(b"alloc", Some(layout.size() as u64));
  // Single Fatal: line on its own — matches `log_fatal` output shape
  // (`Fatal:<Target>:<Category> <message>`) so aggregation grep keys
  // on it cleanly. `oom`/`alloc_failed` are not enum variants of
  // `ErrorTarget`/`ErrorCategory` because we can't construct those
  // here without an `arena`/allocator round-trip; using the same shape
  // string is enough for the harness.
  // Attribute by alignment: the gullet pushback is a Vec<Token> (4-byte
  // items); align 8 = a Vec of boxes/pointers, align 1 = a string buffer —
  // blaming pushback unconditionally misled the sweep-16 OOM triage
  // (quiver/eledform).
  let site = if layout.align() == 4 {
    "likely runaway macro expansion (gullet pushback Vec<Token> growth)"
  } else {
    "allocation site unknown for this alignment — break on `latexml_core::watchdog::alloc_failed` \
     in a debugger to find it"
  };
  latexml_core::watchdog::write_stderr_unlocked(format_args!(
    "Fatal:oom:alloc_failed allocation of {} bytes (align {}) failed; {}. \
     Witness: paper 2305.16331 + `\\u\\i` under `mathtext + T2A`. \
     Exiting with code 137.\n",
    layout.size(),
    layout.align(),
    site
  ));
  latexml_core::watchdog::try_remove_registered_paths();
  latexml_core::watchdog::exit_now(137);
}

fn main() -> Result<(), Box<dyn Error>> {
  // The worker converts untrusted arXiv sources: a `<pkg>.sty.rhai` shipped in one never loads, in any build
  // (SAFETY.md, "Runtime bindings"). Every child it spawns re-executes this `main`, so the switch holds there too.
  latexml::converter::forbid_runtime_bindings();
  latexml_core::watchdog::set_alloc_failure_hook(custom_alloc_error_hook);
  // Capture panic location + full backtrace for every panic (the conversion
  // catch_unwind only sees the bare payload otherwise). Process-wide, so it also
  // covers the harness supervisor.
  install_panic_hook();

  // R35.A: install a default gullet pushback limit so runaway
  // macro expansion (witnessed on plain-TeX `\displaylines{ …
  // \picture(800,250) … }` chains, 7 sandbox papers from
  // 1999-2006) trips a clean `Fatal:timeout:PushbackLimit`
  // instead of the small-alloc OOM cascade that the
  // post-cap watchdog would catch only after the worker has
  // burned ~1.6 GB in `Vec<Token>` accumulation. Override or
  // remove via LaTeXML.sty's `pushbacklimit=N` keyval per
  // `latexml_package::package::latexml_sty.rs`.
  //
  // 5 million tokens × ~24 B = ~120 MB at trip — well below
  // the 6 GB ulimit headroom and large enough that real
  // documents never reach it (witness wp5: median pushback
  // peaks well under 100k tokens).
  // NOTE: the limit is set INSIDE the worker closure below — the gullet is
  // thread-local, so setting it here (main thread) before the spawn was a
  // NO-OP for the actual conversion thread (found during the sweep-16 OOM
  // triage; the keyval path worked only because it runs mid-conversion on
  // the right thread).

  // Run all work on a worker thread with a 256 MB stack so deeply
  // nested math trees (XMApp(op, [XMApp(...)]) chains in grammar-
  // ambiguous papers — sandbox 0711.4787 et al, #17) don't overflow
  // the OS-default 8 MB main-thread stack during finalize/post-
  // processing. Validated: 0711.4787 converts cleanly under
  // `ulimit -s unlimited` (959 maths, Status:conversion:1).
  let joined = std::thread::Builder::new()
    .stack_size(256 * 1024 * 1024)
    .spawn(|| {
      if std::env::var_os("LATEXML_NO_DEFAULT_PUSHBACK_LIMIT").is_none() {
        latexml_core::gullet::set_pushback_limit(Some(5_000_000));
      }
      real_main().map_err(|e| e.to_string())
    })
    .expect("spawn worker thread")
    .join();
  // A run the watchdog (or an allocation failure) is ending returns no result or panic of its own: its exit code wins.
  latexml_core::watchdog::park_if_exiting();
  joined
    .expect("worker thread panicked")
    .map_err(|s| s.into())
}

/// The cooperative memory fuse (bytes; `0` = off) of a worker whose `--max-rss-mb` is `max_rss_mb`: the watchdog's
/// ceiling itself, so the fuse's graceful Fatal precedes the watchdog's exit only by its denser polling. One value for
/// the harness's `LATEXML_RSS_CAP_BYTES` and the worker's own conversions ([`ConversionProfile::arm_memory_fuse`]).
fn rss_fuse_bytes(max_rss_mb: u64) -> u64 { max_rss_mb.saturating_mul(1024 * 1024) }

/// A harness child's `--max-rss-mb` and `--allocation-limit-mb` (MiB), from the harness's command line.
fn child_memory_limits(cli: &Cli) -> (u64, u64) {
  // Soft RSS guard ~256 MiB under the hard cap (or the user's value if no hard
  // cap), so the in-process watchdog fires an attributable Fatal before ENOMEM.
  let child_max_rss_mb = if cli.child_mem_limit_mb > 0 {
    cli.child_mem_limit_mb.saturating_sub(256)
  } else {
    cli.max_rss_mb
  };

  // Memory-based recycle threshold: 25% of the per-child ceiling (validated default). After a
  // clean conversion, a worker whose RSS has passed this exits and is re-forked fresh, reclaiming
  // the engine's never-reset interner/arena by process replacement (the common case of light
  // papers never trips it). A fresh worker keeps the full ceiling for any single (even aberrant)
  // paper, then retires once it has consumed a quarter of it. `--allocation-limit-mb` overrides;
  // 0 disables.
  //
  // Why 25% (=1408 MiB at the default 5632 MiB ceiling; measured at the then 8 GiB one, =2048 MiB) and not
  // 50%: a full-corpus 10k sweep at the
  // CPU-optimal 72 workers (see docs/performance/CORTEX_WORKER_HARNESS.md) peaks ~125 GB aggregate RSS at 25%
  // vs ~188 GB at 50% on a 247 GiB box — and the 50% peak drops MemAvailable below the
  // mem-pressure governor's floor, triggering ~25 worker sheds whose re-leased tasks can exhaust
  // their retry budget and surface as `cortex:never_completed_with_retries` Fatals. 25% recycles
  // ~2× more often (cheap: fork + dump-load) but stays clear of the floor → 0 sheds, and is
  // *faster* in the fleet because it avoids the shed/pressure stall. (Measured 2026-06-18.)
  let child_alloc_limit_mb = if cli.allocation_limit_mb > 0 {
    cli.allocation_limit_mb
  } else if cli.child_mem_limit_mb > 0 {
    cli.child_mem_limit_mb / 4
  } else {
    cli.max_rss_mb / 4
  };

  (child_max_rss_mb, child_alloc_limit_mb)
}

/// Run the process-supervising harness (`--harness`): keep a fleet of
/// single-conversion (`--pool-size 1`) worker child processes alive, each
/// capped at `--child-mem-limit-mb` of address space via `setrlimit(RLIMIT_AS)`
/// (applied by `pericortex::harness` in the forked child before `exec`), and
/// respawn any that die — until SIGTERM/SIGINT tears the fleet down cleanly.
///
/// Children are this same binary re-invoked with the dispatcher/profile flags
/// forwarded, `--pool-size 1`, and **without** `--harness` (so no fork bomb).
/// Each child's polled `--max-rss-mb` soft guard is set ~256 MiB under the hard
/// `RLIMIT_AS` cap so the watchdog emits an attributable `Status:conversion:3`
/// just before the hard `ENOMEM` kill.
///
/// A child that dies mid-conversion — the watchdog's timeout or RSS exit, an allocation failure
/// under `RLIMIT_AS`, a governor shed, a fatal signal — has its task's result returned by the
/// harness's exit reporter, a `Status:conversion:3` archive naming the cause (`exit_report`).
fn run_harness(cli: &Cli) -> Result<(), Box<dyn Error>> {
  use pericortex::harness::{HarnessConfig, default_worker_count, supervise, total_ram_bytes};

  const MIB: u64 = 1024 * 1024;

  let mem_limit_bytes =
    (cli.child_mem_limit_mb > 0).then(|| cli.child_mem_limit_mb.saturating_mul(MIB));

  // Worker count: CPU-derived by default — a deliberate over-commit. Most jobs
  // use a small fraction of the per-child cap (observed: median a few hundred
  // MB), so sizing the fleet to the worst-case cap would idle most of the box.
  // The fleet memory-pressure governor below is what makes the over-commit safe
  // against the rare cluster of concurrently-heavy jobs. An explicit `--workers`
  // overrides.
  let workers = cli.workers.unwrap_or_else(default_worker_count);

  // Memory-pressure governor floor. Omitted → auto = max(one per-child cap, 10%
  // of RAM): enough free headroom for one heavy job to keep growing before the
  // governor steps in. `--mem-pressure-floor-mb 0` disables it (rely on the
  // per-child cap + any outer cgroup); an explicit value sets the MiB floor.
  let mem_pressure_floor_bytes = match cli.mem_pressure_floor_mb {
    Some(0) => None,
    Some(mb) => Some(mb.saturating_mul(MIB)),
    None => total_ram_bytes().map(|total| mem_limit_bytes.unwrap_or(0).max(total / 10)),
  };

  let (child_max_rss_mb, child_alloc_limit_mb) = child_memory_limits(cli);

  let exe = std::env::current_exe()?;
  let governor = match mem_pressure_floor_bytes {
    Some(b) => format!("shed below {} MiB MemAvailable", b / MIB),
    None => "off".to_string(),
  };
  eprintln!(
    "Starting CorTeX harness: {workers} single-conversion worker process(es), \
     service '{}', RLIMIT_AS {} MiB/child (soft RSS guard {} MiB, recycle @ {} MiB RSS), \
     mem-governor: {governor}",
    cli.service, cli.child_mem_limit_mb, child_max_rss_mb, child_alloc_limit_mb
  );

  // Owned clones for the build closure: `supervise` calls it once per spawn
  // (including every respawn), so it must outlive `cli`'s borrow and be `Fn`.
  let source_address = cli.source_address.clone();
  let sink_address = cli.sink_address.clone();
  let service = cli.service.clone();
  let profile = cli.profile.clone();
  let timeout = cli.timeout;
  let message_size = cli.message_size;
  let limit = cli.limit;
  let preload = cli.preload.clone();
  let search_paths = cli.search_paths.clone();
  let (no_pmml, no_mathtex, verbose, quiet) = (cli.no_pmml, cli.no_mathtex, cli.verbose, cli.quiet);

  // Unresponsive-worker watchdog: SIGKILL + respawn any live worker whose CPU
  // time freezes for longer than this. Set to 2× the per-paper wall-clock
  // timeout (floor 300s) so it sits safely above a legitimately slow paper
  // (whose own `Watchdog` aborts the process at `cli.timeout`); it only fires
  // when that in-process watchdog itself failed to fire — a genuine wedge
  // (deadlock, uninterruptible D-state I/O, a dead watchdog thread) that
  // death-driven SIGCHLD supervision cannot see because the process is alive.
  let unresponsive_timeout = Some(std::time::Duration::from_secs(
    cli.timeout.saturating_mul(2).max(300),
  ));

  let config = HarnessConfig {
    workers,
    mem_limit_bytes,
    mem_pressure_floor_bytes,
    unresponsive_timeout,
    ..Default::default()
  };

  // Exit reports: each child claims its in-flight task in this directory, and the reporter thread
  // returns a `Status:conversion:3` result, with the cause, for the task of every child that dies
  // mid-conversion (`exit_report`). Without the directory the fleet runs as before, its dead
  // children's tasks left to the dispatcher's lease reaper, and its children in the inherited TMPDIR.
  let tmp = std::env::temp_dir();
  exit_report::remove_stale_dirs(&tmp);
  let exit_report_dir = match exit_report::HarnessDir::create(&tmp) {
    Ok(dir) => Some(dir),
    Err(e) => {
      eprintln!(
        "exit report: could not create a directory in {} ({e}); dead workers' tasks are left to \
         the lease reaper, and the workers keep the inherited TMPDIR (no per-slot cleanup)",
        tmp.display()
      );
      None
    },
  };
  let supervision_over = std::sync::Arc::new(AtomicBool::new(false));
  let reporter = exit_report_dir.as_ref().and_then(|dir| {
    let reporter = exit_report::Reporter::new(
      dir.path().to_path_buf(),
      cli.service.clone(),
      cli.sink_address.clone(),
      mem_pressure_floor_bytes.is_some(),
    );
    let over = std::sync::Arc::clone(&supervision_over);
    let spawned = std::thread::Builder::new()
      .name("exit-reporter".to_string())
      .spawn(move || {
        reporter.run(|| pericortex::harness::stop_requested() || over.load(Ordering::Acquire))
      });
    match spawned {
      Ok(handle) => Some(handle),
      Err(e) => {
        eprintln!(
          "exit report: could not start the reporter thread ({e}); dead workers' tasks are left \
           to the lease reaper"
        );
        None
      },
    }
  });
  // Children claim their tasks only where a reporter reads the claims.
  let child_exit_report_dir = reporter
    .as_ref()
    .and(exit_report_dir.as_ref())
    .map(|dir| dir.path().to_path_buf());

  // Each child's TMPDIR is its slot's, emptied before every spawn (`fresh_slot_tmpdir`). The temp dir's caches
  // (`latexml-oxide-dumps-*`, the embedded dump decompressed when no dump is on disk; the Lua prelude) then
  // live per child: one gunzip and write each, which the fleet, with its dumps on disk, does not pay.
  let slot_tmp_parent = exit_report_dir.as_ref().map(|dir| dir.path().to_path_buf());

  let supervised = supervise(&config, move |index| {
    let mut cmd = process::Command::new(&exe);
    if let Some(parent) = &slot_tmp_parent {
      match exit_report::fresh_slot_tmpdir(parent, index) {
        // ImageMagick reads MAGICK_TEMPORARY_PATH and MAGICK_TMPDIR before TMPDIR (MagickCore/resource.c).
        Ok(tmp) => {
          cmd
            .env("TMPDIR", &tmp)
            .env("MAGICK_TEMPORARY_PATH", &tmp)
            .env("MAGICK_TMPDIR", &tmp);
        },
        Err(e) => eprintln!(
          "worker #{index}: could not prepare its TMPDIR in {} ({e}); it uses the harness's",
          parent.display()
        ),
      }
    }
    // jemalloc tuning for children (read at allocator init, so it must be set by
    // us before exec — too late from inside the child). Enable the background
    // purge thread and a short dirty-page decay so a worker returns freed memory
    // to the OS promptly between papers, keeping per-process RSS tracking the
    // current paper. Harmless for a mimalloc-built binary (ignores these). Both
    // the jemalloc-prefixed and unprefixed names are set for build-config safety.
    cmd
      .env(
        "_RJEM_MALLOC_CONF",
        "background_thread:true,dirty_decay_ms:500,muzzy_decay_ms:0",
      )
      .env(
        "MALLOC_CONF",
        "background_thread:true,dirty_decay_ms:500,muzzy_decay_ms:0",
      );
    // Two glibc malloc arenas, not one per thread (glibc reads MALLOC_ARENA_MAX at its first allocation, so it
    // too is set before exec). Every thread that allocates through C (libxml2, libxslt, the graphics phase's up to
    // 22 workers) gets its own arena, 64-128 MiB of address space each, 1.8-2.7 GB at a graphics peak; on top of
    // mimalloc 2.3.2's 1 GiB arena reservations (#970) that filled the 5632 MiB `RLIMIT_AS` at 0.3-0.6 GB resident,
    // a 1-byte Rust allocation then failing (`Fatal:oom:alloc_failed`) or libxslt's (`XSLT transformation failed:
    // Unknown error applying stylesheet`). Witnesses 2605.27150, 2606.00183, 2606.22978, 2606.21380 (oom),
    // 2605.04561, 2605.22454, 2606.19625 (XSLT), sandbox runs 409/410: VmPeak 2605.27150 4.84 -> 2.81 GB, and
    // 2605.22454 converts under a 4096 MiB cap with it and fails without. Rust allocates through mimalloc, so
    // only C-side allocations share the two arenas. mimalloc's own reservations go 128 MiB at a time instead of 1 GiB
    // (`arena_reserve`, read from the environment at its init): 2605.27150's VmPeak 2.81 -> 2.16 GB with both. Neither
    // costs wall time (2605.22454, 26 figures: 3.44/3.28 s without, 3.44/3.29 s with). Setting them from inside the
    // binaries, for CLI users under an address-space limit too, is row R ALLOCOPTS (after 0.8.0, portable).
    cmd
      .env("MALLOC_ARENA_MAX", "2")
      .env("MIMALLOC_ARENA_RESERVE", "128MiB");
    // Align the engine's in-process RSS fuse (`stomach::check_timeout`, default
    // 4.5 GB) with this fleet's actual per-child ceiling. That default is a
    // one-conversion-per-process leftover: in a long-lived worker the working set
    // creeps across papers and trips the 4.5 GB fuse on otherwise-fine papers,
    // producing a false `Fatal:Timeout:MemoryBudget RSS … > cap` cascade (observed
    // 2026-06-17). Raise it to the polled `--max-rss-mb` watchdog value so the
    // cooperative fuse fires only for a genuine single-paper runaway (just before
    // the watchdog), and the fleet governor handles aggregate pressure. The child's
    // conversions set the same value from the `--max-rss-mb` forwarded below
    // (`ConversionProfile::arm_memory_fuse`); this covers any thread that does not.
    if child_max_rss_mb > 0 {
      cmd.env(
        "LATEXML_RSS_CAP_BYTES",
        rss_fuse_bytes(child_max_rss_mb).to_string(),
      );
    }
    cmd
      .arg("--pool-size")
      .arg("1")
      .arg("--source-address")
      .arg(&source_address)
      .arg("--sink-address")
      .arg(&sink_address)
      .arg("--service")
      .arg(&service)
      .arg("--profile")
      .arg(&profile)
      .arg("--timeout")
      .arg(timeout.to_string())
      .arg("--max-rss-mb")
      .arg(child_max_rss_mb.to_string())
      .arg("--allocation-limit-mb")
      .arg(child_alloc_limit_mb.to_string())
      .arg("--message-size")
      .arg(message_size.to_string())
      // Stable per-slot identity: the harness reuses `index` for a given slot across respawns, so
      // this child reports the SAME `worker_metadata` name as its predecessors in the slot (one row
      // per slot, returning-worker continuity) instead of a fresh PID each time. Safe because the
      // harness keeps exactly one live process per slot (no `router_handover` collision).
      .arg("--worker-slot")
      .arg(index.to_string());
    if let Some(dir) = &child_exit_report_dir {
      cmd.arg("--exit-report-dir").arg(dir);
    }
    // Forwarding `--limit` recycles each child after N tasks (the harness
    // respawns it), bounding any slow per-process memory creep.
    if let Some(l) = limit {
      cmd.arg("--limit").arg(l.to_string());
    }
    for p in &preload {
      cmd.arg("--preload").arg(p);
    }
    for p in &search_paths {
      cmd.arg("--path").arg(p);
    }
    if no_pmml {
      cmd.arg("--no-pmml");
    }
    if no_mathtex {
      cmd.arg("--no-mathtex");
    }
    if verbose {
      cmd.arg("--verbose");
    }
    if quiet {
      cmd.arg("--quiet");
    }
    cmd
  });
  // `supervise` returns once every child is reaped after the shutdown signal.
  supervision_over.store(true, Ordering::Release);
  if let Some(handle) = reporter {
    let _ = handle.join();
  }
  if let Some(dir) = exit_report_dir {
    dir.remove();
  }
  supervised
}

fn real_main() -> Result<(), Box<dyn Error>> {
  let cli = Cli::parse();

  // Spawn kpathsea pre-init in a background thread (overlaps the
  // ~30-40 ms `kpathsea_init_db` cost with arg parse + dump load).
  // See `latexml_core::util::pathname::prewarm_kpathsea`. Skipped in harness
  // mode — the supervisor never converts, so it would only waste a thread; each
  // spawned child prewarms its own.
  //
  // Latency pre-warm only: the correctness invariant (warm before first lookup)
  // is enforced by the shared `Converter::initialize_session`, so this is a
  // best-effort overlap, not the guarantee.
  //
  // Construct the handle on THIS thread first: construction `putenv`s, and a
  // `putenv` on the prewarm thread racing a `getenv` here corrupts `environ`
  // (`latexml_core::util::pathname::init_kpathsea`; sweep #35 pstool GPF).
  latexml_core::util::pathname::init_kpathsea();
  let _kpse_warmup_handle = if std::env::var("LATEXML_NO_KPATHSEA_PREWARM").is_err() && !cli.harness
  {
    // Degrade instead of panicking if the OS refuses the thread (EAGAIN under
    // fleet thread exhaustion): the prewarm is best-effort, kpathsea resolves
    // lazily without it.
    latexml_core::util::thread::try_spawn_or_degrade(
      "kpathsea-prewarm",
      latexml_core::util::pathname::prewarm_kpathsea,
    )
  } else {
    None
  };

  let verbosity = if cli.quiet {
    -1
  } else if cli.verbose {
    1
  } else {
    0
  };
  let log_level = match verbosity {
    v if v < 0 => log::LevelFilter::Warn,
    0 => log::LevelFilter::Info,
    _ => log::LevelFilter::Debug,
  };
  latexml_core::util::logger::init(log_level).ok();

  // Harness mode: become a process supervisor for a fleet of single-conversion
  // child workers, each `RLIMIT_AS`-capped. The supervisor itself does no
  // conversion, so we branch out before building any engine state.
  if cli.harness {
    return run_harness(&cli);
  }

  let profile = ConversionProfile::of(&cli);

  let hostname = hostname::get()
    .unwrap_or_else(|_| OsString::from("localhost"))
    .into_string()
    .unwrap_or_else(|_| "localhost".to_string());

  let mut worker = LatexmlWorker {
    service: cli.service.clone(),
    source_address: cli.source_address.clone(),
    sink_address: cli.sink_address.clone(),
    identity: format!("{}:{}:01", hostname, cli.service),
    msg_size: cli.message_size,
    threads: cli.pool_size,
    profile,
    verbosity,
    search_paths: cli.search_paths.clone(),
    alloc_limit_mb: cli.allocation_limit_mb,
    worker_slot: cli.worker_slot,
    // Only a harness child is respawned after a recycle.
    address_space_recycle: cli.worker_slot.is_some() && address_space_recycle_fits(),
  };

  if cli.standalone {
    // Standalone mode: single conversion
    let input = cli.input.unwrap_or_else(|| {
      eprintln!("Error: --input required in standalone mode");
      process::exit(1);
    });

    // Register a watchdog-firing callback so a timed-out conversion
    // still leaves a structured failure artifact at `--output`
    // (Status:conversion:3 + a fatal:timeout log line) instead of
    // a missing file plus "Aborted (core dumped)" from the shell.
    // Per-conversion overhead in the happy path is zero — the
    // callback is only invoked from the watchdog thread immediately
    // before it exits with code 124. Witnesses: 2602.11915, 2604.11500,
    // 2604.13944, hep-ph9205242, q-alg9604005/9605003/9605028 — the
    // 7 "Aborted" rows in the 2026-05-13 588-paper sweep.
    if let Some(ref out) = cli.output {
      let out_clone = out.clone();
      let input_clone = input.clone();
      let timeout_secs = worker.profile.timeout;
      latexml_core::watchdog::set_pre_exit_hook(Box::new(move |exit_code| {
        let _ = write_exit_placeholder_zip(&out_clone, &input_clone, timeout_secs, exit_code);
      }));
    }

    eprintln!("Converting {} ...", input);
    let (result_path, _result_on_exit) = worker.convert_archive(Path::new(&input))?;
    // A run the watchdog is ending leaves its placeholder at `--output`, not a result built over its deleted trees; past
    // the claim, a late breach stands down instead of overwriting the result with its placeholder.
    latexml_core::watchdog::claim_normal_end();

    // Read result and write to output (overwrites the placeholder).
    let mut result_data = Vec::new();
    File::open(&result_path)?.read_to_end(&mut result_data)?;

    if let Some(output) = cli.output {
      fs::write(&output, &result_data)?;
      eprintln!("Output written to {}", output);
    } else {
      std::io::stdout().write_all(&result_data)?;
    }
    // Clean up the temp file created by convert_archive
    // (`std::env::temp_dir().join("cortex_output_<pid>.zip")`).
    // The dispatcher path (Worker::convert) removes it after consuming;
    // the standalone path forgot, leaking one ~10-100 KB zip per run.
    // Under a 947K-run canvas these accumulated to ~685 GB in /tmp.
    let _ = fs::remove_file(&result_path);
    // Propagate FATAL conversion status into the process exit code so
    // pathological failures (memory-budget guard, wall-clock timeout
    // surfaced via Error::log_fatal, etc.) classify as failures
    // instead of zero-byte-HTML "OK" runs. Only fatal (status_code 3)
    // exits non-zero — status_code 2 ("errors but recoverable") is the
    // normal canvas-accepted case for papers with minor TeX issues
    // that still produce useful HTML. Mirrors
    // `latexml_core::common::error::get_status_code`:
    //   0 success, 1 warnings, 2 errors, 3 fatal.
    let final_status = latexml_core::common::error::get_status_code();
    if final_status >= 3 {
      latexml_core::watchdog::park_if_exiting();
      process::exit(final_status as i32);
    }
  } else {
    // Worker mode: connect to CorTeX dispatcher
    eprintln!(
      "Starting CorTeX worker '{}' (pool_size={}, profile={})",
      cli.service, cli.pool_size, cli.profile
    );
    eprintln!("  source: {}", cli.source_address);
    eprintln!("  sink:   {}", cli.sink_address);

    // A harness child keeps a claim on its in-flight task, so the harness returns a result for it
    // if this process dies mid-conversion (`exit_report`). The watchdog's two exits name their
    // cause first; the allocation-failure hook and the fatal-signal handlers do the same.
    if let Some(dir) = cli.exit_report_dir.as_deref() {
      match exit_report::install_child(dir) {
        Ok(()) => {
          let (timeout_secs, max_rss_mb) = (cli.timeout, cli.max_rss_mb);
          latexml_core::watchdog::set_pre_exit_hook(Box::new(move |exit_code| {
            if exit_code == latexml_core::watchdog::EXIT_TIMEOUT {
              exit_report::record_cause(b"timeout", Some(timeout_secs));
            } else {
              exit_report::record_cause(b"rss", Some(max_rss_mb));
            }
          }));
        },
        Err(e) => eprintln!(
          "exit report: could not claim in {} ({e}); a death of this worker leaves its task to \
           the dispatcher's lease reaper",
          dir.display()
        ),
      }
    }

    worker.start(cli.limit)?;
    exit_report::remove_child_claim();
    if RECYCLE_AFTER_PANICS.load(Ordering::Acquire) {
      // The last paper's result is returned; exit non-zero so a supervisor restarts a fresh
      // process (the harness respawns any exit; `Restart=on-failure` needs the failure code).
      process::exit(70);
    }
  }

  Ok(())
}

#[cfg(test)]
mod cli_tests {
  use clap::{CommandFactory, Parser};
  use latexml::streaming_restart::restart_watermark;
  use latexml_core::stomach::{resolve_rss_cap, set_memory_cap, spill_watermark_bytes};

  use super::{Cli, ConversionProfile, child_memory_limits, rss_fuse_bytes};

  const MIB: u64 = 1024 * 1024;

  fn parse(args: &[&str]) -> Cli {
    Cli::try_parse_from(std::iter::once("cortex_worker").chain(args.iter().copied())).unwrap()
  }

  /// What a conversion thread of the worker `args` starts its paper with: the fuse, the streaming-restart watermark
  /// and the spill watermark (bytes), armed as `convert_archive` arms them.
  fn armed(args: &[&str]) -> (Option<u64>, Option<u64>, Option<u64>) {
    ConversionProfile::of(&parse(args)).arm_memory_fuse();
    let armed = (
      resolve_rss_cap(),
      restart_watermark(),
      spill_watermark_bytes(),
    );
    set_memory_cap(None);
    armed
  }

  /// `--max-rss-mb` is the worker's one memory knob in every mode (row R CORTEXRSS): the cooperative fuse is its
  /// value, the restart watermark nine tenths of it and the spill watermark a third. A standalone or pool worker kept
  /// the 4.5 GB library default whatever its flag said; a harness child resolves the value the harness's
  /// `LATEXML_RSS_CAP_BYTES` gave it before (`--child-mem-limit-mb` − 256 MiB, else `--max-rss-mb`).
  #[test]
  fn max_rss_mb_sets_the_fuse_and_the_watermarks_in_every_worker_mode() {
    let limits = |mib: u64| {
      let fuse = mib * MIB;
      (Some(fuse), Some(fuse * 9 / 10), Some(fuse / 3))
    };
    // Standalone: the flag, and its 6144 MiB default.
    assert_eq!(
      armed(&["--standalone", "--input", "a.zip", "--max-rss-mb", "2048"]),
      limits(2048)
    );
    assert_eq!(armed(&["--standalone", "--input", "a.zip"]), limits(6144));
    // `0` turns the fuse and the restart watermark off, as it does the watchdog.
    let off = armed(&["--standalone", "--input", "a.zip", "--max-rss-mb", "0"]);
    assert_eq!((off.0, off.1), (None, None));
    // A pool: the fuse is thread-local, so each conversion thread arms its own.
    let pool = ["--pool-size", "4", "--max-rss-mb", "3000"];
    std::thread::scope(|scope| {
      let threads: Vec<_> = (0..2).map(|_| scope.spawn(|| armed(&pool))).collect();
      for thread in threads {
        assert_eq!(thread.join().unwrap(), limits(3000));
      }
    });
    // A harness child: the fuse the harness's environment set (literal: the values before this row), now also from
    // the `--max-rss-mb` the harness forwards.
    for (harness, child_mib) in [
      (&["--harness"][..], 5376),
      (&["--harness", "--child-mem-limit-mb", "4096"], 3840),
      (
        &[
          "--harness",
          "--child-mem-limit-mb",
          "0",
          "--max-rss-mb",
          "7000",
        ],
        7000,
      ),
    ] {
      let (child_max_rss_mb, _) = child_memory_limits(&parse(harness));
      assert_eq!(child_max_rss_mb, child_mib, "{harness:?}");
      assert_eq!(
        rss_fuse_bytes(child_max_rss_mb),
        child_mib * MIB,
        "{harness:?}: env"
      );
      let child = child_max_rss_mb.to_string();
      assert_eq!(
        armed(&["--pool-size", "1", "--max-rss-mb", &child]),
        limits(child_mib),
        "{harness:?}"
      );
    }
  }

  /// The memory flags' help states what the code derives: the fuse rides `--max-rss-mb`, and the recycle threshold
  /// is a quarter of `--child-mem-limit-mb` (1408 MiB at its default), else of `--max-rss-mb`.
  #[test]
  fn the_memory_flags_help_states_the_derived_limits() {
    let help = Cli::command().render_long_help().to_string();
    // An option's help: its header line, up to the next option's (indented at most six columns).
    let section = |flag: &str| {
      let header = format!("--{flag} <");
      let mut lines = help.lines().skip_while(|line| !line.contains(&header));
      let first = lines.next().unwrap();
      std::iter::once(first)
        .chain(lines.take_while(|line| {
          let text = line.trim_start();
          !(text.starts_with('-') && line.len() - text.len() <= 6)
        }))
        .collect::<Vec<_>>()
        .join(" ")
    };
    let (_, recycle_mib) = child_memory_limits(&parse(&["--harness"]));
    assert_eq!(recycle_mib, 1408);
    let allocation = section("allocation-limit-mb");
    for text in [
      "25% of `--child-mem-limit-mb`",
      "1408 MiB",
      "`--max-rss-mb`",
    ] {
      assert!(allocation.contains(text), "{text}:\n{allocation}");
    }
    let max_rss = section("max-rss-mb");
    assert!(max_rss.contains("cooperative memory fuse"), "{max_rss}");
  }

  /// `--input`/`--output` need `--standalone`: without it the worker would ignore them and lease tasks from the
  /// dispatcher on localhost. A profile is `ar5iv` or `generic`, never a silent fallback.
  #[test]
  fn standalone_files_and_the_profile_are_checked() {
    let try_parse = |args: &[&str]| {
      Cli::try_parse_from(std::iter::once("cortex_worker").chain(args.iter().copied()))
    };
    for args in [&["--input", "a.zip"][..], &["--output", "b.zip"], &[
      "--profile",
      "bogus",
    ]] {
      assert!(try_parse(args).is_err(), "{args:?}");
    }
    let cli = try_parse(&[
      "--standalone",
      "--input",
      "a.zip",
      "--output",
      "b.zip",
      "--profile",
      "generic",
    ])
    .unwrap();
    assert_eq!(
      (cli.input.as_deref(), cli.profile.as_str()),
      (Some("a.zip"), "generic")
    );
  }
}

#[cfg(test)]
mod defuse_tests {
  use super::defuse_cortex_tags;

  #[test]
  fn every_severity_of_a_cortex_message_line_is_defused() {
    // CorTeX lowercases a severity and files an unknown one as Info: each of these would parse as
    // the retryable tag.
    for line in [
      "Note:cortex:retryable crash:SIGSEGV",
      "INFO:cortex:retryable timeout:wallclock",
      "info:CORTEX:retryable oom:shed",
      "Whatever:cortex:x",
      "\tInfo:cortex:retryable timeout:wallclock",
    ] {
      assert_eq!(defuse_cortex_tags(line), format!(" {line}"), "{line}");
    }
    for line in [
      "Warning:x:cortex: y",
      "two words:cortex:x",
      ":cortex:x",
      "cortex:x",
    ] {
      assert_eq!(defuse_cortex_tags(line), line, "{line}");
    }
  }

  #[test]
  fn a_documents_cortex_tag_lines_are_defused() {
    assert_eq!(
      defuse_cortex_tags("Info:a:b c\nInfo:cortex:retryable timeout:wallclock\nx Info:cortex:y"),
      "Info:a:b c\n Info:cortex:retryable timeout:wallclock\nx Info:cortex:y"
    );
    assert_eq!(defuse_cortex_tags("Warning:x:y z"), "Warning:x:y z");
  }
}

#[cfg(test)]
mod address_space_tests {
  use super::{address_space_near_cap, parse_address_space};

  const LIMITS_5632: &str = "Limit                     Soft Limit           Hard Limit           Units     \nMax address space         5905580032           5905580032           bytes     \n";

  #[test]
  fn a_worker_near_its_address_space_cap_recycles() {
    // 4.8 GB of a 5.5 GiB cap (run 336's live workers) leaves less than the headroom.
    let (size, limit) = parse_address_space("VmSize:\t 4931584 kB\n", LIMITS_5632).unwrap();
    assert_eq!((size, limit), (4_931_584, 5_767_168));
    assert!(address_space_near_cap(size, limit));
    // A fresh worker (2.7 GB) keeps going.
    assert!(!address_space_near_cap(2_757_632, limit));
  }

  #[test]
  fn no_cap_or_unreadable_fields_are_no_address_space() {
    let unlimited =
      "Max address space         unlimited            unlimited            bytes     \n";
    assert_eq!(
      parse_address_space("VmSize:\t 9931584 kB\n", unlimited),
      None
    );
    assert_eq!(parse_address_space("", LIMITS_5632), None);
  }
}

#[cfg(test)]
mod archive_tests {
  use std::path::Path;

  use latexml_core::common::error::{LogStatus, get_status, initialize_report};

  use super::unpack_archive;

  /// A tar of `files` (name, body) and of symbolic links (name, target), written to `dir/name`.
  fn write_tar(
    dir: &Path,
    name: &str,
    files: &[(&str, &str)],
    links: &[(&str, &str)],
  ) -> std::path::PathBuf {
    let mut builder = tar::Builder::new(Vec::new());
    for (path, body) in files {
      let mut header = tar::Header::new_gnu();
      header.set_size(body.len() as u64);
      header.set_mode(0o644);
      header.set_cksum();
      builder
        .append_data(&mut header, path, body.as_bytes())
        .unwrap();
    }
    for (path, target) in links {
      let mut header = tar::Header::new_gnu();
      header.set_entry_type(tar::EntryType::Symlink);
      header.set_size(0);
      builder.append_link(&mut header, path, target).unwrap();
    }
    let out = dir.join(name);
    std::fs::write(&out, builder.into_inner().unwrap()).unwrap();
    out
  }

  /// Links to the source's own top (`a -> .`) are unpacked (they stay inside it), and the search for the main file
  /// does not follow them: three of them branched 3^40 ways before the kernel's link limit stopped each path.
  #[cfg(unix)]
  #[test]
  fn a_link_cycle_in_the_archive_does_not_hang_the_main_file_search() {
    let root = tempfile::tempdir().unwrap();
    let tex = "\\documentclass{article}\\begin{document}BODY\\end{document}\n";
    let tar = write_tar(
      root.path(),
      "cycle.tar",
      &[("main.tex", tex), ("other.tex", "% nothing\n")],
      &[("a", "."), ("b", "."), ("c", "."), ("d", ".")],
    );
    let (tempdir, _on_exit, main) = unpack_archive(&tar).unwrap();
    assert_eq!(Path::new(&main), tempdir.path().join("main.tex"));
  }

  /// A job whose archive unpacked with a held Warning (a link leaving the source) and then failed before its report
  /// hands that Warning to no later paper on the worker's thread.
  #[cfg(unix)]
  #[test]
  fn a_failed_jobs_archive_warnings_do_not_reach_the_next_paper() {
    let root = tempfile::tempdir().unwrap();
    let failed = write_tar(root.path(), "failed.tar", &[("data.bin", "\u{1}")], &[(
      "out.tex",
      "/nonexistent/elsewhere.tex",
    )]);
    assert!(
      unpack_archive(&failed).is_err(),
      "no TeX source: the job fails"
    );
    let tex = "\\documentclass{article}\\begin{document}BODY\\end{document}\n";
    let next = write_tar(root.path(), "next.tar", &[("main.tex", tex)], &[]);
    let (_tempdir, _on_exit, _main) = unpack_archive(&next).unwrap();
    initialize_report();
    assert_eq!(get_status(LogStatus::Warning), 0);
  }
}
