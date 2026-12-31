//! The core of latexml-oxide: the TeX engine that reads a document and builds its XML, the port of Perl
//! LaTeXML's `LaTeXML::Core`, `LaTeXML::Common` and the definers of `LaTeXML::Package`.
//!
//! A conversion runs through the stages Perl's does: the [`mouth`] turns characters into tokens, the [`gullet`]
//! expands macros and reads arguments, the [`stomach`] digests tokens into boxes, and the [`document`] builds the XML
//! from them. The global [`state`] holds every definition ([`definition`]) and value, thread-local per conversion.
//! The [`binding`] module holds the definers and loaders (`DefMacro`, `DefConstructor`, `RequirePackage`, …) that
//! the bindings in `latexml_engine` and `latexml_package` are written with.
//!
//! Most users want the `latexml` crate, which drives a whole conversion. For the Perl-to-Rust map, read
//! [ORGANIZATION.md](https://github.com/dginev/latexml-oxide/blob/main/docs/parity/ORGANIZATION.md).
#![allow(missing_docs)]
#![allow(clippy::invisible_characters)] // Font metrics contain real zero-width Unicode chars from TFM files
extern crate rustc_hash;

/// Auxiliary macros
#[macro_use]
pub mod aux_macros;
/// The Token and its Catcode
#[macro_use]
pub mod token;
/// Common abstractions that are useful at various stages of Core processing
#[macro_use]
pub mod common;
pub mod cycle_guard;
pub mod stack_guard;
/// Grouping Tokens together
#[macro_use]
pub mod tokens;
/// The programmable API foundation for creating bindings of LaTeX sty/cls libraries
#[macro_use]
pub mod binding;
/// Support for TeX-like Alignments
pub mod alignment;
/// TeX comments as standalone objects
pub mod comment;
/// All possible definitions for TeX-native commands (expandable, primitive, constructor,...)
pub mod definition;
/// a shared interface for digested objects
pub mod digested;
/// An abstraction layer over the converted XML document
pub mod document;
/// The Gullet is responsible for reading Tokens and other data from the Mouth
pub mod gullet;
/// A LaTeX-like Key-Value object
pub mod keyval;
/// A collection of Key-Value objects, typically from a single LaTeX argument
pub mod keyvals;
/// Rules for combining together characters and other text rules
pub mod ligature;
/// Where TeX can end a line between two boxes of a list
pub mod line_breaks;
/// A list of `Digested` objects
pub mod list;
/// The mouth is a thin interface over a file, responsible for reading characters and associating
/// them with catcodes
pub mod mouth;
/// The abstraction layer used by the Gullet to read arguments for the various kinds of TeX object
/// definitions
pub mod parameter;
/// Rules for rewriting the constructed XML document, after core processing has completed
pub mod rewrite;
/// A global, singleton, mutable state - hosts almost all TeX-facing runtime information for the
/// conversion
#[macro_use]
pub mod state;
/// Code generator: dump file → compiled Rust module
pub mod dump_codegen;
/// Reader for Rust-native kernel dump files
pub mod dump_reader;
/// Writer for Rust-native kernel dump files
pub mod dump_writer;
/// The stomach is an abstraction responsible for digesting `Tokens` and `Register`s prepared by the
/// Gullet into Boxes
#[macro_use]
pub mod stomach;

/// Miri soundness model for the `runtime-bindings` re-entrant trampoline (PR #248
/// B1). Test-only; the real path is libxml2-backed and cannot be Miri-checked.
#[cfg(test)]
mod runtime_bindings_reentrancy_model;
// sxml and watchdog are documented by their own `//!` alone: an outer doc here as well made stable rustdoc (1.100)
// resolve the module docs' intra-doc links in this scope, where they fail.
pub mod sxml;
/// A TeX-like digested Box
pub mod tbox;
/// Per-job structured telemetry: phase wall times, counts, resource peaks.
/// See `docs/performance/TELEMETRY.md` for the design contract.
pub mod telemetry;
/// Auxilary utilities that do not participate in the main conversion abstraction
pub mod util;
pub mod watchdog;
/// A TeX-like digested Whatsit
pub mod whatsit;

use std::{borrow::Cow, fmt, rc::Rc};

use libxml::tree::Node;
/// Initialize libxml2 for thread safety. Must be called before any libxml2
/// operations that don't go through `libxml::parser::Parser`. Delegates to
/// the safe wrapper in rust-libxml, which uses its own `std::sync::Once` to
/// guarantee exactly-once initialisation even across threads.
///
/// See: <https://dev.w3.org/XInclude-Test-Suite/libxml2-2.4.24/doc/threads.html>
pub fn ensure_libxml_init() { libxml::init_parser(); }

