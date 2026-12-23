// clap's `derive(Parser)` builds the whole CLI (~150 options) in one generated function: one large frame at opt-level 0,
// once per process. A lint attribute on `Cli` does not reach the derived impl, hence the crate level. The lint is nightly
// clippy's; `unknown_lints` keeps stable clippy quiet about it.
#![allow(unknown_lints, clippy::large_unopt_stack_frames)]

use std::{
  alloc::Layout, cell::RefCell, error::Error, fs::File, io::prelude::*, path::Path, process, rc::Rc,
};

use clap::Parser;
use latexml::{
  alloc_hook::HookedAlloc,
  converter::Converter,
  streaming_restart::{release_before_rerun, resolve_streaming, restart_budget, restart_watermark},
};
use latexml_core::common::{
  Config, DataSize, DigestionMode, OutputFormat, RUNAWAY_ABSORB_LIMIT, RUNAWAY_IF_LIMIT,
  error::emit_info,
};
use latexml_post::extract::Whatsout;

/// Per-process allocator: mimalloc avoids glibc's arena-mutex contention
/// which dominates multi-process workloads (seen as 3.4x slowdown at 16 workers).
/// A null result ends in [`custom_alloc_error_hook`] ([`HookedAlloc`]).
#[cfg(not(feature = "dhat-heap"))]
#[global_allocator]
static GLOBAL: HookedAlloc<mimalloc::MiMalloc> = HookedAlloc::new(mimalloc::MiMalloc);

/// Heap-profiling allocator (`--features dhat-heap`): replaces mimalloc so dhat
/// can attribute every allocation to its call site. Diagnostic only.
#[cfg(feature = "dhat-heap")]
#[global_allocator]
static GLOBAL: HookedAlloc<dhat::Alloc> = HookedAlloc::new(dhat::Alloc);

/// `--xsltparameter` is checked as it is read, as bin/latexmlpost L354-356 fails on a malformed one (#803).
fn xslt_parameter_arg(param: &str) -> Result<String, String> {
  match latexml::post::parse_xslt_parameter(param) {
    Some(_) => Ok(param.to_string()),
    None => Err("not in recognized format: 'name:value' (or 'name=value')".to_string()),
  }
}

/// Accepted `--format` values (case-insensitive, normalized to lowercase; `html`
/// is `html5`, Perl `Config.pm` L436). Matches `post::default_stylesheet` plus
/// `xml`; Perl `Config.pm` L550 similarly rejects an unrecognized target format.
fn format_arg(raw: &str) -> Result<String, String> {
  let lower = raw.to_ascii_lowercase();
  match lower.as_str() {
    "html" => Ok("html5".to_string()),
    "html5" | "xhtml" | "xml" | "epub" | "epub3" => Ok(lower),
    _ => Err(format!(
      "unrecognized format '{raw}' (expected one of: html5, html, xhtml, xml, epub, epub3)"
    )),
  }
}

/// Perl `Config.pm` `_checkOptionValue` (L604-609): the first choice `value` is a prefix of, else a usage error
/// naming the choices (Perl croaks).
fn check_option_value(option: &str, value: &str, choices: &[&str]) -> Result<String, String> {
  choices
    .iter()
    .find(|choice| !value.is_empty() && choice.starts_with(value))
    .map(|choice| choice.to_string())
    .ok_or_else(|| {
      format!(
        "Value for {option}, {value}, doesn't match {}",
        choices.join(", ")
      )
    })
}

/// The sectioning levels `--splitat` names (Perl's `splitancestors` keys, Config.pm L496-501), shallowest first.
const SPLIT_LEVELS: [&str; 5] = ["part", "chapter", "section", "subsection", "subsubsection"];

/// `--splitat` of a splitting run: a level, or a prefix of one, the shallowest (Config.pm L509
/// `_checkOptionValue`, whose hash order leaves `sub` to chance). Any other element name still splits at
/// it, with the Warning returned beside it: Perl refuses it, and `--splitpath` is its form.
fn resolve_splitat(value: &str) -> (&str, Option<String>) {
  match check_option_value("--splitat", value, &SPLIT_LEVELS) {
    Ok(level) => (
      SPLIT_LEVELS
        .iter()
        .find(|l| **l == level)
        .copied()
        .unwrap_or(value),
      None,
    ),
    Err(message) => (
      value,
      Some(format!(
        "{message}; splitting at //ltx:{value} (--splitpath='//ltx:{value}' says so)"
      )),
    ),
  }
}

/// `--splitnaming`: a naming strategy, or a prefix of one (Config.pm L507).
fn splitnaming_arg(raw: &str) -> Result<String, String> {
  check_option_value("--splitnaming", raw, &[
    "id",
    "idrelative",
    "label",
    "labelrelative",
  ])
}

/// `--navigationtoc`: lowercased, one of `navtocstyles` (Config.pm L472-480); `none` asks for none.
fn navigationtoc_arg(raw: &str) -> Result<String, String> {
  let lower = raw.to_lowercase();
  match lower.as_str() {
    "context" | "normal" | "none" => Ok(lower),
    _ => Err(format!("{raw} is not a recognized style of navigation TOC")),
  }
}

/// Accepted `--whatsin` values (case-insensitive, normalized to lowercase).
fn whatsin_arg(raw: &str) -> Result<String, String> {
  let lower = raw.to_ascii_lowercase();
  match lower.as_str() {
    "document" | "fragment" | "math" | "archive" | "directory" | "xml" => Ok(lower),
    _ => Err(format!(
      "unrecognized --whatsin '{raw}' (expected one of: document, fragment, math, archive, directory, xml)"
    )),
  }
}

/// Accepted `--whatsout` values (case-insensitive, normalized to lowercase).
/// Delegates to `Whatsout::from_cli` so `archive::*` variants stay in sync.
fn whatsout_arg(raw: &str) -> Result<String, String> {
  let lower = raw.to_ascii_lowercase();
  match Whatsout::from_cli(&lower) {
    Some(_) => Ok(lower),
    None => Err(format!(
      "unrecognized --whatsout '{raw}' (expected one of: document, fragment, math, archive)"
    )),
  }
}

/// LaTeXML-oxide: convert TeX/LaTeX documents to XML/HTML/MathML
#[derive(Parser, Debug)]
// `args_override_self`: an option given twice keeps its last value, as GetOpt::Long does (#530).
#[command(name = "latexml_oxide", version = latexml::identity::VERSION_WITH_REVISION, about)]
#[command(args_override_self = true)]
#[cfg_attr(
  feature = "runtime-bindings",
  command(
    after_help = "Bindings: \\usepackage{mypkg} (or --preload=mypkg.sty) loads a runtime binding \
                        mypkg.sty.rhai (myclass.cls.rhai for a class) found beside the document or on --path, \
                        before the built-in one; see docs/parity/RHAI_BINDINGS_GUIDE.md. A binding may run external \
                        programs (each named by an Info line); set LATEXML_DISABLE_SHELL_ESCAPE=1 to refuse them \
                        (docs/release/SAFETY.md)."
  )
)]
struct Cli {
  /// The TeX/LaTeX source file(s) to convert (overridden by --source). A `.bib`,
  /// a `.zip`/`.tar.gz` archive, or a directory is auto-detected. Several files
  /// given side-by-side (`main.tex supplement.tex`) are converted independently
  /// and joined into one document, main first, the rest as appendices.
  #[arg(value_name = "SOURCE")]
  source_positional: Vec<String>,

  /// Output file (default: stdout). The extension can imply --format (e.g.
  /// .html → html5, .xml → xml, .zip → archive).
  #[arg(long, alias = "destination")]
  dest: Option<String>,

  /// Source file, overriding the positional SOURCE argument.
  #[arg(long)]
  source: Option<String>,

  /// Output format: html5, html, xhtml, xml, epub, epub3. Inferred from the
  /// --dest extension when omitted; falls back to xml.
  #[arg(long, value_parser = format_arg)]
  format: Option<String>,

  /// Shortcut for --format=xml: emit the raw LaTeXML XML with no HTML
  /// post-processing.
  #[arg(long)]
  xml: bool,

  /// Custom XSLT stylesheet path (overrides the format's built-in default).
  #[arg(long)]
  stylesheet: Option<String>,

  // === Post-processing flags ===
  /// Enable HTML/MathML post-processing (auto-enabled for HTML/ePub formats).
  #[arg(long, overrides_with = "nopost")]
  post: bool,

  /// Skip post-processing, emitting the raw LaTeXML XML even for an
  /// HTML-implying destination.
  #[arg(long, overrides_with = "post")]
  nopost: bool,

  /// Generate Presentation MathML (on by default for HTML formats).
  #[arg(long, alias = "presentationmathml", overrides_with = "nopmml")]
  pmml: bool,

  /// Suppress Presentation MathML even when the format would enable it.
  #[arg(long, alias = "nopresentationmathml", overrides_with = "pmml")]
  nopmml: bool,

  /// Generate Content MathML.
  #[arg(long, alias = "contentmathml", overrides_with = "nocmml")]
  cmml: bool,

  /// Suppress Content MathML.
  #[arg(long, alias = "nocontentmathml", overrides_with = "cmml")]
  nocmml: bool,

  /// Keep the intermediate XMath in the output alongside MathML (also --keepXMath, Perl's spelling).
  #[arg(long, aliases = ["xmath", "keepXMath"], overrides_with = "noxmath")]
  #[arg(name = "keepXMath")]
  keep_xmath: bool,

  /// Drop the XMath representation from the output.
  #[arg(long, alias = "nokeepXMath", overrides_with = "keepXMath")]
  noxmath: bool,

  /// Wrap MathML in a `<semantics>` element with the TeX source as annotation.
  #[arg(long, overrides_with = "nomathtex")]
  mathtex: bool,

  /// Suppress the TeX-source annotation on MathML.
  #[arg(long, overrides_with = "mathtex")]
  nomathtex: bool,

  /// Add a UnicodeMath (plain-text math) annotation to the MathML, after any
  /// Content MathML and before the TeX one; with --nopmml and no --cmml,
  /// UnicodeMath is the only math output.
  #[arg(long, overrides_with = "nounicodemath")]
  unicodemath: bool,

  /// Suppress the UnicodeMath annotation (the default).
  #[arg(long, overrides_with = "unicodemath")]
  nounicodemath: bool,

  /// Replace invisible-times operators (U+2062) with a zero-width space.
  #[arg(long, overrides_with = "invisibletimes")]
  noinvisibletimes: bool,

  /// Keep invisible-times operators (the default). If both are given, the last
  /// one on the command line wins (Perl GetOpt::Long).
  #[arg(long, overrides_with = "noinvisibletimes")]
  invisibletimes: bool,

  /// Remap styled alphanumerics to Unicode's Plane-1 Mathematical Alphanumeric
  /// Symbols (the default). If both --plane1 and --noplane1 are given, the last
  /// one on the command line wins (Perl GetOpt::Long).
  #[arg(long, overrides_with = "noplane1")]
  plane1: bool,

  /// Keep styled alphanumerics as ASCII and carry the style in a `mathvariant`
  /// attribute instead of remapping to Plane-1 codepoints, whose font coverage
  /// is patchy and which some screen readers announce poorly.
  #[arg(long, overrides_with = "plane1")]
  noplane1: bool,

  /// Remap to Plane-1 only for the variants whose doubly-styled blocks are
  /// worst supported (script, fraktur, double-struck), and to the simpler
  /// variant: `\mathbf{\mathcal{E}}` becomes the plain script codepoint rather
  /// than a bold-script one no font has. Implies --plane1.
  #[arg(long, overrides_with = "nohackplane1")]
  hackplane1: bool,

  /// Undo --hackplane1 (the default). If both are given, the last one wins (Perl `hackplane1!`).
  #[arg(long, overrides_with = "hackplane1")]
  nohackplane1: bool,

  /// Suppress the built-in CSS/JS resources and the document's own (a remote stylesheet a
  /// package binding requires, such as Font Awesome's, stays linked).
  #[arg(long, overrides_with = "defaultresources")]
  nodefaultresources: bool,

  /// Include the built-in CSS/JS resources (the default). If both are given,
  /// the last one on the command line wins (Perl GetOpt::Long).
  #[arg(long, overrides_with = "nodefaultresources")]
  defaultresources: bool,

  /// Keep no `LaTeXML-oxide.cache` in the destination directory: the generated image names restart at `x1` each run
  /// (Perl's `nocache`, `Post.pm` L678).
  #[arg(long, overrides_with = "cache")]
  nocache: bool,

  /// Keep the image names of the destination directory in its `LaTeXML-oxide.cache` (the default, as Perl's
  /// `LaTeXML.cache`), so a rerun or another document converted into it keeps them. If both are given, the last one
  /// on the command line wins.
  #[arg(long, overrides_with = "nocache")]
  cache: bool,

  /// Omit source comments from the output.
  #[arg(long, overrides_with = "comments")]
  nocomments: bool,

  /// Preserve source `%` comments in the output. This Rust port omits them by
  /// default (Perl keeps them). If both are given, the last one on the command
  /// line wins (Perl GetOpt::Long).
  // Divergence from Perl's default-on: see OXIDIZED_DESIGN #2.
  #[arg(long, overrides_with = "nocomments")]
  comments: bool,

  /// Strict mode: treat selected recoverable conditions as hard errors.
  // Perl Core.pm L43: State STRICT.
  #[arg(long)]
  strict: bool,

  /// Raw-load the `.sty` and `.cls` files that have no LaTeXML binding from the
  /// search path (the default for a document since v0.8.0; bindings still win).
  /// If both --includestyles and --noincludestyles are given, the last one wins.
  // Perl --includestyles / Core.pm L55-57: sets INCLUDE_STYLES + INCLUDE_CLASSES.
  // Default on, unlike Perl: OXIDIZED_DESIGN_DIVERGENCES #1080.
  #[arg(long, overrides_with = "noincludestyles")]
  includestyles: bool,

  /// Perl LaTeXML's default: load only LaTeXML's own bindings; a package
  /// without one is skipped with a missing_file warning, a class falls back to
  /// OmniBus (as `--preload='[norawstyles,norawclasses]latexml.sty'` does).
  #[arg(long, overrides_with = "includestyles")]
  noincludestyles: bool,

  /// Reuse an existing `.bbl` file instead of running BibTeX (for arXiv-style
  /// builds that ship their bibliography pre-compiled).
  #[arg(long)]
  nobibtex: bool,

  /// Process the input as a BibTeX `.bib` bibliography. Auto-detected when
  /// SOURCE ends in `.bib` or starts with `literal:@`.
  #[arg(long)]
  bibtex: bool,

  /// Disable math parsing (leave formulae as unparsed token lists).
  #[arg(long, alias = "noparse", overrides_with = "mathparse")]
  nomathparse: bool,

  /// Enable math parsing (the default). Restores it if a profile/package
  /// disabled it. If both are given, the last one on the command line wins
  /// (Perl GetOpt::Long).
  #[arg(long, overrides_with = "nomathparse")]
  mathparse: bool,

  /// Emit source locators: record each construct's source range as a
  /// `data-sourcepos` attribute, plus a document-level tag→file table. Off by
  /// default (a normal conversion pays nothing for it). Powers editor/preview
  /// sync and precise linting. Also enabled via `LATEXML_SOURCE_MAP=1`.
  // Issues #47/#92; see docs/performance/SOURCE_PROVENANCE.md.
  #[arg(long = "source-map")]
  source_map: bool,

  /// Disable section numbering.
  #[arg(long, alias = "nosectionnumbers", overrides_with = "numbersections")]
  nonumbersections: bool,

  /// Enable section numbering (the default). Restores it if a profile/package
  /// turned it off. If both are given, the last one on the command line wins
  /// (Perl GetOpt::Long).
  #[arg(long, overrides_with = "nonumbersections")]
  numbersections: bool,

