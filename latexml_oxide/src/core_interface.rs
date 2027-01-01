use std::{path::Path, rc::Rc, sync::LazyLock};

// Top-level macro re-exports.
use latexml_core::{CharToken, Core, Debug, Error, Explode, Fatal, T_CS, T_SPACE, fatal, map, s};
use latexml_core::{
  common::{
    DigestionMode, arena,
    error::{self, ErrorTarget, Result, emit_info, emit_warn, note_begin, note_end},
    model,
    store::Stored,
    xml::own_xml_options,
  },
  definition::{Definition, ExpansionBody, expandable::Expandable},
  digested::Digested,
  document::Document,
  gullet,
  list::List,
  pin,
  rewrite::{Rewrite, RewriteOptions},
  state::{self, Scope},
  stomach,
  token::Token,
  tokens::Tokens,
  util::pathname,
};
use latexml_math_parser::MathParser;
use libxml::error::XmlErrorLevel;
use regex::Regex;
use rustc_hash::FxHashMap as HashMap;

pub(crate) mod late_failure;
mod math_stop;
use math_stop::MathParsed;

// Process-once cached env var (see WISDOM #56 — getenv hot-path race).
static LATEXML_DUMP: LazyLock<Option<String>> =
  LazyLock::new(|| std::env::var("LATEXML_DUMP").ok());

/// The latexml-oxide version exposed to bindings as the state value
/// `LATEXML_VERSION` — the Rust analog of Perl's `$LaTeXML::VERSION`. This is
/// **our own** crate version (`latexml_oxide`), not the emulated Perl LaTeXML's,
/// rendered as a bare `X.Y.Z`: Cargo's `_MAJOR`/`_MINOR`/`_PATCH` components drop
/// any `-rc`/pre-release suffix, so a version-gate parser (BookML's `.ltxml`
/// check or the XSLT `b:version-leq`) sees three integer parts. `latexml_contrib`
/// and `latexml_post` can't read this crate's version directly (reverse dep), so
/// it is injected via state at session init and read back where needed.
pub const LATEXML_VERSION: &str = concat!(
  env!("CARGO_PKG_VERSION_MAJOR"),
  ".",
  env!("CARGO_PKG_VERSION_MINOR"),
  ".",
  env!("CARGO_PKG_VERSION_PATCH"),
);
use latexml_package::prelude::{
  InputDefinitionOptions, InputOptions, input_content, input_definitions,
};

/// Perl `Core.pm` L272 `s/^\[([^\]]*)\]//` — the preload option bracket, which
/// comes at the *front* of the spec (`[twocolumn,11pt]article.cls`).
static LATEX_OPTION_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^\[([^\]]*)\]").unwrap());

// Regex for parsing DefMathRewrite calls from .latexml files
// Matches: DefMathRewrite( ... );
static DEF_MATH_REWRITE_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?s)DefMathRewrite\(([^;]+)\);").unwrap());
// Key-value patterns within DefMathRewrite
static SCOPE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"scope\s*=>\s*'([^']+)'").unwrap());
static MATCH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"match\s*=>\s*'([^']*)'").unwrap());
static ROLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"role\s*=>\s*'([^']+)'").unwrap());
static NAME_ATTR_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?:^|,)\s*name\s*=>\s*'([^']*)'").unwrap());
static MEANING_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"meaning\s*=>\s*'([^']*)'").unwrap());

#[derive(Default)]
pub struct DigestionOptions {
  pub mode:         Option<DigestionMode>,
  pub noinitialize: Option<bool>,
  pub preamble:     Option<String>,
  pub postamble:    Option<String>,
}

/// What `DigestionAPI::digest_adaptive` produced: the whole eager box list, or a
/// finished streamed document when the run crossed the spill watermark.
pub enum AdaptiveOutcome {
  Eager(Digested),
  /// Boxed: a `Document` is large next to the `Rc` handle (clippy
  /// `large_enum_variant`).
  Streamed(Box<Document>),
}

pub trait DigestionAPI {
  fn initialize_singletons(&mut self, preloads: Vec<String>) -> Result<()>;
  fn digest(
    &mut self,
    request: String,
    preamble: Option<String>,
    postamble: Option<String>,
    mode: Option<DigestionMode>,
    no_init: bool,
  ) -> Result<Digested>;
  fn digest_setup(
    &mut self,
    request: String,
    preamble: Option<String>,
    postamble: Option<String>,
    mode: Option<DigestionMode>,
  ) -> Result<String>;
  fn digest_file(&mut self, request: String, options: DigestionOptions) -> Result<Digested>;
  fn digest_internal(&mut self) -> Result<Digested>; // used to be "finishDigestion"
  /// Eager digestion that turns into streaming pass 1 at an RSS-driven yield
  /// seam (single pass, bounded memory) instead of restarting from the top;
  /// a document that never crosses the spill watermark comes back whole as
  /// `AdaptiveOutcome::Eager`.
  fn digest_adaptive(
    &mut self,
    request: String,
    preamble: Option<String>,
    postamble: Option<String>,
    mode: Option<DigestionMode>,
    transition_budget: usize,
  ) -> Result<AdaptiveOutcome>;
  /// Streaming front half (spill store, deferred root, yield knobs); returns
  /// the fragment index. See the `Core` impl.
  fn stream_setup(
    &mut self,
    document: &mut Document,
    budget: usize,
  ) -> Result<latexml_core::sxml::FragmentIndex>;
  /// Streaming pass 1 (digest → absorb → spill at legal seams), optionally
  /// seeded with already-digested bodies; returns whether the memory budget or
  /// the deadline stopped it (the cheap partial).
  fn stream_pass1(
    &mut self,
    document: &mut Document,
    index: &mut latexml_core::sxml::FragmentIndex,
    seed: Option<Vec<Digested>>,
  ) -> Result<bool>;
  /// Streaming tail: root hooks, pass 2 over the spilled segments, finalize.
  fn stream_finish(
    &mut self,
    document: Document,
    index: latexml_core::sxml::FragmentIndex,
    cheap_partial: bool,
    phase_clock: std::time::Instant,
  ) -> Result<Document>;
  fn stream_finish_phases(
    &mut self,
    document: &mut Document,
    index: latexml_core::sxml::FragmentIndex,
    cheap_partial: bool,
    phase_clock: std::time::Instant,
  ) -> Result<()>;
  fn convert_file(&mut self, filepath: String) -> Result<Document>;
  /// Streaming (fragmented) conversion: interleaved digest→build with
  /// spill-to-disk, a streaming pass 2, and placeholder-spliced assembly.
  /// The Perl-parity eager path is `digest` + `convert_document`; this is the
  /// sanctioned bounded-memory divergence (OXIDIZED_DESIGN), activated only
  /// via `Config::streaming`.
  fn convert_streaming(
    &mut self,
    request: String,
    preamble: Option<String>,
    postamble: Option<String>,
    mode: Option<DigestionMode>,
    budget: usize,
  ) -> Result<Document>;
  fn convert_document(&mut self, digested: Digested) -> Result<Document>;
  // Mocks
  /// Load preamble content. Perl: Core.pm loadPreamble
  fn load_preamble(&mut self, preamble: String) {
    let content = if preamble == "standard_preamble.tex" {
      "literal:\\documentclass{article}\\begin{document}".to_string()
    } else {
      preamble
    };
    input_content(&content, InputOptions::default()).ok();
  }
  /// Load postamble content. Perl: Core.pm loadPostamble
  fn load_postamble(&mut self, postamble: String) {
    let content = if postamble == "standard_postamble.tex" {
      "literal:\\end{document}".to_string()
    } else {
      postamble
    };
    input_content(&content, InputOptions::default()).ok();
  }
}

/// Parse a preload spec into `(name, ext, options)`.
///
/// Mirrors Perl `Core.pm:initializeState` (regexes
/// `s/^\[([^\]]*)\]//` then `s/\.(\w+)$//`): the option bracket
/// comes at the *front*, e.g. `[ids,mathlexemes]latexml.sty`.
/// Defaults to `ext = "sty"` when the spec has no `.<ext>` suffix.
pub(crate) fn parse_preload_spec(preload: &str) -> (String, String, Vec<String>) {
  let (base, options) = match preload
    .strip_prefix('[')
    .and_then(|rest| rest.find(']').map(|end| (&rest[..end], &rest[end + 1..])))
  {
    Some((opts_str, rest)) => {
      let opts: Vec<String> = opts_str
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
      (rest.to_string(), opts)
    },
    None => (preload.to_string(), vec![]),
  };
  let (name, ext) = match base.rfind('.') {
    Some(pos) => (base[..pos].to_string(), base[pos + 1..].to_string()),
    None => (base.clone(), String::from("sty")),
  };
  (name, ext, options)
}

/// One guarded digestion step: `digest_next_body(None)` under the salvage
/// policy `digest_internal` has always applied (extracted verbatim so the
/// eager loop and the streaming driver share ONE policy). `Ok(true)` =
/// continue; `Ok(false)` = a Fatal was recovered (announced + latched, boxes
/// salvaged) and digestion must stop; `Err` = a resource fatal that must not
/// be recovered.
/// Can we create files in `dir`? Probes by creating and removing a uniquely
/// named entry — the only answer that is true for the actual operation, since
/// permission bits, read-only mounts, and full filesystems all present
/// differently and `metadata().permissions()` sees none of them reliably.
fn dir_is_writable(dir: &Path) -> bool {
  let probe = dir.join(format!(".latexml-writable-{}", std::process::id()));
  match std::fs::File::create(&probe) {
    Ok(_) => {
      let _ = std::fs::remove_file(&probe);
      true
    },
    Err(_) => false,
  }
}

/// Diagnostic (`LXML_TRACE_FRAGMENT_RC`): after a fragment is absorbed, every
/// box in it should be referenced by the fragment alone (plus `node_boxes`,
/// which the streaming sweep drops). Report the boxes with extra holders, by
/// kind and depth, so a retention can be attributed.
fn trace_fragment_holders(boxes: &[Digested]) {
  use latexml_core::digested::DigestedData;
  fn walk(
    d: &Digested,
    depth: usize,
    expected: usize,
    out: &mut Vec<String>,
    seen: &mut rustc_hash::FxHashSet<usize>,
  ) {
    // A whatsit reaches its content through an argument AND a property (the
    // same handle twice): visit each allocation once, or the walk is
    // exponential in the nesting depth.
    if !seen.insert(d.as_ptr() as usize) {
      return;
    }
    let (kind, extra) = match d.data() {
      DigestedData::TBox(_) => ("TBox", String::new()),
      DigestedData::List(l) => ("List", format!(" n={}", l.borrow().boxes.len())),
      DigestedData::Whatsit(w) => ("Whatsit", format!(" {}", w.borrow().definition.get_cs())),
      DigestedData::Alignment(_) => ("Alignment", String::new()),
      _ => ("other", String::new()),
    };
    let rc = d.strong_count();
    if rc > expected && out.len() < 40 {
      out.push(format!(
        "  depth {depth} rc {rc} (expected {expected}) {kind}{extra}"
      ));
    }
    match d.data() {
      DigestedData::List(l) => {
        for c in &l.borrow().boxes {
          walk(c, depth + 1, 1, out, seen);
        }
      },
      DigestedData::Whatsit(w) => {
        let w = w.borrow();
        for a in w.args.iter().flatten() {
          walk(a, depth + 1, 1, out, seen);
        }
        for (_, v) in w.properties.iter() {
          if let Stored::Digested(c) = v {
            walk(c, depth + 1, 1, out, seen);
          }
        }
      },
      _ => {},
    }
  }
  let mut out = Vec::new();
  let mut seen = rustc_hash::FxHashSet::default();
  for b in boxes {
    walk(b, 0, 1, &mut out, &mut seen);
  }
  eprintln!(
    "fragment holders: {} boxes walked, {} with extra holders",
    seen.len(),
    out.len()
  );
  for l in out {
    eprintln!("{l}");
  }
}