/// Free this thread's accumulated engine state — the three `State` singletons (`STATE`, `STD_STATE`, `STY_STATE`),
/// the string-interner arena, the model, gullet, stomach and local assignments, and the per-conversion caches — and
/// rebuild them empty, as a fresh thread's [`init_thread_engine`] leaves them.
///
/// **Why this exists.** The engine's roots are leaked per-thread statics (`thread_root!`/`thread_static!`,
/// aux_macros.rs): they run no destructor at thread exit, so a thread that converts and exits leaks its engine
/// (~110 MB for a typical document) unless it resets first. The test harness (a fresh libtest thread per test), the
/// render and dump workers reset before their thread exits; the library API (`latexml::api`) resets after each call
/// and keeps the thread for the next one, so a long-lived host holds one rebuilt engine (~36 MB) per parked worker, not
/// one per call, and a worker about to exit runs [`shrink_thread_engine`] instead. The persistent `cortex_worker`
/// never resets: it keeps the dump definitions across papers.
///
/// **Returns** whether the thread may convert again. The per-thread token and gullet symbol constants (`TOKEN_BEGIN`,
/// …, token.rs; `DEFERRED_COMMANDS`, `COLUMN_ENDS`) are built once and hold arena symbols; they are pinned again in
/// creation order into the new arena, and `true` means every one got its old symbol back — always so on a thread that
/// ran [`init_thread_engine`] before anything else touched the arena. `false`: the thread must not convert again (a
/// stale constant would alias another string, the phantom-symbol bug class of the REPORT-map fix, 7b64a48ad1).
///
/// **Soundness.** Resetting the interner invalidates every live `SymStr` on the thread, so call this only between
/// fully independent conversions, once the previous conversion's output is owned data. Other symbol-holding
/// thread-locals are reset here (`reset_conversion_state`, the arena-keyed reports and memos, `pin!` site caches) or
/// at a conversion's start, or are scoped to a call (stacks popped by guards). Not reclaimed: kpathsea's ls-R/cnf hash
/// tables, 8.6 MB of C heap allocated once per process.
pub fn reset_thread_engine() -> bool {
  common::arena::reset();
  // The roots rebuilt in the new arena first, in `init_thread_engine`'s order (the States after it: their catcode
  // templates hold symbols); the per-thread symbol constants, never rebuilt, checked to have their symbols back.
  let reusable = token::repin_constants();
  common::model::initialize_model();
  let reusable = gullet::repin_constants() && reusable;
  state::reset_thread_state();
  stomach::set_stomach(Stomach::default());
  common::local_assignments::initialize_localized();
  // The error REPORT's `undefined`/`missing` maps are keyed by arena `SymStr`s,
  // so they MUST be cleared together with the arena — otherwise a stale key
  // resolves, in the renumbered arena, to a different string (phantom undefined).
  // (`reset_arena_keyed_reports` is in scope via `pub use crate::common::error::*`.)
  reset_arena_keyed_reports();
  // The is_noexpand_family and fontmap-key memos are keyed by arena symbols —
  // same stale-alias hazard as the REPORT maps; clear them with the arena.
  token::reset_noexpand_family_memo();
  binding::content::reset_fontmap_key_memo();
  reset_conversion_state();
  reusable
}

/// Empty this thread's engine roots to their smallest values, for a thread about to exit: the roots are leaked
/// statics (no destructor at thread exit), so a thread that exits after [`reset_thread_engine`] leaves its rebuilt
/// engine behind (~36 MB: the 2^17-slot interner, the three dump-sized States); after this, little more than the
/// roots' boxes. The thread must not convert again. The library API's workers run it before they exit (retired,
/// evicted, or after a panic); allocation-light, it needs no destructor and no `unsafe` (STABLE1 APIPOOL).
pub fn shrink_thread_engine() {
  common::local_assignments::initialize_localized();
  stomach::set_stomach(Stomach::default());
  gullet::shrink();
  state::shrink_thread_state();
  *common::model::MODEL.borrow_mut() = Model::default();
  reset_arena_keyed_reports();
  *REPORT.borrow_mut() = LogState::default();
  shrink_error_notes();
  util::logger::shrink();
  token::reset_noexpand_family_memo();
  binding::content::reset_fontmap_key_memo();
  reset_conversion_state();
  // Last: the roots above held symbols of the arena it replaces.
  common::arena::shrink();
}