  /// Vector-SVG fast path for PDF graphics. `0` (default): PDFs at most
  /// 500 KiB, raster-bearing ones included, go through the SVG converters
  /// (mutool → pdftocairo), falling back to PNG on failure, oversized output or a
  /// raster drawn larger than its pixels.
  /// `N > 0` forces the SVG path for any PDF at most N KB. Env
  /// `LATEXML_GRAPHICS_VECTOR_AUTO_OFF=1` disables auto-detect.
  #[arg(
    long = "graphics-svg-threshold-kb",
    value_name = "N",
    default_value = "0"
  )]
  graphics_svg_threshold_kb: u32,

  /// Convert `\includegraphics` figures to web images (the default). If both
  /// are given, the last one on the command line wins (Perl GetOpt::Long).
  #[arg(long, overrides_with = "nographicimages")]
  graphicimages: bool,

  /// Skip figure conversion: leave the raw `<ltx:graphics>` references in the
  /// output. Faster, and works on hosts without the image tools installed.
  #[arg(long, overrides_with = "graphicimages")]
  nographicimages: bool,

  /// What to emit: `document` (default; the full page), `fragment` (an
  /// embeddable inline snippet), `math` (just the math subtree), or `archive`
  /// (the page + resources zipped — also implied by a `.zip` --dest, and writes
  /// `<source-name>.zip` when --dest is omitted).
  #[arg(long, value_name = "TYPE", value_parser = whatsout_arg)]
  whatsout: Option<String>,

  /// Shortcut for --whatsout=fragment: emit an embeddable inline snippet.
  #[arg(long)]
  embed: bool,

  // === Repeatable flags ===
  /// Add a CSS stylesheet link to the HTML output (repeatable). Release builds bundle
  /// `ar5iv.css`: use `--css=ar5iv.css --nodefaultresources`.
  #[arg(long = "css", value_name = "URL")]
  css_files: Vec<String>,

  /// Add a JavaScript link to the HTML output (repeatable).
  #[arg(long = "javascript", value_name = "URL")]
  js_files: Vec<String>,

  /// Preload a package/module before processing, e.g. --preload=amsmath
  /// (repeatable).
  #[arg(long = "preload", value_name = "FILE")]
  preload_files: Vec<String>,

  /// Add a directory to the file/package search path, like TEXINPUTS
  /// (repeatable).
  #[arg(long = "path", value_name = "DIR")]
  search_paths: Vec<String>,

  // === Value flags ===
  /// Conversion timeout in seconds (default: 60). Use 0 to disable. A one-time format build (a TeX tree the bundled
  /// formats don't match) runs off this clock, under its own 10-minute bound.
  #[arg(long, value_name = "SECONDS", default_value = "60")]
  timeout: u64,

  /// The RAM budget for this conversion, in MiB — the one memory knob.
  /// Defaults to the machine as it is right now: 90% of AVAILABLE RAM at
  /// startup, capped at 64 GiB (2048 floor; half of total RAM if
  /// availability cannot be probed, 6144 if nothing can be).
  ///
  /// Everything else follows from it. A conversion works within the budget,
  /// spilling completed parts of the document to disk as it approaches it, so
  /// a document far larger than RAM still converts (see --streaming). Nearing
  /// the budget anyway raises a graceful Fatal that keeps the partial output,
  /// and a hard watchdog aborts the process (exit 137) at the ceiling itself.
  ///
  /// Use 0 to lift the ceiling: nothing will abort the conversion for memory,
  /// but spilling still engages (derived from the machine) — "do not kill me"
  /// is not "let the machine run out". Also settable via the
  /// `LATEXML_MAX_MEMORY` env var; this flag wins when both are given.
  ///
  /// Left as `Option` so "unset" is distinguishable from an explicit value —
  /// the default has to be computed from the host, which clap's static
  /// `default_value` cannot express.
  #[arg(long, value_name = "MIB", env = "LATEXML_MAX_MEMORY")]
  max_memory: Option<u64>,

  /// Streaming (fragmented) conversion: digest and build interleave in
  /// bounded fragments, closed subtrees spill to disk beside the source, and
  /// a second, streaming pass finishes them — so peak memory is bounded by
  /// fragment size instead of document size. Output is byte-identical to the
  /// normal path (guarded by the 114_streaming_* sweep), save three documented
  /// cases: a heading unit with prose before the bibliography after it keeps
  /// its own heading (OXIDIZED_DESIGN_DIVERGENCES #456); an `\index` /
  /// `\nomenclature` / `\glossary` entry of a list the document never prints
  /// is typeset at a fragment yield where the normal path typesets nothing
  /// (OXIDIZED_DESIGN_DIVERGENCES #738); and a late abstract whose cover has a
  /// root child spilled at a small fragment budget, other than one that prints
  /// nothing (a page break, an empty paragraph), keeps its slot, ahead of that
  /// cover (OXIDIZED_DESIGN_DIVERGENCES #903). Off by default;
  /// also AUTO-activates when the projected memory need of a large source
  /// exceeds the --max-memory ceiling, i.e. only where the normal path is
  /// certain to exhaust memory anyway.
  ///
  /// `--streaming=false` (or `LATEXML_STREAMING=false`) disables the flag, the
  /// auto-activation and the eager run's switch to streaming at the spill
  /// watermark, forcing the eager path even for a document projected to
  /// exhaust the ceiling. It governs the conversion only: a split run's
  /// post-processing still streams its pages.
  #[arg(long, env = "LATEXML_STREAMING", num_args = 0..=1, default_missing_value = "true")]
  streaming: Option<bool>,

  /// Abort after processing this many tokens — guards against runaway macro
  /// expansion (default: 20G, raised to 1000 per source byte read; env
  /// `LATEXML_TOKEN_LIMIT`, 0 disables).
  #[arg(long, value_name = "N")]
  token_limit: Option<u64>,

  /// Navigation table-of-contents style of a split site: context, normal or
  /// none (the default; case-insensitive).
  #[arg(long, alias = "navtoc", value_name = "STYLE", value_parser = navigationtoc_arg)]
  navigationtoc: Option<String>,

  /// Cross-reference URL style for the serving environment: `server` (strip a
  /// trailing `index.html`), `negotiated` (also strip the `.html` extension), or
  /// `file` (keep full paths; the default, best for local `file://` viewing).
  #[arg(long, value_name = "STYLE", value_parser = ["server", "negotiated", "file"])]
  urlstyle: Option<String>,

  /// Favicon for the generated site: emitted as `<link rel="icon">` and copied
  /// to the destination.
  #[arg(long, value_name = "FILE")]
  icon: Option<String>,

  /// Timestamp string embedded in the page (e.g. a build date in the footer);
  /// --timestamp=0 omits it. Omitted by default, for reproducible output.
  #[arg(long, value_name = "STRING")]
  timestamp: Option<String>,

  /// Apply scholarly-schema post-processing: kind chips on definitions,
  /// pretty-printed content models, and a per-module item index. Intended for
  /// the `tools/generate-scholarly-schema-docs` pipeline; harmless (no effect)
  /// on a generic document.
  #[arg(long)]
  schemadocs: bool,

  /// Write the conversion log to this file (default: `<source>.log` in the
  /// current directory, or `latexml.log` for literal/stdin sources).
  #[arg(long, value_name = "PATH")]
  log: Option<String>,

  /// What the input is: `document` (default; a standalone file), `fragment` (a
  /// snippet wrapped with --preamble/--postamble or a standard pre/postamble,
  /// implied if either is given), `math` (a bare formula), `archive` (a `.zip`
  /// bundle, also implied by a `.zip` source), `directory` (a source dir, also
  /// implied by a trailing `/`), or `xml` (an already-converted LaTeXML core
  /// document to post-process directly — forces the XML-input path regardless of
  /// the file's extension; also implied by a `.xml`/`*-xml`/`*_xml` extension).
  #[arg(long, value_name = "TYPE", value_parser = whatsin_arg)]
  whatsin: Option<String>,

  /// TeX file effectively prepended to the document (implies --whatsin=fragment).
  #[arg(long, value_name = "FILE")]
  preamble: Option<String>,

  /// TeX file effectively appended to the document (implies --whatsin=fragment).
  #[arg(long, value_name = "FILE")]
  postamble: Option<String>,

  /// Input encoding for decoding source bytes to UTF-8 (default: utf-8), e.g.
  /// iso-8859-1. Translates bytes only, not catcodes — use the inputenc
  /// package for those.
  #[arg(long, value_name = "ENC")]
  inputencoding: Option<String>,

  // === Split options ===
  /// Split the output into multiple linked pages (by section, by default). If
  /// both --split and --nosplit are given, the last one on the command line
  /// wins (Perl GetOpt::Long).
  #[arg(long, overrides_with = "nosplit")]
  split: bool,

  /// Force splitting off even when --splitat/--splitpath would enable it. If
  /// both --split and --nosplit are given, the last one on the command line
  /// wins (Perl GetOpt::Long).
  #[arg(long, overrides_with = "split")]
  nosplit: bool,

  /// Level to split at: part, chapter, section, subsection or subsubsection,
  /// or a prefix of one (default: section).
  #[arg(long, value_name = "LEVEL")]
  splitat: Option<String>,

  /// Naming strategy for split files: id, idrelative, label or labelrelative,
  /// or a prefix of one (default: id). label and labelrelative also make a
  /// labelled element's first label its HTML id (Perl's labelids).
  #[arg(long, value_name = "STRATEGY")]
  splitnaming: Option<String>,

  /// XPath expression for split points (overrides --splitat)
  #[arg(long, value_name = "XPATH")]
  splitpath: Option<String>,

  // === Verbosity ===
  /// Increase output verbosity (repeatable: each -v counts, as in Perl; -v shows Debug lines)
  #[arg(short = 'v', long, action = clap::ArgAction::Count)]
  verbose: u8,

  /// Hide Info and Warnings on stderr; Errors, Fatals and the verdict still print, the log keeps everything (each -q
  /// undoes one -v, as in Perl)
  #[arg(short = 'q', long, action = clap::ArgAction::Count)]
  quiet: u8,

  /// Enable a named debug feature, e.g. --debug frontmatter (repeatable).
  /// Prints that feature's debugging output only (--verbose prints the rest).
  #[arg(long = "debug", value_name = "FEATURE")]
  debug: Vec<String>,

  /// Assign an ID to the document's root element.
  #[arg(long, value_name = "ID")]
  documentid: Option<String>,

  /// Root directory of the generated site; resource URLs are made relative to
  /// it (default: the destination's directory).
  #[arg(long, value_name = "DIR")]
  sitedirectory: Option<String>,

  /// Directory of the original source, searched for graphics and resources
  /// during post-processing (default: the source file's directory).
  #[arg(long, value_name = "DIR")]
  sourcedirectory: Option<String>,

  /// Confine the conversion's reads as an archive input's always are: the document reads only from its source
  /// directory (the input's folder), the whole destination and site directories, the --path directories and the TeX
  /// installation; any other file it names is refused with an Error (a Warning when the document only tests whether
  /// it exists, as \IfFileExists does), and a name naming no file is missing as usual. Every file in the
  /// destination's directory is readable too: a --dest in a directory holding other files exposes them.
  #[arg(long)]
  paranoid_input: bool,

  /// Additional XSLT parameters (repeatable; Perl's name:value, or name=value)
  #[arg(long = "xsltparameter", value_name = "NAME:VALUE", value_parser = xslt_parameter_arg)]
  xslt_parameters: Vec<String>,

  // === Dev/internal flags ===
  /// Developer tool: process a format file and dump its compiled engine state.
  #[arg(long, value_name = "FILE")]
  init: Option<String>,

  /// Developer tool: generate Rust source from a dump file.
  #[arg(long, value_name = "DUMP")]
  codegen: Option<String>,

  /// Developer tool: dump the compiled schema model (.model text) to stdout
  /// and exit. Only the embedded LaTeXML schema is supported.
  #[arg(long)]
  dump_model: bool,

  /// Append a one-line JSON telemetry record for this job to this file (or set
  /// env `LATEXML_TELEMETRY_OUT`); batch runs accumulate a JSONL. Written for
  /// both successful and fatal conversions.
  #[arg(long, value_name = "PATH")]
  telemetry_out: Option<String>,

  /// Run as a persistent JSON-RPC-over-stdio (LSP) server for editor/preview
  /// integration.
  #[arg(long)]
  server: bool,
}

/// Allocation-failure hook — emits a `Fatal:` line in the project's
/// logging convention so aggregation tooling records the failure, then
/// exits with code 137. See `cortex_worker.rs::custom_alloc_error_hook`
/// for full rationale + witness paper; like it, it allocates nothing, takes no lock and ends at
/// once on a re-entry (`watchdog::enter_alloc_failure_hook`).
fn custom_alloc_error_hook(layout: Layout) -> ! {
  latexml_core::watchdog::enter_alloc_failure_hook();
  // Attribute by alignment: a token list (the pushback, a macro body, an
  // argument) is a Vec<Token> (4-byte alignment); any other alignment is a DIFFERENT runaway (align 8 = Vec of
  // boxes/pointers — e.g. nested-pgfmatrix churn; align 1 = a string
  // buffer). Blaming pushback unconditionally cost real triage time
  // (quiver/eledform, perfect-kernel sweep 16).
  let site = if layout.align() == 4 {
    "likely runaway macro expansion (a token list growing without end)"
  } else {
    "allocation site unknown for this alignment — break on `latexml_core::watchdog::alloc_failed` \
     in a debugger to find it"
  };
  latexml_core::watchdog::write_stderr_unlocked(format_args!(
    "Fatal:oom:alloc_failed allocation of {} bytes (align {}) failed; {}. \
     Exiting with code 137.\n",
    layout.size(),
    layout.align(),
    site
  ));
  latexml_core::watchdog::try_remove_registered_paths();
  latexml_core::watchdog::exit_now(137);
}

/// Under `panic = "abort"` (the maxperf distribution build) a panic ends the process without unwinding, so no
/// guard removes the paths the run registered (`watchdog::remove_on_exit`: the post handoff beside the pages, the
/// page-spill directory) and no guard stops a render worker: the panic hook does, as the exits that skip destructors
/// do, and writes the run's log ([`write_panic_log`]). An unwinding build leaves both to the conversion thread's
/// catch, since a caught panic (a per-page `catch_unwind`) continues: the hook only keeps the panic's `Fatal:` line.
fn install_panic_hook(aborts: bool) {
  let report = std::panic::take_hook();
  std::panic::set_hook(Box::new(move |info| {
    report(info);
    let location = info
      .location()
      .map(|at| format!(" at {at}"))
      .unwrap_or_default();
    let line = format!(
      "Fatal:panic:caught {}{location}",
      panic_reason(info.payload())
    );
    if aborts {
      latexml_core::watchdog::try_remove_registered_paths();
      write_panic_log(&line);
    } else {
      let _ = PANIC_LINE.try_with(|last| last.try_borrow_mut().map(|mut last| *last = Some(line)));
    }
  }));
}

/// A panic's message, as `panic!` leaves it.
fn panic_reason(payload: &(dyn std::any::Any + Send)) -> &str {
  payload
    .downcast_ref::<&str>()
    .copied()
    .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
    .unwrap_or("non-string panic payload")
}

/// The run's log path (`--log`, or the default `<stem>.latexml.log`) and, once the core is done, its log: a panic
/// ends the run before the log is written (issue 1011: an aborted book left none).
static PANIC_LOG: std::sync::Mutex<Option<(String, String)>> = std::sync::Mutex::new(None);

