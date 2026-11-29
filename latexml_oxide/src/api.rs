//! Stable, high-level conversion API for using `latexml` as a **library**.
//!
//! Downstream Rust crates depend on `latexml` and call one function — no
//! binary, no manual [`Config`] or
//! binding-dispatch wiring:
//!
//! ```no_run
//! let xml = latexml::api::convert_to_xml(r"\documentclass{article}\begin{document}Hi\end{document}")?;
//! let html = latexml::api::convert_to_html(r"\documentclass{article}\begin{document}Hi\end{document}")?;
//! # Ok::<(), String>(())
//! ```
//!
//! ## What these encapsulate
//! The engine is a **thread-local singleton**, so each call runs on an engine
//! worker thread with a large (256 MiB) stack — matching the `latexml_oxide`
//! binary — so deeply nested math can't overflow the 8 MiB default stack.
//!
//! **A call blocks** its thread until the result is back; an async caller wraps it
//! in its runtime's blocking pool (`tokio::task::spawn_blocking`), not on an
//! executor thread.
//!
//! **Workers are pooled.** A call takes an idle worker or starts one, so calls made
//! from several threads at once convert in parallel, one worker each. After each
//! call the worker's engine is reset
//! ([`reset_thread_engine`](latexml_core::reset_thread_engine)): no definition,
//! counter or cache of one call reaches the next. The pool is bounded: at most one
//! idle worker per available core stays parked (a worker finishing beyond that
//! exits), and idle workers exit after a few seconds without a call, all but the
//! newest: one worker stays parked, so a caller converting now and then reuses it
//! instead of starting a worker per call. A parked worker holds one reset engine
//! (~39 MB of heap) and the stack pages its deepest conversion touched. A worker
//! that exits first empties its engine
//! ([`shrink_thread_engine`](latexml_core::shrink_thread_engine)): the engine's
//! per-thread roots do **not** run destructors at thread exit, so an exiting
//! worker would otherwise leave its engine behind. A call that panics returns
//! `Err`, and its worker exits. A child forked while no call is in flight starts
//! with an empty pool (one forked mid-call may inherit a held pool or dump-cache
//! lock). The
//! standard package + contrib binding-dispatch chain is wired for you.
//!
//! Like the `latexml_oxide` binary, these calls interpret a `.sty`/`.cls` that has no binding raw
//! (Perl LaTeXML's `--includestyles`) and use the arXiv profile's runaway limits; a caller wanting
//! Perl LaTeXML's binding-only default drives a [`Converter`] with its
//! own [`Config`] (`include_styles: Some(false)`; OXIDIZED_DESIGN_DIVERGENCES #1080).
//!
//! ## Requirements at runtime
//! Same host dependencies as the binary: a **TeX distribution** on `PATH` for
//! packages/classes/fonts, and (only for figure-bearing HTML) the graphics
//! tools. XML/XSLT/RelaxNG assets are embedded.
//!
//! For finer control (preloads, search paths, encoding, whatsin/out, split,
//! …), drive [`crate::converter::Converter`] and [`crate::post`] directly; this
//! module is the batteries-included entrypoint.

use std::{
  panic::{self, AssertUnwindSafe},
  rc::Rc,
  sync::{Mutex, MutexGuard, PoisonError, mpsc},
  time::Duration,
};

use latexml_core::common::{Config, OutputFormat};

use crate::{
  converter::{ConversionResponse, Converter},
  post,
};

/// Build the standard library `Config`: quiet, LaTeX mode, with the package +
/// contrib binding-dispatch chain a normal conversion uses.
fn library_config(format: OutputFormat) -> Config {
  Config {
    // Quiet by default: a library caller doesn't want progress notes on stderr.
    // The per-conversion log is still captured internally and returned in the
    // error path. Callers wanting logs can use `Converter` directly.
    verbosity: -1,
    format,
    bindings_dispatch: Some(Rc::new(latexml_package::dispatch)),
    extra_bindings_dispatch: Some(Rc::new(latexml_contrib::dispatch)),
    // The CLI's defaults: raw `.sty`/`.cls` loading and ar5iv.sty's runaway limits (OD #1080).
    include_styles: Some(true),
    if_limit: Some(latexml_core::common::RUNAWAY_IF_LIMIT),
    absorb_limit: Some(latexml_core::common::RUNAWAY_ABSORB_LIMIT),
    ..Config::default()
  }
}

/// A job for a worker thread. It returns whether the worker may take another, and the delivery of its result, which
/// the worker makes once it is back on the idle list (a sequential caller's next call then finds it there).
type Job = Box<dyn FnOnce() -> (bool, Box<dyn FnOnce()>) + Send>;