/// Build this thread's engine roots in dependency order (arena, token constants, model, gullet, catcode templates),
/// as every conversion's `Core::new` does first. A thread that runs this before its first conversion may run more
/// after [`reset_thread_engine`] (which returns `true` there): the constants get back the symbols they hold.
pub fn init_thread_engine() {
  common::arena::force_init(); // leaf
  token::force_init(); // token constants -> arena
  common::model::force_init(); // Model::new -> arena
  gullet::force_init(); // DEFERRED_COMMANDS / COLUMN_ENDS / GULLET -> arena
  state::force_init(); // STD_STATE / STY_STATE templates -> arena
}

/// Release the TeX engine's thread-local state (`STATE`, `STOMACH`, `GULLET`,
/// `StringInterner` arena, and per-conversion caches) after `MakeBibliography`
/// completes and before the render phases (`parallel_render`, `CrossRef`,
/// `Graphics`, `MathML`, `XSLT`), while keeping `REPORT` (including
/// `undefined`/`missing` macro/file tallies), `LOGGER`, `telemetry`, and
/// watchdog/deadline limits intact.
///
/// On a large split book, dead core engine state can retain gigabytes in the
/// parent process throughout post-processing, starving `parallel_render`'s
/// worker memory budget (`RENDERFLEETBIG`).
///
/// **Safety / ordering contract:**
/// 1. Call ONLY **after** `MakeBibliography` finishes — `MakeBibliography`
///    reads virtual `.bib` files (`VFS_KEY`) and runs recursive `.bib`
///    digestion against live `STATE` (author preamble macros and
///    `lx@bibliography@normalfont`, OD #779).
/// 2. Call ONLY in a one-shot process/thread that will NOT re-enter the TeX
///    engine afterward (see the reuse contract on
///    [`reset_thread_engine`]).
pub fn release_core_state_for_post() {
  let post_values = PostStateValues::capture();
  preserve_arena_keyed_reports_across(|| {
    common::local_assignments::initialize_localized();
    gullet::initialize_gullet();
    stomach::initialize_stomach();
    state::reset_thread_state();
    common::arena::reset();
    token::reset_noexpand_family_memo();
    binding::content::reset_fontmap_key_memo();
    reset_conversion_state();
  });
  post_values.restore();
}

/// The STATE values the render phases still read once the engine's state is
/// released ([`release_core_state_for_post`]) or, in a page-render worker
/// process, never built:
/// - `NOMINAL_FONT_SIZE`: `font::defsize()` ← `Font::math_default()`, the
///   MathML presentation's negative-space `<mpadded>` widths on documents whose
///   nominal font size differs from 10pt (a0poster's 25pt, 11pt/12pt classes;
///   `latexml_post/src/mathml/presentation.rs`);
/// - `MAX_ERRORS`: the error cap, `error::note_error_cap()` / `Error!` (tikz
///   raises it from 100 to 1000);
/// - `\pdfimageresolution`: what a raster that states no resolution is shown at (2012.02570, 0907.3132).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PostStateValues {
  pub nominal_font_size: Option<f64>,
  pub max_errors:        Option<i64>,
  pub image_resolution:  Option<f64>,
}

impl PostStateValues {
  /// Read the values from this thread's STATE.
  pub fn capture() -> Self {
    PostStateValues {
      nominal_font_size: state::lookup_float("NOMINAL_FONT_SIZE").map(|f| f.0),
      max_errors:        state::try_lookup_int("MAX_ERRORS"),
      image_resolution:  Some(util::image::pdf_image_resolution()).filter(|res| *res != 72.0),
    }
  }

  /// Assign the captured values globally in this thread's STATE.
  pub fn restore(self) {
    if let Some(sz) = self.nominal_font_size {
      state::assign_value(
        "NOMINAL_FONT_SIZE",
        common::float::Float(sz),
        Some(state::Scope::Global),
      );
    }
    if let Some(max) = self.max_errors {
      state::assign_value("MAX_ERRORS", max, Some(state::Scope::Global));
    }
    if let Some(res) = self.image_resolution {
      util::image::set_image_resolution(res);
    }
  }
}