std::thread_local! {
  /// The `Fatal:` line of this thread's last panic, for the conversion thread's catch in an unwinding build.
  static PANIC_LINE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Write the log a panic cut short: the core's log, this thread's unflushed log, `line` and the status. Reads only
/// what it can take without waiting or panicking (the panic may hold the log buffer or the arena), and runs once.
fn write_panic_log(line: &str) {
  static WRITTEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
  if WRITTEN.swap(true, std::sync::atomic::Ordering::AcqRel) {
    return;
  }
  let Some((path, core_log)) = PANIC_LOG.try_lock().ok().and_then(|mut armed| armed.take()) else {
    return;
  };
  let mut log = core_log;
  latexml_core::util::logger::try_with_log_text(|text| log.push_str(text));
  if !log.is_empty() && !log.ends_with('\n') {
    log.push('\n');
  }
  log.push_str(line);
  log.push('\n');
  log.push_str(&latexml_core::common::error::conversion_status_line(3));
  log.push('\n');
  match std::fs::write(&path, log) {
    Ok(()) => {
      latexml_core::watchdog::write_stderr_unlocked(format_args!("Log written to {path}\n"))
    },
    Err(e) => latexml_core::watchdog::write_stderr_unlocked(format_args!(
      "Failed to write log '{path}': {e}\n"
    )),
  }
}

/// Read back which side of a `--opt`/`--noopt` boolean pair clap kept, or `None`
/// if neither flag was given.
///
/// The rightmost-wins resolution happens *before* this call, in **clap**: each
/// pair carries a mutual `overrides_with`, so clap discards every occurrence but
/// the last one on the command line and leaves at most one of the two `bool`s
/// set. That mirrors Perl `Common/Config.pm`, where each option assigns the same
/// accumulator scalar and the final assignment wins (`undef` until touched).
/// This function only takes that already-resolved state as clap decided it and
/// folds the two `bool`s into a tri-state: `Some(true)` if `pos` was the flag
/// clap kept, `Some(false)` if `neg` was, `None` if neither appeared — so callers
/// can fall back to the option's default via `.unwrap_or(default)`.
///
/// Because clap has already collapsed the pair, at most one input is ever `true`,
/// so the body is a plain precedence-disjunction — the `pos`-first ordering never
/// arbitrates. The `debug_assert!` pins that contract: if a future pair is wired
/// without its mutual `overrides_with`, both inputs can be `true` and this trips
/// (loudly, in the `every_negatable_pair_is_last_wins` test) rather than silently
/// letting `pos` win regardless of command-line order.
fn chosen_by_clap(pos: bool, neg: bool) -> Option<bool> {
  debug_assert!(
    !(pos && neg),
    "a --opt/--noopt pair reached chosen_by_clap with both set — its clap \
     `overrides_with` is missing, so rightmost-wins is not enforced"
  );
  pos.then_some(true).or(neg.then_some(false))
}

/// The `--opt`/`--noopt` flag pairs resolved once from the raw [`Cli`], mirroring
/// Perl `Common/Config.pm`'s `_prepare_options` (L369): every pair is collapsed to
/// its rightmost-wins value (via [`chosen_by_clap`]) and its static default applied
/// here, in **one place**, instead of re-deciding at each construction site.
///
/// Two options — `post` and `pmml` — carry a *format-dependent* default (post is
/// implied by an HTML destination/requested reps; pmml is defaulted on by the
/// format), so this keeps only the user's explicit tri-state choice for them and
/// leaves the default to be applied where the output format is known — exactly as
/// Perl resolves `format` first, then the post-format defaults, within the same
/// `_prepare_options`. Every other pair has a static default and is fully resolved.
struct ResolvedOptions {
  /// Core tri-states (`None` ⇒ leave the engine/state default untouched).
  include_comments:  Option<bool>,
  nomathparse:       Option<bool>,
  number_sections:   Option<bool>,
  /// Whether output splitting is enabled (Perl `split!` + `split*`-implies rule).
  split_enabled:     bool,
  /// User's explicit `--post`/`--nopost` choice; format-dependent default applied
  /// at the post-processing site.
  post:              Option<bool>,
  /// User's explicit `--pmml`/`--nopmml` choice; format-dependent default applied
  /// at the post-processing site.
  pmml:              Option<bool>,
  /// Post reps/flags with static defaults, fully resolved.
  cmml:              bool,
  keep_xmath:        bool,
  mathtex:           bool,
  unicodemath:       bool,
  noinvisibletimes:  bool,
  plane1:            bool,
  hackplane1:        bool,
  default_resources: bool,
  graphicimages:     bool,
}

impl ResolvedOptions {
  /// Resolve all `--opt`/`--noopt` pairs from the parsed [`Cli`] — the single
  /// `_prepare_options`-shaped step. The `chosen_by_clap` folds live only here.
  fn from_cli(cli: &Cli) -> Self {
    ResolvedOptions {
      // Perl Core.pm L45 `comments!`; `noparse`/`parse` (mathparse); `numbersections!`
      // (default on). `None` leaves the setting unset (Rust comments default OFF —
      // OXIDIZED_DESIGN #2).
      include_comments:  chosen_by_clap(cli.comments, cli.nocomments),
      nomathparse:       chosen_by_clap(cli.nomathparse, cli.mathparse),
      number_sections:   chosen_by_clap(cli.numbersections, cli.nonumbersections),
      // Perl `Common/Config.pm` L124-130: `split!` is last-wins; the value options
      // `--splitat`/`--splitpath`/`--splitnaming` do `split = 1 unless defined split`,
      // i.e. they enable splitting ONLY when neither `--split` nor `--nosplit`
      // decided it (a split! always overwrites; a split* never overwrites a decided
      // value, so only the split! pair's order — which clap resolves — matters).
      split_enabled:     chosen_by_clap(cli.split, cli.nosplit)
        .unwrap_or(cli.splitat.is_some() || cli.splitnaming.is_some() || cli.splitpath.is_some()),
      post:              chosen_by_clap(cli.post, cli.nopost),
      pmml:              chosen_by_clap(cli.pmml, cli.nopmml),
      cmml:              chosen_by_clap(cli.cmml, cli.nocmml).unwrap_or(false),
      keep_xmath:        chosen_by_clap(cli.keep_xmath, cli.noxmath).unwrap_or(false),
      mathtex:           chosen_by_clap(cli.mathtex, cli.nomathtex).unwrap_or(false),
      unicodemath:       chosen_by_clap(cli.unicodemath, cli.nounicodemath).unwrap_or(false),
      noinvisibletimes:  chosen_by_clap(cli.noinvisibletimes, cli.invisibletimes).unwrap_or(false),
      // Perl `MathML.pm` L70: `--hackplane1` forces plane1 on; otherwise the
      // pair is last-wins over a default-on.
      plane1:            chosen_by_clap(cli.hackplane1, cli.nohackplane1) == Some(true)
        || chosen_by_clap(cli.plane1, cli.noplane1).unwrap_or(true),
      hackplane1:        chosen_by_clap(cli.hackplane1, cli.nohackplane1).unwrap_or(false),
      default_resources: chosen_by_clap(cli.defaultresources, cli.nodefaultresources)
        .unwrap_or(true),
      graphicimages:     chosen_by_clap(cli.graphicimages, cli.nographicimages).unwrap_or(true),
    }
  }
}

/// The output format: `--format`, `--xml`, else the `--dest` extension's (Perl Config.pm L408-441).
fn output_format(cli: &Cli) -> Option<String> {
  cli
    .format
    .clone()
    // `--xml` is Perl's shortcut for `--format=xml` (Config.pm L59).
    .or_else(|| cli.xml.then(|| "xml".to_string()))
    .or_else(|| {
      let ext = Path::new(cli.dest.as_deref()?).extension()?.to_str()?;
      Some(match ext.to_lowercase().as_str() {
        "html" | "htm" => "html5".to_string(), // Perl L435: html → html5
        "zip" => "html5".to_string(),          // Perl L431: zip → html5
        "epub" | "mobi" => "epub".to_string(),
        other => other.to_string(),
      })
    })
}

fn is_epub_format(format: Option<&str>) -> bool {
  format.is_some_and(|f| f.eq_ignore_ascii_case("epub") || f.eq_ignore_ascii_case("epub3"))
}

/// `--whatsout <mode>` (Perl Pack.pm, Config.pm L421-439). An explicit one wins; otherwise a `.zip` destination implies
/// `archive` (Config.pm L421-426). Unknown values fall back to `document`, like Perl `pack_collection`.
fn output_extent(cli: &Cli) -> Whatsout {
  let to_zip = |dest: &str| dest.to_ascii_lowercase().ends_with(".zip");
  match cli.whatsout.as_deref() {
    // An EPUB is always an archive (Config.pm L439), the container Manifest::Epub lays out (issue 807).
    _ if is_epub_format(output_format(cli).as_deref()) => Whatsout::Archive,
    Some(s) => Whatsout::from_cli(s).unwrap_or_default(),
    None if cli.dest.as_deref().is_some_and(to_zip) => Whatsout::Archive,
    // `--embed` is Perl's shortcut for `--whatsout=fragment` (Config.pm L72).
    None if cli.embed => Whatsout::Fragment,
    None => Whatsout::Document,
  }
}

/// Whether the core's document is post-processed: Perl's `post!`, whose default depends on the requested reps and the
/// output format (Config.pm L447-455). An `.xml` input always is: there is nothing else to do with it.
fn post_follows(cli: &Cli, resolved: &ResolvedOptions, xml_input: bool) -> bool {
  let format = output_format(cli);
  let is_html_format = matches!(
    format.as_deref(),
    Some("html5") | Some("html") | Some("xhtml") | Some("epub") | Some("epub3")
  );
  resolved.post.unwrap_or(
    resolved.pmml.unwrap_or(false)
      || resolved.cmml
      // Perl Config.pm L447-449: any requested math format implies post.
      || resolved.unicodemath
      || cli.stylesheet.is_some()
      || latexml::post::default_stylesheet(format.as_deref()).is_some()
      || is_html_format
      || resolved.split_enabled
      || xml_input
      // Perl Config.pm L454: any non-`document` whatsout forces post.
      || output_extent(cli).requires_post(),
  )
}

/// Resolve the `--max-memory` ceiling in MiB.
///
/// `None` (flag and env both unset) means "derive it from this machine as it
/// is right now" — `min(64 GiB, 90 % of AVAILABLE RAM)`, portable via
/// `watchdog::default_ceiling_mib` (rule and fallbacks documented there). An
/// explicit value is honoured verbatim, including `0` for "no limit".
///
/// The old behaviour was a flat 6144 MiB regardless of hardware: on a 256 GB
/// host that refuses conversions which would fit comfortably, and on an 8 GB
/// laptop the machine starts swapping long before the guard fires.
fn resolve_max_memory(explicit: Option<u64>) -> u64 {
  match explicit {
    Some(mib) => mib,
    None => {
      let derived = latexml_core::watchdog::default_ceiling_mib();
      log::debug!(
        "--max-memory unset; derived {derived} MiB from this machine ({})",
        match (
          latexml_core::watchdog::available_memory_bytes(),
          latexml_core::watchdog::total_memory_bytes(),
        ) {
          (Some(a), Some(t)) => format!(
            "{} MiB available of {} MiB physical RAM",
            a / (1024 * 1024),
            t / (1024 * 1024)
          ),
          (None, Some(t)) => format!(
            "availability unknown, {} MiB physical RAM",
            t / (1024 * 1024)
          ),
          _ => "physical RAM unknown, using the fallback".to_string(),
        }
      );
      derived
    },
  }
}

/// `--token-limit`: 0 disables (as documented), matching the LATEXML_TOKEN_LIMIT
/// env convention (`Some(0) => None` at the gullet initializer); passing a
/// literal `Some(0)` would instead fatal on the first token. Like the env var, the
/// value is kept as given, never raised to the source's size. A fresh session's
/// gullet starts from the default, so a streaming restart and a supplement re-apply it.
fn apply_token_limit(limit: Option<u64>) {
  if let Some(limit) = limit {
    latexml_core::gullet::fix_token_limit((limit != 0).then_some(limit));
  }
}

/// The spill watermark of a split run: at most 512 MiB of growth, never above
/// the `--max-memory` default (a third of the fuse). A split run's post streams
/// its pages one subtree at a time, so the core is the only whole-document peak
/// left. Nasser's 2,400-problem book (9,713 pages), serial render: peak RSS
/// 2.01 GB at 1 GiB, 1.35 GB at 512 MiB, 1.39 GB at 256 MiB, user time 128 /
/// 125 / 119 s, pages byte-identical; the default 2 GiB mark of an 8 GiB
/// budget let the eager run reach 3.8-4.9 GB. A document that never grows past
/// the mark converts eagerly, exactly as before. `LATEXML_SPILL_AT_MIB`
/// overrides it.
fn split_spill_watermark() -> Option<u64> {
  const SPLIT_SPILL_WATERMARK: u64 = 512 << 20;
  latexml_core::stomach::spill_watermark_bytes().map(|w| w.min(SPLIT_SPILL_WATERMARK))
}

/// May this EAGER run be rerun under `--streaming`? Not opted out
/// (`--streaming=false`), a DOM output (TeX/Box outputs never build a document),
/// and not already streaming.
fn streaming_restart_eligible(cli: &Cli, opts: &Config) -> bool {
  opts.streaming.is_none()
    && cli.streaming != Some(false)
    && !matches!(opts.format, OutputFormat::TeX | OutputFormat::Box)
}

/// After an EAGER conversion, the fragment budget to restart under when the
/// run stopped for memory — at the watermark or at the fuse — and streaming
/// is still available. `None` = keep the eager result.
fn streaming_restart_budget(cli: &Cli, opts: &Config, source: &str) -> Option<usize> {
  if !streaming_restart_eligible(cli, opts) {
    return None;
  }
  restart_budget(resolve_max_memory(cli.max_memory), source)
}

fn main() -> Result<(), Box<dyn Error>> {
  latexml_core::watchdog::set_alloc_failure_hook(custom_alloc_error_hook);

  // Hidden page-render worker mode (streaming-post design §6): a parent
  // conversion doing process-parallel page rendering re-invokes this very
  // binary with `LATEXML_RENDER_WORKER` pointing at a page-range manifest.
  // Dispatched before ANY CLI handling so the worker path can never drift
  // into a normal conversion; it exits with its own status protocol.
  if let Ok(manifest) = std::env::var("LATEXML_RENDER_WORKER") {
    process::exit(latexml::render_workers::worker_main(&manifest));
  }
  // This binary serves the worker mode above, so a big split may spawn it.
  latexml::render_workers::enable_auto_jobs();
  install_panic_hook(cfg!(panic = "abort"));

  // Run all work on a worker thread with a 256 MB stack so deeply
  // nested math trees don't overflow the OS-default 8 MB main-thread
  // stack during finalize/post-processing. See cortex_worker.rs for
  // full rationale (sandbox 0711.4787 et al, #17).
  let joined = std::thread::Builder::new()
    .stack_size(256 * 1024 * 1024)
    .spawn(|| {
      // Default pushback cap ON THE WORKER THREAD (the gullet is
      // thread-local — setting it before spawn lands on the wrong
      // thread's gullet). Converts unbounded pushback growth (4 of the
      // 6 sweep-16 oracle-clean OOM deaths: titlecaps, msc,
      // spath3/knots, srdp-mathematik) into a recoverable
      // Fatal:Timeout:PushbackLimit that still writes the document.
      // ~50× above the healthy peak (<100k, see cortex_worker), 20 MB
      // at trip. Escape hatch mirrors the token limit's.
      if std::env::var_os("LATEXML_NO_DEFAULT_PUSHBACK_LIMIT").is_none() {
        latexml_core::gullet::set_pushback_limit(Some(latexml_core::gullet::TOKEN_LIST_LIMIT));
      }
      match std::panic::catch_unwind(std::panic::AssertUnwindSafe(real_main)) {
        Ok(result) => result.map_err(|e| e.to_string()),
        Err(payload) => {
          let line = PANIC_LINE.with(|last| last.borrow_mut().take());
          write_panic_log(
            &line.unwrap_or_else(|| format!("Fatal:panic:caught {}", panic_reason(&*payload))),
          );
          std::panic::resume_unwind(payload)
        },
      }
    })
    .expect("spawn worker thread")
    .join();
  // A run the watchdog is ending returns no result of its own (its exit code wins).
  latexml_core::watchdog::park_if_exiting();
  match joined {
    Ok(result) => result.map_err(|s| s.into()),
    Err(payload) => {
      // A panic on the worker thread is a Fatal like any other: it gets its
      // `Fatal:` line, its count and the end-of-run verdict, so a log grep
      // and the status agree (the s107 texproposal run ended in a bare
      // `worker thread panicked` abort — no `Fatal:` line, no summary — and
      // was visible only through the exit code). Same target as
      // cortex_worker's `Fatal:panic:caught`. The worker's own REPORT and
      // log buffer died with its thread, so this is the main thread's
      // verdict: fatal, with the panic message as the reason.
      let reason = panic_reason(&*payload);
      // The logger is initialised inside `real_main`; a panic before that
      // point (or on a thread that never reached it) must still print.
      let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
      latexml_core::common::error::emit_fatal(
        "panic",
        "caught",
        &format!("worker thread panicked: {reason}"),
      );
      eprintln!(
        "{}",
        latexml_core::common::error::conversion_verdict(
          latexml_core::common::error::get_status_code().max(3)
        )
      );
      process::exit(1);
    },
  }
}

fn real_main() -> Result<(), Box<dyn Error>> {
  // Heap profiler (`--features dhat-heap`). Held for the whole conversion, which
  // runs on this (worker) thread. The success/fatal exits below go through
  // `process::exit`, which skips destructors, so the profile is flushed
  // explicitly via `_dhat.take()` before those exits (writing `dhat-heap.json`);
  // a normal `return` still drops it as a fallback.
  #[cfg(feature = "dhat-heap")]
  let mut _dhat = Some(dhat::Profiler::new_heap());

  // Guard hook for the worker-panic verdict path (`cluster_cli`): a panic
  // injected here must surface as `Fatal:panic:caught` + the final verdict
  // (`=core_end` panics at the core's end instead, `Converter::finish_response`).
  // Gated off in release distribution builds so no env var can crash the CLI.
  #[cfg(any(debug_assertions, feature = "test-utils"))]
  if std::env::var_os("LATEXML_INJECT_PANIC").is_some_and(|at| at != "core_end") {
    panic!("LATEXML_INJECT_PANIC");
  }
  let wall_start = std::time::Instant::now();
  // Set when the post-processing phase runs; drives the end-of-run combined
  // verdict (see the exit guard at the bottom of `main`).
  let mut post_ran = false;
  // The max of the per-phase status codes (core `ConversionResponse` and
  // `PostOutcome`). The live REPORT counter is *usually* identical — it is
  // shared across the phases — but a phase can carry a status FORCED outside
  // the counter (a `catch_unwind`-trapped panic maps to a fatal code without
  // a REPORT increment), so every final-status declaration folds
  // `max(REPORT, phase codes)`, exactly as cortex_worker does.
  let mut phase_status_max: usize = 0;
  let mut cli = Cli::parse();
  // Perl `Config.pm` L395-397: the destination and the source and site directories are canonical before anything reads
  // them, so the CLI and post write one spelling (`~/out/index.html`, `./out/index.html`; issue 1006).
  for path in [
    &mut cli.dest,
    &mut cli.sitedirectory,
    &mut cli.sourcedirectory,
  ] {
    if let Some(path) = path.as_mut() {
      *path = latexml_core::util::pathname::canonical(path);
    }
  }
  // Perl `_prepare_options`: collapse every `--opt`/`--noopt` pair to its
  // rightmost-wins value once, up front. The rest of `real_main` reads `resolved`
  // rather than re-deciding at each site.
  let resolved = ResolvedOptions::from_cli(&cli);
  // Perl checks `--splitnaming` only when it splits, and croaks on an unknown one (Config.pm L496-507).
  let split_naming = match cli
    .splitnaming
    .as_deref()
    .filter(|_| resolved.split_enabled)
    .map(splitnaming_arg)
    .transpose()
  {
    Ok(naming) => naming,
    Err(message) => <Cli as clap::CommandFactory>::command()
      .error(clap::error::ErrorKind::ValueValidation, message)
      .exit(),
  };

  // Before `prepare_session`: `tex.rs`/`latex.rs`'s LoadFormat split stops after the bootstrap pool in `--init`, as
  // pre-loading `plain_base`/`latex_base` would pollute `ini_tex::dump_format`'s snapshot (the
  // `\countdef\allocationnumber=21` problem of 2026-04-26). An in-process flag, not `LATEXML_INI_MODE` in the
  // environment: a `setenv` beside the prewarm thread's `getenv` segfaulted `--init` (7/200 runs, PR 812; issue #937).
  if cli.init.is_some() {
    latexml_engine::dump_paths::set_ini_mode();
  }

  // Kick off kpathsea pre-init in a background thread. Force-runs
  // `kpathsea_init_db` + per-format `kpathsea_init_format` so the
  // first real `find_file` from digest sees the fast post-init path
  // instead of paying ~30-40 ms of setup on its first lookup. The
  // worker briefly holds the `KPSE` Mutex while it probes — a main-
  // thread `kpsewhich(...)` racing in early would block briefly, but
  // dump load + arg parsing run for >50 ms before any digest-time
  // package resolution, so the warm-up usually completes before its
  // first real consumer arrives. Disable with
  // `LATEXML_NO_KPATHSEA_PREWARM=1` for A/B benchmarking.
  //
  // This is now purely a *latency* pre-warm (overlap the init cost with dump
  // load). The CORRECTNESS invariant — tables warm before the first `find_file`
  // — is enforced by the shared `Converter::initialize_session`, the single path
  // both this binary and the library (`latexml::api`, tests) funnel through, so
  // the library can no longer drift from the binaries the way it did (the flaky
  // spurious "1 warning" root-caused 2026-07-16).
  //
  // The handle itself is constructed HERE, on this thread, before the prewarm
  // thread exists: construction `putenv`s (`kpathsea_set_program_name`), and a
  // `putenv` racing this thread's `getenv`s (option parsing, chrono `TZ`, the
  // logger's `NO_COLOR`) is a use-after-free of `environ` — sweep #35's
  // pstool general-protection fault in `getenv`. See `init_kpathsea`.
  latexml_core::util::pathname::init_kpathsea();
  let _kpse_warmup_handle = if std::env::var("LATEXML_NO_KPATHSEA_PREWARM").is_err() {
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

  // Initialize logger with verbosity level
  // Perl Config.pm L53-54: each --verbose adds one, each --quiet takes one away. Below 0 Perl prints nothing on
  // stderr (Common/Error.pm `_printline`: `$VERBOSITY >= 0`); ours keeps Errors, Fatals and the verdict there, the
  // success-rate signal (DG 2026-08-02, OXIDIZED_DESIGN_DIVERGENCES #1158). The log keeps its Info floor.
  let verbosity = i32::from(cli.verbose) - i32::from(cli.quiet);
  let log_level = match verbosity {
    v if v < 0 => log::LevelFilter::Error,
    0 => log::LevelFilter::Info,
    _ => log::LevelFilter::Debug,
  };
  latexml_core::util::logger::init(log_level).ok();
  // Perl: --debug=NAME sets $LaTeXML::DEBUG{NAME}; gates DebugFeature! sites only.
  for feature in &cli.debug {
    latexml_core::common::error::enable_debug_feature(feature);
  }

  // Dump-model mode — load the embedded LaTeXML schema, serialise to
  // stdout in `.model` format, exit. Mirrors Perl
  // `LaTeXML::Common::Model::compileSchema` (Model.pm L121-136). Used
  // by tools/compileschema.sh stage 2 to regenerate `LaTeXML.model`
  // from the same source the runtime sees.
  if cli.dump_model {
    print!("{}", latexml::dump_compiled_latexml_model());
    process::exit(0);
  }

  // Codegen mode — handle early, no source file needed
  if let Some(dump_path) = cli.codegen {
    let output = cli.dest.unwrap_or_else(|| "latex_dump.rs".to_string());
    match latexml::ini_tex::codegen_from_dump(&dump_path, &output) {
      Ok(count) => {
        eprintln!("Codegen complete: {} entries → {}", count, output);
        process::exit(0);
      },
      Err(e) => {
        eprintln!("Codegen failed: {}", e);
        process::exit(1);
      },
    }
  }

  // Persistent LSP Server mode — handle early before source file checks
  if cli.server {
    emit_info("lsp", "server", "Starting persistent LSP server...");
    let max_memory = resolve_max_memory(cli.max_memory);
    latexml::lsp_server::run_lsp_server(cli.timeout, max_memory)?;
    process::exit(0);
  }
  // A Ctrl+C during the first run's format build cancels the build rather than failing it (issue 988). After the
  // server's dispatch: the LSP server keeps its own signals (its forked children are ended by SIGTERM).
  latexml::format_dumps::cancel_builds_on_interrupt();

  // Ordered supplementary top-level sources joined onto the main output
  // (populated by CLI multi-file input below, or by directory auto-detection).
  let mut supplement_sources: Vec<String> = Vec::new();
  // Determine source: --source > --init > positional. Multiple positional files
  // are an explicit multi-document submission — first is the main, the rest are
  // appended supplements (no archive/directory auto-detection in that case).
  let source = if let Some(ref init) = cli.init {
    init.clone()
  } else if let Some(ref src) = cli.source {
    src.clone()
  } else if cli.source_positional.is_empty() {
    eprintln!("Error: no source file specified. Use: latexml_oxide [OPTIONS] <SOURCE>");
    process::exit(1);
  } else {
    if cli.source_positional.len() > 1 {
      supplement_sources = cli.source_positional[1..].to_vec();
    }
    cli.source_positional[0].clone()
  };
  let target = cli.dest.clone();

  // Named from the source ARGUMENT (bin/latexmlc:107-117 `pathname_split($source)`), before an archive or a
  // directory resolves it to its main file, so a run that fails to open its input and one that converts write the
  // same `<stem>.latexml.log`.
  // Perl latexmlc parity (bin/latexmlc L103-120): ALWAYS write a conversion
  // log — `--log` names it, otherwise `<jobname>.latexml.log` in the current
  // directory (literal/anonymous sources fall back to plain `latexml.log`),
  // and a pre-existing file is removed up front so the log is always this
  // run's — except under an archive output, which packs its log and keeps the
  // file (`external_log` below, #2855). Reported missing on the 0.7.5-rc5 witness UAT (2026-08-03): a
  // fatal scrolled away with nothing on disk to consult.
  let cli_log: Option<String> = cli.log.clone().or_else(|| {
    // Dump-building (`--init`) is not a conversion; no default log there.
    if cli.init.is_some() {
      return None;
    }
    Some(default_log_name(&source))
  });

  let dest_format = output_format(&cli);
  let is_epub = is_epub_format(dest_format.as_deref());
  let whatsout_mode = output_extent(&cli);
  let is_archive_out = whatsout_mode.is_archive();
  // Perl latexmlc:111-134 `$keep_log_file` (#2855): an archive packs its log, so an existing external log of that name
  // is kept; EPUB writes its log outside the container, never over an existing file (OXIDIZED_DESIGN_DIVERGENCES #1037).
  let external_log: Option<String> = cli_log
    .clone()
    .filter(|lp| !(is_archive_out && Path::new(lp).is_file()));
  if let Some(path) = &external_log
    && let Ok(mut armed) = PANIC_LOG.lock()
  {
    *armed = Some((path.clone(), String::new()));
  }

  // Arm the watchdog before unpacking untrusted archives so zip/tar bombs
  // respect `--timeout` and `--max-memory` (and remove registered temp dirs).
  // `--init` mode runs without a watchdog.
  let max_memory = resolve_max_memory(cli.max_memory);
  let _watchdog = cli.init.is_none().then(|| {
    latexml_core::watchdog::Watchdog::with_limits(
      cli.timeout,
      max_memory.saturating_mul(1024),
      Some("--max-memory"),
    )
  });

  // --whatsin=archive: extract archive to temp directory, find main .tex file
  let mut path_flags = cli.search_paths.clone();
  // The unpacked archive, held for the duration of processing; every later exit goes through `exit_removing`, and
  // the watchdog's and the allocation hook's exits remove it through its registration.
  let mut archive_tempdir: Option<tempfile::TempDir> = None;
  let mut _archive_on_exit = None;
  let is_archive_mode = cli.whatsin.as_deref() == Some("archive")
    || source.ends_with(".tar.gz")
    || source.ends_with(".tgz")
    || source.ends_with(".zip")
    || source.ends_with(".tar");
  // The source's date (`latexml::source_date`): ar5iv's archival clock for `\today`.
  let mut source_date_epoch = None;
  // The confined source root (OXIDIZED_DESIGN_DIVERGENCES #1183): an archive's unpacked tree, an input directory.
  let mut source_root: Option<String> = None;
  let source = if is_archive_mode {
    let (tempdir, on_exit, main_tex) = match unpack_archive(&source) {
      Ok(r) => r,
      Err(failure) => {
        fatal_before_conversion(external_log.as_deref(), &failure, &mut archive_tempdir)
      },
    };
    // Read from the archive's entries: the extracted files carry the extraction's clock.
    let main_in_archive = Path::new(&main_tex)
      .strip_prefix(tempdir.path())
      .ok()
      .map(|p| p.to_string_lossy().into_owned());
    source_date_epoch =
      latexml::source_date::of_archive(Path::new(&source), main_in_archive.as_deref());
    let dir_str = tempdir.path().to_string_lossy().to_string();
    source_root = Some(dir_str.clone());
    path_flags.push(dir_str);
    _archive_on_exit = Some(on_exit);
    archive_tempdir = Some(tempdir);
    main_tex
  } else {
    source
  };

  // --whatsin=directory: auto-detect from trailing / or explicit flag
  let is_directory_mode = cli.whatsin.as_deref() == Some("directory") || source.ends_with('/');
  let source = if is_directory_mode {
    let dir_path = Path::new(&source);
    if let Ok(abs_source) = latexml_core::util::pathname::canonicalize(dir_path) {
      path_flags.push(abs_source.to_string_lossy().to_string());
    } else {
      path_flags.push(source.clone());
    }
    source_root.get_or_insert_with(|| path_flags[path_flags.len() - 1].clone());
    // Find the ordered top-level file(s): the main first, then any detected
    // Supplementary-Material documents (joined onto the output below). Unconfined, a link out of the folder is followed.
    match latexml::main_tex::find_top_level_texs(dir_path, cli.paranoid_input) {
      Ok(mut tops) => {
        source_date_epoch = latexml::source_date::of_directory(dir_path, Some(&tops[0]));
        let main_tex = tops.remove(0).to_string_lossy().to_string();
        for supp in tops {
          supplement_sources.push(supp.to_string_lossy().to_string());
        }
        main_tex
      },
      Err(e) => fatal_before_conversion(
        external_log.as_deref(),
        &InputFailure::no_main_tex(&source, &e),
        &mut archive_tempdir,
      ),
    }
  } else {
    source
  };
  // A single-file input dates by its own modification time; an archive's extracted main file never does.
  if !is_archive_mode && !is_directory_mode && Path::new(&source).is_file() {
    source_date_epoch = latexml::source_date::of_file(Path::new(&source));
  }

  // A confined `.tex`'s folder stands in for TeX's working directory from the start, as an archive's tree does: the
  // lookups before the main file opens (TeX.pool, --preload) search it, never the process's (Perl Core.pm:146 unshifts
  // it onto SEARCHPATHS once the file opens). Run from that folder, the working directory is it already.
  if cli.paranoid_input && cli.init.is_none() && source_root.is_none() {
    use latexml_core::util::pathname;
    if !pathname::is_literaldata(&source) {
      let dir = pathname::directory(&pathname::absolute(&source));
      let is_cwd = pathname::canonicalize(".").ok() == pathname::canonicalize(&dir).ok();
      if !is_cwd && !path_flags.contains(&dir) {
        path_flags.insert(0, dir.clone());
      }
      source_root = Some(dir);
    }
  }
  // An archive output is assembled in a staging directory, its destination directory (made here so the confinement
  // below knows it; post fills it, and `pack_archive` packs it).
  let mut resource_tempdir: Option<tempfile::TempDir> = if is_archive_out && cli.init.is_none() {
    Some(tempfile::tempdir()?)
  } else {
    None
  };
  let mut _resources_on_exit = resource_tempdir
    .as_ref()
    .map(|t| latexml_core::watchdog::remove_on_exit(t.path()));
  // Confined reads (OXIDIZED_DESIGN_DIVERGENCES #1183): every archive input, and a file or directory under
  // --paranoid-input. Held across the core, a streaming restart and post.
  let confinement = (cli.init.is_none() && (is_archive_mode || cli.paranoid_input)).then(|| {
    use latexml_core::util::pathname;
    let source = source_root.clone().or_else(|| {
      (!pathname::is_literaldata(&source))
        .then(|| pathname::directory(&pathname::absolute(&source)))
    });
    let destination = match resource_tempdir.as_ref() {
      Some(staging) => Some(staging.path().to_string_lossy().into_owned()),
      None => target
        .as_deref()
        .map(|dest| pathname::directory(&pathname::absolute(dest))),
    };
    let site = cli
      .sitedirectory
      .as_deref()
      .map(pathname::absolute)
      .or_else(|| destination.clone());
    pathname::InputConfinement {
      source,
      destination,
      site,
      paths: cli
        .search_paths
        .iter()
        .chain(&cli.sourcedirectory)
        .cloned()
        .collect(),
    }
  });
  let _confined = confinement
    .clone()
    .map(latexml_core::util::pathname::confine);

  if let Some(ref lp) = cli_log
    && !is_archive_out
    && Path::new(lp).is_file()
  {
    let _ = std::fs::remove_file(lp);
  }

  // Some arXiv source archives ship a PDF mis-named with a `.tex` extension
  // (e.g. 2301.04210.tex). Perl LaTeXML detects the `%PDF-` magic and bails
  // with a single Fatal; without this guard the binary catcode-tokenizes
  // the PDF stream and emits ~100 Error:undefined / Error:unexpected lines.
  if Path::new(&source).is_file() && latexml::main_tex::is_pdf_magic(Path::new(&source)) {
    let failure = InputFailure {
      category: "invalid".into(),
      object:   "not_tex_source".into(),
      message:  format!("PDF magic detected in source file '{source}'"),
    };
    fatal_before_conversion(external_log.as_deref(), &failure, &mut archive_tempdir);
  }

  // Stash a copy of the resolved main-tex path for end-of-run telemetry,
  // since `source` itself is moved into `converter.convert(...)`.
  let telemetry_source = source.clone();

  // Prepare converter
  let preload = if cli.preload_files.is_empty() {
    None
  } else {
    Some(cli.preload_files.clone())
  };
  let search_paths = if path_flags.is_empty() {
    None
  } else {
    Some(path_flags)
  };

  // Perl `Common/Config.pm:24,216`: `$is_bibtex = qr/(^literal:\s*@)|(\.bib$)/`.
  // `--bibtex` forces the type; otherwise auto-detect when the
  // source ends in `.bib` or begins with `literal:@`.
  let is_literal_bib = {
    let trimmed = source.trim_start_matches("literal:");
    trimmed.trim_start().starts_with('@') && trimmed.len() < source.len()
  };
  let mode = if cli.bibtex || source.ends_with(".bib") || is_literal_bib {
    Some(DigestionMode::BibTeX)
  } else {
    None
  };

  // Map `--whatsin` to the core input-chunk size (Perl Config.pm
  // L399-404 + LaTeXML.pm:165-194). `archive`/`directory` have already
  // been resolved to a concrete main `.tex` above, so the core digests
  // them as a plain document; only `math`/`fragment` change the core's
  // preamble/postamble wrapping. When `--whatsin` is unset, a supplied
  // `--preamble`/`--postamble` implies a `fragment` input.
  let whatsin_size = match cli.whatsin.as_deref() {
    Some("math") => DataSize::Math,
    Some("fragment") => DataSize::Fragment,
    Some("document") | Some("archive") | Some("directory") => DataSize::Document,
    None if cli.preamble.is_some() || cli.postamble.is_some() => DataSize::Fragment,
    _ => DataSize::Document,
  };

  // `--whatsin=xml` forces the already-converted-XML input path regardless of the
  // file's extension (Perl-style: the input analog of `--format` for output),
  // covering a core document under a name `is_xml_input` doesn't recognise (#655).
  let xml_input = is_xml_input(&source) || cli.whatsin.as_deref() == Some("xml");
  // Perl checks `--splitat` only when it splits (Config.pm L496-510).
  let mut splitat_warning = None;
  let split_xpath = if resolved.split_enabled {
    cli.splitpath.clone().or_else(|| {
      let (splitat, warning) = cli
        .splitat
        .as_deref()
        .map_or(("section", None), resolve_splitat);
      splitat_warning = warning;
      Some(make_splitpaths(splitat))
    })
  } else {
    None
  };
  // A split run that posts to its `--dest` (no archive, no joined supplements) serializes its core result straight
  // into the handoff file the streaming split reads: never a document-sized `String` (issue 777).
  let core_handoff = if cli.init.is_none()
    && !xml_input
    && supplement_sources.is_empty()
    && !is_archive_out
    && resolved.post != Some(false)
  {
    latexml::post::reserve_core_handoff(
      resolved.split_enabled,
      target.as_deref(),
      split_xpath.as_deref(),
    )
  } else {
    None
  };
  let document = cli.init.is_none();
  let do_post = post_follows(&cli, &resolved, xml_input);
  let opts = Config {
    verbosity,
    format: OutputFormat::HTML5,
    whatsin: whatsin_size,
    whatsout: DataSize::Document,
    preamble: cli.preamble.clone(),
    postamble: cli.postamble.clone(),
    mode,
    bindings_dispatch: Some(Rc::new(latexml_package::dispatch)),
    extra_bindings_dispatch: Some(Rc::new(latexml_contrib::dispatch)),
    preload,
    search_paths,
    // Perl Core.pm L45 INCLUDE_COMMENTS / L63-65 mathparse — resolved once in
    // `ResolvedOptions`. `None` leaves the setting unset (Rust comments default
    // OFF — OXIDIZED_DESIGN #2).
    include_comments: resolved.include_comments,
    // Perl Core.pm L43: STRICT; L55-57: INCLUDE_STYLES/INCLUDE_CLASSES.
    strict: if cli.strict { Some(true) } else { None },
    // Raw `.sty`/`.cls` loading and ar5iv.sty's runaway limits are this front end's default for a document
    // (OD #1080); a format build (`--init`) keeps Perl's, so the dumps stay Perl's. A latexml.sty preload's
    // `norawstyles`/`norawclasses` and limit options load after and win.
    include_styles: if document {
      Some(!cli.noincludestyles)
    } else {
      cli.includestyles.then_some(true)
    },
    if_limit: document.then_some(RUNAWAY_IF_LIMIT),
    absorb_limit: document.then_some(RUNAWAY_ABSORB_LIMIT),
    nomathparse: resolved.nomathparse,
    // `--source-map` flag OR `LATEXML_SOURCE_MAP` env enables locator
    // tracking + emission; otherwise leave unset (off). The env reads
    // once here, off the hot path. See `docs/performance/SOURCE_PROVENANCE.md`.
    source_map: if cli.source_map || std::env::var_os("LATEXML_SOURCE_MAP").is_some() {
      Some(true)
    } else {
      None
    },
    // Perl Config.pm L57 / Core.pm L60-61: --inputencoding seeds State
    // PERL_INPUT_ENCODING, which the Mouth reads to decode source bytes
    // (default utf-8 when unset).
    inputencoding: cli.inputencoding.clone(),
    streaming: resolve_streaming(cli.streaming, resolve_max_memory(cli.max_memory), &source),
    source_date_epoch,
    handoff_file: core_handoff
      .as_ref()
      .map(|staged| staged.path().to_string()),
    // Perl Core.pm L48: in State before Base_Schema defines `\thedocument@ID` from it.
    documentid: cli.documentid.clone(),
    confinement,
    post_follows: do_post,
  };
  let mut converter = Converter::from_config(opts.clone());
  // Skip engine init for already-converted XML input: post-processing is pure
  // libxml2 and never touches the TeX engine or its dump, so loading
  // TeX.pool/latex + the format dump (~85–160 ms and a chunk of RSS) is wasted
  // work. Init mode (`--init`) and every real TeX conversion still need it.
  // A format build (`--init`) reads no document: its dump must not depend on the working directory.
  if cli.init.is_none() {
    converter.note_main_source(&source);
    // Held for the session (`warn_at_session_start`): raised now, they reached stderr but no log. The session's
    // report reset logs them, or post-processing does for an XML input.
    if max_memory == 0 {
      // Removing the surprise of one flag silently disabling two guards: say
      // so, out loud, when the whole memory limit is off.
      latexml_core::common::error::warn_at_session_start(
        "memory",
        "unlimited",
        String::from(
          "--max-memory=0: memory limiting disabled entirely (cooperative guard + hard watchdog); a runaway \
           conversion may exhaust host RAM",
        ),
      );
    }
    if let Some(warning) = splitat_warning {
      latexml_core::common::error::warn_at_session_start("unexpected", "splitat", warning);
    }
  }
  if (cli.init.is_some() || !xml_input)
    && let Err(e) = converter.prepare_session(&opts)
  {
    eprintln!("Could not prepare converter session: {}", e);
    exit_removing(&mut archive_tempdir, 1);
  }

  // Per-document state a fresh converter session resets — factored so the main
  // document and each joined supplement (see the multi-document branch below)
  // apply it identically.
  fn apply_document_state(nobibtex: bool, number_sections: Option<bool>) {
    if nobibtex {
      // BIB_CONFIG = ['bbl'] — skip BibTeX, use the pre-existing `.bbl` file.
      latexml_core::state::assign_value(
        "BIB_CONFIG",
        latexml_core::common::store::Stored::Strings(Rc::new([latexml_core::common::arena::pin(
          "bbl",
        )])),
        Some(latexml_core::state::Scope::Global),
      );
    }
    // Perl `numbersections!` (default on), last-wins: `Some(true)` numbers,
    // `Some(false)` suppresses, `None` leaves the setting untouched.
    if let Some(ns) = number_sections {
      latexml_core::state::assign_value(
        "no_number_sections",
        !ns,
        Some(latexml_core::state::Scope::Global),
      );
    }
  }
  apply_document_state(cli.nobibtex, resolved.number_sections);

  if cli.init.is_some() {
    // Init mode: process file and dump state
    match latexml::ini_tex::dump_format(&mut converter, &source, target.as_deref()) {
      Ok(count) => {
        // main's plain line (no fresh-line logic: the logger never saw the `[ini_tex]` lines), hidden under `-q`.
        if latexml_core::util::logger::stderr_shows_info() {
          eprintln!("Format dump complete: {count} entries written");
        }
        // A format that logged Errors is written (a diff against a clean one finds what they cost) but the run fails,
        // as `tools/make_formats.sh` and release-dumps.yml do; Perl exits 0 (OXIDIZED_DESIGN_DIVERGENCES #1272).
        let errors =
          latexml_core::common::error::get_status(latexml_core::common::error::LogStatus::Error);
        if errors > 0 {
          eprintln!("Format dump written with {errors} error(s)");
          exit_removing(&mut archive_tempdir, 1);
        }
      },
      Err(e) => {
        eprintln!("Format dump failed: {}", e);
        exit_removing(&mut archive_tempdir, 1);
      },
    }
  } else {
    // Normal mode: convert document
    //
    // Two-layer timeout: the cooperative stomach::check_timeout gives a graceful
    // Err(Fatal) when the digestion loop can poll it, and the Watchdog (armed
    // above before archive unpacking) forcibly aborts the process if the
    // deadline is reached without cooperation (e.g. a tight native loop in
    // Marpa / libxml2 / libxslt).
    // `--max-memory` (or its `LATEXML_MAX_MEMORY` env) is the SINGLE memory
    // knob. The hard Watchdog ceiling above rides it directly; the cooperative
    // stomach RSS fuse is DERIVED from it (a fixed fraction below, leaving
    // post-processing headroom) rather than being an independent number — so
    // one flag governs one limit and `--max-memory=0` disables both. It also
    // WINS over `LATEXML_RSS_CAP_BYTES`: no env var may quietly override what
    // the user typed. That env still governs embedders which never parse CLI
    // flags and so never get here (the library test harness) — see
    // `stomach::apply_memory_ceiling`.
    latexml_core::stomach::apply_memory_ceiling(max_memory);
    if cli.timeout > 0 {
      latexml_core::stomach::set_timeout(cli.timeout);
    }
    apply_token_limit(cli.token_limit);
    // `--streaming=false` keeps the core eager: no watermark, so no switch to streaming pass 1.
    if cli.streaming == Some(false) {
      latexml_core::stomach::set_spill_disabled(true);
    } else if resolved.split_enabled && std::env::var_os("LATEXML_SPILL_AT_MIB").is_none() {
      latexml_core::stomach::set_spill_watermark_override(split_spill_watermark());
    }

    let source_for_post = source.clone();
    // XML-input mode: when the source is already-converted LaTeXML XML
    // (file extension `.xml`/`.xhtml` or content starts with `<?xml`
    // / `<document xmlns="…">`), skip the TeX → XML converter and feed
    // the file straight to post-processing. Mirrors what
    // `latexmlpost_oxide` did as a separate binary (per the
    // retirement plan in `docs/SYNC_STATUS.md`).
    let response = if xml_input {
      // Do NOT slurp the file into a String — a large already-converted
      // document (the reporter's index.xml is 614 MB) would sit resident on
      // top of the ~11× libxml2 DOM. Post-processing streams it from disk via
      // `PostDocument::new_from_file` (see the `run_post_processing_from_file*`
      // call below). We only need a non-empty `result` sentinel so the post
      // gate fires; the real input is the source path.
      latexml::converter::ConversionResponse {
        result:       Some(String::new()),
        log:          String::new(),
        status:       String::from("Status:conversion:0"),
        status_code:  0,
        handoff_file: None,
      }
    } else if supplement_sources.is_empty() {
      if streaming_restart_eligible(&cli, &opts) {
        latexml_core::stomach::set_streaming_restart_watermark(restart_watermark());
      }
      let response = converter.convert(source.clone());
      match streaming_restart_budget(&cli, &opts, &source) {
        // The eager attempt tripped the memory fuse; streaming bounds what
        // eager could not, and the auto-projection only sees source bytes
        // (30 KB of pgf can need 25 GB eager). Same fresh-session pattern as
        // a joined supplement below.
        Some(budget) => {
          // The fused attempt's boxes still sit in the stomach's lists and its
          // freed pages in mimalloc's heap: the rerun's first fuse check would
          // read the OLD peak and fuse again (measured: 807 MB against an 805 MB
          // cap half a second in). Drain and return the memory first, and only
          // rerun when it actually came back below the fuse.
          let (rss_mb, cap_mb) = release_before_rerun();
          if cap_mb > 0 && rss_mb >= cap_mb {
            // A watermark stop abandoned the eager attempt WITHOUT a Fatal:
            // failing to rerun it must not read as a clean, empty document.
            latexml_core::common::error::emit_error(
              "streaming",
              "restart",
              &format!(
                "the eager conversion stopped for memory and {rss_mb} MB stay resident after \
                 releasing it (cap {cap_mb} MB): not restarting under --streaming"
              ),
            );
            response
          } else {
            let mut streaming_opts = opts.clone();
            streaming_opts.streaming = Some(budget);
            latexml_core::watchdog::reset_memory_fatal();
            latexml_core::stomach::set_streaming_restart_watermark(None);
            let mut restarted = Converter::from_config(streaming_opts.clone());
            restarted.note_main_source(&source);
            if let Err(e) = restarted.prepare_session(&streaming_opts) {
              eprintln!("Could not prepare the streaming restart session: {}", e);
              exit_removing(&mut archive_tempdir, 1);
            }
            // The fresh session starts from an empty State: re-apply every
            // per-document knob the first session received.
            apply_document_state(cli.nobibtex, resolved.number_sections);
            apply_token_limit(cli.token_limit);
            emit_info(
              "streaming",
              "restart",
              &format!(
                "the eager conversion stopped for memory (at the restart watermark or the fuse); \
                 restarting under --streaming (fragment budget {budget} boxes, {rss_mb} MB \
                 resident after release) on the remaining wall-clock allowance"
              ),
            );
            restarted.convert(source)
          }
        },
        None => response,
      }
    } else {
      // Multi-document submission (directory with detected supplements, or
      // several files given on the CLI): convert the main, then each supplement
      // in its own fresh session, and join them into ONE core document — main
      // first, each supplement an appendix titled by its own `\title`. In-memory
      // join (`latexml::multidoc`), which suits the common small
      // main+supplement case; the whole post pipeline downstream is unchanged.
      let main_resp = converter.convert(source);
      match main_resp.result.as_deref() {
        Some(main_xml) if !main_xml.is_empty() => {
          let mut supp_xmls: Vec<String> = Vec::new();
          let mut status_max = main_resp.status_code;
          // DOCUMENTID names the main document's root; supplements get their own prefixed id space.
          let supp_opts = Config {
            documentid: None,
            ..opts.clone()
          };
          for supp in &supplement_sources {
            let mut sconv = Converter::from_config(supp_opts.clone());
            sconv.note_main_source(supp);
            if sconv.prepare_session(&supp_opts).is_err() {
              // Plain stderr, under `--quiet` too: it reports output that was not produced.
              eprintln!("Warning: could not prepare a session for supplement '{supp}'; skipping");
              continue;
            }
            // A fresh session reset thread-local state — re-apply the shared
            // per-document flags before converting this supplement.
            apply_document_state(cli.nobibtex, resolved.number_sections);
            apply_token_limit(cli.token_limit);
            let r = sconv.convert(supp.clone());
            status_max = status_max.max(r.status_code);
            match r.result {
              Some(x) if !x.is_empty() => supp_xmls.push(x),
              _ => eprintln!("Warning: supplement '{supp}' produced no output; skipping"),
            }
          }
          match latexml::multidoc::join_core_documents(main_xml, &supp_xmls) {
            Ok(joined) => latexml::converter::ConversionResponse {
              result:       Some(joined),
              log:          main_resp.log,
              status:       main_resp.status,
              status_code:  status_max,
              handoff_file: None,
            },
            Err(e) => {
              latexml_core::common::error::emit_warn(
                "multidoc",
                "join",
                &format!("multi-document join failed: {e}; rendering main only"),
              );
              main_resp
            },
          }
        },
        _ => main_resp,
      }
    };
    let _ = &source_for_post; // keep alive for post-processing
    phase_status_max = phase_status_max.max(response.status_code);
    if let Ok(mut armed) = PANIC_LOG.lock()
      && let Some((_, core_log)) = armed.as_mut()
    {
      core_log.clone_from(&response.log);
    }
    // Post-phase log (Graphics/MathML/XSLT) captured by
    // `run_post_processing_logged`; written after the core log into --log / the
    // archive log so BOTH conversion phases reach the persisted log (SYNC_STATUS
    // task 5; Perl LaTeXML.pm flushes once after convert_post). Declared out here
    // (not in the `Some(xml)` arm) so the post-if-let --log write can still see
    // it; stays empty when post-processing is skipped, keeping that --log
    // byte-identical to before.
    let mut post_log = String::new();
    // `process::exit` skips destructors: an unused reservation is dropped here, before post re-stages to its path.
    let core_handoff =
      latexml::post::used_core_handoff(core_handoff, response.handoff_file.as_deref());
    if let Some(xml) = response.result {
      let inferred_format: Option<String> = dest_format
        .clone()
        // `--whatsout=archive` with no `--dest`/`--format` still wants a
        // web bundle — default it to html5, matching the `--dest *.zip`
        // inference above (a `.zip` dest already maps to html5).
        .or_else(|| {
          if is_archive_out {
            Some("html5".to_string())
          } else {
            None
          }
        });

      // Auto-select stylesheet from format (Perl Config.pm L543-551)
      // Shared with the library entrypoint via `post::default_stylesheet` so
      // the CLI and `latexml::api` never disagree on the per-format sheet.
      let effective_stylesheet = cli.stylesheet.clone().or_else(|| {
        latexml::post::default_stylesheet(inferred_format.as_deref()).map(String::from)
      });

      // Auto-enable post-processing when dest implies HTML (Perl Config.pm L448-455)
      let is_html_format = matches!(
        inferred_format.as_deref(),
        Some("html5") | Some("html") | Some("xhtml") | Some("epub") | Some("epub3")
      );
      // XML-input mode implies post-processing — there's nothing to
      // convert (the file is already converted XML), so the only
      // meaningful action is to run the post-pipeline on it.
      // Matches the always-on post-processing behaviour of the now-
      // retired `latexmlpost_oxide` binary.
      let xml_input_mode = xml_input;
      let split_enabled = resolved.split_enabled;
      if do_post {
        post_ran = true;
        // Perl LaTeXML.pm:429 passes opts{sourcedirectory} to Post as
        // `sourceDirectory`; when omitted, Post derives it from the source
        // filename (Post.pm:727-729). Mirror that: honour `--sourcedirectory`
        // if given, else fall back to the source file's own directory.
        // Made absolute, which is ours: Perl's `pathname_canonical` (Config.pm L395-397, Pathname.pm:108-130)
        // only collapses `.`/`..`; so a relative value never leaks into the output paths computed from it.
        let source_dir = cli
          .sourcedirectory
          .as_deref()
          .map(absolute_path)
          .unwrap_or_else(|| {
            Path::new(&source_for_post)
              .parent()
              .map(|p| p.to_string_lossy().to_string())
              .unwrap_or_else(|| ".".to_string())
          });

        // `--whatsout=archive` (or a `.zip` destination) bundles into a
        // zip. When `--dest` is omitted, Perl LaTeXML.pm:185-187 invents
        // a placeholder `<source-name>.zip`; mirror that so an archive
        // job always lands a file rather than dumping HTML to stdout.
        let zip_dest: Option<String> = if is_archive_out {
          Some(match &target {
            // Perl latexmlc writes the archive to the destination as named.
            Some(t) if is_epub => t.clone(),
            Some(t) if t.to_ascii_lowercase().ends_with(".zip") => t.clone(),
            Some(t) => format!(
              "{}.zip",
              t.trim_end_matches(".html").trim_end_matches(".xml")
            ),
            None => {
              let stem = Path::new(&source_for_post)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("document");
              format!("{stem}.{}", if is_epub { "epub" } else { "zip" })
            },
          })
        } else {
          None
        };

        // For zip output, route graphics conversions through a TempDir so
        // the converted PNG/SVG files can be collected and bundled into
        // the output zip (mirroring `cortex_worker::pack_output_zip_with_resources`).
        // Without this, the Graphics post-processor wrote PNGs next to
        // `target` on the filesystem but the zip only carried HTML+log+status —
        // confirmed-bug 2026-05-18 on 1910.01256.
        let resource_tempdir = resource_tempdir.take();
        let _resources_on_exit = _resources_on_exit.take();
        let dest_for_post: Option<String> = if let Some(tmp) = resource_tempdir.as_ref() {
          // Use a stable HTML filename derived from the zip stem so the
          // Graphics processor's relative paths resolve naturally.
          let stem = zip_dest
            .as_deref()
            .and_then(|z| Path::new(z).file_stem())
            .and_then(|s| s.to_str())
            .unwrap_or("document");
          // An EPUB's content sits in OPS/ as `<name>.xhtml` (LaTeXML.pm:200-210).
          let dest = if is_epub {
            let ops = tmp.path().join("OPS");
            std::fs::create_dir_all(&ops)?;
            ops.join(format!("{stem}.xhtml"))
          } else {
            tmp.path().join(format!("{stem}.html"))
          };
          Some(dest.to_string_lossy().to_string())
        } else {
          target.clone()
        };

        // latexmlpost_oxide's default was "if no --pmml AND no
        // --stylesheet, default pmml = true". Apply the same rule for
        // XML-input mode so `latexml_oxide foo.xml --dest out.html`
        // does something useful out of the box. (`resolved.pmml` is `None` here
        // — else this default branch is not taken — so no `!cli.pmml` guard.)
        let default_pmml_for_xml_input = xml_input_mode && effective_stylesheet.is_none();
        let post_opts = PostOptions {
          // `--pmml`/`--nopmml` is last-wins (resolved in `ResolvedOptions`); when
          // neither is given, a rep may be defaulted on by the format/--post.
          pmml: resolved.pmml.unwrap_or(
            resolved.post.unwrap_or(false) || is_html_format || default_pmml_for_xml_input,
          ),
          cmml: resolved.cmml,
          keep_xmath: resolved.keep_xmath,
          stylesheet: effective_stylesheet.as_deref(),
          destination: dest_for_post.as_deref(),
          source_directory: Some(&source_dir),
          // Perl LaTeXML.pm:430 `siteDirectory`; None ⇒ Post defaults it to the
          // destination's directory (document.rs / Perl Config.pm L466-469).
          site_directory: cli.sitedirectory.as_deref(),
          search_paths: &cli.search_paths,
          default_resources: resolved.default_resources,
          css_files: &cli.css_files,
          js_files: &cli.js_files,
          noinvisibletimes: resolved.noinvisibletimes,
          mathtex: resolved.mathtex,
          unicodemath: resolved.unicodemath,
          plane1: resolved.plane1,
          hackplane1: resolved.hackplane1,
          // Perl `--urlstyle` (Config.pm L482 defaults to `server`; we default
          // to `file` — no trailing-index stripping, safest for local `file://`
          // viewing — OXIDIZED_DESIGN #134). clap already restricted the value to
          // the three valid tags, so `from_cli` never returns None here.
          url_style: cli
            .urlstyle
            .as_deref()
            .and_then(latexml_post::crossref::UrlStyle::from_cli)
            .unwrap_or(latexml_post::crossref::UrlStyle::File),
          // Config.pm L478: `none` asks for no navigation TOC.
          navigationtoc: cli.navigationtoc.as_deref().filter(|n| *n != "none"),
          // Config.pm L436 `is_html`: an `html*` format serializes as HTML, any other as XML.
          is_html: Some(
            inferred_format
              .as_deref()
              .is_some_and(|f| f.starts_with("html")),
          ),
          schemadocs: cli.schemadocs,
          split: split_enabled,
          split_xpath,
          split_naming: split_naming.as_deref(),
          xslt_parameters: &cli.xslt_parameters,
          graphics_svg_threshold_kb: cli.graphics_svg_threshold_kb,
          graphicimages: resolved.graphicimages,
          // Perl `if ($timestamp)`: "0" (and empty) means "omit the timestamp".
          timestamp: cli
            .timestamp
            .as_deref()
            .filter(|t| !t.is_empty() && *t != "0"),
          icon: cli.icon.as_deref(),
          whatsout: whatsout_mode,
          // A zip or an EPUB is made in a directory of its own, removed once packed: a cache there serves no later
          // run.
          nocache: is_archive_out || chosen_by_clap(cli.cache, cli.nocache) == Some(false),
        };
        // Drop dead core TeX state right after `MakeBibliography` (before
        // `parallel_render` sizes the worker fleet and before render phases)
        // on split runs or >256 MiB RSS so stale TeX memory doesn't starve
        // post-processing, while keeping `STATE`/`VFS_KEY`/macros alive for
        // recursive `.bib` digestion and paying zero teardown on small papers.
        let _core_release_guard = (!xml_input_mode
          && (split_enabled || latexml_core::watchdog::process_rss_kb().unwrap_or(0) > 256 * 1024))
          .then(latexml::post::arm_core_release_after_bib);
        // XML-input mode parses the (possibly huge) source straight from disk
        // via the streaming file reader; TeX-conversion output is already in
        // memory as `xml`.
        // EPUB: LaTeXML.pm check_TOC, and the title Manifest::Epub reads.
        let mut epub_title = None;
        let mut epub_xml = None;
        if is_epub {
          let core = if xml_input_mode {
            std::fs::read_to_string(&source_for_post)?
          } else {
            xml.clone()
          };
          match latexml_post::manifest::epub::prepare_source(&core) {
            Ok(source) => {
              epub_title = source.title;
              epub_xml = Some(source.xml.unwrap_or(core));
            },
            Err(e) => {
              latexml_post::Error!("epub", "TOC", "Couldn't add the EPUB navigation: {}", e)
            },
          }
        }
        let post = if let Some(core) = epub_xml.as_deref() {
          latexml::post::run_post_processing_logged(core, &post_opts)
        } else if xml_input_mode {
          latexml::post::run_post_processing_from_file_logged(&source_for_post, &post_opts)
        } else if let Some(staged) = core_handoff {
          // The core serialized its result into the handoff file: post reads it from there.
          latexml::post::run_post_processing_staged_logged(staged, &post_opts)
        } else {
          // By value: a handoff the streaming split takes is staged to disk and
          // its String freed before post runs.
          latexml::post::run_post_processing_owned_logged(xml, &post_opts)
        };
        let output = post.html;
        phase_status_max = phase_status_max.max(post.status_code);
        // The canonical combined verdict, identical to cortex_worker's fold
        // (Perl LaTeXML.pm L631-634 `max(core, post)`): the framework at
        // ~/git/cortex derives a task's final severity from the LAST
        // `Status:conversion:N` in the log — and defaults to Fatal when the
        // line is missing — so every executable must end its log with the
        // combined line, and archive `status` members must carry the same
        // canonical string (this one carried the human-readable core-only
        // message instead).
        let combined_status_code =
          latexml_core::common::error::get_status_code().max(phase_status_max);
        let combined_status_line =
          latexml_core::common::error::conversion_status_line(combined_status_code);
        post_log = post.log;
        let post_pages = post.pages;
        if let (Some(epub_dest), true) = (zip_dest.as_deref(), is_epub) {
          latexml_post::writer::ensure_parent_dir(epub_dest)?;
          if let (Some(site), Some(root)) = (resource_tempdir.as_ref(), dest_for_post.as_deref()) {
            latexml_core::util::logger::bind_log();
            let written = write_epub(
              site.path(),
              Path::new(root),
              &post_pages,
              epub_title.as_deref(),
              epub_dest,
            );
            post_log.push_str(&latexml_core::util::logger::flush_log());
            written?;
            if latexml_core::util::logger::stderr_shows_info() {
              eprintln!("Output written to {epub_dest}");
            }
          }
        } else if let Some(zip_dest) = zip_dest {
          // whatsout=archive: pack the full document + resources into a ZIP.
          latexml_post::writer::ensure_parent_dir(&zip_dest)?;
          let resource_dir = resource_tempdir.as_ref().map(|t| t.path());
          let stem = Path::new(&zip_dest)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("document");
          let html_name = format!("{stem}.html");
          // Perl LaTeXML.pm:621-629: the member is the `--log` name (default `<name>.latexml.log`).
          let log_name = cli_log
            .as_deref()
            .and_then(|lp| Path::new(lp).file_name())
            .and_then(|name| name.to_str())
            .map_or_else(|| format!("{stem}.log"), str::to_string);
          // Reproducible-build support: honour SOURCE_DATE_EPOCH for the
          // zip member timestamps (Perl Pack/Zip.pm L113-115).
          let source_date_epoch = std::env::var("SOURCE_DATE_EPOCH")
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok());
          // Emitted only after a memory-budget Fatal (`peak_memory_report`
          // is `None` otherwise): the measured peak rides just above the
          // status tail so the packed log records what the article needed —
          // see the identical placement in the `--log` file write below.
          let peak_log = latexml_core::watchdog::peak_memory_report()
            .map(|body| format!("Info:memory:peak {body}\n"))
            .unwrap_or_default();
          latexml_post::pack::pack_archive(&latexml_post::pack::PackOptions {
            zip_path: &zip_dest,
            html_filename: &html_name,
            html: &output,
            log_filename: Some(&log_name),
            log: &format!(
              "{}\n{}{}",
              assemble_conversion_log(&response.log, &post_log).trim_end(),
              peak_log,
              combined_status_line
            ),
            status: &combined_status_line,
            resource_dir,
            telemetry_json: None,
            source_date_epoch,
          })?;
          if latexml_core::util::logger::stderr_shows_info() {
            eprintln!("Output written to {zip_dest}");
          }
        } else if !(output.is_empty() && post.status_code >= 3) {
          // A post-processing Fatal leaves no output, and nothing is written (#782).
          latexml_post::writer::write_output(&output, target.as_deref())?;
        }
        // resource_tempdir is dropped here (after pack_archive has copied
        // every file in), cleaning up the converted-PNG staging directory.
      } else {
        latexml_post::writer::write_output(&xml, target.as_deref())?;
      }
    }

    // A held warning no log took (an XML input not post-processed) reaches stderr, the status and the `--log` file.
    latexml_core::util::logger::bind_log();
    latexml_core::common::error::log_session_records();
    post_log.push_str(&latexml_core::util::logger::flush_log());
    // --log: write conversion log to file (skip if already packed into
    // the ZIP by the archive output stage).
    if is_epub
      && let Some(ref log_path) = cli_log
      && external_log.is_none()
    {
      // Plain stderr, under `--quiet` too: it reports output that was not produced.
      eprintln!("Log not written: '{log_path}' exists and is kept");
    }
    if let Ok(mut armed) = PANIC_LOG.lock() {
      armed.take();
    }
    if let Some(ref log_path) = external_log
      && (is_epub || !is_archive_out)
    {
      // Write the core log and the post-phase log sequentially rather than
      // concatenating — both are already-allocated and large for real
      // articles, so a merged `format!` would allocate a third copy of their
      // combined size on the conversion path.
      // Perl parity (and the cortex contract): the `Status:conversion:N`
      // line is the LAST line of the log, carrying the combined core+post
      // verdict — the REPORT counter is shared across both phases, so
      // reading it here (after post) IS the combined code.
      let status_line = format!(
        "\n{}\n",
        latexml_core::common::error::conversion_status_line(
          latexml_core::common::error::get_status_code().max(phase_status_max)
        )
      );
      // Emitted only after a memory-budget Fatal: the kernel-tracked peak,
      // recorded in the log as the honest lower bound on what THIS article
      // needs — a figure the user has no other way to learn.
      let peak_line = latexml_core::watchdog::peak_memory_report()
        .map(|body| format!("\nInfo:memory:peak {body}"))
        .unwrap_or_default();
      if post_log.is_empty() {
        latexml_post::writer::write_output_segments(
          &[
            response.log.trim_end_matches('\n'),
            &peak_line,
            &status_line,
          ],
          Some(log_path),
        )?;
      } else {
        latexml_post::writer::write_output_segments(
          &[
            response.log.trim_end_matches('\n'),
            "\n",
            post_log.trim_end_matches('\n'),
            &peak_line,
            &status_line,
          ],
          Some(log_path),
        )?;
      }
      if latexml_core::util::logger::stderr_shows_info() {
        eprintln!("Log written to {log_path}");
      }
    }
  }

  // Perl bin/latexml:151 — `if ($exit_message) { exit(1); }`: a Fatal
  // (status_code 3) conversion exits non-zero. cortex_worker already carries the
  // identical guard (`if final_status >= 3 { process::exit(...) }`); the standalone
  // CLI was missing it, so a 0-byte "complete" run (e.g. the plain-TeX
  // `$\displaylines{...}$` runaway that trips the memory-budget Fatal — shared with
  // Perl, which terminates at the same line) exited 0 and masqueraded as success.
  // Read the global status (thread-local REPORT, as cortex_worker does) — `response`
  // is scoped to the conversion branch. Match bin/latexml's exit(1) exactly;
  // status_code 2 ("errors but recoverable") stays a 0 exit, as in Perl.
  let final_status_code = latexml_core::common::error::get_status_code().max(phase_status_max);
  // The stderr copy of the peak-memory report — present only when a
  // memory-budget Fatal fired, so clean runs stay quiet. Info-level: `-q`
  // mutes it, the log file above keeps it regardless. Placed before the
  // verdict so the verdict stays the run's final word (101/119 guards).
  if let Some(body) = latexml_core::watchdog::peak_memory_report() {
    emit_info("memory", "peak", &body);
  }
  // Perl bin/latexml L148, bin/latexmlpost L216: name an undeclared `--debug` feature; the verdict below stays the last line.
  latexml_core::common::error::check_debuggable();
  // The end-of-run verdict: the LAST line of a conversion names the COMBINED
  // core+post outcome. The core prints its own verdict when it finishes, but
  // on a post-processing run thousands of per-page lines follow it — a
  // mid-scroll "Conversion failed:" is exactly how a memory-Fatal'd partial
  // masqueraded as a successful site (131 MB witness UAT 2026-08-01:
  // truncated at Ch6, 1,572 plausible pages, silent exit 1). Also printed for
  // a non-post fatal, where repeating the verdict as the final line is cheap
  // emphasis. Printed under `--quiet` too, as Errors are (OXIDIZED_DESIGN_DIVERGENCES #1158): there the
  // core's verdict is a muted Info note, so a core run prints this one instead. Guard:
  // 119_final_status_report.
  let core_verdict_muted =
    cli.init.is_none() && !xml_input && !latexml_core::util::logger::stderr_shows_info();
  if post_ran || final_status_code >= 3 || core_verdict_muted {
    eprintln!(
      "{}",
      latexml_core::common::error::conversion_verdict(final_status_code)
    );
  }
  if final_status_code >= 3 {
    write_telemetry_record(
      cli.telemetry_out.as_deref(),
      &telemetry_source,
      wall_start,
      "fatal",
      final_status_code as i32,
    );
    #[cfg(feature = "dhat-heap")]
    drop(_dhat.take());
    exit_removing(&mut archive_tempdir, 1);
  }
  write_telemetry_record(
    cli.telemetry_out.as_deref(),
    &telemetry_source,
    wall_start,
    "ok",
    0,
  );
  #[cfg(feature = "dhat-heap")]
  drop(_dhat.take());
  exit_removing(&mut archive_tempdir, 0);
}

/// Emit a single-line JSON telemetry record. No-op when neither
/// `--telemetry-out` nor `LATEXML_TELEMETRY_OUT` is set. Errors writing
/// the file are swallowed (the conversion already succeeded; logging
/// the failure on stderr would be noise for batch runs).
fn write_telemetry_record(
  cli_path: Option<&str>,
  source: &str,
  wall_start: std::time::Instant,
  category: &str,
  exit_code: i32,
) {
  use latexml_core::telemetry;
  let path = cli_path
    .map(|s| s.to_string())
    .or_else(|| std::env::var("LATEXML_TELEMETRY_OUT").ok());
  let Some(path) = path else { return };

  // paper_id ≈ source basename without extension; cortex_worker
  // overrides this when it knows the arxiv id. Keep the binary's
  // best-effort default for direct CLI users.
  let paper_id = Path::new(source)
    .file_stem()
    .and_then(|s| s.to_str())
    .unwrap_or("")
    .to_string();
  telemetry::set_paper_id(&paper_id);
  telemetry::set_cmdline(&std::env::args().collect::<Vec<_>>().join(" "));
  if let Ok(host) = std::env::var("HOSTNAME").or_else(|_| {
    // Linux fallback: read /etc/hostname
    std::fs::read_to_string("/etc/hostname").map(|s| s.trim().to_string())
  }) {
    telemetry::set_host(&host);
  }
  telemetry::set_wall_us(wall_start.elapsed().as_micros() as u64);
  telemetry::set_category(category);
  telemetry::set_exit_code(exit_code);
  telemetry::set_max_rss_kb(read_max_rss_kb());
  let (cu, cs) = latexml_core::watchdog::children_cpu_time_us();
  telemetry::set_child_rusage_us(cu, cs);

  let record = telemetry::take();
  let line = record.to_json_line();
  if let Some(parent) = Path::new(&path).parent()
    && !parent.as_os_str().is_empty()
  {
    let _ = std::fs::create_dir_all(parent);
  }
  // Append (JSONL): batch runs pointing LATEXML_TELEMETRY_OUT at one file
  // accumulate one record per job — the contract `perf_phase_summary.py`
  // documents. `File::create` here used to truncate, silently keeping only
  // the last job's record (2026-08-23 audit papercut).
  if let Ok(mut fh) = std::fs::OpenOptions::new()
    .create(true)
    .append(true)
    .open(&path)
  {
    let _ = writeln!(fh, "{line}");
  }
}

/// Read peak resident-set size from `/proc/self/status` (`VmHWM`).
/// Returns 0 on non-Linux or read failure.
fn read_max_rss_kb() -> u64 {
  std::fs::read_to_string("/proc/self/status")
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

use latexml::post::PostOptions;

/// Assemble the persisted conversion log: core conversion log followed by the
/// captured post-phase log (Graphics/MathML/XSLT). Mirrors Perl `LaTeXML.pm`,
/// whose single `flush_log()` after `convert_post` returns both phases in one
/// buffer. `post_log` is empty when post-processing was skipped, in which case
/// the core log is returned unchanged (no behavioral drift for non-post runs).
fn assemble_conversion_log(core_log: &str, post_log: &str) -> String {
  if post_log.trim().is_empty() {
    core_log.to_string()
  } else {
    format!("{}\n{}", core_log.trim_end(), post_log.trim_end())
  }
}

// `ensure_parent_dir` now lives in `latexml_post::writer` so all
// post-processing binaries share one implementation. Perl analog:
// `LaTeXML::Post::Writer`.

fn make_splitpaths(splitat: &str) -> String {
  let ancestors: &[&str] = match splitat {
    "part" => &[],
    "chapter" => &["part"],
    "section" => &["part", "chapter"],
    "subsection" => &["part", "chapter", "section"],
    "subsubsection" => &["part", "chapter", "section", "subsection"],
    _ => &["part", "chapter"],
  };
  let back = ["bibliography", "appendix", "index"];
  let mut paths = Vec::new();
  let all_units: Vec<&str> = std::iter::once(splitat)
    .chain(ancestors.iter().copied())
    .collect();
  for unit in &all_units {
    paths.push(format!("//ltx:{}", unit));
    for b in &back {
      let mut conditions = vec![format!("preceding-sibling::ltx:{}", unit)];
      let unit_ancestors: &[&str] = match *unit {
        "part" => &[],
        "chapter" => &["part"],
        "section" => &["part", "chapter"],
        "subsection" => &["part", "chapter", "section"],
        "subsubsection" => &["part", "chapter", "section", "subsection"],
        _ => &[],
      };
      for anc in unit_ancestors {
        conditions.push(format!("parent::ltx:{}", anc));
      }
      paths.push(format!("//ltx:{}[{}]", b, conditions.join(" or ")));
    }
  }
  paths.join(" | ")
}

/// Lay out the EPUB container in `site` around the post-processed `root` (Manifest::Epub) and zip it to `epub_path`
/// (Pack/Zip.pm `get_archive`). The spine is `pages`, the documents post wrote in Split's order (the root, then each
/// page before its children), as Perl's `@docs` reaches `Manifest::Epub::process`.
fn write_epub(
  site: &Path,
  root: &Path,
  pages: &[String],
  title: Option<&str>,
  epub_path: &str,
) -> std::io::Result<()> {
  let mut documents: Vec<std::path::PathBuf> = pages.iter().map(std::path::PathBuf::from).collect();
  if documents.is_empty() {
    documents.push(root.to_path_buf());
  }
  let mut manifest = latexml_post::manifest::epub::EpubManifest::new(&site.to_string_lossy());
  if let Err(e) = manifest.process(&documents, title) {
    latexml_post::Error!("I/O", "epub", "{}", e);
  }
  let source_date_epoch = std::env::var("SOURCE_DATE_EPOCH")
    .ok()
    .and_then(|s| s.trim().parse::<u64>().ok());
  latexml_post::pack::pack_directory(site, epub_path, source_date_epoch)
}

/// Unpack a ZIP (primary) or tar.gz archive into a temp directory.
/// Returns (TempDir, main_tex_path).
///
/// Port of Perl LaTeXML::Util::Pack::unpack_source.
/// Detect whether `source` is already-converted LaTeXML XML — i.e. a
/// `.xml` file — so the TeX → XML converter front-end can be skipped
/// and the file fed straight to post-processing. Matches what Perl
/// `latexmlpost` accepts and replaces the separate (now retired)
/// `latexmlpost_oxide` binary.
fn is_xml_input(source: &str) -> bool {
  Path::new(source)
    .extension()
    .and_then(|e| e.to_str())
    .is_some_and(|ext| {
      // `xml` itself, or any compound extension ending in `-xml`/`_xml`
      // (e.g. `.preprocessed-xml`, `.core_xml`) — an already-converted
      // LaTeXML core document under a project-specific name (#655). Force it
      // explicitly with `--whatsin=xml` for names outside this pattern.
      let ext = ext.to_ascii_lowercase();
      ext == "xml" || ext.ends_with("-xml") || ext.ends_with("_xml")
    })
}

/// `process::exit` skips destructors, so an archive's unpacked sources (`--whatsin=archive`, a `TempDir`) are removed
/// first: each conversion of an arXiv zip left its whole source tree in the temp directory, which filled a per-user
/// `/tmp` quota over an A/B run. Then every path still registered with `remove_on_exit` goes, as on the watchdog's
/// exits (its timeout and memory ceiling, the allocation-failure hook): a core handoff an early exit still holds.
fn exit_removing(archive_tempdir: &mut Option<tempfile::TempDir>, code: i32) -> ! {
  latexml_core::watchdog::park_if_exiting();
  drop(archive_tempdir.take());
  latexml_core::watchdog::remove_registered_paths();
  process::exit(code)
}

/// `dir` made absolute against the working directory, its `.`/`..` kept (no symlink is resolved).
fn absolute_path(dir: &str) -> String {
  std::path::absolute(dir).map_or_else(|_| dir.to_string(), |p| p.to_string_lossy().into_owned())
}

/// Perl latexmlc's default log (bin/latexmlc L103-120): `<name>.latexml.log` in the
/// working directory, plain `latexml.log` for a literal source, `<name>` the source
/// argument's with its LAST extension stripped (Util/Pathname.pm:101 `pathname_split`:
/// `paper.tar.gz` gives `paper.tar.latexml.log`).
fn default_log_name(source: &str) -> String {
  if source.starts_with("literal:") {
    return "latexml.log".to_string();
  }
  match Path::new(source.trim_end_matches('/'))
    .file_stem()
    .and_then(|s| s.to_str())
  {
    Some(stem) => format!("{stem}.latexml.log"),
    None => "latexml.log".to_string(),
  }
}

/// Why an input could not even be opened as a conversion: the `category:object`
/// of its Fatal and the message.
struct InputFailure {
  category: String,
  object:   String,
  message:  String,
}

impl InputFailure {
  /// An archive that cannot be read: Perl's `Fatal('I/O', 'Archive', …, "Can't read in
  /// source archive")` (Util/Pack/Zip.pm:37-38).
  fn unreadable(archive: &str, error: &dyn std::fmt::Display) -> Self {
    InputFailure {
      category: "I/O".into(),
      object:   "Archive".into(),
      message:  format!("Can't read in source archive '{archive}': {error}"),
    }
  }

  /// Sources with no convertible main `.tex`, in the categories cortex_worker records for
  /// the same failures (`find_main_tex`: `invalid:not_tex_source` for a PDF named `.tex`,
  /// `invalid:no_tex_source`, `invalid:no_viable_tex`); Perl reaches them as
  /// `Fatal('invalid', 'empty_input', …)` (Core.pm:136) once `detect_source` finds no main
  /// file (Util/Pack.pm:220). `reason` is `main_tex::find_main_tex`'s message, which spells
  /// out its own `Fatal:<category>:<object>` for the PDF case.
  fn no_main_tex(source: &str, reason: &str) -> Self {
    let (category, object, message) = if let Some(rest) = reason.strip_prefix("Fatal:")
      && let Some((category, rest)) = rest.split_once(':')
      && let Some((object, message)) = rest.split_once(' ')
    {
      (category, object, message)
    } else if reason.starts_with("No .tex files") {
      ("invalid", "no_tex_source", reason)
    } else if reason.starts_with("No viable") {
      ("invalid", "no_viable_tex", reason)
    } else {
      // A message the finder does not give today: Perl's category for a source with no main file.
      ("invalid", "empty_input", reason)
    };
    InputFailure {
      category: category.into(),
      object:   object.into(),
      message:  format!("{message} ('{source}')"),
    }
  }
}

/// End a run whose input could not be opened as a conversion, as a Fatal conversion
/// ends: the `Fatal:` line, the verdict and `Status:conversion:3` (Perl latexmlc's
/// last lines), the log at `log_path` (`--log`, or the default `<stem>.latexml.log`), and
/// the Fatal exit code. A failed
/// unpack once printed a bare message and exited 1 with no Fatal, no status line and
/// no log (astro-ph9407095, astro-ph9409032, cs9610101: PostScript sources), where
/// cortex_worker and Perl both record a Fatal.
fn fatal_before_conversion(
  log_path: Option<&str>,
  failure: &InputFailure,
  archive_tempdir: &mut Option<tempfile::TempDir>,
) -> ! {
  // No `check_debuggable` here: Base never loaded, so every `--debug` feature would read undeclared.
  latexml_core::common::error::emit_fatal(&failure.category, &failure.object, &failure.message);
  let code = latexml_core::common::error::get_status_code().max(3);
  let verdict = latexml_core::common::error::conversion_verdict(code);
  let status = latexml_core::common::error::conversion_status_line(code);
  if let Some(log_path) = log_path {
    let log = format!(
      "Fatal:{}:{} {}\n{verdict}\n{status}\n",
      failure.category, failure.object, failure.message
    );
    if let Err(e) = std::fs::write(log_path, log) {
      eprintln!("Failed to write log '{log_path}': {e}");
    }
  }
  // The Fatal's verdict, printed under `--quiet` too (OXIDIZED_DESIGN_DIVERGENCES #1158).
  eprintln!("{verdict}");
  eprintln!("{status}");
  exit_removing(archive_tempdir, 1)
}

fn unpack_archive(
  archive_path: &str,
) -> Result<
  (
    tempfile::TempDir,
    latexml_core::watchdog::RemoveOnExit,
    String,
  ),
  InputFailure,
> {
  let unreadable = |e: &dyn std::fmt::Display| InputFailure::unreadable(archive_path, e);
  let (tempdir, on_exit, dest) = unpack_archive_files(archive_path).map_err(|e| unreadable(&e))?;
  // Find main .tex file (Perl: LaTeXML::Util::Pack looks for the largest .tex file
  // or one containing \documentclass)
  // (an archive input is always read confined)
  let main_tex = latexml::main_tex::find_main_tex(&dest, true)
    .map_err(|e| InputFailure::no_main_tex(archive_path, &e))?;
  Ok((tempdir, on_exit, main_tex.to_string_lossy().to_string()))
}

/// Extract `archive_path` into a fresh temporary directory, registered with the
/// watchdog immediately on creation so timeout/OOM during extraction cleans up.
fn unpack_archive_files(
  archive_path: &str,
) -> Result<
  (
    tempfile::TempDir,
    latexml_core::watchdog::RemoveOnExit,
    std::path::PathBuf,
  ),
  Box<dyn Error>,
> {
  let tempdir = tempfile::tempdir()?;
  let on_exit = latexml_core::watchdog::remove_on_exit(tempdir.path());
  let dest = tempdir.path();

  if archive_path.ends_with(".zip") {
    let file = File::open(archive_path)?;
    let archive = zip::ZipArchive::new(file)?;
    latexml::util::unpack_zip(archive, dest)?;
  } else if archive_path.ends_with(".tar.gz") || archive_path.ends_with(".tgz") {
    let file = File::open(archive_path)?;
    let gz = flate2::read::GzDecoder::new(file);
    latexml::util::unpack_tar(tar::Archive::new(gz), dest)?;
  } else if archive_path.ends_with(".tar") {
    let file = File::open(archive_path)?;
    latexml::util::unpack_tar(tar::Archive::new(file), dest)?;
  } else {
    return Err(format!("Unsupported archive format: {}", archive_path).into());
  }
  let dest = dest.to_path_buf();
  Ok((tempdir, on_exit, dest))
}

// Output-zip packing moved to `latexml_post::pack::pack_archive`
// (2026-05-18, audit follow-up for the latexml_oxide --post image-
// bundling fix). The previous inline `pack_output_zip` +
// `add_dir_to_zip` here and the parallel pair in `cortex_worker.rs`
// have been replaced by a single shared implementation — mirrors
// Perl `LaTeXML::Post::Pack`.

#[cfg(test)]
mod input_failure_tests {
  use super::*;

  /// `InputFailure::no_main_tex` classifies `find_main_tex`'s messages by their text:
  /// each one the finder actually returns lands in cortex_worker's category.
  #[test]
  fn find_main_tex_messages_have_their_categories() {
    let category = |files: &[(&str, &[u8])]| {
      let dir = tempfile::tempdir().expect("tempdir");
      for (name, bytes) in files {
        std::fs::write(dir.path().join(name), bytes).expect("write fixture");
      }
      let reason = latexml::main_tex::find_main_tex(dir.path(), true).expect_err("no main file");
      let failure = InputFailure::no_main_tex("src.zip", &reason);
      (failure.category, failure.object)
    };
    assert_eq!(
      category(&[("paper.tex", b"%PDF-1.4\n%%EOF\n")]),
      ("invalid".to_string(), "not_tex_source".to_string())
    );
    assert_eq!(
      category(&[("fig.eps", b"%!PS\n")]),
      ("invalid".to_string(), "no_tex_source".to_string())
    );
    assert_eq!(
      category(&[(
        "paper.tex",
        b"%!PS-Adobe-2.0\n%%Creator: dvips\n/TeXDict 250 dict def\n"
      )]),
      ("invalid".to_string(), "no_viable_tex".to_string())
    );
  }
}

#[cfg(test)]
mod panic_sweep_tests {
  /// The hook an aborting build installs removes the run's registered paths and writes the run's log, the core's
  /// with the panic's `Fatal:` line (issue 1011); a test build unwinds, so the hook is installed by hand and the panic
  /// caught by its thread's join. The hook claims the process's exit and kills its
  /// registered children, so the test reruns itself in a child process and leaves a `cargo test` process untouched.
  #[test]
  fn an_aborting_panic_removes_the_registered_paths() {
    const CHILD: &str = "LATEXML_PANIC_SWEEP_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
      let name = "panic_sweep_tests::an_aborting_panic_removes_the_registered_paths";
      let out = std::process::Command::new(std::env::current_exe().expect("the test binary"))
        .args(["--exact", name, "--test-threads=1"])
        .env(CHILD, "1")
        .output()
        .expect("spawn the test binary");
      let stdout = String::from_utf8_lossy(&out.stdout);
      let stderr = String::from_utf8_lossy(&out.stderr);
      assert!(out.status.success(), "{stdout}{stderr}");
      assert!(stdout.contains("1 passed"), "{stdout}{stderr}");
      return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let handoff = dir.path().join("latexml-post-handoff-1.xml");
    std::fs::write(&handoff, "<document/>").expect("handoff written");
    let _guard = latexml_core::watchdog::remove_on_exit(&handoff);
    let log = dir.path().join("paper.latexml.log");
    *super::PANIC_LOG.lock().expect("unheld") = Some((
      log.to_string_lossy().into_owned(),
      "(Processing content paper.tex... )\n".to_owned(),
    ));
    super::install_panic_hook(true);
    let joined = std::thread::spawn(|| panic!("post")).join();
    let _ = std::panic::take_hook();
    assert!(joined.is_err());
    assert!(!handoff.exists(), "the handoff survived the panic");
    let log = std::fs::read_to_string(&log).expect("the log written");
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines[0], "(Processing content paper.tex... )", "{log}");
    assert!(
      lines[1].starts_with(&format!("Fatal:panic:caught post at {}:", file!())),
      "{log}"
    );
    assert_eq!(lines[2..], ["Status:conversion:3"], "{log}");
  }
}

#[cfg(test)]
mod streaming_activation_tests {
  use std::io::Write;

  use latexml::streaming_restart::projected_source_bytes;

  use super::*;

  fn write(dir: &Path, name: &str, bytes: usize) -> std::path::PathBuf {
    let path = dir.join(name);
    let mut f = File::create(&path).expect("create fixture");
    f.write_all(&vec![b'x'; bytes]).expect("write fixture");
    path
  }

  /// A small main file that `\input`s its chapters is a BIG document: the
  /// estimate must be the tree, or auto-activation sends a half-gigabyte book
  /// down the eager path to its death.
  #[test]
  fn inclusion_fan_out_projects_the_whole_tree() {
    let tmp = tempfile::tempdir().expect("tempdir");
    write(tmp.path(), "ch1.tex", 400_000);
    write(tmp.path(), "ch2.tex", 400_000);
    let main = tmp.path().join("main.tex");
    std::fs::write(&main, "\\documentclass{book}\\input{ch1}\\input{ch2}\n").expect("write main");
    let projected = projected_source_bytes(main.to_str().unwrap());
    assert!(
      projected > 800_000,
      "expected the tree's ~800 KB, got {projected}"
    );
  }

  /// ...but a SELF-CONTAINED paper sitting in a directory of unused alternates
  /// (a common arXiv bundle shape) must still project as itself, or it would be
  /// pushed onto the fragmented path for no reason.
  #[test]
  fn self_contained_source_ignores_its_neighbours() {
    let tmp = tempfile::tempdir().expect("tempdir");
    write(tmp.path(), "old-version.tex", 900_000);
    let main = tmp.path().join("paper.tex");
    std::fs::write(
      &main,
      "\\documentclass{article}\\begin{document}x\\end{document}\n",
    )
    .expect("write main");
    let projected = projected_source_bytes(main.to_str().unwrap());
    assert!(
      projected < 100_000,
      "a self-contained paper must project as itself, got {projected}"
    );
  }

  /// `--max-memory=0` lifts the ceiling; it must not collapse the fragment
  /// budget to a single box (which spilled after every box) nor lose the
  /// watermark.
  #[test]
  fn zero_ceiling_keeps_a_workable_budget() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let main = write(tmp.path(), "src.tex", 1024);
    let budget = resolve_streaming(Some(true), 0, main.to_str().unwrap())
      .expect("forced streaming yields a budget");
    assert!(
      budget > 10_000,
      "a no-ceiling run must size fragments from the derived ceiling, got {budget} boxes"
    );
  }

  /// A fused EAGER conversion restarts under streaming only when the fuse
  /// really fired, streaming was not opted out, the run was not already
  /// streaming, and the output builds a document.
  #[test]
  fn fused_eager_run_restarts_under_streaming() {
    use latexml_core::stomach::RestartSignal;
    let tmp = tempfile::tempdir().expect("tempdir");
    let main = write(tmp.path(), "src.tex", 1024);
    let src = main.to_str().unwrap();
    let cli = |flags: &[&str]| {
      let mut argv = vec!["latexml_oxide"];
      argv.extend_from_slice(flags);
      argv.push(src);
      Cli::parse_from(argv)
    };
    let eager = Config {
      streaming: None,
      ..Config::default()
    };
    assert_eq!(
      streaming_restart_budget(&cli(&[]), &eager, src),
      None,
      "no memory stop, no restart"
    );
    for signal in [RestartSignal::Fuse, RestartSignal::Watermark] {
      latexml::streaming_restart::note_restart_signal(signal);
      let budget = streaming_restart_budget(&cli(&[]), &eager, src)
        .expect("a memory stop restarts with a fragment budget");
      assert!(
        budget > 10_000,
        "the restart budget derives from the ceiling, got {budget}"
      );
      assert_eq!(
        streaming_restart_budget(&cli(&[]), &eager, src),
        None,
        "the signal is taken by the decision"
      );
    }
    latexml::streaming_restart::note_restart_signal(RestartSignal::Fuse);
    assert_eq!(
      streaming_restart_budget(&cli(&["--streaming=false"]), &eager, src),
      None,
      "the explicit opt-out wins"
    );
    let already = Config {
      streaming: Some(1),
      ..Config::default()
    };
    assert_eq!(
      streaming_restart_budget(&cli(&[]), &already, src),
      None,
      "a streaming run that fused does not restart again"
    );
    let tex = Config {
      streaming: None,
      format: OutputFormat::TeX,
      ..Config::default()
    };
    assert_eq!(
      streaming_restart_budget(&cli(&[]), &tex, src),
      None,
      "TeX output never builds a document"
    );
    latexml_core::stomach::take_streaming_restart_signal();
    // The watermark is nine tenths of the fuse in force; none without a fuse.
    latexml_core::stomach::set_memory_cap(Some(latexml_core::stomach::soft_cap_from_ceiling(1024)));
    assert_eq!(
      restart_watermark(),
      Some(1024 * 1024 * 1024 * 3 / 4 * 9 / 10)
    );
    latexml_core::stomach::set_memory_cap(Some(0));
    assert_eq!(
      restart_watermark(),
      None,
      "memory limiting disabled entirely means no watermark"
    );
    latexml_core::stomach::set_memory_cap(None);
  }

  /// The explicit opt-out wins over auto-activation, however doomed the
  /// document looks — the only way to demand the eager path.
  #[test]
  fn explicit_false_defeats_auto_activation() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let main = write(tmp.path(), "huge.tex", 4_000_000);
    // Tiny ceiling: the projection dwarfs it, so auto would certainly fire.
    assert!(resolve_streaming(None, 16, main.to_str().unwrap()).is_some());
    assert!(resolve_streaming(Some(false), 16, main.to_str().unwrap()).is_none());
  }

  /// Activation keys on the cooperative FUSE, not the ceiling: a document
  /// projected into the 0.75-1.0x band was judged "fits" and then killed by
  /// the fuse.
  #[test]
  fn activation_uses_the_fuse_not_the_ceiling() {
    let tmp = tempfile::tempdir().expect("tempdir");
    // 1 MiB of source projects to ~1900 MiB. A 2048 MiB ceiling "fits" it,
    // but the fuse sits at 1536 MiB — which it does not.
    let main = write(tmp.path(), "band.tex", 1024 * 1024);
    assert!(
      resolve_streaming(None, 2048, main.to_str().unwrap()).is_some(),
      "a projection above the fuse must stream even when it is below the ceiling"
    );
    assert!(
      resolve_streaming(None, 8192, main.to_str().unwrap()).is_none(),
      "a projection comfortably under the fuse must stay eager"
    );
  }
}