/// How long an idle worker waits for a job before it exits (the newest parked one waits again instead). A new worker
/// costs ~0.3 ms (`init_thread_engine`, release) against at least ~60 ms for the smallest conversion, while a parked
/// one holds ~39 MB of reset engine plus the stack its deepest conversion touched: a caller converting every few
/// seconds keeps its workers, an idle host gives back all but one. Tests use a shorter wait.
const IDLE_TIMEOUT: Duration = if cfg!(test) {
  Duration::from_millis(300)
} else {
  Duration::from_secs(5)
};

/// The idle workers of this process, each with its id and the channel it waits on for a job.
struct Idle {
  /// The process the workers belong to: a forked child (another process id) has none of its parent's threads, so it
  /// starts an empty pool.
  pid:     u32,
  next_id: u64,
  workers: Vec<(u64, mpsc::Sender<Job>)>,
}

/// The pool. A call takes the newest idle worker (the last listed) or spawns one, so calls made in parallel run in
/// parallel; at most [`max_idle`] workers stay parked, each but the newest for at most [`IDLE_TIMEOUT`].
static IDLE_WORKERS: Mutex<Idle> = Mutex::new(Idle {
  pid:     0,
  next_id: 0,
  workers: Vec::new(),
});

/// This process's idle workers.
fn idle_workers() -> MutexGuard<'static, Idle> {
  let mut idle = IDLE_WORKERS.lock().unwrap_or_else(PoisonError::into_inner);
  let pid = std::process::id();
  if idle.pid != pid {
    idle.pid = pid;
    idle.workers = Vec::new();
  }
  idle
}

/// The most idle workers kept: one per core this process may use. A worker finishing while that many are parked
/// exits instead.
fn max_idle() -> usize {
  #[cfg(test)]
  if let n @ 1.. = MAX_IDLE_FOR_TESTS.load(std::sync::atomic::Ordering::Relaxed) {
    return n;
  }
  // Read once: on Linux `available_parallelism` reads the cgroup files, and this runs under the pool lock.
  static CORES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
  *CORES.get_or_init(|| std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get))
}

/// A lower cap for the cap's test, which would otherwise start a worker (~38 MB) per core and two more.
#[cfg(test)]
static MAX_IDLE_FOR_TESTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Run `job` on a 256 MiB-stack engine worker thread (as `latexml_oxide::main` converts), then reset the
/// thread-local engine, and return `job`'s result. Workers are reused: the engine's per-thread roots are leaked
/// statics that a thread exit does not free (`latexml_core::reset_thread_engine`), so a thread per call grew a
/// long-lived host by ~36 MB per call; a parked worker keeps one reset engine. A worker that exits — the pool is
/// full, it idled past [`IDLE_TIMEOUT`] below a newer parked worker, its job panicked (the call returns `Err`), or its
/// reset could not give its symbol constants back (`reset_thread_engine` returns `false`) — first empties its engine
/// ([`latexml_core::shrink_thread_engine`]), so it leaves only the roots' boxes behind.
fn on_worker<T: Send + 'static>(
  job: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
  let (result_tx, result_rx) = mpsc::channel();
  let mut job: Option<Job> = Some(Box::new(move || {
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
      // The CLI's pushback cap (ar5iv.sty's `pushbacklimit`), on the thread whose gullet converts; per job, as the
      // reset gives the next job a fresh gullet.
      if std::env::var_os("LATEXML_NO_DEFAULT_PUSHBACK_LIMIT").is_none() {
        latexml_core::gullet::set_pushback_limit(Some(5_000_000));
      }
      job()
    }));
    // A panicked job's worker exits (`retire` clears what the reset would).
    let reset = match outcome {
      Ok(_) => panic::catch_unwind(|| {
        reset_crates();
        latexml_core::reset_thread_engine()
      }),
      Err(_) => Ok(false),
    };
    let reusable = outcome.is_ok() && matches!(reset, Ok(true));
    let result = match (outcome, reset) {
      (Ok(result), Ok(_)) => result,
      (Err(payload), _) | (Ok(_), Err(payload)) => Err(format!(
        "latexml worker thread panicked: {}",
        panic_message(payload.as_ref())
      )),
    };
    let deliver: Box<dyn FnOnce()> = Box::new(move || {
      let _ = result_tx.send(result);
    });
    (reusable, deliver)
  }));
  loop {
    let idle = idle_workers().workers.pop();
    match idle {
      // A worker that exited left its sender behind: the job comes back, try the next.
      Some((_, worker)) => match worker.send(job.take().expect("the job is sent once")) {
        Ok(()) => break,
        Err(mpsc::SendError(back)) => job = Some(back),
      },
      None => {
        spawn_worker(job.take().expect("the job is sent once"))?;
        break;
      },
    }
  }
  result_rx
    .recv()
    .unwrap_or_else(|_| Err("latexml worker thread exited without a result".to_string()))
}