/// Forgets what one conversion leaves on its thread for the next, as Perl builds a fresh State per document
/// (LaTeXML.pm:232): a persistent `cortex_worker` converts its papers on one thread. Called at each conversion's start
/// ([`initialize_report`]) and by [`reset_thread_engine`]. Not every per-conversion reset: the gullet's, the math
/// parser's, the telemetry's and the rescued boxes' are in `Core::initialize_singletons`, the engine crate's (the fm
/// reading, the title-page check, the pdfTeX random generators) in `Converter::initialize_session`; a stack a guard
/// pops on unwinding needs none.
pub fn reset_conversion_state() {
  // The deferred diagnostics and the unknown KeyVals keys reported (each reported once per conversion, ST3).
  util::logger::reset_deferred_diagnostics();
  keyvals::reset_unknown_keys_reported();
  // A speculative scope's log muting (`SuppressLogOutputGuard`) ends with the conversion.
  reset_suppress_log_output();
  // Lookups memoized per conversion: a cwd-relative kpsewhich miss, case-insensitive dir listings,
  // an image's size, a font's metrics.
  util::pathname::clear_kpsewhich_memo();
  util::pathname::clear_nocase_dir_cache();
  util::image::clear_image_size_memo();
  common::font::tfm::reset_tfm_cache();
  stomach::reset_cut_bib_arguments();
  // The frontmatter fields' provenance (OXIDIZED_DESIGN #715), the files read raw and the stand-in copies'
  // provides-modes (#731).
  document::reset_field_provenance();
  binding::content::reset_raw_read_paths();
  definition::origin::reset_copy_provides();
  binding::additions::reset_code_read();
  // A planned `\lx@refstepcounter` step a panic unwound past (`take_pending_step` never ran) would type the next
  // paper's first step on that counter.
  binding::counter::dialect::reset_refstep_state();
  // A predecessor's spent "Mouth is unexpectedly already closed" budget made the next paper's first one a Fatal.
  gullet::reset_mouth_closed_errors();
  binding::content::reset_subfile_package_load();
  binding::kernel_autoload::reset_undefined_fallback();
  binding::kernel_autoload::reset_first_use_providers();
  // A stashed Fatal (`stomach::stash_fatal`) is the conversion's: an LSP re-warm or a post release does not inherit it.
  stomach::set_aside_stashed_fatal();
  #[cfg(feature = "token-locators")]
  token::clear_token_origins();
}

pub use crate::common::error::*;
use crate::{
  common::{
    arena::SymHashMap as HashMap, dimension::Dimension, font::Font, locator::Locator, model::Model,
    numeric_ops::NumericOps, object::Object, store::Stored,
  },
  definition::register::RegisterValue,
  digested::{Digested, DigestedData},
  document::Document,
  state::{State, StateOptions, set_state},
  stomach::Stomach,
  tbox::Tbox,
  tokens::Tokens,
};

/// The empty property map of an object that has none. A `const` reference, not a `static`: a static needs `Sync`, which
/// `Stored` (it holds `Rc`s and libxml nodes) is not; the empty map holds no `Stored`, so every thread may read it.
pub const NO_PROPERTIES: &HashMap<Stored> = &common::arena::SymHashMap(
  rustc_hash::FxHashMap::with_hasher(rustc_hash::FxBuildHasher),
);

/// The Core conversion runtime
pub struct Core {
  /// a list of library names to be preloaded before the main conversion begins
  pub preload: Vec<String>,
}

/// Configuration for the Core processing
#[derive(Default)]
pub struct CoreOptions {
  // First, state::related options:
  /// a custom schema-induced model (default is `None`) for the final XML
  pub model:            Option<Model>,
  /// default is 0, sub-zero values are quiet, positive values are verbose
  pub verbosity:        Option<i32>,
  /// strict error-reporting (is this still used?)
  pub strict:           Option<bool>,
  /// toggle preserving comments in the XML on/off
  pub include_comments: Option<bool>,
  /// toggle loading raw .sty modules on/off
  pub include_styles:   Option<bool>,
  /// disable math parsing (enabled by default)
  pub nomathparse:      Option<bool>,
  /// enable source-locator (`--source-map`) tracking + emission (off by
  /// default). See `docs/performance/SOURCE_PROVENANCE.md`.
  pub source_map:       Option<bool>,
  /// an optional, fixed id prefix for all xml:id attributes
  pub documentid:       Option<String>,
  /// the list of paths used for loading TeX sources and packages
  pub search_paths:     Option<Vec<String>>,
  /// the list of paths used for loading graphics assets
  pub graphics_paths:   Option<Vec<String>>,
  /// set an explicit encoding of the input text
  pub input_encoding:   Option<String>,
  /// a list of package names to preload before processing start
  pub preload:          Option<Vec<String>>,
}

/// A size property as a Dimension: a Dimension itself, a Glue's natural size, and a MuGlue/MuDimension in scaled
/// points at the current font size (TeX's `math_kern`, tex.web §717); `None` for anything else.
pub fn stored_dimension(s: Option<&Stored>) -> Option<Dimension> {
  match s? {
    Stored::Number(_) => None,
    value => value.into(),
  }
}