/// GetOpt::Long-style last-wins parsing for `--opt`/`--noopt` boolean pairs
/// (issue #530). Perl reads options left-to-right and lets the rightmost win,
/// which lets a base flag list be overridden by appending more flags. clap's
/// mutual `overrides_with` on each pair reproduces that; these tests pin it.
#[cfg(test)]
mod boolean_flag_last_wins_tests {
  use super::*;

  /// Parse a CLI from a flag list, appending a dummy source so parsing succeeds.
  fn cli(flags: &[&str]) -> Cli {
    let mut argv = vec!["latexml_oxide"];
    argv.extend_from_slice(flags);
    argv.push("src.tex");
    Cli::parse_from(argv)
  }

  /// Resolved `split_enabled` for a flag list — exercises the real resolution path.
  fn split_on(flags: &[&str]) -> bool { ResolvedOptions::from_cli(&cli(flags)).split_enabled }

  #[test]
  fn chosen_by_clap_reads_back_the_resolved_pair() {
    assert_eq!(chosen_by_clap(true, false), Some(true));
    assert_eq!(chosen_by_clap(false, true), Some(false));
    assert_eq!(chosen_by_clap(false, false), None);
  }

  /// The reporter's core use case: appending the opposite flag overrides the
  /// earlier one, in either order and repeatedly — clap keeps only the last.
  #[test]
  fn split_pair_is_last_wins() {
    assert!(!split_on(&["--split", "--nosplit"]));
    assert!(split_on(&["--nosplit", "--split"]));
    // Appending once more flips it again — "global flags + file-specific flags".
    assert!(!split_on(&["--nosplit", "--split", "--nosplit"]));
    assert!(split_on(&["--split", "--nosplit", "--split"]));
  }