thread_local! {
  /// How many times `digest_setup` ran on this thread: the adaptive transition
  /// must digest ONCE (a from-scratch streaming restart runs it twice).
  static DIGEST_SETUP_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// See `DIGEST_SETUP_COUNT`.
pub fn digest_setup_count() -> usize { DIGEST_SETUP_COUNT.with(|c| c.get()) }

thread_local! {
  /// Perl `$$stomach{rescued_boxes}` (Common/Error.pm `hardYankProcessing`
  /// L336-338): the bodies digested before a resource Fatal, kept for the
  /// salvage pass that `finishDigestion` re-collects them from.
  static RESCUED_BOXES: std::cell::RefCell<Vec<Digested>> =
    const { std::cell::RefCell::new(Vec::new()) };
}

/// Release core TeX/LaTeX engine state before post-processing begins on large
/// or split documents, returning freed arena/state memory to the OS while
/// keeping end-of-run diagnostics (`REPORT`, `LOGGER`, `telemetry`, watchdog)
/// intact. See [`latexml_core::release_core_state_for_post`].
pub fn release_core_state_for_post() {
  RESCUED_BOXES.with(|r| r.borrow_mut().clear());
  latexml_core::release_core_state_for_post();
  latexml_engine::reset_conversion_state();
  latexml_package::reset_conversion_state();
  latexml_math_parser::reset_conversion_notices();
  crate::heap_trim::release_free_heap();
}

/// Perl `hardYankProcessing` (Common/Error.pm L320-348): after a Fatal there
/// is nothing left to do in the main processing — rescue the digested bodies
/// and reset the gullet (pushback, mouth stack, mouth), so the salvage
/// `digest_internal` re-collects the rescue and reads NO further input. Until
/// this existed the salvage pass kept reading the live mouth past the Fatal:
/// jlreq's `PushbackLimit` fired inside the class, then luatexja and the whole
/// body were converted with every Error record muted by the post-Fatal latch
/// (asternote, hideanswer-doc, inlinelabel, jpnedumathsymbols-doc: 8 of 22
/// undefined macros tallied with no `Error:` line — diagnostics audit
/// 2026-09-20). Perl also `\relax`es the busy token; with the input gone the
/// loop cannot resume, so that step is not needed here.
fn hard_yank_processing(boxes: Vec<Digested>) {
  RESCUED_BOXES.with(|r| *r.borrow_mut() = boxes);
  gullet::flush();
  // (Perl's `hardYankProcessing` empties the token stack too, Common/Error.pm:329: a re-raised resource Fatal —
  // `Timeout:Convert`, the RSS fuse, `TokenLimit`, `PushbackLimit` — is salvaged and built, and a stale stack would
  // fail that build's first push as a ghost recursion Fatal, as the recovery arms' clear guards against (2410.07647,
  // 2105.02599; review rev131fix finding 1). The recursion Fatal's message already holds its stack, stomach.rs.)
  stomach::clear_token_stack();
}

fn digest_step_guarded(boxes: &mut Vec<Digested>) -> Result<bool> {
  match stomach::digest_next_body(None) {
    Ok(next_bodies) => {
      boxes.extend(next_bodies);
      Ok(true)
    },
    Err(e) => finish_digestion_fatal(e, boxes).map(|()| false),
  }
}

/// A Fatal that ended digestion: logged and latched, the boxes of every pending level added to `boxes` (Perl's
/// `hardYankProcessing` rescues the innermost `@LaTeXML::LIST`, Common/Error.pm:336-338, and `finishDigestion` builds
/// it, LaTeXML.pm:251-259; OD #251); the input after it stays unread. `Err` re-raises a resource Fatal.
/// Shared by every digestion loop: the eager steps, a Fatal stashed in the last step, streaming pass 1.
fn finish_digestion_fatal(e: Error, boxes: &mut Vec<Digested>) -> Result<()> {
  use latexml_core::common::error::ErrorCategory;
  // (the digestion's end takes the resource Fatal its raise stashed, `error::record_last_fatal`: handled here, the
  // build does not raise it again)
  stomach::take_stashed_resource_fatal();
  // A streaming-restart stop is not a failure: the CLI reruns the document under --streaming (no salvage, no Fatal
  // line). The resource Fatals end the run where they fire (R35.A: a runaway paper fails loudly, never as an empty
  // document): the RSS fuse (`Timeout`-target `MemoryBudget`; the `Stomach`-target box ceilings below free their own
  // accumulation), the wall clock, the token and pushback limits.
  if matches!(e.category, ErrorCategory::StreamingRestart) {
    return Err(e);
  }
  if matches!(
    (&e.target, &e.category),
    (ErrorTarget::Timeout, ErrorCategory::MemoryBudget)
      | (ErrorTarget::Timeout, ErrorCategory::Convert)
      | (ErrorTarget::Timeout, ErrorCategory::TokenLimit)
      | (ErrorTarget::Timeout, ErrorCategory::PushbackLimit)
  ) {
    emit_warn(
      "recovery",
      "digest_internal",
      &format!(
        "digest_internal: resource failure ({:?}/{:?}) — not recovering",
        e.target, e.category
      ),
    );
    return Err(e);
  }
  // The Fatal's one line and its sticky status (`log_fatal` does both; a salvage never reclassifies the verdict, user
  // policy 2026-07-28; guards `101_fatal_salvages_partial_document`, `fatal_status_is_sticky_and_returns_1`).
  e.log_fatal();
  // (a latched error cap is this Fatal's or came before it: the build of what is kept raises it no more, where every
  // `Error!` past the cap returned it and stopped the build at its first dropped Error, 2203.12624)
  error::spend_too_many_errors();
  // (the tokens the failed invocations left on the stack go, as Perl's `hardYankProcessing` empties it for every
  // Fatal: left there, the next digestion — the build's — failed its first push, 2410.07647, 2105.02599)
  stomach::clear_token_stack();
  // What the failed body digested is kept (a `document` environment is one body: without it a Fatal anywhere in the
  // body wrote a 39-byte document; 2508.07407, ar5iv #556), with two exceptions:
  // - the stomach's runaway guards drop the innermost level, the 50k-box repeating window, and keep the outer ones;
  // - the token-loop guards (`Timeout:Recursion`, the mouth's input nesting) keep nothing: on 2605.25400 the salvage
  //   revived the poisoned loop in the build, an 8.7 s Fatal became a 2 m 12 s timeout writing a zero-byte file.
  // `TooManyErrors`, `Timeout:IfLimit` (2006.14937's 24 `.pgf` figures), `Mouth:EoF`, a binding's Fatal and every
  // other one keep it all; `salvage_pending_box_lists` still refuses a salvage that is itself runaway output.
  let drop_innermost = match (&e.target, &e.category) {
    (ErrorTarget::Stomach, ErrorCategory::Recursion | ErrorCategory::MemoryBudget) => Some(true),
    (ErrorTarget::Timeout | ErrorTarget::Mouth, ErrorCategory::Recursion) => None,
    _ => Some(false),
  };
  // What is kept still has to be built and finished, the `Timeout:Recursion` that keeps nothing too: the fragments a
  // streamed reading absorbed before it are finished.
  take_the_latch_of_a_kept_document(&e);
  if let Some(drop_innermost) = drop_innermost {
    let (salvaged, closed) = stomach::salvage_pending_box_lists(drop_innermost);
    if !salvaged.is_empty() {
      emit_info(
        "recovery",
        "digest_internal",
        &format!(
          "digest_internal: salvaged {} box(es) digested before the fatal, {closed} unfinished construct(s) closed",
          salvaged.len()
        ),
      );
      boxes.extend(salvaged);
    }
  }
  Ok(())
}

/// The Fatal `e` is announced and the document kept is finished (pass 2, rewrites, math parsing), so it leaves the
/// latch the math parser reads a resource Fatal from (`error::take_last_resource_fatal`): left there, the first formula
/// a semantic action rejected took it for its own and the run ended with no document (a streamed `Timeout:Recursion`
/// after an absorbed section). `resource_fatal_latched` stays set. Those phases read tokens and expand conditionals
/// (math parsing once a formula's first reading is rejected, a rewrite, a constructor), so a spent `IfLimit` or token
/// limit gets its budget afresh, the limit kept: a loop they re-enter still ends there. (The fuse and the deadline keep
/// the cheap partial, `takes_the_cheap_partial`; the pushback limit's runaway goes with the input, `gullet::flush`.)
/// Shared by the digestion's end and the eager and streamed builds.
fn take_the_latch_of_a_kept_document(e: &Error) {
  use latexml_core::common::error::ErrorCategory;
  error::take_last_resource_fatal();
  if matches!(e.category, ErrorCategory::IfLimit) && state::if_limit() > 0 {
    state::set_if_limit(state::if_count() + state::if_limit());
  }
  // (a spent limit, whichever Fatal kept the document: a binding's own Fatal after it caught the limit's)
  gullet::renew_spent_token_budget();
}

/// Whether a Fatal stops streaming with the cheap partial: the RSS fuse, where every further phase allocates at the
/// ceiling, and the deadline, past which the wall-clock watchdog ends the process within a poll (watchdog.rs `run`)
/// and a finished document is never written. A loop limit's or a binding's Fatal is finished as any document is
/// (DG 2026-12-18, OXIDIZED_DESIGN_DIVERGENCES #1326).
fn takes_the_cheap_partial(e: &Error) -> bool {
  use latexml_core::common::error::ErrorCategory;
  matches!(
    (&e.target, &e.category),
    (
      ErrorTarget::Timeout,
      ErrorCategory::MemoryBudget | ErrorCategory::Convert
    )
  )
}

/// The document head shared by the eager and streaming paths: a fresh
/// [`Document`] with the schema model loaded and the preload PIs inserted
/// (the front half of `convert_document`, extracted verbatim).
fn build_document_head(preloads: &[String]) -> Result<Document> {
  // (no `d`-token evidence carries over from an earlier document on this thread)
  latexml_math_parser::clear_differential_evidence();
  let mut document = Document::new();
  {
    // TODO: Can we disentangle the ownership to avoid the clone?
    let paths_stored = state::get_search_paths();
    let schema_paths = paths_stored
      .iter()
      .map(String::as_str)
      .collect::<Vec<&str>>();
    let default_model_load = model::with_schema_data(|schema_opt| match schema_opt {
      None => true,
      Some(v) => v.last() == Some(&pin!("LaTeXML")),
    });
    if default_model_load {
      // Compile-time load of model AND indirect model. Single
      // shared instantiation lives at `crate::load_latexml_default_model`
      // so LTO can keep exactly one `_ModelLoader::build_model` in
      // the final binary (~600 KiB per copy otherwise).
      crate::load_latexml_default_model();
    } else {
      // Eager-load at runtime
      model::load_schema(schema_paths.as_slice())?; // If needed?
    }
    if state::has_search_paths() {
      {
        if state::lookup_bool("INCLUDE_COMMENTS") {
          let paths_string = state::with_search_paths(|paths| {
            paths
              .iter()
              .map(String::as_str)
              .collect::<Vec<&str>>()
              .join(",")
          });
          let attributes = map! {s!("searchpaths") => paths_string};
          document.insert_pi("latexml", Some(attributes))?;
        }
      }
    }
  }

  for preload in preloads {
    if preload.ends_with(".pool") {
      continue;
    }
    // Perl `Core.pm` L268-277 rewrites `$preload` IN PLACE with `s///`, so
    // the option bracket and the `.cls`/`.sty` suffix are gone from the
    // string that becomes the attribute value, and the captured options ride
    // along as a second attribute. `Regex::replace_all` RETURNS a new string
    // rather than mutating its input, so discarding the result — as this loop
    // did until 2026-07-29 — stripped nothing at all:
    // `--preload=[twocolumn,11pt]article.cls` emitted
    // `<?latexml class="[twocolumn,11pt]article.cls"?>` where Perl emits
    // `<?latexml class="article" options="twocolumn,11pt"?>`.
    //
    // Deliberately NOT routed through `parse_preload_spec` above: that
    // splits on the LAST `.` and so would also eat a non-package extension
    // (`--preload=mystyle.tex` -> `package="mystyle"`), while Perl strips
    // only the two literal suffixes and leaves anything else attached. It
    // also trims/drops empty options, where Perl passes `$1` verbatim.
    let mut spec: &str = preload;
    let mut options: &str = "";
    if let Some(bracket) = LATEX_OPTION_REGEX.captures(spec) {
      options = bracket.get(1).map_or("", |m| m.as_str());
      spec = &spec[bracket.get(0).map_or(0, |m| m.end())..];
    }
    let mut attributes: HashMap<String, String> = HashMap::default();
    // Perl's `($options ? (options => $options) : ())`: an empty bracket
    // (`[]name.sty`) is falsy, so it contributes no attribute at all.
    if !options.is_empty() {
      attributes.insert(s!("options"), options.to_string());
    }
    if let Some(class) = spec.strip_suffix(".cls") {
      attributes.insert(s!("class"), class.to_string());
    } else {
      attributes.insert(
        s!("package"),
        spec.strip_suffix(".sty").unwrap_or(spec).to_string(),
      );
    }
    document.insert_pi("latexml", Some(attributes))?;
  }
  Ok(document)
}

/// The `ltx:document` close that `\lx@finalize@document` defers when `\end{document}` abandoned
/// open groups or environments (sect02.rs; tex.web §1335): its whatsit may have been built inside
/// the innermost one's body, before the constructors around it closed their elements, so the close
/// waits until the whole document is absorbed. Every element still open then closes with
/// `ltx:document` — their close-time hooks run: the bibliography heading absorption (repros
/// boxes-groups/abandoned_document_close_runs_bibliography_hooks, …_invents_no_bibliography_title),
/// the empty-para prune (jpnedumathsymbols-doc), the `ltx:p` whitespace trim (tikz-optics), the
/// late id hook — with an Info line, not a Warning, the abandonment having been reported already.
fn close_abandoned_document(document: &mut Document) -> Result<()> {
  if state::lookup_bool("lx@end@document@abandoned") {
    document.close_abandoned_element("ltx:document")?;
  }
  Ok(())
}

/// Load the source-adjacent `.latexml` rewrite-rules file, if present.
/// Perl does this during initialization; we do it post-build so the rules can
/// compile against the built document. Extracted so the streaming path can
/// load rules BEFORE its pass 2 (fragments must see the complete rule set)
/// without `finish_document` loading them a second time.
fn load_source_latexml_rules() {
  // Load .latexml file if it exists alongside the source .tex file.
  // Perl does this automatically during initialization; we do it post-build
  // so the rewrite rules can be compiled against the built document.
  if let Some(Stored::String(source_sym)) = state::lookup_value("SOURCEFILE") {
    let source_path = arena::with(source_sym, |s| s.to_string());
    // Replace .tex extension with .latexml
    let latexml_path = if source_path.ends_with(".tex") {
      source_path.replace(".tex", ".latexml")
    } else {
      format!("{}.latexml", source_path)
    };
    // (a confined conversion reads it only where its roots admit it, OXIDIZED_DESIGN_DIVERGENCES #1183)
    if !pathname::read_allowed(&latexml_path) {
      if pathname::refused_exists(&latexml_path) {
        pathname::refuse(&latexml_path);
      }
    } else if Path::new(&latexml_path).exists() {
      let _ = load_latexml_file(&latexml_path);
    }
  }
}

/// The whole-document tail shared by both paths: rewrites, `\lxDeclare`
/// application, math parsing, finalize, XMTok-id cleanup (the back half of
/// `convert_document`, extracted verbatim). In streaming mode this runs on
/// the live SPINE — spilled fragments received the same phases fragment-by-
/// fragment in `streaming_pass2` beforehand.
fn finish_document(document: &mut Document) -> Result<()> {
  let finished = finish_document_phases(document);
  // (the core's end: a Fatal stashed past its last step is logged and counted, and post never raises it, as Perl
  // post-processes the document after a core `die`, LaTeXML.pm:277-283, 327-336)
  stomach::take_stashed_fatal();
  finished
}

fn finish_document_phases(document: &mut Document) -> Result<()> {
  // Every reference is built (forward ones too, the eager and streaming paths alike): the diagnostics a held tag
  // deferred (an `\autoref` name, ruling 7e) are raised for the tags a reference prints.
  // (every held tag is tied to its owner's labels first, which a panel got after it closed, `settle_held_tags`)
  if let Some(root) = document.get_document().get_root_element() {
    latexml_engine::latex_constructs::settle_held_tags(document, &root);
    // (a `\cref` list's later types name themselves before their held diagnostics are replayed)
    latexml_engine::latex_constructs::settle_cref_lists(document, &root)?;
  }
  latexml_core::util::logger::settled_empty_held_tags();
  latexml_core::util::logger::replay_shown_deferred();
  // Lines of nothing but float-boxes give way to their floats (57g), once the document is built;
  // spilled streaming segments get the same pass in `streaming_pass2`.
  if let Some(root) = document.get_document().get_root_element() {
    latexml_engine::latex_constructs::settle_float_paragraphs(document, &root)?;
  }
  let has_rewrites = state::has_value("DOCUMENT_REWRITE_RULES");
  late_failure::injected("rewriting")?;
  if has_rewrites {
    let _gp_rewrite = latexml_core::telemetry::phase(latexml_core::telemetry::Phase::Rewrite);
    note_begin("Rewriting");
    document.mark_xmnode_visibility()?;
    document.load_labels_for_rewrite()?;
    // TODO: What is the right way to do rewrites in a daemon-safe manner?
    if let Some(Stored::VecDequeStored(rules)) = state::remove_value("DOCUMENT_REWRITE_RULES")
      && let Some(root) = document.get_document().get_root_element()
    {
      apply_rewrite_rules(document, rules, &root)?;
    }
    note_end("Rewriting");
  }

  // Apply \lxDeclare declarations: set roles/names/meanings on matching XMTok elements.
  // Must run BEFORE math parsing so the parser sees the updated roles.
  apply_lx_declarations(document);

  if !state::get_nomathparse_flag() {
    // Telemetry: count formulae and time the whole Marpa parse pass.
    // Per-formula bucket histogram requires per-call instrumentation
    // inside latexml_math_parser::parser::parse_math; deferred.
    let xmath_count = document.findnodes("//ltx:XMath", None).len() as u32;
    // ADD, not set: `finish_document` runs on the streaming SPINE *after*
    // `streaming_pass2` has already counted every spilled fragment's formulae,
    // so a plain `set` here would clobber the segment tallies and report only
    // the spine's own — near zero on a document that spilled most of itself.
    // Eager is unaffected: the counter starts at 0 and this runs once.
    latexml_core::telemetry::add_formulae(xmath_count);
    let _gp = latexml_core::telemetry::phase(latexml_core::telemetry::Phase::MathParse);
    let _budget = stomach::time_budget::budget_math(document);
    let mut parser = MathParser::default();
    // (no rerun under --streaming once the document is built: this phase never stopped at the watermark)
    stomach::set_streaming_restart_watermark(None);
    let parsed = parser.parse_math(document);
    // (the spine, or the eager document, is the last parse of the conversion)
    latexml_math_parser::clear_differential_evidence();
    if math_stop::keep_the_document(parsed)? == MathParsed::OutOfTime {
      return Ok(());
    }
    drop(_gp);
    // Post-parse: mark failed XMath nodes as unparsed.
    // The parser's parse_kludge already handles OPEN/CLOSE wrapping + script attachment
    // (parse_kludgeScripts_rec), so we only need to add the unparsed CSS class here.
    if !parser.failed_xmath_ids.is_empty() {
      for mut math_node in document.findnodes("descendant-or-self::ltx:Math[not(@text)]", None) {
        for xmath_child in document.findnodes("ltx:XMath", Some(&math_node)) {
          if parser.failed_xmath_ids.contains(&xmath_child.to_hashable()) {
            document.add_class(&mut math_node, "ltx_math_unparsed")?;
            break;
          }
        }
      }
    }
    // Renumber xml:ids inside parsed XMath subtrees to be sequential in document
    // order. The Marpa parser explores multiple parse alternatives, consuming ID
    // counter slots for pruned nodes. This pass reassigns IDs post-parse.
    renumber_math_ids(document);
    // Fill in \ltx@count@parses markers with actual parse tree counts.
    // Each marker is <ltx:text _parsetrees_marker="true">0</ltx:text>.
    // Find the preceding ltx:Math[@_parsetrees] and copy the count.
    let markers = document
      .find_elements(|n| n.get_attribute_no_ns("_parsetrees_marker").as_deref() == Some("true"));
    for mut marker in markers {
      let count = {
        let preceding = document.findnodes("preceding::ltx:Math[@_parsetrees][1]", Some(&marker));
        preceding
          .into_iter()
          .last()
          .and_then(|m| m.get_attribute("_parsetrees"))
          .unwrap_or_else(|| "0".to_string())
      };
      // Replace the text content with the actual count
      for mut child in marker.get_child_nodes() {
        child.unlink_node();
      }
      let _ = marker.append_text(&count);
      // Remove the marker attribute
      let _ = marker.remove_attribute("_parsetrees_marker");
    }
  }

  // #683 (xworld21): persist NOMINAL_FONT_SIZE as a
  // `<?latexml nominal-font-size="X"?>` processing instruction when it differs
  // from the 10pt default, so post-processing can size font-relative (em)
  // external SVGs correctly (an `em` is `NOMINAL_FONT_SIZE`pt, not always 10pt).
  // Perl does not emit this — NOMINAL_FONT_SIZE is digestion-only (`DEFSIZE`),
  // so this is beyond-Perl. Only a0poster (25), the NNpt class options, and
  // BookML move it off 10, so a normal document's output stays byte-identical
  // (no new PI). `insert_pi` places it before the root, alongside the other
  // `<?latexml …?>` metadata PIs (class/package/graphicspath).
  if let Some(nominal) = state::lookup_float("NOMINAL_FONT_SIZE")
    && (nominal.0 - 10.0).abs() > 1e-6
  {
    let mut attrs = HashMap::default();
    attrs.insert(String::from("nominal-font-size"), nominal.0.to_string());
    document.insert_pi("latexml", Some(attrs))?;
  }

  note_begin("Finalizing");
  late_failure::injected("finalizing")?;
  document.finalize()?;
  note_end("Finalizing");
  // Perl core produces role="UNKNOWN" for single-letter math tokens.
  // Per-document .latexml files set role="ID" via DefMathRewrite BEFORE parsing.
  // We do NOT apply a blanket conversion — roles are set by rewrite rules only.
  // Cleanup unreferenced xml:ids on XMTok elements generated by the math parser.
  // Must run after finalize (which includes prune_xmduals that may transfer ids).
  document.cleanup_unreferenced_xmtok_ids();
  Ok(())
}

/// Whether pass 1 ended with the cheap partial: a failure of its own does (a segment the disk has no room for), as the
/// memory budget and the deadline do. What it built, and spilled before, is kept.
fn pass1_or_partial(cheap_partial: Result<bool>) -> bool {
  cheap_partial.unwrap_or_else(|e| {
    e.log_fatal();
    true
  })
}

/// Compile and invoke a set of `DefRewrite`/`DefMathRewrite` rules against
/// `root` (extracted verbatim from the eager Rewriting phase). The streaming
/// pass 2 calls this once per FRAGMENT with a snapshot of the rule set — the
/// S2 census showed the production corpus is subtree-local, so per-fragment
/// application is equivalent; `label:`-scoped rules resolve through the
/// fragment's `rewrite_labels`, then the document-wide
/// shared label map (`Document::rewrite_labels_shared`).
fn apply_rewrite_rules(
  document: &mut Document,
  rules: std::collections::VecDeque<Stored>,
  root: &libxml::tree::Node,
) -> Result<()> {
  // Step 1: copy the rules locally through Rc, to be able to invoke them with mutable
  // state. (TODO: obviously, this could be avoided if they never needed mutable
  // state. When do they?)
  let mut rewrites = Vec::new();
  for rule in rules {
    if let Stored::Rewrite(mut rewrite_rule) = rule {
      rewrite_rule.compile_clauses(document);
      rewrites.push(rewrite_rule);
    }
  }
  // 31 rules compiled for declare test; XPath matching issue prevents application
  // Step 2: invoke the rewrite rules
  // R35.D instrumentation: print per-rule timing if
  // LATEXML_REWRITE_TIMING=1. Logs BEFORE the rule runs so we can
  // identify the rule that hangs (the timeout watchdog kills
  // mid-rule otherwise).
  let trace_all = std::env::var_os("LATEXML_REWRITE_TIMING").is_some();
  let n_rules = rewrites.len();
  // Format rule diagnostics lazily (Audit F4): only allocate when tracing is
  // enabled or a rule actually exceeds the slow-rule threshold.
  let format_hint = |rewrite_rule: &Rewrite| -> String {
    let opts = &rewrite_rule.options;
    let mut xpath_hint = format!(
      "select={:?} xpath={:?} regexp={:?} scope={:?} label={:?} clauses={}",
      opts
        .select
        .as_deref()
        .map(|s| s.chars().take(60).collect::<String>()),
      opts
        .xpath
        .as_deref()
        .map(|s| s.chars().take(60).collect::<String>()),
      opts
        .regexp
        .as_deref()
        .map(|s| s.chars().take(60).collect::<String>()),
      opts.scope.as_ref().map(|_| "<scope>"),
      opts.label.as_deref(),
      rewrite_rule.clauses.len(),
    );
    for (ci, c) in rewrite_rule.clauses.iter().enumerate() {
      use std::fmt::Write;
      let _ = write!(
        xpath_hint,
        "\n    [{ci}] op={:?} pat={:?}",
        c.op,
        match &c.pattern {
          latexml_core::rewrite::RewritePattern::String(s) =>
            format!("Str({})", s.chars().take(120).collect::<String>()),
          latexml_core::rewrite::RewritePattern::Tokens(_) => "Tokens(..)".into(),
          latexml_core::rewrite::RewritePattern::Closure(_) => "Closure(..)".into(),
          latexml_core::rewrite::RewritePattern::NodeList(n) => format!("NodeList({})", n.len()),
          _ => "??".into(),
        }
      );
    }
    xpath_hint
  };
  for (idx, mut rewrite_rule) in rewrites.into_iter().enumerate() {
    if trace_all {
      eprintln!(
        "[rewrite-timing] rule #{}/{} START :: {}",
        idx,
        n_rules,
        format_hint(&rewrite_rule)
      );
      // Flush stderr so it appears even if the rule hangs
      use std::io::Write;
      let _ = std::io::stderr().flush();
    }
    let started = std::time::Instant::now();
    let invoked = rewrite_rule.invoke(document, root);
    // A rule's Fatal (its own, or a register getter's stashed one) ends the rewrites and keeps the document, as Perl
    // dies out of this loop (Core.pm:282-287) and post-processes the rescued one (LaTeXML.pm:277-283);
    // rhai-bindings/rewrite_fatal_keeps_the_document.tex
    if let Err(fatal) = invoked.and_then(|()| stomach::take_stashed_fatal().map_or(Ok(()), Err)) {
      if fatal.is_logged_fatal() && !matches!(fatal.target, ErrorTarget::Timeout) {
        return Ok(());
      }
      return Err(fatal);
    }
    let elapsed = started.elapsed();
    if trace_all {
      eprintln!(
        "[rewrite-timing] rule #{}/{} END {:.2?}",
        idx, n_rules, elapsed
      );
    } else if elapsed > std::time::Duration::from_secs(5) {
      latexml_core::Info!(
        "rewrite",
        "slow",
        s!(
          "rule #{}/{} took {:.2?} :: {}",
          idx,
          n_rules,
          elapsed,
          format_hint(&rewrite_rule)
        )
      );
    }
  }
  Ok(())
}

/// Absolute cap on the `node_boxes` growth that triggers a stale-entry sweep during
/// streaming pass 1 (default 50,000 entries). The sweep runs at the smaller of this
/// cap and an eighth of the size after the last sweep (at least 256), so
/// `LXML_NODE_BOXES_SWEEP=<n>` can only lower the gate (memory probes).
fn node_boxes_sweep_threshold() -> usize {
  static THRESHOLD: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
  *THRESHOLD.get_or_init(|| {
    std::env::var("LXML_NODE_BOXES_SWEEP")
      .ok()
      .and_then(|v| v.parse().ok())
      .unwrap_or(50_000)
  })
}

/// Streaming pass 2: give every spilled fragment the SAME whole-document tail
/// the spine gets — rewrites, `\lxDeclare`, math parsing, per-fragment
/// finalize — then store its final serialized text for the assembly splice.
/// Runs after digestion finished (so the rewrite-rule set is complete) and
/// before `finish_document` consumes the rules for the spine.
/// Root-level id counters (`_ID_counter_*` attrs) must run document-wide:
/// eager mints `id1..idN` across the whole document in one walk, so pass 2
/// seeds each fragment's parse wrapper with the counters carried out of the
/// previous one (`counters` in/out), and the caller seeds the spine's tail
/// from the final state (sweep witness tests/alignment/plainmath.tex, where
/// every fragment restarted at `id1`). `shared_labels` is the document-wide
/// label map scope labels resolve through; `root_id` joins every fragment's
/// ancestors, the root being an ancestor of every segment.
fn streaming_pass2(
  store: &mut latexml_core::sxml::SegmentStore,
  node_fonts: &rustc_hash::FxHashMap<u64, latexml_core::common::font::Font>,
  counters: &mut Vec<(String, String)>,
  anchors: &mut rustc_hash::FxHashMap<String, Vec<(String, String)>>,
  index: &latexml_core::sxml::FragmentIndex,
  shared_labels: Option<Rc<rustc_hash::FxHashMap<String, String>>>,
  root_id: Option<String>,
) -> Result<MathParsed> {
  use latexml_core::common::error::{ErrorCategory, ErrorData};
  // A non-consuming snapshot of the rules: `finish_document` will consume the
  // live entry for the spine afterwards.
  let rules_opt = match state::lookup_value("DOCUMENT_REWRITE_RULES") {
    Some(Stored::VecDequeStored(rules)) => Some(rules),
    _ => None,
  };
  let mut nomath = state::get_nomathparse_flag();
  // The segment each spilled anchor is in: its counters there continue what earlier segments minted under it.
  let mut anchors_in: rustc_hash::FxHashMap<u32, Vec<String>> = rustc_hash::FxHashMap::default();
  for id in anchors.keys() {
    if let Some(seg) = index.id_segment(id) {
      anchors_in.entry(seg.0).or_default().push(id.clone());
    }
  }
  let segments: Vec<_> = store.ids().collect();
  // The math grammar, built once and handed from each segment's parser to the next: rebuilding it
  // per segment cost ≈60 M instructions each, 253 segments on 2308.04512, 442 on circuitikzmanual.
  let mut math_grammar: Option<latexml_math_parser::MathGrammar> = None;
  // Rate-limited exactly like the pass-1 telemetry next door (see the
  // `is_power_of_two() || is_multiple_of(65536)` gate in `convert_streaming`):
  // the 131 MB witness spills 459,579 segments, and three ungated `info!` per
  // segment wrote 1.38 M lines — 44% of a 161 MB log — into the in-RAM
  // LOG_BUFFER that pass 1 exists to keep bounded. Dense at the start so short
  // runs and tests still see every line, logarithmic after, 64k floor.
  //
  // The ARGUMENTS must stay inside the gate, not just the macro: each probe
  // reads /proc/self/status, and the `parsed` line re-reads the whole segment
  // off disk purely to print its size.
  fn telemetry_due(n: usize) -> bool { n.is_power_of_two() || n.is_multiple_of(65536) }
  for (seg_idx, seg) in segments.into_iter().enumerate() {
    let due = telemetry_due(seg_idx + 1);
    if store.is_retired(seg) {
      // Inlined into an enclosing segment; its content is processed there.
      continue;
    }
    let meta = store.meta(seg)?.clone();
    // Segments are bounded (one spill run), so plain parsing is as bounded as
    // streaming — and unlike `xmlTextReaderExpand`, it does not mint the
    // libxml2 "default" namespace prefix for default-namespace content
    // (`append_clone`'s doc-comment records the same trap). The streaming
    // TextReader stays reserved for genuinely unbounded files (the post
    // half's pass A over the whole core XML).
    let wrapped = store.wrapped_segment(seg)?;
    let has_empty_text = wrapped.contains("_lx_empty_text");
    let (frag_xml, reports) = libxml::parser::Parser::default()
      .parse_string_with_diagnostics(&wrapped, own_xml_options())
      .map_err(|e| {
        Error::from(ErrorData {
          target:   ErrorTarget::Internal,
          category: ErrorCategory::Libxml,
          message:  s!("cannot re-parse staged segment {seg}: {e}"),
        })
      })?;
    drop(wrapped);
    if let Some(cut) = reports
      .into_iter()
      .find(|report| matches!(report.level, XmlErrorLevel::Fatal))
    {
      Error!(
        "libxml",
        "staged_segment",
        s!(
          "Part of the document may be lost, reading a section back from disk: {}",
          cut.message.unwrap_or_default().trim_end()
        )
      );
    }
    let mut out = String::new();
    {
      let mut frag = Document::from_xml_document(frag_xml, node_fonts.clone())?;
      if due {
        emit_info(
          "streaming",
          "progress",
          &format!(
            "streaming pass2: segment {seg} ({} KB) parsed; RSS ~{} MB",
            store.read_segment(seg).map(|t| t.len() / 1024).unwrap_or(0),
            latexml_core::watchdog::process_rss_kb().unwrap_or(0) / 1024,
          ),
        );
      }
      // A fragment re-emits the (nested) placeholders it contains; only the
      // final assembly resolves them.
      frag.literal_placeholders = true;
      // An ancestor-scoped rewrite covers the whole fragment (field docs).
      frag.fragment_ancestor_ids = meta.ancestors.iter().cloned().collect();
      // The root is every segment's ancestor, though its id — minted by the
      // late `GenerateID` hook, after the spills — is in no segment's record:
      // a bare `\label` before the first unit lands on it (1703.09326), and a
      // declaration scoped to that label covers the whole document.
      frag.fragment_ancestor_ids.extend(root_id.iter().cloned());
      // Judge the parse wrapper as the segment's REAL parent in schema
      // decisions (empty-`ltx:text` collapse etc.) — see the field docs.
      frag.fragment_parent_qname = meta.parent.as_deref().map(arena::pin);
      // Seed the wrapper root with the carried id counters of the element its top nodes are minted under (the root's
      // when no element below it has an id), so fragment id minting continues the document-wide sequence.
      frag.fragment_anchor_id = meta.anchor.clone();
      let seed = match &meta.anchor {
        Some(id) => anchors.get(id).map(Vec::as_slice).unwrap_or_default(),
        None => counters.as_slice(),
      };
      if let Some(mut root) = frag.get_document().get_root_element() {
        for (key, value) in seed {
          let _ = root.set_attribute(key, value);
        }
      }
      for id in anchors_in.get(&seg.0).into_iter().flatten() {
        if let Some(carried) = anchors.get(id) {
          frag.set_id_counters(id, carried);
        }
      }
      // No strip needed: pass 1 serializes segments FLAT (`spill_flat`), so
      // the indentation text nodes this used to delete are never created.
      // `strip_indentation_whitespace` unlinked them, and unlink does not
      // free — they were orphaned for the fragment's lifetime.
      // Restore empty text children the parse could not represent (spill-time
      // `_lx_empty_text` markers — see `spill_run`): `<p></p>` must not
      // collapse to `<p/>` across the round-trip.
      if has_empty_text {
        for mut marked in frag.find_elements(|n| n.has_attribute_no_ns("_lx_empty_text")) {
          let _ = marked.remove_attribute("_lx_empty_text");
          if marked.get_child_nodes().is_empty() {
            // `append_text("")` is a no-op (the fork guards on len > 0), so
            // create a real text node and then empty it in place.
            let _ = marked.append_text("x");
            if let Some(mut text) = marked.get_first_child() {
              let _ = text.set_content("");
            }
          }
        }
      }
      // The segment's share of `finish_document`'s float-box pass (57g) and of its held-tag settling.
      if let Some(root) = frag.get_document().get_root_element() {
        latexml_engine::latex_constructs::settle_held_tags(&mut frag, &root);
        latexml_engine::latex_constructs::settle_cref_lists(&mut frag, &root)?;
        latexml_engine::latex_constructs::settle_float_paragraphs(&mut frag, &root)?;
      }
      if let Some(rules) = &rules_opt {
        // `Phase::Rewrite` is taken in `finish_document`, which only ever runs
        // on the SPINE — pass 2 calls `apply_rewrite_rules` directly, so every
        // fragment's rewrite work was unattributed.
        let _gp_rewrite = latexml_core::telemetry::phase(latexml_core::telemetry::Phase::Rewrite);
        frag.mark_xmnode_visibility()?;
        frag.load_labels_for_rewrite()?;
        // Share the prebuilt index rather than copying it in; a frag-local
        // label still wins, exactly as the `or_insert_with` copy ensured.
        frag.rewrite_labels_shared = shared_labels.clone();
        if let Some(root) = frag.get_document().get_root_element() {
          apply_rewrite_rules(&mut frag, rules.clone(), &root)?;
        }
      }
      apply_lx_declarations(&mut frag);
      if !nomath {
        // Only probed when the line will actually be emitted — this read used
        // to sit outside the macro, so its /proc cost was paid on every
        // segment even at `--quiet`.
        let rss0 = if due {
          latexml_core::watchdog::process_rss_kb().unwrap_or(0) / 1024
        } else {
          0
        };
        // Same telemetry the EAGER path records (see the `//ltx:XMath` count
        // and `Phase::MathParse` guard above). Streaming recorded neither,
        // while `record_math_parse` inside the parser kept firing — so a
        // streamed job's telemetry.json showed thousands of
        // `math_parse_attempts` against `formulae: 0` and a near-zero
        // `phase_math_parse_us`, systematically, on the biggest papers.
        // Accumulated across segments, since pass 2 parses each separately.
        latexml_core::telemetry::add_formulae(frag.findnodes("//ltx:XMath", None).len() as u32);
        let _gp = latexml_core::telemetry::phase(latexml_core::telemetry::Phase::MathParse);
        if math_grammar.is_none() {
          math_grammar = latexml_math_parser::MathGrammar::new().ok();
        }
        let mut parser = match &math_grammar {
          Some(grammar) => MathParser::with_grammar(grammar),
          None => MathParser::default(),
        };
        let budget = stomach::time_budget::budget_segment(&frag);
        let parsed = parser.parse_math(&mut frag);
        drop(budget);
        math_grammar = parser.grammar();
        match math_stop::keep_the_document(parsed)? {
          MathParsed::Whole => {},
          MathParsed::Stopped => nomath = true,
          MathParsed::OutOfTime => return Ok(MathParsed::OutOfTime),
        }
        drop(_gp);
        if due {
          emit_info(
            "streaming",
            "progress",
            &format!(
              "streaming pass2: segment {seg} math done; RSS {} -> {} MB; arena {} syms",
              rss0,
              latexml_core::watchdog::process_rss_kb().unwrap_or(0) / 1024,
              arena::len(),
            ),
          );
        }
        // Mirror the eager tail: mark failed formulae, renumber math ids
        // (per-Math, so fragment-local by construction).
        if !parser.failed_xmath_ids.is_empty() {
          for mut math_node in frag.findnodes("descendant-or-self::ltx:Math[not(@text)]", None) {
            for xmath_child in frag.findnodes("ltx:XMath", Some(&math_node)) {
              if parser.failed_xmath_ids.contains(&xmath_child.to_hashable()) {
                frag.add_class(&mut math_node, "ltx_math_unparsed")?;
                break;
              }
            }
          }
        }
        renumber_math_ids(&mut frag);
      }
      // The per-fragment share of finalize: XMRef/XMDual pruning and the
      // font/bookkeeping walk. The root-only passes (RDFa prefixes, namespace
      // declarations, schema PI) belong to the SPINE root and must NOT touch
      // a fragment root — they would change its serialization.
      frag.prune_dangling_split_xmrefs()?;
      frag.prune_xmduals()?;
      if let Some(mut root) = frag.get_document().get_root_element() {
        let context = meta
          .font
          .as_deref()
          .and_then(|key| frag.decode_font(key))
          .cloned()
          .unwrap_or_else(latexml_core::common::font::Font::text_default);
        frag.finalize_subtree_in(&mut root, context)?;
      }
      frag.cleanup_unreferenced_xmtok_ids();
      // The parsed root is the `_lxfragment` wrapper; the spilled subtrees are
      // its children. Serialize each at the recorded position parameters.
      if let Some(root) = frag.get_document().get_root_element() {
        let _gp_ser = latexml_core::telemetry::phase(latexml_core::telemetry::Phase::Serialize);
        for child in root.get_child_nodes() {
          out.push_str(&frag.serialize_aux(&child, meta.depth, meta.noindent, false));
        }
        // Carry the wrapper's id counters to the next fragment under the same element
        // (finalize deliberately leaves the wrapper's bookkeeping attrs in
        // place — see finalize_rec's PostWork).
        let carried = latexml_core::document::id_counters(&root);
        match &meta.anchor {
          Some(id) => {
            anchors.insert(id.clone(), carried);
          },
          None => *counters = carried,
        }
      }
    }
    store.finalize_segment(seg, &out)?;
    if due {
      emit_info(
        "streaming",
        "progress",
        &format!(
          "streaming pass2: segment {seg} finalized+dropped; RSS ~{} MB",
          latexml_core::watchdog::process_rss_kb().unwrap_or(0) / 1024
        ),
      );
    }
  }
  Ok(MathParsed::Whole)
}

impl DigestionAPI for Core {
  fn initialize_singletons(&mut self, preloads: Vec<String>) -> Result<()> {
    // reset the error REPORT singleton
    error::initialize_report();
    // A rescue (`hard_yank_processing`) belongs to the conversion that failed,
    // never to the next one a long-lived worker runs — a `.bib` session's
    // `digest_file` propagates a resource fatal without a salvage pass.
    RESCUED_BOXES.with(|r| r.borrow_mut().clear());
    // Per-conversion notice and differential-evidence state in the math parser
    // (the persistent cortex_worker converts many documents per process).
    latexml_math_parser::reset_conversion_notices();
    latexml_math_parser::clear_differential_evidence();
    // Same reason: the only other telemetry reset is `take()`, which the
    // binaries skip entirely when no telemetry sink is configured.
    latexml_core::telemetry::reset();
    // reset localized variables (if_frames, current_token, align state, etc.)
    latexml_core::common::local_assignments::initialize_localized();
    // now handle conversion state
    gullet::initialize_gullet();
    stomach::initialize_stomach();
    // should we reset the model also?
    model::initialize_model();
    // let paths = state::search_paths;
    let dump_path = LATEXML_DUMP.clone();
    // Publish our version (Perl's `$LaTeXML::VERSION`) so bindings can read it —
    // e.g. the Rhai `LaTeXMLVersion()` binding, and the XSLT `LATEXML_VERSION`
    // parameter. Global so it survives the whole conversion.
    state::assign_value("LATEXML_VERSION", LATEXML_VERSION, Some(Scope::Global));
    state::assign_value("InitialPreloads", true, Some(Scope::Global));
    for preload in preloads {
      let (name, ext, options) = parse_preload_spec(&preload);
      let handleoptions = ext == "sty" || ext == "cls";
      // Pass package options via state (Perl: \PassOptionsToPackage equivalent).
      // Match `\PassOptionsToPackage` at latex_constructs.rs L3838-3842: push the
      // `Vec<String>` through `push_value` so it lands as a `Stored::Strings`
      // batch inside the `opt@<name>.<ext>` `VecDequeStored`. The batch shape is
      // what `collect_syms` (binding/content.rs L1157) flattens when
      // `\ProcessOptions*` enumerates declared options; storing a single
      // comma-joined `Stored::String("opt1,opt2")` instead silently bypasses
      // every `DeclareOption!` site, so e.g. dvipsnames/svgnames/x11names
      // palettes never load — visible as `Error:unexpected:Apricot Can't find
      // color named 'Apricot'; assuming Black` on a `[dvipsnames]color.sty`
      // preload.
      if !options.is_empty() {
        let opt_key = format!("opt@{name}.{ext}");
        state::push_value(&opt_key, options)?;
      }
      input_definitions(&name, InputDefinitionOptions {
        extension: Some(ext.into()),
        handleoptions,
        ..InputDefinitionOptions::default()
      })?;
    }
    state::assign_value("InitialPreloads", false, Some(Scope::Global));

    // Load kernel dump AFTER pools (provides TeX/LaTeX macros the pools skipped).
    if let Some(ref dump_path) = dump_path {
      let path = Path::new(dump_path);
      if path.exists() {
        // Rust-native tab-separated format (from --init mode). The
        // Perl-format `dump_loader` was deleted 2026-04-18 (dead code —
        // we never consumed Perl-generated dumps).
        let result = latexml_core::dump_reader::load_native_dump(path);
        match result {
          Ok(count) => {
            latexml_core::Info!(
              "dump",
              "loaded",
              s!(
                "Loaded {} kernel definitions from {}",
                count,
                path.display()
              )
            );
          },
          Err(e) => {
            latexml_core::Warn!("dump", "load_failed", s!("failed to load dump: {}", e));
          },
        }
      }
    }
    Ok(())
  }

  // TODO: We should choose between this function or digest_file, rather than implement twice,
  // right?
  fn digest(
    &mut self,
    request: String,
    preamble: Option<String>,
    postamble: Option<String>,
    mode: Option<DigestionMode>,
    _no_init: bool,
  ) -> Result<Digested> {
    let digestion_note = self.digest_setup(request, preamble, postamble, mode)?;
    let list = self.digest_internal()?;
    note_end(&digestion_note);
    Ok(list)
  }

  /// The input-side half of [`DigestionAPI::digest`]: canonicalize the
  /// request, seed SOURCEFILE/SOURCEDIRECTORY/SEARCHPATHS/`\jobname`, queue
  /// postamble/source/preamble on the gullet. Returns the progress-note label
  /// the caller must `note_end` when digestion completes. Shared by the eager
  /// path and `convert_streaming` (which drives digestion itself,
  /// fragment-by-fragment).
  fn digest_setup(
    &mut self,
    request: String,
    preamble: Option<String>,
    postamble: Option<String>,
    mode: Option<DigestionMode>,
  ) -> Result<String> {
    DIGEST_SETUP_COUNT.with(|c| c.set(c.get() + 1));
    stomach::mark_conversion_rss_baseline();
    let mut _ext = match &mode {
      Some(m) => Some(m.extension()),
      None => Some(DigestionMode::TeX.extension()),
    };
    let mut dir_opt = None;

    // Canonicalize relative paths so `Path::parent()` gives a real directory.
    // `Path::new("foo.tex").parent()` returns `Some("")` (empty string) which
    // poisons SEARCHPATHS / SOURCEDIRECTORY: an empty-string search-path
    // entry resolves files via cwd-name with no normalization, changing the
    // order in which resource files (e.g. `ts1enc.def` vs `t1enc.def`) are
    // discovered. Concrete symptom: TS1 fontmap leaks into control-sequence
    // construction → `cn` characters become `⚮♪` → `\c@cn` undefined →
    // 381-error cascade (paper 0709.2868). Canonicalizing matches Perl's
    // `File::Spec->splitpath` behavior which always yields a real directory.
    let canonical_request = if pathname::is_literaldata(&request) || pathname::is_url(&request) {
      request.clone()
    } else {
      pathname::canonicalize(&request)
        .ok()
        .and_then(|p| p.to_str().map(String::from))
        .unwrap_or_else(|| request.clone())
    };
    let name = if pathname::is_literaldata(&request) {
      s!("Anonymous String")
    } else if pathname::is_url(&request) {
      request.clone()
    } else {
      let path = Path::new(&canonical_request);
      dir_opt = pathname::source_directory(path);
      match path.file_stem() {
        None => String::from("missing_name"),
        Some(pf) => pf.to_str().unwrap().to_string(),
      }
    };
    // else {
    //   $self->withState(sub {
    //       Fatal('missing_file', $request, undef, "Can't find $mode file $request"); }); } }
    // };
    // Book-scale sources legitimately expand past the arXiv-sized 1G
    // runaway-token backstop; scale it to the input (never lowers, env
    // override wins — see gullet::scale_token_limit_to_source).
    // A file source is counted when its Mouth opens it (`Mouth::open_file`);
    // literal data has no file, so count it here.
    if pathname::is_literaldata(&request) {
      gullet::scale_token_limit_to_source(request.len() as u64);
    }
    let digestion_note = s!("Digesting {}", name);
    note_begin(&digestion_note);
    // $self->initializestate::$mode . ".pool", @{ $$self{preload} || [] }) unless
    // $options{noinitialize};
    if !pathname::is_literaldata(&request) {
      state::assign_value("SOURCEFILE", arena::pin(&request), None);
    }
    if let Some(dir) = dir_opt {
      let dir_str = dir.to_str().unwrap_or(".");
      // Perl Core.pm L195-200 unshifts the SOURCE file's directory onto
      // SEARCHPATHS so subsequent `\input`-style lookups resolve relative
      // to the main file. When `canonicalize` succeeded `dir_str` is the
      // absolute parent; if it failed (e.g. file not on disk yet at the
      // time we resolved — unusual for normal latexml CLI invocations
      // but possible for `literal:` etc.) `dir_str` may be empty and an
      // empty entry on SEARCHPATHS is useless. Fall back to CWD in that
      // case so paper-local files (`\input{Chapter/Abstract}` etc.) are
      // discoverable. Witness: arXiv:2604.09744, 2603.04457 (papers
      // bundling subdirectory `\subimport` chains).
      let resolved_dir = if dir_str.is_empty() {
        std::env::current_dir()
          .ok()
          .and_then(|cwd| cwd.to_str().map(String::from))
          .unwrap_or_else(|| ".".to_string())
      } else {
        dir_str.to_string()
      };
      state::assign_value("SOURCEDIRECTORY", arena::pin(&resolved_dir), None);
      establish_pdf_output_mode(&resolved_dir);
      // Perl Core.pm L195-200: `$state->unshiftValue(SEARCHPATHS => $dir)`.
      // `unshift` puts the source dir at the FRONT so it's the new "lead"
      // — the same lead `\lx@append@path` reads as the basis for
      // appended subdir paths. Pushing to BACK (`add_search_path`) left
      // the lead as whatever the CLI's `--path` provided (typically
      // `ar5iv-bindings/bindings`); `\subimport{Chapter/}{Abstract}`
      // then appended Chapter/ to ar5iv-bindings/bindings instead of to
      // the paper's directory, and `\input{Abstract}` couldn't resolve.
      // Witness: arXiv:2604.09744, 2603.04457.
      state::search_paths_push_front(resolved_dir);
    }
    //   if defined $dir && !grep { $_ eq $dir } @{ $state->lookupValue('SEARCHPATHS') };
    // $state->unshiftValue(GRAPHICSPATHS => $dir)

    // if defined $dir && !grep { $_ eq $dir } @{ $state->lookupValue('GRAPHICSPATHS') };

    install_jobname(&name);

    // Reverse order, since last opened is first read!
    // (Perl: Core.pm L154-157 in `digestFile`.)
    if let Some(postamble) = postamble {
      self.load_postamble(postamble);
    }
    input_content(&request, InputOptions::default())?;
    if let Some(preamble) = preamble {
      self.load_preamble(preamble);
    }
    // The format a first line `%&amstex` requests (`converter::requests_amstex_format`, OD #1194) is read before the
    // document, in its scope, as amstex.ini's `\input amstex`: a `\TagsOnRight` before `\documentstyle` holds.
    if state::lookup_bool("lx@format@amstex") {
      input_content("literal:\\input amstex ", InputOptions::default())?;
    }

    // Now for the Hacky part for BibTeX!!!
    // Perl `Core.pm` L160-162: drain the .bib mouth via the Pre::BibTeX
    // parser, register each entry in the bibtex.rs thread-local
    // registry, and push back a `literal:` wrapper that produces a
    // `\begin{bibtex@bibliography}...\end{bibtex@bibliography}` block
    // for the digester to process.
    if matches!(mode, Some(DigestionMode::BibTeX)) {
      use latexml_engine::pre_bibtex::PreBibTeX;
      let mut bib = PreBibTeX::new_from_gullet(&name);
      match bib.to_tex() {
        Ok(tex) => {
          input_content(&s!("literal:{tex}"), InputOptions::default())?;
        },
        Err(parse_err) => {
          Error!(
            "bibtex",
            "parse_failed",
            s!("Failed to parse BibTeX file {}: {:?}", name, parse_err)
          );
        },
      }
    }

    Ok(digestion_note)
  }

  fn convert_file(&mut self, filepath: String) -> Result<Document> {
    match self.digest_file(filepath, DigestionOptions::default()) {
      Err(e) => Err(e),
      Ok(digested) => self.convert_document(digested),
    }
  }

  /// The streaming front half: spill store + disk gate, deferred root,
  /// literal placeholders, flat spill, the fragment index and the yield
  /// knobs. Shared by `convert_streaming` and the adaptive transition.
  fn stream_setup(
    &mut self,
    document: &mut Document,
    budget: usize,
  ) -> Result<latexml_core::sxml::FragmentIndex> {
    use latexml_core::sxml::{FragmentIndex, SegmentStore};
    latexml_core::document::reset_spilled_segment_count();
    // The spill area lives beside the source when that directory is WRITABLE
    // (same volume as the output in the by-far-common layout, so the
    // disk-headroom check measures the filesystem the spill actually
    // consumes), else the system temp dir. The writability test is not
    // hypothetical: auto-activation fires on exactly the large documents that
    // get processed from read-only trees — an arXiv bulk mount, a CI
    // checkout — and creating the directory unconditionally failed the whole
    // conversion there. Literal input has no source directory at all.
    let spill_anchor = match state::lookup_value("SOURCEDIRECTORY") {
      Some(Stored::String(dir)) => {
        let dir = arena::with(dir, |s: &str| std::path::PathBuf::from(s));
        if dir_is_writable(&dir) {
          dir
        } else {
          emit_info(
            "streaming",
            "progress",
            &format!(
              "streaming: {} is not writable; spilling to {} instead",
              dir.display(),
              std::env::temp_dir().display()
            ),
          );
          std::env::temp_dir()
        }
      },
      _ => std::env::temp_dir(),
    };
    late_failure::injected("spill_store")?;
    let store = SegmentStore::create(&spill_anchor)?;
    // Disk-headroom gate (user requirement 2026-07-29): the spill needs
    // roughly the core-XML size on disk — measured ~12x the source bytes on
    // math-heavy content — and a silent mid-conversion ENOSPC would be the
    // OOM-kill failure mode all over again. Verify up front and raise a
    // Fatal that NAMES the shortfall and the requirement, so the user can
    // free space (or point --dest at a roomier volume) with numbers in hand.
    {
      use latexml_core::common::error::{ErrorCategory, ErrorData, ErrorTarget};
      const SPILL_BYTES_PER_SOURCE_BYTE: u64 = 16; // ~12x measured + slack
      let src_bytes = match state::lookup_value("SOURCEFILE") {
        Some(Stored::String(f)) => {
          arena::with(f, |f| std::fs::metadata(f).map(|m| m.len()).unwrap_or(0))
        },
        _ => 0,
      };
      let need = src_bytes.saturating_mul(SPILL_BYTES_PER_SOURCE_BYTE);
      if let Some(avail) = latexml_core::watchdog::available_disk_bytes(store.dir())
        && avail < need
      {
        stomach::set_fragment_yield_budget(None);
        return Err(Error::from(ErrorData {
          target:   ErrorTarget::Timeout,
          category: ErrorCategory::MemoryBudget,
          message:  s!(
            "streaming spill needs ~{} MB free under {} but only {} MB is available — free disk space there, or convert with a destination on a roomier volume",
            need / (1024 * 1024),
            store.dir().display(),
            avail / (1024 * 1024)
          ),
        }));
      }
    }
    document.set_spill_store(store);
    document.set_defer_root_after_open(true);
    // Pass 1 serializes placeholders literally (nested spills stay nested;
    // the final assembly resolves them recursively — see the field docs).
    document.literal_placeholders = true;
    // The math parser's `d`-token evidence is the whole document's, read before its rewrites (as the eager path
    // reads it): each subtree's as it spills, the spine's before pass 2.
    // So are the output's words the title-page check looks for (latexml_engine `title_page_check`): each subtree's
    // as it spills, the spine's when the document closes.
    document.spill_observer = Some(if state::get_nomathparse_flag() {
      observe_spilled_words
    } else {
      observe_spilled_evidence_and_words
    });
    // Spill segments are an intermediate that pass 2 re-serializes; the
    // indentation pass 1 used to emit was generated, written, read back,
    // parsed into ~40M text nodes and then deleted again. See `spill_flat`.
    document.spill_flat = true;
    let index = FragmentIndex::default();
    stomach::set_fragment_yield_budget(Some(budget));
    // Soft-RSS yield: fire regardless of box count once RSS crosses the
    // watermark — the box budget assumes a per-box footprint, and math-dense
    // content blows past it (witness: fuse at 18.8 GB with the box budget
    // untouched). `spill_watermark_bytes` owns the policy, including the
    // `--max-memory=0` case where there is no fuse to divide.
    if let Some(mark_kb) = stomach::spill_mark_kb() {
      stomach::set_fragment_yield_rss_soft_kb(Some(mark_kb));
    }

    Ok(index)
  }

  /// Streaming pass 1: interleaved digest → absorb → spill, at legal seams only.
  /// `seed` = bodies already digested by the eager loop (the adaptive
  /// transition), absorbed as fragment 1. Returns whether the memory budget or
  /// the deadline stopped it: every other Fatal keeps what was built and is finished.
  fn stream_pass1(
    &mut self,
    document: &mut Document,
    index: &mut latexml_core::sxml::FragmentIndex,
    mut seed: Option<Vec<Digested>>,
  ) -> Result<bool> {
    let mut fatal_stop = false;
    let mut cheap_partial = false;
    loop {
      let mut boxes = Vec::new();
      // A seeded first iteration (the adaptive eager→streaming transition,
      // `digest_adaptive`) absorbs the bodies the eager loop had already
      // accumulated instead of digesting: they were cut at a legal yield seam,
      // so they are fragment 1, and the gullet continues where it stopped.
      let (step, yielded) = if let Some(seed_boxes) = seed.take() {
        boxes = seed_boxes;
        (Ok(true), true)
      } else {
        let step = {
          // Streaming had NO telemetry phases at all — every `phase()` guard in
          // the tree is on the eager path — so `TELEMETRY.md`'s "sum of phase
          // wall ≈ total wall, median ≥ 0.92" was silently unmet for every
          // streamed conversion. Reuse the eager phases rather than adding
          // streaming-specific ones: pass 1 IS digest + build, interleaved.
          let _g = latexml_core::telemetry::phase(latexml_core::telemetry::Phase::Digest);
          digest_step_guarded(&mut boxes)
        };
        (step, stomach::take_fragment_yielded())
      };
      // (a Fatal the step stashed is the digestion's, as in `digest_internal`: a binding caught it at the yield seam
      // before the next read, or the eager phase's last step before the seed; left armed, this build took it)
      let step = if step.is_ok()
        && let Some(fatal) = stomach::take_stashed_fatal()
      {
        finish_digestion_fatal(fatal, &mut boxes).map(|()| false)
      } else {
        step
      };
      let mut stopped = match step {
        Ok(keep_going) => !keep_going,
        Err(e) => {
          // Under EAGER digestion a resource fatal (the RSS fuse) is
          // deliberately not recovered — continuing would allocate straight
          // into an OOM. Under STREAMING the calculus inverts: stopping
          // digestion here FREES the box list, the spill below releases the
          // DOM, and the pipeline finishes on already-spilled content — so
          // recovery is not just safe, it is the feature this mode exists
          // for. The Fatal contract still holds: announce + latch the
          // verdict, keep the partial document (user policy 2026-07-28).
          e.log_fatal();
          emit_warn(
            "internal",
            "core_interface",
            &format!(
              "convert_streaming: digestion stopped by a resource fatal ({:?}/{:?}) — keeping the document built so far",
              e.target, e.category
            ),
          );
          if takes_the_cheap_partial(&e) {
            // Recover what the interrupted step had digested. Unlike the eager
            // Stomach-target salvage, drop_innermost is FALSE: there is no
            // runaway construct to excise here — the innermost level IS the
            // healthy top-level accumulation, and the budget simply ran out.
            // Safe because everything salvaged is absorbed, spilled and freed
            // immediately below.
            boxes.extend(stomach::salvage_pending_box_lists(false).0);
            cheap_partial = true;
          } else {
            // A loop limit: the unfinished levels hold the runaway, so they go with what the step digested, as the
            // eager rule keeps nothing (R35.A); the fragments already absorbed stay and are finished like any document
            // (DG 2026-12-18, OXIDIZED_DESIGN_DIVERGENCES #1326; 2611.40339), so the latch goes.
            boxes.clear();
            take_the_latch_of_a_kept_document(&e);
          }
          // (and the stack of tokens being invoked, which the build's digestion pushes onto again: 2410.07647)
          stomach::clear_token_stack();
          fatal_stop = true;
          true
        },
      };
      let mut fragment: Option<Digested> = None;
      if !boxes.is_empty() {
        let digested = Digested::from(List::new(boxes));
        let _g_build = latexml_core::telemetry::phase(latexml_core::telemetry::Phase::Build);
        // Interleaved with digestion: base-level build bindings must not
        // pop with the digestion group open at this seam (`with_build_floor`).
        let built = state::with_build_floor(|| document.absorb(&digested, None));
        // (a resource Fatal a build binding caught is taken, as the eager build takes it: the build reads no input,
        // `error::record_last_fatal`; the digestion's own was taken above)
        stomach::take_stashed_resource_fatal();
        if let Err(e) = built {
          // Same Fatal contract as the eager Build: announce, latch, keep the
          // partial document (recovery is a FEATURE of Fatal).
          e.log_fatal();
          emit_warn(
            "internal",
            "core_interface",
            &format!(
              "convert_streaming: build stopped early ({:?}/{:?}) — keeping the document built so far",
              e.target, e.category
            ),
          );
          if takes_the_cheap_partial(&e) {
            cheap_partial = true;
          } else {
            // (any build Fatal but the fuse's and the deadline's: the document is finished, OD #1326)
            take_the_latch_of_a_kept_document(&e);
          }
          fatal_stop = true;
          stopped = true;
        }
        fragment = Some(digested);
      }
      // Perl inserts resources directly once a document exists; the eager
      // path's root-hook drain is deferred here, so fold fresh arrivals in
      // per fragment — mid-digestion consumers (the frontmatter fallback's
      // resource[last()] anchor) depend on them being placed.
      document.process_pending_resources_at_top()?;
      if std::env::var_os("LXML_TRACE_FRAGMENT_RC").is_some()
        && let Some(f) = fragment.as_ref()
      {
        trace_fragment_holders(std::slice::from_ref(f));
      }
      drop(fragment);
      let finishing = stopped || (!yielded && !gullet::has_more_input());
      if finishing
        && !fatal_stop
        && let Err(e) = state::with_build_floor(|| close_abandoned_document(document))
      {
        e.log_fatal();
      }
      // Spill policy at the end: a conversion that NEVER yielded fits in RAM
      // whole — spilling it would buy no headroom and cost a full
      // serialize→reparse→reserialize cycle in pass 2 (measured +38% wall
      // time at a roomy cap). But once yields happened, the ceiling is real
      // and the FINAL fragment must spill like every other one: retaining it
      // hands the eager-style spine tail (rewrites, whole-doc math parse,
      // finalize) everything the last fragment held — the witness died in
      // exactly that tail at 24.5 GB after a perfectly bounded pass 1.
      let bounded_mode = stomach::fragment_yield_count() > 0;
      if !finishing || bounded_mode {
        let t_spill = std::time::Instant::now();
        #[cfg(target_os = "linux")]
        let trace_spill = std::env::var_os("LXML_TRACE_NODE_BOXES").is_some();
        #[cfg(target_os = "linux")]
        let c_live_before = if trace_spill {
          crate::heap_trim::c_heap_mb().0
        } else {
          0
        };
        late_failure::injected("spilling")?;
        let runs_spilled = document.spill_closed_subtrees(index)?;
        let t_spill_dur = t_spill.elapsed();
        #[cfg(target_os = "linux")]
        if trace_spill {
          let c_live_after = crate::heap_trim::c_heap_mb().0;
          eprintln!(
            "streaming: spill C-live {c_live_before} -> {c_live_after} MB ({runs_spilled} runs)"
          );
        }
        // Self-healing: entries for nodes that build-time discard paths
        // detached without purging pin whole Digested box trees (see
        // sweep_stale_node_boxes). Spilled subtrees are purged as they spill
        // (`index_and_purge_spilled`, `discard_subtree`), so the sweep is only
        // this backstop. It marks the whole live DOM, so it runs when
        // `node_boxes` has grown by an eighth since the last sweep (at least
        // 256 entries, and never more than the absolute threshold). That is
        // amortized O(1) per entry while the live DOM is proportional to
        // `node_boxes`; resident nodes whose entries were released make each
        // sweep cost more. Sweeping after every spill cost O(resident DOM) on
        // each of 3,000-5,500 yields once a glossary block of ~3,000
        // definitions stayed resident at the root (datatool-user 11.6 s,
        // glossaries-extra-manual 82.4 s; roadmap stream C, 2026-09-25). A
        // spill that purged live entries lowers the baseline with them, so
        // stale entries cannot regrow to the old high-water mark; and the
        // finishing yield sweeps, so none is pinned through pass 2 and the
        // spine tail.
        document.last_swept_node_boxes_len = document
          .last_swept_node_boxes_len
          .min(document.node_boxes.len());
        let growth = document
          .node_boxes
          .len()
          .saturating_sub(document.last_swept_node_boxes_len);
        let relative = (document.last_swept_node_boxes_len / 8).max(256);
        let should_sweep =
          (finishing && runs_spilled > 0) || growth >= relative.min(node_boxes_sweep_threshold());
        if should_sweep {
          let t_sweep = std::time::Instant::now();
          document.sweep_stale_node_boxes();
          let t_sweep_dur = t_sweep.elapsed();
          if std::env::var_os("LXML_TRACE_NODE_BOXES").is_some() {
            eprintln!(
              "streaming: spill took {t_spill_dur:?} (spilled {runs_spilled} runs), sweep took {t_sweep_dur:?}"
            );
          }
        }
        // Rate-limited: a book-scale run yields MILLIONS of fragments, and
        // every log line lands in the in-RAM LOG_BUFFER — per-fragment
        // telemetry alone wrote a 1.37 GB log on the 131 MB witness,
        // feeding the very creep pass 1 exists to avoid.
        let fragments = stomach::fragment_yield_count();
        // Hand freed spill memory back to the OS. The spilled DOM lives on
        // GLIBC's heap (libxml2 allocates via libc malloc, NOT the Rust
        // global allocator), and glibc keeps freed mid-heap pages mapped —
        // measured on the 131 MB witness: every probed Rust collection flat,
        // C live-heap 4.45 GB peak (heaptrack), yet RSS crept 22→36 GB into
        // the fuse. `malloc_trim(0)` madvises free pages away (glibc ≥2.26
        // releases mid-heap pages too, not just the top); mimalloc (the Rust
        // global allocator) is collected with it. A trim walks the heap, and
        // a book-scale run yields millions of fragments: sampled every 4096,
        // it runs when RSS grew by a step (`heap_trim`).
        if fragments.is_multiple_of(4096) {
          crate::heap_trim::sample();
        }
        if fragments.is_power_of_two() || fragments.is_multiple_of(65536) {
          let (index_ids, index_labels, _) = index.sizes();
          // C-heap split (glibc only manages libxml2's allocations — Rust
          // goes through mimalloc): uordblks = live C bytes, fordblks =
          // freed-but-retained. Together with RSS this separates C live
          // growth / C fragmentation / Rust growth.
          #[cfg(target_os = "linux")]
          let (c_live_mb, c_free_mb) = crate::heap_trim::c_heap_mb();
          #[cfg(not(target_os = "linux"))]
          let (c_live_mb, c_free_mb) = (0usize, 0usize);
          let spine_children = document
            .get_document()
            .get_root_element()
            .map(|r| r.get_child_nodes().len())
            .unwrap_or(0);
          let (mouths, comments) = gullet::queue_sizes();
          emit_info(
            "streaming",
            "progress",
            &format!(
              "streaming: undo {}; mouths {}; comments {}; node_boxes {}",
              state::undo_depth(),
              mouths,
              comments,
              document.node_boxes.len(),
            ),
          );
          emit_info(
            "streaming",
            "progress",
            &format!(
              "streaming: fragment {} absorbed; {} segment(s) staged to disk; RSS ~{} MB; C-live {} MB; C-free {} MB; root-children {}; idstore {}; index {}+{}; arena {}; fonts {}; pending {}",
              fragments,
              latexml_core::document::spilled_segment_count(),
              stomach::last_sampled_rss_kb() / 1024,
              c_live_mb,
              c_free_mb,
              spine_children,
              document.idstore.len(),
              index_ids,
              index_labels,
              arena::len(),
              document.node_fonts.len(),
              document.pending.len(),
            ),
          );
        }
      }
      if finishing {
        break;
      }
    }
    Ok(cheap_partial)
  }

  /// Streaming tail: root hooks, pass 2 over the spilled segments, finalize; a phase that fails keeps the document.
  fn stream_finish(
    &mut self,
    mut document: Document,
    index: latexml_core::sxml::FragmentIndex,
    cheap_partial: bool,
    phase_clock: std::time::Instant,
  ) -> Result<Document> {
    if let Err(e) = self.stream_finish_phases(&mut document, index, cheap_partial, phase_clock) {
      late_failure::keep(&mut document, "convert_streaming: finishing", &e);
    }
    // From here serialization splices the segments at their placeholders (recursively — pass 1 kept nested spills
    // nested), with the output's formatting: literal placeholders and flat text were for the spill INTERMEDIATE only.
    document.literal_placeholders = false;
    document.spill_flat = false;
    Ok(document)
  }

  /// The phases of `stream_finish`; an `Err` leaves `document` with its spilled segments.
  fn stream_finish_phases(
    &mut self,
    document: &mut Document,
    index: latexml_core::sxml::FragmentIndex,
    cheap_partial: bool,
    phase_clock: std::time::Instant,
  ) -> Result<()> {
    document.set_defer_root_after_open(false);
    // Late-arrived frontmatter first (canonically positioned after what the
    // mid-digestion insertion already placed), then the root's deferred late
    // hooks (which perform the whole insertion for documents where nothing
    // ran early).
    latexml_engine::base_utilities::insert_late_frontmatter(document)?;
    document.dispatch_deferred_root_hooks()?;
    if cheap_partial {
      // CHEAP partial (Fatal contract under real memory pressure): every
      // further phase allocates while we are AT the ceiling — the first
      // implementation marched from the 18.8 GB cooperative fuse straight
      // into the 24 GB hard watchdog (SIGKILL) doing pass 2. Skip pass 2 and
      // the spine tail: spilled segments splice in their raw pre-finalize
      // form — well-formed XML that still carries `_`-bookkeeping attributes,
      // which a salvaged partial is allowed to. The verdict is already
      // latched Fatal. (Past the deadline too: the watchdog ends the process a
      // poll later, `takes_the_cheap_partial`.)
      emit_warn(
        "internal",
        "core_interface",
        "convert_streaming: fatal stop — emitting the cheap partial (pass 2 and the finalize tail skipped)",
      );
      // (the core's end, as `finish_document`'s)
      stomach::take_stashed_fatal();
      return Ok(());
    }
    // RDFa prefixes used inside spilled content: the finalize scan can no
    // longer see them, so feed the spill-time record in.
    document.add_extra_rdfa_prefixes(index.rdfa_prefixes().map(|(p, _)| p));

    // The rule set must be complete before ANY rewrites run: the source's
    // `.latexml` file loads only now (as in the eager path), and fragments
    // must see it too — which is exactly why pass 1 applies no rewrites.
    load_source_latexml_rules();
    // Pass 2 mutates segments while fragment documents live independently, so
    // it borrows the store OUT of the spine and hands it back for assembly.
    let mut store = document
      .take_spill_store()
      .expect("attached above; nothing detaches it during pass 1");
    let node_fonts = document.node_fonts.clone();
    // Root-level id counters run document-wide (see streaming_pass2's doc):
    // seed pass 2 from the spine root's pass-1 state, and hand the final
    // state back to the root so the spine's own tail continues the sequence.
    let mut counters: Vec<(String, String)> = document
      .get_document()
      .get_root_element()
      .map(|root| latexml_core::document::id_counters(&root))
      .unwrap_or_default();
    // So do those of each element a spilled run's top nodes are minted under (SegmentMeta::anchor).
    let mut anchors = document.take_spill_anchor_counters();
    // The document's labels, for scope resolution in every fragment and on the
    // spine (Document::rewrite_labels_shared, consulted on a local miss): the
    // spilled content's, from the pass-1 index, and those on nodes that stay on
    // the spine (a top-level theorem or table) — read, not minted, so pass 2's id
    // sequence is unchanged. Built once and shared: copying it into each
    // fragment's own map was quadratic (28,068 labels × 459,579 segments on the
    // 131 MB witness = 12.9 billion String allocations, dominating pass 2).
    let shared_labels: Option<Rc<rustc_hash::FxHashMap<String, String>>> = matches!(
      state::lookup_value("DOCUMENT_REWRITE_RULES"),
      Some(Stored::VecDequeStored(_))
    )
    .then(|| {
      let mut labels: rustc_hash::FxHashMap<String, String> = index
        .labels()
        .map(|(label, id)| (label.to_string(), id.to_string()))
        .collect();
      for node in document.find_elements(|n| n.has_attribute_no_ns("labels")) {
        if let (Some(node_labels), Some(id)) =
          (node.get_attribute("labels"), node.get_attribute("id"))
        {
          // A label carried twice (a duplicated `\label`) keeps the spilled copy's
          // id here, and each fragment resolves its own copy first; Perl's
          // `rewrite` fills its map in document order, so the last copy wins
          // (OXIDIZED_DESIGN #360: the index keeps no positions).
          for label in node_labels.split_whitespace() {
            labels
              .entry(label.to_string())
              .or_insert_with(|| id.clone());
          }
        }
      }
      Rc::new(labels)
    });
    let pass2_start = phase_clock.elapsed();
    let root_id = document
      .get_document()
      .get_root_element()
      .and_then(|root| root.get_attribute("id"));
    // The spine's share of the `d`-token evidence: with every spilled subtree's, read by the spill observer, pass 2
    // parses each segment against the whole document's, as the eager parse does.
    if !state::get_nomathparse_flag()
      && let Some(root) = document.get_document().get_root_element()
    {
      latexml_math_parser::read_differential_evidence(document, &root);
    }
    // (one budget for the formulas of the segments and of the spine)
    let _budget = (!state::get_nomathparse_flag())
      .then(|| stomach::time_budget::budget_math(document))
      .flatten();
    let pass2 = streaming_pass2(
      &mut store,
      &node_fonts,
      &mut counters,
      &mut anchors,
      &index,
      shared_labels.clone(),
      root_id,
    );
    if !matches!(pass2, Ok(MathParsed::Whole | MathParsed::Stopped)) {
      // The cheap partial, as above: the segments not reached are spliced as they were spilled.
      document.set_spill_store(store);
      stomach::take_stashed_fatal();
      return pass2.map(|_| ());
    }
    emit_info(
      "streaming",
      "progress",
      &format!(
        "streaming: PASS 2 done in {:.1?} ({:.1?} cumulative) — {} segment(s), RSS ~{} MB",
        phase_clock.elapsed().saturating_sub(pass2_start),
        phase_clock.elapsed(),
        latexml_core::document::spilled_segment_count(),
        latexml_core::watchdog::process_rss_kb().unwrap_or(0) / 1024,
      ),
    );
    if let Some(mut root) = document.get_document().get_root_element() {
      for (key, value) in &counters {
        let _ = root.set_attribute(key, value);
      }
    }
    for (id, carried) in &anchors {
      document.set_id_counters(id, carried);
    }
    // The spine resolves scope labels against the whole document, as the
    // fragments do: a label on a spilled node is not missing (its scope selects
    // nothing here and applies in its fragment), so only a label no element
    // carries reports Perl's `getLabelID` error.
    document.rewrite_labels_shared = shared_labels;
    // The spine gets the normal whole-document tail; spilled content is
    // invisible to it (placeholders), so root-level passes act on the live
    // root exactly as in the eager path.
    let finished = finish_document(document);
    document.set_spill_store(store);
    finished
  }

  fn convert_streaming(
    &mut self,
    request: String,
    preamble: Option<String>,
    postamble: Option<String>,
    mode: Option<DigestionMode>,
    budget: usize,
  ) -> Result<Document> {
    let digestion_note = self
      .digest_setup(request, preamble, postamble, mode)
      .inspect_err(late_failure::announce)?;
    let mut document = build_document_head(&self.preload).inspect_err(late_failure::announce)?;
    let mut index = self
      .stream_setup(&mut document, budget)
      .inspect_err(late_failure::announce)?;
    // Phase clock starts after setup (spill store, disk gate), as it always did.
    let phase_clock = std::time::Instant::now();
    let cheap_partial = self.stream_pass1(&mut document, &mut index, None);
    let cheap_partial = pass1_or_partial(cheap_partial);
    stomach::set_fragment_yield_budget(None);
    stomach::set_fragment_yield_rss_soft_kb(None);
    gullet::flush();
    note_end(&digestion_note);
    let pass1_elapsed = phase_clock.elapsed();
    emit_info(
      "streaming",
      "progress",
      &format!(
        "streaming: PASS 1 done in {:.1?} — {} yield(s), {} segment(s) staged to disk, RSS ~{} MB",
        pass1_elapsed,
        stomach::fragment_yield_count(),
        latexml_core::document::spilled_segment_count(),
        latexml_core::watchdog::process_rss_kb().unwrap_or(0) / 1024,
      ),
    );

    // The ROOT's after-open hooks were DEFERRED during pass 1
    // (`set_defer_root_after_open`): eager semantics guarantee every hook
    // runs with digestion complete, and firing them at fragment 1 was not
    // merely incomplete but harmful — the frontmatter hook consumed EMPTY
    // frontmatter state and marked it done (losing the abstract; sweep
    // witness tests/structure/abstract.tex), and the root-classes hook read
    // a `DOCUMENT_CLASSES` mapping `\maketitle` had not populated yet
    // (dropping `ltx_authors_1line`; gate witness). Dispatch exactly once,
    // now, with digestion finished — the eager timing.
    self.stream_finish(document, index, cheap_partial, phase_clock)
  }

  fn digest_adaptive(
    &mut self,
    request: String,
    preamble: Option<String>,
    postamble: Option<String>,
    mode: Option<DigestionMode>,
    transition_budget: usize,
  ) -> Result<AdaptiveOutcome> {
    use latexml_core::common::error::ErrorCategory;
    let digestion_note = self.digest_setup(request, preamble, postamble, mode)?;
    // Arm the fragment-yield seam unless a caller already did (the yield
    // tests pre-set their own knobs): the box budget is never the trigger
    // here — only the soft-RSS watermark (`spill_watermark_bytes`, live at
    // `--max-memory=0` as RAM/8) and the constructs that request a seam
    // (`\pgfsys@endpicture`). A yield below the watermark just returns the
    // accumulated top-level bodies, which this loop keeps collecting: the
    // concatenation of the yielded fragments is the eager box list
    // (`114_streaming_*`).
    // Only the soft-RSS trigger is armed here — never a box budget, so a
    // picture seam with room to spare does not yield (the eager path stays
    // exactly the eager path until the watermark). A caller that pre-armed
    // the knobs (the yield tests) keeps pure eager yield semantics: no
    // transition.
    let armed_here =
      stomach::fragment_yield_budget().is_none() && stomach::fragment_yield_rss_soft_kb().is_none();
    if armed_here && let Some(mark_kb) = stomach::spill_mark_kb() {
      stomach::set_fragment_yield_rss_soft_kb(Some(mark_kb));
      // The growth floor measures the DOCUMENT's accumulation: baseline on
      // the resident set now, after the engine/dump load.
      stomach::rebaseline_soft_yield_growth();
    }
    let disarm = |armed: bool| {
      if armed {
        stomach::set_fragment_yield_rss_soft_kb(None);
      }
    };
    let mut boxes = RESCUED_BOXES.with(|r| std::mem::take(&mut *r.borrow_mut()));
    while gullet::has_more_input() {
      match digest_step_guarded(&mut boxes) {
        Ok(true) => {},
        Ok(false) => break,
        Err(e) => {
          disarm(armed_here);
          if !matches!(e.category, ErrorCategory::StreamingRestart) {
            hard_yank_processing(boxes);
          }
          return Err(e);
        },
      }
      // TRANSITION: an RSS-driven yield — the process is over the spill
      // watermark at a legal seam. Hand what is accumulated to streaming
      // pass 1 as fragment 1 and continue digesting from the same gullet
      // position: one digest, bounded memory, no from-scratch restart (which
      // re-read the whole source: the >180 s component on source2e/source3/
      // datatool/glossaries/pgf-spectra LSE). Yields below the watermark (a
      // picture seam with room to spare) keep accumulating — a document that
      // never crosses it finishes exactly as before, whole, with no spill.
      if stomach::take_fragment_yielded()
        && armed_here
        && stomach::fragment_yield_rss_soft_kb()
          .is_some_and(|soft| stomach::last_sampled_rss_kb() > soft)
      {
        stomach::set_streaming_restart_watermark(None);
        emit_info(
          "streaming",
          "transition",
          &format!(
            "streaming: eager digestion crossed the spill watermark at a yield seam (RSS ~{} MB, {} top-level bodies) — continuing as streaming pass 1",
            stomach::last_sampled_rss_kb() / 1024,
            boxes.len()
          ),
        );
        // Every failure inside the transition (the spill disk gate, a spill or
        // resource error in pass 1, pass 2) must leave NO yield knob armed —
        // they are thread-locals a persistent worker (cortex_worker) carries
        // into its next paper, where an armed knob would silently disable this
        // lever (`armed_here` false) — and must not fall into the eager
        // `digest_internal` salvage, which would re-digest the gullet tail
        // into a fresh document while the spilled front is gone: the gullet is
        // flushed, so the salvage finds nothing, and the Fatal is reported
        // exactly as `convert_streaming`'s own failure would be.
        let seed = std::mem::take(&mut boxes);
        let transition = |this: &mut Self| -> Result<(Document, bool)> {
          let phase_clock = std::time::Instant::now();
          let mut document = build_document_head(&this.preload)?;
          let mut index = match this.stream_setup(&mut document, transition_budget) {
            Ok(index) => index,
            Err(e) => {
              // (nothing is spilled yet: what was digested is built as after any Fatal)
              hard_yank_processing(seed);
              return Err(e);
            },
          };
          let cheap_partial = this.stream_pass1(&mut document, &mut index, Some(seed));
          let cheap_partial = pass1_or_partial(cheap_partial);
          stomach::set_fragment_yield_budget(None);
          stomach::set_fragment_yield_rss_soft_kb(None);
          gullet::flush();
          emit_info(
            "streaming",
            "progress",
            &format!(
              "streaming: PASS 1 done in {:.1?} — {} yield(s), {} segment(s) staged to disk, RSS ~{} MB",
              phase_clock.elapsed(),
              stomach::fragment_yield_count(),
              latexml_core::document::spilled_segment_count(),
              latexml_core::watchdog::process_rss_kb().unwrap_or(0) / 1024,
            ),
          );
          this
            .stream_finish(document, index, cheap_partial, phase_clock)
            .map(|document| (document, cheap_partial))
        };
        let outcome = transition(self);
        stomach::set_fragment_yield_budget(None);
        stomach::set_fragment_yield_rss_soft_kb(None);
        note_end(&digestion_note);
        return match outcome {
          Ok((document, false)) => {
            // Finished in ONE pass: a restart signal latched along the way
            // must not make the binary rerun the document from scratch (nor a
            // loop limit's stop, which a rerun reaches again).
            let _ = stomach::take_streaming_restart_signal();
            Ok(AdaptiveOutcome::Streamed(Box::new(document)))
          },
          Ok((document, true)) => {
            // Pass 1 hit the fuse: the seed (everything the eager phase held
            // when it crossed the watermark) plus pass 1's own growth did not
            // fit, and the document is the cheap partial. Leave the restart
            // signal alone: the binary's from-scratch `--streaming` rerun
            // starts far below the watermark and is the proven fallback
            // (pgf-spectra LSE at --max-memory=6144: transition at 1.59 GB,
            // pass 1 crept to 4.79 GB and stopped at 71 % of the paths; the
            // restart completes it in 165 s). The streaming-pass creep is
            // the residual to attribute next.
            Ok(AdaptiveOutcome::Streamed(Box::new(document)))
          },
          Err(e) => {
            gullet::flush();
            Err(e)
          },
        };
      }
    }
    // (a Fatal stashed in the last step is the digestion's, as in `digest_internal`: left armed, the build raised it)
    if let Some(fatal) = stomach::take_stashed_fatal()
      && let Err(e) = finish_digestion_fatal(fatal, &mut boxes)
    {
      disarm(armed_here);
      if !matches!(e.category, ErrorCategory::StreamingRestart) {
        hard_yank_processing(boxes);
      }
      return Err(e);
    }
    disarm(armed_here);
    gullet::flush();
    note_end(&digestion_note);
    Ok(AdaptiveOutcome::Eager(Digested::from(List::new(boxes))))
  }

  /// Restriction: convert_document runs on a single thread, and should never try branching out.
  fn convert_document(&mut self, digested: Digested) -> Result<Document> {
    note_begin("Building");
    let mut document = build_document_head(&self.preload).inspect_err(late_failure::announce)?;
    Debug!("Doc absorb: {:?}", digested);

    // A Build that runs out of budget KEEPS what it has already built. The
    // guard tick inside `absorb` (see `document.rs`) can now raise a resource
    // Fatal mid-build; propagating it with `?` would discard a document that is
    // structurally sound up to the cut and hand the user a 39-byte stub — the
    // same loss `digest_internal` already salvages against on the digestion
    // side. Recovery is a FEATURE of Fatal here (user policy 2026-07-28):
    // announce it, keep the partial document, finish the pipeline gracefully.
    // `log_fatal` both emits the `Fatal:` line and latches the status, so the
    // run still reports as failed and never masquerades as clean.
    let built = document
      .absorb(&digested, None)
      .and_then(|()| late_failure::injected_watermark());
    // (nothing after the build stops at the restart watermark: what it left is finished in the memory it has)
    stomach::set_streaming_restart_watermark(None);
    // (a resource Fatal a build binding caught is taken: the build reads no input, `error::record_last_fatal`)
    stomach::take_stashed_resource_fatal();
    if let Err(e) = built {
      if matches!(e.category, error::ErrorCategory::StreamingRestart) {
        // No failure: the caller reruns the document under --streaming, or ends in the one Fatal of a refused rerun
        // (`streaming_restart::refuse_rerun`). What is built goes: serializing it needs the memory that ran out.
        note_end("Building");
        return Err(e);
      }
      e.log_fatal();
      emit_warn(
        "internal",
        "core_interface",
        &format!(
          "convert_document: build stopped early ({:?}/{:?}) — keeping the \
         document built so far",
          e.target, e.category
        ),
      );
      // (the document is finished; the fuse's and the deadline's latch stays, as in the streamed build's cheap partial)
      if !takes_the_cheap_partial(&e) {
        take_the_latch_of_a_kept_document(&e);
      }
    } else if let Err(e) = close_abandoned_document(&mut document) {
      e.log_fatal();
    }
    note_end("Building");

    load_source_latexml_rules();
    // The math parser's `d`-token evidence, read over the whole document before its rewrites (in `--streaming`, as
    // each subtree spills and on the spine before pass 2).
    if !state::get_nomathparse_flag()
      && let Some(root) = document.get_document().get_root_element()
    {
      latexml_math_parser::read_differential_evidence(&document, &root);
    }
    if let Err(e) = finish_document(&mut document) {
      late_failure::keep(&mut document, "convert_document: finishing", &e);
    }
    Ok(document)
  }

  fn digest_internal(&mut self) -> Result<Digested> {
    use latexml_core::common::error::ErrorCategory;
    // Perl `finishDigestion` (Core.pm L214-226): re-collect what a Fatal
    // rescued, then digest whatever input is left — which, after
    // `hard_yank_processing`, is nothing.
    let mut boxes = RESCUED_BOXES.with(|r| std::mem::take(&mut *r.borrow_mut()));
    while gullet::has_more_input() {
      match digest_step_guarded(&mut boxes) {
        Ok(true) => {},
        Ok(false) => break,
        Err(e) => {
          // A streaming-restart stop is not a failure: the CLI reruns the
          // document from the top, so nothing is rescued and the gullet is
          // left for the rerun to rebuild.
          if !matches!(e.category, ErrorCategory::StreamingRestart) {
            hard_yank_processing(boxes);
          }
          return Err(e);
        },
      }
    }
    // (a Fatal stashed in the last step is the digestion's, its boxes kept as for any other)
    if let Some(fatal) = stomach::take_stashed_fatal()
      && let Err(e) = finish_digestion_fatal(fatal, &mut boxes)
    {
      if !matches!(e.category, ErrorCategory::StreamingRestart) {
        hard_yank_processing(boxes);
      }
      return Err(e);
    }
    gullet::flush();
    Ok(Digested::from(List::new(boxes)))
  }

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Mid-level API.

  // options are currently being evolved to accomodate the Daemon:
  //    mode  : the processing mode, ie the pool to preload: TeX or BibTeX
  //    noinitialize : if defined, it does not initialize State.
  //    preamble = names a tex file (or standard_preamble.tex)
  //    postamble = names a tex file (or standard_postamble.tex)

  /// Restriction: `digest_file` runs on a single thread, and should never try branching out.
  fn digest_file(&mut self, mut request: String, options: DigestionOptions) -> Result<Digested> {
    let mut dir = String::new();
    let name;
    // let mut ext = String::new();
    let mode = match options.mode {
      None => DigestionMode::TeX,
      Some(m) => m,
    };

    if pathname::is_literaldata(&request) {
      // ext = mode.extension();
      name = s!("Anonymous String");
    } else if pathname::is_url(&request) {
      // ext = mode.extension();
      name = request.clone();
    } else {
      if let Some(pathname) = pathname::find_source(&request, &mode.extension()) {
        request = pathname;
        // (standard input's is the working directory, below)
        if !pathname::is_stdin_file(Path::new(&request)) {
          dir = pathname::directory(&request);
        }
        name = pathname::file_stem(&request);
        // Perl Core.pm L195-200 unshifts the SOURCE file's directory onto
        // SEARCHPATHS so subsequent `\input`-style lookups resolve relative
        // to the main file. When the user invokes with a bare filename
        // (e.g. `latexml_oxide neurips_2025.tex` from the paper's cwd),
        // `pathname::find` returns the relative match and `pathname::
        // directory` returns an empty string — which then gets pushed
        // onto SEARCHPATHS as a useless entry. Resolve to CWD in that
        // case so the paper-local Chapter/ etc. are reachable.
        if dir.is_empty()
          && let Ok(cwd) = std::env::current_dir()
        {
          dir = cwd.to_string_lossy().to_string();
        }
      // ext = pathname::extension(&request);
      } else {
        let ext_str = s!(".{}", mode.extension());
        let request_base = request.strip_suffix(&ext_str).unwrap_or(&request);
        let message = s!("Can't find {} file {} ", mode, request_base);
        fatal!(Core, MissingFile, message);
      }
    }
    note_begin(&s!("Digesting {} {}", mode, name));
    let main_pool = s!("{}.pool", mode);
    let noinitialize = options.noinitialize.unwrap_or(false);
    if !noinitialize {
      let mut preloads = vec![main_pool];
      preloads.extend(self.preload.clone());
      self.initialize_singletons(preloads)?;
    }
    {
      let source_file = if pathname::is_literaldata(&request) {
        None
      } else {
        Some(request.as_str())
      };
      establish_source_context(source_file, &name, &dir);
    }

    // Reverse order, since last opened is first read!
    if let Some(postamble) = options.postamble {
      self.load_postamble(postamble);
    }

    {
      // Make sure the stomach trick is used very *tightly*, always with a surrounding scope.
      input_content(&request, InputOptions::default())?;
    }

    if let Some(preamble) = options.preamble {
      self.load_preamble(preamble);
    }

    // Now for the Hacky part for BibTeX!!!
    // Perl `Core.pm` L160-162: drain the mouth(s) just opened on the
    // .bib file, run the low-level parser to build a registry of
    // BibEntry objects, then push a literal wrapper TeX block that
    // the LaTeX-side digester reads back as
    //   \begin{bibtex@bibliography}
    //     \ProcessBibTeXEntry{<key1>}
    //     ...
    //   \end{bibtex@bibliography}
    if matches!(mode, DigestionMode::BibTeX) {
      use latexml_engine::pre_bibtex::PreBibTeX;
      let mut bib = PreBibTeX::new_from_gullet(&name);
      match bib.to_tex() {
        Ok(tex) => {
          input_content(&s!("literal:{tex}"), InputOptions::default())?;
        },
        Err(parse_err) => {
          Error!(
            "bibtex",
            "parse_failed",
            s!("Failed to parse BibTeX file {}: {:?}", name, parse_err)
          );
        },
      }
    }

    let list = self.digest_internal()?;
    note_end(&s!("Digesting {} {}", mode, name));
    Ok(list)
  }
}

/// The output mode a document is compiled in (K6 ruling, 2026-09-24).
/// pdflatex's format sets `\pdfoutput=1` (pdftexconfig.tex), and arXiv
/// compiles a source with pdflatex unless its figures are EPS/PS only, which it
/// runs through latex+dvips (a document's own `\pdfoutput=1` in its first lines
/// still selects pdflatex, and still sets the register here). So PDF output
/// is the default, DVI the exception for a source whose included figures are
/// PostScript only or that loads pstricks (its tree's files, when no included
/// figure resolves). Under the `luatex` profile the output is always PDF
/// (luatex85's `\pdfoutput` is `\outputmode`); under `xetex` there is no
/// `\pdfoutput` and `\ifpdf` stays false. arXiv 2605: 95.8 % of 30,079
/// sources are pdflatex ones, and 1,646 of the 1,692 that test `\ifpdf` had
/// taken their DVI branch here.
fn establish_pdf_output_mode(dir: &str) {
  if state::lookup_bool("XETEX_PROFILE") {
    return;
  }
  // The colour stacks `\pdfcolorstackinit` numbers belong to one document.
  state::assign_value("pdfcolorstack_count", 0i64, Some(Scope::Global));
  // A DVI driver class option is the same cue (stream F; `state::dvi_driver_option`): 0908.4150's
  // `\documentclass[12pt,dvips]{article}` ships no figures but is a latex+dvips document; the `pdftex` one the
  // opposite (`state::pdf_driver_option`, 2210.04612).
  // The figures the source includes come next (`state::figure_output_cue`, OXIDIZED_DESIGN_DIVERGENCES #537); only
  // when none resolves, and no pstricks is loaded, does the tree's file inventory decide.
  // (an author's latexml.sty option `pdfoutput`/`nopdfoutput`, preloaded, decides over every cue: OD #1046)
  let pdf = if state::has_value("PDFOUTPUT_OPTION") {
    state::lookup_int("PDFOUTPUT_OPTION") != 0
  } else {
    state::lookup_bool("LUATEX_PROFILE")
      || state::pdf_driver_option()
      || (!state::dvi_driver_option()
        && match state::figure_output_cue() {
          state::FigureOutputCue::Pdf => true,
          state::FigureOutputCue::Dvi => false,
          state::FigureOutputCue::Undecided => !source_figures_are_postscript_only(dir),
        })
  };
  let _ = state::assign_register(
    "\\pdfoutput",
    latexml_core::common::number::Number(i64::from(pdf)).into(),
    Some(Scope::Global),
    Vec::new(),
  );
}

/// Whether the source directory tree's figures are PostScript only, for a source whose included figures decide nothing
/// (`state::FigureOutputCue::Undecided`): it holds an EPS/PS file and no PDF/PNG/JPEG one —
/// arXiv AutoTeX's cue for latex+dvips, which cannot include the others (a source shipping both, an MDPI template's
/// `logo-*.eps` beside PNG figures, 2210.04612, is a pdflatex one). The walk is bounded: a document converted from a
/// large directory (a home directory, say) is not read end to end.
fn source_figures_are_postscript_only(dir: &str) -> bool {
  const MAX_DEPTH: usize = 4;
  const MAX_ENTRIES: usize = 20_000;
  if dir.is_empty() {
    return false;
  }
  let mut stack = vec![(std::path::PathBuf::from(dir), 0usize)];
  let mut seen = 0usize;
  let mut postscript = false;
  while let Some((path, depth)) = stack.pop() {
    let Ok(entries) = std::fs::read_dir(&path) else {
      continue;
    };
    for entry in entries.flatten() {
      seen += 1;
      if seen > MAX_ENTRIES {
        return false;
      }
      let entry_path = entry.path();
      if entry.file_type().is_ok_and(|t| t.is_dir()) {
        if depth < MAX_DEPTH {
          stack.push((entry_path, depth + 1));
        }
        continue;
      }
      let Some(extension) = entry_path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
      else {
        continue;
      };
      match extension.as_str() {
        "eps" | "ps" | "epsf" | "epsi" => postscript = true,
        "pdf" | "png" | "jpg" | "jpeg" => return false,
        _ => {},
      }
    }
  }
  postscript
}

/// Establish the document-global *source context* for a **top-level** document
/// load — `SOURCEFILE`, `SOURCEDIRECTORY`, the front of `SEARCHPATHS`,
/// `GRAPHICSPATHS`, and `\jobname` (Perl Core.pm L195-200). Shared by
/// [`DigestionAPI::digest_file`] (content read from disk) and
/// [`crate::converter::Converter::digest_content_with_provenance`] (content
/// supplied in memory) so the two cannot drift.
///
/// `source_file` is the value for `SOURCEFILE` — the source's path/identity —
/// or `None` for an anonymous/literal source. `jobname` is the bare job name
/// (file stem). `dir` is the source directory (may be empty, e.g. a literal).
///
/// This is for the *main* document only; a nested `\input`/continuation must
/// not reset these document-global values.
pub(crate) fn establish_source_context(source_file: Option<&str>, jobname: &str, dir: &str) {
  if let Some(sf) = source_file {
    state::assign_value("SOURCEFILE", sf.to_string(), None);
  }
  if !dir.is_empty() {
    state::assign_value("SOURCEDIRECTORY", dir.to_string(), None);
  }
  establish_pdf_output_mode(dir);
  state::search_paths_push_front(dir.to_string());
  // Perl Core.pm L200: unshift GRAPHICSPATHS => $dir unless already present.
  if !state::graphics_paths_contains(dir) {
    state::graphics_paths_push_front(dir.to_string());
  }
  install_jobname(jobname);
}

/// Install the job's `\jobname`: a token macro set per conversion, as Perl does (Core.pm:152, :204),
/// so `\meaning\jobname` reads `macro:->jobname`. Perl also sets it after the preloads (`initializeState`
/// runs first, Core.pm:143), but a Perl preload loads no format: expl3's copies of `\jobname`
/// (`\tex_jobname:D`, and `\c_sys_jobname_str` from the l3sys job-start hook) are taken at
/// `\documentclass`, once the job's name is in place. Here a `latexml.sty` / `ar5iv.sty` preload
/// loads the LaTeX format first, so those copies hold the engine's empty placeholder; while
/// `\jobname` is still that placeholder, every copy of it is re-pointed to the job's
/// (`state::rebind_let_copies`) — TeX's answer, since TeX knows the job name before any code runs.
/// That holds for a copy a user's own preload takes too (`\let\myjob\jobname`), where Perl keeps the
/// placeholder (OXIDIZED_DESIGN_DIVERGENCES #347). A later install — the nested `.bib` session's
/// (`bib_session.rs`, BibTeX mode, Core.pm:204) — leaves the document's copies alone, as Perl's
/// fresh definition does. Repro expl3/tex_jobname_is_the_jobname.
fn install_jobname(jobname: &str) {
  let jobname_cs = T_CS!("\\jobname");
  let new = Stored::Expandable(Rc::new(Expandable {
    cs: jobname_cs,
    paramlist: None,
    expansion: Tokens::new(Explode!(jobname)).into(),
    ..Expandable::default()
  }));
  let before_any_job = state::with_meaning(&jobname_cs, |meaning| {
    matches!(meaning, Some(Stored::Expandable(placeholder))
    if match placeholder.get_expansion() {
      None => true,
      Some(ExpansionBody::Tokens(body)) => body.is_empty(),
      Some(ExpansionBody::Closure(_)) => false,
    })
  });
  if before_any_job {
    state::rebind_let_copies(&jobname_cs, &new);
  }
  state::install_definition(new, None);
}

/// Load a `.latexml` file alongside a `.tex` source file.
/// Parses `DefMathRewrite(...)` calls and registers them as rewrite rules.
/// Perl loads these automatically; this provides the equivalent for Rust tests.
///
/// Supported patterns:
///   - Single character: `match => 'a'` -> XPath on XMTok text content
///   - Complex patterns (e.g. `\hat{f}`, `f_D`, `f_\WildCard`): skipped
///   - `scope => 'label:...'`: scoped rewrites via label lookup
///   - `attributes => { role => 'FUNCTION' }`: sets role (and optionally name/meaning)
fn load_latexml_file(path: &str) -> Result<()> {
  use latexml_core::rewrite::{RewriteClause, RewriteOperator, RewritePattern};

  let content = match std::fs::read_to_string(path) {
    Ok(c) => c,
    Err(_) => return Ok(()), // File doesn't exist or can't be read
  };

  for cap in DEF_MATH_REWRITE_RE.captures_iter(&content) {
    let body = &cap[1];

    // Extract match pattern
    let match_str = match MATCH_RE.captures(body) {
      Some(m) => m[1].to_string(),
      None => continue, // No match clause, skip
    };

    // Build attributes map from the attributes => { ... } section
    let mut attrs = HashMap::default();
    if let Some(role_cap) = ROLE_RE.captures(body) {
      attrs.insert("role".to_string(), role_cap[1].to_string());
    }
    if let Some(name_cap) = NAME_ATTR_RE.captures(body) {
      attrs.insert("name".to_string(), name_cap[1].to_string());
    }
    if let Some(meaning_cap) = MEANING_RE.captures(body) {
      attrs.insert("meaning".to_string(), meaning_cap[1].to_string());
    }
    if attrs.is_empty() {
      continue; // No attributes to set
    }

    // Check for optional scope
    let scope_str = SCOPE_RE.captures(body).map(|s| s[1].to_string());

    // Use compile_declare_pattern for all patterns (simple + complex).
    // The .latexml match strings use the same format as \lxDeclare body_text:
    //   'f' (simple), 'f_D' (literal subscript), 'f_\WildCard' (wildcard),
    //   '\hat{f}' (accent), "x^{\prime}" (prime).
    let pat = latexml_core::rewrite::declare::compile_declare_pattern(&match_str);
    if pat.xpath.is_empty() {
      continue; // Unrecognized pattern, skip
    }

    // For math mode, append visibility check to XPath
    let xpath = format!("{}[@_pvis and @_cvis]", pat.xpath);

    // Determine select_count based on pattern type
    let select_count = pat.select_count().or(Some(1usize));

    // Build the rewrite rule
    let mut clauses = Vec::new();

    // Add scope clause if present
    if let Some(ref scope) = scope_str {
      clauses.push(RewriteClause::new_uncompiled(
        RewriteOperator::Scope,
        RewritePattern::String(scope.clone()),
      ));
    }

    // Add match clause (pre-compiled as XPath string)
    clauses.push(RewriteClause::new_uncompiled(
      RewriteOperator::Match,
      RewritePattern::String(xpath),
    ));

    // Add attributes clause
    clauses.push(RewriteClause::new_compiled(
      RewriteOperator::Attributes,
      RewritePattern::String(String::new()),
    ));

    let rewrite = Rewrite::from_clauses(
      RewriteOptions {
        attributes_map: Some(attrs),
        is_math: true,
        select_count,
        wildcard_paths: pat.wildcard_paths.clone(),
        declare_filter: Some(pat),
        ..RewriteOptions::default()
      },
      clauses,
    );

    state::push_value("DOCUMENT_REWRITE_RULES", rewrite)?;
  }

  Ok(())
}

/// Where an `\lxDeclare` applies (Perl `Rewrite::compile_clause`'s `scope` clause, Rewrite.pm:298-311):
/// the whole document (no scope, or one Perl does not recognize and ignores), the element with an
/// id and what it holds (`id:S2`; a `label:` resolved to its element's id), or nowhere — a label no
/// element carries, which Perl compiles to an id-less XPath that selects nothing.
enum DeclarationScope {
  Everywhere,
  Within(String),
  Nowhere,
}

impl DeclarationScope {
  fn resolve(document: &Document, scope: &str) -> Self {
    if scope.is_empty() {
      DeclarationScope::Everywhere
    } else if let Some(id) = scope.strip_prefix("id:") {
      DeclarationScope::Within(id.to_string())
    } else if let Some(label) = scope.strip_prefix("label:") {
      document
        .lookup_rewrite_label(label)
        .or_else(|| document.lookup_rewrite_label(&format!("LABEL:{label}")))
        .map_or(DeclarationScope::Nowhere, DeclarationScope::Within)
    } else {
      DeclarationScope::Everywhere
    }
  }

  /// Does the scope hold `node`: it or an ancestor carries the id, or — in a streaming fragment —
  /// the id is one of the fragment's ancestors (`Document::fragment_ancestor_ids`).
  fn covers(&self, document: &Document, node: &libxml::tree::Node) -> bool {
    match self {
      DeclarationScope::Everywhere => true,
      DeclarationScope::Nowhere => false,
      DeclarationScope::Within(id) => {
        if document.fragment_ancestor_ids.contains(id) {
          return true;
        }
        let mut current = Some(node.clone());
        while let Some(element) = current {
          if element
            .get_attribute_ns("id", latexml_core::common::xml::XML_NS)
            .as_deref()
            == Some(id.as_str())
            || element.get_property("id").as_deref() == Some(id.as_str())
          {
            return true;
          }
          current = element.get_parent();
        }
        false
      },
    }
  }
}

/// Apply \lxDeclare declarations to the document.
/// Simple fast-path: matches single-token patterns in XMTok elements
/// and sets role/name/meaning attributes.
fn apply_lx_declarations(document: &mut Document) {
  let decls_str = match state::lookup_value("LATEXML_DECLARATIONS") {
    Some(Stored::String(s)) => arena::with(s, |r| r.to_string()),
    _ => return,
  };
  if decls_str.is_empty() {
    return;
  }

  // Parse declarations:
  // "token_text\trole\tname\tmeaning\tdecl_id\tmatch_font\tscope".
  // match_font (font_attribute_string of the digested pattern, e.g.
  // "italic"/"bold") makes matching font-aware: a plain italic `$x$` declaration
  // must not annotate a bold `\mathbf{x}` — different fonts denote different
  // meanings; empty when the pattern carried no distinguishing font.
  // scope is the declaration's (`get_declaration_scope`), resolved here as the
  // rewrite rule resolves it (`Rewrite::compile_clause`).
  let declarations: Vec<(&str, &str, &str, &str, &str, &str, DeclarationScope)> = decls_str
    .lines()
    .filter_map(|line| {
      let parts: Vec<&str> = line.splitn(7, '\t').collect();
      if parts.len() >= 4 {
        Some((
          parts[0],
          parts[1],
          parts[2],
          parts[3],
          *parts.get(4).unwrap_or(&""),
          *parts.get(5).unwrap_or(&""),
          DeclarationScope::resolve(document, parts.get(6).unwrap_or(&"")),
        ))
      } else {
        None
      }
    })
    .collect();

  if declarations.is_empty() {
    return;
  }

  // Find all XMTok elements in the document and apply matching declarations.
  // Skip tokens already marked by the rewrite system (_matched) — these were
  // handled by subscript/prime/wildcard patterns which take precedence.
  let xmtoks = document.findnodes("descendant-or-self::ltx:XMTok", None);
  for mut tok in xmtoks {
    if tok.has_attribute("_matched") {
      continue;
    }
    let content = tok.get_content();
    let tok_name = tok.get_attribute("name").unwrap_or_default();

    // The latest declaration wins, as Perl's `UnshiftValue` puts each rule before the earlier ones
    // and a matched node is skipped by the rest (latexml.sty.ltxml:564; Rewrite.pm select).
    for (pattern, role, name, meaning, decl_id, match_font, scope) in declarations.iter().rev() {
      let (pattern, role, name, meaning, decl_id, match_font) =
        (*pattern, *role, *name, *meaning, *decl_id, *match_font);
      // Match by content text, or by XMTok name attribute (for CS patterns like \circ)
      let matches = content == pattern
        || (!tok_name.is_empty() && pattern.starts_with('\\') && pattern[1..] == tok_name);
      if matches {
        // Font-class check (mirrors declare_node_matches in the rewrite path):
        // discriminate only on the meaningful font *classes* — bold vs not,
        // caligraphic/typewriter family — NOT on an exact font-string match.
        // Exact equality is wrong here because the declaration's digested frame
        // font (e.g. "italic") differs from an upright operator token's font
        // even when they should match (e.g. `$*$` → the ∗ COMPOSEOP token).
        // A plain/italic declaration rejects bold/caligraphic/typewriter tokens
        // (so italic `$x$` skips bold `\mathbf{x}`); a declaration that is
        // itself bold/caligraphic/typewriter requires the token to share it.
        {
          let tf = document.get_node_font(&tok);
          let tok_bold = tf
            .get_series()
            .map(|s| s.as_ref() == "bold")
            .unwrap_or(false);
          let tok_fam = tf.get_family();
          let tok_cal = tok_fam
            .as_ref()
            .map(|f| f.as_ref() == "caligraphic")
            .unwrap_or(false);
          let tok_tt = tok_fam
            .as_ref()
            .map(|f| f.as_ref() == "typewriter")
            .unwrap_or(false);
          let decl_bold = match_font.contains("bold");
          let decl_cal = match_font.contains("caligraphic");
          let decl_tt = match_font.contains("typewriter");
          if tok_bold != decl_bold || tok_cal != decl_cal || tok_tt != decl_tt {
            continue;
          }
        }
        if !scope.covers(document, &tok) {
          continue; // Outside the declaration's scope
        }
        if !role.is_empty() {
          let _ = tok.set_attribute("role", role);
        }
        if !name.is_empty() {
          let _ = tok.set_attribute("name", name);
        }
        if !meaning.is_empty() {
          let _ = tok.set_attribute("meaning", meaning);
        }
        if !decl_id.is_empty() {
          let _ = tok.set_attribute("decl_id", decl_id);
        }
        break; // The latest matching declaration wins
      }
    }
  }
}

/// Fallback parser for unparseable math expressions.
/// Perl: MathParser.pm parse_kludge().
/// Balances OPEN/CLOSE delimiters by wrapping matched groups in XMWrap.
/// Uses document.wrap_nodes for proper namespace handling.
/// Renumber xml:ids inside parsed XMath subtrees so they are sequential in
/// document order. The Marpa parser explores multiple parse alternatives,
/// consuming ID counter slots for pruned nodes (e.g. m1.1, m1.7, m1.12
/// instead of m1.1, m1.2, m1.3). This pure post-processing pass reassigns
/// IDs after all pruning is complete.
///
/// Optimized: single DFS walk per XMath (not XPath), O(1) parent-prefix
/// lookup via ID string parsing, and allocation reuse across Math nodes.
fn renumber_math_ids(document: &mut Document) {
  let xml_ns = "http://www.w3.org/XML/1998/namespace";
  let math_nodes = document.findnodes("descendant-or-self::ltx:Math[@text]", None);

  // Reuse allocations across Math nodes
  let mut id_entries: Vec<(libxml::tree::Node, String)> = Vec::new();
  let mut idref_entries: Vec<(libxml::tree::Node, String)> = Vec::new();
  let mut id_map: rustc_hash::FxHashMap<String, String> = rustc_hash::FxHashMap::default();
  let mut referenced_ids: rustc_hash::FxHashSet<String> = rustc_hash::FxHashSet::default();

  for mut math_node in math_nodes {
    let math_id = match math_node.get_attribute_ns("id", xml_ns) {
      Some(id) => id,
      None => continue,
    };

    let xmath_nodes = document.findnodes("ltx:XMath", Some(&math_node));
    for xmath in xmath_nodes {
      id_entries.clear();
      idref_entries.clear();
      id_map.clear();
      referenced_ids.clear();

      // Single DFS walk collects both xml:id and idref nodes in document order
      renumber_collect_dfs(
        &xmath,
        xml_ns,
        &format!("{math_id}."),
        &mut id_entries,
        &mut idref_entries,
      );
      if id_entries.is_empty() {
        continue;
      }

      // Collect all referenced IDs (from XMRef idref attributes)
      for (_, idref) in &idref_entries {
        referenced_ids.insert(idref.clone());
      }

      // Strip xml:id from XMTok elements that are not referenced by any XMRef.
      // The math parser assigns xml:ids to all tokens during parsing, but only
      // structural nodes (XMApp, XMDual) and explicitly referenced tokens need them.
      // Orphan XMTok ids inflate the renumbering counter causing ID gaps.
      {
        let mut stripped = false;
        for (node, id) in &mut id_entries {
          if node.get_name() == "XMTok" && !referenced_ids.contains(id.as_str()) {
            document.unrecord_id(id);
            let _ = node.remove_attribute("xml:id");
            let _ = node.remove_attribute_ns("id", xml_ns);
            id.clear(); // mark for removal
            stripped = true;
          }
        }
        if stripped {
          id_entries.retain(|(_, id)| !id.is_empty());
        }
      }

      if id_entries.is_empty() {
        continue;
      }

      // Build old→new mapping. Flat sequential numbering under the math_id prefix,
      // matching Perl's approach of assigning all IDs at the same level.
      let mut counter = 0u32;
      let mut any_changed = false;
      for (_node, old_id) in &id_entries {
        counter += 1;
        let new_id = format!("{math_id}.{counter}");
        if new_id != *old_id {
          any_changed = true;
        }
        id_map.insert(old_id.clone(), new_id);
      }

      if !any_changed {
        continue;
      }

      // Apply new xml:ids in TWO passes to avoid idstore collisions.
      // A new id like "m1.1" would collide with an old "m1.1" still in the
      // idstore if we interleave unrecord+record. Strip all first, then assign.
      let mut nodes_to_update: Vec<(libxml::tree::Node, String)> = Vec::new();
      for (mut node, old_id) in id_entries.drain(..) {
        if let Some(new_id) = id_map.get(&old_id)
          && new_id != &old_id
        {
          document.unrecord_id(&old_id);
          let _ = node.remove_attribute("xml:id");
          let _ = node.remove_attribute_ns("id", xml_ns);
          nodes_to_update.push((node, new_id.clone()));
        }
      }
      for (mut node, new_id) in nodes_to_update {
        let _ = document.set_attribute(&mut node, "xml:id", &new_id);
      }

      // Update idrefs
      for (mut node, old_idref) in idref_entries.drain(..) {
        if let Some(new_idref) = id_map.get(&old_idref)
          && new_idref != &old_idref
        {
          let _ = node.set_attribute("idref", new_idref);
        }
      }

      // Reset _ID_counter__ on the Math node to the final count
      let _ = math_node.set_attribute("_ID_counter__", &counter.to_string());
    }
  }
}

/// DFS walk collecting nodes with xml:id and idref attributes in document order.
/// Stops at nested `Math` elements (which have their own parsing scope).
fn renumber_collect_dfs(
  node: &libxml::tree::Node,
  xml_ns: &str,
  own_ids: &str,
  id_entries: &mut Vec<(libxml::tree::Node, String)>,
  idref_entries: &mut Vec<(libxml::tree::Node, String)>,
) {
  // (an `ltx:anchor`'s is the author's name for a link's target, `\hypertarget{def:a}{…}`: 2109.03678)
  if let Some(id) = node.get_attribute_ns("id", xml_ns)
    && (node.get_name() != "anchor" || id.starts_with(own_ids))
  {
    id_entries.push((node.clone(), id));
  }
  if let Some(idref) = node.get_attribute("idref") {
    idref_entries.push((node.clone(), idref));
  }
  for child in node.get_child_elements() {
    // Skip nested Math elements — they have their own parsing scope
    if child.get_name() == "Math" {
      continue;
    }
    renumber_collect_dfs(&child, xml_ns, own_ids, id_entries, idref_entries);
  }
}

/// The spill observer of a `--streaming` run with no math parsing: the spilled subtree's words, for the title-page
/// check (latexml_engine `base_utilities::frontmatter::title_page_check`).
fn observe_spilled_words(_document: &Document, node: &libxml::tree::Node) {
  latexml_engine::base_utilities::note_spilled_words(node);
}

/// The spill observer of a `--streaming` run: the size math parsing's time budget reads, the math parser's `d`-token
/// evidence, then the spilled subtree's words.
fn observe_spilled_evidence_and_words(document: &Document, node: &libxml::tree::Node) {
  stomach::time_budget::note_spilled(node);
  latexml_math_parser::read_differential_evidence(document, node);
  observe_spilled_words(document, node);
}

#[cfg(test)]
mod tests {
  use super::{LATEXML_VERSION, parse_preload_spec, source_figures_are_postscript_only};

  /// arXiv's latex+dvips cue (the K6 ruling, AutoTeX): figures that are PostScript only keep DVI output; a PDF/PNG
  /// figure beside them (2210.04612's MDPI `logo-*.eps` beside PNG figures), a PDF/PNG-only source and a literal (no
  /// directory) take PDF output.
  #[test]
  fn postscript_figures_select_dvi_output() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    std::fs::write(root.join("paper.tex"), "x").expect("write");
    let root_str = root.to_str().expect("utf-8 path");
    assert!(!source_figures_are_postscript_only(root_str));
    std::fs::create_dir(root.join("figs")).expect("mkdir");
    std::fs::write(root.join("figs").join("plot.EPS"), "x").expect("write");
    assert!(source_figures_are_postscript_only(root_str));
    std::fs::write(root.join("fig.png"), "x").expect("write");
    assert!(!source_figures_are_postscript_only(root_str));
    assert!(!source_figures_are_postscript_only(""));
  }

  /// The arms that keep a document and finish it after a Fatal (the digestion's end, the eager build, a streamed
  /// fragment's build) take the latch the math parser reads (`take_the_latch_of_a_kept_document`): every Fatal but the
  /// fuse's and the deadline's, which stop a streamed run with the cheap partial and keep it. A spent `IfLimit` gets its
  /// budget afresh. (No probe raised a loop in a fragment's build: a deferred `\title`'s loop fires in the digestion.)
  #[test]
  fn a_kept_document_takes_the_math_parsers_latch() {
    use latexml_core::{
      Fatal, Result,
      common::error::{
        self, ErrorCategory, ErrorTarget, initialize_report, take_last_resource_fatal,
      },
      state, stomach,
    };
    fn raise(category: ErrorCategory) -> latexml_core::Error {
      let raised = || -> Result<()> {
        match category {
          ErrorCategory::TokenLimit => Fatal!(Timeout, TokenLimit, "token limit"),
          ErrorCategory::PushbackLimit => Fatal!(Timeout, PushbackLimit, "pushback limit"),
          ErrorCategory::Recursion => Fatal!(Timeout, Recursion, "cycle"),
          ErrorCategory::IfLimit => Fatal!(Timeout, IfLimit, "if limit"),
          ErrorCategory::GroupLimit => Fatal!(Timeout, GroupLimit, "group limit"),
          ErrorCategory::MemoryBudget => Fatal!(Timeout, MemoryBudget, "fuse"),
          _ => Fatal!(Timeout, Convert, "deadline"),
        }
      };
      let e = raised().unwrap_err();
      stomach::take_stashed_resource_fatal();
      e
    }
    let rows = [
      (ErrorCategory::TokenLimit, false),
      (ErrorCategory::PushbackLimit, false),
      (ErrorCategory::Recursion, false),
      (ErrorCategory::IfLimit, false),
      (ErrorCategory::GroupLimit, false),
      (ErrorCategory::MemoryBudget, true),
      (ErrorCategory::Convert, true),
    ];
    for (category, cheap) in rows {
      initialize_report();
      state::set_if_limit(10);
      state::set_if_count(12);
      let e = raise(category);
      assert!(matches!(e.target, ErrorTarget::Timeout));
      // (the build arms' rule, `convert_document` and `stream_pass1`)
      let partial = super::takes_the_cheap_partial(&e);
      if !partial {
        super::take_the_latch_of_a_kept_document(&e);
      }
      let refreshed = if matches!(e.category, ErrorCategory::IfLimit) {
        22
      } else {
        10
      };
      assert_eq!(
        (
          partial,
          take_last_resource_fatal().is_some(),
          error::resource_fatal_latched(),
          state::if_limit()
        ),
        (cheap, cheap, true, refreshed),
        "{:?}",
        e.category
      );
    }
    initialize_report();
    state::set_if_limit(0);
    state::set_if_count(0);
  }

  fn opts(v: &[&str]) -> Vec<String> { v.iter().map(|s| s.to_string()).collect() }

  /// #320: `LATEXML_VERSION` must be a bare `X.Y.Z` (three integer components,
  /// no `-rc`/pre-release) so BookML's version-gate parse works. Guards against a
  /// future "simplify to `env!(\"CARGO_PKG_VERSION\")`" that would re-add `-rc1`.
  #[test]
  fn latexml_version_is_bare_xyz() {
    let parts: Vec<&str> = LATEXML_VERSION.split('.').collect();
    assert_eq!(
      parts.len(),
      3,
      "LATEXML_VERSION must be X.Y.Z, got {LATEXML_VERSION:?}"
    );
    for p in &parts {
      assert!(
        !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()),
        "component {p:?} is not a bare integer in {LATEXML_VERSION:?}"
      );
    }
  }

  #[test]
  fn preload_no_brackets_no_ext() {
    assert_eq!(
      parse_preload_spec("latexml"),
      ("latexml".into(), "sty".into(), opts(&[]))
    );
  }

  #[test]
  fn preload_no_brackets_with_ext() {
    assert_eq!(
      parse_preload_spec("ar5iv.sty"),
      ("ar5iv".into(), "sty".into(), opts(&[]))
    );
    assert_eq!(
      parse_preload_spec("TeX.pool"),
      ("TeX".into(), "pool".into(), opts(&[]))
    );
  }

  #[test]
  fn preload_front_brackets_with_options() {
    // The historical-bug fixture: front-bracket form must produce a real name.
    assert_eq!(
      parse_preload_spec("[ids,mathlexemes]latexml.sty"),
      (
        "latexml".into(),
        "sty".into(),
        opts(&["ids", "mathlexemes"])
      )
    );
    assert_eq!(
      parse_preload_spec("[dvipsnames]color.sty"),
      ("color".into(), "sty".into(), opts(&["dvipsnames"]))
    );
  }

  #[test]
  fn preload_class_with_options() {
    assert_eq!(
      parse_preload_spec("[twocolumn,11pt]article.cls"),
      ("article".into(), "cls".into(), opts(&["twocolumn", "11pt"]))
    );
  }

  #[test]
  fn preload_options_trimmed_and_empty_stripped() {
    assert_eq!(
      parse_preload_spec("[ a , b ,, c ]name.sty"),
      ("name".into(), "sty".into(), opts(&["a", "b", "c"]))
    );
  }

  #[test]
  fn preload_empty_brackets() {
    assert_eq!(
      parse_preload_spec("[]name.sty"),
      ("name".into(), "sty".into(), opts(&[]))
    );
  }

  #[test]
  fn preload_unmatched_bracket_falls_through() {
    // No closing `]` ⇒ treat the whole spec as the base, no options.
    assert_eq!(
      parse_preload_spec("[opt"),
      ("[opt".into(), "sty".into(), opts(&[]))
    );
  }

  #[test]
  fn preload_dot_in_name_uses_last_segment_as_ext() {
    assert_eq!(
      parse_preload_spec("foo.bar.sty"),
      ("foo.bar".into(), "sty".into(), opts(&[]))
    );
  }
}