impl Core {
  /// instantiate a new Core processor
  pub fn new(options: CoreOptions) -> Self {
    // Eagerly initialize the engine's per-thread roots, LEAVES-FIRST,
    // on THIS thread before any of them is touched re-entrantly. ARENA is the
    // universal leaf (every root's initializer interns via arena::pin);
    // the token constants, MODEL, the gullet roots and the STD/STY catcode
    // templates all reach into ARENA (and the gullet/template roots build
    // tokens). Forcing them in dependency order up front — before
    // `set_stomach`/`set_state` below trigger their own initializers, and
    // before expansion lazily touches the gullet/catcode roots mid-run —
    // guarantees no root's init (`thread_root!`/`thread_static!`) ever runs another root's init
    // *re-entrantly*. That cross-root-during-init pattern is
    // benign on Linux/ELF TLS but is the documented macOS hazard
    // (rust-lang/rust#29594) behind the macOS worker-thread memory
    // corruption in issue #217 (varying garbage node types → panics /
    // SIGSEGV / SIGBUS, only on macOS, only in libtest's worker threads —
    // the single-conversion main-thread CLI was never affected). Forcing
    // just ARENA+MODEL cut the failures 4→1; this completes the set. No
    // behavioral change on Linux (these all initialize during any
    // conversion anyway — this only fixes the ORDER).
    init_thread_engine();
    let preload = options.preload.unwrap_or_default();
    // pass on the state::options, defaults are handled in state::new
    let state_options = StateOptions {
      model: options.model,
      verbosity: options.verbosity,
      strict: options.strict,
      include_comments: options.include_comments,
      documentid: options.documentid,
      search_paths: options.search_paths,
      graphics_paths: options.graphics_paths,
      include_styles: options.include_styles,
      input_encoding: options.input_encoding,
      nomathparse: options.nomathparse,
      source_map: options.source_map,
      ..StateOptions::default()
    };
    stomach::set_stomach(Stomach::default());
    set_state(State::new(state_options));
    Core { preload }
  }
}
/// Common operations for Box-like (digested) data
pub trait BoxOps: Object {
  /// If composite, unwrap into the contained digested objects (or return self)
  fn unlist(&self) -> Vec<Digested> { Vec::new() }
  fn unlist_ref(&self) -> Vec<Cow<'_, Digested>> { Vec::new() }
  /// absorb the current object into the `Document` XML - returning the corresponding nodes
  fn be_absorbed(&self, document: &mut Document) -> Result<Vec<Node>>;
  /// be_absorbed but with allowed side-effects on the carrier (for `Alignment` only)
  fn be_absorbed_mut(&mut self, _document: &mut Document) -> Result<Vec<Node>> {
    self.be_absorbed(_document)
  }
  /// build a string representation of the underlying digested data
  fn get_string(&self) -> Result<Cow<'_, str>>;
  /// get the underlying tokens (preceding digestion)
  fn get_tokens(&self) -> Option<&Tokens> { None }
  /// deprecated: get the map of named properties. This can not be usable as long as we have any
  /// data behind a RefCell wrapper.
  /// Use `with_properties` instead.
  fn get_properties(&self) -> &HashMap<Stored> { NO_PROPERTIES }

