pub mod arena;
pub mod color;
#[macro_use]
pub mod error;
pub mod cleaners;
pub mod def_parser;
pub mod dimension;
pub mod float;
pub mod font;
pub mod glue;
pub mod ligature;
pub mod local_assignments;
pub mod locator;
pub mod mathchar;
pub mod model;
pub mod mudimension;
pub mod muglue;
pub mod number;
pub mod numeric_ops;
pub mod object;
pub mod pair;
pub mod relaxng;
pub mod store;
pub mod xml;
pub mod xml_walk;

use std::rc::Rc;

use crate::{common::error::*, fmt};

#[derive(Clone, Debug)]
pub enum InputFormat {
  TeX,
  Bib,
}
#[derive(Clone, Debug)]
pub enum OutputFormat {
  TeX,
  Box,
  XML,
  HTML5,
  XHTML,
}
#[derive(Clone, Debug)]
pub enum DataSize {
  Math,
  Fragment,
  Document,
  Archive,
}

#[derive(Clone, Debug)]
pub enum DigestionMode {
  TeX,
  LaTeX,
  AmSTeX,
  BibTeX,
}
impl fmt::Display for DigestionMode {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    use self::DigestionMode::*;
    let formatted = match *self {
      TeX => "TeX",
      LaTeX => "LaTeX",
      AmSTeX => "AmSTeX",
      BibTeX => "BibTeX",
    };
    write!(f, "{formatted}")
  }
}

impl DigestionMode {
  pub fn extension(&self) -> String {
    match *self {
      DigestionMode::TeX | DigestionMode::LaTeX | DigestionMode::AmSTeX => "tex",
      DigestionMode::BibTeX => "bib",
    }
    .to_string()
  }
}

/// A compiled-binding dispatcher: given a request name, either declines
/// (`None`, so the next resolution tier is tried) or reports the load outcome
/// (`Some(Ok(()))` / `Some(Err(_))`). It resolves *compiled-in* bindings, which
/// have no source file, so it carries no path — the load note announces such a
/// binding by its module-proxy name (`<name>_sty.rs`).
pub type BindingDispatcher = Rc<dyn Fn(&str) -> Option<Result<()>>>;

/// The on-disk source a binding was loaded from, when it has one: `Some(path)`
/// for a runtime *file* binding (e.g. a `.rhai` script), `None` for a
/// compiled-in binding. Threaded through the resolving dispatcher's result so
/// the "(Loading …)" note can name the real path (#560) — rather than a State
/// side-channel.
pub type BindingSource = Option<String>;

/// The **resolving** binding dispatcher installed as the single, ordered
/// resolution chain (see `converter::install_binding_dispatch`). Unlike a bare
/// [`BindingDispatcher`], a successful load reports the [`BindingSource`] it
/// loaded from, so a file binding announces its real path and a compiled one
/// its proxy name.
pub type ResolvingBindingDispatcher = Rc<dyn Fn(&str) -> Option<Result<BindingSource>>>;

/// Finds the binding file a user supplied for a request in the local search paths (a runtime `.rhai` beside the
/// document or in a `--path` directory), which the resolving chain loads ahead of every compiled binding, as Perl's
/// `FindFile_aux` takes the first `<file>.ltxml` of SEARCHPATHS before the installed ones (Package.pm:2127-2129).
/// Installed with the chain (`converter::install_binding_dispatch`).
pub type LocalBindingFinder = Rc<dyn Fn(&str) -> Option<String>>;

/// Lift a **native** (compiled-in) binding dispatcher — one with no source file
/// to name — into a [`ResolvingBindingDispatcher`]: a successful load reports
/// `None` source, so the caller announces it by its module-proxy name. Pairs
/// with the runtime `rhai_dispatch` tier, which reports the real `.rhai` path.
pub fn native_dispatcher(
  f: impl Fn(&str) -> Option<Result<()>> + 'static,
) -> ResolvingBindingDispatcher {
  Rc::new(move |request| f(request).map(|r| r.map(|()| None)))
}

/// Perl: LABEL_MAPPING_HOOK => sub { ($label, $ctr, $norefnum) => ($refnum, $id) }
/// Returns (optional refnum string, optional id string)
pub type LabelMappingHook = Rc<dyn Fn(&str, &str, bool) -> (Option<String>, Option<String>)>;