/// The engine, package and contrib crates' per-conversion state (cleared at a session's start too,
/// `Converter::initialize_session`): it holds symbols, so it goes before the arena does.
fn reset_crates() {
  latexml_engine::reset_conversion_state();
  latexml_package::reset_conversion_state();
  latexml_contrib::reset_conversion_state();
}

/// Empty a worker's engine before it exits. A panic here is caught (the default hook has printed it) and the worker
/// exits anyway, leaving what was not emptied.
fn retire() {
  let _ = panic::catch_unwind(|| {
    reset_crates();
    latexml_core::shrink_thread_engine();
  });
}

/// Start a worker on `first`. It builds its engine roots before any job ([`latexml_core::init_thread_engine`], which
/// makes its resets reusable), then runs jobs, parking on the idle list after each while they allow it and the list
/// has room.
fn spawn_worker(first: Job) -> Result<(), String> {
  let (job_tx, job_rx) = mpsc::channel::<Job>();
  std::thread::Builder::new()
    .name("latexml-api".to_string())
    .stack_size(256 * 1024 * 1024)
    .spawn(move || {
      latexml_core::init_thread_engine();
      let mut next = Some(first);
      let mut id = None;
      while let Some(job) = next.take() {
        let (reusable, deliver) = job();
        let parked = reusable && {
          let mut idle = idle_workers();
          let room = idle.workers.len() < max_idle();
          if room {
            let worker = *id.get_or_insert_with(|| {
              idle.next_id += 1;
              idle.next_id
            });
            idle.workers.push((worker, job_tx.clone()));
          }
          room
        };
        if !parked {
          retire();
        }
        deliver();
        if parked {
          next = next_job(id.expect("a parked worker has an id"), &job_rx);
        }
      }
    })
    .map(drop)
    .map_err(|e| format!("failed to spawn latexml worker thread: {e}"))
}

/// A parked worker's next job, or `None` once it has idled past [`IDLE_TIMEOUT`] and left the idle list (its engine
/// emptied). The newest parked worker (the list's last, which a caller takes first) does not leave: it waits again,
/// so a caller converting less often than the timeout keeps one worker instead of starting one per call. A caller
/// that popped the worker just before it timed out has its job on the way: the worker takes it.
fn next_job(worker: u64, jobs: &mpsc::Receiver<Job>) -> Option<Job> {
  loop {
    if let Ok(job) = jobs.recv_timeout(IDLE_TIMEOUT) {
      return Some(job);
    }
    let mut idle = idle_workers();
    let newest = idle.workers.len().checked_sub(1);
    match idle
      .workers
      .iter()
      .position(|(listed, _)| *listed == worker)
    {
      Some(at) if Some(at) == newest => {},
      Some(at) => {
        idle.workers.remove(at);
        drop(idle);
        retire();
        return None;
      },
      None => {
        drop(idle);
        return jobs.recv().ok();
      },
    }
  }
}

/// A panic payload's message, as the default hook prints it.
fn panic_message(payload: &(dyn std::any::Any + Send)) -> &str {
  payload
    .downcast_ref::<&str>()
    .copied()
    .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
    .unwrap_or("unknown panic")
}

/// Extract the converted XML from a [`ConversionResponse`], preserving the
/// captured conversion log in the `Err` message when conversion failed.
fn core_result_xml(response: ConversionResponse, prefix: &str) -> Result<String, String> {
  response.result.ok_or_else(|| {
    if response.log.is_empty() {
      prefix.to_string()
    } else {
      format!("{prefix}:\n{}", response.log)
    }
  })
}

/// Convert a TeX/LaTeX source string to LaTeXML **XML** (the intermediate
/// representation, before any HTML post-processing).
///
/// Returns the serialized XML on success, or the captured conversion log on
/// failure (a fatal error, or an engine that could not initialize). Runs on a
/// pooled engine worker (see the [module docs](self)); safe to call from several
/// threads at once.
pub fn convert_to_xml(tex: &str) -> Result<String, String> {
  let tex = tex.to_string();
  on_worker(move || xml_job(&tex))
}