  /// execute a function using this object's named properties
  fn with_properties<R, FnR>(&self, caller: FnR) -> R
  where FnR: FnOnce(&HashMap<Stored>) -> R;
  /// get a mutable reference to the map of named properties
  fn get_properties_mut(&mut self) -> &mut HashMap<Stored> {
    panic!("get_properties_mut called on type without mutable properties");
  }
  /// set a named property (allows all `Stored` types for values)
  fn set_property<T: Into<Stored>>(&mut self, key: &str, value: T) {
    self.get_properties_mut().insert(key, value.into());
  }
  /// [`BoxOps::set_property`] for a memo — a value the box can compute again — which a box busy elsewhere (being
  /// absorbed) does without, where Perl's plain hash store (Box.pm:294-296) always lands.
  fn set_memo_property<T: Into<Stored>>(&mut self, key: &str, value: T) {
    self.set_property(key, value);
  }
  /// get a single named property (with special "isSpace" check)
  fn get_property(&self, key: &str) -> Option<Cow<'_, Stored>> {
    self.with_properties(|props| {
      if key == "isSpace" {
        match props.get(key) {
          Some(value) => Some(Cow::Owned(value.clone())),
          None => {
            let tex = self
              .get_tokens()
              .map(|tks| tks.clone().untex())
              .unwrap_or_default(); // !
            if !tex.is_empty() && tex.chars().all(char::is_whitespace) {
              // Check the TeX code, not (just) the string!
              Some(Cow::Owned(Stored::Bool(true)))
            } else {
              None
            }
          },
        }
      } else {
        props.get(key).map(|v| Cow::Owned(v.clone()))
      }
    })
  }
  fn get_property_string(&self, key: &str) -> String {
    self
      .get_property(key)
      .map(|v| v.to_string())
      .unwrap_or_default()
  }
  /// get a mutable reference to a single named property (does NOT have the "isSpace" check)
  fn get_property_mut(&mut self, key: &str) -> Option<&mut Stored> {
    self.get_properties_mut().get_mut(key)
  }
  /// checks if a property key has been set
  fn has_property(&self, key: &str) -> bool {
    self.with_properties(|props| props.contains_key(key))
  }
  /// obtains a boolean property value (false unless `Stored::Bool`)
  fn get_property_bool(&self, key: &str) -> bool {
    self.with_properties(|props| matches!(props.get(key), Some(Stored::Bool(true))))
  }
  /// obtains the "body" of a digested object which captured it
  fn get_body(&self) -> Result<Option<Digested>> {
    Error!(
      "boxops",
      "get_body",
      "Generic BoxOps::get_body should never be called!"
    );
    Ok(None)
  }
  /// gets the associated font, if any
  fn get_font(&self) -> Result<Option<Rc<Font>>>;
  /// sets an associated font
  fn set_font(&mut self, _font: Rc<Font>) { /* no-op for types without font */
  }
  /// sets a "width" property, for sizing
  fn set_width<T: Into<Stored>>(&mut self, width: T) { self.set_property("width", width); }

  // For the dimensions of boxes, we'll store the (lazily) computed size as:
  //    cached_width, cached_height, cached_depth
  // and the explicitly requested/assigned size as
  //    width, height, depth.
  // Generally speaking, an XML element should only get width, height, depth
  // attributes when they were explicitly set.
  // However, when requesting the size of a box, you'd get either (w/ explicit size overriding)

  /// gets the "width" property value, if any
  fn get_width(&self, options: Option<HashMap<Stored>>) -> Result<Option<RegisterValue>> {
    if !self.has_property("width") && !self.has_property("cached_width") {
      // TODO: Restore caching?
      // self.compute_size_store(options.unwrap_or_default())?
      let (w, ..) = self.compute_size(options.unwrap_or_default())?;
      return Ok(Some(RegisterValue::Dimension(w)));
    }

    // A declared width that is no dimension (a String attribute: diagbox, `\rotate[f]`) falls through; a mu width is
    // read in pt (`\hbox{\,}` 1.66663pt).
    let declared =
      |key: &str| stored_dimension(self.get_property(key).as_deref()).map(RegisterValue::Dimension);
    Ok(
      match declared("width").or_else(|| declared("cached_width")) {
        Some(width) => Some(width),
        None => Some(RegisterValue::Dimension(
          self.compute_size(options.unwrap_or_default())?.0,
        )),
      },
    )
  }
  /// sets a "height" property value, for sizing
  fn set_height<T: Into<Stored>>(&mut self, width: T) { self.set_property("height", width); }
  /// gets the "height" property value, if any.
  /// Checks "height", then "cached_height", then computes from font if needed.
  fn get_height(&self) -> Option<RegisterValue> {
    let declared =
      |key: &str| stored_dimension(self.get_property(key).as_deref()).map(RegisterValue::Dimension);
    declared("height")
      .or_else(|| declared("cached_height"))
      .or_else(|| match self.compute_size(HashMap::default()) {
        Ok((_, h, _)) => Some(RegisterValue::Dimension(h)),
        _ => Some(RegisterValue::Dimension(Dimension::default())),
      })
  }
  /// sets a "depth" property value, for sizing
  fn set_depth<T: Into<Stored>>(&mut self, width: T) { self.set_property("depth", width); }
  /// gets the "depth" property value, if any.
  /// Checks "depth", then "cached_depth", then computes from font if needed.
  fn get_depth(&self) -> Option<RegisterValue> {
    let declared =
      |key: &str| stored_dimension(self.get_property(key).as_deref()).map(RegisterValue::Dimension);
    declared("depth")
      .or_else(|| declared("cached_depth"))
      .or_else(|| match self.compute_size(HashMap::default()) {
        Ok((_, _, d)) => Some(RegisterValue::Dimension(d)),
        _ => Some(RegisterValue::Dimension(Dimension::default())),
      })
  }
  /// gets the box size as a triple of (width, height, depth)
  /// the generic implementation is immutable and will recompute the size on each call
  /// see `Digested::get_size` for a variant with interior mutability which caches the box size
  fn get_size(
    &mut self,
    options: Option<HashMap<Stored>>,
  ) -> Result<(
    Dimension,
    Dimension,
    Dimension,
    Dimension,
    Dimension,
    Dimension,
  )> {
    // TODO: Reintroduce caching?
    // The size just computed stands in for a memo the box could not keep (`set_memo_property`: busy elsewhere).
    let computed = if !(self.has_property("cached_width")
      && self.has_property("cached_height")
      && self.has_property("cached_depth"))
    {
      Some(self.compute_size_and_cache(options.unwrap_or_default())?)
    } else {
      None
    };
    let computed_width = computed.map(|c| Stored::from(c.0));
    let computed_height = computed.map(|c| Stored::from(c.1));
    let computed_depth = computed.map(|c| Stored::from(c.2));
    self.with_properties(|props| {
      let (width, height, depth, cached_width, cached_height, cached_depth) = (
        props.get("width"),
        props.get("height"),
        props.get("depth"),
        props.get("cached_width").or(computed_width.as_ref()),
        props.get("cached_height").or(computed_height.as_ref()),
        props.get("cached_depth").or(computed_depth.as_ref()),
      );

      // eprintln!("SIZE of {} {}", std::any::type_name::<Self>(), self.get_string()?);
      //     . "\n preassigned: " . _showsize($$props{width},  $$props{height},  $$props{depth})
      //     . "\n calculated : " . _showsize($$props{cached_width}, $$props{cached_height},
      // $$props{cached_depth})     . "\n w/options " . join(',', map { $_ . "=" .
      // ToString($options{$_}); } sort keys %options)     . "\n =>: " .
      // _showsize($$props{width} || $$props{cached_width}, $$props{height}
      // || $$props{cached_height}, $$props{depth} || $$props{cached_depth})     . "\n   Of " .
      // ToString($self)) if $LaTeXML::DEBUG{size};
      Ok((
        stored_dimension(width)
          .unwrap_or_else(|| stored_dimension(cached_width).unwrap_or_default()),
        stored_dimension(height)
          .unwrap_or_else(|| stored_dimension(cached_height).unwrap_or_default()),
        stored_dimension(depth)
          .unwrap_or_else(|| stored_dimension(cached_depth).unwrap_or_default()),
        stored_dimension(cached_width)
          .unwrap_or_else(|| stored_dimension(width).unwrap_or_default()),
        stored_dimension(cached_height)
          .unwrap_or_else(|| stored_dimension(height).unwrap_or_default()),
        stored_dimension(cached_depth)
          .unwrap_or_else(|| stored_dimension(depth).unwrap_or_default()),
      ))
    })
  }

  /// computes and caches (via named properties) the size of a box-like object,
  /// Perl's `computeSizeStore` (Box.pm:266-297). A box whose size is completely
  /// specified keeps that size, and its contents are not measured (:275-281):
  /// width, height and depth all given, a space's width, or a vertical space's
  /// height or depth. A pgf picture declares its size, and sizing a box that
  /// holds one walked every drawing box of it (pgf-spectraPreviewDataLSE, 56kq).
  /// Perl #2798 (S5, padding slice): the size then takes any requested
  /// `pad{top,bottom,left,right}` (display math
  /// `\abovedisplayskip`/`\belowdisplayskip`, `\overline`/`\underline` 2pt,
  /// items/equations). Not ported: a partly specified size keeping its given
  /// parts over the computed ones, and `isEmpty` — a mechanical port of those
  /// regressed (Rust boxes don't use width/height/depth uniformly as "requested
  /// box size"; `docs/archive/UPSTREAM_SYNC_2767_to_2833_2026-06-26.md`, U2 and
  /// slice S5); tracked with K18 in `docs/SYNC_STATUS.md`.
  fn compute_size_and_cache(
    &mut self,
    mut options: HashMap<Stored>,
  ) -> Result<(Dimension, Dimension, Dimension)> {
    for key in [
      "width",
      "height",
      "depth",
      "vattach",
      "layout",
      "totalheight",
      "padtop",
      "padbottom",
      "padleft",
      "padright",
    ] {
      if let Some(v) = self.get_property(key) {
        options.insert(key, v.into_owned());
      }
    }

    let requested = |key: &str| stored_dimension(options.get(key));
    let flag =
      |key: &str| self.with_properties(|props| matches!(props.get(key), Some(Stored::Bool(true))));
    let (is_space, is_vertical_space) = (flag("isSpace"), flag("isVerticalSpace"));
    let (mut w, mut h, mut d) = match (requested("width"), requested("height"), requested("depth"))
    {
      (Some(w), Some(h), Some(d)) => (w, h, d),
      (Some(w), h, d) if is_space => (w, h.unwrap_or_default(), d.unwrap_or_default()),
      (w, h, d) if (h.is_some() || d.is_some()) && is_vertical_space => (
        w.unwrap_or_default(),
        h.unwrap_or_default(),
        d.unwrap_or_default(),
      ),
      // (a box in a box in a box, however deep: `\the\wd` of one put back into its own register 60,000 times)
      _ => stack_guard::maybe_grow(|| self.compute_size(options.clone()))?,
    };
    // Perl: add requested padding to the computed size.
    fn pad_sp(s: Option<&Stored>) -> i64 {
      match s {
        Some(Stored::Dimension(d)) => d.value_of(),
        Some(Stored::Glue(g)) => g.value_of(),
        Some(Stored::Int(i)) => *i,
        _ => 0,
      }
    }
    let (padl, padr, padt, padb) = (
      pad_sp(options.get("padleft")),
      pad_sp(options.get("padright")),
      pad_sp(options.get("padtop")),
      pad_sp(options.get("padbottom")),
    );
    if padl != 0 || padr != 0 {
      w = Dimension::new(w.value_of() + padl + padr);
    }
    if padt != 0 {
      h = Dimension::new(h.value_of() + padt);
    }
    if padb != 0 {
      d = Dimension::new(d.value_of() + padb);
    }

    // A memo: a box sized while it is being absorbed (an auto-closed `ltx:picture` measuring the `{picture}` whose
    // body closed it, 1111.1991) is sized again when asked (`set_memo_property`).
    if !self.has_property("cached_width") {
      self.set_memo_property("cached_width", w);
    }
    if !self.has_property("cached_height") {
      self.set_memo_property("cached_height", h);
    }
    if !self.has_property("cached_depth") {
      self.set_memo_property("cached_depth", d);
    }
    Ok((w, h, d))
  }

  /// computes and returns the size of a box-like object
  fn compute_size(&self, options: HashMap<Stored>) -> Result<(Dimension, Dimension, Dimension)>;
}