  /// Perl `Common/Config.pm` L124-130: a `--split*` value option turns splitting
  /// on only when neither `--split` nor `--nosplit` decided it (`unless defined`).
  #[test]
  fn split_value_options_imply_split_only_when_undecided() {
    // Undecided: any split* enables splitting.
    assert!(split_on(&["--splitat", "section"]));
    assert!(split_on(&["--splitpath", "//ltx:section"]));
    assert!(split_on(&["--splitnaming", "id"]));
    // An explicit --nosplit decides it; split* cannot re-enable, either order.
    assert!(!split_on(&["--nosplit", "--splitat", "section"]));
    assert!(!split_on(&["--splitat", "section", "--nosplit"]));
    // An explicit --split stays on.
    assert!(split_on(&["--split", "--splitat", "section"]));
    // Neither split! nor split*: off.
    assert!(!split_on(&[]));
  }

  /// `Config::post_follows` for a flag list, as `real_main` sets it.
  fn posts(flags: &[&str]) -> bool {
    let cli = cli(flags);
    post_follows(&cli, &ResolvedOptions::from_cli(&cli), false)
  }

  /// The time budget of math parsing leaves time for post-processing only where it follows: an `.xml` output stopped with
  /// most of the limit left (2204.05240, 2611.10069, 2609.34830, 2312.17275 at 60 s).
  #[test]
  fn an_xml_output_is_known_not_to_be_post_processed_before_the_conversion() {
    for xml in [
      &[][..],
      &["--dest=x.xml"],
      &["--xml"],
      &["--format=xml"],
      &["--format=xml", "--dest=x.html"],
      &["--dest=x.html", "--nopost"],
    ] {
      assert!(!posts(xml), "{xml:?}");
    }
    for html in [
      &["--dest=x.html"][..],
      &["--dest=x.xhtml"],
      &["--dest=x.zip"],
      &["--dest=x.epub"],
      &["--format=html5"],
      &["--dest=x.xml", "--post"],
      &["--dest=x.xml", "--pmml"],
      &["--dest=x.xml", "--split"],
      &["--dest=x.xml", "--stylesheet=s.xsl"],
      &["--dest=x.xml", "--embed"],
    ] {
      assert!(posts(html), "{html:?}");
    }
    let xml_input = cli(&["--dest=x.xml"]);
    assert!(post_follows(
      &xml_input,
      &ResolvedOptions::from_cli(&xml_input),
      true
    ));
  }