/// The conversion [`convert_to_xml`] runs on its worker.
fn xml_job(tex: &str) -> Result<String, String> {
  let opts = library_config(OutputFormat::XML);
  let mut converter = Converter::from_config(opts.clone());
  converter.note_main_source(&format!("literal:{tex}"));
  converter
    .prepare_session(&opts)
    .map_err(|e| format!("could not prepare session: {e}"))?;
  let response = converter.convert(format!("literal:{tex}"));
  core_result_xml(response, "conversion failed")
}

/// Convert a TeX/LaTeX source string all the way to a standalone **HTML5**
/// document (LaTeXML XML + the HTML post-processing pipeline, with
/// Presentation MathML).
///
/// Figures are left as raw `<ltx:graphics>` references — image conversion
/// writes files next to a destination, and this string-returning API has none;
/// use [`crate::post`] with a `destination` when you need converted images.
///
/// The page links the bundled CSS/JS, and with no destination those files are
/// copied into the working directory; [`convert_to_html_with`] and
/// [`HtmlOptions`] choose otherwise.
///
/// Runs on a pooled engine worker (see the [module docs](self)); safe to call
/// from several threads at once.
pub fn convert_to_html(tex: &str) -> Result<String, String> {
  convert_to_html_with(tex, &HtmlOptions::default())
}

/// The settings [`convert_to_html_with`] takes. [`Default`] is what
/// [`convert_to_html`] does. Start from [`HtmlOptions::default()`] and use its
/// builder methods so future options remain backwards-compatible:
///
/// ```no_run
/// use latexml::api::{HtmlOptions, convert_to_html_with};
/// let options = HtmlOptions::default().with_default_resources(false);
/// let html = convert_to_html_with(r"\documentclass{article}\begin{document}Hi\end{document}", &options)?;
/// # Ok::<(), String>(())
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct HtmlOptions {
  /// Link and copy the bundled CSS/JS (`true`, Perl `defaultresources`). With no
  /// destination the files land in the working directory; `false` is the
  /// `--nodefaultresources` equivalent: no links to them, nothing written.
  pub default_resources: bool,
}

impl Default for HtmlOptions {
  fn default() -> Self { HtmlOptions { default_resources: true } }
}

impl HtmlOptions {
  /// Set whether to link and copy the bundled CSS/JS resources (`--defaultresources` /
  /// `--nodefaultresources`).
  pub fn with_default_resources(mut self, default_resources: bool) -> Self {
    self.default_resources = default_resources;
    self
  }
}

/// [`convert_to_html`] with the given [`HtmlOptions`], on a pooled engine worker
/// as [`convert_to_html`].
pub fn convert_to_html_with(tex: &str, options: &HtmlOptions) -> Result<String, String> {
  let tex = tex.to_string();
  let options = options.clone();
  on_worker(move || html_job(&tex, &options))
}

/// The conversion [`convert_to_html_with`] runs on its worker.
fn html_job(tex: &str, options: &HtmlOptions) -> Result<String, String> {
  let opts = library_config(OutputFormat::HTML5);
  let mut converter = Converter::from_config(opts.clone());
  converter.note_main_source(&format!("literal:{tex}"));
  converter
    .prepare_session(&opts)
    .map_err(|e| format!("could not prepare session: {e}"))?;
  let xml = core_result_xml(
    converter.convert(format!("literal:{tex}")),
    "conversion failed before post-processing",
  )?;

  let post_opts = html_post_options(options.default_resources);
  post_result(post::run_post_processing_logged(&xml, &post_opts))
}

/// The post-processing [`convert_to_html_with`] runs: the CLI's `html5` defaults, no destination.
fn html_post_options(default_resources: bool) -> post::PostOptions<'static> {
  post::PostOptions {
    pmml: true,
    // Same per-format sheet the CLI uses (shared source of truth).
    stylesheet: post::default_stylesheet(Some("html5")),
    is_html: Some(true),
    default_resources,
    // No destination to write images to; keep the raw graphics references.
    graphicimages: false,
    ..post::PostOptions::default()
  }
}

/// The HTML, or post's log when post-processing died (`Fatal:post:convert`, #782) and left no
/// document, the CLI's test. The status also counts core's: a core Fatal's rescued document is
/// post-processed and returned, as in Perl's convert (LaTeXML.pm L277-337).
fn post_result(post: post::PostOutcome) -> Result<String, String> {
  if post.html.is_empty() && post.status_code >= 3 {
    Err(format!("post-processing failed:\n{}", post.log))
  } else {
    Ok(post.html)
  }
}

#[cfg(test)]
mod tests {
  use std::{
    cell::RefCell,
    sync::{Arc, Barrier},
    time::Instant,
  };

  use super::*;