#[derive(Clone)]
pub struct Config {
  pub verbosity:               i32,
  pub format:                  OutputFormat,
  pub whatsin:                 DataSize,
  pub whatsout:                DataSize,
  pub preamble:                Option<String>,
  pub postamble:               Option<String>,
  pub mode:                    Option<DigestionMode>,
  pub bindings_dispatch:       Option<BindingDispatcher>,
  pub extra_bindings_dispatch: Option<BindingDispatcher>,
  /// Packages to preload before processing (e.g. --preload=ar5iv.sty)
  pub preload:                 Option<Vec<String>>,
  /// Additional search paths for finding packages/inputs (e.g. --path=dir)
  pub search_paths:            Option<Vec<String>>,
  /// Whether to include XML comments in output (--nocomments sets false)
  pub include_comments:        Option<bool>,
  /// Strict error-reporting (`--strict`; State `STRICT`, Perl Core.pm L43)
  pub strict:                  Option<bool>,
  /// Raw-load `.sty` AND `.cls` sources (`--includestyles`): one flag sets State `INCLUDE_STYLES` and
  /// `INCLUDE_CLASSES` together (Perl Core.pm L55-57). `None` keeps Perl's default (off); the CLI, the library API
  /// and cortex's generic profile pass `Some(true)` (OXIDIZED_DESIGN_DIVERGENCES #1080).
  pub include_styles:          Option<bool>,
  /// Perl `$LaTeXML::IF_LIMIT` / `$LaTeXML::ABSORB_LIMIT` (`latexml.sty.ltxml:100-105`), set when the session
  /// starts, before the preloads, so a `latexml.sty` `iflimit=`/`absorblimit=` option still wins (0 = unlimited).
  /// `None` keeps Perl's default (unlimited); the front ends pass [`RUNAWAY_IF_LIMIT`] (ten times ar5iv.sty's) and
  /// [`RUNAWAY_ABSORB_LIMIT`] (ar5iv.sty's) (OXIDIZED_DESIGN_DIVERGENCES #1080).
  pub if_limit:                Option<i64>,
  pub absorb_limit:            Option<i64>,
  /// Whether to skip math parsing (--nomathparse)
  pub nomathparse:             Option<bool>,
  /// Whether to track + emit source locators (`--source-map`). Off by
  /// default; gates both per-token start capture and per-element
  /// `data-sourcepos` stamping. See `docs/performance/SOURCE_PROVENANCE.md`.
  pub source_map:              Option<bool>,
  /// Input encoding for translating source bytes to LaTeXML's internal UTF-8
  /// (`--inputencoding`; Perl Config.pm L57, Core.pm L60-61 which assigns
  /// State `PERL_INPUT_ENCODING`, default utf-8). Consumed by the Mouth's
  /// per-line decode; only affects byte→UTF-8 translation, never catcodes
  /// (for those, use the inputenc package). `None` ⇒ the utf-8 default.
  pub inputencoding:           Option<String>,
  /// Streaming (fragmented) core conversion: `Some(budget)` interleaves
  /// digest→build in fragments of ~`budget` boxes, spilling closed subtrees
  /// to disk so peak RSS is bounded by fragment size instead of document
  /// size. `None` (default) = the eager path — also the Perl-parity path
  /// (Perl is strictly digest-all→build-all; interleaving is a sanctioned
  /// divergence, activated only by the `--streaming` flag or when the
  /// projected need exceeds the memory cap). The budget is a box count on
  /// the same per-box basis as the box-list guards.
  pub streaming:               Option<usize>,
  /// The date of the source (Unix seconds, UTC): the newest modification time among the TeX source files of the
  /// bundle the document came in — an archive's entries, a directory's or a file's mtimes
  /// (`latexml::source_date`). `None` when there is none (stdin, literal input, an archive whose entries carry no
  /// time). ar5iv's archival preload sets the job's clock from it, so `\today` prints the paper's date, never the
  /// conversion's.
  pub source_date_epoch:       Option<i64>,
  /// Serialize the core result into this file, not a `String` (the CLI's split runs, whose post reads its input
  /// from a file anyway): the response then names the file in `handoff_file`. `None`: the `String` result.
  pub handoff_file:            Option<String>,
  /// The document's id (`--documentid`; Perl Config.pm L159, Core.pm L48 State `DOCUMENTID`): the root's `xml:id`
  /// and the prefix of every other id. In State before the pools load, as Base_Schema reads it to define
  /// `\thedocument@ID`.
  pub documentid:              Option<String>,
  /// A confined conversion's read roots (`crate::util::pathname::confine`; OXIDIZED_DESIGN_DIVERGENCES #1183): every
  /// archive input, and `--paranoid-input`. The front end holds the guard across the core, a restart and post.
  pub confinement:             Option<crate::util::pathname::InputConfinement>,
  /// Whether the caller post-processes the result under the same time limit: math parsing then stops early enough for
  /// both (`stomach::time_budget`). `true` unless the caller knows that the XML is its output.
  pub post_follows:            bool,
  /// Whether the document is one of several that share a database (`--dbfile`): what only another of them prints, an
  /// index entry or a cited `\bibitem`'s number, is then typeset all the same (State `SITE_DOCUMENT`).
  pub site:                    bool,
  /// The directory the document is written into, whose cache tells an earlier run's images from the author's
  /// (`util::image::set_own_outputs`).
  pub destination_directory:   Option<String>,
}
/// The front ends' default `\if` runaway ceiling, which ar5iv.sty's `iflimit` also passes (`latexml_contrib/src/
/// ar5iv_sty.rs`, the arXiv fleet's profile). The counter accumulates over the whole document, so a long pgf-heavy
/// document passes the former 48M without any runaway (tkz-grapheur-doc-fr lost its last section at 48M, DG
/// 2026-11-18: "Raise plain default 10×"; 2302.07562 converts in 128 s, DG 2026-11-23 raised ar5iv's to match); the
/// token budget and the timeout still bound a true runaway.
pub const RUNAWAY_IF_LIMIT: i64 = 480_000_000;
/// ar5iv.sty's `absorblimit`, the front ends' default ceiling on absorbed boxes.
pub const RUNAWAY_ABSORB_LIMIT: i64 = 1_299_999;
impl Default for Config {
  fn default() -> Self {
    Config {
      verbosity:               1,
      format:                  OutputFormat::XML,
      whatsin:                 DataSize::Document,
      whatsout:                DataSize::Document,
      preamble:                None,
      postamble:               None,
      mode:                    Some(DigestionMode::LaTeX),
      bindings_dispatch:       None,
      extra_bindings_dispatch: None,
      preload:                 None,
      search_paths:            None,
      include_comments:        None,
      strict:                  None,
      include_styles:          None,
      if_limit:                None,
      absorb_limit:            None,
      nomathparse:             None,
      source_map:              None,
      inputencoding:           None,
      streaming:               None,
      source_date_epoch:       None,
      handoff_file:            None,
      documentid:              None,
      confinement:             None,
      post_follows:            true,
      site:                    false,
      destination_directory:   None,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn digestion_mode_display() {
    assert_eq!(format!("{}", DigestionMode::TeX), "TeX");
    assert_eq!(format!("{}", DigestionMode::LaTeX), "LaTeX");
    assert_eq!(format!("{}", DigestionMode::AmSTeX), "AmSTeX");
    assert_eq!(format!("{}", DigestionMode::BibTeX), "BibTeX");
  }

  #[test]
  fn digestion_mode_extension() {
    assert_eq!(DigestionMode::TeX.extension(), "tex");
    assert_eq!(DigestionMode::LaTeX.extension(), "tex");
    assert_eq!(DigestionMode::AmSTeX.extension(), "tex");
    assert_eq!(DigestionMode::BibTeX.extension(), "bib");
  }

  #[test]
  fn config_default_fields() {
    let c = Config::default();
    assert_eq!(c.verbosity, 1);
    assert!(matches!(c.format, OutputFormat::XML));
    assert!(matches!(c.whatsin, DataSize::Document));
    assert!(matches!(c.whatsout, DataSize::Document));
    assert!(c.preamble.is_none());
    assert!(c.postamble.is_none());
    assert!(matches!(c.mode, Some(DigestionMode::LaTeX)));
    assert!(c.bindings_dispatch.is_none());
    assert!(c.extra_bindings_dispatch.is_none());
    assert!(c.preload.is_none());
    assert!(c.search_paths.is_none());
    assert!(c.include_comments.is_none());
    assert!(c.nomathparse.is_none());
    assert!(c.source_map.is_none());
  }

  #[test]
  fn config_clone_preserves_fields() {
    let c = Config {
      verbosity: 5,
      preload: Some(vec!["ar5iv.sty".to_string()]),
      ..Default::default()
    };
    let c2 = c.clone();
    assert_eq!(c2.verbosity, 5);
    assert_eq!(c2.preload.as_ref().unwrap(), &vec!["ar5iv.sty".to_string()]);
  }

  #[test]
  fn input_format_variants() {
    // Debug trait at minimum is derived; Clone too.
    let _ = InputFormat::TeX;
    let _ = InputFormat::Bib;
    let cloned = InputFormat::TeX.clone();
    assert!(matches!(cloned, InputFormat::TeX));
  }

  #[test]
  fn output_format_variants() {
    let _ = OutputFormat::TeX;
    let _ = OutputFormat::Box;
    let _ = OutputFormat::XML;
    let _ = OutputFormat::HTML5;
    let _ = OutputFormat::XHTML;
    let cloned = OutputFormat::XML.clone();
    assert!(matches!(cloned, OutputFormat::XML));
  }

  #[test]
  fn data_size_variants() {
    let _ = DataSize::Math;
    let _ = DataSize::Fragment;
    let _ = DataSize::Document;
    let _ = DataSize::Archive;
    let cloned = DataSize::Document.clone();
    assert!(matches!(cloned, DataSize::Document));
  }
}