  /// Every negatable pair resolves to its rightmost occurrence. Guards each
  /// `overrides_with` wiring so a dropped one is caught.
  #[test]
  fn every_negatable_pair_is_last_wins() {
    let c = cli(&["--nopost", "--post"]);
    assert_eq!(chosen_by_clap(c.post, c.nopost), Some(true));
    let c = cli(&["--post", "--nopost"]);
    assert_eq!(chosen_by_clap(c.post, c.nopost), Some(false));

    let c = cli(&["--nopmml", "--pmml"]);
    assert_eq!(chosen_by_clap(c.pmml, c.nopmml), Some(true));
    let c = cli(&["--pmml", "--nopmml"]);
    assert_eq!(chosen_by_clap(c.pmml, c.nopmml), Some(false));

    let c = cli(&["--nocmml", "--cmml"]);
    assert_eq!(chosen_by_clap(c.cmml, c.nocmml), Some(true));

    let c = cli(&["--noxmath", "--keep-xmath"]);
    assert_eq!(chosen_by_clap(c.keep_xmath, c.noxmath), Some(true));

    let c = cli(&["--nomathtex", "--mathtex"]);
    assert_eq!(chosen_by_clap(c.mathtex, c.nomathtex), Some(true));

    let c = cli(&["--nounicodemath", "--unicodemath"]);
    assert_eq!(chosen_by_clap(c.unicodemath, c.nounicodemath), Some(true));
    let c = cli(&["--unicodemath", "--nounicodemath"]);
    assert_eq!(chosen_by_clap(c.unicodemath, c.nounicodemath), Some(false));

    let c = cli(&["--invisibletimes", "--noinvisibletimes"]);
    assert_eq!(
      chosen_by_clap(c.noinvisibletimes, c.invisibletimes),
      Some(true)
    );

    let c = cli(&["--plane1", "--noplane1"]);
    assert_eq!(chosen_by_clap(c.plane1, c.noplane1), Some(false));
    let c = cli(&["--noplane1", "--plane1"]);
    assert_eq!(chosen_by_clap(c.plane1, c.noplane1), Some(true));

    let c = cli(&["--defaultresources", "--nodefaultresources"]);
    assert_eq!(
      chosen_by_clap(c.defaultresources, c.nodefaultresources),
      Some(false)
    );

    let c = cli(&["--comments", "--nocomments"]);
    assert_eq!(chosen_by_clap(c.comments, c.nocomments), Some(false));

    let c = cli(&["--nocache", "--cache"]);
    assert_eq!(chosen_by_clap(c.cache, c.nocache), Some(true));
    let c = cli(&["--nocomments", "--comments"]);
    assert_eq!(chosen_by_clap(c.comments, c.nocomments), Some(true));

    let c = cli(&["--mathparse", "--nomathparse"]);
    assert_eq!(chosen_by_clap(c.nomathparse, c.mathparse), Some(true));

    let c = cli(&["--nonumbersections", "--numbersections"]);
    assert_eq!(
      chosen_by_clap(c.numbersections, c.nonumbersections),
      Some(true)
    );

    let c = cli(&["--graphicimages", "--nographicimages"]);
    assert_eq!(
      chosen_by_clap(c.graphicimages, c.nographicimages),
      Some(false)
    );
    let c = cli(&["--nographicimages", "--graphicimages"]);
    assert_eq!(
      chosen_by_clap(c.graphicimages, c.nographicimages),
      Some(true)
    );
  }