  const DOC: &str = r"\documentclass{article}\begin{document}Hello \(x^2\)\end{document}";

  /// The process's resident set, where it measures only this test: under nextest (one process per test). Under
  /// `cargo test` the binary's other converting tests run alongside and grow the same resident set, so the bound is
  /// skipped there (visibly); the thread-identity asserts still tell a reused worker from a worker per call.
  fn rss_kb_if_alone(test: &str) -> Option<u64> {
    if std::env::var_os("NEXTEST_EXECUTION_MODE").is_some_and(|mode| mode == "process-per-test") {
      latexml_core::watchdog::process_rss_kb()
    } else {
      eprintln!("SKIP {test}: RSS bound checked only under nextest (one process per test)");
      None
    }
  }

  /// The pool to this test alone: the tests that call through it run one at a time under `cargo test` (one process),
  /// so none takes, parks or kills another's worker. (nextest runs each test in its own process.)
  fn pool_to_myself() -> MutexGuard<'static, ()> {
    static POOL_TESTS: Mutex<()> = Mutex::new(());
    POOL_TESTS.lock().unwrap_or_else(PoisonError::into_inner)
  }

  #[test]
  fn xml_conversion_returns_content() {
    let _pool = pool_to_myself();
    let xml = convert_to_xml(DOC).expect("convert_to_xml");
    assert!(
      xml.contains("Hello"),
      "XML should contain the body text: {xml}"
    );
    assert!(
      xml.contains("<?xml") || xml.contains("<document"),
      "looks like XML"
    );
  }

  /// #782: a post Fatal (here a sheet that terminates) is an `Err` carrying the log, not `Ok("")`.
  #[test]
  fn a_post_fatal_is_an_err() {
    let _pool = pool_to_myself();
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
    let dir = tempfile::tempdir().expect("tempdir");
    let xsl = dir.path().join("terminate.xsl");
    std::fs::write(
      &xsl,
      "<xsl:stylesheet version=\"1.0\" xmlns:xsl=\"http://www.w3.org/1999/XSL/Transform\">\
       <xsl:template match=\"/\"><xsl:message terminate=\"yes\">STOP</xsl:message></xsl:template>\
       </xsl:stylesheet>",
    )
    .unwrap();
    let xsl = xsl.to_string_lossy().into_owned();
    let xml = "<?xml version=\"1.0\"?><document xmlns=\"http://dlmf.nist.gov/LaTeXML\"><para><p>Hi</p></para></document>";
    let result = on_worker(move || {
      post_result(post::run_post_processing_logged(xml, &post::PostOptions {
        stylesheet: Some(&xsl),
        ..html_post_options(false)
      }))
    });
    let log = result.expect_err("a post Fatal is an Err");
    assert_eq!(log.matches("Fatal:post:convert").count(), 1, "{log}");
  }

  /// A core Fatal that keeps its partial document (too many errors) is still post-processed and
  /// returned, as Perl's convert and the CLI do (LaTeXML.pm L277-337); the Fatal is in the core log.
  #[test]
  fn a_core_fatal_keeps_its_rescued_document() {
    let _pool = pool_to_myself();
    let tex = format!(
      "\\documentclass{{article}}\\begin{{document}}Kept text.\n\n{}\\end{{document}}",
      (0..101u8)
        .map(|i| format!(
          "\\nosuch{}{} ",
          (b'a' + i / 26) as char,
          (b'a' + i % 26) as char
        ))
        .collect::<String>()
    );
    let (core_log, result) = on_worker(move || {
      let opts = library_config(OutputFormat::HTML5);
      let mut converter = Converter::from_config(opts.clone());
      converter.prepare_session(&opts).expect("session");
      let response = converter.convert(format!("literal:{tex}"));
      let xml = response.result.expect("the rescued document");
      let post = post_result(post::run_post_processing_logged(
        &xml,
        &html_post_options(false),
      ));
      Ok(((response.status_code, response.log), post))
    })
    .expect("worker thread");
    assert_eq!(core_log.0, 3, "{}", core_log.1);
    assert!(
      core_log.1.contains("101 errors; 1 fatal error;"),
      "{}",
      core_log.1
    );
    let html = result.expect("a core Fatal's rescued document is Ok");
    assert!(html.contains("Kept text."), "{html}");
  }

  #[test]
  fn html_conversion_returns_page() {
    let _pool = pool_to_myself();
    let html = convert_to_html_with(DOC, &HtmlOptions::default().with_default_resources(false))
      .expect("convert_to_html_with");
    assert!(html.contains("Hello"), "HTML should contain the body text");
    assert!(
      html.contains("<math") || html.contains("ltx_Math"),
      "math rendered"
    );
  }

  /// Converts its documents in turn on one engine thread, as a pooled worker does (built by `init_thread_engine`,
  /// reset after each job), and returns each HTML.
  fn in_turn(docs: Vec<String>) -> Vec<String> {
    std::thread::Builder::new()
      .stack_size(256 * 1024 * 1024)
      .spawn(move || {
        latexml_core::init_thread_engine();
        docs
          .iter()
          .map(|tex| {
            latexml_core::gullet::set_pushback_limit(Some(5_000_000));
            let html = html_job(tex, &HtmlOptions::default().with_default_resources(false));
            assert!(
              latexml_core::reset_thread_engine(),
              "the reset gave the constants their symbols"
            );
            html.expect("an HTML page")
          })
          .collect()
      })
      .expect("an engine thread")
      .join()
      .unwrap_or_else(|payload| panic::resume_unwind(payload))
  }

  /// A document that defines a macro, a counter, a theorem style and a label, then one that reads the same names: on
  /// a reused worker, the second converts as alone on a fresh thread (no definition, counter, label or id bleeds), and
  /// so does the first after it. The reset rebuilds the arena; the token constants keep their symbols (STABLE1 r3).
  #[test]
  fn a_reused_worker_converts_as_a_fresh_one() {
    let _pool = pool_to_myself();
    let a = r"\documentclass{article}\newtheorem{thm}{Theorem}\newcounter{cnt}\setcounter{cnt}{41}
\newcommand\foo{Defined in A}\def\aonly{A's macro}
\begin{document}\section{First}\label{s:x}\foo, \aonly, \stepcounter{cnt}\thecnt.
\begin{thm}A theorem.\end{thm} \(\frac{a}{b}+\sqrt{x}\) \footnote{A's note.} See \ref{s:x}.
\begin{tabular}{cc}1&2\\3&4\end{tabular}\end{document}"
      .to_string();
    let b = r"\documentclass{article}\newtheorem{thm}{Proposition}\newcounter{cnt}
\providecommand\foo{Provided in B}
\begin{document}\section{Second}\foo; \ifdefined\aonly A's macro bled\else no A macro\fi; \thecnt; \ref{s:x}.
\begin{thm}B's claim.\end{thm} \[x^2\over y\] \begin{tabular}{c}5\end{tabular}\end{document}"
      .to_string();
    let b_alone = in_turn(vec![b.clone()]).remove(0);
    let a_alone = in_turn(vec![a.clone()]).remove(0);
    assert!(
      b_alone.contains("Provided in B")
        && b_alone.contains("no A macro")
        && b_alone.contains("Proposition"),
      "{b_alone}"
    );
    let runs = in_turn(vec![a.clone(), b.clone(), a.clone(), b.clone()]);
    assert_eq!(runs[0], a_alone);
    assert_eq!(runs[1], b_alone);
    assert_eq!(runs[2], a_alone);
    assert_eq!(runs[3], b_alone);
    // Through the pool: B right after A on the same worker (another test of this binary may take the idle worker in
    // between, so up to five tries; the worker is back on the idle list before A's result is delivered).
    let page = |tex: String| {
      on_worker(move || {
        let html = html_job(&tex, &HtmlOptions::default().with_default_resources(false))?;
        Ok((html, std::thread::current().id()))
      })
      .expect("an HTML page")
    };
    let same_worker = (0..5).any(|_| {
      let (html_a, thread_a) = page(a.clone());
      let (html_b, thread_b) = page(b.clone());
      assert_eq!(html_a, a_alone);
      assert_eq!(html_b, b_alone);
      thread_a == thread_b
    });
    assert!(same_worker, "B never ran on A's worker");
  }

  /// The API reuses its workers: sequential calls run on a pooled thread, not a thread each, so a long-lived host does
  /// not grow per call (a thread per call left ~36 MB of engine per call on its exited thread; 635db17b4d8 grew
  /// 13.7 MB of RSS per call, measured over 300 calls). Other tests of this binary may hold a worker at the same time,
  /// hence a bound on the threads, not one thread.
  #[test]
  fn sequential_calls_reuse_their_workers() {
    let _pool = pool_to_myself();
    const CALLS: usize = 60;
    let mut threads = std::collections::HashSet::new();
    let mut rss_after_warm_up = None;
    for call in 0..CALLS {
      let (xml, thread) =
        on_worker(|| Ok((xml_job(DOC)?, std::thread::current().id()))).expect("a conversion");
      assert!(xml.contains("Hello"), "{xml}");
      threads.insert(thread);
      if call == 9 {
        rss_after_warm_up = rss_kb_if_alone("sequential_calls_reuse_their_workers");
      }
    }
    assert!(
      threads.len() <= 8,
      "{} worker threads for {CALLS} calls",
      threads.len()
    );
    // Where the platform reports a resident set: 50 more calls stay within 256 MiB of it (a thread per call: ~680 MiB).
    if let (Some(before), Some(after)) =
      (rss_after_warm_up, latexml_core::watchdog::process_rss_kb())
    {
      assert!(
        after.saturating_sub(before) < 256 * 1024,
        "RSS grew {} KiB over {} calls",
        after.saturating_sub(before),
        CALLS - 10
      );
    }
  }

  /// A job that panics ends its worker: the next call runs on another thread.
  #[test]
  fn a_panicked_worker_is_not_reused() {
    let _pool = pool_to_myself();
    let (tx, rx) = mpsc::channel();
    let err = on_worker::<()>(move || {
      tx.send(std::thread::current().id()).unwrap();
      panic!("boom")
    })
    .expect_err("a panic is an Err");
    assert!(
      err.contains("latexml worker thread panicked: boom"),
      "{err}"
    );
    let panicked = rx.recv().unwrap();
    let next = on_worker(|| Ok(std::thread::current().id())).expect("a worker");
    assert_ne!(next, panicked);
  }

  thread_local! {
    /// A test's mark on the worker that ran its job: dropped when the worker's thread exits.
    static WORKER_MARK: RefCell<Option<Arc<()>>> = const { RefCell::new(None) };
  }

  /// Waits up to `seconds` for `done`, polling.
  fn eventually(seconds: u64, done: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < deadline {
      if done() {
        return true;
      }
      std::thread::sleep(Duration::from_millis(20));
    }
    done()
  }

  /// Two workers parked at once: the one below idles past `IDLE_TIMEOUT` and exits (the mark it holds is dropped with
  /// its thread), and the newest stays parked, so eviction never empties the idle list.
  #[test]
  fn an_idle_worker_exits_after_the_timeout() {
    let _pool = pool_to_myself();
    let mark = Arc::new(());
    let both_in = Arc::new(Barrier::new(2));
    let callers: Vec<_> = (0..2)
      .map(|_| {
        let (held, both_in) = (mark.clone(), both_in.clone());
        std::thread::spawn(move || {
          on_worker(move || {
            WORKER_MARK.with(|m| *m.borrow_mut() = Some(held));
            both_in.wait();
            Ok(())
          })
          .expect("a worker")
        })
      })
      .collect();
    callers
      .into_iter()
      .for_each(|c| c.join().expect("a caller"));
    assert_eq!(
      Arc::strong_count(&mark),
      3,
      "both parked workers hold the mark"
    );
    assert!(
      eventually(60, || Arc::strong_count(&mark) <= 2),
      "both workers are still alive after {IDLE_TIMEOUT:?} idle"
    );
    std::thread::sleep(IDLE_TIMEOUT * 3);
    assert_eq!(
      Arc::strong_count(&mark),
      2,
      "the newest parked worker stays"
    );
    assert_eq!(idle_workers().workers.len(), 1, "one worker stays parked");
  }

  /// A caller converting less often than every `IDLE_TIMEOUT` keeps one worker: the newest parked worker does not
  /// evict, so 20 calls, each after an idle wait past the timeout, run on one thread and the host's resident set stays
  /// where it was. When every idle worker evicted (f2fdadbd2fb), each such call started a worker and each retired one
  /// left ~0.37 MB of heap behind (release), without bound for a long-running host.
  #[test]
  fn a_sporadic_caller_keeps_one_worker() {
    let _pool = pool_to_myself();
    let call =
      || on_worker(|| Ok((xml_job(DOC)?, std::thread::current().id()))).expect("a conversion");
    // Warm-up: the allocator's arenas reach their working size over the first few calls.
    (0..7).for_each(|_| drop(call()));
    let (_, warm) = call();
    // A worker an earlier test parked below this one evicts meanwhile.
    std::thread::sleep(IDLE_TIMEOUT * 2);
    let before = rss_kb_if_alone("a_sporadic_caller_keeps_one_worker");
    let mut threads = std::collections::HashSet::new();
    for _ in 0..20 {
      std::thread::sleep(IDLE_TIMEOUT + Duration::from_millis(100));
      let (xml, thread) = call();
      assert!(xml.contains("Hello"), "{xml}");
      threads.insert(thread);
    }
    assert_eq!(
      threads,
      std::collections::HashSet::from([warm]),
      "20 sporadic calls ran on {} threads",
      threads.len()
    );
    // Debug build, after the warm-up: one kept worker +2.3-3.2 MiB of RSS over the 20 calls; a worker per call
    // (f2fdadbd2fb) +19 MiB, a fresh worker's heap and then ~170 KiB per retired one.
    if let (Some(before), Some(after)) = (before, latexml_core::watchdog::process_rss_kb()) {
      assert!(
        after.saturating_sub(before) < 8 * 1024,
        "RSS grew {} KiB over 20 sporadic calls",
        after.saturating_sub(before)
      );
    }
  }

  /// `max_idle() + 2` calls at once run on as many workers; afterwards at most `max_idle()` stay parked, and the
  /// others have exited. The cap lowered to 2 for this binary (another test may park a worker too, never past it).
  #[test]
  fn the_idle_workers_are_capped() {
    let _pool = pool_to_myself();
    let cap = 2;
    MAX_IDLE_FOR_TESTS.store(cap, std::sync::atomic::Ordering::Relaxed);
    // The cap goes back to the core count however this test ends.
    struct RestoreCap;
    impl Drop for RestoreCap {
      fn drop(&mut self) { MAX_IDLE_FOR_TESTS.store(0, std::sync::atomic::Ordering::Relaxed); }
    }
    let _restore = RestoreCap;
    let calls = cap + 2;
    let mark = Arc::new(());
    let all_in = Arc::new(Barrier::new(calls));
    let callers: Vec<_> = (0..calls)
      .map(|_| {
        let (held, all_in) = (mark.clone(), all_in.clone());
        std::thread::spawn(move || {
          on_worker(move || {
            WORKER_MARK.with(|m| *m.borrow_mut() = Some(held));
            all_in.wait();
            Ok(std::thread::current().id())
          })
          .expect("a worker")
        })
      })
      .collect();
    let workers: std::collections::HashSet<_> = callers
      .into_iter()
      .map(|c| c.join().expect("a caller"))
      .collect();
    assert_eq!(workers.len(), calls, "the calls ran in parallel");
    assert!(
      idle_workers().workers.len() <= cap,
      "more than {cap} idle workers"
    );
    // The parked workers may time out meanwhile, which only lowers the count.
    assert!(
      eventually(5, || Arc::strong_count(&mark) - 1 <= cap),
      "{} workers alive, cap {cap}",
      Arc::strong_count(&mark) - 1
    );
  }

  /// A worker whose job panics (after a conversion) empties its engine before it exits: 50 panicking calls leave the
  /// host's resident set within 128 MiB of where it was. c04ac0f2676 left each exited worker's reset engine behind
  /// (36.5 MB of heap, ~13.7 MB of it resident: ~600 MiB over 45 calls). Where the platform reports RSS.
  #[test]
  fn panicking_calls_do_not_grow_the_host() {
    let _pool = pool_to_myself();
    let panic_once = || {
      let err = on_worker::<()>(|| {
        assert!(xml_job(DOC)?.contains("Hello"));
        panic!("a panicking job")
      })
      .expect_err("a panic is an Err");
      assert!(err.contains("a panicking job"), "{err}");
    };
    (0..5).for_each(|_| panic_once());
    let before = rss_kb_if_alone("panicking_calls_do_not_grow_the_host");
    (5..50).for_each(|_| panic_once());
    if let (Some(before), Some(after)) = (before, latexml_core::watchdog::process_rss_kb()) {
      assert!(
        after.saturating_sub(before) < 128 * 1024,
        "RSS grew {} KiB over 45 panicking calls",
        after.saturating_sub(before)
      );
    }
  }

  #[test]
  fn worker_panic_returns_err_instead_of_crashing_caller() {
    let _pool = pool_to_myself();
    let err =
      on_worker::<()>(|| panic!("boom in worker")).expect_err("worker panic should surface as Err");
    assert!(
      err.contains("latexml worker thread panicked: boom in worker"),
      "unexpected panic error: {err}"
    );
  }

  #[test]
  fn core_failure_preserves_conversion_log() {
    let response = ConversionResponse {
      result:       None,
      log:          "Fatal:foo:bar detailed diagnostic".to_string(),
      status:       "Fatal".to_string(),
      status_code:  3,
      handoff_file: None,
    };
    let err = core_result_xml(response, "conversion failed before post-processing")
      .expect_err("missing XML is an Err");
    assert!(
      err.contains("conversion failed before post-processing"),
      "{err}"
    );
    assert!(err.contains("Fatal:foo:bar detailed diagnostic"), "{err}");
  }
}