/// The current TeX processing mode
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TexMode {
  /// TeX's math mode
  Math,
  /// TeX's text mode
  Text,
}

#[cfg(test)]
mod release_for_post_tests {
  use super::*;
  use crate::common::{
    arena,
    error::{LogStatus, get_status_code, get_status_message, initialize_report, note_status},
  };

  #[test]
  fn release_core_state_for_post_shrinks_arena_and_preserves_report() {
    initialize_report();
    // Intern a burst of transient conversion strings.
    let before_burst = arena::len();
    for i in 0..2_000 {
      let _ = arena::pin(format!("__transient_perf_test_sym_{i}__"));
    }
    assert!(
      arena::len() >= before_burst + 2_000,
      "transient strings should grow the arena"
    );

    note_status(LogStatus::Undefined, Some("\\myundefmacro"));
    note_status(LogStatus::Undefined, Some("\\myundefmacro"));
    note_status(LogStatus::Missing, Some("missing_pkg.sty"));
    emit_warn("test", "sample", "a warning");
    emit_error("test", "sample", "an error");
    state::assign_value(
      "NOMINAL_FONT_SIZE",
      common::float::Float(10.95),
      Some(state::Scope::Global),
    );
    state::assign_value("MAX_ERRORS", 1000i64, Some(state::Scope::Global));

    let msg_before = get_status_message();
    let code_before = get_status_code();
    let warn_before = get_status(LogStatus::Warning);
    let err_before = get_status(LogStatus::Error);

    release_core_state_for_post();

    assert!(
      arena::len() < before_burst + 100,
      "arena should shrink back near pinned baseline after release (len={}, before_burst={})",
      arena::len(),
      before_burst
    );
    assert_eq!(get_status_code(), code_before);
    assert_eq!(get_status(LogStatus::Warning), warn_before);
    assert_eq!(get_status(LogStatus::Error), err_before);
    assert_eq!(
      get_status_message(),
      msg_before,
      "status message (including undefined/missing tallies) must remain byte-identical"
    );
    assert!(msg_before.contains("\\myundefmacro"));
    assert!(msg_before.contains("missing_pkg.sty"));
    assert_eq!(
      common::font::defsize(),
      10.95,
      "NOMINAL_FONT_SIZE must survive release for MathML <mpadded> sizing"
    );
    assert_eq!(
      state::try_lookup_int("MAX_ERRORS"),
      Some(1000),
      "MAX_ERRORS must survive release for post-processing error cap"
    );
  }
}