  /// The single `_prepare_options`-shaped resolve folds the whole `Cli` at once:
  /// static defaults for untouched pairs, rightmost-wins for the given ones.
  #[test]
  fn resolved_options_applies_defaults_and_last_wins() {
    // No flags: default-on options on, default-off off, tri-states unset.
    let r = ResolvedOptions::from_cli(&cli(&[]));
    assert!(r.plane1, "plane1 defaults ON");
    assert!(r.graphicimages, "graphicimages defaults ON");
    assert!(!r.cmml);
    assert!(!r.keep_xmath);
    assert!(!r.mathtex);
    assert!(!r.unicodemath);
    assert!(!r.noinvisibletimes);
    assert!(r.default_resources, "default_resources defaults ON");
    assert!(!r.split_enabled);
    assert_eq!(r.post, None);
    assert_eq!(r.pmml, None);
    assert_eq!(r.include_comments, None);
    assert_eq!(r.nomathparse, None);
    assert_eq!(r.number_sections, None);

    // Rightmost-wins flows through the resolve step.
    assert!(
      ResolvedOptions::from_cli(&cli(&["--nographicimages", "--graphicimages"])).graphicimages
    );
    assert!(!ResolvedOptions::from_cli(&cli(&["--plane1", "--noplane1"])).plane1);
    assert_eq!(
      ResolvedOptions::from_cli(&cli(&["--pmml", "--nopmml"])).pmml,
      Some(false)
    );
    assert!(ResolvedOptions::from_cli(&cli(&["--nosplit", "--split"])).split_enabled);

    // --hackplane1 forces plane1 on even against a later --noplane1 (Perl MathML.pm L70).
    assert!(ResolvedOptions::from_cli(&cli(&["--noplane1", "--hackplane1"])).plane1);
  }

