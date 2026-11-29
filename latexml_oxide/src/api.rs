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
//! binary — so deeply nested math can't overflow the 8 MiB default stack. The
//! calling thread blocks until the result is back. Workers are pooled: a call
//! takes an idle worker or starts one, so calls made from several threads at once
//! convert in parallel, one worker each, and the pool grows to the most calls ever
//! made at once (idle workers stay parked for the life of the process). After each
//! call the worker's engine is reset
//! ([`reset_thread_engine`](latexml_core::reset_thread_engine)): no definition,
//! counter or cache of one call reaches the next, and an idle worker holds one
//! empty engine (~36 MB of heap) — the engine's per-thread roots do **not** run
//! destructors at thread exit, so a thread per call would leak that per call. A
//! call that panics returns `Err`, and its worker exits. The standard package +
//! contrib binding-dispatch chain is wired for you.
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

/// The idle workers, each waiting on its channel for a job, and the process they belong to. A call takes one or
/// spawns one, so calls made in parallel run in parallel, and the pool grows to the most calls ever made at once. A
/// forked child (another process id) has none of its parent's threads: it starts an empty pool.
static IDLE_WORKERS: Mutex<(u32, Vec<mpsc::Sender<Job>>)> = Mutex::new((0, Vec::new()));

/// This process's idle workers.
fn idle_workers() -> MutexGuard<'static, (u32, Vec<mpsc::Sender<Job>>)> {
  let mut idle = IDLE_WORKERS.lock().unwrap_or_else(PoisonError::into_inner);
  let pid = std::process::id();
  if idle.0 != pid {
    *idle = (pid, Vec::new());
  }
  idle
}

/// Run `job` on a 256 MiB-stack engine worker thread (as `latexml_oxide::main` converts), then reset the
/// thread-local engine (also when `job` panics), and return `job`'s result. Workers are reused: the engine's
/// per-thread roots are leaked statics that a thread exit does not free (`latexml_core::reset_thread_engine`), so a
/// thread per call grew a long-lived host by ~36 MB per call; a reused worker keeps one reset engine. A job that panics
/// returns `Err` and its worker exits instead of taking the next job; a worker whose reset cannot give its symbol
/// constants back (`reset_thread_engine` returns `false`) exits too.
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
    // The engine and package crates' per-conversion state (cleared at a session's start, `initialize_session`) holds
    // symbols too: cleared before the arena goes, so an idle worker keeps none of it.
    let reset = panic::catch_unwind(|| {
      latexml_engine::reset_conversion_state();
      latexml_package::reset_conversion_state();
      latexml_core::reset_thread_engine()
    });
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
    let idle = idle_workers().1.pop();
    match idle {
      // A worker that exited left its sender behind: the job comes back, try the next.
      Some(worker) => match worker.send(job.take().expect("the job is sent once")) {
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

/// Start a worker on `first`. It builds its engine roots before any job ([`latexml_core::init_thread_engine`], which
/// makes its resets reusable), then runs jobs, returning to the idle list after each while they allow it.
fn spawn_worker(first: Job) -> Result<(), String> {
  let (job_tx, job_rx) = mpsc::channel::<Job>();
  std::thread::Builder::new()
    .name("latexml-api".to_string())
    .stack_size(256 * 1024 * 1024)
    .spawn(move || {
      latexml_core::init_thread_engine();
      let mut next = Some(first);
      while let Some(job) = next.take() {
        let (reusable, deliver) = job();
        if reusable {
          idle_workers().1.push(job_tx.clone());
        }
        deliver();
        if !reusable {
          return;
        }
        next = job_rx.recv().ok();
      }
    })
    .map(drop)
    .map_err(|e| format!("failed to spawn latexml worker thread: {e}"))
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
  use super::*;

  const DOC: &str = r"\documentclass{article}\begin{document}Hello \(x^2\)\end{document}";

  #[test]
  fn xml_conversion_returns_content() {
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
    const CALLS: usize = 60;
    let mut threads = std::collections::HashSet::new();
    let mut rss_after_warm_up = None;
    for call in 0..CALLS {
      let (xml, thread) =
        on_worker(|| Ok((xml_job(DOC)?, std::thread::current().id()))).expect("a conversion");
      assert!(xml.contains("Hello"), "{xml}");
      threads.insert(thread);
      if call == 9 {
        rss_after_warm_up = latexml_core::watchdog::process_rss_kb();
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

  #[test]
  fn worker_panic_returns_err_instead_of_crashing_caller() {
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