  /// Each --verbose adds one and each --quiet takes one away (Perl Config.pm L53-54), `-vv` included.
  #[test]
  fn verbose_and_quiet_are_counted() {
    let c = cli(&["-vv"]);
    assert_eq!((c.verbose, c.quiet), (2, 0));
    let c = cli(&["-v", "--quiet", "--verbose", "-q", "-q"]);
    assert_eq!((c.verbose, c.quiet), (2, 3));
  }

  /// #530: a value option or flag given twice keeps its last value (GetOpt::Long), and is not a
  /// usage error; a repeatable option still accumulates.
  #[test]
  fn repeated_options_are_last_wins() {
    let c = cli(&["--urlstyle=file", "--urlstyle=server"]);
    assert_eq!(c.urlstyle.as_deref(), Some("server"));
    let c = cli(&["--dest", "a.html", "--dest=b.html", "--split", "--split"]);
    assert_eq!(c.dest.as_deref(), Some("b.html"));
    assert!(c.split);
    let c = cli(&["--css", "a.css", "--css", "b.css"]);
    assert_eq!(c.css_files, ["a.css", "b.css"]);
  }
}

#[cfg(test)]
mod xsltparameter_tests {
  use super::*;

  fn params(flags: &[&str]) -> Result<Vec<String>, clap::Error> {
    let mut argv = vec!["latexml_oxide"];
    argv.extend_from_slice(flags);
    argv.push("src.tex");
    Cli::try_parse_from(argv).map(|c| c.xslt_parameters)
  }

  /// #803: Perl's `--xsltparameter=name:value` (LaTeXML.pm L574-578) and our `KEY=VALUE` both
  /// pass a parameter; a value with neither separator is a usage error, not a silent no-op.
  #[test]
  fn xsltparameter_accepts_perls_form_and_rejects_a_malformed_one() {
    use latexml::post::parse_xslt_parameter as parse;
    let pair = |k: &str, v: &str| Some((k.to_string(), v.to_string()));
    assert_eq!(parse("FOO:bar"), pair("FOO", "bar"));
    assert_eq!(parse(" FOO : bar baz"), pair("FOO", "bar baz"));
    assert_eq!(
      parse("URL:http://x.org/?a=b"),
      pair("URL", "http://x.org/?a=b")
    );
    assert_eq!(parse("FOO=bar"), pair("FOO", "bar"));
    assert_eq!(parse("FOO=a:b"), pair("FOO", "a:b"));
    assert_eq!(parse("{http://x.org}p=v"), pair("{http://x.org}p", "v"));
    assert_eq!(parse("FOO"), None);
    assert_eq!(parse("=bar"), None);
    assert_eq!(parse(":bar"), None);
    assert!(params(&["--xsltparameter=FOO:bar", "--xsltparameter", "X=y"]).is_ok());
    let err = params(&["--xsltparameter=FOO"]).expect_err("malformed");
    assert_eq!(err.kind(), clap::error::ErrorKind::ValueValidation);
  }

  #[test]
  fn format_whatsin_whatsout_validate_and_normalize() {
    let parse = |flags: &[&str]| {
      let mut argv = vec!["latexml_oxide"];
      argv.extend_from_slice(flags);
      argv.push("src.tex");
      Cli::try_parse_from(argv)
    };
    assert_eq!(
      parse(&["--format=HTML5"]).unwrap().format.as_deref(),
      Some("html5")
    );
    assert_eq!(
      parse(&["--format=epub3"]).unwrap().format.as_deref(),
      Some("epub3")
    );
    assert_eq!(
      parse(&["--whatsin=XML"]).unwrap().whatsin.as_deref(),
      Some("xml")
    );
    assert_eq!(
      parse(&["--whatsout=archive::zip"])
        .unwrap()
        .whatsout
        .as_deref(),
      Some("archive::zip")
    );
    for bad in [
      "--format=jats",
      "--format=bogus",
      "--whatsin=bogus",
      "--whatsout=bogus",
    ] {
      let err = parse(&[bad]).expect_err(bad);
      assert_eq!(err.kind(), clap::error::ErrorKind::ValueValidation, "{bad}");
    }
  }
}
