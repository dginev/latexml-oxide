use std::{
  borrow::Cow,
  cell::RefCell,
  collections::VecDeque,
  fmt::{self, Display},
  rc::Rc,
  sync::LazyLock,
};

use regex::Regex;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

// expose Perl-style local assignments from state
pub use crate::common::local_assignments::*;
pub use crate::common::store::Stored; // reexport for convenience
use crate::{
  Digested, DigestedData,
  alignment::Alignment,
  common::{
    BindingDispatcher, LabelMappingHook, LocalBindingFinder, ResolvingBindingDispatcher,
    arena::{self, SymHashMap, SymStr},
    dimension::Dimension,
    error::{emit_warn, *},
    float::Float,
    font::{self, Font},
    glue::Glue,
    model::{self, IndirectModel, Model, compute_indirect_model_aux},
    muglue::MuGlue,
    number::Number,
    numeric_ops::{NumericOps, UNITY},
  },
  definition::{
    Definition, ExpansionBody,
    argument::ArgWrap,
    conditional::{Conditional, ConditionalType},
    constructor::Constructor,
    expandable::{self, Expandable},
    register::{Register, RegisterValue},
  },
  document::{
    resource::Resource,
    tag::{AutoOpen, TagOptions},
  },
  gullet, mouth, pin,
  token::{Catcode, Token},
  tokens::{TeXString, Tokens},
  util::pathname,
};

mod catcodes;
use catcodes::CatcodeTable;

static CODE_TEX_EXT: &str = ".code.tex";

/// regex for *.tex and *.bib
static TEX_OR_BIB_EXT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.(tex|bib)$").unwrap());
/// Used in conversion to scaled points.
///
/// These are the float `sp`-per-unit ratios, kept for *display / scaling*
/// consumers (pgf/graphics/hyperref divide by them). For dimension
/// **construction** use [`convert_unit_ratio`] + `numeric_ops::fixpoint_unit`
/// instead — exact integer arithmetic, bit-faithful to TeX (issue #127). Each
/// value here equals `65536·num/den` of the matching `convert_unit_ratio` entry.
pub static UNITS: LazyLock<HashMap<String, f64>> = LazyLock::new(|| {
  map!(
    "pt" => 65536.0,
    "pc" => 12.0 * 65536.0,
    "in" => 72.27 * 65536.0,
    "bp" => 72.27 * 65536.0 / 72.0,
    "px" => 72.27 * 65536.0 / 72.0,   // Assume px=bp ?
    "cm" => 72.27 * 65536.0 / 2.54,
    "mm" => 72.27 * 65536.0 / 2.54 / 10.0,
    "dd" => 1238.0 * 65536.0 / 1157.0,
    "cc" => 12.0 * 1238.0 * 65536.0 / 1157.0,
    "sp" => 1.0
  )
});

/// installation scope in the state_tables
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
  /// globally visible, does not expire
  Global,
  /// globally visible, but expires at the end of the current group
  Local,
  /// a named scope - visible only when explicitly activated
  Named(SymStr),
  /// in-place: replace the value in the frame it was last bound in, WITHOUT
  /// recording a new undo entry (or globally, at the locked base frame, if it
  /// was never bound). Perl `State.pm:175` `$scope eq 'inplace'` ("Special case
  /// for `\box` & friends"). This is Knuth's "same level" reassignment / what
  /// @xworld21 tentatively called `scope => 'definition'`: the binding keeps its
  /// save-stack level, so a mutation rides exactly as long as the current
  /// binding — persisting past the current group if the binding was made above
  /// it, reverting with the group if it was made locally. Distinct from Global
  /// (which promotes + wipes lower-frame undo) and Local (which pushes an outer
  /// binding down a level). The Value-table fast path is `assign_value_inplace`.
  InPlace,
}

/// the kinds of tables bookkept in the State
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum TableName {
  /// token meaning
  Meaning,
  /// all stateful values
  Value,
  /// catcode bindings
  Catcode,
  /// mathcode bindings
  Mathcode,
  /// sf code bindings
  Sfcode,
  /// lc code bindings
  Lccode,
  /// uc code bindings
  Uccode,
  /// del code bindings
  Delcode,
  /// stash of inactive named values
  Stash,
  /// active stash of named values
  StashActive,
}
impl Display for TableName {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", match self {
      TableName::Meaning => "Meaning",
      TableName::Value => "Value",
      TableName::Catcode => "Catcode",
      TableName::Mathcode => "Mathcode",
      TableName::Sfcode => "Sfcode",
      TableName::Lccode => "Lccode",
      TableName::Uccode => "Uccode",
      TableName::Delcode => "Delcode",
      TableName::Stash => "Stash",
      TableName::StashActive => "StashActive",
    })
  }
}
impl TableName {
  /// provides all TableName variants. useful for iterating over all tables
  pub fn variants() -> &'static [TableName] {
    use self::TableName::*;
    &[
      Meaning,
      Value,
      Catcode,
      Mathcode,
      Sfcode,
      Lccode,
      Uccode,
      Delcode,
      Stash,
      StashActive,
    ]
  }
}

/// High-level catcode profiles
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Catcodes {
  /// the usual mainmatter catcodes (e.g. @ is other)
  Standard,
  /// the usual style catcodes (e.g. @ is letter)
  Style,
  /// left unspecified
  None,
}

/// Ledger for stacked assignments: how many bindings of each key a frame made (Perl's `$$frame{$table}{$key}`).
#[derive(Debug, Clone, Default)]
pub struct AssignmentCount {
  counts: HashMap<SymStr, usize>,
  /// A bit per key ever counted here, never cleared: a clear bit proves the key absent, so a `\global` assignment's
  /// walk over the frames skips the probe (2205.15714, circuitikzmanual).
  seen:   [u64; 4],
}

// (the map's own methods; every insertion sets the key's bit)
impl AssignmentCount {
  #[inline]
  fn bit(key: SymStr) -> (usize, u64) {
    use string_interner::Symbol;
    let index = key.to_usize();
    ((index >> 6) & 3, 1 << (index & 63))
  }
  #[inline]
  fn note(&mut self, key: SymStr) {
    let (word, bit) = Self::bit(key);
    self.seen[word] |= bit;
  }
  /// `false` when `key` was certainly never counted here.
  #[inline]
  pub fn may_hold(&self, key: SymStr) -> bool {
    let (word, bit) = Self::bit(key);
    self.seen[word] & bit != 0
  }
  pub fn get(&self, key: &SymStr) -> Option<&usize> { self.counts.get(key) }
  pub fn contains_key(&self, key: &SymStr) -> bool { self.counts.contains_key(key) }
  pub fn insert(&mut self, key: SymStr, count: usize) -> Option<usize> {
    self.note(key);
    self.counts.insert(key, count)
  }
  pub fn remove(&mut self, key: &SymStr) -> Option<usize> { self.counts.remove(key) }
  pub fn entry(&mut self, key: SymStr) -> std::collections::hash_map::Entry<'_, SymStr, usize> {
    self.note(key);
    self.counts.entry(key)
  }
  pub fn iter(&self) -> std::collections::hash_map::Iter<'_, SymStr, usize> { self.counts.iter() }
  pub fn keys(&self) -> std::collections::hash_map::Keys<'_, SymStr, usize> { self.counts.keys() }
  pub fn is_empty(&self) -> bool { self.counts.is_empty() }
}
/// The `(table_name, key, value)` contents of a stored table of assignments
pub type StashTable = Vec<(TableName, SymStr, Stored)>;
#[derive(Debug, Clone)]
/// For each of several tables (being "value", "meaning", "catcode" or other space of names),
/// each table maintains the bound values, and "undo" defines the stack frames
pub struct UndoFrame {
  /// The frame's identity, unique to it (an assignment journal tells the frames it began with from later ones at the
  /// same depth: `AssignmentJournalGuard::rollback`).
  id:           u64,
  locked:       bool,
  meaning:      AssignmentCount,
  value:        AssignmentCount,
  catcode:      AssignmentCount,
  mathcode:     AssignmentCount,
  sfcode:       AssignmentCount,
  lccode:       AssignmentCount,
  uccode:       AssignmentCount,
  delcode:      AssignmentCount,
  stash:        AssignmentCount,
  stash_active: AssignmentCount,
  /// the standings ([`State::fallback_meanings`]) the names had outside this group, of those it changed: its end puts them
  /// back with the meanings (`State::restand`)
  standings:    rustc_hash::FxHashMap<SymStr, Standing>,
}

/// A meaning's standing in [`State::fallback_meanings`], `None` where it has none.
type Standing = Option<crate::definition::origin::DefinitionOrigin>;

/// The next `UndoFrame::id`.
static NEXT_FRAME_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Default for UndoFrame {
  fn default() -> Self {
    UndoFrame {
      id:           NEXT_FRAME_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
      locked:       false,
      meaning:      AssignmentCount::default(),
      value:        AssignmentCount::default(),
      catcode:      AssignmentCount::default(),
      mathcode:     AssignmentCount::default(),
      sfcode:       AssignmentCount::default(),
      lccode:       AssignmentCount::default(),
      uccode:       AssignmentCount::default(),
      delcode:      AssignmentCount::default(),
      stash:        AssignmentCount::default(),
      stash_active: AssignmentCount::default(),
      standings:    rustc_hash::FxHashMap::default(),
    }
  }
}

impl UndoFrame {
  /// borrow the undo assignment counts for a given table name
  pub fn table(&self, name: TableName) -> &AssignmentCount {
    use self::TableName::*;
    match name {
      Meaning => &self.meaning,
      Value => &self.value,
      Catcode => &self.catcode,
      Mathcode => &self.mathcode,
      Sfcode => &self.sfcode,
      Lccode => &self.lccode,
      Uccode => &self.uccode,
      Delcode => &self.delcode,
      Stash => &self.stash,
      StashActive => &self.stash_active,
    }
  }
  /// mutably borrow the undo assignment counts for a given table name
  pub fn table_mut(&mut self, name: TableName) -> &mut AssignmentCount {
    use self::TableName::*;
    match name {
      Meaning => &mut self.meaning,
      Value => &mut self.value,
      Catcode => &mut self.catcode,
      Mathcode => &mut self.mathcode,
      Sfcode => &mut self.sfcode,
      Lccode => &mut self.lccode,
      Uccode => &mut self.uccode,
      Delcode => &mut self.delcode,
      Stash => &mut self.stash,
      StashActive => &mut self.stash_active,
    }
  }
}

/// The type of values that are storable by the different namespaced "tables" in State.
///
/// There are tables for:
///
///  catcode: keys are char;
///     Also, `math:char` =1 when `char` is active in math.
///  mathcode, sfcode, lccode, uccode, delcode : are similar to catcode but store
///    additional kinds codes per char (see TeX)
///  value: keys are anything (typically a string, though) and value is the value associated with it
///  meaning: The definition assocated with `key`, usually a control-sequence.
///  stash & stash_active: support named scopes
///      (see also activateScope & deactivateScope)
pub type Table = HashMap<SymStr, VecDeque<Stored>>;

/// The bindings of every key assigned since an assignment journal began ([`begin_assignment_journal`]), as they were
/// then: taken at the key's first assignment after, the key's values in its table and its assignment counts in each
/// frame then open (by the frame's id), so that [`AssignmentJournalGuard::rollback`] can put them back. A key's first
/// assignment is the first time anything touches it, so the frames opened since hold none of it.
#[derive(Debug, Default)]
pub struct AssignmentJournal {
  /// The meanings assigned since the log was last read, in order, each with whether globally ([`begin_meaning_log`]);
  /// `None` while no one reads it.
  meaning_log:    Option<Vec<MeaningAssigned>>,
  /// the ids of the frames open when it began, from the bottom of the stack
  frames:         Vec<u64>,
  saved:          rustc_hash::FxHashMap<(TableName, SymStr), JournalEntry>,
  /// each meaning's standing then (`fallback_meanings`), and those its frames put back at their end, by the frame's id: the
  /// meaning a rehearsal `\let`s and rolls back keeps it (an OmniBus `\AND`, which algorithmic's `\newcommand{\AND}` may
  /// replace — siamart220329, 2409.10200; FM S2a.2 r9)
  standings:      rustc_hash::FxHashMap<SymStr, (Standing, Vec<(u64, Standing)>)>,
  /// each box whose `\\wd`, `\\ht` or `\\dp` was set, the property's value then, oldest first: a property of the box itself, which
  /// a register's binding shares ([`journal_box_dimension`])
  box_dimensions: Vec<(Digested, &'static str, Option<Stored>)>,
  /// the watch held when it began ([`watch_state`]), which a rollback puts back
  watch:          u64,
}
/// A key's values in its table (`None`: unbound) and its assignment counts by frame id.
type JournalEntry = (Option<VecDeque<Stored>>, Vec<(u64, usize)>);

/// The state efficiently bookkeeps the bindings in a TeX-like fashion.
///
/// Bindings associate data with keys (eg definitions with macro names)
/// and respect TeX grouping; that is, an assignment is only in effect
/// until the current group (opened by \bgroup) is closed (by \egroup).
pub struct State {
  // Tables
  /// bookkeeps arbitrary Stored values
  value:                       Table,
  /// The definition assocated with a key, usually a control-sequence.
  meaning:                     Table,
  stash:                       Table,
  stash_active:                Table,
  catcode:                     CatcodeTable,
  mathcode:                    Table,
  sfcode:                      Table,
  lccode:                      Table,
  uccode:                      Table,
  delcode:                     Table,
  // Table bookkeeping
  undo:                        VecDeque<UndoFrame>,
  // stateful runtime - data structures
  /// the schema-derived model used for the current document
  prefixes:                    HashMap<SymStr, bool>, // ?
  pub tag_properties:          HashMap<SymStr, TagOptions>,
  /// an optional indirect model for long-distance relationships
  pub indirect_model:          Option<IndirectModel>,
  /// Document-related resources declared during core conversion, pending until XML is finalized
  pub pending_resources:       Vec<Resource>,
  // stateful runtime - simple fields
  // TODO: Maybe group these in a "SessionFlags" struct?
  //       we can then reset that if we reimplement a daemon app
  pub verbosity:               i32,
  pub input_encoding:          Option<String>,
  // strict: bool,
  // include_comments: bool,
  /// Seed only for the group-scoped `SEARCHPATHS` value-table list (read once at
  /// construction to seed it); live lookups go through [`get_search_paths`].
  pub search_paths:            VecDeque<String>,
  /// Seed only for the group-scoped `GRAPHICSPATHS` value-table list (read once at
  /// construction to seed it); live lookups go through [`get_graphics_paths`].
  pub graphics_paths:          VecDeque<String>,
  // include_styles: bool,
  /// flag to disable math parsing
  pub nomathparse:             bool,
  /// Perl `Conditional.pm:61-62`: the `if_count` Value entry, assigned
  /// `'global'` on every `\if…` so the per-conditional id survives group
  /// exit. A value only ever assigned globally collapses to one base-frame
  /// binding, so a plain monotonic field is the same counter without the
  /// per-conditional `assign_internal(Global)` undo-frame walk (measured
  /// 4.4 % of instructions on `\ifnum`-dense pgf input). Runtime-only, so
  /// it never enters a dump. Micro-divergence: `\globaldefs<0` demoted
  /// Perl's assignment to local (ids could repeat after a group); the id is
  /// the `IfFrame`'s diagnostic tag, never a matching key, so it is unaffected.
  pub if_count:                i64,
  /// Perl `Conditional.pm:63` `unshiftValue('if_stack', $ifframe)`: the active conditionals,
  /// innermost last. Perl edits the Value in place (`unshiftValue`/`shiftValue`, never grouped
  /// or undone), so a typed field is the same stack without the per-`\if`/`\else`/`\fi`
  /// value-table lookups. Runtime-only, so it never enters a dump.
  pub if_stack:                Vec<Rc<RefCell<crate::definition::conditional::IfFrame>>>,
  /// Perl `$LaTeXML::IF_LIMIT` (`latexml.sty.ltxml:101`): a plain global,
  /// never a State value. `0` = unlimited.
  pub if_limit:                i64,
  /// Perl `Object.pm:165` / `Box.pm:145`: the `absorb_count` Value, assigned
  /// `'global'` per absorbed box — the same mechanism as [`Self::if_count`]
  /// (a Perl global-only Value becomes a typed State scalar).
  pub absorb_count:            i64,
  /// Perl `$LaTeXML::ABSORB_LIMIT` (`latexml.sty.ltxml:104`), `0` = unlimited.
  pub absorb_limit:            i64,
  /// How many lengths were read that are not TeX's ([`LengthReads`]); compared before and after a box.
  pub length_reads:            LengthReads,
  /// The length registers assigned such a length, each with that value: read at it, they are not TeX's either.
  pub marked_registers:        rustc_hash::FxHashMap<(SymStr, i64), LengthMarks>,
  /// The last assignment that read the flow's own page ([`note_length_assigned`]).
  pub assigned_from_flow:      Option<(SymStr, i64, i64)>,
  /// flag enabling source-locator (`--source-map`) tracking + emission.
  /// Off by default; gates BOTH the per-token start capture and the
  /// per-element `data-sourcepos` stamping so a normal conversion pays
  /// nothing. See `docs/performance/SOURCE_PROVENANCE.md`.
  pub source_map:              bool,
  /// Document-level `sources` table for the source-map feature: ordered
  /// list of source files seen, index = the integer `tag` emitted in
  /// `data-sourcepos` (Source-Map-v3 `sources` style — never an inlined
  /// path). Populated lazily via `source_tag()` only when `source_map` is
  /// on. See `docs/performance/SOURCE_PROVENANCE.md` §0.1.
  pub source_table:            Vec<SymStr>,
  /// Read-log of every *named* source opened through `Mouth::create`
  /// (file paths and cached-content names; literal/anonymous mouths are
  /// not named, so not recorded). Distinct from `source_table`, which
  /// is populated lazily at *document-construction* time and filters to
  /// user sources — this log is complete and available right after a
  /// digest, which the LSP server's warm-cache dependency snapshot
  /// relies on (`lsp_server/overlay.rs::warmup_dep_snapshot`).
  pub opened_sources:          HashSet<SymStr>,
  // TODO: We can make this a Vec<BindingDispatcher> if we want to accumulate more definitions
  /// The installed binding-resolution chain — reports the source path it loaded
  /// from (for a `.rhai` file binding), or `None` for a compiled-in binding.
  pub bindings_dispatch:       Option<ResolvingBindingDispatcher>,
  /// Auxiliary convenience -- extra dispatch
  pub extra_bindings_dispatch: Option<BindingDispatcher>,
  /// The chain's first tier, a user's binding file in the local search paths ([`local_binding_file`]).
  pub local_binding_finder:    Option<LocalBindingFinder>,
  /// All `(name, ext)` pairs for compile-time bindings the dispatchers can
  /// load, stacked one slice per registered dispatcher. Populated at
  /// startup by each binding crate via `add_binding_names`, so both
  /// `latexml_package` and `latexml_contrib` contribute their classes/
  /// styles/defs/pools to the fallback pool. Consumed by:
  /// - `find_file(notex=true)` to resolve compile-time bindings without touching the filesystem.
  /// - `load_class`'s Perl-parity prefix-match fallback (Package.pm L2702-2706) via the
  ///   `get_class_binding_names()` filtered view.
  pub binding_names:           Vec<&'static [(&'static str, &'static str)]>,
  /// The bindings' [`CopySignature`]s a raw class's code is read against before its read: a class whose code matches
  /// one carries that binding's interface and loads the binding first (`binding::content::route_inlined_bindings`).
  /// Registered per crate, as `binding_names`.
  pub copy_signatures:         Vec<&'static [CopySignature]>,
  /// The signature-routed class reads in progress, innermost last ([`SignatureRoutedRead`]).
  pub signature_routed_reads:  Vec<SignatureRoutedFrame>,
  /// Perl: LABEL_MAPPING_HOOK — closure mapping (label, counter, norefnum) -> (refnum, id)
  pub label_mapping_hook:      Option<LabelMappingHook>,
  /// The names whose current meaning a fallback class installed (`DefinitionOrigin::Fallback`, OmniBus), a kernel stub
  /// or a borrow, with that origin, until something else assigns them: a document's `\newcommand` may define them
  /// (`is_fallback_meaning`, `fallback_meaning_origin`). Also the standing of the names LaTeXML's own code makes over the
  /// LaTeX format, as `Plain`, `Pool`, `Binding` or `LatexDump` (`standing_of_our_own`; `addition_layer`).
  pub fallback_meanings: rustc_hash::FxHashMap<SymStr, crate::definition::origin::DefinitionOrigin>,
  /// The names assigned while a provide-only load lives ([`ProvideOnlyGuard`](crate::definition::origin::ProvideOnlyGuard)):
  /// the load's own definitions, which it may define again (`provide_only_declines`).
  pub provide_only_assigned:   rustc_hash::FxHashSet<SymStr>,
  /// The files first marked loaded while a provide-only load lives: loaded partly (their definitions of names defined
  /// before were declined), so the guard unmarks them when it ends and a later request loads them whole
  /// (`end_provide_only`).
  pub provide_only_loaded:     Vec<String>,
  /// The files first marked loaded while a binding borrows a package (`DefinitionOrigin::Borrowed`,
  /// `binding::content::require_package_borrowed`): the borrowed package and what it loads (amsthm's amsgen), which the
  /// borrow unmarks again, as LaTeX never loaded them.
  pub borrowed_loaded:         Vec<String>,
  /// The paper's copies of author files read after their stand-in bindings, by number less one
  /// ([`crate::definition::origin::copy_provides`]; [`note_copy_provides_assignment`]).
  pub copy_provides_copies:    Vec<CopyProvidesRecord>,
  /// The frames of the stand-in copies' provides-mode in force, innermost last
  /// ([`enter_copy_provides_frame`]).
  pub copy_provides_frames:    Vec<CopyProvidesFrame>,
  /// The names assigned while a stand-in binding loaded ([`crate::definition::origin::StandInLoadGuard`]): its own, which
  /// the paper's copy read after it only provides ([`note_copy_provides_assignment`]).
  pub stand_in_meanings:       rustc_hash::FxHashSet<SymStr>,
  /// The names whose meaning a class the stand-in binding loads assigned last
  /// ([`crate::definition::origin::stand_in_base_class`]): its base class's, whose text defaults are not the binding's
  /// (`unowned_text_default`).
  pub stand_in_base_defaults:  rustc_hash::FxHashSet<SymStr>,
  /// The names each stand-in binding loading now has assigned in its own code, innermost last ([`begin_stand_in_load`]).
  pub stand_in_loads:          Vec<Vec<SymStr>>,
  /// The names the stand-in binding loaded last assigned in its own code ([`end_stand_in_load`]).
  pub stand_in_last_load:      Vec<SymStr>,
  /// The names LaTeXML's own code (`Unknown`, `Pool`, `Binding` origins) `\let`, recorded as it makes them
  /// ([`let_i`]): a `\let` copies another name's definition, so the name a binding gave it is no longer on the object
  /// (`owned_by_the_semantic_layer`; aas_support_sty.rs's `\let\subjectheadings\keywords`).
  pub binding_lets:            rustc_hash::FxHashSet<SymStr>,
  /// The names a lock's refusal record was written for ([`note_redefined`], `carry_refusal_records`): a
  /// document's `\let` reads the records only of these.
  pub refused_names:           rustc_hash::FxHashSet<SymStr>,
  /// The frontmatter setters whose calls are observed ([`crate::definition::origin::watch_setter_calls`]).
  pub watched_setters:         rustc_hash::FxHashSet<SymStr>,
  /// Which names [`watch_meanings`] watches; `None` once one has changed, or with no watch.
  meaning_watch:               Option<MeaningWatch>,
  /// The first of [`Self::meaning_watch`]'s names to change.
  watched_meaning_changed:     Option<SymStr>,
  /// Each class loaded, with the names its load frame assigned and the classes loaded inside it: what that class
  /// defines, as its real file does ([`ClassLoadFrame`], `copy_base_class_defines`, `class_layer_definition`).
  pub class_loads:             Vec<ClassLoadRecord>,
  /// The class loads open now, as indices into [`State::class_loads`], innermost last ([`ClassLoadFrame`]).
  pub class_load_frames:       Vec<usize>,
  /// The stand-in copies whose own `\LoadClass` is open now, innermost last, each with the classes the class load
  /// open when it began had loaded: a class loaded inside it is a base class of that copy too ([`ClassLoadFrame`]; the
  /// reviewer's probe nc_chain, `\LoadClass{mybase}` over article), and a copy's first entry holds the classes its
  /// binding's load loaded ([`open_class_load_classes`]).
  pub copy_class_loads:        Vec<(u32, Vec<String>)>,
  /// The open assignment journal, if any ([`begin_assignment_journal`]).
  journal:                     Option<AssignmentJournal>,
  /// The open meaning recorders, innermost last ([`begin_meaning_recorder`]): each the meanings assigned since it
  /// began, with the value each had then.
  meaning_recorders:           Vec<rustc_hash::FxHashMap<SymStr, Option<Stored>>>,
}

/// One class loaded ([`ClassLoadFrame`]): its file name (`article.cls`), the names its load frame assigned a macro (the
/// macro itself, to tell it is still the meaning: compared by [`Rc::ptr_eq`]) or had a definition refused by a lock
/// (`None`), and the classes loaded while its frame was open, innermost included (a binding's `LoadClass!` of its base
/// class: ceurart_cls.rs → OmniBus → article).
#[derive(Debug, Default)]
pub struct ClassLoadRecord {
  pub file:    String,
  pub names:   rustc_hash::FxHashMap<SymStr, Option<Rc<Expandable>>>,
  pub classes: Vec<String>,
}

/// What [`note_copy_provides_assignment`] keeps for one stand-in's copy: the copy's file, its own definitions of names
/// the binding owns (in force only inside its code), and the names and deferring seams logged.
#[derive(Debug, Default)]
pub struct CopyProvidesRecord {
  pub file:          String,
  /// The stand-in binding the copy is read after (`binding::content::read_stand_in_copy`): a package that binding's
  /// load loaded first is the copy's own load (`<file>:loaded_by_stand_in`).
  pub binding:       String,
  pub overlay:       rustc_hash::FxHashMap<SymStr, Stored>,
  pub declined:      rustc_hash::FxHashSet<SymStr>,
  /// The meaning each declined name took back when the copy's frame ended ([`leave_copy_provides_frame`]): the one its
  /// overlay stands beside, while still in force ([`copy_kept_meaning`]).
  pub restored:      rustc_hash::FxHashMap<SymStr, Stored>,
  /// The names the copy's code gave the document: assigned, and not declined ([`copy_own_definition`]).
  pub given:         rustc_hash::FxHashSet<SymStr>,
  pub deferred:      rustc_hash::FxHashSet<SymStr>,
  /// The copy's own `\maketitle`/`\@maketitle` bodies, refused or overlaid as they may be
  /// ([`copy_provides_title_pages`]).
  pub title_page:    Vec<Tokens>,
  /// The copy's own last `\maketitle` body, one of [`Self::title_page`] ([`copy_provides_maketitle`]).
  pub maketitle:     Option<Tokens>,
  /// The bodies of the copy's own `\newcommand`s refused beside LaTeXML's, and of its last `\appendix`
  /// ([`copy_own_body`], [`copy_own_appendix`]).
  pub refused:       rustc_hash::FxHashMap<SymStr, Tokens>,
  /// The classes the copy's own code loaded (`\LoadClass`, and the classes loaded inside it: [`ClassLoadFrame`]): the
  /// real class has the names they define ([`copy_provides_text_default_clashes`]).
  pub loads_classes: Vec<String>,
  /// Whether the copy's `\Provides` line routed its request to the binding (OXIDIZED_DESIGN_DIVERGENCES #731 rule 12):
  /// the declared text names it defines stand (rule 14, [`routed_copy_text_name_yields`]).
  pub routed:        bool,
}

/// One frame of a stand-in copy's provides-mode ([`enter_copy_provides_frame`]): the copy (`0`: a suspension), whether
/// it repeats the frame in force (a hook chunk wrapped twice), and the names whose meanings its code replaced, with
/// the meanings kept aside.
#[derive(Debug, Default)]
pub struct CopyProvidesFrame {
  pub id:        u32,
  pub repeat:    bool,
  pub kept:      Vec<(SymStr, Stored)>,
  pub kept_keys: rustc_hash::FxHashSet<SymStr>,
  /// The other names the copy's code assigned in this frame, which may be `\let` to its own version of a kept name
  /// ([`leave_copy_provides_frame`]).
  pub assigned:  rustc_hash::FxHashSet<SymStr>,
  /// The environment's opener the copy's code defined (`\longtable`, [`declare_copy_environment`]), with the binding's
  /// meaning of it and the file's own meanings the binding declared: where the copy's equals one, the binding's stays.
  pub opener:    Option<(SymStr, Stored, Vec<Stored>)>,
}
impl Default for State {
  fn default() -> Self { State::with_table_capacity(8_192, 131_072, 512) }
}

impl State {
  /// An empty State whose `value`, `meaning` and character-keyed tables are pre-sized as given ([`Default`]'s sizes
  /// absorb the dump load; [`shrink_thread_state`] gives zero).
  fn with_table_capacity(value: usize, meaning: usize, chars: usize) -> Self {
    let top_frame = UndoFrame {
      locked: true,
      ..UndoFrame::default()
    };
    // Room for the top frame alone: a shrunk State (`shrink_thread_state`) holds no more; a converting one grows.
    let mut undo_vdq = VecDeque::with_capacity(1);
    undo_vdq.push_front(top_frame);

    State {
      // Tables — pre-size the two largest to absorb dump load. The
      // `meaning` table receives 109,863 entries from latex.dump
      // alone, so without pre-sizing it doubles 5+ times during
      // dump load (each rehash is O(N)). `value` receives several
      // thousand register/state-key entries through the lifecycle.
      // Effective capacity (FxHashMap, 0.875 load factor): 131072 → ~115k.
      value:                   HashMap::with_capacity_and_hasher(value, Default::default()),
      meaning:                 HashMap::with_capacity_and_hasher(meaning, Default::default()),
      stash:                   HashMap::default(),
      stash_active:            HashMap::default(),
      // Char-keyed tables: ASCII alphabet + a smattering of high-codepoint
      // entries get installed (textcomp + ts1enc.dfu populate ~200-300
      // entries each). Pre-size to 512 to skip the 8→16→…→256→512
      // doubling chain on startup.
      catcode:                 Table::with_capacity_and_hasher(chars, Default::default()).into(),
      mathcode:                HashMap::with_capacity_and_hasher(chars, Default::default()),
      sfcode:                  HashMap::with_capacity_and_hasher(chars, Default::default()),
      lccode:                  HashMap::with_capacity_and_hasher(chars, Default::default()),
      uccode:                  HashMap::with_capacity_and_hasher(chars, Default::default()),
      delcode:                 HashMap::with_capacity_and_hasher(chars, Default::default()),
      // Table bookkeeping
      undo:                    undo_vdq,
      // stateful runtime - data structures
      prefixes:                HashMap::default(),
      tag_properties:          HashMap::default(),
      indirect_model:          None,
      pending_resources:       Vec::new(),
      // stateful runtime - simple fields
      verbosity:               0,
      input_encoding:          None,
      // strict: false,
      // include_comments: true,
      search_paths:            VecDeque::new(),
      graphics_paths:          VecDeque::new(),
      // include_styles: false,
      nomathparse:             false,
      if_count:                0,
      if_stack:                Vec::new(),
      if_limit:                0,
      absorb_count:            0,
      absorb_limit:            0,
      length_reads:            LengthReads::default(),
      marked_registers:        rustc_hash::FxHashMap::default(),
      assigned_from_flow:      None,
      source_map:              false,
      source_table:            Vec::new(),
      opened_sources:          HashSet::default(),
      bindings_dispatch:       None,
      extra_bindings_dispatch: None,
      local_binding_finder:    None,
      binding_names:           Vec::new(),
      copy_signatures:         Vec::new(),
      signature_routed_reads:  Vec::new(),
      label_mapping_hook:      None,
      fallback_meanings:       rustc_hash::FxHashMap::default(),
      provide_only_assigned:   rustc_hash::FxHashSet::default(),
      provide_only_loaded:     Vec::new(),
      borrowed_loaded:         Vec::new(),
      copy_provides_copies:    Vec::new(),
      copy_provides_frames:    Vec::new(),
      stand_in_meanings:       rustc_hash::FxHashSet::default(),
      stand_in_base_defaults:  rustc_hash::FxHashSet::default(),
      stand_in_loads:          Vec::new(),
      stand_in_last_load:      Vec::new(),
      binding_lets:            rustc_hash::FxHashSet::default(),
      refused_names:           rustc_hash::FxHashSet::default(),
      watched_setters:         rustc_hash::FxHashSet::default(),
      meaning_watch:           None,
      watched_meaning_changed: None,
      class_loads:             Vec::new(),
      class_load_frames:       Vec::new(),
      copy_class_loads:        Vec::new(),
      journal:                 None,
      meaning_recorders:       Vec::new(),
    }
  }
}

thread_root! {
fn std_state_root() -> RefCell<State> = RefCell::new(State::new(StateOptions {
  catcodes: Some(Catcodes::Standard),
  ..StateOptions::default()
}));
}
thread_root! {
fn sty_state_root() -> RefCell<State> = RefCell::new(State::new(StateOptions {
  catcodes: Some(Catcodes::Style),
  ..StateOptions::default()
}));
}
thread_root! {
fn state_root() -> RefCell<State> = RefCell::new(State::new(StateOptions {
  catcodes: Some(Catcodes::Standard),
  ..StateOptions::default()
}));
}

/// Eagerly initialize this thread's `STD_STATE`/`STY_STATE` catcode-regime
/// templates. They are accessed mid-conversion on catcode switches
/// (`\makeatletter`, verbatim, …); each one's initializer runs
/// `State::new`, which interns via the arena. Forcing them at conversion
/// entry — AFTER [`arena::force_init`](crate::common::arena::force_init) —
/// keeps them from initializing re-entrantly mid-expansion, the macOS
/// thread-local hazard behind issue #217. (The active `STATE` is
/// already forced by `set_state` in `Core::new`.) No behavioral change on
/// Linux.
pub(crate) fn force_init() {
  std_state_root();
  sty_state_root();
}

macro_rules! state {
  () => {
    state_root().borrow()
  };
}
macro_rules! state_mut {
  () => {
    state_root().borrow_mut()
  };
}
macro_rules! sty_state_mut {
  () => {
    sty_state_root().borrow_mut()
  };
}
macro_rules! std_state_mut {
  () => {
    std_state_root().borrow_mut()
  };
}

/// state fields allowed for customization during construction
#[derive(Default)]
pub struct StateOptions {
  pub model:            Option<Model>,
  pub verbosity:        Option<i32>,
  pub strict:           Option<bool>,
  pub include_comments: Option<bool>,
  pub include_styles:   Option<bool>,
  pub nomathparse:      Option<bool>,
  pub source_map:       Option<bool>,
  pub documentid:       Option<String>,
  pub search_paths:     Option<Vec<String>>,
  pub graphics_paths:   Option<Vec<String>>,
  pub catcodes:         Option<Catcodes>,
  pub input_encoding:   Option<String>,
}

// Public interface: package-access methods, for an implied thread-local singleton STATE

// Private interface: struct-access methods, for a concrete piece of State data

impl State {
  pub fn new(options: StateOptions) -> Self {
    use crate::token::Catcode::*;

    // Setup default catcodes.
    let catcode_profile = match options.catcodes {
      None => Catcodes::Standard,
      Some(cp) => cp,
    };

    let mut catcodes: HashMap<char, Catcode> = HashMap::default();
    match catcode_profile {
      Catcodes::Standard | Catcodes::Style => {
        catcodes.insert('\\', ESCAPE);
        catcodes.insert('{', BEGIN);
        catcodes.insert('}', END);
        catcodes.insert('$', MATH);
        catcodes.insert('&', ALIGN);
        catcodes.insert('\r', EOL);
        catcodes.insert('#', PARAM);
        catcodes.insert('^', SUPER);
        catcodes.insert('_', SUB);
        catcodes.insert(' ', SPACE);
        catcodes.insert('\t', SPACE);
        catcodes.insert('%', COMMENT);
        catcodes.insert('~', ACTIVE);
        // NUL (`\^^@`, U+0000): Perl LaTeXML's default is catcode 12 (OTHER),
        // NOT the TeXbook's 9 (IGNORE). We follow Perl (ground truth) so that
        // `\^^@`/`` `^^@ `` reads code 0 (TeXbook 9 would *drop* the NUL token,
        // making `` `^^@ `` skip to the next token — `\relax` etc. — and return
        // a bogus code; xint's `\romannumeral`&&@` expansion idiom needs 0).
        // Real-world bbl files (e.g. astro-ph0004127's spie4012-01a.bbl) carry
        // stray NULs from BibTeX `\"u`-mangling; as OTHER they become harmless
        // literal chars (stripped at XML serialization), matching Perl —
        // crucially NOT ESCAPE, so no bogus `\uninger`-style CS forms. An
        // explicit `\catcode`^^Q=9` (user/package) is still honored; only the
        // *default* changes.
        catcodes.insert('\0', OTHER);
        catcodes.insert('\u{000c}', ACTIVE);
        for c in "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ".chars() {
          catcodes.insert(c, LETTER);
        }
      },
      Catcodes::None => {},
    }
    if catcode_profile == Catcodes::Style {
      catcodes.insert('@', LETTER);
    }

    let mut value_table = HashMap::default();
    let mut specials_vdq = VecDeque::new();
    specials_vdq.push_front(Stored::Chars(Box::new([
      '^', '_', '~', '&', '$', '#', '\'',
    ])));
    value_table.insert(arena::pin_static("SPECIALS"), specials_vdq);

    let mut catcodes_typed: Table = HashMap::default();
    for (k, v) in catcodes {
      let mut vdq = VecDeque::new();
      vdq.push_front(Stored::Catcode(v));
      catcodes_typed.insert(arena::pin_char(k), vdq);
    }

    // Basic defaults
    if let Some(model) = options.model {
      model::set_model(model);
    };
    let verbosity = options.verbosity.unwrap_or(0);
    // let strict = options.strict.unwrap_or(false);
    // INCLUDE_COMMENTS: Perl defaults to true (Core.pm L143).
    // T_COMMENT tokens are now properly converted to XML comment nodes
    // via Document::insert_comment using raw libxml2 FFI.
    // Note: Only set when explicitly specified, because STY_STATE/STD_STATE
    // use default options and state rotation (swap) would overwrite the
    // main state's INCLUDE_COMMENTS value.
    let include_comments = options.include_comments;
    // let include_styles = options.include_styles.unwrap_or(false);
    let nomathparse = options.nomathparse.unwrap_or(false);
    let source_map = options.source_map.unwrap_or(false);

    // Perl Core.pm L50-52: `SEARCHPATHS => [map { pathname_absolute(...) } '.',
    // @searchpaths]` — the current working directory is ALWAYS searched, and
    // FIRST (it takes precedence over the `--path` dirs). A `--path` entry
    // ending in `//` is the kpsewhich recursive-search marker; preserve it
    // across canonicalization (strip it, canonicalize the base, re-append) so
    // `candidate_pathnames` can expand the marker to the whole subtree.
    // `.` is the working directory by its physical name, as `SOURCEDIRECTORY` is (`pathname::canonicalize`): Unix's
    // `getcwd` already is, while Windows' may be an 8.3 alias (`C:\Users\RUNNER~1\…`, GitHub's runners) of the long
    // name, under which one file was found twice — an image listed again as `../../RUNNER~1/…`. The `--path`
    // directories stay as written: resolving their symlinks would change what Linux prints.
    let cwd = pathname::canonicalize(".")
      .map(|cwd| cwd.to_string_lossy().into_owned())
      .unwrap_or_else(|_| String::from("."));
    // A confined conversion never searches the working directory unless it is one of its roots.
    let cwd = pathname::cwd_allowed().then_some(cwd);
    let search_paths: VecDeque<String> = cwd
      .into_iter()
      .chain(options.search_paths.into_iter().flatten())
      .map(|p| match p.strip_suffix("//") {
        Some(base) => format!("{}//", pathname::absolute(&pathname::canonical(base))),
        None => pathname::absolute(&pathname::canonical(&p)),
      })
      .collect();
    let graphics_paths = match options.graphics_paths {
      None => VecDeque::new(),
      Some(paths) => paths
        .iter()
        .map(|p| pathname::absolute(&pathname::canonical(p)))
        .collect(),
    };

    let mut state = State {
      value: value_table,
      catcode: catcodes_typed.into(),
      verbosity,
      // strict,
      // include_comments,
      search_paths,
      graphics_paths,
      // include_styles,
      input_encoding: options.input_encoding,
      nomathparse,
      source_map,
      ..State::default()
    };
    // INITEX-equivalent defaults — mirror Perl `State.pm:128-137`.
    // Sets letter/digit mathcodes (class 7, family 1 for letters / 0 for digits),
    // upper/lowercase mappings, and sfcode=999 for uppercase letters. Without
    // these, dump-load path leaves letter mathcodes unset (plain.dump.txt only
    // captures the 57 plain.tex OVERRIDES), so `\cal abc` math falls through
    // the text path and loses meaning/role attributes. NODUMP path used to set
    // these via plain_base.rs L17-41 only — not Perl-faithful since INITEX
    // owns these (TeXbook ch.17 p309). Setting them here makes both paths
    // consistent and matches Perl's State::new behaviour.
    for c in b'0'..=b'9' {
      state.assign_internal(
        TableName::Mathcode,
        arena::pin_char(c as char),
        Stored::Charcode(0x7000 + u32::from(c)),
        None,
      );
    }
    for c in b'a'..=b'z' {
      let big = c - 32;
      state.assign_internal(
        TableName::Mathcode,
        arena::pin_char(c as char),
        Stored::Charcode(0x7100 + u32::from(c)),
        None,
      );
      state.assign_internal(
        TableName::Mathcode,
        arena::pin_char(big as char),
        Stored::Charcode(0x7100 + u32::from(big)),
        None,
      );
      state.assign_internal(
        TableName::Uccode,
        arena::pin_char(c as char),
        Stored::Charcode(u32::from(big)),
        None,
      );
      state.assign_internal(
        TableName::Lccode,
        arena::pin_char(big as char),
        Stored::Charcode(u32::from(c)),
        None,
      );
      state.assign_internal(
        TableName::Sfcode,
        arena::pin_char(big as char),
        Stored::Charcode(999),
        None,
      );
    }
    // TODO: should these be *fields* in state or really as in Perl - globally assigned values?
    state.assign_value(
      "DOCUMENTID",
      options.documentid.unwrap_or_default(),
      Some(Scope::Global),
    );
    // Perl Core.pm L143: assignValue(INCLUDE_COMMENTS => ..., 'global')
    // Only set when explicitly specified (not for STY_STATE/STD_STATE defaults)
    if let Some(ic) = include_comments {
      state.assign_value("INCLUDE_COMMENTS", ic, Some(Scope::Global));
    }
    // Perl Core.pm L47: INCLUDE_PATH_PIS (default true) — emit searchpath PIs
    state.assign_value("INCLUDE_PATH_PIS", true, Some(Scope::Global));
    // Perl Core.pm L43: STRICT (default false)
    if let Some(strict) = options.strict {
      state.assign_value("STRICT", strict, Some(Scope::Global));
    }
    // Perl Core.pm L55-57: `--includestyles` fans out to BOTH INCLUDE_STYLES
    // and INCLUDE_CLASSES (both default 0), so it raw-loads .sty packages AND
    // .cls classes from the search path. Faithful to Perl — its own
    // `# … accept both classes and styles?` hedge notwithstanding, the code
    // sets both, and INCLUDE_CLASSES is what unlocks raw .cls in LoadClass. Assigned unset too (`|| 0`), before any
    // load: a format build's raw load then puts back what it found, and its dump holds neither key.
    let include_styles = options.include_styles.unwrap_or(false);
    state.assign_value("INCLUDE_STYLES", include_styles, Some(Scope::Global));
    state.assign_value("INCLUDE_CLASSES", include_styles, Some(Scope::Global));
    // Perl Core.pm L62: NOMATHPARSE
    state.assign_value("NOMATHPARSE", nomathparse, Some(Scope::Global));
    // Perl Core.pm L61: PERL_INPUT_ENCODING (default utf-8)
    let enc = state.input_encoding.as_deref().unwrap_or("utf-8");
    state.assign_value(
      "PERL_INPUT_ENCODING",
      Stored::String(arena::pin(enc)),
      Some(Scope::Global),
    );

    // Perl Core.pm L53: $state->assignValue(GRAPHICSPATHS => [map {…} @{$opts{graphicspaths}}])
    // Mirror with a VecDequeStored of String entries; subsequent push/unshift
    // operations in `\graphicspath`, `\svgpath`, and Core.pm-equivalent source
    // directory prepends will append/prepend to this same list.
    if !state.graphics_paths.is_empty() {
      let vdq: VecDeque<Stored> = state
        .graphics_paths
        .iter()
        .map(|p| Stored::String(arena::pin(p)))
        .collect();
      state.assign_internal(
        TableName::Value,
        arena::pin("GRAPHICSPATHS"),
        Stored::VecDequeStored(vdq),
        Some(Scope::Global),
      );
    }

    // SEARCHPATHS mirrors GRAPHICSPATHS: a group-scoped value list (Perl
    // `AssignValue(SEARCHPATHS…)`, local-by-default) rather than a plain field,
    // so an `\import`/`\subimport` group reverts its change at `}` while a
    // package's global add persists (#561). Seeded Global from the `search_paths`
    // field (`.` + the `--path` dirs); `get_search_paths` reads the value table.
    {
      let vdq: VecDeque<Stored> = state
        .search_paths
        .iter()
        .map(|p| Stored::String(arena::pin(p)))
        .collect();
      state.assign_internal(
        TableName::Value,
        arena::pin("SEARCHPATHS"),
        Stored::VecDequeStored(vdq),
        Some(Scope::Global),
      );
    }

    state
  }

  /// borrow/get the named table
  pub fn table(&self, name: TableName) -> &Table {
    use self::TableName::*;
    match name {
      Meaning => &self.meaning,
      Value => &self.value,
      Catcode => self.catcode.table(),
      Mathcode => &self.mathcode,
      Sfcode => &self.sfcode,
      Lccode => &self.lccode,
      Uccode => &self.uccode,
      Delcode => &self.delcode,
      Stash => &self.stash,
      StashActive => &self.stash_active,
    }
  }
  /// mutably borrow/get the named table
  pub fn table_mut(&mut self, name: TableName) -> &mut Table {
    use self::TableName::*;
    match name {
      Meaning => &mut self.meaning,
      Value => &mut self.value,
      Catcode => self.catcode.table_mut(),
      Mathcode => &mut self.mathcode,
      Sfcode => &mut self.sfcode,
      Lccode => &mut self.lccode,
      Uccode => &mut self.uccode,
      Delcode => &mut self.delcode,
      Stash => &mut self.stash,
      StashActive => &mut self.stash_active,
    }
  }

  /// Perl DumpFile equivalent: Take a snapshot of the current state.
  /// Returns a HashMap mapping (table_name, key) → Stored value.
  /// Only captures the front (current) value of each key.
  /// Used before processing latex.ltx to diff what changed.
  pub fn snapshot(&self) -> rustc_hash::FxHashMap<(TableName, SymStr), Stored> {
    let tables = [
      TableName::Value,
      TableName::Meaning,
      TableName::Catcode,
      TableName::Mathcode,
      TableName::Sfcode,
      TableName::Lccode,
      TableName::Uccode,
      TableName::Delcode,
    ];
    let mut snap = rustc_hash::FxHashMap::default();
    for &tname in &tables {
      let table = self.table(tname);
      for (key, values) in table {
        if let Some(front) = values.front() {
          let value = match front {
            // A font's parameter array is written in place: the snapshot
            // keeps a copy of its own, or no later change would show.
            Stored::FontDimens(params) => {
              Stored::FontDimens(Rc::new(RefCell::new(params.borrow().clone())))
            },
            value => value.clone(),
          };
          snap.insert((tname, *key), value);
        }
      }
    }
    snap
  }

  /// Perl DumpFile equivalent: Compute the diff between current state and a snapshot.
  /// Returns only entries that CHANGED since the snapshot was taken.
  /// Skips entries that contain closures (Primitive, Constructor, Conditional)
  /// since those can't be serialized — they come from Rust engine code.
  pub fn diff_from_snapshot(
    &self,
    snap: &rustc_hash::FxHashMap<(TableName, SymStr), Stored>,
  ) -> Vec<(TableName, SymStr, Stored)> {
    let tables = [
      TableName::Value,
      TableName::Meaning,
      TableName::Catcode,
      TableName::Mathcode,
      TableName::Sfcode,
      TableName::Lccode,
      TableName::Uccode,
      TableName::Delcode,
    ];
    let mut diff = Vec::new();
    for &tname in &tables {
      let table = self.table(tname);
      for (key, values) in table {
        if let Some(current) = values.front() {
          let key_pair = (tname, *key);
          let changed = match snap.get(&key_pair) {
            None => true, // new entry
            Some(prev) => {
              // Perl diffs the SERIALIZED dump form against the bootstrap
              // snapshot (TeX_Job.pool.ltxml:126-200: a key whose `Dump`
              // string equals the `<fmt>_bootstrap` baseline is omitted), so
              // a raw redefinition to an identical body — latex.ltx:18386
              // `\gdef\@currnamestack{}` over the bootstrap's empty macro —
              // is NOT dumped. A `Debug` comparison also sees definition
              // metadata (the `:redefined@nargs` lock records of batch 56z)
              // and reported such entries as changed; the dumped empty
              // `\@currnamestack` then clobbered the live file stack of the
              // preload being read (a4wide 3 → 35 errors, cortex 2026-09-17).
              match (
                crate::dump_writer::serialize_stored(current),
                crate::dump_writer::serialize_stored(prev),
              ) {
                (Some(a), Some(b)) => a != b,
                _ => format!("{:?}", current) != format!("{:?}", prev),
              }
            },
          };
          if changed && is_serializable(current) {
            diff.push((tname, *key, current.clone()));
          }
        }
      }
    }
    diff
  }

  // needed for assign_internal, so keeping it as a object method
  /// gets the current value of a named prefix
  pub fn get_prefix(&self, prefix: &str) -> bool { self.get_prefix_sym(arena::pin(prefix)) }

  /// `get_prefix` variant with a pre-pinned SymStr (see `crate::pin!`) —
  /// `assign_internal` probes the `global` prefix on every unscoped
  /// assignment, so the per-call `arena::pin` there was pure overhead.
  pub fn get_prefix_sym(&self, prefix: SymStr) -> bool {
    match self.prefixes.get(&prefix) {
      Some(b) => *b,
      _ => false,
    }
  }

  /// Record `key`'s bindings in the open assignment journal before its first assignment since the journal began, and
  /// end the watch held ([`watch_state`]).
  #[inline]
  fn journal_touch(&mut self, table_name: TableName, key: SymStr) {
    if table_name == TableName::Meaning && !self.meaning_recorders.is_empty() {
      self.record_meaning(key);
    }
    if WRITES_WATCHED.get() {
      self.journal_save(table_name, key);
    }
  }

  /// [`Self::journal_touch`], for an assignment whose scope is known: `global`, whether it is global, goes to the meaning
  /// log ([`begin_meaning_log`]), when a field's token is being invoked. The log lives on the journal, a rehearsal's, so an
  /// assignment outside one pays nothing for it: the test sits past the guard's.
  #[inline]
  fn journal_touch_assignment(&mut self, table_name: TableName, key: SymStr, global: bool) {
    if table_name == TableName::Meaning && !self.meaning_recorders.is_empty() {
      self.record_meaning(key);
    }
    if WRITES_WATCHED.get() {
      if table_name == TableName::Meaning
        && JOURNAL_GUARD_LIVE.get()
        && let Some(log) = self
          .journal
          .as_mut()
          .and_then(|journal| journal.meaning_log.as_mut())
        && let Some(by) = get_current_token().filter(|t| t.prov != 0)
      {
        log.push(MeaningAssigned { key, global, by });
      }
      self.journal_save(table_name, key);
    }
  }

  /// Save `key`'s bindings in the live journal, unless they are already, and end the watch held ([`watch_state`]): out
  /// of line, a journal being open only for a rehearsal or a replay, a watch held only for a title-page reading.
  #[cold]
  #[inline(never)]
  fn journal_save(&mut self, table_name: TableName, key: SymStr) {
    note_state_change(table_name, key);
    // (a journal whose guard is gone is stale: nothing records into it until the next begin discards it)
    if !JOURNAL_GUARD_LIVE.get() {
      return;
    }
    let Some(journal) = self.journal.as_ref() else {
      return;
    };
    if journal.saved.contains_key(&(table_name, key)) {
      return;
    }
    let mut values = self.table(table_name).get(&key).cloned();
    // (a font's parameter array is written in place, `set_font_parameter`: saved as a copy of its own)
    if let Some(values) = values.as_mut().filter(|_| table_name == TableName::Value) {
      for value in values {
        if let Stored::FontDimens(params) = value {
          let copy = params.borrow().clone();
          *value = Stored::FontDimens(Rc::new(RefCell::new(copy)));
        }
      }
    }
    let counts: Vec<(u64, usize)> = self
      .undo
      .iter()
      .filter(|frame| journal.frames.contains(&frame.id))
      .filter_map(|frame| frame.table(table_name).get(&key).map(|n| (frame.id, *n)))
      .collect();
    let standings = (table_name == TableName::Meaning).then(|| {
      let outside = self
        .undo
        .iter()
        .filter_map(|frame| Some((frame.id, *frame.standings.get(&key)?)));
      (
        self.fallback_meanings.get(&key).copied(),
        outside.collect::<Vec<_>>(),
      )
    });
    if let Some(journal) = self.journal.as_mut() {
      journal.saved.insert((table_name, key), (values, counts));
      if let Some(standings) = standings {
        journal.standings.insert(key, standings);
      }
    }
  }

  /// Record `key`'s meaning in each open meaning recorder before its first assignment since that recorder began
  /// ([`begin_meaning_recorder`]).
  #[cold]
  fn record_meaning(&mut self, key: SymStr) {
    let then = self
      .meaning
      .get(&key)
      .and_then(|values| values.front().cloned());
    for recorder in &mut self.meaning_recorders {
      recorder.entry(key).or_insert_with(|| then.clone());
    }
  }

  /// The `Scope::Local` binding itself: record one undo entry in the top
  /// frame (unless the key is already bound there — then replace) and push the
  /// value. Reached by every local assignment, and DIRECTLY by the save-frame
  /// bookkeeping ([`assign_frame_value_sym`]): tex.web §1214 lets
  /// `\globaldefs` (and the `\global` prefix, §1211) globalize an
  /// ASSIGNMENT made by `prefixed_command`, never the save stack (§274
  /// `new_save_level` / §282 `unsave`), so a group's own records must stay
  /// local whatever `\globaldefs` says. Perl (State.pm:144-151) routes its
  /// frame bookkeeping through the same override, and under `\globaldefs=1`
  /// (msc.sty:2616 `\msc@global@set`, tikzexternalshared, latex.ltx's
  /// `\math@fonts` block) a closed `{` group kept reporting itself as the
  /// current frame — the D12 "close non-boxing group" cascades.
  pub(crate) fn assign_local_unconditional(
    &mut self,
    table_name: TableName,
    key: SymStr,
    value: Stored,
  ) {
    self.journal_touch(table_name, key);
    // Again, split the logic as 1) bookkeeping in undo, then 2) operations in state_tables
    let mut is_replace = false;
    // 1. Undo mutable logic
    if let Some(current_frame) = self.undo.front_mut() {
      let current_frame_table = current_frame.table_mut(table_name);

      is_replace = current_frame_table.get(&key).unwrap_or(&0) > &0;
      if is_replace { // If the value was previously assigned in this frame
        // we do this in 2.1, then proceed to 2.2
      } else {
        // Otherwise, push new value & set 1 to be undone
        current_frame_table.insert(key, 1);
        //  And push new binding in 2.2
      }
    }
    // 2. state_table mutable logic
    let state_table = self.table_mut(table_name);
    let defs = state_table.entry(key).or_default();
    if is_replace {
      // 2.1. Replace the value, i.e. remove existing one
      defs.pop_front();
    }
    // 2.2 Add new value
    defs.push_front(value);
  }

  /// [`watch_meanings`]' look at an assignment of `key`'s meaning. A scope move or a copy onto itself is no change
  /// (`hoist_top_frame_delta`, under the lazy LaTeX.pool load); nor is a first definition: the name undefined, or, for a
  /// name [`WatchedName::RelaxIsUnset`], the `\relax` a `\csname` made it (`\exp_args:NNc`).
  #[inline]
  fn watch_meaning(&mut self, watched: fn(&str) -> WatchedName, key: SymStr, value: &Stored) {
    let kind = arena::with(key, watched);
    if kind != WatchedName::No
      && let Some(standing) = self.meaning.get(&key).and_then(|stack| stack.front())
      && !same_meaning(standing, value)
      && !(kind == WatchedName::RelaxIsUnset
        && self
          .meaning
          .get(&pin!("\\relax"))
          .and_then(|stack| stack.front())
          .is_some_and(|relax| same_meaning(standing, relax)))
    {
      self.meaning_watch = None;
      self.watched_meaning_changed = Some(key);
    }
  }

  /// The standing of a meaning LaTeXML's own code gives `key` ([`State::fallback_meanings`]): `Plain`, a plain TeX name the
  /// LaTeX format has not taken; `Pool` or `Binding`, one the kernel or a class's binding made where TeX has none, or over
  /// such a one; `LatexDump`, the kernel's own version of a name of the format (`\d`, made again by the plain pool), or
  /// its `\begin{X}` for an environment of the format.
  fn standing_of_our_own(
    &self,
    origin: crate::definition::origin::DefinitionOrigin,
    key: SymStr,
  ) -> Option<crate::definition::origin::DefinitionOrigin> {
    use crate::definition::origin::{DefinitionOrigin, over_format};
    let stands = match origin {
      DefinitionOrigin::Plain => true,
      DefinitionOrigin::Pool => over_format() || !self.class_load_frames.is_empty(),
      DefinitionOrigin::Binding => !self.class_load_frames.is_empty(),
      _ => false,
    };
    if !stands {
      return None;
    }
    // (a later release's name is the package's, no addition of ours)
    let standing = self.fallback_meanings.get(&key).copied();
    let standing = standing.filter(|standing| *standing != DefinitionOrigin::LaterName);
    if matches!(
      standing,
      Some(DefinitionOrigin::Plain | DefinitionOrigin::LatexDump)
    ) {
      return standing;
    }
    match self.meaning.get(&key).and_then(|stack| stack.front()) {
      Some(prior) if definition_origin(prior) == Some(DefinitionOrigin::LatexDump) => {
        Some(DefinitionOrigin::LatexDump)
      },
      None | Some(Stored::None) if self.names_format_environment(key) => {
        Some(DefinitionOrigin::LatexDump)
      },
      None | Some(Stored::None) => Some(origin),
      _ => (standing.is_some() || origin == DefinitionOrigin::Plain).then_some(origin),
    }
  }

  /// Is `key` our own name for an environment of the format, `\begin{X}` or `\end{X}` where the format has `\X`? TeX has
  /// that environment, so the name is no addition of ours.
  fn names_format_environment(&self, key: SymStr) -> bool {
    // (`environment_names` gives `\X` first for these two)
    let bare = arena::with(key, |name| {
      name
        .ends_with('}')
        .then(|| environment_names(name).into_iter().next())
    });
    bare
      .flatten()
      .is_some_and(|bare| self.is_format_meaning(arena::pin(bare)))
  }

  /// Is the meaning of `key` the LaTeX format's, or LaTeXML's kernel's version of it?
  fn is_format_meaning(&self, key: SymStr) -> bool {
    use crate::definition::origin::DefinitionOrigin;
    self.fallback_meanings.get(&key) == Some(&DefinitionOrigin::LatexDump)
      || self
        .meaning
        .get(&key)
        .and_then(|stack| stack.front())
        .is_some_and(|meaning| definition_origin(meaning) == Some(DefinitionOrigin::LatexDump))
  }

  /// Set `key`'s standing; the one it had.
  fn set_standing(&mut self, key: SymStr, standing: Standing) -> Standing {
    match standing {
      Some(origin) => self.fallback_meanings.insert(key, origin),
      None if self.fallback_meanings.is_empty() => None,
      None => self.fallback_meanings.remove(&key),
    }
  }

  /// Give the meaning of `key`, assigned now, its standing; a group the assignment ends with keeps the one it hides.
  fn restand(&mut self, key: SymStr, standing: Standing, global: bool) {
    let mut outside = self.set_standing(key, standing);
    // (the bottom frame does not end)
    let groups = self.undo.len().saturating_sub(1);
    for frame in self.undo.iter_mut().take(groups) {
      if !global || frame.locked {
        if outside != standing {
          frame.standings.entry(key).or_insert(outside);
        }
        break;
      }
      if !frame.standings.is_empty() {
        outside = frame.standings.remove(&key).unwrap_or(outside);
      }
    }
  }

  /// Change the standing of `key`'s present meaning, which stays: the group that holds the meaning puts back the standing
  /// outside it at its end, whichever group is open now.
  fn stand_with_meaning(&mut self, key: SymStr, standing: Standing) {
    let outside = self.set_standing(key, standing);
    let groups = self.undo.len().saturating_sub(1);
    let holder = self
      .undo
      .iter_mut()
      .take(groups)
      .find(|frame| frame.meaning.contains_key(&key));
    if let Some(frame) = holder {
      frame.standings.entry(key).or_insert(outside);
    }
  }

  pub(crate) fn assign_internal(
    &mut self,
    table_name: TableName,
    key: SymStr,
    value: Stored,
    mut scope_opt: Option<Scope>,
  ) {
    let mut standing = None;
    if table_name == TableName::Meaning {
      self.journal_touch(table_name, key);
      let origin = crate::definition::origin::current_origin();
      // (not LaTeXML's own code, which every conversion's preload runs and which assigns no such name)
      if let Some(watched) = self.meaning_watch
        && matches!(
          origin,
          crate::definition::origin::DefinitionOrigin::File
            | crate::definition::origin::DefinitionOrigin::Document
            | crate::definition::origin::DefinitionOrigin::Format
        )
        && arena::first_bytes(key).is_some_and(|[_, second, third]| watched.may_take(second, third))
      {
        self.watch_meaning(watched.select, key, &value);
      }
      // (a meaning a fallback class, a kernel stub or a borrowed package installs, until anything else assigns the name)
      standing = match origin {
        crate::definition::origin::DefinitionOrigin::Fallback
        | crate::definition::origin::DefinitionOrigin::Stub
        | crate::definition::origin::DefinitionOrigin::Borrowed => Some(origin),
        _ => self.standing_of_our_own(origin, key),
      };
      if crate::definition::origin::provide_only() {
        self.provide_only_assigned.insert(key);
      }
      // (a macro a class's load frame defines — its binding's, its raw file's, a package's it loads — not LaTeXML's
      // kernel layers: `ClassLoadFrame`)
      if let Some(&class) = self.class_load_frames.last()
        && matches!(value, Stored::Expandable(_))
        && !matches!(
          origin,
          crate::definition::origin::DefinitionOrigin::Unknown
            | crate::definition::origin::DefinitionOrigin::Plain
            | crate::definition::origin::DefinitionOrigin::LatexDump
            | crate::definition::origin::DefinitionOrigin::Pool
            | crate::definition::origin::DefinitionOrigin::Format
            | crate::definition::origin::DefinitionOrigin::Document
        )
        && let Stored::Expandable(defn) = &value
        && let Some(record) = self.class_loads.get_mut(class)
      {
        record.names.insert(key, Some(Rc::clone(defn)));
      }
      if crate::definition::origin::stand_in_loading() {
        self.stand_in_meanings.insert(key);
        if crate::definition::origin::stand_in_base_class() {
          self.stand_in_base_defaults.insert(key);
        } else if !self.stand_in_base_defaults.is_empty() {
          self.stand_in_base_defaults.remove(&key);
        }
        if crate::definition::origin::stand_in_own_code()
          && let Some(load) = self.stand_in_loads.last_mut()
        {
          load.push(key);
        }
      }
    } else if table_name == TableName::Value && matches!(value, Stored::Bool(true)) {
      // (`<file>_loaded`, `load_ltxml`: a file loaded under the provide-only guard, or by a borrow)
      let provide_only = crate::definition::origin::provide_only();
      let borrowed = crate::definition::origin::current_origin()
        == crate::definition::origin::DefinitionOrigin::Borrowed;
      if provide_only || borrowed {
        arena::with(key, |name| {
          if let Some(file) = name.strip_suffix("_loaded")
            && !file.ends_with(".ltxml")
            && !file.ends_with("_raw")
          {
            for (on, list) in [
              (provide_only, &mut self.provide_only_loaded),
              (borrowed, &mut self.borrowed_loaded),
            ] {
              if on && !list.iter().any(|f| f == file) {
                list.push(file.to_string());
              }
            }
          }
        });
      }
    }
    // hotcode lookupDefinition for \globaldefs,
    // since this is called extremely often and should be highly standardized.
    // TeX semantics: positive → all assignments global, negative → \global
    // ignored, zero → no override. `\globaldefs` is a Number register, so the
    // stored variant is `Stored::Number`, NOT `Stored::Int` — Perl's `==`
    // coerces both, Rust must unwrap explicitly. Perl `State.pm:144-151` uses
    // strict `==1`/`==-1`; we slightly broaden to TeX's sign-based rule
    // (matches behavior for the canonical `\globaldefs=1`/`\globaldefs=-1`
    // uses while also handling rare `\globaldefs=2` etc).
    // `Scope::Named(_)` and `Scope::InPlace` are preserved per Perl's "ONLY
    // override global/local/undef" rule (State.pm:146 — `$scope ne 'global' &&
    // $scope ne 'local'` short-circuits the override): an in-place mutation of
    // the existing binding is NOT re-scoped by `\globaldefs`.
    // Without this: pgfplots' `\pgfplots@pop@next@legend`
    // (`\def\foo{{\globaldefs=1 \let\x=\relax}}`) silently drops the `\let`
    // on group exit, leaving `\pgfplots@curlegend`/`@curplotlist` undefined
    // and looping `\pgfplots@createlegend` at the digest wall-clock cap.
    let preserve = matches!(scope_opt, Some(Scope::Named(_) | Scope::InPlace));
    if !preserve
      && let Some(globaldefs) = self.value.get(&pin!("\\globaldefs"))
      && let Some(global_value) = globaldefs.front()
    {
      let int_value: i64 = match *global_value {
        Stored::Int(v) => v,
        Stored::Number(n) => n.0,
        _ => 0,
      };
      if int_value > 0 {
        scope_opt = Some(Scope::Global);
      } else if int_value < 0 {
        scope_opt = Some(Scope::Local);
      }
    }
    // TRACE: watch for cleanup:w
    // regular check, local scope is default, unless a global prefix is set
    let mut scope = match scope_opt {
      Some(s) => s,
      None => {
        if self.get_prefix_sym(pin!("global")) {
          Scope::Global
        } else {
          Scope::Local
        }
      },
    };
    // A build-time local binding at the build's BASE level is global in
    // effect: eager builds after digestion, when no group can pop it. The
    // streaming driver interleaves the build with digestion, so the same
    // binding would land in a digestion frame and vanish at that group's end
    // (`with_build_floor`).
    if matches!(scope, Scope::Local) && BUILD_FLOOR.get() == Some(self.undo.len()) {
      scope = Scope::Global;
    }
    self.journal_touch_assignment(table_name, key, matches!(scope, Scope::Global));
    // (a named scope's waits in its stash, and is assigned when the scope is active)
    if table_name == TableName::Meaning && !matches!(scope, Scope::Named(_)) {
      self.restand(key, standing, matches!(scope, Scope::Global));
    }
    match scope {
      Scope::Global => {
        // Remove bindings made in all frames down-to & including the next lower locked frame (State.pm:156-168);
        // the last frame's count is read and set to 1 in one probe, and a frame that never counted the key is not probed.
        let mut undo_count = 0;
        let depth = self.undo.len();
        for (index, frame) in self.undo.iter_mut().enumerate() {
          let is_last = frame.locked || index + 1 == depth;
          let frame_table = frame.table_mut(table_name);
          if is_last {
            // whatever is left -- if anything -- should be bindings below the locked frame.
            undo_count += frame_table.insert(key, 1).unwrap_or(0);
            break;
          } else if frame_table.may_hold(key)
            && let Some(n) = frame_table.remove(&key)
          {
            undo_count += n;
          }
        }
        // Undo the bindings `key` had in those frames, then push the new one: one probe of the state table.
        let defs = self.table_mut(table_name).entry(key).or_default();
        for _ in 0..undo_count {
          defs.pop_front();
        }
        defs.push_front(value);
      },
      Scope::Local => self.assign_local_unconditional(table_name, key, value),
      Scope::InPlace => {
        // Perl `State.pm:175`: replace the front value in the frame it was last
        // bound in, adding NO undo entry, so the mutation keeps the binding's
        // save-stack level (the `\box` / same-level semantics). If the key was
        // never bound, seed it at the locked base frame (Perl's "push globally"
        // fallback). Mirrors the Value-table `assign_value_inplace` fast path.
        let state_table = self.table_mut(table_name);
        if let Some(defs) = state_table.get_mut(&key)
          && let Some(front) = defs.front_mut()
        {
          *front = value;
        } else {
          state_table.entry(key).or_default().push_front(value);
          for frame in &mut self.undo {
            if frame.locked {
              frame.table_mut(table_name).insert(key, 1);
              break;
            }
          }
        }
      },
      Scope::Named(scope_name) => {
        // initialize stash if empty
        let needs_init = match self.stash.get(&scope_name) {
          None => true,
          Some(v) => v.is_empty(),
        };
        if needs_init {
          self.assign_internal(
            TableName::Stash,
            scope_name,
            Stored::Stash(Vec::new()),
            Some(Scope::Global),
          );
        }
        self.journal_touch(TableName::Stash, scope_name);
        if let Some(Stored::Stash(stash)) = self
          .stash
          .get_mut(&scope_name)
          .as_mut()
          .unwrap()
          .front_mut()
        {
          stash.push((table_name, key, value.clone()));
        }
        let has_active = match self.stash_active.get(&scope_name) {
          None => false,
          Some(v) => !v.is_empty(),
        };
        if has_active {
          self.assign_internal(table_name, key, value, Some(Scope::Local));
        }
      },
    }
  }

  /// assigns a `Stored` value at the given key and scope
  pub fn assign_value<T: Into<Stored>, S: Into<Option<Scope>>>(
    &mut self,
    key: &str,
    value: T,
    scope: S,
  ) {
    let value = value.into();
    let scope = scope.into();
    let key_sym = arena::pin(key);
    self.assign_internal(TableName::Value, key_sym, value, scope);
  }
  //======================================================================
  /// fetches a Stored value at the given key, from the Value table
  pub fn lookup_value(&self, key: &str) -> Option<&Stored> {
    self.lookup_value_sym(arena::pin(key))
  }
  pub fn lookup_value_sym(&self, key: SymStr) -> Option<&Stored> {
    match self.value.get(&key) {
      None => None,
      Some(vvec) => match vvec.front() {
        None | Some(Stored::None) => None,
        Some(other) => Some(other),
      },
    }
  }

  /// mutably borrows a Stored value at the given key, from the Value table
  pub fn lookup_value_mut(&mut self, key: &str) -> Option<&mut Stored> {
    let key = arena::pin(key);
    self.journal_touch(TableName::Value, key);
    match self.value.get_mut(&key) {
      None => None,
      Some(vvec) => match vvec.front_mut() {
        None | Some(Stored::None) => None,
        Some(other) => Some(other),
      },
    }
  }
  /// like `lookup_value` but only recognizes `Stored::VecDequeStored`
  pub fn lookup_vecdeque(&self, key: &str) -> Option<&VecDeque<Stored>> {
    match self.lookup_value(key) {
      None | Some(Stored::None) => None,
      Some(v) => v.into(),
    }
  }
  pub fn lookup_font_info(&self, key: &Token) -> Result<Option<&Stored>> {
    let key_str = match lookup_definition(key)? {
      Some(defn) => {
        s!("fontinfo_{}", defn.get_cs_name())
      },
      _ => {
        s!("fontinfo_{key}")
      },
    };
    Ok(self.lookup_value(&key_str))
  }
  /// manage a (global) hash of values
  pub fn lookup_mapping(&self, map: &str, key: &str) -> Option<&Stored> {
    self.lookup_mapping_sym(arena::pin(map), key)
  }
  pub fn lookup_mapping_sym(&self, map_sym: SymStr, key: &str) -> Option<&Stored> {
    match self.value.get(&map_sym) {
      None => None,
      Some(map_vec) => match map_vec.front() {
        Some(Stored::HashStored(h)) => h.get(key),
        _ => None,
      },
    }
  }

  pub fn lookup_mapping_keys(&self, map: &str) -> Vec<SymStr> {
    let map_sym = arena::pin(map);
    match self.value.get(&map_sym) {
      None => Vec::new(),
      Some(map_vec) => match map_vec.front() {
        Some(Stored::HashStored(h)) => h.keys().copied().collect(),
        _ => Vec::new(),
      },
    }
  }

  pub fn lookup_stacked_values(&self, key: &str) -> Vec<&Stored> {
    let key_sym = arena::pin(key);
    self.lookup_stacked_values_sym(key_sym)
  }

  pub fn lookup_stacked_values_sym(&self, key: SymStr) -> Vec<&Stored> {
    if let Some(vdq) = self.value.get(&key) {
      vdq.iter().collect::<Vec<&Stored>>()
    } else {
      Vec::new()
    }
  }

  fn lookup_definition_internal(&self, key: &Token) -> Option<&VecDeque<Stored>> {
    let cc = key.get_catcode();
    let name = key.get_sym();
    let lookupname: Option<SymStr> = if (cc == Catcode::ACTIVE) || (cc == Catcode::CS) {
      // `\special_relax`-family tokens all resolve under the bare `\special_relax`
      // name (shared `\relax` meaning; identity lives in `noexpand_shadowed`).
      if name == pin!("") {
        None
      } else {
        Some(meaning_key(key))
      }
    } else {
      key.get_executable_primitive_name().map(arena::pin)
    };

    if let Some(lname) = lookupname {
      self.meaning.get(&lname)
    } else {
      None
    }
  }
  pub fn ensure_tag_property(&mut self, tag: SymStr) -> &mut TagOptions {
    self.tag_properties.entry(tag).or_default()
  }
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum RotateState {
  Main,
  Std,
  Sty,
}
// Perf/safety: `Cell<RotateState>` instead of `static mut` — RotateState is
// Copy, so Cell gives us Get/Set with no unsafe, preserving the thread_local
// single-threaded access guarantee without requiring unsafe at each call site.
thread_local! {
  static STATE_IN_USE: std::cell::Cell<RotateState> =
    const { std::cell::Cell::new(RotateState::Main) };
}

pub fn use_sty_state() {
  if STATE_IN_USE.get() != RotateState::Sty {
    let mut sty_state = sty_state_mut!();
    let mut main_state = state_mut!();
    std::mem::swap(&mut *sty_state, &mut *main_state);
    STATE_IN_USE.set(RotateState::Sty);
  }
}
pub fn use_std_state() {
  if STATE_IN_USE.get() != RotateState::Std {
    let mut std_state = std_state_mut!();
    let mut main_state = state_mut!();
    std::mem::swap(&mut *std_state, &mut *main_state);
    STATE_IN_USE.set(RotateState::Std);
  }
}
pub fn use_main_state() {
  match STATE_IN_USE.get() {
    RotateState::Sty => {
      let mut sty_state = sty_state_mut!();
      let mut main_state = state_mut!();
      std::mem::swap(&mut *sty_state, &mut *main_state);
      STATE_IN_USE.set(RotateState::Main);
    },
    RotateState::Std => {
      let mut std_state = std_state_mut!();
      let mut main_state = state_mut!();
      std::mem::swap(&mut *std_state, &mut *main_state);
      STATE_IN_USE.set(RotateState::Main);
    },
    RotateState::Main => {},
  };
}

/// Free every definition/register/box this thread accumulated, returning
/// all three `State` singletons (`STATE`, `STD_STATE`, `STY_STATE`) to a
/// fresh, empty baseline and the rotation to `Main`.
///
/// **Danger:** this invalidates all live definitions/`SymStr`-keyed data
/// on the thread. Sound only between fully independent conversions in a
/// reused process — the test harness (each test serializes to owned
/// `String`s, then resets before its thread exits) or a future daemon
/// that re-initializes afterward. The single-conversion binary never
/// calls this; it exits instead. Pairs with [`crate::common::arena::reset`]
/// — see [`crate::reset_thread_engine`] for the combined entry point and
/// the leaked-root no-drop rationale.
pub fn reset_thread_state() {
  // Make sure STATE holds the main state (not swapped out with std/sty)
  // before we replace it, so all three slots are freed for real.
  use_main_state();
  *state_root().borrow_mut() = State::new(StateOptions {
    catcodes: Some(Catcodes::Standard),
    ..StateOptions::default()
  });
  *std_state_root().borrow_mut() = State::new(StateOptions {
    catcodes: Some(Catcodes::Standard),
    ..StateOptions::default()
  });
  *sty_state_root().borrow_mut() = State::new(StateOptions {
    catcodes: Some(Catcodes::Style),
    ..StateOptions::default()
  });
  STATE_IN_USE.set(RotateState::Main);
  STAGED_SNAPSHOTS.with(|m| m.borrow_mut().clear());
}

/// Empty this thread's three States to zero-capacity tables, for a thread about to exit
/// (`latexml_core::shrink_thread_engine`): they are leaked roots, so what they hold outlives the thread.
pub fn shrink_thread_state() {
  use_main_state();
  for root in [state_root(), std_state_root(), sty_state_root()] {
    *root.borrow_mut() = State::with_table_capacity(0, 0, 0);
  }
  STATE_IN_USE.set(RotateState::Main);
  STAGED_SNAPSHOTS.with(|m| *m.borrow_mut() = Default::default());
}

/// A refused redefinition of a locked `\<name>` that EXTENDS the meaning it read — the locked binding's replacement
/// text with tokens appended or prepended, as etoolbox's `\appto`/`\preto` (`\edef#1{\expandonce#1…}`) and
/// latex.ltx's `\g@addto@macro` (`\toks@\expandafter{#1#2}\xdef#1{\the\toks@}`) make it — extends what the
/// class itself defined: in TeX the class's own definition is the meaning it extends, so the record of the class's
/// definition (`\lx@dropped@<name>`, `dropped_key`) becomes that definition with the same tokens appended or
/// prepended. wiley-article.cls:420-466 `\renewcommand{\maketitle}{…\@papertype…\@paperfield…}` then :576
/// `\appto{\maketitle}{…}`: the record held the kernel's body and the append, and the class's title page, which
/// the `\maketitle` deposit replays, was gone (1911.06213). `None` (the refused definition is recorded as it is)
/// unless the class's record and the binding are parameterless token bodies and the refused one is the binding's body
/// with tokens added at one end.
fn extended_refused_definition(
  token: &Token,
  definition: &Stored,
  dropped_key: SymStr,
) -> Option<Stored> {
  let parameterless = |d: &Expandable| {
    d.get_parameters()
      .is_none_or(|p| p.get_parameters().is_empty())
  };
  let Stored::Expandable(new) = definition else {
    return None;
  };
  let Some(Stored::Expandable(binding)) = lookup_meaning(token) else {
    return None;
  };
  let Some(Stored::Expandable(prior)) =
    lookup_meaning(&T_CS!(arena::with(dropped_key, ToString::to_string)))
  else {
    return None;
  };
  if !parameterless(new) || !parameterless(&binding) || !parameterless(&prior) {
    return None;
  }
  let (
    Some(ExpansionBody::Tokens(new_body)),
    Some(ExpansionBody::Tokens(kernel)),
    Some(ExpansionBody::Tokens(own)),
  ) = (
    new.get_expansion(),
    binding.get_expansion(),
    prior.get_expansion(),
  )
  else {
    return None;
  };
  let (new_body, kernel, own) = (new_body.unlist_ref(), kernel.unlist_ref(), own.unlist_ref());
  if kernel.is_empty() || new_body.len() <= kernel.len() {
    return None;
  }
  let extended: Vec<Token> = if new_body.starts_with(kernel) {
    own
      .iter()
      .chain(&new_body[kernel.len()..])
      .copied()
      .collect()
  } else if new_body.ends_with(kernel) {
    new_body[..new_body.len() - kernel.len()]
      .iter()
      .chain(own)
      .copied()
      .collect()
  } else {
    return None;
  };
  let mut kept = (*prior).clone();
  kept.expansion = Some(ExpansionBody::Tokens(Tokens::new(extended)));
  Some(Stored::Expandable(Rc::new(kept)))
}

/// The first token, before its last letters, of a locked heading's last `\@startsection` argument that carries the
/// definition the lock refused ([`keep_refused_heading`]): a macro of that definition's parameters, without a text.
pub const REFUSED_HEADING: &str = "\\lx@refused@heading@";

/// `name` with a number in letters, so that it reads back as itself (etoolbox.sty:1219-1234 `\etb@ifscanable`).
fn lettered(name: &str, number: usize) -> Token {
  let letters = number
    .to_string()
    .bytes()
    .map(|digit| char::from(digit - b'0' + b'a'))
    .collect::<String>();
  crate::T_CS!(s!("{name}{letters}"))
}

/// What stands for `#1` … `#9` in that definition's text: a macro without parameters, as the kept heading is, holds none.
fn heading_arguments() -> [Token; 9] {
  std::array::from_fn(|n| lettered("\\lx@heading@argument@", n + 1))
}

/// The macro that `name`, such a first token, is.
fn refused_holder(name: &Token) -> Option<Rc<Expandable>> {
  match lookup_meaning(name) {
    Some(Stored::Expandable(holder)) if is_refused_heading(name) => Some(holder),
    _ => None,
  }
}

fn is_refused_heading(name: &Token) -> bool {
  name.with_cs_name(|cs| cs.starts_with(REFUSED_HEADING))
}

/// The lock keeps a heading's binding, but the refused `definition` says whether TeX numbers it and whether it takes a
/// title: the binding's `\@startsection` carries it in its last argument (read in latexml_engine `heading_number.rs`), in the
/// redefinition's scope: a copy saved before it, `\let\oldparagraph\paragraph`, stays the class's (2305.00635, 2509.23656).
///
/// Its text stands there as written, for what reads or edits the macro: `\patchcmd`, `\ifx` (2609.40030).
pub fn keep_refused_heading(token: &Token, definition: &Stored, scope: Option<Scope>) {
  drop_heading_wrapper(token, definition, scope);
  // (a class's `\chapter` is put back and compared with the kernel's while the class loads, sect01.rs)
  if kernel_heading(token).is_none() || token.spelled_as(&crate::T_CS!("\\chapter")) {
    return;
  }
  let (Stored::Expandable(refused), Some(Stored::Expandable(binding))) =
    (definition, lookup_meaning(token))
  else {
    return;
  };
  let (Some(ExpansionBody::Tokens(body)), Some(ExpansionBody::Tokens(kept))) =
    (refused.get_expansion(), binding.get_expansion())
  else {
    return;
  };
  let kept = kept.unlist_ref();
  // (`\apptocmd`, `\g@addto@macro`: the heading as it was, with something added)
  if body.unlist_ref().windows(kept.len()).any(|w| w == kept) {
    return;
  }
  let last = match patched_heading(kept, body.unlist_ref()) {
    Some(patched) => patched.to_vec(),
    None => {
      let arguments = heading_arguments().map(|t| Some(Cow::Owned(Tokens::new(vec![t]))));
      let mut last = vec![refused_parameters(refused)];
      last.extend(body.substitute_parameters(&arguments).unlist());
      last
    },
  };
  set_heading_last_argument(token, &binding, last, scope);
}

/// The last argument of a `body` that is the `kept` call with a change in that argument alone: `\patchcmd` rebuilds the
/// kept heading round the refused text it changed.
fn patched_heading<'a>(kept: &[Token], body: &'a [Token]) -> Option<&'a [Token]> {
  let at = heading_last_argument(kept)?;
  let last = body.strip_prefix(&kept[..at])?;
  let (marker, mut depth) = (last.first()?, 1);
  let end = last.iter().position(|t| {
    depth += t.group_step();
    depth == 0
  })?;
  (end + 1 == last.len() && is_refused_heading(marker)).then(|| &last[..end])
}

/// The macro that holds the parameters of `refused`, the same one for a definition with the same parameters.
fn refused_parameters(refused: &Expandable) -> Token {
  let parameters = |defn: &Expandable| {
    defn.get_parameters().map_or(Vec::new(), |p| {
      let parameters = p.get_parameters().iter();
      parameters
        .map(|p| (p.name, p.optional, p.extra.clone()))
        .collect()
    })
  };
  let same =
    |known: &Expandable| known.cs == refused.cs && parameters(known) == parameters(refused);
  let mut serial = 0;
  let mut name = lettered(REFUSED_HEADING, serial);
  while let Some(known) = refused_holder(&name) {
    if same(&known) {
      return name;
    }
    serial += 1;
    name = lettered(REFUSED_HEADING, serial);
  }
  let mut holder = refused.clone();
  holder.expansion = None;
  // (what is worked out from the text at a call, tokens.rs `substitution_plan`)
  (holder.plan, holder.stored) = Default::default();
  set_heading(
    &name,
    Stored::Expandable(Rc::new(holder)),
    Some(Scope::Global),
  );
  name
}

/// The definition that the last argument of a heading's `\@startsection` carries ([`keep_refused_heading`]): its text as it
/// stands there, which a patch may have changed, with the parameters its first token names.
pub fn refused_heading(last: &Tokens) -> Option<Expandable> {
  let (name, text) = last.unlist_ref().split_first()?;
  let mut definition = (*refused_holder(name)?).clone();
  let arguments = heading_arguments();
  let argument = |t: &Token| {
    let number = arguments.iter().position(|argument| argument == t);
    number.map_or(*t, |n| crate::T_ARG!(n + 1))
  };
  definition.expansion = Some(ExpansionBody::Tokens(Tokens::new(
    text.iter().map(argument).collect(),
  )));
  Some(definition)
}

/// A refused definition that is a plain `\@startsection` call replaces the wrapper a class's binding set round the heading
/// (mn2e.cls:609 `\fixfootnotes`), so the kernel's heading (`\lx@kernel@<cs>`, sect04.rs) comes back. Any refused
/// definition replaces what a `\let` put there ([`gives_heading_away`]): `\let\subsection\S \renewcommand\subsection[1]{…}`.
fn drop_heading_wrapper(token: &Token, refused: &Stored, scope: Option<Scope>) {
  let wrapper_dropped = is_plain_heading(refused) == Some(true)
    && lookup_meaning(token).is_some_and(|meaning| is_plain_heading(&meaning) == Some(false));
  if (wrapper_dropped || is_own_robust(token))
    && let Some(kernels) = kernel_heading(token)
  {
    note_copy_provides_assignment(token);
    set_heading(token, kernels, scope);
  }
}

/// Whether a macro's body opens with `\@startsection`; `None` for another meaning or a native body
/// (`\lx@kernel@chapter@counted`), which wraps nothing.
fn is_plain_heading(meaning: &Stored) -> Option<bool> {
  match meaning {
    Stored::Expandable(m) => match m.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => {
        Some(body.unlist_ref().first() == Some(&crate::T_CS!("\\@startsection")))
      },
      _ => None,
    },
    _ => None,
  }
}

/// The kernel's heading named `token`, kept as `\lx@kernel@<cs>` (sect04.rs).
fn kernel_heading(token: &Token) -> Option<Stored> {
  let name = token.with_cs_name(|cs| s!("\\lx@kernel@{}", cs.trim_start_matches('\\')));
  lookup_meaning(&crate::T_CS!(name)).filter(|kernels| is_plain_heading(kernels) == Some(true))
}

/// Whether `token` runs a robust command of LaTeXML's own (`\S`), told by the inner `\X␣` it calls: the wrapper of a
/// document's copy, `\let\para\S`, is the document's.
fn is_own_robust(token: &Token) -> bool {
  robust_inner(token)
    .and_then(|inner| lookup_meaning(&inner))
    .and_then(|body| definition_origin(&body))
    .is_some_and(|origin| origin.is_latexml_owned())
}

/// Whether a `\let` of `token` to the robust `target` gives a locked heading away, `\let\subsection\S`: it takes, as Perl's
/// does (Package.pm:383-390). A robust command of the document's own may be its heading, so the lock refuses that one
/// (OXIDIZED_DESIGN #568). Witnesses math0103224, math0102183, math0104140, math0201114, 1707.09176, 1811.08199, 2102.07848.
fn gives_heading_away(token: &Token, target: &Token) -> bool {
  token.with_cs_name(is_name_locked)
    && !lock_waits_for_class()
    && kernel_heading(token).is_some()
    && is_own_robust(target)
}

fn set_heading(token: &Token, heading: Stored, scope: Option<Scope>) {
  state_mut!().assign_internal(TableName::Meaning, token.get_cs_name(), heading, scope);
}

/// Where the sixth argument of the `\@startsection` call in the heading `kept` begins, after its `{`.
fn heading_last_argument(kept: &[Token]) -> Option<usize> {
  // (the call's own groups, whatever a class's wrapper has before it)
  let call = T_CS!("\\@startsection");
  let (mut depth, mut opened, mut called) = (0, 0, false);
  kept
    .iter()
    .position(|t| {
      called |= *t == call;
      depth += if called { t.group_step() } else { 0 };
      opened += usize::from(called && depth == 1 && t.group_step() > 0);
      opened == 6
    })
    .map(|at| at + 1)
}

/// `token` as the heading `\@startsection{<type>}{<level>}{}{}{}{<last>}`, `binding` with its sixth argument set.
fn set_heading_last_argument(
  token: &Token,
  binding: &Expandable,
  last: Vec<Token>,
  scope: Option<Scope>,
) {
  let Some(ExpansionBody::Tokens(kept)) = binding.get_expansion() else {
    return;
  };
  let kept = kept.unlist_ref();
  let Some(at) = heading_last_argument(kept) else {
    return;
  };
  let mut body = kept[..at].to_vec();
  body.extend(last);
  body.push(crate::T_END!());
  let mut heading = binding.clone();
  heading.expansion = Some(ExpansionBody::Tokens(Tokens::new(body)));
  set_heading(token, Stored::Expandable(Rc::new(heading)), scope);
}

/// The names a `body` the lock refused would set, where still undefined: `\def\T…` gives `\T` an empty stand-in that yields
/// as a stub ([`refused_stand_in`]), `\let\T\S` leaves it undefined, its source recorded for an environment ([`refused_let_value`]).
/// OXIDIZED_DESIGN_DIVERGENCES #482; guard `perfect_kernel_batch54::refused_setter_internals_take_the_replayed_value`.
fn stand_in_for_refused_targets(refused: &Token, body: &[Token]) {
  use crate::definition::origin::{DefinitionOrigin, current_origin, with_origin};
  // (with whether it copies a meaning)
  const SETTERS: [(&str, bool); 5] = [
    ("\\def", false),
    ("\\gdef", false),
    ("\\edef", false),
    ("\\xdef", false),
    ("\\let", true),
  ];
  // (the format's own code defines its names itself, and its dump carries no mark)
  if current_origin() == DefinitionOrigin::Format {
    return;
  }
  let mut defined: Vec<Token> = Vec::new();
  for (i, t) in body.iter().enumerate() {
    let setter = t.with_cs_name(|name| SETTERS.iter().find(|(setter, _)| *setter == name));
    let (Some(&(_, lets)), Some(target)) = (setter, body.get(i + 1)) else {
      continue;
    };
    if !target.is_active_or_cs() {
      continue;
    }
    let key = meaning_key(target);
    let free = !has_meaning_key(key);
    if lets {
      // (not a name the body itself defines first: what it holds now is not what `\T` would copy, and `\T` keeps its
      // Error; 2404.01190's `\gdef\@author{#1}\let\@metaauthor\@author`, which the replay runs)
      if free {
        let source = let_source(&body[i + 2..]).filter(|source| !defined.contains(source));
        record_refused_let(target, refused, source);
      }
      continue;
    }
    if !free {
      defined.push(*target);
      continue;
    }
    let empty = Some(ExpansionBody::Tokens(Tokens::new(Vec::new())));
    if let Ok(empty) = Expandable::new(*target, None, empty, None) {
      let mark = target.with_cs_name(|cs| s!("{cs}{REFUSED_STAND_IN}"));
      assign_value(&mark, true, Some(Scope::Global));
      with_origin(DefinitionOrigin::Stub, || {
        let empty = Stored::Expandable(Rc::new(empty));
        state_mut!().assign_internal(TableName::Meaning, key, empty, Some(Scope::Global));
      });
    }
  }
}

/// Record the `source` that the refused body of `refused` would copy to `target` by `\let`. A name with two sources, in two
/// branches or two commands, or with one we cannot tell, is left undefined: it keeps its Error and its text.
fn record_refused_let(target: &Token, refused: &Token, source: Option<Token>) {
  let record = target.with_cs_name(|cs| s!("{cs}{REFUSED_LET}"));
  let source = match (lookup_value(&record), source) {
    (None, Some(source)) => Stored::Token(source),
    (Some(Stored::Token(known)), Some(source)) if known == source => Stored::Token(source),
    _ => Stored::Bool(false),
  };
  assign_value(&record, source, Some(Scope::Global));
  let environment = refused.with_cs_name(|cs| cs.trim_start_matches('\\').to_owned());
  assign_value(&s!("{record}@{environment}"), true, Some(Scope::Global));
}

/// The token a `\let\T` copies, in the text after `\T`: past spaces and one `=` (tex.web §1221). `None` for a parameter of
/// the refused definition.
fn let_source(text: &[Token]) -> Option<Token> {
  let mut text = text
    .iter()
    .take_while(|t| !matches!(t.get_catcode(), Catcode::ARG | Catcode::PARAM))
    .filter(|t| t.get_catcode() != Catcode::SPACE)
    .peekable();
  text.next_if(|t| **t == T_OTHER!("="));
  text.next().copied()
}

/// The mark, after its name, of a name given a stand-in because the lock refused the body that defines it.
const REFUSED_STAND_IN: &str = ":refused@stand@in";

/// The record, after its name, of the source a `\let` in a refused body would copy; with `@` and the refused command's name
/// after it, that this command's body does so ([`record_refused_let`]).
const REFUSED_LET: &str = ":refused@let";

/// Whether `token` still holds only the empty stand-in of a `\def` the lock refused to run. To a declarator it is free,
/// as in TeX before the body runs. (Its standing as a stub ends with any other assignment.)
pub fn refused_stand_in(token: &Token) -> bool {
  token
    .with_cs_name(|cs| arena::get_suffixed(cs, REFUSED_STAND_IN))
    .is_some_and(|mark| state!().lookup_value_sym(mark).is_some())
    && fallback_meaning_origin(token) == Some(crate::definition::origin::DefinitionOrigin::Stub)
}

/// What the undefined `token` means in the open environment whose refused begin code sets it by `\let`: its source's meaning
/// now (tex.web §1221; lawmin.sty's `\let\labelprimes@\b@selp`, 1106.2325). Not in a command, whose `\let` is for its own
/// argument, in one run of several (imsart.sty:1950-1982 `\let\support\@gobble`, 2307.09257, 2204.02726).
fn refused_let_value(token: &Token) -> Option<Stored> {
  let source_of = |name: &Token| {
    let record = name.with_cs_name(|cs| arena::get_suffixed(cs, REFUSED_LET))?;
    match state!().lookup_value_sym(record) {
      Some(Stored::Token(source)) => Some(*source),
      _ => None,
    }
  };
  source_of(token)?;
  let open: Vec<SymStr> = state!()
    .lookup_stacked_values_sym(crate::pin!("current_environment"))
    .into_iter()
    .filter_map(|name| match name {
      Stored::String(name) => Some(*name),
      _ => None,
    })
    .collect();
  // (the source may be such a name itself)
  let mut name = *token;
  for _ in 0..8 {
    let source = source_of(&name)?;
    open.iter().find(|environment| {
      let record =
        name.with_cs_name(|cs| arena::with(**environment, |env| s!("{cs}{REFUSED_LET}@{env}")));
      arena::get(&record).is_some_and(|record| state!().lookup_value_sym(record).is_some())
    })?;
    match lookup_meaning(&source) {
      None => name = source,
      // (the name of an undefined name)
      Some(Stored::Token(meaning)) if meaning.is_active_or_cs() => return None,
      meaning => return meaning,
    }
  }
  None
}

/// Give `token` its [`refused_let_value`], to the end of the group; a switch stays known as one after it
/// ([`lookup_conditional`]).
pub(crate) fn take_refused_let(token: &Token) -> Option<Stored> {
  use crate::definition::origin::{DefinitionOrigin, with_origin};
  let meaning = refused_let_value(token)?;
  if let Stored::Conditional(switch) = &meaning
    && switch.conditional_type == ConditionalType::If
  {
    token.with_cs_name(|cs| note_undefined_if(cs, true));
  }
  let (key, value) = (meaning_key(token), meaning.clone());
  with_origin(DefinitionOrigin::Stub, || {
    state_mut!().assign_internal(TableName::Meaning, key, value, Some(Scope::Local))
  });
  Some(meaning)
}

/// A shorthand for installing definitions
pub fn install_definition<T: Into<Stored>>(definition: T, scope: Option<Scope>) {
  let definition = definition.into();

  // Locked definitions!!! (or should this test be in assignMeaning?)
  // Ignore attempts to (re)define $cs from tex sources
  let token = match definition {
    Stored::Expandable(ref defn) => defn.get_cs(),
    Stored::Conditional(ref defn) => defn.get_cs(),
    Stored::Constructor(ref defn) => defn.get_cs(),
    Stored::Primitive(ref defn) => defn.get_cs(),
    Stored::MathPrimitive(ref defn) => defn.get_cs(),
    Stored::Register(ref defn) => defn.get_cs(),
    Stored::Token(ref token) => Cow::Borrowed(token),
    _ => panic!("_wrong_argument_for_install_definition"),
  };
  let cs_sym = token.get_cs_name();
  // (read against this redefinition's own interface: a lock that holds only against copies, `files_lock_holds`; an
  // unlocked state reads no lock and allocates nothing here)
  let locked = !state_is_unlocked()
    && token.with_cs_name(|cs| redefinition_locked(cs, &definition))
    && !document_redefines_guess(&token)
    // (before the class declaration the lock yields, except to a value the binding keeps owning the calls of below,
    // OXIDIZED_DESIGN #500: `\def\title{On Widgets}`, 1704.01336's `\def\date{4.4.2017}`)
    && !keep_binding_aside_before_class(&token, Some(&definition), scope.as_ref());
  // (a stand-in's copy's own write to LaTeX's document hooks is document-time code, which it does not register, as it
  // does not its `\AtBeginDocument` code: `copy_provides_defers`. ltxgrid's `\prepdef\@begindocumenthook{\open@column@one
  // \@ne\set@colht…}` in qm2008_abs.cls and snp.cls, REVTeX 4 copies routed to the revtex4 binding, ran its page
  // grid over the binding's names at `\begin{document}`: 7 "Missing number" Warnings, 0805.2253, 0806.0481, 0805.4759)
  if !state_is_unlocked() && copy_provides_defers_hook_write(&token) {
    return;
  }
  // (a stand-in's copy's own title page, whatever becomes of it: what it prints decides its setters' defaults,
  // `copy_title_page_prints`)
  if let Stored::Expandable(ref defn) = definition
    && let Some(ExpansionBody::Tokens(body)) = defn.get_expansion()
  {
    note_copy_provides_title_page(&token, body);
  }
  if locked && copy_provides_refuses_locked(&token) {
    restore_cleared_binding(&token);
  } else if locked {
    restore_cleared_binding(&token);
    // A LOCKED BINDING OWNS ITS CALLS. The lock keeps the semantic markup of a call (Perl acb3b27e: commands "that
    // lose semantics when redefined"), and a use without an argument cannot produce that markup: the binding would
    // read the next token as its argument (a pgffor `\foreach \i/\text` loop variable: 15 errors; `\@for\text:=`:
    // Fatal; `\def\title{On Widgets}` then `\section*{\title}`). So a VALUE the document defines — a definition
    // without parameters — of a binding that takes a braced argument ([`owns_calls`]; a robust binding by its inner
    // `\cs␣`, the kernel `\cite`: eplain's btxmac scratch, SYNC_STATUS 67n) becomes the meaning: what
    // `\ifx`, `\meaning` and every use without an argument see, as in pdflatex; the binding stays the handler of
    // its calls, as `\lx@locked@<cs>` ([`crate::definition::expandable::SpecialCall::YieldsCalls`]). A definition
    // with parameters defines a command, not a value, so every use of it stays the binding's (`\renewcommand\mathbf
    // [1]{\boldsymbol{#1}}` with `\mathbf a`; 2006.08408's `\renewcommand{\sqrt}[2][\mkern8mu]{…}` with
    // `\sqrt k`). Raw class and package code stays refused, as in Perl (State.pm:502-517), and so does a binding
    // without a braced interface (sectioning, `\footnote`, `\url`, `\maketitle`). The records below are written
    // either way, so calls behave as before. Accepted residual: a parameterless forwarder used without braces
    // (`\def\mathcal{\mathscr}` with `\mathcal C`; the `\mathpalette` `\sqrt` hack with `\sqrt n`, 1806.09639,
    // 1904.10871) runs the document's definition, as pdflatex does: author code is not analysed.
    // OXIDIZED_DESIGN #500; repros macro-state/m5_*; witnesses 2405.18512, 1406.2544, 1511.05179.
    let call_owner = match definition {
      Stored::Expandable(ref defn)
        if crate::definition::origin::current_origin()
          == crate::definition::origin::DefinitionOrigin::Document
          && defines_value(&token, defn) =>
      {
        lookup_meaning(&token)
          .filter(|binding| owns_calls(&token, binding))
          .map(|binding| (Rc::clone(defn), binding))
      },
      _ => None,
    };
    // THE DROPPED SETTER'S INTERNALS EXIST. A raw class that
    // redefines a locked frontmatter command as a plain setter —
    // afthesis.cls:520 `\def\author#1{\def\auth@r{#1}}` — expects the
    // internal it would define to exist for its own readers (`\flyleaf`,
    // `\titlepage` :637/:688 read `\auth@r`); afthesis itself initializes its
    // other internals empty at load (:494-495 `\def\ti@tle{}`). Perl
    // (`State.pm:502-517`) drops the redefinition and nothing else, so
    // `\auth@r` stays undefined (usethesis). The locked binding remains the
    // sole semantic source (running the setter's body with the real
    // arguments would duplicate the author through the class layout).
    if let Stored::Expandable(ref defn) = definition
      && let Some(ExpansionBody::Tokens(body)) = defn.get_expansion()
    {
      stand_in_for_refused_targets(&token, body.unlist_ref());
    }
    // Keep the dropped definition itself, as `\lx@dropped@<name>`: a locked
    // binding may run what the class wrote where its own semantics leave a gap —
    // `\lx@deposit@maketitle` (sect05.rs) runs a class's title-page body for the
    // fields the frontmatter does not carry (ryethesis.cls:282 degree/program/
    // university). Nothing runs it unless a binding asks. OXIDIZED_DESIGN #265.
    // Macros only: a later `\let<cs>\relax` (article-style classes end their
    // `\maketitle` with one) must not overwrite the body it follows.
    if matches!(definition, Stored::Expandable(_)) {
      let dropped_key =
        arena::pin(token.with_cs_name(|cs| s!("\\lx@dropped@{}", cs.trim_start_matches('\\'))));
      let kept = extended_refused_definition(&token, &definition, dropped_key)
        .unwrap_or_else(|| definition.clone());
      // (a text family lasts as its redefinition does, for `text_metrics_known`: a group's, `\begingroup
      // \renewcommand\rmdefault{ptm}…\endgroup`, ends with it)
      let family = [
        T_CS!("\\rmdefault"),
        T_CS!("\\sfdefault"),
        T_CS!("\\ttdefault"),
      ]
      .contains(&*token);
      let kept_scope = if family { scope } else { Some(Scope::Global) };
      state_mut!().assign_internal(TableName::Meaning, dropped_key, kept, kept_scope);
    }
    keep_refused_heading(&token, &definition, scope);
    // Record that a redefinition was dropped: a locked binding may consult
    // `<cs>:redefined` to yield the parts of its behaviour the class took
    // over (see `\lx@maketitle@cleanup`).
    // (a class whose load defines the name the lock kept defines it all the same, as its real file does:
    // `ClassLoadFrame`, `copy_base_class_defines`)
    note_class_load_name(meaning_key(&token));
    note_redefined(&token);
    // …and the dropped setter's SIGNATURE: an argument-taking `\def\abstract#1`
    // (apa7.cls:785, uwthesis.cls:805) means the class reads `{…}` as one
    // pre-tokenized argument stored for later, which the locked binding can
    // honour (`\abstract`, sect05.rs). `\newcommand` records it at its own
    // locked bail (sect08.rs).
    if let Stored::Expandable(ref defn) = definition {
      let nargs = defn
        .get_parameters()
        .map_or(0, |p| p.get_parameters().len());
      let nargs_key = arena::pin(token.with_cs_name(|cs| s!("{cs}:redefined@nargs")));
      state_mut!().assign_internal(
        TableName::Value,
        nargs_key,
        Stored::Number(Number::new(nargs as i64)),
        Some(Scope::Global),
      );
    }
    // …and, against a lock that holds only against copies, the default of the optional argument the copy takes first
    // (`[1][\thu@proof@name]`; a robust copy's by its inner `\cs␣`), which the binding titles its own use with
    // (amsthm's proof, amsthm_sty.rs).
    if let Some(default) = copy_default(&definition) {
      record_redefined_default(&token, default);
    }
    if let Some((defn, binding)) = call_owner {
      // The binding, kept on the first override (a later one, a loop's next iteration, overrides an override).
      if !matches!(binding, Stored::Expandable(ref b) if b.yields_calls()) {
        let owner = locked_binding_token(&token);
        state_mut!().assign_internal(
          TableName::Meaning,
          owner.get_cs_name(),
          binding,
          Some(Scope::Global),
        );
      }
      let mut overriding = (*defn).clone();
      overriding.special_call = expandable::SpecialCall::YieldsCalls;
      state_mut!().assign_internal(
        TableName::Meaning,
        cs_sym,
        Stored::Expandable(Rc::new(overriding)),
        scope,
      );
      // One report per control sequence and document (a loop overrides it on every iteration).
      let reported_key = arena::pin(token.with_cs_name(|cs| s!("{cs}:lock@reported")));
      if !lookup_bool_sym(reported_key) {
        assign_value_sym(reported_key, true, Some(Scope::Global));
        let cs_name = token.with_cs_name(ToString::to_string);
        Info!(
          "lock",
          cs_name,
          s!(
            "{cs_name} is locked: its calls keep the binding; its other uses take the document's definition"
          )
        );
      }
      return;
    }
    if let Some(Stored::String(s)) = state!().lookup_value("SOURCEFILE") {
      // report if the redefinition seems to come from document source
      if arena::with(*s, |txt| {
        txt == "Anonymous String" || TEX_OR_BIB_EXT_RE.is_match(txt) && !txt.ends_with(CODE_TEX_EXT)
      }) {
        // Perl `State.pm` L514 reports the CS itself — `Ignoring redefinition
        // of \cite` — not the lookup key. Reporting `lock_key` here named a
        // control sequence that does not exist (`\cite:locked`), so the one
        // diagnostic for a refused redefinition did not grep for the command
        // it was about.
        let cs_name = token.with_cs_name(ToString::to_string);
        Info!("ignore", cs_name, s!("Ignoring redefinition of {cs_name}"));
      }
    }
  } else {
    note_copy_provides_assignment(&token);
    state_mut!().assign_internal(TableName::Meaning, cs_sym, definition, scope);
  }
}

/// Where an undefined name was met ([`generate_error_stub`]): what [`stubs_as_conditional`] reads ahead in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StubSite {
  /// Read from the input, to be expanded or digested there: read ahead to the input's end.
  Input,
  /// Met while an expansion reads a balanced text (`\edef`, `\write`): read ahead to the text's closing brace.
  BalancedText,
  /// A held name raised after a frontmatter flush (`HeldUndefined::raise_unraised`): it stands in no input.
  Held,
  /// Expanded once by `\expandafter` (tex.web §368): TeX's undefined control sequence (§370), nothing skipped. A stub's
  /// skip would start past the next token's expansion, where no read-ahead looks (repro undefined_if_under_expandafter).
  ExpandedOnce,
}

/// What a use of the undefined `token` reads, its Error raised once per name and document (Perl `generateErrorStub`,
/// State.pm:532-553). TeX leaves the name undefined after its Error (tex.web §370), so nothing is assigned, unlike
/// Perl: the caller invokes the definition returned here. `site`: where `token` was met; see [`stubs_as_conditional`].
pub fn generate_error_stub(token: &Token, site: StubSite) -> Result<Stored> {
  // (no Error: the name has that meaning from here to the end of the group, and is read again with it)
  if let Some(meaning) = take_refused_let(token) {
    crate::binding::kernel_autoload::note_refused_let_read(*token);
    return Ok(match site {
      StubSite::ExpandedOnce => meaning,
      _ => {
        let again = Some(Tokens::new(vec![*token]).into());
        Expandable::new(T_CS!("\\lx@read@again"), None, again, None)?.into()
      },
    });
  }
  let cs = token.with_cs_name(ToString::to_string);
  // Perl `generateErrorStub` has no counter branch: an undefined `\c@<ctr>` read as a
  // control sequence is the error TeX raises too (`! Undefined control sequence.`). The leniency Perl has is in
  // its counter readers, `CounterValue` (Package.pm L712; ours `counter::dialect::counter_value`): `\arabic`,
  // `\stepcounter`, `\addtocounter`. Witness 1910.02851 (`\ContinuedFloat` in an `algorithm` float reading
  // `\c@subalgorithm@save`; Perl's subfig binding reads it through `CounterValue`) is served by subfig.sty:587's own
  // guard in the subfig binding, which touches no sub-counter a float type lacks.
  // Guard `perfect_kernel_batchga1::an_undefined_counter_register_is_the_error_tex_raises`.
  // A binding's locked name that a `\let` cleared (`\let\cite\parencite`, 2006.07968; pittetd.cls:313, 1509.06375)
  // errs once like any other, and only while it is cleared (KNOWN_PERL_ERRORS #841).
  if let Some(setter) = undefined_if_setter(&cs)? {
    return Ok(setter.into());
  }
  let reported = reported_undefined(token);
  let known_form = report!().undefined_ifs.get(&cs).copied();
  let conditional = match known_form {
    Some(conditional) => conditional,
    // (an environment's name is reported by `\begin`)
    None => {
      reported.as_ref().is_none_or(|name| *name == cs) && stubs_as_conditional(token, &cs, site)
    },
  };
  // During expl3-code.tex's raw load, with its thousands of forward references that later fixups resolve, only the
  // conditional form is an Error (`SUPPRESS_UNDEFINED_ERRORS`).
  let silent = !conditional && lookup_bool("SUPPRESS_UNDEFINED_ERRORS");
  if known_form.is_none() && !silent && cs.starts_with("\\if") {
    note_undefined_if(&cs, conditional);
  }
  if reported.is_none() && !silent {
    note_status(LogStatus::Undefined, Some(&cs));
    // Perl `generateErrorStub` (State.pm L539-540) passes the recovery note as a SEPARATE Error detail, so
    // `generateMessage` renders it on its own indented line and the log's first line is just "...is not defined."
    Error!(
      "undefined",
      token,
      s!("The token {} is not defined.", token.stringify()),
      if conditional {
        "Defining it now as with \\newif"
      } else {
        "Defining it now as <ltx:ERROR/>"
      }
    );
  }
  Ok(if conditional {
    // Apparently an \ifsomething ???
    Stored::Conditional(false_switch())
  } else {
    let key = stub_key(token);
    let kept = report!().error_stubs.get(&key).cloned();
    kept
      .unwrap_or_else(|| {
        let content = reported.unwrap_or(cs);
        let mark = Rc::new(Constructor {
          cs: *token,
          replacement: Some(Rc::new(move |document, _args, _props| {
            document.make_error("undefined", &content)
          })),
          ..Constructor::default()
        });
        //TODO: sizer => "X"),
        // (a silent name's is not kept: its Error, once raised, may name the environment `{X}`)
        if !silent {
          report_mut!().error_stubs.insert(key, Rc::clone(&mark));
        }
        mark
      })
      .into()
  })
}

/// The `\iffalse` an undefined `\ifX` reads as.
fn false_switch() -> Rc<Conditional> {
  Rc::new(Conditional {
    cs: T_CS!("\\iffalse"),
    test: Some(Rc::new(|_| Ok(false))),
    conditional_type: ConditionalType::If,
    ..Conditional::default()
  })
}

/// The setter an undefined `\Xtrue` or `\Xfalse` reads as once `\ifX` was reported as a conditional: the `\newif` of
/// Perl's `generateErrorStub` (State.pm:541-543), here too without a definition of the name.
fn undefined_if_setter(cs: &str) -> Result<Option<Expandable>> {
  if report!().undefined_ifs.is_empty() {
    return Ok(None);
  }
  for value in ["true", "false"] {
    if let Some(name) = cs.strip_prefix('\\').and_then(|cs| cs.strip_suffix(value)) {
      let switch = s!("\\if{name}");
      if report!().undefined_ifs.get(&switch) == Some(&true) {
        let body = Tokens!(T_CS!("\\let"), T_CS!(switch), T_CS!(s!("\\if{value}")));
        return Expandable::new(T_CS!(cs), None, Some(body.into()), None).map(Some);
      }
    }
  }
  Ok(None)
}

/// The name under which an Error was raised for the undefined `token`, in the tally of undefined names: its own, or
/// `{X}` for the `\X` of an environment (`\begin`).
pub fn reported_undefined(token: &Token) -> Option<String> {
  if report!().undefined.is_empty() {
    return None;
  }
  let cs = token.with_cs_name(ToString::to_string);
  let environment = s!("{{{}}}", cs.strip_prefix('\\').unwrap_or(&cs));
  let report = report!();
  [cs, environment]
    .into_iter()
    .find(|name| report.undefined.contains_key(name))
}

/// Whether an undefined `\ifX` (`cs`) gets Perl's `\newif` stub, `\let\ifX\iffalse` (State.pm:537-545), not the
/// `<ltx:ERROR/>` TeX's reading gives any undefined name (tex.web §370): only where the input it was read from closes
/// it ([`gullet::input_closes_conditional`]) — in a balanced text, before the text's closing brace. Unclosed, the false
/// stub skipped the rest of the file (hep-ex0402009, 2007.00651; empty documents 1909.00903, 2001.00380); stored by an
/// `\edef` whose `\else`/`\fi` are expanded there, from the macro's use on (1809.02037). OD #1269, KPE #1422; repros
/// parameter-conditional/undefined_if_unclosed_*.
pub fn stubs_as_conditional(token: &Token, cs: &str, site: StubSite) -> bool {
  let closed = cs.starts_with("\\if")
    && match site {
      StubSite::Input => gullet::input_closes_conditional(*token, false),
      StubSite::BalancedText => gullet::input_closes_conditional(*token, true),
      StubSite::Held | StubSite::ExpandedOnce => false,
    };
  if closed {
    // (its skip checks the prediction, `Conditional::skip_conditional_body`)
    crate::definition::conditional::note_predicted_closed(*token);
  }
  closed
}

/// Is `token` an undefined name whose Error was raised, which a scan that TeX's `expand` feeds discards (tex.web
/// §370)? Not one that reads as a conditional, which expands.
pub fn is_error_stub(token: &Token) -> bool {
  token.get_catcode().is_active_or_cs()
    && !has_meaning(token)
    && lookup_conditional(token).is_none()
    && (reported_undefined(token).is_some() || lookup_bool("SUPPRESS_UNDEFINED_ERRORS"))
}

/// Does a provide-only load ([`ProvideOnlyGuard`](crate::definition::origin::ProvideOnlyGuard)) decline this definition
/// of `token`? While the guard lives, a binding's definition (`DefinitionOrigin::Binding`, `Fallback` or `Borrowed`:
/// OmniBus and every binding it requires, inst_support's `\author[]{}` and epsf's `\epsfbox` among them) is declined
/// when the name was defined before the guard: defined now in the `\providecommand` sense (latex.ltx `\@ifundefined`: a
/// meaning other than `\relax`, `binding::def::dialect::is_defined_token`), not a fallback guess
/// (`is_fallback_meaning`), and not assigned since the guard began (`provide_only_assigned`: the load's own names,
/// which it may define again — OmniBus's `\keywords{}` before its `\keywords` that also opens `{keywords}`). An
/// environment `\begin{X}`/`\end{X}` counts as defined when `\X` is (latex.ltx `\begin` runs `\X`), and `\end{X}` also
/// when `\endX` is. The binding definers (`def_macro`, `def_primitive`, `def_constructor`, `def_register`,
/// `def_conditional`, `def_environment`, `def_math`) and `Let!` consult it before they assign anything; TeX's own
/// `\def`/`\let` do not, so TeX code run during the load keeps its usual effect (a hook appended to, a scratch macro),
/// nor does the loader's bookkeeping, made at its caller's origin. A macro marked `extends` (it wraps and delegates to
/// the name's current meaning) is not declined.
pub fn provide_only_declines(token: &Token) -> bool {
  use crate::{
    binding::def::dialect::is_defined_token,
    definition::origin::{DefinitionOrigin, current_origin, provide_only},
  };
  if !provide_only()
    || !matches!(
      current_origin(),
      DefinitionOrigin::Binding | DefinitionOrigin::Fallback | DefinitionOrigin::Borrowed
    )
  {
    return false;
  }
  let defined = |token: &Token| {
    is_defined_token(token)
      && !is_fallback_meaning(token)
      && !state!().provide_only_assigned.contains(&meaning_key(token))
  };
  if defined(token) {
    return true;
  }
  token.with_cs_name(|name| {
    let env = |prefix: &str| {
      name
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix('}'))
    };
    if let Some(env) = env("\\begin{") {
      defined(&T_CS!(s!("\\{env}")))
    } else if let Some(env) = env("\\end{") {
      defined(&T_CS!(s!("\\{env}"))) || defined(&T_CS!(s!("\\end{env}")))
    } else {
      false
    }
  })
}

/// "A stand-in's copy provides" (OXIDIZED_DESIGN_DIVERGENCES #731): note this assignment of `token`'s meaning, made
/// while the paper's copy of an author file is read after the binding that stands in for it
/// (`binding::content::read_stand_in_copy`), or while the `\AtEndOfClass`/`\AtEndOfPackage` code it registered runs
/// at the end of that load ([`copy_provides_wrap`]). Every assignment of a meaning goes through here — TeX's `\def`
/// family, `\let`, `\futurelet`, `\chardef` and the `\countdef` family, and the LaTeX declarators (`\newcommand`,
/// `\renewcommand`, `\DeclareRobustCommand`, `\newenvironment`, `\newcounter`, `\newif`, `\newtheorem`, `\newlength`…),
/// at [`install_definition`] and [`assign_meaning`]. One of a name LaTeXML's semantic layer owns
/// (`owned_by_the_semantic_layer`; an environment `{X}` is owned when `\begin{X}`, `\X` or `\endX` is) holds only
/// inside the copy's own code: the binding's meaning is kept aside and put back when the copy's read ends
/// ([`leave_copy_provides_frame`]), so for the document the definition acted as `\providecommand` does, while the
/// copy's load-time logic sees what it defined, as in TeX: aipproc.cls:559 `\ifnum\pageref>0` after its option's
/// `\chardef\pageref` (astro-ph0105128); epl2.cls:1317-1318's `\let\epl@org@bibitem\bibitem` before its `\def\bibitem`,
/// which the epl binding makes too (a kept `\let` would take the binding's wrapper for the original, and `\bibitem`
/// would call itself: 0906.2627, 1102.2776, 1203.4765). Every other assignment stands as TeX makes it: an undefined
/// name (the copy's extras), a raw kernel name, an earlier raw file's or the document's, a stub or borrow. Not while
/// the state is unlocked (a binding's `before`/`after` code, an `AddToMacro!` append), nor for a locked name, which
/// `install_definition` refuses first ([`copy_provides_refuses_locked`]). Each name kept for the binding is logged
/// once per copy, at Info.
pub fn note_copy_provides_assignment(token: &Token) {
  let id = crate::definition::origin::copy_provides();
  if id == 0 || state_is_unlocked() || !matches!(token.get_catcode(), Catcode::CS | Catcode::ACTIVE)
  {
    return;
  }
  let key = meaning_key(token);
  let Some(at) = state!()
    .copy_provides_frames
    .iter()
    .rposition(|frame| frame.id == id && !frame.repeat)
  else {
    return;
  };
  if state!().copy_provides_frames[at].kept_keys.contains(&key) {
    return;
  }
  // (a name whose earlier assignment in the copy's code stood is the copy's: `\let\refname\relax` then
  // `\newcommand\refname{…}`, as LaTeX's `\newcommand` finds a `\relax` name definable)
  if state!().copy_provides_frames[at].assigned.contains(&key) {
    return;
  }
  // (a counter's representation and reset list are owned only when the stand-in binding's own load, not the base class
  // it loads, assigned them: `counter_part`, `binding_owns_of_counter`)
  // (an environment's names are provided or declined together: once the copy's code redefined one the binding owns —
  // its `\begin{X}`, kept aside — the others it defines next are kept too, though the name it redefined now carries
  // the copy's meaning; cimart.cls:295-315's `\newtheorem{theorem}[definition]` under OmniBus's `{theorem}` left the
  // binding's `\begin{theorem}` with the copy's `\end{theorem}`, a group open at the document's end: 2412.00032,
  // 2408.07575's `{example}`)
  let pair_kept = token.with_cs_name(|name| {
    environment_names(name).iter().any(|other| {
      state!().copy_provides_frames[at]
        .kept_keys
        .contains(&meaning_key(&T_CS!(other.as_str())))
    })
  });
  let owned = if copy_keeps_environment_name(token, at) {
    note_copy_environment_opener(token, at);
    false
  } else if let Some(ctr) = token.with_cs_name(counter_part) {
    binding_owns_of_counter(token, &ctr)
  } else if unowned_text_default(token)
    || base_class_name_made_relax(token)
    || token.with_cs_name(is_expl3_variable)
  {
    false
  } else {
    // (not by its macro partner alone: plain's `\endgroup` does not make a copy's `\group` LaTeXML's)
    let environment = |name: &str| name.starts_with("\\begin{") || name.starts_with("\\end{");
    pair_kept
      || owned_by_the_semantic_layer(token)
      || token.with_cs_name(|name| {
        environment_names(name)
          .iter()
          .filter(|other| environment(name) || environment(other))
          .any(|other| owned_by_the_semantic_layer(&T_CS!(other.as_str())))
      })
  };
  if !owned {
    state_mut!().copy_provides_frames[at].assigned.insert(key);
    return;
  }
  let binding = lookup_meaning(token).unwrap_or(Stored::None);
  let mut state = state_mut!();
  let frame = &mut state.copy_provides_frames[at];
  frame.kept.push((key, binding));
  frame.kept_keys.insert(key);
}

/// The stand-in binding gives `token` over to the copy read after it: what the copy makes of it stands, as in TeX
/// ([`note_copy_provides_assignment`]). For a state of the page the binding only guessed (`\if@twocolumn`), not a command.
pub fn leave_to_copy(token: &Token) {
  let key = meaning_key(token);
  let mut state = state_mut!();
  state.stand_in_meanings.remove(&key);
  state.binding_lets.remove(&key);
}

/// Is `token` a name the stand-in binding's base class assigned (`State::stand_in_base_defaults`) that a file since
/// made `\relax` — a raw base class the copy loads: `\let\figurename\relax` before the copy's
/// `\newcommand\figurename{Fig}`? LaTeX finds a `\relax` name undefined (`\newcommand`, `\@ifundefined`), so the copy's
/// definition stands, as in TeX.
fn base_class_name_made_relax(token: &Token) -> bool {
  state!()
    .stand_in_base_defaults
    .contains(&meaning_key(token))
    && lookup_meaning(token)
      .is_some_and(|meaning| Some(meaning) == lookup_meaning(&crate::token::TOKEN_RELAX))
}

/// Does a stand-in's copy, read or running its hook now ([`note_copy_provides_assignment`]), redefine the locked
/// `token`? Then the lock refuses it as for any file, but keeps no record of it — no `\lx@dropped@<name>` body for
/// the binding to run in a gap, no `<cs>:redefined` for it to yield to, no default or signature (the records of a raw
/// class taking over a locked command, OXIDIZED_DESIGN #265, #500): the binding stands in for this very file, so the
/// copy takes nothing over. Logged once per copy, at Info, as a redefinition of an owned name is.
pub fn copy_provides_refuses_locked(token: &Token) -> bool {
  let id = crate::definition::origin::copy_provides();
  if id == 0 {
    return false;
  }
  let key = meaning_key(token);
  let mut state = state_mut!();
  if let Some(copy) = state.copy_provides_copies.get_mut(id as usize - 1)
    && copy.declined.insert(key)
  {
    let file = copy.file.clone();
    drop(state);
    let name = token.with_cs_name(ToString::to_string);
    Info!(
      "provide",
      name,
      s!("{name} keeps LaTeXML's locked definition: the paper's {file} redefines it")
    );
  }
  true
}

/// Does a stand-in's copy, read now ([`note_copy_provides_assignment`]), save `source` again into `token` — `\let
/// \token\source` — where `token` already holds an earlier meaning of `source` (its definition is a `\let` copy made
/// under `source`'s name, `definition_cs`) that the stand-in binding's load assigned, and `source` has been redefined
/// since — by the binding, the copy's read not having assigned `source` itself — to a meaning that reaches `token`
/// (`meaning_reaches`), so that the `\let` would make it call itself? Then the
/// `\let` is declined, in the copy's code too: `token` keeps the meaning TeX gives it, `source` before the redefinition. The binding (or a file it read) made the very save-and-wrap the copy makes — `\let\org\X`, then
/// `\X` redefined to call `\org` —, and saving the wrapper into `\org` makes `\X` call itself: myjmlr.cls and
/// jmlr_mod.cls (renamed jmlr.cls copies routed to the jmlr binding, whose jmlrutils.sty made the same wrap) run
/// `\let\jmlr@org@newtheorem\newtheorem` (jmlr.cls:753-754) before their own `\newtheorem{example}`, which looped to
/// the timeout (1506.02582, 2304.14217; OXIDIZED_DESIGN_DIVERGENCES #731 rule 2, the epl2.cls `\let\epl@org@bibitem`
/// case met in the copy's own code). Logged once per copy, at Info.
pub fn copy_provides_keeps_saved_meaning(token: &Token, source: &Token, meaning: &Stored) -> bool {
  let id = crate::definition::origin::copy_provides();
  if id == 0
    || state_is_unlocked()
    || !matches!(token.get_catcode(), Catcode::CS | Catcode::ACTIVE)
    || token == source
  {
    return false;
  }
  let key = meaning_key(token);
  if !state!().stand_in_meanings.contains(&key) {
    return false;
  }
  let Some(saved) = lookup_meaning(token) else {
    return false;
  };
  if definition_cs(&saved) != Some(*source) || same_meaning(&saved, meaning) {
    return false;
  }
  // (only while `source` still holds the binding's meaning — the copy's read has not assigned it — and only a `\let`
  // that would make that wrapper call itself, `source`'s meaning reaching `token`: pgf's scratch
  // `\let\pgfutil@reserved@c\pgfutil@reserved@b`, which `\usetikzlibrary` runs while the copy is read right after its
  // own `\def\pgfutil@reserved@b`, is no save-and-wrap — declining it lost 2207.07492's sn-jnl.cls:303
  // `\usetikzlibrary{snakes}`, and where `@b`'s loop body names `@c` it left pgf's recursion spinning to the timeout,
  // 2101.08181's lmcs.cls copy)
  let reassigned_by_the_copy = state!()
    .copy_provides_frames
    .iter()
    .rev()
    .find(|frame| frame.id == id && !frame.repeat)
    .is_some_and(|frame| frame.assigned.contains(&meaning_key(source)));
  if reassigned_by_the_copy || !meaning_reaches(meaning, key) {
    return false;
  }
  let mut state = state_mut!();
  if let Some(copy) = state.copy_provides_copies.get_mut(id as usize - 1)
    && copy.declined.insert(key)
  {
    let file = copy.file.clone();
    drop(state);
    let name = token.with_cs_name(ToString::to_string);
    let source_name = source.with_cs_name(ToString::to_string);
    Info!(
      "provide",
      name,
      s!(
        "{name} keeps its saved {source_name}: the paper's {file} saves {source_name} again after its binding \
         redefined it"
      )
    );
  }
  true
}

/// Does the macro `meaning` reach the name `key` — `key` in its body, or in the body of a macro its body names, and so
/// on — so that `\let\<key>` to it would make it call itself? A breadth-first walk over macro bodies, each name visited
/// once, up to [`MEANING_REACH_LIMIT`] names (beyond it, no: the wrapper the walk looks for calls its saved command
/// within a step or two — jmlrutils.sty:466-494's `\newtheorem` → `\jmlr@newtheorem` → `\jmlr@org@newtheorem`,
/// epl2.cls's `\bibitem` → `\epl@org@bibitem`).
fn meaning_reaches(meaning: &Stored, key: SymStr) -> bool {
  let mut seen: HashSet<SymStr> = HashSet::default();
  let mut pending: VecDeque<Stored> = VecDeque::from([meaning.clone()]);
  while let Some(current) = pending.pop_front() {
    let Stored::Expandable(defn) = current else {
      continue;
    };
    let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
      continue;
    };
    for t in body.unlist_ref().iter() {
      if !matches!(t.get_catcode(), Catcode::CS | Catcode::ACTIVE) {
        continue;
      }
      let name = meaning_key(t);
      if name == key {
        return true;
      }
      if seen.len() >= MEANING_REACH_LIMIT {
        return false;
      }
      if seen.insert(name)
        && let Some(next) = lookup_meaning(t)
      {
        pending.push_back(next);
      }
    }
  }
  false
}

/// How many names [`meaning_reaches`] visits at most.
const MEANING_REACH_LIMIT: usize = 256;

/// Does a stand-in's copy, read now ([`note_copy_provides_assignment`]), (re)declare or renumber the counter `ctr` the
/// stand-in binding's own load declared or numbered (its `\c@<ctr>` assigned by it, not by the base class it loads:
/// `binding_owns_of_counter`, or the `\the<ctr>` of a counter that exists: `\newcounter`, `\numberwithin`,
/// `\@addtoreset`, `\counterwithin`)? Then the counter keeps the binding's numbering: its reset list is the binding's, as
/// its `\the<ctr>` is. Any other counter is the copy's, declared for real (`new_counter` suspends the copy's
/// provides-mode for it): the kernel's `equation` with the pool's article `\theequation` — as article.cls's defaults
/// yield to the real class's own: jheppub.sty:313-314
/// `\renewcommand\theequation{\thesection.\arabic{equation}}` and `\numberwithin{equation}{section}` number (2.1) as its
/// PDF does (2112.14648, 2607.20603) — and a counter the binding only has a `\the<ctr>` for, OmniBus's `\thechapter`
/// autoload stub: WileyNJDv5.cls:5728 and MRM.cls:2160 `\newcounter{chapter}[part]`, ws-rv9x6.cls:399
/// `\newcounter{chapter}` (2301.03442: declined, `\c@chapter` was "not a register"). Logged once per copy, at Info.
pub fn copy_provides_keeps_counter(ctr: &str) -> bool {
  let id = crate::definition::origin::copy_provides();
  if id == 0 || state_is_unlocked() {
    return false;
  }
  let counter = T_CS!(s!("\\c@{ctr}"));
  // (a `\the<ctr>` numbers a counter that exists — the kernel's `equation` — not one it only stands for: OmniBus's
  // `\thechapter` autoload stub with no `\c@chapter`)
  let exists = lookup_meaning(&counter).is_some_and(|meaning| !matches!(meaning, Stored::None));
  let owned = |token: &Token| binding_owns_of_counter(token, ctr);
  if !owned(&counter) && !(exists && owned(&T_CS!(s!("\\the{ctr}")))) {
    return false;
  }
  let key = meaning_key(&counter);
  let mut state = state_mut!();
  if let Some(copy) = state.copy_provides_copies.get_mut(id as usize - 1)
    && copy.declined.insert(key)
  {
    let file = copy.file.clone();
    drop(state);
    Info!(
      "provide",
      ctr,
      s!("Counter {ctr} keeps LaTeXML's numbering: the paper's {file} redeclares or renumbers it")
    );
  }
  true
}

/// Is `name` an expl3 variable (interface3 1.1: `\l_…`, `\g_…`)? It holds its module's data, which a command the copy
/// calls changes for good: `\DeclareSIUnit{\ppm}{ppm}` adds to `\l_siunitx_unit_symbolic_seq` (2606.11947).
fn is_expl3_variable(name: &str) -> bool { name.starts_with("\\l_") || name.starts_with("\\g_") }

/// The counter whose representation or reset list `name` is — `\the<ctr>`, `\p@<ctr>`, `\cl@<ctr>` of a counter
/// `\c@<ctr>` — for [`note_copy_provides_assignment`] and [`copy_provides_keeps_counter`].
fn counter_part(name: &str) -> Option<String> {
  let ctr = name
    .strip_prefix("\\the")
    .or_else(|| name.strip_prefix("\\p@"))
    .or_else(|| name.strip_prefix("\\cl@"))?;
  if ctr.is_empty() {
    return None;
  }
  matches!(
    lookup_meaning(&T_CS!(s!("\\c@{ctr}"))),
    Some(Stored::Register(_))
  )
  .then(|| ctr.to_string())
}

/// Keep a stand-in copy's own title page (`\maketitle`, `\@maketitle`), defined while it is read
/// ([`install_definition`], `\newcommand`'s refusal), whether the binding's lock refuses it or the overlay holds it:
/// what it prints decides which of the copy's setter defaults the document shows (`frontmatter_stores::copy_title_page_prints`,
/// latexml_engine). Its `\appendix` too, for [`copy_own_appendix`].
pub fn note_copy_provides_title_page(token: &Token, body: &Tokens) {
  let id = crate::definition::origin::copy_provides();
  if id == 0 || !matches!(token.get_catcode(), Catcode::CS) {
    return;
  }
  if token.with_cs_name(|name| name == "\\appendix") {
    note_refused_by_copy(token, body);
    return;
  }
  if !token.with_cs_name(|name| matches!(name, "\\maketitle" | "\\@maketitle")) {
    return;
  }
  if let Some(copy) = state_mut!().copy_provides_copies.get_mut(id as usize - 1) {
    copy.title_page.push(body.clone());
    if token.with_cs_name(|name| name == "\\maketitle") {
      copy.maketitle = Some(body.clone());
    }
  }
}

/// Keep the body of a `\newcommand` of the copy read now that LaTeXML's definition refuses ([`copy_own_body`]).
pub fn note_refused_by_copy(token: &Token, body: &Tokens) {
  let id = crate::definition::origin::copy_provides();
  let key = meaning_key(token);
  if id != 0
    && let Some(copy) = state_mut!().copy_provides_copies.get_mut(id as usize - 1)
  {
    copy.refused.insert(key, body.clone());
  }
}

/// The latest stand-in copy's own `\maketitle` body ([`note_copy_provides_title_page`]), with the copy's number
/// ([`new_copy_provides_record`]) and file: the `\maketitle` pdflatex runs where the binding keeps LaTeXML's (spconf.sty's,
/// 2110.09738; latexml_engine `latex_constructs::class_maketitle_in_force`).
pub fn copy_provides_maketitle() -> Option<(u32, String, Tokens)> {
  state!()
    .copy_provides_copies
    .iter()
    .enumerate()
    .rev()
    .find_map(|(index, copy)| {
      (copy.maketitle.clone()).map(|body| (index as u32 + 1, copy.file.clone(), body))
    })
}

/// The number the next stand-in copy gets ([`new_copy_provides_record`]).
pub fn next_copy_provides_id() -> u32 { state!().copy_provides_copies.len() as u32 + 1 }

/// The `\maketitle` body ([`note_copy_provides_title_page`]) of the first stand-in copy of `file` numbered `from` or
/// later, with its number.
pub fn copy_provides_maketitle_of(file: &str, from: u32) -> Option<(u32, Tokens)> {
  state!()
    .copy_provides_copies
    .iter()
    .enumerate()
    .skip(from.saturating_sub(1) as usize)
    .find(|(_, copy)| copy.file == file)
    .and_then(|(index, copy)| copy.maketitle.clone().map(|body| (index as u32 + 1, body)))
}

/// What [`watch_meanings`]' selection says of a name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WatchedName {
  No,
  Yes,
  /// Watched, its `\relax` being what a `\csname` leaves on a name not yet defined rather than a meaning of its own.
  RelaxIsUnset,
}

/// A selection of names for [`watch_meanings`]. Asked of every assignment a document or a raw file makes, so the bytes after a
/// name's backslash that `select` can take are the only cost of any other name: 1 of 3 at the second, one at the third.
#[derive(Clone, Copy)]
pub struct MeaningWatch {
  pub second_byte: [u8; 3],
  pub third_byte:  u8,
  pub select:      fn(&str) -> WatchedName,
}

impl MeaningWatch {
  #[inline]
  fn may_take(&self, second: u8, third: u8) -> bool {
    third == self.third_byte && self.second_byte.contains(&second)
  }
}

/// Watch the meanings of the control sequences whose names `select` takes, from now on: any later assignment by a document,
/// a raw file or a format file that changes the standing meaning of one, however local, is seen by
/// [`watched_meaning_changed`] for the rest of the conversion; a new name has none to change. A native path that stands for a family of macros answers only while they are what it ports, at
/// the cost of a test by two bytes per such assignment and none per use (latexml_engine `l3fp_native`).
pub fn watch_meanings(select: MeaningWatch) {
  let mut state = state_mut!();
  state.meaning_watch = Some(select);
  state.watched_meaning_changed = None;
}

/// Has a meaning [`watch_meanings`] watches changed? The first that did.
pub fn watched_meaning_changed() -> Option<SymStr> { state!().watched_meaning_changed }

/// Would [`note_setter_call`] observe a call of `cs`? Without the observation, for a native reader that declines such a
/// call to whoever then makes it.
pub fn setter_call_is_observed(cs: &Token) -> bool {
  crate::definition::origin::copy_default_watch()
    && crate::definition::origin::copy_provides() == 0
    && state!().watched_setters.contains(&meaning_key(cs))
}

/// Observe the calls of the setters `names` ([`State::watched_setters`]).
pub fn watch_setters(names: &[&str]) {
  let keys: Vec<SymStr> = names.iter().map(|name| meaning_key(&T_CS!(name))).collect();
  state_mut!().watched_setters.extend(keys);
}

/// A macro `cs` is called (`Expandable::invoke`, while [`crate::definition::origin::setter_watch`]): a watched setter
/// called outside a stand-in copy's read is the document's (or its binding's) call, `<cs>:called`, whatever its
/// arguments — `\author{}` as much as `\author{Jane Doe}`, which a binding's accumulating `\author` (inst_support's)
/// does not queue nor clear.
pub fn note_setter_call(cs: &Token) {
  if setter_call_is_observed(cs) {
    assign_value(
      &cs.with_cs_name(|name| s!("{name}:called")),
      true,
      Some(Scope::Global),
    );
  }
}

/// A call of one of LaTeXML's own macros (a binding's or the kernel's) that read its arguments from the document's own
/// text ([`note_document_call`]): the title-page check's second source.
#[derive(Debug, Clone)]
pub struct DocumentCall {
  /// the macro called
  pub cs:   Token,
  /// its arguments as read, kept once: every entry made inside the call shares them ([`claim_open_document_calls`])
  pub args: CallArguments,
  /// the input after its arguments: its expansion is read before it (open while [`gullet::input_unread_since`])
  mark:     gullet::InputMark,
  /// the entry queued inside it first, by the title-page check's count ([`claim_open_document_calls`])
  claimed:  Option<usize>,
}

/// The arguments a [`DocumentCall`] read, shared by the entries made inside it.
pub type CallArguments = Rc<[DocumentArgument]>;

/// An argument a [`DocumentCall`] read.
#[derive(Debug, Clone)]
pub struct DocumentArgument {
  /// its parameter's number (`#n`)
  pub number:   usize,
  /// its parameter is optional
  pub optional: bool,
  /// the call's body names it (`#n`), or its use is unknown (a closure's): it is handed on; or the macro is the kernel's,
  /// whose drop is TeX's own, or the binding declares it dropped by design (`Expandable::dropped_by_design`): no loss
  pub used:     bool,
  /// the tokens read
  pub tokens:   Tokens,
}

thread_local! {
  /// The document calls whose expansions are still being read ([`note_document_call`]), innermost last.
  static DOCUMENT_CALLS: RefCell<Vec<DocumentCall>> = const { RefCell::new(Vec::new()) };
}

/// A macro of LaTeXML's own read its arguments `args` from the document's text (`Expandable::invoke`, while
/// [`crate::definition::origin::document_call_watch`]): kept while its expansion is read, the calls whose expansions
/// ended dropped. An argument-less call is not kept.
pub fn note_document_call(cs: Token, args: Vec<DocumentArgument>) {
  DOCUMENT_CALLS.with(|calls| {
    let mut calls = calls.borrow_mut();
    calls.retain(|call| gullet::input_unread_since(&call.mark));
    if args.iter().any(|arg| !arg.tokens.is_empty()) {
      calls.push(DocumentCall {
        cs,
        args: args.into(),
        mark: gullet::input_mark(),
        claimed: None,
      });
    }
  });
}

/// The document calls whose expansions are being read now ([`note_document_call`]), for an entry `claimer` the
/// frontmatter API queues inside them (latexml_engine `title_page_check::note_frontmatter_entry`): `None` when there are
/// none, else the claimer of the outermost (the entry an earlier one inside the same call made, or `claimer`), those no
/// entry claimed before, outermost first, now `claimer`'s, and the arguments of them all — shared, not copied: an
/// `\author` of 3,000 names joined by `\and` makes 3,000 entries inside one call.
pub fn claim_open_document_calls(
  claimer: usize,
) -> Option<(usize, Vec<DocumentCall>, Vec<CallArguments>)> {
  DOCUMENT_CALLS.with(|calls| {
    let mut calls = calls.borrow_mut();
    calls.retain(|call| gullet::input_unread_since(&call.mark));
    let outermost = calls.first()?.claimed.unwrap_or(claimer);
    let arguments = calls.iter().map(|call| Rc::clone(&call.args)).collect();
    let mut claimed = Vec::new();
    for call in calls.iter_mut().filter(|call| call.claimed.is_none()) {
      call.claimed = Some(claimer);
      claimed.push(call.clone());
    }
    Some((outermost, claimed, arguments))
  })
}

/// A call of a setter a raw class or a raw file of the document's own directory made ([`note_store_call`]).
#[derive(Debug, Clone)]
pub struct StoreCall {
  /// the setter
  pub cs:     Token,
  /// a later call of it replaces this one, the stores it writes
  /// ([`crate::definition::expandable::StoredParameters`])
  pub stored: expandable::StoredParameters,
  /// the arguments it writes into a store
  pub args:   Vec<Tokens>,
  /// those of them optional or in brackets: a store's key or label far more often than its text
  pub keys:   Vec<Tokens>,
}

/// What [`take_store_calls`] gives: the setter calls kept, and what the bound left out.
#[derive(Debug, Default)]
pub struct StoreCalls {
  /// the calls, in order
  pub calls:           Vec<StoreCall>,
  /// how many calls [`STORE_CALLS_KEPT`] left out
  pub dropped:         usize,
  /// the setters of those, the first few, each once
  pub dropped_setters: Vec<Token>,
}

/// The most setter calls kept ([`note_store_call`]): a document whose own style's setter is called thousands of times
/// before its title page keeps the first ones; what the check digests stays bounded.
pub const STORE_CALLS_KEPT: usize = 512;

/// How many setters of the calls left out [`StoreCalls::dropped_setters`] names.
const DROPPED_SETTERS_NAMED: usize = 8;

thread_local! {
  /// The setter calls the document's text made before its title page ([`note_store_call`]).
  static STORE_CALLS: RefCell<StoreCalls> = RefCell::new(StoreCalls::default());
}

/// A setter a raw class or a raw file of the document's own directory made was called while the document's text is read
/// (`Expandable::invoke`, while [`crate::definition::origin::store_call_watch`]): its stored arguments `args`, and those
/// `keys` optional or in brackets, kept for the title-page check's third source (latexml_engine
/// `title_page_check::digest_raw_setter_calls`); a replacing setter's earlier call is superseded by this one, as its store is.
pub fn note_store_call(
  cs: Token,
  stored: &expandable::StoredParameters,
  args: Vec<Tokens>,
  keys: Vec<Tokens>,
) {
  STORE_CALLS.with(|calls| {
    let mut calls = calls.borrow_mut();
    if stored.replaces {
      calls.calls.retain(|call| call.cs != cs);
    }
    if args.is_empty() && keys.is_empty() {
      return;
    }
    if calls.calls.len() < STORE_CALLS_KEPT {
      calls.calls.push(StoreCall {
        cs,
        stored: stored.clone(),
        args,
        keys,
      });
    } else {
      calls.dropped += 1;
      if calls.dropped_setters.len() < DROPPED_SETTERS_NAMED && !calls.dropped_setters.contains(&cs)
      {
        calls.dropped_setters.push(cs);
      }
    }
  });
}

/// The setter calls kept ([`note_store_call`]), taken: none are left, a new conversion's or after a title page's.
pub fn take_store_calls() -> StoreCalls {
  STORE_CALLS.with(|calls| std::mem::take(&mut *calls.borrow_mut()))
}

/// Does the control sequence `cs` mean a token register (`\newtoks`, `\toks@`)?
pub fn is_token_register(cs: &Token) -> bool {
  use crate::definition::register::RegisterType;
  with_meaning(cs, |meaning| match meaning {
    Some(Stored::Register(register)) => matches!(register.register_type, RegisterType::Tokens),
    _ => false,
  })
}

thread_local! {
  /// The arguments binding macros dropped while the watch was on ([`note_dropped_argument`]).
  static DROPPED_ARGUMENTS: RefCell<Vec<DroppedArgument>> = const { RefCell::new(Vec::new()) };
}

/// An argument a macro dropped, which the title-page check digests itself ([`note_dropped_argument`]; latexml_engine
/// `title_page_check::never_digested`).
#[derive(Debug, Clone)]
pub struct DroppedArgument {
  /// the macro that dropped it
  pub cs:     Token,
  /// its parameter's number (`#n`)
  pub number: usize,
  /// the tokens read
  pub tokens: Tokens,
}

/// A binding's macro `cs` dropped its required argument `argument` — its token body never names it, nor does the
/// binding declare it dropped by design (`Expandable::dropped_by_design`) — while a frontmatter entry the document gave
/// is digested (`Expandable::invoke`, while [`crate::definition::origin::dropped_argument_watch`]): kept for the
/// title-page check (latexml_engine `title_page_check`, jmlr's `\titletag`). A blank argument is not kept.
pub fn note_dropped_argument(cs: Token, argument: &DocumentArgument) {
  if argument.tokens.unlist_ref().iter().any(|token| {
    !matches!(
      token.get_catcode(),
      Catcode::SPACE | Catcode::BEGIN | Catcode::END
    )
  }) {
    DROPPED_ARGUMENTS.with(|dropped| {
      dropped.borrow_mut().push(DroppedArgument {
        cs,
        number: argument.number,
        tokens: argument.tokens.clone(),
      })
    });
  }
}

/// The arguments binding macros dropped ([`note_dropped_argument`]) since the count `from`, taken; with `from` the
/// count before them, for a nested watch.
pub fn take_dropped_arguments(from: usize) -> Vec<DroppedArgument> {
  DROPPED_ARGUMENTS.with(|dropped| {
    let mut dropped = dropped.borrow_mut();
    let from = from.min(dropped.len());
    dropped.split_off(from)
  })
}

/// How many arguments binding macros dropped so far ([`note_dropped_argument`]): a watch's start.
pub fn dropped_argument_count() -> usize {
  DROPPED_ARGUMENTS.with(|dropped| dropped.borrow().len())
}

/// Forget the document calls ([`note_document_call`]): a conversion's start.
pub fn reset_document_calls() {
  DOCUMENT_CALLS.with(|calls| calls.borrow_mut().clear());
  DROPPED_ARGUMENTS.with(|dropped| dropped.borrow_mut().clear());
}

/// Was the watched setter `cs` called outside a stand-in copy's read ([`note_setter_call`])?
pub fn setter_called(cs: &Token) -> bool {
  lookup_bool(&cs.with_cs_name(|name| s!("{name}:called")))
}

/// The title pages stand-in copies defined ([`note_copy_provides_title_page`]), each with its copy's number, for
/// `frontmatter_stores::copy_title_page_prints` (latexml_engine).
pub fn copy_provides_title_pages() -> Vec<(u32, Tokens)> {
  state!()
    .copy_provides_copies
    .iter()
    .enumerate()
    .flat_map(|(index, copy)| {
      copy
        .title_page
        .iter()
        .map(move |body| (index as u32 + 1, body.clone()))
    })
    .collect()
}

/// Copy `id`'s own version of the name `token` the binding owns, kept in its overlay while the binding's meaning is in
/// force ([`note_copy_provides_assignment`]).
pub fn copy_provides_overlaid_meaning(id: u32, token: &Token) -> Option<Stored> {
  state!()
    .copy_provides_copies
    .get((id as usize).checked_sub(1)?)
    .and_then(|copy| copy.overlay.get(&meaning_key(token)).cloned())
}

/// Begin a frame of copy `id`'s provides-mode ([`crate::definition::origin::enter_copy_provides`]; `0` suspends the mode for
/// a file the copy loads, a repeat of the mode in force adds nothing): the copy's own definitions of names the binding
/// owns, kept from its earlier read or hooks, are in force again for its code, the meanings they replace kept aside.
pub fn enter_copy_provides_frame(id: u32, previous: u32) {
  let mut kept = Vec::new();
  let mut kept_keys = rustc_hash::FxHashSet::default();
  if id != 0 && id != previous {
    let overlay: Vec<(SymStr, Stored)> = state!()
      .copy_provides_copies
      .get(id as usize - 1)
      .map(|copy| copy.overlay.iter().map(|(k, v)| (*k, v.clone())).collect())
      .unwrap_or_default();
    for (key, meaning) in overlay {
      let current = meaning_by_key(key);
      kept.push((key, current));
      kept_keys.insert(key);
      state_mut!().assign_internal(TableName::Meaning, key, meaning, Some(Scope::Global));
    }
  }
  state_mut!().copy_provides_frames.push(CopyProvidesFrame {
    id,
    repeat: id == previous,
    kept,
    kept_keys,
    assigned: rustc_hash::FxHashSet::default(),
    opener: None,
  });
}

/// End the frame [`enter_copy_provides_frame`] began: each name the copy's code redefined, and the binding owns, takes
/// back the meaning kept aside, and the copy's own is kept for its next frame (a hook it registered).
pub fn leave_copy_provides_frame() {
  let Some(frame) = state_mut!().copy_provides_frames.pop() else {
    return;
  };
  if frame.id == 0 || frame.repeat {
    return;
  }
  let mut frame = frame;
  copy_text_names_stand(&mut frame);
  copy_number_forms_stand(&mut frame);
  // (a copy whose `\<env>` is the file's own, as the binding declared it, leaves the binding's: TeX Live's
  // longtable.sty shipped beside the paper; one that changed it keeps its own)
  if let Some((key, binding, stock)) = frame.opener.take()
    && stock.contains(&meaning_by_key(key))
  {
    frame.assigned.remove(&key);
    frame.kept_keys.insert(key);
    frame.kept.push((key, binding));
  }
  // A name the copy `\let` to its own version of a name the binding owns takes the binding's back with it:
  // emulateapj5.sty:386 defines `\keywords`, :394 `\let\subjectheadings=\keywords`, and the document's
  // `\subjectheadings` made the class's "Subject headings:" paragraph where the binding makes `<keywords>`
  // (astro-ph0011001). Kept in the copy's overlay with the rest, for its hooks. Only a definition the copy made under
  // the kept name itself: a kept flag the copy `\let` to `\iftrue` shares that object with every other true flag
  // (elife.cls:336-337's `\ifstre@msuppinfoopen`, newfile.sty:91: 2303.08822).
  let replaced: Vec<(Stored, Stored)> = frame
    .kept
    .iter()
    .map(|(key, kept)| (*key, meaning_by_key(*key), kept.clone()))
    .filter(|(key, copys, kept)| {
      !same_meaning(copys, kept) && definition_cs(copys).is_some_and(|cs| meaning_key(&cs) == *key)
    })
    .map(|(_, copys, kept)| (copys, kept))
    .collect();
  if !replaced.is_empty() {
    for key in &frame.assigned {
      let current = meaning_by_key(*key);
      if let Some((_, kept)) = replaced
        .iter()
        .find(|(copys, _)| same_meaning(copys, &current))
      {
        let mut state = state_mut!();
        if let Some(copy) = state.copy_provides_copies.get_mut(frame.id as usize - 1) {
          copy.overlay.insert(*key, current);
        }
        state.assign_internal(TableName::Meaning, *key, kept.clone(), Some(Scope::Global));
      }
    }
  }
  if let Some(copy) = state_mut!()
    .copy_provides_copies
    .get_mut(frame.id as usize - 1)
  {
    copy.given.extend(frame.assigned);
  }
  for (key, kept) in frame.kept.into_iter().rev() {
    let copys = meaning_by_key(key);
    // (a name the copy's code left as it found it — the kernel's `\protected@edef` lets `\protect` aside and back —
    // was not redefined: nothing to log)
    let redefined = !same_meaning(&copys, &kept);
    let mut state = state_mut!();
    let mut logged = None;
    if let Some(copy) = state.copy_provides_copies.get_mut(frame.id as usize - 1) {
      if redefined && copy.declined.insert(key) {
        logged = Some(copy.file.clone());
      }
      if redefined {
        copy.restored.insert(key, kept.clone());
      }
      copy.overlay.insert(key, copys);
    }
    state.assign_internal(TableName::Meaning, key, kept, Some(Scope::Global));
    drop(state);
    if let Some(file) = logged {
      let name = arena::to_string(key);
      Info!(
        "provide",
        name,
        s!(
          "{name} keeps LaTeXML's definition: the paper's {file} redefines it for its own code only"
        )
      );
    }
  }
}

/// Are `a` and `b` the same meaning: the same definition object (a `\let` copies the object), or equal otherwise?
fn same_meaning(a: &Stored, b: &Stored) -> bool {
  match (a, b) {
    (Stored::Expandable(x), Stored::Expandable(y)) => Rc::ptr_eq(x, y),
    (Stored::Constructor(x), Stored::Constructor(y)) => Rc::ptr_eq(x, y),
    (Stored::Primitive(x), Stored::Primitive(y)) => Rc::ptr_eq(x, y),
    (Stored::MathPrimitive(x), Stored::MathPrimitive(y)) => Rc::ptr_eq(x, y),
    (Stored::Conditional(x), Stored::Conditional(y)) => Rc::ptr_eq(x, y),
    (Stored::Register(x), Stored::Register(y)) => Rc::ptr_eq(x, y),
    (Stored::Token(x), Stored::Token(y)) => x == y,
    (Stored::None, Stored::None) => true,
    _ => false,
  }
}

/// The meaning bound to `key` (a [`meaning_key`]), `Stored::None` when there is none.
fn meaning_by_key(key: SymStr) -> Stored {
  state!()
    .meaning
    .get(&key)
    .and_then(|entry| entry.front().cloned())
    .unwrap_or(Stored::None)
}

/// A routed copy's definitions of the declared text names (OXIDIZED_DESIGN_DIVERGENCES #731 rule 14,
/// [`copy_text_name_declared`]) that read as text ([`copy_text_refusal`]) stand for the document when its read ends,
/// as the real class's: they leave `frame`'s kept names, which the binding's meanings replace. Decided on the copy's
/// own meanings, before any is put back, so `\let\refname\relax` then `\newcommand\refname{…}` is the copy's last.
/// Logged once per name, at Info.
fn copy_text_names_stand(frame: &mut CopyProvidesFrame) {
  let file = {
    let state = state!();
    match state.copy_provides_copies.get(frame.id as usize - 1) {
      Some(copy) if copy.routed => copy.file.clone(),
      _ => return,
    }
  };
  let mut standing = Vec::new();
  for (key, kept) in &frame.kept {
    let name = arena::to_string(*key);
    let copys = meaning_by_key(*key);
    if same_meaning(&copys, kept) || !copy_text_name_declared_as(&name) {
      continue;
    }
    match copy_text_refusal(&copys) {
      None => {
        standing.push(*key);
        Info!(
          "provide",
          name,
          s!("{name} takes the paper's {file} definition: a text name its binding declares")
        );
      },
      Some(refused) => {
        // (one Info per name, when it is first declined — the check runs again at each frame the copy's read leaves
        // — and not the general one of `leave_copy_provides_frame`)
        let first = state_mut!()
          .copy_provides_copies
          .get_mut(frame.id as usize - 1)
          .is_some_and(|copy| copy.declined.insert(*key));
        if first {
          Info!(
            "provide",
            name,
            s!(
              "{name} keeps LaTeXML's definition: the paper's {file} defines this text name as more than text \
               ({refused})"
            )
          );
        }
      },
    }
  }
  frame.kept.retain(|(key, _)| !standing.contains(key));
  for key in standing {
    frame.kept_keys.remove(&key);
  }
}

/// The forms of a number (`\the<ctr>`) and of a reference to it (`\p@<ctr>`) that the copy states and TeX Live's original
/// does not stand, as in TeX (jasatex.cls:5142, 1207.5618; OXIDIZED_DESIGN_DIVERGENCES #1560), with all it makes of one that stands
/// (its `\AtEndOfClass` code, a frame of its own), but a list's ([`is_number_form`]).
fn copy_number_forms_stand(frame: &mut CopyProvidesFrame) {
  use crate::binding::own_file::{copy_and_original, gives_form, unspaced};
  let Some((file, binding, given)) = state!()
    .copy_provides_copies
    .get(frame.id as usize - 1)
    .map(|copy| (copy.file.clone(), copy.binding.clone(), copy.given.clone()))
  else {
    return;
  };
  let mut texts: Option<Option<(String, String)>> = None;
  let mut standing = Vec::new();
  for (key, _) in &frame.kept {
    let name = arena::to_string(*key);
    if !is_number_form(&T_CS!(&name)) {
      continue;
    }
    let Stored::Expandable(copys) = meaning_by_key(*key) else {
      continue;
    };
    let empty = Tokens::default();
    let body = match copys.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => body,
      None => &empty,
      _ => continue,
    };
    let mut stated = || {
      let texts = texts.get_or_insert_with(|| {
        let (code, original) = copy_and_original(&file, &binding)?;
        Some((unspaced(&code), original?))
      });
      copys.get_parameters().is_none()
        && texts
          .as_ref()
          .is_some_and(|(code, original)| gives_form(code, original, &name, body))
    };
    if given.contains(key) || stated() {
      standing.push(*key);
    }
  }
  frame.kept.retain(|(key, _)| !standing.contains(key));
  let mut state = state_mut!();
  let copy = state.copy_provides_copies.get_mut(frame.id as usize - 1);
  if let Some(copy) = copy {
    copy.overlay.retain(|key, _| !standing.contains(key));
  }
  for key in standing {
    frame.kept_keys.remove(&key);
    frame.assigned.insert(key);
  }
}

/// Is `token` the form of a counter's number, or of a reference to it ([`counter_part`]), not of a list's, which stands in its
/// label (1706.04363)?
pub(crate) fn is_number_form(token: &Token) -> bool {
  counter_part(&arena::to_string(token.get_cs_name())).is_some_and(|ctr| !numbered_in_a_label(&ctr))
}

/// Has the counter `ctr` a label of its own (`\label<ctr>`, latex.ltx's `enumerate`)?
fn numbered_in_a_label(ctr: &str) -> bool { has_meaning(&T_CS!(s!("\\label{ctr}"))) }

/// The files of the stand-in copies read so far, each with the binding it was read after ([`new_copy_provides_record`]).
pub fn copies_provided() -> Vec<(String, String)> {
  state!()
    .copy_provides_copies
    .iter()
    .map(|copy| (copy.file.clone(), copy.binding.clone()))
    .collect()
}

/// One signature-routed class read ([`SignatureRoutedRead`]): the class file, the routed bindings' marks with the
/// meanings they had when the read began, and those its declarations defined ([`signature_routed_mark_yields`]).
#[derive(Debug)]
pub struct SignatureRoutedFrame {
  file:     String,
  kept:     Vec<(SymStr, Stored)>,
  admitted: Vec<SymStr>,
}

/// RAII frame of reading a class the bindings' signatures routed (OXIDIZED_DESIGN_DIVERGENCES #1279): its own
/// `\newcommand`/`\providecommand` of a binding's mark (`CopySignature::marks`) defines it, as LaTeX's first definition;
/// one taking parameters or holding a `\par` takes the binding's back when the read ends. asl.cls:5200 (0705.0395).
pub struct SignatureRoutedRead;

impl SignatureRoutedRead {
  /// Begin the read of the class at `path`, routed to the bindings whose `marks` are given.
  #[must_use]
  pub fn begin(path: &str, marks: &[&str]) -> Self {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path).to_string();
    let kept = marks
      .iter()
      .map(|name| {
        let key = meaning_key(&T_CS!(*name));
        (key, meaning_by_key(key))
      })
      .collect();
    state_mut!()
      .signature_routed_reads
      .push(SignatureRoutedFrame {
        file,
        kept,
        admitted: Vec::new(),
      });
    SignatureRoutedRead
  }
}

impl Drop for SignatureRoutedRead {
  fn drop(&mut self) {
    // (unwinding, the state may be borrowed: leave the frame; the next conversion's `State::new` drops it)
    if std::thread::panicking() {
      return;
    }
    let Some(frame) = state_mut!().signature_routed_reads.pop() else {
      return;
    };
    for (key, binding) in frame.kept {
      let class = meaning_by_key(key);
      if !frame.admitted.contains(&key) || same_meaning(&class, &binding) {
        continue;
      }
      let name = arena::to_string(key);
      let file = &frame.file;
      match routed_mark_refusal(&class) {
        None => Info!(
          "provide",
          name,
          s!("{name} takes the paper's {file} definition: its own mark, as in LaTeX")
        ),
        Some(refused) => {
          state_mut!().assign_internal(TableName::Meaning, key, binding, Some(Scope::Global));
          Info!(
            "provide",
            name,
            s!(
              "{name} keeps LaTeXML's definition: the paper's {file} defines this mark with {refused}"
            )
          );
        },
      }
    }
  }
}

/// Does the signature-routed class read now ([`SignatureRoutedRead`]) define, in its own code, the mark `token` whose
/// meaning is still the routed binding's? Then its `\newcommand` or `\providecommand` defines it.
pub fn signature_routed_mark_yields(token: &Token) -> bool {
  let key = meaning_key(token);
  let (file, binding) = {
    let state = state!();
    let Some(frame) = state.signature_routed_reads.last() else {
      return false;
    };
    let Some((_, binding)) = frame.kept.iter().find(|(k, _)| *k == key) else {
      return false;
    };
    (frame.file.clone(), binding.clone())
  };
  // (a file the class loads defines nothing here)
  let source = arena::to_string(gullet::get_input_locator().source);
  let yields = source.rsplit(['/', '\\']).next() == Some(file.as_str())
    && same_meaning(&meaning_by_key(key), &binding);
  if yields && let Some(frame) = state_mut!().signature_routed_reads.last_mut() {
    frame.admitted.push(key);
  }
  yields
}

/// Why does a signature-routed class's meaning of a mark not stand ([`SignatureRoutedRead`])? A macro reading
/// parameters or whose body holds `\par` (by meaning, as `\ifx`: `\endgraf` too; DG 2026-12-20); `None`: it stands.
fn routed_mark_refusal(meaning: &Stored) -> Option<&'static str> {
  let Stored::Expandable(defn) = meaning else {
    return None;
  };
  if defn
    .paramlist
    .as_ref()
    .is_some_and(|params| !params.get_parameters().is_empty())
  {
    return Some("parameters");
  }
  match &defn.expansion {
    Some(ExpansionBody::Tokens(body))
      if body
        .unlist_ref()
        .iter()
        .any(|t| x_equals(t, &T_CS!("\\par"))) =>
    {
      Some("a \\par")
    },
    _ => None,
  }
}

/// Number a new stand-in copy of `file` for [`note_copy_provides_assignment`] (1-based,
/// [`crate::definition::origin::copy_provides`]); `routed`: its `\Provides` line routed it to `binding`
/// (OXIDIZED_DESIGN_DIVERGENCES #731 rule 12).
pub fn new_copy_provides_record(file: &str, binding: &str, routed: bool) -> u32 {
  let mut state = state_mut!();
  state.copy_provides_copies.push(CopyProvidesRecord {
    file: file.to_string(),
    binding: binding.to_string(),
    routed,
    ..CopyProvidesRecord::default()
  });
  state.copy_provides_copies.len() as u32
}

/// The other names of the environment a name `\X`, `\endX`, `\begin{X}` or `\end{X}` belongs to (latex.ltx `\begin{X}`
/// runs `\X`, `\end{X}` runs `\endX`): for `\X` the binding's `\begin{X}`, `\end{X}` and the macro `\endX`, for `\endX`
/// `\begin{X}`, `\end{X}` and `\X`; for `\begin{X}` the macros `\X`, `\endX` and `\end{X}`, for `\end{X}` `\X`, `\endX`
/// and `\begin{X}`.
fn environment_names(name: &str) -> Vec<String> {
  if let Some(env) = name
    .strip_prefix("\\begin{")
    .and_then(|rest| rest.strip_suffix('}'))
  {
    return vec![s!("\\{env}"), s!("\\end{env}"), s!("\\end{{{env}}}")];
  }
  if let Some(env) = name
    .strip_prefix("\\end{")
    .and_then(|rest| rest.strip_suffix('}'))
  {
    return vec![s!("\\{env}"), s!("\\end{env}"), s!("\\begin{{{env}}}")];
  }
  match name.strip_prefix('\\') {
    Some(macro_name) if !macro_name.is_empty() => {
      match macro_name.strip_prefix("end").filter(|env| !env.is_empty()) {
        Some(env) => vec![s!("\\begin{{{env}}}"), s!("\\end{{{env}}}"), s!("\\{env}")],
        None => vec![
          s!("\\begin{{{macro_name}}}"),
          s!("\\end{{{macro_name}}}"),
          s!("\\end{macro_name}"),
        ],
      }
    },
    _ => Vec::new(),
  }
}

/// Is `token`'s meaning a text default: a public name (letters only) whose meaning is a macro without parameters
/// expanding to text (characters, at least one letter: `\refname`'s "References")?
fn text_default(token: &Token) -> bool {
  let public = token.with_cs_name(|name| {
    name.strip_prefix('\\').is_some_and(|letters| {
      !letters.is_empty() && letters.chars().all(|c| c.is_ascii_alphabetic())
    })
  });
  if !public {
    return false;
  }
  let Some(Stored::Expandable(defn)) = lookup_meaning(token) else {
    return false;
  };
  if defn
    .paramlist
    .as_ref()
    .is_some_and(|params| !params.get_parameters().is_empty())
  {
    return false;
  }
  let Some(ExpansionBody::Tokens(body)) = &defn.expansion else {
    return false;
  };
  body.unlist_ref().iter().all(|t| {
    matches!(
      t.get_catcode(),
      Catcode::LETTER | Catcode::OTHER | Catcode::SPACE
    )
  }) && body
    .unlist_ref()
    .iter()
    .any(|t| t.get_catcode() == Catcode::LETTER)
}

/// Is `token`'s meaning a text default ([`text_default`]) the stand-in binding does not own, for
/// [`note_copy_provides_assignment`]: assigned last by the base class the binding loaded
/// (`State::stand_in_base_defaults`: article, report or book, whose bindings assign their classes' names in their own
/// load, the OmniBus guess) or by LaTeXML's kernel before it? Then the copy's definition of it stands, as the real
/// class's does over article.cls's: MRM.cls:3191 `\def\refname{REFERENCES}` (2506.14995's PDF), ws-rv9x6.cls:91
/// `\newcommand\bibname{References}` (2301.03442). One the binding's own code assigned, or a binding it required
/// (natbib's), stays the binding's.
fn unowned_text_default(token: &Token) -> bool {
  use crate::definition::origin::DefinitionOrigin;
  if !text_default(token) {
    return false;
  }
  let key = meaning_key(token);
  if state!().stand_in_meanings.contains(&key) {
    return state!().stand_in_base_defaults.contains(&key);
  }
  let Some(Stored::Expandable(defn)) = lookup_meaning(token) else {
    return false;
  };
  matches!(
    defn.origin,
    DefinitionOrigin::Unknown | DefinitionOrigin::Pool
  ) || class_layer_definition(token)
}

/// Does a stand-in's copy, read now, `\newcommand` a text default its binding does not own (`unowned_text_default`),
/// in a real class that lacks the name? Then the declaration defines it, as it does in TeX: LaTeXML's kernel or the
/// binding's base class predefined it, and no base class the copy loads defines it — a standalone class (ws-rv9x6.cls:91
/// `\newcommand\bibname{References}`, 2301.03442), or a name its base class lacks (article.cls has no `\bibname`). A
/// name the base class the copy `\LoadClass`es defines is the real class's already, so its `\newcommand` is TeX's
/// "already defined" ([`copy_provides_text_default_clashes`]).
pub fn copy_provides_text_default_yields(token: &Token) -> bool {
  crate::definition::origin::copy_provides() != 0
    && !state_is_unlocked()
    && unowned_text_default(token)
    && !copy_base_class_defines(token)
}

/// Does a stand-in's copy, read now, `\newcommand` a text default its binding does not own that a base class it
/// `\LoadClass`ed defines (`copy_base_class_defines`: article.cls:616 `\newcommand\refname`, :618 `\figurename`, which
/// the article binding assigns in its own load; a raw base class's own definition)? The real class has the name, so
/// LaTeX stops with "Command … already defined" and keeps the first definition: an Error here as there (sect08.rs
/// `\newcommand`; the reviewer's probes newcmd_base and nc_chain, pdflatex 2 errors, "References"/"Figure 1";
/// nc_namedef 1). A name the base class made `\relax` is definable, as LaTeX's `\newcommand` finds it.
/// `\def`/`\renewcommand` redefine as before.
pub fn copy_provides_text_default_clashes(token: &Token) -> bool {
  crate::definition::origin::copy_provides() != 0
    && !state_is_unlocked()
    && text_default(token)
    && !binding_owns(token)
    && copy_base_class_defines(token)
}

/// The stand-in binding the copy read now (`copy_provides`) was read after, or the empty string when no copy is read.
pub fn copy_provides_binding() -> String {
  let id = crate::definition::origin::copy_provides();
  if id == 0 {
    return String::new();
  }
  state!()
    .copy_provides_copies
    .get(id as usize - 1)
    .map(|copy| copy.binding.clone())
    .unwrap_or_default()
}

/// The text names a stand-in's copy may supply over its binding, the kernel's default (OXIDIZED_DESIGN_DIVERGENCES
/// #731 rules 13 and 14; user ruling 2026-10-21: "the bindings should always win in terms of semantic markup … the
/// slight typographic variations in the raw .cls or .sty file … if we can preserve and reuse them that should be via
/// a generic mechanism that is set in the binding with a reasonable default"): the standard classes' and LaTeX's
/// `\…name` macros, the word a heading or a label prints — aip-cp.cls:875 `\newcommand\refname{REFERENCES}`
/// (1506.04050, 1604.08112), the AASTeX 6+ copies' `\def\abstractname{ABSTRACT}` (2107.03400), proto.cls:798
/// `\def\abstractname{~}` (1402.7103). A binding extends it with its own ([`declare_copy_text_names`]). Everything else
/// a binding defines is its markup of the class, and the copy's version of it is declined: caption formats
/// (`\fnum@<type>`, whose punctuation met the binding's caption separator, "Fig. 1.—.— " in 1106.2565), the caption
/// separator, `\@thmcountersep` (1803.06644's "Theorem 51"), the `\the<ctr>` and `\p@<ctr>` its own code sets (rule 2),
/// `\the<ctr>@ID`, lists' labels and numbers (`\labelitemi`, `\theenumi`), `\today`, `\baselinestretch`,
/// `\CurrentOption`, every `\lx@` name, structure.
pub const COPY_TEXT_NAMES: [&str; 13] = [
  "\\abstractname",
  "\\appendixname",
  "\\bibname",
  "\\chaptername",
  "\\contentsname",
  "\\figurename",
  "\\indexname",
  "\\listfigurename",
  "\\listtablename",
  "\\partname",
  "\\proofname",
  "\\refname",
  "\\tablename",
];

/// Declare `names` (`\apj`) text names of the binding loading now, besides the kernel's [`COPY_TEXT_NAMES`]: a copy
/// routed to it or a derivative of its class may supply them (OXIDIZED_DESIGN_DIVERGENCES #731 rules 13 and 14). The
/// one declaration point of the mechanism, a value `"<name>:copy@text"` as a lock is `"<name>:locked"`; a binding
/// declares the names it defines, where it defines them (aas_macros_sty.rs: its journal abbreviations, which
/// 1402.7103's proto.cls :1729-1790 spells out, "Astrophys. J.").
pub fn declare_copy_text_names(names: &[&str]) {
  for name in names {
    assign_value(&s!("{name}:copy@text"), true, Some(Scope::Global));
  }
}

/// Declare `{env}` the environment a paper's copy of `binding` keeps, and `table` the binding's table macro (OD #731
/// rule 15); `stock` names macros holding the file's own `\<env>` meanings, and a copy whose `\<env>` equals one, as our
/// `\ifx` compares (prefixes aside), leaves the binding's (OD #1202, [`leave_copy_provides_frame`]).
pub fn declare_copy_environment(binding: &str, env: &str, table: &str, stock: &[&str]) {
  assign_value(
    &s!("{binding}:copy@stock"),
    stock.join(" "),
    Some(Scope::Global),
  );
  assign_value(
    &s!("{binding}:copy@environment"),
    env.to_string(),
    Some(Scope::Global),
  );
  assign_value(
    &s!("{binding}:copy@table"),
    table.to_string(),
    Some(Scope::Global),
  );
}

/// Does the copy read now keep `token` ([`declare_copy_environment`])? `\<env>` always; `\end<env>` only when the
/// copy also defined `\<env>` and it does not reach the binding's table macro (astro-ph0411798's mytable.sty keeps its
/// check-free `\longtable` and the binding's `\LT@array` … `\endlongtable`).
fn copy_keeps_environment_name(token: &Token, at: usize) -> bool {
  let binding = copy_provides_binding();
  let env = lookup_string(&s!("{binding}:copy@environment"));
  if env.is_empty() {
    return false;
  }
  let opener = T_CS!(s!("\\{env}"));
  token.with_cs_name(|name| {
    if name == s!("\\{env}") || name == s!("\\begin{{{env}}}") {
      return true;
    }
    if name != s!("\\end{env}") && name != s!("\\end{{{env}}}") {
      return false;
    }
    let table = meaning_key(&T_CS!(lookup_string(&s!("{binding}:copy@table"))));
    state!().copy_provides_frames[at]
      .assigned
      .contains(&meaning_key(&opener))
      && !lookup_meaning(&opener).is_some_and(|meaning| meaning_reaches(&meaning, table))
  })
}

/// Note the binding's meaning of the environment's opener `token` (`\longtable`) that the copy's code first assigns in
/// the frame at `at`, with the file's own meanings the binding declared ([`declare_copy_environment`]), for
/// [`leave_copy_provides_frame`] to compare the copy's with.
fn note_copy_environment_opener(token: &Token, at: usize) {
  let binding = copy_provides_binding();
  let env = lookup_string(&s!("{binding}:copy@environment"));
  if state!().copy_provides_frames[at].opener.is_some()
    || !token.with_cs_name(|name| name == s!("\\{env}"))
  {
    return;
  }
  let stock: Vec<Stored> = lookup_string(&s!("{binding}:copy@stock"))
    .split_whitespace()
    .filter_map(|name| lookup_meaning(&T_CS!(name)))
    .collect();
  let kept = lookup_meaning(token).unwrap_or(Stored::None);
  state_mut!().copy_provides_frames[at].opener = Some((meaning_key(token), kept, stock));
}

/// Does a stand-in's copy, read now, `\newenvironment` (`\newcommand`, `\providecommand`) the environment its binding
/// lets it keep ([`declare_copy_environment`])? Then the declaration defines it, as the first definition TeX sees: in
/// TeX the copy is the file, and the binding's `{longtable}` never existed.
pub fn copy_provides_environment_yields(name: &Token) -> bool {
  crate::definition::origin::copy_provides() != 0
    && !state_is_unlocked()
    && name.with_cs_name(|name| {
      let env = lookup_string(&s!("{}:copy@environment", copy_provides_binding()));
      !env.is_empty() && name == s!("\\{env}")
    })
}

/// Is `token` a declared text name ([`COPY_TEXT_NAMES`], [`declare_copy_text_names`])? Decided by its name; a routed
/// copy's definition of it must read as text besides ([`copy_text_refusal`]).
fn copy_text_name_declared(token: &Token) -> bool { token.with_cs_name(copy_text_name_declared_as) }

/// [`copy_text_name_declared`] for the name `name` (`\refname`).
fn copy_text_name_declared_as(name: &str) -> bool {
  COPY_TEXT_NAMES.contains(&name) || arena::get(s!("{name}:copy@text")).is_some_and(lookup_bool_sym)
}

/// Is `token` a text name the standard class's binding assigned in its own load, which a derivative of that class read
/// now defines itself (`binding::content::standard_class_binding_assigned`, OXIDIZED_DESIGN_DIVERGENCES #731 rule 13)?
/// In TeX the derivative is read in the class's place, so its `\newcommand` of the name is the first: aip-cp.cls:875
/// `\newcommand\refname{REFERENCES}` (1506.04050, 1604.08112). Only a declared text name yields
/// (`copy_text_name_declared`: `\refname`, `\figurename`, `\abstractname`); every other name the binding defined
/// stays its markup of the class — `\appendix` (`<ltx:appendix>`, article_cls.rs, book_cls.rs), book's
/// `\frontmatter`/`\mainmatter`/`\backmatter` (unnumbered chapters), whose `\newcommand`s in a full class copy
/// (hep-ex0405054's book_modified.cls:531, math0301023's khbook.cls:285; 0705.2210, hep-ph0008011, cond-mat0402505,
/// quant-ph0409078) lost the appendices and numbered the preface; the caption formats (`\fnum@table`), `\@ptsize`,
/// `\@pnumwidth`. Names a stand-in the derivative loads assigned are not the class's (guard
/// `perfect_kernel_batch77w::standard_class_derivative_defines_only_its_class_names`).
pub fn standard_class_binding_name(token: &Token) -> bool {
  copy_text_name_declared(token)
    && crate::binding::content::standard_class_binding_assigned(meaning_key(token))
}

/// Is a copy its `\Provides` line routed to its binding (OXIDIZED_DESIGN_DIVERGENCES #731 rule 12) read now, its own
/// code locked as a raw read's is?
fn reading_a_routed_copy() -> bool {
  let id = crate::definition::origin::copy_provides();
  id != 0
    && !state_is_unlocked()
    && state!()
      .copy_provides_copies
      .get(id as usize - 1)
      .is_some_and(|copy| copy.routed)
}

/// Does a routed copy, read now, `\newcommand` (or `\providecommand`) a declared text name (`copy_text_name_declared`)
/// that LaTeXML's code defined (owned as rule 1 tells, `owned_by_the_semantic_layer`) and no base class the copy
/// `\LoadClass`es defines? Then the declaration defines it, as the real class's first definition (proto.cls:798's
/// `\abstractname`, :1731 `\newcommand\apj{\ref@jnl{\it Astrophys.\ J.}}` over the aas_macros binding's "ApJ",
/// 1402.7103; OXIDIZED_DESIGN_DIVERGENCES #731 rule 14); a name the copy's base class has is LaTeX's "already
/// defined", as before. Whether its definition stands for the document is decided when the copy's read ends
/// (`leave_copy_provides_frame`, `copy_text_refusal`).
pub fn routed_copy_text_name_yields(token: &Token) -> bool {
  copy_text_name_declared(token)
    && reading_a_routed_copy()
    && owned_by_the_semantic_layer(token)
    && !copy_base_class_defines(token)
}

/// Why does the routed copy's meaning `meaning` of a declared text name not stand for the document, when the copy's
/// read ends (`leave_copy_provides_frame`; OXIDIZED_DESIGN_DIVERGENCES #731 rule 14)? `None`: it stands — a macro
/// without parameters whose body reads as text ([`text_body_refusal`]). The safety check reads the copy's own
/// definition and fails closed: `\let\refname\relax`, a macro reading arguments, one whose expansion is LaTeXML's code
/// or a `\refname` that sets a heading keeps the binding's; the reason names the first refused token.
fn copy_text_refusal(meaning: &Stored) -> Option<String> {
  let Stored::Expandable(defn) = meaning else {
    return Some(s!("not a macro"));
  };
  if defn
    .paramlist
    .as_ref()
    .is_some_and(|params| !params.get_parameters().is_empty())
  {
    return Some(s!("parameters"));
  }
  match &defn.expansion {
    Some(ExpansionBody::Tokens(body)) => {
      text_body_refusal(body.unlist_ref(), &mut Vec::new()).map(|refused| refused.to_string())
    },
    Some(ExpansionBody::Closure(_)) => Some(defn.cs.to_string()),
    None => None,
  }
}

/// Does `meaning` read arguments — a macro or primitive with parameters?
fn reads_arguments(meaning: &Stored) -> bool {
  let params = match meaning {
    Stored::Expandable(defn) => defn.paramlist.as_ref(),
    Stored::Primitive(defn) => defn.paramlist.as_ref(),
    _ => None,
  };
  params.is_some_and(|params| !params.get_parameters().is_empty())
}

/// The most macros a copy's text name may go through ([`text_body_refusal`]): a journal name's `\ref@jnl`, a font
/// switch's, a counter's representation; sectioning and title pages go through LaTeX's machinery of many more.
const TEXT_NAME_MACROS: usize = 32;

/// The primitives of LaTeXML's code a text name may call besides those printing a character or selecting a font by
/// their definition ([`printing_primitive`]): the spaces a name prints, `\ ` (1402.7103's proto.cls:1731 `Astrophys.\
/// J.`), `~`'s `\lx@NBSP` (proto.cls:798 `\def\abstractname{~}`, :1737 `Appl.~Opt.`) and `\nobreakspace`'s
/// `\lx@nobreakspace`.
const TEXT_NAME_SPACES: &[&str] = &["\\ ", "\\lx@NBSP", "\\lx@nobreakspace"];

/// LaTeX's font selection interface (NFSS, latex.ltx's `\DeclareRobustCommand\fontseries` …), which a font switch's
/// robust command reaches and LaTeXML defines (latex_constructs sect08.rs, sect13.rs): a text name may call them,
/// unfollowed — `\fontfamily` reads its argument under a lock, `\not@math@alphabet@@` reads one to warn in math. The
/// AASTeX 6+ and emulateapj copies' journal names reach them (`\let\jnl@style=\rm`, `\rm` → `\rmfamily` →
/// `\fontfamily\rmdefault\selectfont`: 2007.00749, 2107.03400, 1905.12710), the PoS copies' `\bfseries\scshape`
/// (1506.03731, 2504.20273).
const TEXT_NAME_FONT_SELECTION: &[&str] = &[
  "\\fontencoding",
  "\\fontfamily",
  "\\fontseries",
  "\\fontshape",
  "\\fontsize",
  "\\selectfont",
  "\\usefont",
  "\\not@math@alphabet",
  "\\not@math@alphabet@@",
  "\\lx@normalfont@base",
];

/// Does the primitive `defn` print or select a font: a character (`\ss`), a font switch (`\it`, a `\font` selector)
/// or one of [`TEXT_NAME_SPACES`]?
fn printing_primitive(defn: &crate::definition::primitive::Primitive) -> bool {
  defn.font.is_some()
    || defn.font_id.is_some()
    || matches!(
      defn.replacement,
      Some(crate::definition::PrimitiveBody::String(_))
    )
    || defn
      .cs
      .with_cs_name(|name| TEXT_NAME_SPACES.contains(&name))
}

/// The first token of `body`, a copy's definition of a declared text name, that does not read as text — the safety
/// check, which fails closed. Every macro it calls is followed, and those theirs call (at most [`TEXT_NAME_MACROS`],
/// `seen`); a robust command's `\protect\X` is followed through `\X` and LaTeX's inner `\X ` (`\DeclareRobustCommand`).
/// Characters, a `\let` or `\chardef` character (`\bgroup`, `\&`), a conditional (both branches are read), a font, a
/// primitive that prints or selects a font ([`printing_primitive`]), LaTeX's font selection commands
/// ([`TEXT_NAME_FONT_SELECTION`], not followed) and macros composing them read as text, so does an empty body (the
/// class prints no name). Refused: a constructor (an element), `\par` (a paragraph), `\csname`/`\endcsname` (a name
/// made at run time), an undefined name (an error), a macro whose expansion is LaTeXML's code (`\begin`), any other
/// primitive (`\noindent`, `\vskip`), a register, a locked command reading arguments (LaTeXML's markup interface:
/// `\@startsection`, `\@lbibitem`; a binding owns its calls, OXIDIZED_DESIGN_DIVERGENCES #500).
fn text_body_refusal(body: &[Token], seen: &mut Vec<SymStr>) -> Option<Token> {
  let protect = T_CS!("\\protect");
  for t in body {
    if !matches!(t.get_catcode(), Catcode::CS | Catcode::ACTIVE) || *t == protect {
      continue;
    }
    if t.with_cs_name(|name| matches!(name, "\\par" | "\\csname" | "\\endcsname")) {
      return Some(*t);
    }
    let key = meaning_key(t);
    if seen.contains(&key) {
      continue;
    }
    let meaning = lookup_meaning(t);
    if meaning.is_some() && t.with_cs_name(|name| TEXT_NAME_FONT_SELECTION.contains(&name)) {
      continue;
    }
    if t.with_cs_name(name_carries_lock) && meaning.as_ref().is_some_and(reads_arguments) {
      return Some(*t);
    }
    let reads_as_text = match meaning {
      Some(Stored::Expandable(defn)) => {
        seen.push(key);
        if seen.len() > TEXT_NAME_MACROS {
          return Some(*t);
        }
        match &defn.expansion {
          Some(ExpansionBody::Tokens(inner)) => {
            if let Some(refused) = text_body_refusal(inner.unlist_ref(), seen) {
              return Some(refused);
            }
            true
          },
          Some(ExpansionBody::Closure(_)) => false,
          None => true,
        }
      },
      Some(Stored::Primitive(defn)) => {
        printing_primitive(&defn)
          && defn
            .paramlist
            .as_ref()
            .is_none_or(|params| params.get_parameters().is_empty())
      },
      // (a `\chardef` character prints it: `\&`, latex.ltx's chardef, in the AASTeX copies' `A\&A`)
      Some(Stored::Register(register)) => {
        matches!(
          register.register_type,
          crate::definition::register::RegisterType::CharDef
        )
      },
      Some(
        Stored::Token(_) | Stored::Conditional(_) | Stored::Font(_) | Stored::FontDirective(_),
      ) => true,
      _ => false,
    };
    if !reads_as_text {
      return Some(*t);
    }
  }
  None
}

/// Does the stand-in binding own `token`, a name of the counter `ctr`: did its own code assign it ([`binding_owns`])? A
/// list's number stands in its label (`\label<ctr>`, latex.ltx's `enumerate`), which is the binding's (user ruling
/// 2026-10-21), so it is the binding's with it, its base class's too: mn2e.cls:801-802 states `\theenumi` and
/// `\labelenumi` together, and one without the other printed "(i)." (1706.04363).
fn binding_owns_of_counter(token: &Token, ctr: &str) -> bool {
  if numbered_in_a_label(ctr) {
    stand_in_binding_assigned(token)
  } else {
    binding_owns(token)
  }
}

/// Did the load of the stand-in binding, whose copy is read now or was read last, assign `token`, itself or through its
/// base class?
pub fn stand_in_binding_assigned(token: &Token) -> bool {
  state!().stand_in_meanings.contains(&meaning_key(token))
}

/// Did the stand-in binding's own load assign `token` last (`State::stand_in_meanings`, not its base class's
/// `State::stand_in_base_defaults`)? Then the copy's definition only provides it ([`note_copy_provides_assignment`]).
fn binding_owns(token: &Token) -> bool {
  let key = meaning_key(token);
  let state = state!();
  state.stand_in_meanings.contains(&key) && !state.stand_in_base_defaults.contains(&key)
}

/// The class file name a load request names (`article`, `dir/mybase.cls` → `article.cls`, `mybase.cls`).
pub fn class_file_name(file: &str) -> String {
  let name = file.trim();
  let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
  if name.ends_with(".cls") {
    name.to_string()
  } else {
    s!("{name}.cls")
  }
}

/// RAII frame of one class load (`binding::content::input_definitions`, a `.cls` with its options handled: the
/// `\documentclass`, a `\LoadClass`, a binding's `LoadClass!`). While it is open, the macros assigned outside LaTeXML's
/// kernel layers — the class binding's own (article.cls's names, article_cls.rs), the raw file's, a package's it
/// loads — and the names a lock kept from a definition it made are recorded as the class's (`State::class_loads`),
/// as its real file defines them; a repeat load records nothing new. A load a stand-in's copy requests (`copy`: its own
/// `\LoadClass`, or a class loaded while that one is open) also names the class among the copy's base classes
/// (`CopyProvidesRecord::loads_classes`), whose names its `\newcommand` finds defined
/// ([`copy_provides_text_default_clashes`]): chained `\LoadClass{mybase}` over article (the reviewer's probe nc_chain).
pub struct ClassLoadFrame {
  copy: bool,
}

impl ClassLoadFrame {
  /// Open the frame of loading the class `file`, requested by the stand-in copy `copy` if any.
  pub fn enter(file: &str, copy: Option<u32>) -> Self {
    let name = class_file_name(file);
    let mut state = state_mut!();
    if let Some(id) = copy
      && let Some(record) = state.copy_provides_copies.get_mut(id as usize - 1)
      && !record.loads_classes.contains(&name)
    {
      record.loads_classes.push(name.clone());
    }
    // (a class loaded inside the frames open now is loaded inside each of them: the binding's `LoadClass!` of its
    // base class, ceurart_cls.rs → OmniBus → article, is a class the binding's load loaded)
    let state = &mut *state;
    // (the classes the load open now had loaded before this one: for a copy's own load, its binding's base classes)
    let outer_classes = copy
      .and_then(|_| state.class_load_frames.last())
      .and_then(|&open| state.class_loads.get(open))
      .map(|record| record.classes.clone())
      .unwrap_or_default();
    for &open in &state.class_load_frames {
      if let Some(outer) = state.class_loads.get_mut(open)
        && outer.file != name
        && !outer.classes.contains(&name)
      {
        outer.classes.push(name.clone());
      }
    }
    let index = match state
      .class_loads
      .iter()
      .position(|record| record.file == name)
    {
      Some(index) => index,
      None => {
        state.class_loads.push(ClassLoadRecord {
          file: name,
          ..ClassLoadRecord::default()
        });
        state.class_loads.len() - 1
      },
    };
    state.class_load_frames.push(index);
    if let Some(id) = copy {
      state.copy_class_loads.push((id, outer_classes));
    }
    ClassLoadFrame { copy: copy.is_some() }
  }
}

impl Drop for ClassLoadFrame {
  fn drop(&mut self) {
    let mut state = state_mut!();
    state.class_load_frames.pop();
    if self.copy {
      state.copy_class_loads.pop();
    }
  }
}

/// The stand-in copy whose own `\LoadClass` is open now, if any ([`ClassLoadFrame`]).
pub fn open_copy_class_load() -> Option<u32> { state!().copy_class_loads.last().map(|(id, _)| *id) }

/// The classes the stand-in binding's load loaded — its base class — for the copy read now
/// ([`ClassLoadRecord::classes`]). While the copy's own code runs, the classes of the class load open now; inside a
/// class the copy's own `\LoadClass` loaded (a shipped mybase.cls between the copy and a TeX Live class), the classes
/// loaded when the copy's first class load began ([`State::copy_class_loads`]), so a class mybase.cls `\LoadClass`es
/// meets the binding's base class too, not the empty class load of mybase.cls (72a review r7 NIT 8; guard
/// `perfect_kernel_batchint23::a_shipped_intermediate_class_meets_the_class_slot`).
pub fn open_class_load_classes() -> Vec<String> {
  let state = state!();
  if crate::definition::origin::copy_provides() != 0 {
    return state
      .class_load_frames
      .last()
      .and_then(|&class| state.class_loads.get(class))
      .map(|record| record.classes.clone())
      .unwrap_or_default();
  }
  let Some((id, _)) = state.copy_class_loads.last() else {
    return Vec::new();
  };
  state
    .copy_class_loads
    .iter()
    .find(|(copy, _)| copy == id)
    .map(|(_, classes)| classes.clone())
    .unwrap_or_default()
}

/// Name `classes` among the base classes of the stand-in copy `id` (`CopyProvidesRecord::loads_classes`): the classes
/// its binding loaded, which stand for the class the copy's own `\LoadClass` named (`binding::content`
/// `binding_base_class_stands_for`).
pub fn note_copy_base_classes(id: u32, classes: &[String]) {
  let mut state = state_mut!();
  if let Some(record) = state.copy_provides_copies.get_mut(id as usize - 1) {
    for class in classes {
      if !record.loads_classes.contains(class) {
        record.loads_classes.push(class.clone());
      }
    }
  }
}

/// Record `key` as a name the class load open now defines ([`ClassLoadFrame`]).
fn note_class_load_name(key: SymStr) {
  let mut state = state_mut!();
  if let Some(&class) = state.class_load_frames.last()
    && let Some(record) = state.class_loads.get_mut(class)
  {
    record.names.entry(key).or_insert(None);
  }
}

/// A lock dropped a definition of `token`: `<cs>:redefined`, and whose code made it, `<cs>:redefined@class` (a class
/// file's load, the packages it loads included: [`ClassLoadFrame`]) or `<cs>:redefined@document` (the document's, a
/// package's it loads). A document's by-meaning wrapper of the class's `\maketitle` (`\let\oldmt\maketitle
/// \renewcommand\maketitle{\oldmt}`) leaves the class's own title page in force (`latex_constructs::
/// title_marks_unknown`, OD #1053). A format file's drops (latex.ltx over the plain pool's `\newif`) are neither's.
pub fn note_redefined(token: &Token) {
  use crate::definition::origin::{DefinitionOrigin, current_origin};
  let by = if !state!().class_load_frames.is_empty() {
    Some("@class")
  } else if matches!(
    current_origin(),
    DefinitionOrigin::File | DefinitionOrigin::Document
  ) {
    Some("@document")
  } else {
    None
  };
  if by.is_some() {
    state_mut!().refused_names.insert(meaning_key(token));
  }
  for suffix in std::iter::once("").chain(by) {
    let key = arena::pin(token.with_cs_name(|cs| s!("{cs}:redefined{suffix}")));
    state_mut!().assign_internal(
      TableName::Value,
      key,
      Stored::Bool(true),
      Some(Scope::Global),
    );
  }
  // (and the file whose load made it, `\@currname.\@currext` as LaTeX keeps them: a class file's own, or an option file's
  // its class loads, 11lomcon.sty under `\documentstyle[11lomcon]{article}`, hep-ph0312288)
  if by.is_some() {
    let name = |cs: &str| match lookup_meaning(&T_CS!(cs)) {
      Some(Stored::Expandable(defn)) => match defn.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => body.to_string(),
        _ => String::new(),
      },
      _ => String::new(),
    };
    let file = s!("{}.{}", name("\\@currname"), name("\\@currext"));
    let key = arena::pin(token.with_cs_name(|cs| s!("{cs}:redefined@in")));
    state_mut!().assign_internal(
      TableName::Value,
      key,
      Stored::String(arena::pin(&file)),
      Some(Scope::Global),
    );
  }
}

/// A document's `\let\token1\token2` gives `token1` the meaning TeX's `\token2` has, which the lock's refusal record
/// says (`\lx@dropped@<cs>`, `<cs>:redefined@document`/`@class`/`@in`, [`note_redefined`]): `token2`'s records go
/// with it, and a `token1` refused before takes none (`\let\stdmaketitle\maketitle`, a refused `\renewcommand`, then
/// `\let\maketitle\stdmaketitle`: the class's again, 2509.02894). `:redefined` itself stays. OD #1053.
fn carry_refusal_records(token1: &Token, token2: &Token, scope: Option<Scope>) {
  {
    let state = state!();
    if !state.refused_names.contains(&meaning_key(token1))
      && !state.refused_names.contains(&meaning_key(token2))
    {
      return;
    }
  }
  let key = |t: &Token, suffix: &str| arena::pin(t.with_cs_name(|cs| s!("{cs}:redefined{suffix}")));
  let dropped =
    |t: &Token| arena::pin(t.with_cs_name(|cs| s!("\\lx@dropped@{}", cs.trim_start_matches('\\'))));
  let refused =
    |t: &Token| lookup_bool_sym(key(t, "@document")) || lookup_bool_sym(key(t, "@class"));
  let dropped_cs =
    |t: &Token| T_CS!(t.with_cs_name(|cs| s!("\\lx@dropped@{}", cs.trim_start_matches('\\'))));
  if refused(token2) {
    let values: Vec<Stored> = ["@document", "@class", "@in"]
      .iter()
      .map(|suffix| {
        state!()
          .lookup_value_sym(key(token2, suffix))
          .cloned()
          .unwrap_or(Stored::Bool(false))
      })
      .collect();
    let body = lookup_meaning(&dropped_cs(token2)).unwrap_or(Stored::None);
    let mut state = state_mut!();
    for (suffix, value) in ["@document", "@class", "@in"].into_iter().zip(values) {
      state.assign_internal(TableName::Value, key(token1, suffix), value, scope);
    }
    state.assign_internal(TableName::Meaning, dropped(token1), body, scope);
    state.refused_names.insert(meaning_key(token1));
  } else if refused(token1) {
    let mut state = state_mut!();
    for suffix in ["@document", "@class"] {
      state.assign_internal(
        TableName::Value,
        key(token1, suffix),
        Stored::Bool(false),
        scope,
      );
    }
    state.assign_internal(TableName::Meaning, dropped(token1), Stored::None, scope);
  }
}

/// Does a base class of the stand-in copy read now — a class its own `\LoadClass` requested, or one loaded while that
/// was open ([`ClassLoadFrame`]) — define `token`: did that class's load frame assign it (article.cls:613-622's names,
/// which article_cls.rs assigns in its own load; a raw base class's `\expandafter\def\csname bibname\endcsname`, the
/// reviewer's probe nc_namedef) or a lock keep its definition? Its document-time code
/// (`\AtBeginDocument{\def\bibname…}`, nc_cond) has not run, so defines nothing yet, as in TeX.
fn copy_base_class_defines(token: &Token) -> bool {
  let id = crate::definition::origin::copy_provides();
  if id == 0 {
    return false;
  }
  let key = meaning_key(token);
  let state = state!();
  let Some(copy) = state.copy_provides_copies.get(id as usize - 1) else {
    return false;
  };
  copy.loads_classes.iter().any(|class| {
    state
      .class_loads
      .iter()
      .any(|record| record.file == *class && record.names.contains_key(&key))
  })
}

/// Is `token`'s meaning the macro a class's load frame assigned it ([`ClassLoadFrame`]): the class layer's —
/// article.cls's names, which its binding assigns, a raw class's own —, not LaTeXML's semantic layer? A text default of
/// the class layer is the class's, as LaTeXML's kernel predefinitions of the same names are ([`unowned_text_default`]).
fn class_layer_definition(token: &Token) -> bool {
  let Some(Stored::Expandable(defn)) = lookup_meaning(token) else {
    return false;
  };
  let key = meaning_key(token);
  state!().class_loads.iter().any(
    |record| matches!(record.names.get(&key), Some(Some(assigned)) if Rc::ptr_eq(assigned, &defn)),
  )
}

/// The one "has chapters" test (OXIDIZED_DESIGN #179): does the class have chapters, as the real class's
/// `\@ifundefined{chapter}` sees it? natbib's forks head the bibliography by it (NJDnatbib.sty:1050, ws-rv-har.sty:676),
/// appendix.sty:38 and titlesec.sty:1526 number by it, and the kernel's `\appendix` numbers within chapters only then
/// (`begin_appendices`). The answer the "has chapters" step stored after the document's class loaded
/// (`settle_chapter_after_class_load`, latexml_engine sect01.rs, [`CLASS_HAS_CHAPTERS`]); while a class loads, the
/// test made now ([`class_has_chapters_now`]), as a class's own `\@ifundefined{chapter}` is answered by what it has
/// defined so far. Not a `chapter` counter alone: WileyNJDv5.cls:5728 and MRM.cls:2160 `\newcounter{chapter}[part]` with
/// no `\chapter` (2609.08425, 2506.14995: "REFERENCES"; 2211.16474: "Appendix A"). Before any class load (plain TeX), the
/// test made now.
pub fn class_defines_chapter() -> bool {
  if crate::binding::content::class_loading() || !lookup_bool("\\chapter:settles") {
    class_has_chapters_now()
  } else {
    lookup_bool(CLASS_HAS_CHAPTERS)
  }
}

/// The value [`class_defines_chapter`] reads once the document's class has loaded.
pub const CLASS_HAS_CHAPTERS: &str = "\\chapter:class@has@chapters";

/// The "has chapters" test made now (OXIDIZED_DESIGN #179), which `settle_chapter_after_class_load` stores after each
/// class load: the class has chapters when
/// - (a) its own code assigned `\chapter`: a meaning other than the kernel's (a raw class's `\providecommand\chapter`, a
///   binding's own `\chapter`: ws-rv9x6, nic-series, jmlr, kluwer's `chapter` option; a `\let\chapter\artchapter`), a
///   redefinition the kernel's lock refused (`\chapter:redefined`, state.rs `install_definition`, sect08.rs), or a
///   stand-in copy's definition its binding's owned name kept aside or declined (pasj00.cls's `\def\chapter`;
///   ws-rv9x6.cls:499 `\newcommand\chapter`, 2301.03442). A meaning that is undefined, `\relax`
///   (`\let\chapter\@undefined`; `\csname chapter\endcsname`) is no definition;
/// - (b) a compiled binding made the chapter counter (`\c@chapter` of LaTeXML's own origin: report, book, memoir…;
///   Perl's own probe, latex_constructs.pool.ltxml:690). A raw or copy `\newcounter{chapter}` alone is not;
/// - (c) the class is unknown and OmniBus guesses it (`OmniBus:fallback`: the class loader's fallback, and subfiles,
///   whose subfiles.cls:38-40 loads the main file's class), as an unknown class may well have chapters: OmniBus
///   autoloads book.cls on `\thechapter` (arXiv:2602.10407).
pub fn class_has_chapters_now() -> bool {
  let (assigned, kernel_kept) = class_chapter_sources();
  assigned || kernel_kept
}

/// The two halves of [`class_has_chapters_now`]: whether the class's own code assigned `\chapter` (a), and whether the
/// class keeps LaTeXML's kernel `\chapter` as a binding's chapters (b) or OmniBus's guess (c).
pub fn class_chapter_sources() -> (bool, bool) {
  use crate::definition::origin::DefinitionOrigin;
  let chapter = T_CS!("\\chapter");
  let relax = lookup_meaning(&T_CS!("\\relax"));
  let meaningful =
    |meaning: &Stored| !matches!(meaning, Stored::None) && relax.as_ref() != Some(meaning);
  let key = meaning_key(&chapter);
  let by_copy = state!()
    .copy_provides_copies
    .iter()
    .any(|copy| copy.declined.contains(&key) || copy.overlay.get(&key).is_some_and(meaningful));
  let meaning = lookup_meaning(&chapter);
  let defined = meaning.as_ref().is_some_and(meaningful);
  // the kernel's own meaning (the pool's, or `\lx@kernel@chapter` / `\lx@kernel@chapter@counted` put back): a class's
  // same-bodied `\newcommand\chapter{\@startsection{chapter}…}` is the class's
  let kernels = defined
    && (x_equals(&chapter, &T_CS!("\\lx@kernel@chapter"))
      || x_equals(&chapter, &T_CS!("\\lx@kernel@chapter@counted")))
    && meaning
      .as_ref()
      .and_then(definition_origin)
      .is_some_and(|origin| matches!(origin, DefinitionOrigin::Pool | DefinitionOrigin::Unknown));
  let assigned = by_copy || lookup_bool("\\chapter:redefined") || (defined && !kernels);
  let binding_counter = matches!(
    lookup_meaning(&T_CS!("\\c@chapter")),
    Some(Stored::Register(ref register)) if register.origin.is_latexml_owned()
  );
  (assigned, binding_counter || lookup_bool("OmniBus:fallback"))
}

/// The meaning the latest stand-in copy of `file` (a file name, `NJDnatbib.sty`) gave `token` in its own code: its
/// overlaid version of a name its binding owns, if the copy redefined it ([`note_copy_provides_assignment`]). For a
/// binding's code that runs after its copy (`\AtEndOfPackage`), to tell the copy's version by what it defined.
pub fn stand_in_copy_meaning(file: &str, token: &Token) -> Option<Stored> {
  let key = meaning_key(token);
  state!()
    .copy_provides_copies
    .iter()
    .rev()
    .find(|copy| copy.file.rsplit(['/', '\\']).next() == Some(file))
    .and_then(|copy| copy.overlay.get(&key).cloned())
}

/// The meaning the latest stand-in copy that redefined `token` for its own code only gave it (its overlay, the copy's
/// `declined` name: "keeps LaTeXML's definition", [`note_copy_provides_assignment`]), while the meaning in force is still
/// the binding's the copy's frame gave back ([`CopyProvidesRecord::restored`]; a later file's redefinition is no stale
/// copy's to read, review revPB S4): what the paper's copy runs where the binding's version runs here. For the frontmatter's reading of a class's title code (latexml_engine `title_code_author_definitions`:
/// neurips_2022.sty's `\@maketitle`, which defines `\NewAnd`, where the neurips binding keeps its own; 2205.14141,
/// 2205.14539).
pub fn copy_kept_meaning(token: &Token) -> Option<Stored> {
  let key = meaning_key(token);
  if !owned_by_the_semantic_layer(token) {
    return None;
  }
  let current = meaning_by_key(key);
  state!()
    .copy_provides_copies
    .iter()
    .rev()
    .find(|copy| copy.declined.contains(&key))
    .filter(|copy| {
      copy
        .restored
        .get(&key)
        .is_some_and(|kept| same_meaning(kept, &current))
    })
    .and_then(|copy| copy.overlay.get(&key).cloned())
}

/// The meaning the latest stand-in copy that defined `token` gave it, for its own code only or for the document, for a
/// binding that asks once the copy is read (ws-rv9x6's `\the<counter>`: 1306.1667).
pub fn copy_own_definition(token: &Token) -> Option<Stored> {
  let key = meaning_key(token);
  let state = state!();
  let copy = state
    .copy_provides_copies
    .iter()
    .rev()
    .find(|copy| copy.declined.contains(&key) || copy.given.contains(&key))?;
  copy
    .overlay
    .get(&key)
    .cloned()
    .or_else(|| Some(meaning_by_key(key)))
}

/// The body the latest stand-in copy that defines `token` gave it: of the definition kept for its own code only, or of a
/// `\newcommand` refused beside LaTeXML's.
pub fn copy_own_body(token: &Token) -> Option<Tokens> {
  let key = meaning_key(token);
  let state = state!();
  let copy = state
    .copy_provides_copies
    .iter()
    .rev()
    .find(|copy| copy.declined.contains(&key) || copy.refused.contains_key(&key))?;
  match copy
    .overlay
    .get(&key)
    .filter(|_| copy.declined.contains(&key))
  {
    Some(Stored::Expandable(defn)) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => Some(body.clone()),
      _ => None,
    },
    _ => copy.refused.get(&key).cloned(),
  }
}

/// The `\appendix` the latest stand-in copy that defines one gave it, for the binding's own to run (latexml_engine
/// `copy_appendix`): the definition kept for the copy's own code, or the body of a `\newcommand\appendix` refused beside
/// ours, which a class built on no standard class gives (ws-ijmpa.cls:898), if it takes no argument.
pub fn copy_own_appendix() -> Option<Stored> {
  let key = meaning_key(&T_CS!("\\appendix"));
  let (kept, body) = state!()
    .copy_provides_copies
    .iter()
    .rev()
    .find(|copy| copy.declined.contains(&key) || copy.refused.contains_key(&key))
    .map(|copy| {
      let kept = copy
        .declined
        .contains(&key)
        .then(|| copy.overlay.get(&key).cloned())
        .flatten();
      (kept, copy.refused.get(&key).cloned())
    })?;
  kept.or_else(|| {
    body
      .filter(|body| {
        !body
          .unlist_ref()
          .iter()
          .any(crate::tokens::is_parameter_token)
      })
      .map(Stored::Tokens)
  })
}

/// Is `token`'s current meaning owned by LaTeXML's semantic layer, for [`note_copy_provides_assignment`]? Either the
/// name was assigned while a stand-in binding loaded ([`crate::definition::origin::StandInLoadGuard`]: its own definitions,
/// `\let`s and `RawTeX`, and the bindings it required), at an origin of LaTeXML's own, or its meaning is a definition
/// made under this very name (not a `\let` copy of another's, whose object carries the other name) at such an origin —
/// `Unknown`, `Pool` or `Binding` (definition/origin.rs): a pool's (`\section`, `\maketitle`) or another binding's
/// (natbib's `\citep`, xkeyval's `\usevalue`); a name the stand-in binding's load assigned is owned at `Fallback` too,
/// the OmniBus base a class binding loads (`\received`, `\corres`). The format's own definitions (`Plain`,
/// `LatexDump`, `Format`), the document's world (`File`, `Document`) and the other guesses that yield (`Fallback`,
/// `Stub`, `Borrowed`) are not owned, except a borrowed meaning its binding claimed ([`claim_borrowed_meanings`]: the
/// ijcai binding's `\citeauthor` over the paper's ijcai21.sty, 2105.02711). The test is that the name no longer stands
/// as a fallback, so a binding's `\let` copy of a borrowed definition counts as claimed too.
/// A name a package the binding loaded defined stays owned: the narrower rule (only the binding's own code, so that a
/// copy's redefinition of a package's macro stands as in TeX) gave the copy the class bindings' frontmatter and layout
/// macros (`\title`, `\author`, `\thanks`, `\@makecaption`, `\the<counter>`, the NFSS size commands; aastex7's three
/// Fatals again, 2504.00922, 2605.15371, 2607.03848); the case it was for, 2411.02780's equations.sty, is another file
/// of that name (`binding::own_file` `stood_in_file`).
fn owned_by_the_semantic_layer(token: &Token) -> bool {
  use crate::definition::origin::DefinitionOrigin;
  let claimed = !is_fallback_meaning(token);
  let ours = |origin: DefinitionOrigin| {
    matches!(
      origin,
      DefinitionOrigin::Unknown | DefinitionOrigin::Pool | DefinitionOrigin::Binding
    ) || (claimed && origin == DefinitionOrigin::Borrowed)
  };
  lookup_meaning(token).is_some_and(|meaning| {
    definition_origin(&meaning).is_some_and(|origin| {
      let key = meaning_key(token);
      if state!().binding_lets.contains(&key) && ours(origin) {
        // (a `\let` LaTeXML's own code made: the object carries the source's name, `State::binding_lets`)
        true
      } else if state!().stand_in_meanings.contains(&key) {
        // (the stand-in binding's guesses too: the OmniBus base a class binding loads, `Fallback` so that the
        // document's own definition wins, OXIDIZED_DESIGN_DIVERGENCES #408 — the copy is not the document: WileyNJDv5's
        // `\received` keeps OmniBus's dated frontmatter, 2609.19994)
        ours(origin) || origin == DefinitionOrigin::Fallback
      } else {
        // (or a `\let` the pool made to one of the semantic layer's own internals, `\let\label\lx@label`
        // (sect11.rs): no file defines an `\lx@` name, so the object is LaTeXML's construct — a copy's `\def\label`
        // writing the `.aux` (aastex7.cls:635, aastex701.cls, siamltex.cls, emulateapj.cls) left every label of the
        // document unrecorded: 2508.00291, 2510.05388, 2604.27071)
        ours(origin)
          && definition_cs(&meaning)
            .is_some_and(|cs| cs == *token || cs.with_cs_name(|name| name.starts_with("\\lx@")))
      }
    })
  })
}

/// The name a definition was made under (a `\let` copy keeps its source's).
fn definition_cs(meaning: &Stored) -> Option<Token> {
  match meaning {
    Stored::Expandable(defn) => Some(defn.cs),
    Stored::Constructor(defn) => Some(defn.cs),
    Stored::Primitive(defn) => Some(defn.cs),
    Stored::MathPrimitive(defn) => Some(defn.cs),
    Stored::Conditional(defn) => Some(defn.cs),
    Stored::Register(defn) => Some(defn.cs),
    _ => None,
  }
}

/// Who made the definition `meaning` (`None`: not a definition — a `\let` to a character, an undefined name).
fn definition_origin(meaning: &Stored) -> Option<crate::definition::origin::DefinitionOrigin> {
  match meaning {
    Stored::Expandable(defn) => Some(defn.origin),
    Stored::Constructor(defn) => Some(defn.origin),
    Stored::Primitive(defn) => Some(defn.origin),
    Stored::MathPrimitive(defn) => Some(defn.origin),
    Stored::Conditional(defn) => Some(defn.origin),
    Stored::Register(defn) => Some(defn.origin),
    _ => None,
  }
}

/// The code a stand-in's copy registers with `\AtEndOfClass`/`\AtEndOfPackage`, which runs at the end of its own
/// load: wrapped in the copy's scope markers `\lx@copy@provides@begin{N}` … `\lx@copy@provides@end`, so it runs under
/// the copy's provides-mode, with the copy's own definitions in force ([`enter_copy_provides_frame`]; aa.cls:71's
/// `\AtEndOfClass` redefinition of `{abstract}` keeps the binding's). `tokens` unchanged when no copy is read or it is
/// wrapped already.
pub fn copy_provides_wrap(tokens: Tokens) -> Tokens {
  wrap_for_copy(crate::definition::origin::copy_provides(), tokens)
}

/// `tokens` in the scope of the latest copy that redefined `token` for its own code only ([`copy_provides_wrap`]), where
/// `token` is the copy's; `None` where no copy did.
pub fn in_scope_of_copy_defining(token: &Token, tokens: Tokens) -> Option<Tokens> {
  let key = meaning_key(token);
  let index = state!()
    .copy_provides_copies
    .iter()
    .rposition(|copy| copy.declined.contains(&key))?;
  Some(wrap_for_copy(index as u32 + 1, tokens))
}

fn wrap_for_copy(id: u32, tokens: Tokens) -> Tokens {
  let begin = T_CS!("\\lx@copy@provides@begin");
  if id == 0 || tokens.unlist_ref().first() == Some(&begin) {
    return tokens;
  }
  let mut wrapped = vec![begin, T_BEGIN!()];
  wrapped.extend(mouth::tokenize_internal(TeXString::assembled(id.to_string())).unlist());
  wrapped.push(T_END!());
  wrapped.extend(tokens.unlist());
  wrapped.push(T_CS!("\\lx@copy@provides@end"));
  Tokens::new(wrapped)
}

/// Does a stand-in's copy, read now, defer code to the document through `seam` (`\AtBeginDocument`,
/// `\AtEndDocument`, etoolbox's `\AtEndPreamble`/`\AfterEndPreamble`/`\AfterEndDocument`, lthooks' `\AddToHook`)? Then
/// the code is not registered: it is the class's or style's document-time machinery, which the binding has taken over
/// — layout checks against the class's page dimensions (icml2024.sty's "The page layout violates the ICML style",
/// 2407.02750), validations of the class's own setters the document called as the binding's (PoS.cls "\abstract{...}
/// should appear before \begin{document}", 1001.3214; ieeeaccess.cls's `\EOD`, 2007.03025; aipproc.cls's
/// `\layoutstyle`, astro-ph0105128), patches of the kernel's `\enddocument` (aastex7.cls:459, whose
/// `\rvtx@enddocument@patch` reads up to `\@checkend` and ran off the file: 2504.00922, 2605.15371, 2607.03848). On the
/// 2026-10-17 census sample no Error was fixed by such code. Logged once per copy and seam, at Info.
pub fn copy_provides_defers(seam: &str) -> bool {
  let id = crate::definition::origin::copy_provides();
  if id == 0 {
    return false;
  }
  let key = arena::pin(seam);
  let mut state = state_mut!();
  if let Some(copy) = state.copy_provides_copies.get_mut(id as usize - 1)
    && copy.deferred.insert(key)
  {
    let file = copy.file.clone();
    drop(state);
    Info!(
      "provide",
      seam,
      s!(
        "The paper's {file} defers code to the document ({seam}); not registered: its binding stands in for that code"
      )
    );
  }
  true
}

/// Is `token` one of LaTeX's document hooks (`\@begindocumenthook`, `\@enddocumenthook`), which a stand-in's copy read
/// now writes — `\g@addto@macro`, ltxgrid's `\prepdef`, a `\def` —, so that the write is document-time code, which the
/// copy does not register, as it does not its `\AtBeginDocument` code ([`copy_provides_defers`], Info)? ltxgrid's
/// `\prepdef\@begindocumenthook{\open@column@one\@ne\set@colht…}` (qm2008_abs.cls:3233, snp.cls; REVTeX 4 copies
/// routed to the revtex4 binding) ran its page grid over the binding's names at `\begin{document}`: 7 "Missing number"
/// Warnings in 0805.2253, 0806.0481, 0805.4759.
pub fn copy_provides_defers_hook_write(token: &Token) -> bool {
  crate::definition::origin::copy_provides() != 0
    && token.with_cs_name(|cs| matches!(cs, "\\@begindocumenthook" | "\\@enddocumenthook"))
    && token.with_cs_name(copy_provides_defers)
}

/// Put lthooks' code registration (`\AddToHook code`, the inner macro latex.ltx's `\AddToHook` hands the hook name,
/// label and code: `\hook_gput_code:nnn{#1}{#2}{#3}`) under `\lx@copy@provides@AddToHook`, which registers nothing
/// ([`copy_provides_defers`]), while `on` — a stand-in's copy is read — and back after. The kernel's
/// own meaning is kept as `\lx@copy@provides@saved@AddToHook`. No-op where the format has no hooks or no seam is
/// defined.
pub fn swap_copy_provides_hook_seam(on: bool) {
  let seam = T_CS!("\\AddToHook code");
  let saved = T_CS!("\\lx@copy@provides@saved@AddToHook");
  let wrapper = T_CS!("\\lx@copy@provides@AddToHook");
  let set = |token: &Token, meaning: Stored| {
    let key = token.pin_cs_name();
    state_mut!().assign_internal(TableName::Meaning, key, meaning, Some(Scope::Global));
  };
  if on {
    if let (Some(kernel), Some(wrap)) = (lookup_meaning(&seam), lookup_meaning(&wrapper)) {
      set(&saved, kernel);
      set(&seam, wrap);
    }
  } else if let Some(kernel) = lookup_meaning(&saved) {
    set(&seam, kernel);
    set(&saved, Stored::None);
  }
}

/// Begin a stand-in binding's load ([`crate::definition::origin::StandInLoadGuard`]): no name of its own assigned yet
/// ([`State::stand_in_loads`]); a stand-in it loads records its own apart.
pub fn begin_stand_in_load() {
  let mut state = state_mut!();
  state.stand_in_loads.push(Vec::new());
}

/// A stand-in binding's code makes the definitions of `_file`'s binding without loading it (svjour3_cls.rs over
/// svjour's, jhep_cls.rs `jhep_definitions`): a file it is built on. Read at build time, as `LoadClass!` is
/// (`latexml_codegen` binding_names.rs); at run time there is nothing to do.
pub fn note_stand_in_file(_file: &str) {}

/// End the stand-in binding's load [`begin_stand_in_load`] began: its names are the last load's
/// ([`State::stand_in_last_load`]), and, when the stand-in binding loading it requested it in its own code
/// (`into_outer`, `StandInLoadGuard::loaded_by`), that binding's too.
pub fn end_stand_in_load(into_outer: bool) {
  let mut state = state_mut!();
  if let Some(load) = state.stand_in_loads.pop() {
    // (a stand-in its own code loads is part of its command set: the diagrams binding's `diagrams.tex`, whose names
    // are Paul Taylor's package's, hep-ph9609379; not one a file it loads requests — OmniBus's aas_macros under
    // asme2ej, 2309.12017, or nature-pre, 2102.01782, 2111.09589, swelled their sets from 22 and 3 names to 87 and 68)
    if into_outer && let Some(outer) = state.stand_in_loads.last_mut() {
      outer.extend(load.iter().copied());
    }
    state.stand_in_last_load = load;
  }
}

/// Every name the latest stand-in binding's own code assigned ([`State::stand_in_last_load`]).
pub fn stand_in_last_load_names() -> rustc_hash::FxHashSet<SymStr> {
  state!().stand_in_last_load.iter().copied().collect()
}

/// Begin a provide-only load: no name assigned in it yet.
pub fn reset_provide_only_assigned() {
  let mut state = state_mut!();
  state.provide_only_assigned.clear();
  state.provide_only_loaded.clear();
}

/// End a provide-only load: the files first loaded during it (but the fallback class itself) loaded only what they
/// could provide, so they are marked unloaded again — `<file>_loaded`, its `.ltxml_loaded` twin, `_load_attempted` and
/// the kernel's `\ver@<file>` — and a later `\usepackage`/`\RequirePackage` of one loads it whole
/// (`\documentstyle[graphics,myjunkx]{article}\usepackage{graphicx}`: graphicx's keyval `\includegraphics`).
pub fn end_provide_only() {
  let files = std::mem::take(&mut state_mut!().provide_only_loaded);
  for file in files {
    if file == "OmniBus.cls" {
      continue;
    }
    mark_unloaded(&file);
  }
}

/// Mark `file` (`amsthm.sty`) as not loaded, globally: its `<file>_loaded`, the `.ltxml_loaded` twin, the raw load's
/// `_raw_loaded` and `_load_attempted` are cleared and the kernel's `\ver@<file>` and `\opt@<file>` are undefined, so
/// `\@ifpackageloaded` is false, no option clash is checked, and a later `\usepackage`/`\RequirePackage` loads it
/// again — the binding and the raw file it reads. The definitions it made stay in force. Used when a load provided
/// only part of a file ([`end_provide_only`]) and for a binding's borrowed package and the files it loaded
/// (`binding::content::require_package_borrowed`).
pub fn mark_unloaded(file: &str) {
  for flag in ["_loaded", ".ltxml_loaded", "_raw_loaded", "_load_attempted"] {
    if lookup_bool(&s!("{file}{flag}")) {
      assign_value(&s!("{file}{flag}"), false, Some(Scope::Global));
    }
  }
  for kernel in ["ver", "opt"] {
    assign_meaning(
      &T_CS!(s!("\\{kernel}@{file}")),
      Stored::None,
      Some(Scope::Global),
    );
  }
}

/// Begin a borrow (`binding::content::require_package_borrowed`): no file loaded by it yet. Returns the list of an
/// enclosing borrow, which [`end_borrow`] puts back.
pub fn begin_borrow() -> Vec<String> { std::mem::take(&mut state_mut!().borrowed_loaded) }

/// End a borrow: the files first marked loaded during it (`borrowed_loaded`) are marked unloaded ([`mark_unloaded`]),
/// and the enclosing borrow's list is put back.
pub fn end_borrow(outer: Vec<String>) {
  let files = std::mem::replace(&mut state_mut!().borrowed_loaded, outer);
  for file in files {
    mark_unloaded(&file);
  }
}

/// Has the document unloaded `file` (`amsthm.sty`), which a class binding marked loaded on its class's behalf, by
/// letting its `\ver@<file>` to `\relax` or `\undefined`? LaTeX's loaded test is that macro (latex.ltx `\@ifl@aded`:
/// `\expandafter\ifx\csname ver@#2.#1\endcsname\relax`, true for both), which a binding load defines (content.rs, Perl
/// Package.pm:2326). The rule is narrow, as floatrow's marks are (user ruling 2026-10-14: no general loader `\ver@`
/// rule; floatrow_sty.rs): only a file a binding recorded as `<file>:class_marked` — ams_support_sty.rs for amsart's
/// `\@namedef{ver@amsthm.sty}` (amsart.cls:41-42; amsproc, amsbook alike) — is so taken back; every other file keeps
/// the loader's own record. The amsart idiom is `\expandafter\let\csname ver@amsthm.sty\endcsname\relax` before
/// `\usepackage{amsthm}` (1510.08833, 1704.05671, 1707.00258, 1611.00843, 2106.07418, 2304.10644). Perl's loader reads
/// only `<file>_loaded` (Package.pm:2327-2329), KNOWN_PERL_ERRORS #720.
pub fn unmarked_by_document(file: &str) -> bool {
  if !lookup_bool(&s!("{file}:class_marked")) || !lookup_bool(&s!("{file}_loaded")) {
    return false;
  }
  match lookup_meaning(&T_CS!(s!("\\ver@{file}"))) {
    None => true,
    Some(ver) => lookup_meaning(&T_CS!("\\relax")).is_some_and(|relax| ver == relax),
  }
}

/// Is `file` (`amsmath.sty`, `memoir.cls`) loaded, as LaTeX asks it (`\@ifpackageloaded`, `\@ifclassloaded`: latex.ltx
/// `\@ifl@aded`, `\ver@<file>` defined and not `\relax`)? One answer on every load path: a binding's load and a raw
/// file's define the macro (Package.pm:2343, :2393), and so do a class's or a document's own marks (floatrow.sty:34,
/// `\@namedef{ver@…}`) and their removals (fontenc.sty's tail, a document's `\let\ver@amsthm.sty\relax`). Perl's
/// `\@ifl@aded` reads the loader's records (latex_constructs.pool.ltxml:946-953), which a binding may clear so that the
/// next request runs it again ([`load_recorded`]; aa.cls.ltxml:57): OXIDIZED_DESIGN_DIVERGENCES #1015.
pub fn file_loaded(file: &str) -> bool {
  lookup_meaning(&T_CS!(s!("\\ver@{file}"))).is_some_and(|ver| {
    !matches!(ver, Stored::None)
      && Some(&ver) != lookup_meaning(&crate::token::TOKEN_RELAX).as_ref()
  })
}

/// `\@ifpackageloaded{name}` ([`file_loaded`]).
pub fn package_loaded(name: &str) -> bool { file_loaded(&s!("{name}.sty")) }

/// `\@ifclassloaded{name}` ([`file_loaded`]).
pub fn class_loaded(name: &str) -> bool { file_loaded(&s!("{name}.cls")) }

/// Has the loader recorded a load of `file`: its binding's or a stand-in's (`<file>_loaded`) or its raw TeX's
/// ([`raw_loaded`])? The loader's own question (Package.pm:2328-2330, :2363; `DefAutoload`, :1096), not LaTeX's
/// ([`file_loaded`]): it says whether the definitions were read here, and a binding clears it to be read again.
pub fn load_recorded(file: &str) -> bool { lookup_bool(&s!("{file}_loaded")) || raw_loaded(file) }

/// Did the binding of this very name load `file` (`<file>.ltxml_loaded`, Package.pm:2332), not a stand-in's?
pub fn binding_loaded(file: &str) -> bool { lookup_bool(&s!("{file}.ltxml_loaded")) }

/// Was `file`'s raw TeX read (`<file>_raw_loaded`, OXIDIZED_DESIGN #23)?
pub fn raw_loaded(file: &str) -> bool { lookup_bool(&s!("{file}_raw_loaded")) }

/// Record `file` loaded for a binding that stands in for it (thmtools for thm-patch.sty, aipproc for aipxfm.sty), as
/// the original's own load does: the loader's record, so a later request is a no-op, and `\ver@<file>` (`\fmtversion`,
/// Package.pm:2343) unless the file is marked already.
pub fn mark_loaded(file: &str) {
  assign_value(&s!("{file}_loaded"), true, Some(Scope::Global));
  if !file_loaded(file)
    && let Some(fmtversion) = lookup_meaning(&T_CS!("\\fmtversion"))
  {
    assign_meaning(&T_CS!(s!("\\ver@{file}")), fmtversion, Some(Scope::Global));
  }
}

/// Take back a binding's load of `file` that its original does not make (revtex4_support's hyperref, which revtex4-2.cls
/// never loads): its record, so the document's own request runs the binding again, and `\ver@<file>`, so
/// `\@ifpackageloaded` is false until then. The definitions stay; the binding's other records too ([`mark_unloaded`]
/// clears them all).
pub fn unmark_loaded(file: &str) {
  assign_value(&s!("{file}_loaded"), Stored::None, Some(Scope::Global));
  assign_meaning(
    &T_CS!(s!("\\ver@{file}")),
    Stored::None,
    Some(Scope::Global),
  );
}

/// Run `read` with `file` marked loaded in the current group, its record and `\ver@<file>`, where it is not loaded
/// and not recorded (a recorded load the document unmarked keeps its record): cleveref's binding reads cleveref.sty as
/// if amsmath were loaded (Perl cleveref.sty.ltxml:23-27).
pub fn with_pretended_load<R>(file: &str, read: impl FnOnce() -> R) -> R {
  if file_loaded(file) || load_recorded(file) {
    return read();
  }
  let (record, ver) = (s!("{file}_loaded"), T_CS!(s!("\\ver@{file}")));
  let was = lookup_meaning(&ver);
  assign_value(&record, true, Some(Scope::Local));
  if let Some(fmtversion) = lookup_meaning(&T_CS!("\\fmtversion")) {
    assign_meaning(&ver, fmtversion, Some(Scope::Local));
  }
  let result = read();
  assign_value(&record, Stored::None, Some(Scope::Local));
  assign_meaning(&ver, was.unwrap_or(Stored::None), Some(Scope::Local));
  result
}

/// Run `read`, a read of `file` that must not use it up (colordvi's of dvipsnam.def), and put `file`'s load records
/// back as they were.
pub fn keeping_load_records<R>(file: &str, read: impl FnOnce() -> R) -> R {
  let flags = ["_raw_loaded", "_loaded", "_load_attempted"].map(|flag| s!("{file}{flag}"));
  let was = flags.clone().map(|flag| lookup_bool(&flag));
  let result = read();
  for (flag, was) in flags.iter().zip(was) {
    assign_value(flag, was, Some(Scope::Global));
  }
  result
}

/// Is `token`'s current meaning a fallback class's guess (`DefinitionOrigin::Fallback`), a kernel stub
/// (`DefinitionOrigin::Stub`) or a borrowed package's (`DefinitionOrigin::Borrowed`), which a document's own
/// `\newcommand` may replace?
pub fn is_fallback_meaning(token: &Token) -> bool { fallback_meaning_origin(token).is_some() }

/// The origin of `token`'s current meaning when it is a fallback guess, a kernel stub or a borrowed package's
/// ([`is_fallback_meaning`]): `Fallback`, `Stub` or `Borrowed`, whatever kind of definition it is (only macros record
/// their own origin, `Definition::get_origin`; amsthm's proof is a constructor).
pub fn fallback_meaning_origin(
  token: &Token,
) -> Option<crate::definition::origin::DefinitionOrigin> {
  use crate::definition::origin::DefinitionOrigin;
  meaning_standing(token).filter(|origin| {
    matches!(
      origin,
      DefinitionOrigin::Fallback | DefinitionOrigin::Stub | DefinitionOrigin::Borrowed
    )
  })
}

/// Whose addition `token`'s current meaning is: `Plain`, `Pool` or `Binding` for a name the LaTeX format lacks that plain
/// TeX, LaTeXML's kernel or a class's binding made; whether TeX has it is for `binding::additions` to say.
pub fn addition_layer(token: &Token) -> Option<crate::definition::origin::DefinitionOrigin> {
  use crate::definition::origin::DefinitionOrigin;
  meaning_standing(token).filter(|origin| {
    matches!(
      origin,
      DefinitionOrigin::Plain | DefinitionOrigin::Pool | DefinitionOrigin::Binding
    )
  })
}

/// Is `token`'s current meaning the LaTeX format's, or LaTeXML's kernel's version of it?
pub fn is_format_name(token: &Token) -> bool { state!().is_format_meaning(meaning_key(token)) }

/// `token`'s standing in [`State::fallback_meanings`].
fn meaning_standing(token: &Token) -> Option<crate::definition::origin::DefinitionOrigin> {
  let state = state!();
  if state.fallback_meanings.is_empty() {
    return None;
  }
  state.fallback_meanings.get(&meaning_key(token)).copied()
}

/// A borrowing binding's claim on the borrowed names its real package defines too: their meanings no longer carry the
/// borrowed mark (`DefinitionOrigin::Borrowed`, [`fallback_meaning_origin`]), so they are the binding's own, as if it
/// had defined them again at its own origin, and a later file's `\newcommand`/`\newenvironment` of them is refused
/// as LaTeX refuses it ("Command … already defined"), not honoured. ntheorem.sty's `[amsthm]` option defines
/// `\proofname` and `{proof}` (ntheorem.sty:668-711), which its binding takes from the borrowed amsthm; theorem.sty's
/// `\newskip\theorempreskipamount` (theorem.sty:122-123) likewise. A name whose meaning is not borrowed is left
/// alone.
pub fn claim_borrowed_meanings(names: &[&str]) {
  use crate::definition::origin::{DefinitionOrigin, stand_in_loading};
  let keys: Vec<SymStr> = names
    .iter()
    .map(|name| meaning_key(&crate::T_CS!(*name)))
    .collect();
  let mut state = state_mut!();
  for key in keys {
    // (its own too where the paper loaded the package first, so nothing was borrowed: jmlr2e after amsthm, 2305.16795)
    if stand_in_loading() {
      state.stand_in_meanings.insert(key);
    }
    if state.fallback_meanings.get(&key) == Some(&DefinitionOrigin::Borrowed) {
      state.fallback_meanings.remove(&key);
    }
  }
}

/// Mark the names of `names` that have a meaning as taken later than the paper (`DefinitionOrigin::LaterName`): a later
/// release of their package made them, so the paper's own definition takes them (`latex_constructs::later_name_taken`).
/// The mark stands with the present meaning: any assignment ends it, and the end of the group that holds the meaning. A
/// name free for another reason (a stub, a guess, a borrowing, plain TeX's) keeps that standing.
pub fn mark_later_names(names: &[&str]) {
  use crate::definition::origin::DefinitionOrigin;
  let keys: Vec<SymStr> = names
    .iter()
    .map(|name| meaning_key(&crate::T_CS!(*name)))
    .collect();
  let mut state = state_mut!();
  for key in keys {
    let has_meaning = state
      .meaning
      .get(&key)
      .and_then(|stack| stack.front())
      .is_some_and(|meaning| !matches!(meaning, Stored::None));
    let standing = state.fallback_meanings.get(&key).copied();
    if has_meaning
      && matches!(
        standing,
        None | Some(DefinitionOrigin::Binding | DefinitionOrigin::Pool)
      )
    {
      state.journal_touch(TableName::Meaning, key);
      state.stand_with_meaning(key, Some(DefinitionOrigin::LaterName));
    }
  }
}

/// Is `token`'s current meaning marked as taken later than the paper ([`mark_later_names`])?
pub fn is_later_name(token: &Token) -> bool {
  meaning_standing(token) == Some(crate::definition::origin::DefinitionOrigin::LaterName)
}

// SAFETY
// any method which does not return a borrowed piece of data should be package-level
// so that the global singleton State can get locked+unlocked during the same call
// thus entirely AVOIDING possible runtime panics due to RefCell lock races.
// TODO: Should this be a prelude?

/// assigns a `Stored` value at the given key and scope
/// Direct mirror of Perl's free-function form
/// `LaTeXML::Core::State::assign_internal($STATE, $table, $key, $value, $scope)`
/// (Core/State.pm L140). Bypasses every dialect / lock / let-chase / admission
/// layer Rust has accreted on top of the table mutation; used by the dump
/// loader (Core/Dumper.pm `V/Cc/Mc/Sc/Lc/Uc/Dc/Im/I/Lt`) so the dump replay
/// matches Perl exactly: one record == one `assign_internal` call.
pub fn assign_internal<T: Into<Stored>>(
  table_name: TableName,
  key: SymStr,
  value: T,
  scope: Option<Scope>,
) {
  state_mut!().assign_internal(table_name, key, value.into(), scope);
}

/// Bind `key` to `value` in the value table — Perl's `AssignValue`.
///
/// [`Scope`] decides how long the binding lasts: [`Scope::Local`] expires with
/// the enclosing TeX group, [`Scope::Global`] does not, [`Scope::Named`] applies
/// only while that scope is activated, and [`Scope::InPlace`] rebinds at the
/// frame the value was last bound in. Passing `None` takes the state's current
/// default. Read back with [`lookup_value`], or one of the typed
/// [`lookup_string`] / [`lookup_number`] / [`lookup_bool`] accessors.
pub fn assign_value<T: Into<Stored>, S: Into<Option<Scope>>>(key: &str, value: T, scope: S) {
  state_mut!().assign_value(key, value, scope)
}

/// Assigns `value` to `key` globally and past the open assignment journal's rollback (Rust-only), as TeX never takes back
/// what it wrote to a file: no speculative run's undoing (a frontmatter rehearsal, a label's ink run) takes it back. Only
/// for a record TeX writes to a file and reads back on a later run — an aux-file label, imsart.sty's `\ead` `\safelabel`
/// that its `\printead` reads —, never for a value a rehearsal's own reading decides: that one must roll back with it.
/// OXIDIZED_DESIGN_DIVERGENCES #986.
pub fn assign_value_past_rollback(key: &str, value: impl Into<Stored>) {
  let mut state = state_mut!();
  state.assign_value(key, value, Some(Scope::Global));
  let key = arena::pin(key);
  if let Some(journal) = state.journal.as_mut() {
    journal.saved.remove(&(TableName::Value, key));
  }
}

/// assigns a `Stored` value 'inplace': replaces the front value in whatever frame
/// it was originally assigned in, without recording an undo entry.
/// This matches Perl's `assignValue(key, value, 'inplace')`.
/// Used for MODE changes in enter_horizontal (switches mode without creating a new binding).
pub fn assign_value_inplace(key: &str, value: impl Into<Stored>) {
  assign_value_inplace_sym(arena::pin(key), value)
}
/// Sym-keyed variant of `assign_value_inplace` — skip the per-call
/// `arena::pin(key)` for hot callers with a pre-pinned SymStr.
pub fn assign_value_inplace_sym(key_sym: SymStr, value: impl Into<Stored>) {
  let value = value.into();
  let state = &mut *state_mut!();
  state.journal_touch(TableName::Value, key_sym);
  let table = &mut state.value;
  if let Some(vvec) = table.get_mut(&key_sym)
    && let Some(front) = vvec.front_mut()
  {
    *front = value;
    return;
  }
  // If the value was never assigned, push globally (matching Perl behavior)
  let vvec = table.entry(key_sym).or_default();
  vvec.push_front(value);
  // Find the locked frame and record the undo there
  for frame in &mut state.undo {
    if frame.locked {
      frame.table_mut(TableName::Value).insert(key_sym, 1);
      break;
    }
  }
}

/// A save-frame bookkeeping binding (`groupInitiator`, `BOUND_MODE`, the
/// frame id, an environment's group code…): always local to the current
/// frame, exempt from `\globaldefs` and the `\global` prefix — tex.web §1214
/// vs §274. See `State::assign_local_unconditional`.
pub fn assign_frame_value_sym<T: Into<Stored>>(key: SymStr, value: T) {
  state_mut!().assign_local_unconditional(TableName::Value, key, value.into());
}

/// [`assign_frame_value_sym`] with a string key.
pub fn assign_frame_value<T: Into<Stored>>(key: &str, value: T) {
  assign_frame_value_sym(arena::pin(key), value);
}

/// assigns a `Stored` value at the given (arena ticket!) key and scope
pub fn assign_value_sym<T: Into<Stored>, S: Into<Option<Scope>>>(key: SymStr, value: T, scope: S) {
  let value = value.into();
  let scope = scope.into();
  state_mut!().assign_internal(TableName::Value, key, value, scope);
}

/// inline lookup_value after which globally assign an empty Tokens() to undo
pub fn remove_value(key: &str) -> Option<Stored> { remove_value_sym(arena::pin(key)) }

/// `remove_value` variant for hot call sites with a pre-pinned SymStr (see
/// `crate::pin!`) — added for `after_assignment`, which fires on every
/// `\def`/`\let`/register assignment.
pub fn remove_value_sym(key_sym: SymStr) -> Option<Stored> {
  let mut state = state_mut!();
  state.journal_touch(TableName::Value, key_sym);
  match state.value.get_mut(&key_sym) {
    None => None,
    Some(vvec) => match vvec.front_mut() {
      None | Some(&mut Stored::None) => None,
      Some(found) => Some(std::mem::take(found)),
    },
  }
}
/// Replaces the value in question with `Stored::None` (see `checkin_value` for returning it)
pub fn checkout_value(key: &str) -> Option<Stored> {
  let key = arena::pin(key);
  let mut state = state_mut!();
  state.journal_touch(TableName::Value, key);
  match state.value.get_mut(&key) {
    None => None,
    Some(vvec) => vvec.front_mut().map(std::mem::take),
  }
}
/// Returns a value into its `Stored::None` placeholder (see `checkout_value` for taking it)
pub fn checkin_value(key: &str, value: Stored) {
  let key_sym = arena::pin(key);
  let mut state = state_mut!();
  state.journal_touch(TableName::Value, key_sym);
  match state.value.get_mut(&key_sym) {
    None => {
      // Key was never assigned — silently ignore the checkin
      emit_warn(
        "internal",
        "state",
        &format!("checkin_value called for unknown key '{key}'"),
      );
    },
    Some(vvec) => match vvec.front_mut() {
      None => {
        emit_warn(
          "internal",
          "state",
          &format!("checkin_value called with empty value stack for key '{key}'"),
        );
      },
      Some(found) => {
        match found {
          Stored::None => std::mem::replace(found, value),
          _ => panic!("checkin_value should only be called after checkout_value"),
        };
      },
    },
  }
}
/// manage a (global) list of values
pub fn push_value<T: Into<Stored>>(key: &str, value: T) -> Result<()> {
  let key_sym = arena::pin(key);
  let value = value.into();
  // Capture any BUG-path message, but raise the Error! *after* the state_mut!()
  // borrow is dropped — Error! reads MAX_ERRORS, and a live mutable borrow there
  // panics "RefCell already mutably borrowed" (tikz-cd 2001.08973).
  let bug: Option<String> = {
    let mut state = state_mut!();
    state.journal_touch(TableName::Value, key_sym);
    if !state.value.contains_key(&key_sym) {
      state.assign_internal(
        TableName::Value,
        key_sym,
        Stored::VecDequeStored(VecDeque::new()),
        Some(Scope::Global),
      );
    }
    match state.value.get_mut(&key_sym).unwrap().front_mut() {
      Some(&mut Stored::VecDequeStored(ref mut front)) => {
        front.push_back(value);
        None
      },
      // auto-vivify, if None
      Some(ref mut field) if matches!(field, Stored::None) => {
        let mut new_vdq = VecDeque::new();
        new_vdq.push_back(value);
        **field = Stored::VecDequeStored(new_vdq);
        None
      },
      // Convert Strings (immutable array) to VecDequeStored for push — matches Perl auto-vivification
      Some(ref mut field) if matches!(field, Stored::Strings(_)) => {
        let existing: VecDeque<Stored> = if let Stored::Strings(strings) = &**field {
          strings.iter().map(|s| Stored::String(*s)).collect()
        } else {
          VecDeque::new()
        };
        let mut new_vdq = existing;
        new_vdq.push_back(value);
        **field = Stored::VecDequeStored(new_vdq);
        None
      },
      other => Some(s!(
        "BUG: Tried to push_value into an unsupported Stored field! Field was: {other:?}"
      )),
    }
  };
  if let Some(message) = bug {
    // Lowercase category for consistency with engine convention.
    Error!("state", "Stored", message);
  }
  Ok(())
}
/// pops the last value in a named `Stored::VecDequeStored` queue, if any
pub fn pop_value(key: &str) -> Result<Option<Stored>> {
  let key_sym = arena::pin(key);
  // Compute the pop result under the borrow, then raise the BUG Error! *after*
  // dropping it — Error! reads MAX_ERRORS, which panics under a live mutable
  // borrow (mirrors push_value; tikz-cd 2001.08973).
  let popped: std::result::Result<Option<Stored>, ()> = {
    let mut state = state_mut!();
    state.journal_touch(TableName::Value, key_sym);
    if !state.value.contains_key(&key_sym) {
      state.assign_internal(
        TableName::Value,
        key_sym,
        Stored::VecDequeStored(VecDeque::new()),
        Some(Scope::Global),
      );
    }
    if let Some(&mut Stored::VecDequeStored(ref mut front)) =
      state.value.get_mut(&key_sym).unwrap().front_mut()
    {
      Ok(front.pop_back())
    } else {
      Err(())
    }
  };
  match popped {
    Ok(v) => Ok(v),
    Err(()) => {
      Error!(
        "State",
        "Stored",
        "BUG: Tried to pop_value from a non-vecdeque value key!"
      );
      Ok(None)
    },
  }
}
/// Check if the Value table contains a given key
pub fn has_value(key: &str) -> bool { has_value_sym(arena::pin(key)) }
/// Sym-keyed variant of `has_value` — avoids the per-call `arena::pin(key)`.
pub fn has_value_sym(key_sym: SymStr) -> bool {
  match state!().value.get(&key_sym) {
    None => false,
    Some(list) => match list.front() {
      None => false,
      Some(v) => !matches!(v, &Stored::None),
    },
  }
}
/// Pushes Tokens into a `Stored::Tokens` value when defined,
/// or assigns when new.
pub fn push_tokens(key: &str, value: Tokens) {
  let mut state = state_mut!();
  match state.lookup_value_mut(key) {
    Some(Stored::Tokens(tks)) => tks.unlist_mut().extend(value.unlist()),
    // Perl `pushValue` (State.pm:218-223) creates a missing list globally: a `\vadjust` inside a group
    // (`Alpha {\vadjust{Bravo}} Charlie.`) kept its material past the group's end, where a local list was lost
    // (guard `box_primitives::vadjust`).
    None | Some(Stored::None) => {
      state.assign_value(key, Stored::Tokens(value), Some(Scope::Global))
    },
    Some(other) => panic!("Can only push_tokens into a Stored::Tokens, but got {other:?}"),
  }
}

/// Appends a digested box to the `Stored::VecDigested` list under `key`, creating the list globally when missing (as
/// [`push_tokens`], Perl `pushValue`, State.pm:218-223).
pub fn push_digested(key: &str, value: Digested) {
  let mut state = state_mut!();
  match state.lookup_value_mut(key) {
    Some(Stored::VecDigested(list)) => list.push(value),
    None | Some(Stored::None) => {
      state.assign_value(key, Stored::VecDigested(vec![value]), Some(Scope::Global))
    },
    Some(other) => panic!("Can only push_digested into a Stored::VecDigested, but got {other:?}"),
  }
}

/// Take the list [`push_tokens`] or [`push_digested`] has built under `key`, leaving it empty in place; `None` when
/// there is none.
pub fn take_pushed(key: &str) -> Option<Stored> {
  match state_mut!().lookup_value_mut(key) {
    Some(Stored::Tokens(tks)) => Some(Stored::Tokens(std::mem::take(tks))),
    Some(Stored::VecDigested(list)) => Some(Stored::VecDigested(std::mem::take(list))),
    _ => None,
  }
}

/// Make `value` the list under `key` again, in place: what [`take_pushed`] took, the list built since dropped.
pub fn restore_pushed(key: &str, value: Option<Stored>) {
  let mut state = state_mut!();
  match (state.lookup_value_mut(key), value) {
    (Some(slot @ (Stored::Tokens(_) | Stored::VecDigested(_))), Some(value)) => *slot = value,
    (Some(slot @ (Stored::Tokens(_) | Stored::VecDigested(_))), None) => *slot = Stored::None,
    (None | Some(Stored::None), Some(value)) => state.assign_value(key, value, Some(Scope::Global)),
    _ => {},
  }
}

/// The value bound to `key`, or `None` when nothing is bound — Perl's
/// `LookupValue`.
///
/// Returns whatever [`Stored`] variant was assigned, so a caller that knows the
/// type usually wants [`lookup_string`] / [`lookup_number`] / [`lookup_bool`]
/// instead. Clones the value; [`with_value`] lends it when inspecting is enough.
pub fn lookup_value(key: &str) -> Option<Stored> { state!().lookup_value(key).cloned() }
pub fn with_value<R, FnR>(key: &str, caller: FnR) -> R
where FnR: FnOnce(Option<&Stored>) -> R {
  caller(state!().lookup_value(key))
}
/// Sym-keyed variant of `with_value` — avoids the per-call `arena::pin(key)`.
pub fn with_value_sym<R, FnR>(key: SymStr, caller: FnR) -> R
where FnR: FnOnce(Option<&Stored>) -> R {
  caller(state!().lookup_value_sym(key))
}
pub fn with_value_mut<R, FnR>(key: &str, caller: FnR) -> R
where FnR: FnOnce(Option<&mut Stored>) -> R {
  caller(state_mut!().lookup_value_mut(key))
}
/// `\fontdimen<p>` of the font whose parameter array is stored under `key`,
/// in sp (Perl's `$$fontinfo{data}`, TeX_Fonts.pool.ltxml:131-137); `None`
/// when the font has no array yet or `p` lies past its end.
pub fn font_parameter(key: &str, p: usize) -> Option<i64> {
  with_value(key, |value| match value {
    Some(Stored::FontDimens(params)) => p
      .checked_sub(1)
      .and_then(|index| params.borrow().get(index).copied()),
    _ => None,
  })
}

/// Give the font whose array is stored under `key` its parameters, in sp:
/// Perl's `\font` filling a new font's `$$fontinfo{data}` from its metric
/// (TeX_Fonts.pool.ltxml:108-117). Unbound by any group, as a font is.
pub fn assign_font_parameters(key: &str, params: Vec<i64>) {
  assign_value_inplace(key, Stored::FontDimens(Rc::new(RefCell::new(params))));
}

/// Set `\fontdimen<p>` of the font whose array is stored under `key`; a
/// parameter past its end grows it with zeros (TeX_Fonts.pool.ltxml:138-146,
/// tex.web §580), and a font without one gets an array of its own — as TeX's
/// `\nullfont` has parameters, where Perl's setter does nothing for a font
/// without data (:141). Written in
/// place and so global, as every font parameter assignment is (tex.web §1253):
/// the array is created unbound by any group, whatever `\globaldefs`. Returns
/// false, assigning nothing, for parameter 0 or one past TeX's font memory
/// ([`font::FONT_MEM_SIZE`]).
pub fn set_font_parameter(key: &str, p: usize, value: i64) -> bool {
  let Some(index) = p
    .checked_sub(1)
    .filter(|&index| index < font::FONT_MEM_SIZE)
  else {
    return false;
  };
  let set = |params: &mut Vec<i64>| {
    if params.len() <= index {
      params.resize(index + 1, 0);
    }
    params[index] = value;
  };
  let existing = with_value(key, |stored| match stored {
    Some(Stored::FontDimens(params)) => Some(Rc::clone(params)),
    _ => None,
  });
  match existing {
    Some(params) => {
      // (a font's parameter is written in loops: the key's pinned only for a journal or a watch)
      if WRITES_WATCHED.get() {
        state_mut!().journal_touch(TableName::Value, arena::pin(key));
      }
      set(&mut params.borrow_mut())
    },
    None => {
      let mut params = Vec::new();
      set(&mut params);
      assign_font_parameters(key, params);
    },
  }
  true
}

/// A binding's document-wide state, one value of the Value table: bound globally, as the `\global` macros and registers
/// of the package it stands for are, so a rollback (`begin_assignment_journal`: a rehearsal, a title-page check) puts it
/// back, where a thread-local would keep what the discarded run did (`FRONTMATTER_SINGLE_ENGINE_PLAN.md` "What a rollback
/// leaves"). It changes in place, unless an open journal holds it: the first change under a journal works on a copy, so a
/// list a binding grows costs no more than a thread-local's outside one.
pub struct DocumentState<T> {
  key:   &'static str,
  state: std::marker::PhantomData<fn() -> T>,
}

impl<T: Clone + Default + 'static> DocumentState<T> {
  pub const fn new(key: &'static str) -> Self {
    Self {
      key,
      state: std::marker::PhantomData,
    }
  }

  /// Read the state; the default where nothing was changed yet.
  pub fn read<R>(&self, read: impl FnOnce(&T) -> R) -> R {
    let held = with_value(self.key, |stored| match stored {
      Some(Stored::Opaque(held)) => Some(Rc::clone(held)),
      _ => None,
    });
    match held.as_ref().and_then(|held| held.downcast_ref::<T>()) {
      Some(state) => read(state),
      None => read(&T::default()),
    }
  }

  /// Change the state; `change` must not reach this same state again.
  pub fn update<R>(&self, change: impl FnOnce(&mut T) -> R) -> R {
    let key = arena::pin(self.key);
    let held = {
      let state = &mut *state_mut!();
      state.journal_touch(TableName::Value, key);
      state
        .value
        .get_mut(&key)
        .and_then(VecDeque::front_mut)
        .map(std::mem::take)
    };
    let bound = held.is_some();
    let mut own: Rc<dyn std::any::Any> = match held {
      Some(Stored::Opaque(held)) if held.is::<T>() => held,
      _ => Rc::new(T::default()),
    };
    if Rc::get_mut(&mut own).is_none() {
      let copy = own.downcast_ref::<T>().cloned().unwrap_or_default();
      own = Rc::new(copy);
    }
    let result = Rc::get_mut(&mut own)
      .and_then(|state| state.downcast_mut::<T>())
      .map(change)
      .expect("a state held once, of its type");
    if bound {
      assign_value_inplace_sym(key, Stored::Opaque(own));
    } else {
      assign_value_sym(key, Stored::Opaque(own), Some(Scope::Global));
    }
    result
  }
}

/// Note for an open assignment journal that the box in the register `key` is about to have its dimension `property` set
/// (`\\wd`, `\\ht`, `\\dp`): a property of the box itself, which no binding's value holds. Also ends the watch held
/// ([`watch_state`]).
pub fn journal_box_dimension(key: &str, property: &'static str) {
  if !WRITES_WATCHED.get() {
    return;
  }
  set_watch(0);
  if !JOURNAL_GUARD_LIVE.get() {
    return;
  }
  let a_box = with_value(key, |stored| match stored {
    Some(Stored::Digested(a_box)) => Some(a_box.clone()),
    _ => None,
  });
  if let Some(a_box) = a_box
    && let Some(journal) = state_mut!().journal.as_mut()
  {
    let value = crate::BoxOps::get_property(&a_box, property)
      .as_deref()
      .cloned();
    journal.box_dimensions.push((a_box, property, value));
  }
}

/// The input stream stored under `key` (`\\openin`'s), to read it or close it: a mouth changes in place, so under an open
/// assignment journal the first one to change it works on a copy of its own, in the stream's place, and a rollback gives the
/// document's back where it stood. A `\\read` in a rehearsal (a frontmatter field, a title page) took the document's next line.
pub fn input_stream_to_change(key: &str) -> Option<Rc<RefCell<mouth::Mouth>>> {
  let mouth = with_value(key, |stored| match stored {
    Some(Stored::Mouth(mouth)) => Some(Rc::clone(mouth)),
    _ => None,
  })?;
  let key_sym = arena::pin(key);
  let copying = {
    let state = state!();
    JOURNAL_GUARD_LIVE.get()
      && state
        .journal
        .as_ref()
        .is_some_and(|journal| !journal.saved.contains_key(&(TableName::Value, key_sym)))
  };
  if !copying {
    return Some(mouth);
  }
  let copy = Rc::new(RefCell::new(mouth.borrow_mut().copy_for_a_rollback()));
  assign_value_inplace_sym(key_sym, Stored::Mouth(Rc::clone(&copy)));
  Some(copy)
}

/// Undo-stack depth (open TeX groups) — pass-1 streaming telemetry.
pub fn undo_depth() -> usize { state!().undo.len() }

thread_local! {
  /// The save-stack depth at which an interleaved build step began (`None` =
  /// not building, or building after digestion the eager way).
  static BUILD_FLOOR: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// Run a build step (a fragment's `Document::absorb`) that the streaming
/// driver interleaves with digestion. Eager Rust and Perl build AFTER
/// digestion, outside every group, so a constructor's local `assign_value`
/// (the aligning context's `ALIGNING_NODE`, a frontmatter store, a
/// counter) never pops; interleaved, the same binding lands in whichever
/// digestion group is open at the seam and is popped at that group's end —
/// tikz-network under tufte-book streamed with a stale root-level aligning
/// context re-exposed by `\end{fullwidth}`, stamping `ltx_align_left` on
/// chapters 4-5 and the appendices. Bindings made at the depth the step
/// began at are therefore global for the step; the frames the build itself
/// pushes above that depth (collected environment frames) keep their local
/// bindings and pop as in eager.
pub fn with_build_floor<R>(f: impl FnOnce() -> R) -> R {
  let previous = BUILD_FLOOR.replace(Some(undo_depth()));
  let result = f();
  BUILD_FLOOR.set(previous);
  result
}

/// A bit of Perl "existence as truth" semantics mixed in with proper boolean lookup
pub fn lookup_bool(key: &str) -> bool { lookup_bool_sym(arena::pin(key)) }

/// `lookup_bool` variant for hot call sites with a pre-pinned SymStr
/// (see `crate::pin!`). Skips the per-call `arena::pin(key)` hash
/// lookup — significant on every-expansion hot paths. `SymStr` is a
/// `u32` wrapper (Copy), so it passes by value — no borrow overhead.
pub fn lookup_bool_sym(key: SymStr) -> bool {
  let state = state!();
  match state.lookup_value_sym(key) {
    None => false,
    Some(v) => v.into(),
  }
}

/// `lookup_string` variant using a pre-pinned SymStr key.
pub fn lookup_string_from_sym(key: SymStr) -> String {
  let state = state!();
  match state.lookup_value_sym(key) {
    None => String::new(),
    Some(v) => v.into(),
  }
}

/// [`lookup_string_from_sym`]'s value as its interned symbol (`pin!("")` when unset), without the `String`.
pub fn lookup_string_sym_from_sym(key: SymStr) -> SymStr {
  let state = state!();
  match state.lookup_value_sym(key) {
    None => pin!(""),
    Some(Stored::String(v)) => *v,
    Some(other) => arena::pin(String::from(other)),
  }
}

/// The current `MODE`, for the mode tests on every digested token: compare with `pin!("horizontal")`, or use
/// [`mode_ends_with`].
pub fn lookup_mode() -> SymStr { lookup_string_sym_from_sym(pin!("MODE")) }

/// Whether the current `MODE` ends with `suffix` (Perl's `lookupValue('MODE') =~ /vertical$/`).
pub fn mode_ends_with(suffix: &str) -> bool {
  arena::with(lookup_mode(), |mode| mode.ends_with(suffix))
}

/// like `lookup_value`, but casts the entry into a SymStr from the string interner
///  (`pin!("")` if None)
pub fn lookup_string_sym(key: &str) -> SymStr {
  let state = state!();
  match state.lookup_value(key) {
    None => pin!(""),
    Some(Stored::String(v)) => *v,
    Some(other) => arena::pin(other.to_string()),
  }
}
/// like `lookup_value`, but casts the entry into a String (empty if None)
pub fn lookup_string(key: &str) -> String {
  let state = state!();
  match state.lookup_value(key) {
    None => String::new(),
    // A list value has no scalar string form; return "" rather than leaking the
    // internal `VecDequeStored[…]`/`Strings` Debug repr (#315). Structural
    // access to list values is via the Rhai `LookupValue` binding, which
    // returns an array (mirroring Perl's `LookupValue` → arrayref).
    Some(v) if v.is_list() => String::new(),
    Some(v) => v.into(),
  }
}
/// like `lookup_value` but only recognizes Int, Bool and Number variants of Stored (default: 0)
pub fn lookup_int(key: &str) -> i64 { lookup_int_sym(arena::pin(key)) }

/// Perl `Conditional.pm:61-62`: bump the global conditional counter and
/// return the new id for the `IfFrame` (see [`State::if_count`]).
pub fn next_if_id() -> i64 {
  let mut state = state_mut!();
  state.if_count += 1;
  state.if_count
}
/// Perl `unshiftValue('if_stack', …)` (Conditional.pm:63): open a conditional (see
/// [`State::if_stack`]).
pub fn push_if_frame(frame: Rc<RefCell<crate::definition::conditional::IfFrame>>) {
  state_mut!().if_stack.push(frame);
}
/// The innermost active conditional, Perl `LookupValue('if_stack')->[0]`.
pub fn top_if_frame() -> Option<Rc<RefCell<crate::definition::conditional::IfFrame>>> {
  state!().if_stack.last().cloned()
}
/// Perl `shiftValue('if_stack')`: close the innermost active conditional.
pub fn pop_if_frame() -> Option<Rc<RefCell<crate::definition::conditional::IfFrame>>> {
  state_mut!().if_stack.pop()
}
/// The number of active conditionals.
pub fn if_stack_depth() -> usize { state!().if_stack.len() }
/// The active conditionals, each with its state as it is now, for [`restore_if_stack`] to put back.
pub fn if_stack_snapshot() -> Vec<(
  Rc<RefCell<crate::definition::conditional::IfFrame>>,
  crate::definition::conditional::IfFrame,
)> {
  state!()
    .if_stack
    .iter()
    .map(|frame| (Rc::clone(frame), frame.borrow().clone()))
    .collect()
}
/// Put the active conditionals back as [`if_stack_snapshot`] took them: the frames it held, their state as it was —
/// those a run opened dropped, those it closed (a `\fi` of its own matching one opened before it) open again.
pub fn restore_if_stack(
  snapshot: Vec<(
    Rc<RefCell<crate::definition::conditional::IfFrame>>,
    crate::definition::conditional::IfFrame,
  )>,
) {
  let frames = snapshot
    .into_iter()
    .map(|(frame, saved)| {
      *frame.borrow_mut() = saved;
      frame
    })
    .collect();
  state_mut!().if_stack = frames;
}
/// Perl `$LaTeXML::IF_LIMIT`: the runaway ceiling on conditional ids
/// (`0` = unlimited), set by `latexml.sty`'s `iflimit` option.
pub fn if_limit() -> i64 { state!().if_limit }
/// Set [`if_limit`] (Perl `latexml.sty.ltxml:101`).
pub fn set_if_limit(limit: i64) { state_mut!().if_limit = limit; }
/// The conditionals counted so far ([`State::if_count`]).
pub fn if_count() -> i64 { state!().if_count }
/// Put [`if_count`] back: a discarded run the read budget ended counts against no limit (latexml_engine sect05.rs
/// `speculative_run_read`).
pub fn set_if_count(count: i64) { state_mut!().if_count = count; }
/// Perl `Object.pm:163-168`: bump the global absorb counter and return it
/// (see [`State::absorb_count`]).
pub fn next_absorb_id() -> i64 {
  let mut state = state_mut!();
  state.absorb_count += 1;
  state.absorb_count
}
/// Perl `$LaTeXML::ABSORB_LIMIT`: the runaway ceiling on absorbed boxes
/// (`0` = unlimited), set by `latexml.sty`'s `absorblimit` option.
pub fn absorb_limit() -> i64 { state!().absorb_limit }
/// Set [`absorb_limit`] (Perl `latexml.sty.ltxml:104`).
pub fn set_absorb_limit(limit: i64) { state_mut!().absorb_limit = limit; }
/// `lookup_int` variant for hot call sites with a pre-pinned SymStr (see
/// `crate::pin!`). Skips the per-call `arena::pin(key)` hash lookup — the
/// sibling of [`lookup_bool_sym`].
pub fn lookup_int_sym(key: SymStr) -> i64 {
  let state = state!();
  match state.lookup_value_sym(key) {
    Some(Stored::Int(i)) => *i,
    Some(Stored::Bool(true)) => 1, // this is Perl's boolean -> integer semantics
    Some(Stored::Number(n)) => n.value_of(),
    _ => 0,
  }
}
/// `lookup_int` variant that never panics on a live mutable borrow.
///
/// Returns `None` when STATE is currently mutably borrowed (contention),
/// `Some(0)` when the key is absent/non-integer (matching `lookup_int`'s
/// default), else `Some(value)`.
///
/// This exists for the `Error!`/`Warn!` reporting path: an error can legitimately
/// be raised from inside a `state_mut()` scope (e.g. `push_value`'s BUG branch,
/// or any constructor `after_digest` holding the borrow). A plain `borrow()` there
/// panics "RefCell already mutably borrowed", aborting the whole conversion
/// (FATAL_panic; crashed tikz-cd 2001.08973 via `push_value("QED@stack", …)`).
/// The error reporter must be re-entrancy-safe regardless of what borrows are
/// held — degrade to "unknown" on contention rather than crash.
pub fn try_lookup_int(key: &str) -> Option<i64> {
  let state = state_root().try_borrow().ok()?;
  Some(match state.lookup_value(key) {
    Some(Stored::Int(i)) => *i,
    Some(Stored::Bool(true)) => 1,
    Some(Stored::Number(n)) => n.value_of(),
    _ => 0,
  })
}

/// [`try_lookup_int`]'s string counterpart: the string at `key`, `None` when it holds none or the state is borrowed.
pub fn try_lookup_string(key: &str) -> Option<String> {
  let state = state_root().try_borrow().ok()?;
  match state.lookup_value(key) {
    Some(Stored::String(s)) => Some(arena::with(*s, str::to_owned)),
    _ => None,
  }
}

/// [`assign_value`] globally on the reporting path, where the state may be borrowed (as [`try_lookup_int`]): whether
/// it was assigned.
pub fn try_assign_value_global(key: &str, value: Stored) -> bool {
  let Ok(mut state) = state_root().try_borrow_mut() else {
    return false;
  };
  state.assign_value(key, value, Some(Scope::Global));
  true
}

pub fn remove_vecdeque(key: &str) -> Option<VecDeque<Stored>> {
  match remove_value(key) {
    Some(Stored::VecDequeStored(v)) => Some(v),
    _ => None,
  }
}
/// convenience method to lookup the current value at the "font" key
pub fn lookup_font() -> Option<Rc<Font>> {
  // try_borrow, not state!()'s borrow(): this accessor is reachable from a
  // Whatsit's Display/revert path (e.g. tex_glue::revert_skip → lookup_font)
  // which can run *while STATE is already mutably borrowed* — e.g. formatting a
  // whatsit into a log/error message inside a state_mut() scope. A plain
  // borrow() then panics "RefCell already mutably borrowed", aborting the worker
  // (FATAL_101; crashed hep-th9908053, a \documentstyle[12pt]{article} 2.09
  // paper). Degrade to None on contention instead of crashing.
  //
  // CAUTION for future callers (PR #249 review P3-18): None-on-contention is
  // only correct for Display/revert/log-formatting consumers (where a
  // defaulted font is cosmetic). Several digestion-path callers `.unwrap()`
  // the result (tbox.rs, whatsit.rs, stomach.rs) — they would panic loudly on
  // contention, which is the desired behavior there: a DIGESTION-path
  // re-entrant lookup is a real bug, and silently defaulting the font would
  // turn it into invisible wrong-font drift in the XML. If you add a caller,
  // pick deliberately: `.unwrap()` on digestion paths, graceful None only
  // where the font is presentational.
  let Ok(st) = state_root().try_borrow() else {
    return None;
  };
  match st.lookup_value_sym(pin!("font")) {
    None | Some(Stored::None) => None,
    Some(f) => f.into(),
  }
}
/// convenience method to lookup the current value at the "mathfont" key
pub fn lookup_mathfont() -> Option<Rc<Font>> {
  // Route through `lookup_value_sym` with a cached SymStr (via
  // `pin!`) to skip the per-call `arena::pin("mathfont")` probe on
  // this hot path (math-env entry/exit, per-formula checks).
  match state!().lookup_value_sym(pin!("mathfont")) {
    None | Some(Stored::None) => None,
    Some(v) => v.into(),
  }
}

/// a convenience method to globally asign a `Font` to the "font" key
pub fn assign_font(font: Rc<Font>, scope: Option<Scope>) {
  assign_value_sym(pin!("font"), Stored::Font(font), scope);
}

/// a variant of `lookup_value` that casts the value into `Number`
pub fn lookup_number(key: &str) -> Option<Number> {
  match state!().lookup_value(key) {
    None | Some(Stored::None) => None,
    Some(v) => v.into(),
  }
}
/// a variant of `lookup_value` that casts the value into `Float`
///
/// The float counterpart of [`lookup_number`]. `Float` isn't a TeX register
/// type (see `common::float`), but binding authors need a fractional read/write
/// pair — e.g. `NOMINAL_FONT_SIZE` at the `11pt` class option is `10.95`, which
/// [`lookup_number`]/[`lookup_int`] would truncate to `10` (issue #542).
pub fn lookup_float(key: &str) -> Option<Float> {
  match state!().lookup_value(key) {
    None | Some(Stored::None) => None,
    Some(v) => v.into(),
  }
}
/// a variant of `lookup_value` that casts the value into `Dimension`
pub fn lookup_dimension(key: &str) -> Option<Dimension> {
  let key = register_value_key(key);
  match state!().lookup_value(&key) {
    None | Some(Stored::None) => None,
    Some(v) => v.into(),
  }
}
/// Whether `address` is a slot of a primitive register bank — `\count<n>`,
/// `\dimen<n>`, `\skip<n>`, `\muskip<n>`, `\toks<n>`, `\box<n>` — i.e. what
/// `\newdimen` & co. allocate (tex.web §1224), as opposed to a register named
/// after its own (or another) control sequence.
pub fn is_allocated_register_address(address: &str) -> bool {
  [
    "\\count", "\\dimen", "\\skip", "\\muskip", "\\toks", "\\box",
  ]
  .iter()
  .any(|bank| {
    address
      .strip_prefix(bank)
      .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
  })
}

/// Where a register's value lives: its address, which is not its CS name once the
/// format allocated it (latex.ltx's `\newdimen\columnsep` is `\dimen124`; the
/// dump records it and `def_register` keeps it). Name-keyed readers of a kernel
/// length (`lookup_dimension("\\textwidth")`) go through the address.
fn register_value_key(key: &str) -> Cow<'_, str> {
  if key.starts_with('\\')
    && let Some(register) = lookup_register_definition(&T_CS!(key))
    && is_allocated_register_address(&register.address)
  {
    return Cow::Owned(register.address.clone());
  }
  Cow::Borrowed(key)
}
/// a variant of `lookup_value` that only recognizes a `Stored::Glue`
pub fn lookup_glue(key: &str) -> Option<Glue> {
  let key = register_value_key(key);
  match state!().lookup_value(&key) {
    Some(Stored::Glue(v)) => Some(*v),
    None | Some(Stored::None) => None,
    Some(other) => panic!("State lookup expected Glue, found: {other:?}"),
  }
}
/// a variant of `lookup_value` that only recognizes a `Stored::Glue`
pub fn lookup_muglue(key: &str) -> Option<MuGlue> {
  match state!().lookup_value(key) {
    Some(Stored::MuGlue(v)) => Some(*v),
    None | Some(Stored::None) => None,
    Some(other) => panic!("State lookup expected MuGlue, found: {other:?}"),
  }
}
/// a variant of `lookup_value` that casts the response into `Tokens`
pub fn lookup_tokens(key: &str) -> Option<Tokens> {
  let state = state!();
  match state.lookup_value(key) {
    None | Some(Stored::None) => None,
    Some(Stored::Tokens(v)) => Some(v.clone()),
    Some(Stored::Token(v)) => Some(Tokens::new(vec![*v])),
    Some(Stored::String(sym)) => {
      // Release the state borrow first, then read the interned string through
      // the arena. The copy is unavoidable: an arena `&str` lives only for the
      // lend, and `TeXString` borrows only `'static`, so the value has to be owned
      // to cross into the tokenizer. `Mouth::new` copies its input anyway.
      let sym = *sym;
      drop(state);
      arena::with(sym, |astr| {
        Some(mouth::tokenize_internal(TeXString::assembled(
          astr.to_string(),
        )))
      })
    },
    Some(Stored::VecDequeStored(v)) => {
      // Reverting the queue to Tokens routes each String item through
      // `mouth::tokenize_internal`, which takes a *mutable* STATE borrow — so
      // clone the queue and drop the immutable `state` borrow first (mirrors
      // the `Stored::String` branch above). Without this, LookupTokens on a
      // VecDequeStored key (e.g. "class_options") panics "RefCell already
      // borrowed" (#314).
      let vdq = v.clone();
      drop(state);
      Stored::VecDequeStored(vdq).into()
    },
    _ => None,
  }
}
/// a variant of `lookup_value` that only recognizes a `Stored::Token`
pub fn lookup_token(key: &str) -> Option<Token> {
  match state!().lookup_value(key) {
    Some(Stored::Token(t)) => Some(*t),
    _ => None,
  }
}

/// a variant of `lookup_token` taking an already-pinned SymStr key —
/// avoids the per-call `arena::pin(key)` hash lookup.
pub fn lookup_token_sym(key: SymStr) -> Option<Token> {
  match state!().lookup_value_sym(key) {
    Some(Stored::Token(t)) => Some(*t),
    _ => None,
  }
}

pub fn lookup_alignment() -> Option<Digested> {
  // Can only be a token or definition; we want defns!
  // is this the right logic here? don't expand unless digesting?
  state!().lookup_value_sym(pin!("Alignment")).and_then(|v| {
    if let Stored::Digested(d) = v {
      if matches!(d.data(), DigestedData::Alignment(_)) {
        // for now clone the Digested object (approx. an Rc<_> clone)
        // instead of returning &Digested, to simplify lifetime checks
        Some(d.clone())
      } else {
        None
      }
    } else {
      None
    }
  })
}
pub fn assign_alignment(alignment: Alignment, scope: Option<Scope>) {
  assign_value("Alignment", alignment, scope);
}

pub fn assign_register(
  cs: &str,
  value: RegisterValue,
  scope: Option<Scope>,
  parameters: Vec<ArgWrap>,
) -> Result<()> {
  assign_register_token(&T_CS!(cs), value, scope, parameters)
}
/// `assign_register` variant taking a pre-built Token — lets hot
/// callers skip the `T_CS!(&str)` pin when they already have the CS
/// cached (e.g. via `T_CS!("\\c@…")` literal which routes through
/// `pin!`).
pub fn assign_register_token(
  cs: &Token,
  value: RegisterValue,
  scope: Option<Scope>,
  parameters: Vec<ArgWrap>,
) -> Result<()> {
  let defn_opt = lookup_definition(cs)?;
  if let Some(defn) = defn_opt
    && defn.is_register()
  {
    defn.set_value(value, scope, parameters)?;
    return Ok(());
  }
  warn_not_register(cs);
  Ok(())
}
/// Perl `LookupRegister`/`AssignRegister`'s Warning (Package.pm:1367-1369, 1404-1405) on a cs that is not a register.
pub fn warn_not_register(cs: impl Display) {
  Warn!(
    "expected",
    "register",
    format!("The control sequence {cs} is not a register")
  );
}
pub fn lookup_register(cs: &str, parameters: Vec<ArgWrap>) -> Result<Option<RegisterValue>> {
  lookup_register_token(&T_CS!(cs), parameters)
}
/// Token-keyed variant of `lookup_register` — saves the per-call
/// `T_CS!(&str)` pin for hot callers with a cached CS token.
pub fn lookup_register_token(
  cs: &Token,
  parameters: Vec<ArgWrap>,
) -> Result<Option<RegisterValue>> {
  // Quiet on an undefined cs, unlike Perl `LookupRegister` (Package.pm:1360-1369): kernel callers probe optional
  // registers with it (geometry's `\Gm@tw`); the binding macro `LookupRegister!` Warns.
  Ok(match lookup_definition(cs)? {
    Some(defn) if defn.is_register() => defn.value_of(parameters),
    Some(_) => {
      warn_not_register(cs);
      None
    },
    None => None,
  })
}

/// Quiet sibling of [`lookup_register`] for call sites that mirror Perl's
/// explicit `lookupDefinition(cs) && $defn->isRegister ? $defn->valueOf : <default>`
/// guard, where a document may have made the register's name a plain macro.
/// Returns `None` (no warning) when the CS is undefined or is not a register,
/// so the caller can apply its own faithful default.
pub fn lookup_register_quiet(cs: &str) -> Option<RegisterValue> {
  let defn = lookup_definition(&T_CS!(cs)).ok().flatten()?;
  if defn.is_register() {
    defn.value_of(Vec::new())
  } else {
    None
  }
}

/// The value the engine's own parameter holds at its fixed address, the register's name (Perl Register.pm:52-56),
/// whatever the name now means: pdfTeX reads `every_eof`, `show_stream`, `err_help` from `eqtb`, so after
/// `\def\everyeof{E}` or `\let\everyeof\toks0` too. `None` while never assigned (the caller's default).
pub fn internal_register_value(address: &str) -> Option<RegisterValue> {
  with_value(address, |value| value.and_then(Into::into))
}

/// Faithful port of Perl `LookupDimension` (`Package.pm` L1371-1393, as
/// widened by upstream PR #2829): try to turn the argument into a Dimension,
/// recognizing strings, registers, ….
///
/// * a string that looks like an obvious dimension (`/^[0-9+-.]\w\w+$/`,
///   e.g. `"3pt"` — but NOT `"0.4pt"`, whose `.` fails `\w`) parses directly;
/// * otherwise the string is tokenized: a single token that resolves to a
///   register returns its value ("easy and proper case");
/// * a multi-token sequence is read as a dimension from a fresh mouth;
/// * anything else warns (`expected:register`) unless `noerror`, and yields
///   `None` (Perl returns undef).
///
/// NOTE the #2829 semantics change carried over faithfully: a single token
/// whose definition is a MACRO (e.g. a document that `\def`s `\jot`) no
/// longer reads its body as a dimension — it now falls through to the warn
/// branch. (Perl's digested-Box coercion branch has no Rust equivalent here:
/// all our callers pass strings.)
pub fn lookup_dimension_cs(cs: &str, noerror: bool) -> Option<Dimension> {
  use std::str::FromStr;
  // Obvious dimension string? (Perl: /^[0-9\+\-\.]\w\w+$/)
  let mut chars = cs.chars();
  let leading_sign_or_digit =
    matches!(chars.next(), Some(c) if c.is_ascii_digit() || matches!(c, '+' | '-' | '.'));
  let obvious = leading_sign_or_digit
    && cs.chars().count() >= 3
    && chars.all(|c| c.is_alphanumeric() || c == '_');
  if obvious && let Ok(d) = Dimension::from_str(cs) {
    return Some(d);
  }
  let tokens = mouth::tokenize_internal(TeXString::assembled(cs.to_string()));
  let toks = tokens.unlist();
  if toks.len() == 1 {
    match lookup_definition(&toks[0]) {
      Ok(Some(defn)) if defn.is_register() => {
        // Easy (and proper) case.
        return defn.value_of(Vec::new()).map(|rv| Dimension::from(&rv));
      },
      // Defined but not a register (a `\def`-ized length): fall through and
      // read its body as a dimension. NB this is a deliberate DIVERGENCE
      // from post-#2829 Perl, which unintentionally LOST this path in the
      // rewrite (a single macro token falls to the warn branch upstream) —
      // see KNOWN_PERL_ERRORS #41. Real arXiv papers `\def\arraycolsep{...}`
      // (cluster regressions cover this); pre-#2829 Perl read the body.
      Ok(Some(_)) => {},
      // Undefined single token: warn like Perl and yield nothing.
      _ => {
        if !noerror {
          warn_not_register(cs);
        }
        return None;
      },
    }
  }
  // Read the token sequence (a defined single CS expands here, exactly like
  // Perl's readingFromMouth) as a dimension from a fresh mouth; an
  // unreadable sequence warns Missing-number inside read_dimension and
  // yields Dimension(0), matching Perl.
  gullet::reading_from_mouth(mouth::Mouth::default(), move || {
    gullet::unread(Tokens::new(toks));
    gullet::read_dimension()
  })
  .ok()
}

pub fn lookup_expandable(
  token: &Token,
  toplevel_opt: Option<bool>,
) -> Result<Option<Rc<dyn Definition>>> {
  let toplevel = toplevel_opt.unwrap_or(true); // Default, for full expansion, same as read_x_token
  // Can only be a token or definition; we want defns!
  // is this the right logic here? don't expand unless digesting?
  Ok(
    definition_in_use(token)?
      .filter(|defn| (*defn).is_expandable() && (toplevel || !(*defn).is_protected())),
  )
}

/// Whether token is affected by \noexpand
pub fn is_dont_expandable(token: &Token) -> bool {
  // Basically: a CS or Active token that is either not defined, or is expandable
  // (but not \let to a token)
  if token.get_catcode().is_active_or_cs() {
    let lookupname = meaning_key(token);
    if lookupname != pin!("") {
      match state!()
        .meaning
        .get(&lookupname)
        .and_then(|entry| entry.front())
      {
        // the expandable variants are allowed
        Some(Stored::Expandable(_) | Stored::Conditional(_)) => true,
        // undefined is allowed too (this is *really* subtle -- took some debugging of
        // etoolbox), but for a name that prints its mark now: `\noexpand` leaves it plain, which l3fp's
        // `\fp_to_tl:n{3+\undefinedzz}` needs (row CSNAMENOEXPUNDEF)
        None | Some(Stored::None) => {
          reported_undefined(token).is_none() || lookup_conditional(token).is_some()
        },
        _ => false,
      }
    } else {
      true
    }
  } else {
    false
  }
}

/// Which kind of conditional `token` is (`\if…`, `\else`, `\fi`, …), if it is one. Ask this or [`conditional_of`], not
/// the token's stored meaning: an undefined `\ifX` whose Error was raised is an `\iffalse` without a meaning
/// ([`generate_error_stub`]).
pub fn lookup_conditional(token: &Token) -> Option<ConditionalType> {
  // `get_executable_name` previously built a fresh `String` + `arena::pin`
  // probe per call; `pin_cs_name` already returns a cached `SymStr`
  // (primitive → `Catcode::name_sym`, otherwise `self.text`). Saves a
  // RefCell mut-borrow on the interner + a hashmap probe per token in
  // the gullet's conditional dispatch.
  if !token.code.is_executable() {
    return None;
  }
  let lookup_sym = token.pin_cs_name();
  match state!()
    .meaning
    .get(&lookup_sym)
    .and_then(|entry| entry.front())
  {
    Some(Stored::Conditional(defn)) => Some(defn.conditional_type),
    // an undefined name reported as a conditional ([`generate_error_stub`])
    None | Some(Stored::None) if token.code == Catcode::CS => {
      (report!().undefined_ifs.get_sym(lookup_sym) == Some(&true)).then_some(ConditionalType::If)
    },
    _ => None,
  }
}

/// The conditional `token` is, as [`lookup_conditional`]: its own, or the `\iffalse` of a reported undefined `\ifX`.
pub fn conditional_of(token: &Token) -> Option<Rc<Conditional>> {
  match lookup_meaning(token) {
    Some(Stored::Conditional(defn)) => Some(defn),
    None | Some(Stored::None) => {
      lookup_conditional(token).map(|_| match refused_let_value(token) {
        Some(Stored::Conditional(switch)) => switch,
        _ => false_switch(),
      })
    },
    _ => None,
  }
}

/// [`conditional_of`] for a use of `token` that names a conditional (`\unless`): the first use of an undefined name
/// raises its Error, as anywhere.
pub fn conditional_in_use(token: &Token) -> Result<Option<Rc<Conditional>>> {
  if token.code.is_active_or_cs() && !has_meaning(token) {
    generate_error_stub(token, StubSite::Input)?;
  }
  Ok(conditional_of(token))
}

/// The definition `token` runs: its own, or that of [`conditional_of`].
pub fn definition_in_use(token: &Token) -> Result<Option<Rc<dyn Definition>>> {
  Ok(
    lookup_definition(token)?
      .or_else(|| conditional_of(token).map(|defn| defn as Rc<dyn Definition>)),
  )
}

pub fn unshift_value<T: Into<Stored>>(key: &str, values: Vec<T>) {
  let values_iter = values.into_iter().map(Into::into);
  let key_sym = arena::pin(key);
  let mut state = state_mut!();
  state.journal_touch(TableName::Value, key_sym);
  if !state.value.contains_key(&key_sym) {
    state.assign_internal(
      TableName::Value,
      key_sym,
      Stored::VecDequeStored(VecDeque::new()),
      Some(Scope::Global),
    )
  }
  let receiver = state.value.get_mut(&key_sym).unwrap().front_mut();
  if let Some(&mut Stored::VecDequeStored(ref mut front)) = receiver {
    for value in values_iter.rev() {
      // preserving order unshift, as Perl's
      front.push_front(value)
    }
  } else if receiver.is_none() || matches!(receiver, Some(Stored::None)) {
    // Key doesn't exist yet — create a new VecDequeStored via the existing borrow
    let mut vd = VecDeque::new();
    for value in values_iter {
      vd.push_back(value);
    }
    state.assign_internal(
      TableName::Value,
      key_sym,
      Stored::VecDequeStored(vd),
      Some(Scope::Global),
    );
  } else {
    // Wrong type — warn but don't panic
    Warn!(
      "unexpected",
      "unshift_value",
      s!(
        "unshift_value expects VecDequeStored receiver for key {:?}, got: {:?}",
        key,
        receiver.map(|r| std::mem::discriminant(r))
      )
    );
  }
}

pub fn shift_value(key: &str) -> Result<Option<Stored>> {
  let key_sym = arena::pin(key);
  let mut state = state_mut!();
  state.journal_touch(TableName::Value, key_sym);
  if !state.value.contains_key(&key_sym) {
    state.assign_internal(
      TableName::Value,
      key_sym,
      Stored::VecDequeStored(VecDeque::new()),
      Some(Scope::Global),
    )
  }
  Ok(
    if let Some(&mut Stored::VecDequeStored(ref mut front)) =
      state.value.get_mut(&key_sym).unwrap().front_mut()
    {
      front.pop_front()
    } else {
      Error!(
        "State",
        "Stored",
        "BUG: Tried to shift_value from a non-vecdeque value key!"
      );
      None
    },
  )
}

/// Bind `key` to `value` inside the named mapping — Perl's `AssignMapping`.
///
/// A mapping is a named hash living in the value table (`TAG_PROPERTIES`,
/// `counter_for_type`, …). The mapping itself is created **globally** on first
/// use, so that entries assigned inside a group are still found from outside
/// it; passing `None` for `value` removes the key. Read entries back with
/// [`with_mapping`].
pub fn assign_mapping<T: Into<Stored>>(map: &str, key: &str, value: Option<T>) {
  let map_sym = arena::pin(map);
  let mut state = state_mut!();
  state.journal_touch(TableName::Value, map_sym);
  if !state.value.contains_key(&map_sym) || state.value[&map_sym].is_empty() {
    state.assign_internal(
      TableName::Value,
      map_sym,
      Stored::HashStored(SymHashMap::default()),
      Some(Scope::Global),
    );
  }
  let map_store = state.value.get_mut(&map_sym).unwrap();
  // TODO: What is the right abstraction here? this is hacky
  let mut stub_hash = SymHashMap::default();
  let mapping = match *map_store.front_mut().unwrap() {
    Stored::HashStored(ref mut mapping) => mapping,
    _ => &mut stub_hash,
  };
  match value {
    None => mapping.remove(key),
    Some(v) => mapping.insert(key, v.into()),
  };
}

pub fn lookup_mapping(map: &str, key: &str) -> Option<Stored> {
  state!().lookup_mapping(map, key).cloned()
}
/// Sym-keyed variant — skip the per-call `arena::pin(map)` for hot
/// callers with a pre-pinned map key (e.g. via `pin!("siunitx_macros")`).
pub fn lookup_mapping_sym(map_sym: SymStr, key: &str) -> Option<Stored> {
  state!().lookup_mapping_sym(map_sym, key).cloned()
}

//======================================================================
/// Was `name` bound?  If  `frame` is given, check only whether it is bound in
/// that frame (0 is the topmost).
pub fn is_value_bound(key: &str, frame_opt: Option<usize>) -> bool {
  let key_sym = arena::pin(key);
  match frame_opt {
    Some(frame) => state!()
      .undo
      .get(frame)
      .as_ref()
      .unwrap()
      .table(TableName::Value)
      .contains_key(&key_sym),
    None => !state!()
      .value
      .get(&key_sym)
      .unwrap_or(&VecDeque::new())
      .is_empty(),
  }
}

/// The value `key` has in stack frame `frame` (0 = innermost): Perl State.pm:280-286 `valueInFrame`, which skips
/// the bindings the frames above it made.
pub fn value_in_frame(key: &str, frame: usize) -> Option<Stored> {
  let key_sym = arena::pin(key);
  let state = state!();
  let p: usize = state
    .undo
    .iter()
    .take(frame)
    .map(|f| {
      f.table(TableName::Value)
        .get(&key_sym)
        .copied()
        .unwrap_or(0)
    })
    .sum();
  state.value.get(&key_sym).and_then(|v| v.get(p)).cloned()
}

/// The position in `key`'s value stack of the binding stack frame `frame` (0 = innermost) made, and how many it made
/// there (0 when it made none).
fn frame_binding_span(state: &State, key_sym: SymStr, frame: usize) -> (usize, usize) {
  let count = |f: &UndoFrame| {
    f.table(TableName::Value)
      .get(&key_sym)
      .copied()
      .unwrap_or(0)
  };
  let offset = state.undo.iter().take(frame).map(count).sum();
  (offset, state.undo.get(frame).map_or(0, count))
}

/// Undoes the bindings of `key` that stack frame `frame` (0 = innermost) made — what popping that frame would undo,
/// for this key alone — and leaves the frames above it as they are.
pub fn unbind_value_in_frame(key: &str, frame: usize) {
  let key_sym = arena::pin(key);
  let mut state = state_mut!();
  let (offset, count) = frame_binding_span(&state, key_sym, frame);
  if count == 0 {
    return;
  }
  state.journal_touch(TableName::Value, key_sym);
  if let Some(f) = state.undo.get_mut(frame) {
    f.table_mut(TableName::Value).remove(&key_sym);
  }
  if let Some(values) = state.value.get_mut(&key_sym) {
    let end = (offset + count).min(values.len());
    values.drain(offset.min(end)..end);
  }
}

/// Replaces the value `key` has in stack frame `frame` (0 = innermost), which must have bound it; returns the value
/// it had there, `None` when the frame made no binding of `key` (and nothing is changed).
pub fn replace_value_in_frame(key: &str, frame: usize, value: Stored) -> Option<Stored> {
  let key_sym = arena::pin(key);
  let mut state = state_mut!();
  let (offset, count) = frame_binding_span(&state, key_sym, frame);
  if count == 0 {
    return None;
  }
  state.journal_touch(TableName::Value, key_sym);
  let slot = state.value.get_mut(&key_sym)?.get_mut(offset)?;
  Some(std::mem::replace(slot, value))
}

/// Binds `key` to `value` in stack frame `frame` (0 = innermost), replacing the binding that frame made, if any: the
/// value is undone with that frame, and the bindings of the frames above it still shadow it.
pub fn bind_value_in_frame(key: &str, frame: usize, value: Stored) {
  let key_sym = arena::pin(key);
  let mut state = state_mut!();
  if frame >= state.undo.len() {
    return;
  }
  let (offset, count) = frame_binding_span(&state, key_sym, frame);
  state.journal_touch(TableName::Value, key_sym);
  let values = state.value.entry(key_sym).or_default();
  if count > 0 {
    if let Some(slot) = values.get_mut(offset) {
      *slot = value;
    }
    return;
  }
  values.insert(offset.min(values.len()), value);
  if let Some(f) = state.undo.get_mut(frame) {
    f.table_mut(TableName::Value).insert(key_sym, 1);
  }
}

/// The stack frame (0 = innermost) that made the `n`-th newest binding of `key` (0 = the binding in force), for
/// [`value_in_frame`]: which group a value was set in.
pub fn frame_of_binding(key: &str, n: usize) -> Option<usize> {
  let key_sym = arena::pin(key);
  let state = state!();
  let mut seen = 0;
  for (frame, f) in state.undo.iter().enumerate() {
    let bound = f
      .table(TableName::Value)
      .get(&key_sym)
      .copied()
      .unwrap_or(0);
    if bound > 0 {
      if seen + bound > n {
        return Some(frame);
      }
      seen += bound;
    }
  }
  None
}

//======================================================================
/// Lookup & assign a character's Catcode
pub fn lookup_catcode(c: char) -> Option<Catcode> {
  state!()
    .catcode
    .get(c)
    .or_else(|| unicode_letter_catcode_default(c))
}

/// Whether the document's engine persona is a Unicode engine: the `luatex` or
/// `xetex` profile of latexml.sty. Both formats load load-unicode-data
/// (latex.ltx:22071-22076), take `\char` code points above 255 natively and
/// have no utf8.def byte model; the engine-identity probes stay per-profile.
pub fn unicode_engine_profile() -> bool {
  lookup_bool("LUATEX_PROFILE") || lookup_bool("XETEX_PROFILE")
}

/// The format-time Unicode letter catcodes of the LuaTeX/XeTeX kernels, as a
/// lazy default for code points the catcode table does not pin.
///
/// latex.ltx:22071-22076 inputs `load-unicode-data` only under LuaTeX/XeTeX, and
/// load-unicode-data.tex:98-99,134-135 assigns `\catcode 11` to every code point
/// of General_Category L or M. pdfTeX never does (utf8.def makes the bytes
/// active), and Perl `State.pm:113-115` letters only ASCII, so outside the
/// LuaTeX profile a non-ASCII char without a table entry stays OTHER
/// (`Mouth::get_next_char`). The profile check runs only for non-ASCII chars,
/// so the ASCII tokenizer path is untouched. U+0080–U+00FF are pinned OTHER by
/// the format dump; the `luatex` option re-letters them eagerly
/// (`latexml_sty/mod.rs`). Witnesses: circledtext (102→0), jnuexam, tikz-bagua;
/// guards `perfect_kernel_batch56::{non_ascii_letters_stay_other_under_pdftex,
/// non_ascii_letters_are_letters_under_luatex}`.
fn unicode_letter_catcode_default(c: char) -> Option<Catcode> {
  if c > '\x7f'
    && ((unicode_engine_profile() && is_unicode_letter_or_mark(c))
      || (lookup_bool("PTEX_PROFILE") && is_ptex_kanji_letter(c)))
  {
    Some(Catcode::LETTER)
  } else {
    None
  }
}

/// Whether `c` is a letter now, so that TeX prints a space after the control sequence `\<c>` (tex.web §262 `print_cs`).
pub fn is_letter_now(c: char) -> bool { lookup_catcode(c) == Some(Catcode::LETTER) }

/// K12 — pTeX's control-word letters. pTeX/upTeX give every non-ASCII code
/// point a `kcatcode` (upTeX manual §kcatcode: 16 kanji, 17 kana, 18 other
/// kchar, 19 hangul, 20 modifier; ASCII is always Latin), and a control word
/// after `\` extends over kanji, kana (and, upTeX, hangul/modifier) characters
/// — `\if西暦` is one control sequence (jsarticle.cls:1927 `\newif\if西暦`,
/// ptex-manual `\黄マーカー`); kcatcode 18 (symbols, fullwidth punctuation)
/// ends it, and Latin-1/Greek/Cyrillic stay inputenc bytes (kcatcode 15), so
/// this is the block set of the kanji/kana/hangul kcatcodes, not the Unicode
/// letter class. Under `PTEX_PROFILE` (set by `\NeedsTeXFormat{pLaTeX2e}` /
/// `{upLaTeX2e}`) these default to LETTER, as the LuaTeX profile letters the
/// L/M class; under pdfTeX they stay OTHER, where both LaTeXML engines let
/// `\newif\if西暦`'s bare `\if` to `\iffalse` and every `\if` after it fails.
pub fn is_ptex_kanji_letter(c: char) -> bool {
  matches!(c as u32,
    0x3040..=0x30FF   // Hiragana, Katakana (kana, 17)
    | 0x31F0..=0x31FF // Katakana phonetic extensions (17)
    | 0x1AFF0..=0x1B16F // Kana Supplement / Extended-A/B, Small Kana (17)
    | 0xFF66..=0xFF6F // halfwidth katakana (17; U+FF70 ー is 18)
    | 0xFF71..=0xFF9D
    | 0xFF10..=0xFF19 // fullwidth digits and Latin letters (17)
    | 0xFF21..=0xFF3A
    | 0xFF41..=0xFF5A
    | 0x2E80..=0x2FDF // CJK radicals, Kangxi radicals (16)
    | 0x3105..=0x312F // Bopomofo (16)
    | 0x3190..=0x31EF // Kanbun, Bopomofo extended, CJK strokes (16)
    | 0x3400..=0x4DBF // CJK Unified Ideographs Extension A (16)
    | 0x4E00..=0x9FFF // CJK Unified Ideographs (16)
    | 0xF900..=0xFAFF // CJK Compatibility Ideographs (16)
    | 0x20000..=0x3FFFF // CJK Extensions B-J (16)
    | 0x1100..=0x11FF // Hangul Jamo (19)
    | 0x3130..=0x318F // Hangul compatibility Jamo (19)
    | 0xA960..=0xA97F // Hangul Jamo Extended-A (19)
    | 0xAC00..=0xD7FF // Hangul syllables and Jamo Extended-B (19)
  )
}

/// load-unicode-data.tex:134-135 for U+0080–U+00FF: the LuaTeX/XeTeX format
/// letters every L/M code point, but the latex dump pins that range OTHER
/// (pdfTeX's utf8.def model), so the lazy default in `lookup_catcode` never
/// reaches it. Called at the format seam (`latexml_engine::latex`) and by the
/// `luatex`/`xetex` options of latexml.sty; 65 global assignments.
pub fn assign_luatex_latin1_letters() {
  for n in 0x80u32..=0xFF {
    if let Some(ch) = char::from_u32(n)
      && is_unicode_letter_or_mark(ch)
    {
      assign_catcode(ch, Catcode::LETTER, Some(Scope::Global));
    }
  }
}

/// General_Category L ∪ M, the set load-unicode-data.tex letters. `is_alphabetic`
/// also admits Nl (Roman numerals), which the kernel leaves OTHER; combining marks
/// (M) are added explicitly.
pub fn is_unicode_letter_or_mark(c: char) -> bool {
  (c.is_alphabetic() && !c.is_numeric()) || unicode_normalization::char::is_combining_mark(c)
}

/// The characters above `floor` whose catcode assigned in the catcode table is `catcode` (lazy defaults are not
/// listed), in code-point order: e.g. the active ones a
/// package's eight-bit loop (`\catcode 128..255`) misses in the native mouth, where a declared character is one token.
pub fn chars_above_with_catcode(floor: char, catcode: Catcode) -> Vec<char> {
  let state = state!();
  let mut chars: Vec<char> = state
    .catcode
    .table()
    .iter()
    .filter(|(_, values)| matches!(values.front(), Some(Stored::Catcode(cc)) if *cc == catcode))
    .filter_map(|(key, _)| {
      arena::with(*key, |s| {
        let mut it = s.chars();
        match (it.next(), it.next()) {
          (Some(c), None) if c > floor => Some(c),
          _ => None,
        }
      })
    })
    .collect();
  chars.sort_unstable();
  chars
}

/// assigns a Catcode for a given character
pub fn assign_catcode(key: char, value: Catcode, scope: Option<Scope>) {
  let s = arena::pin_char(key);
  state_mut!().assign_internal(TableName::Catcode, s, Stored::Catcode(value), scope);
}
/// like `lookup_catcode` but targets Mathcode and its table
pub fn lookup_mathcode(key: &str) -> Option<u16> {
  let key_sym = arena::pin(key);
  match state!().mathcode.get(&key_sym) {
    Some(c) => match c.front() {
      Some(Stored::Charcode(codeval)) => Some(*codeval as u16),
      _ => None,
    },
    None => None,
  }
}
pub fn lookup_mathcode_sym(key_sym: SymStr) -> Option<u16> {
  match state!().mathcode.get(&key_sym) {
    Some(c) => match c.front() {
      Some(Stored::Charcode(codeval)) => Some(*codeval as u16),
      _ => None,
    },
    None => None,
  }
}
/// like `assign_catcode` but targets Mathcode and its table
pub fn assign_mathcode<T: Into<u16>>(key: char, value: T, scope: Option<Scope>) {
  state_mut!().assign_internal(
    TableName::Mathcode,
    arena::pin_char(key),
    Stored::Charcode(u32::from(value.into())),
    scope,
  );
}
/// like `lookup_catcode` but targets Sfcode and its table
pub fn lookup_sfcode(key: char) -> Option<u16> {
  match state!().sfcode.get(&arena::pin_char(key)) {
    Some(c) => match c.front() {
      Some(Stored::Charcode(codeval)) => Some(*codeval as u16),
      _ => None,
    },
    None => None,
  }
}
/// like `assign_catcode` but targets Sfcode and its table
pub fn assign_sfcode<T: Into<u16>>(key: char, value: T, scope: Option<Scope>) {
  state_mut!().assign_internal(
    TableName::Sfcode,
    arena::pin_char(key),
    Stored::Charcode(u32::from(value.into())),
    scope,
  );
}
/// like `lookup_catcode` but targets Lccode and its table
pub fn lookup_lccode(key: char) -> Option<u16> {
  match state!().lccode.get(&arena::pin_char(key)) {
    Some(c) => match c.front() {
      Some(Stored::Charcode(codeval)) => Some(*codeval as u16),
      _ => None,
    },
    None => None,
  }
}
/// like `assign_catcode` but targets Lccode and its table
pub fn assign_lccode<T: Into<u16>, C: Into<char>>(key: C, value: T, scope: Option<Scope>) {
  let c: char = key.into();
  state_mut!().assign_internal(
    TableName::Lccode,
    arena::pin_char(c),
    Stored::Charcode(u32::from(value.into())),
    scope,
  );
}
/// like `lookup_catcode` but targets Uccode and its table
pub fn lookup_uccode(key: char) -> Option<u16> {
  let mut tmp = [0u8; 4];
  let s = arena::pin(key.encode_utf8(&mut tmp));
  match state!().uccode.get(&s) {
    Some(c) => match c.front() {
      Some(Stored::Charcode(codeval)) => Some(*codeval as u16),
      _ => None,
    },
    None => None,
  }
}
/// like `assign_catcode` but targets Uccode and its table
pub fn assign_uccode<T: Into<u16>, C: Into<char>>(key: C, value: T, scope: Option<Scope>) {
  let c: char = key.into();
  let mut tmp = [0u8; 4];
  let s = arena::pin(c.encode_utf8(&mut tmp));
  state_mut!().assign_internal(
    TableName::Uccode,
    s,
    Stored::Charcode(u32::from(value.into())),
    scope,
  );
}
/// like `lookup_catcode` but targets Delcode and its table
pub fn lookup_delcode(key: char) -> Option<u32> {
  let mut tmp = [0u8; 4];
  let s = arena::pin(key.encode_utf8(&mut tmp));
  match state!().delcode.get(&s) {
    Some(c) => match c.front() {
      Some(Stored::Charcode(codeval)) => Some(*codeval),
      _ => None,
    },
    None => None,
  }
}
/// like `assign_catcode` but targets Delcode and its table: a 24-bit delimiter code (tex.web §1160), a negative
/// value (not a delimiter) as `u32::MAX`
pub fn assign_delcode<T: Into<u32>>(key: char, value: T, scope: Option<Scope>) {
  let mut tmp = [0u8; 4];
  let s = arena::pin(key.encode_utf8(&mut tmp));
  state_mut!().assign_internal(TableName::Delcode, s, Stored::Charcode(value.into()), scope);
}
/// The key under which a token's meaning is stored. **All** `\special_relax`-family
/// tokens (`\noexpand`'d forms — the bare `\special_relax` and every
/// `\special_relax\x01<shadowed>`) resolve under the bare `\special_relax` name:
/// they share its `\relax` meaning, faithful to TeX where a `\noexpand`'d token
/// has relax meaning regardless of which token it shadows. The shadowed identity
/// is recovered separately via [`Token::noexpand_shadowed`] (delimited matching
/// only). Use this anywhere a token's *name* keys a meaning lookup or a
/// "same control sequence?" comparison. Cheap on the common path: non-CS tokens
/// short-circuit before any string access.
#[inline]
pub fn meaning_key(token: &Token) -> SymStr {
  if token.is_noexpand_family() {
    pin!("\\special_relax")
  } else {
    token.text
  }
}

/// Whether `token` has a meaning of its own to look up: a control sequence or active character with a name; any other
/// token means itself ([`lookup_meaning`], [`with_stacked_meanings`]).
#[inline]
fn has_meaning_entry(token: &Token) -> bool {
  token.get_catcode().is_active_or_cs() && token.text != pin!("")
}

/// Get the "Meaning" of a token.
///
/// For active control sequences this may give the definition object (if
/// defined) or another token (if `\let`) or `None`. Any other token is returned
/// as is — which is what makes a `\let`-style comparison between a control
/// sequence and a character token work.
///
/// Clones the stored meaning; use [`with_meaning`] when inspecting it is enough.
pub fn lookup_meaning(token: &Token) -> Option<Stored> {
  if has_meaning_entry(token) {
    match state!().meaning.get(&meaning_key(token)) {
      Some(entry) => match entry.front() {
        None | Some(Stored::None) => None,
        Some(other) => Some(other.clone()),
      },
      None => None,
    }
  } else {
    Some(Stored::Token(*token))
  }
}

/// Whether the current meaning of `token` was made inside a group open now, so it is gone once that group closes —
/// whether or not a meaning stands outside it (a global assignment clears the counts of the open groups' frames). A
/// binding that queues what it reads to digest later (the frontmatter API) loses such a meaning: aistats's
/// `\aistatsaddress` prints in place inside `\twocolumn[…]`, where 1302.5348 defines `\newcommand{\UMDAddress}{…}`
/// just before it, and where a paper may renew a macro it defined globally (77o review probe `g_globlocal`: pdflatex
/// prints the local meaning).
pub fn meaning_is_group_local(token: &Token) -> bool {
  if !token.get_catcode().is_active_or_cs() {
    return false;
  }
  let key = meaning_key(token);
  let state = state!();
  let Some(values) = state.meaning.get(&key) else {
    return false;
  };
  if values
    .front()
    .is_none_or(|value| matches!(value, Stored::None))
  {
    return false;
  }
  // (the groups above the locked base frame, which holds the global binding: a global assignment is counted there,
  // and clears the counts above it, state.rs `assign_internal`)
  state
    .undo
    .iter()
    .take_while(|frame| !frame.locked)
    .any(|frame| frame.meaning.get(&key).is_some_and(|count| *count > 0))
}

/// The meaning `token` has outside the innermost group, whatever that group made of it; `None` when it had none.
pub fn meaning_outside_group(token: &Token) -> Option<Stored> {
  let key = meaning_key(token);
  let state = state!();
  let made = state
    .undo
    .front()
    .and_then(|frame| frame.meaning.get(&key).copied())
    .unwrap_or(0);
  match state.meaning.get(&key).and_then(|values| values.get(made)) {
    None | Some(Stored::None) => None,
    Some(meaning) => Some(meaning.clone()),
  }
}

/// Closure-based variant of `lookup_meaning` — avoids the per-call
/// `Stored::clone()` when the caller only needs to *inspect* the
/// meaning (e.g. extract a CS Token from an Expandable/Primitive
/// definition). Stored::clone is ~1% of total instructions on
/// siunitx-heavy fixtures (5M+ calls per run, each cloning a full
/// Stored enum). This helper borrows the stored value instead.
///
/// For non-CS/ACTIVE tokens, passes `Some(Stored::Token(*token))` —
/// matching lookup_meaning's fallback semantics. Note this requires
/// a single stack allocation of Stored::Token (Copy), not a heap
/// clone.
pub fn with_meaning<R>(token: &Token, f: impl FnOnce(Option<&Stored>) -> R) -> R {
  let state = state!();
  if token.get_catcode().is_active_or_cs() && token.text != pin!("") {
    match state.meaning.get(&meaning_key(token)) {
      Some(entry) => match entry.front() {
        None | Some(Stored::None) => f(None),
        Some(other) => f(Some(other)),
      },
      None => f(None),
    }
  } else {
    // Non-CS/ACTIVE: the "meaning" is just the token itself. The
    // caller gets a borrow of a temporary here, which is safe for
    // the duration of the closure.
    let s = Stored::Token(*token);
    f(Some(&s))
  }
}

/// like `lookup_value` but only recognizes `Stored::VecDequeStored`
pub fn lookup_vecdeque(key: &str) -> Option<VecDeque<Stored>> {
  match state!().lookup_value(key) {
    None | Some(Stored::None) => None,
    Some(v) => <Option<&VecDeque<Stored>>>::from(v).cloned(),
  }
}

pub fn with_vecdeque<R, FnR>(key: &str, caller: FnR) -> R
where FnR: FnOnce(Option<&VecDeque<Stored>>) -> R {
  caller(state!().lookup_vecdeque(key))
}

/// Whether `token`'s definition is locked while state is not unlocked, so `install_definition` drops a redefinition.
pub fn is_definition_locked(token: &Token) -> bool { token.with_cs_name(is_name_locked) }

/// Whether `token` means nothing a lock protects: undefined, or `\relax`, what TeX's `\csname` makes of an undefined
/// name (tex.web §372) on the way to every `\@namedef`, `\expandafter\def\csname…` and expl3 `\cs_set:cpn`/`…:cc`
/// definition ([`restore_cleared_binding`]).
fn is_cleared_meaning(token: &Token) -> bool { is_cleared(lookup_meaning(token).as_ref()) }

/// [`is_cleared_meaning`] of a meaning.
fn is_cleared(meaning: Option<&Stored>) -> bool {
  meaning.is_none_or(|meaning| {
    matches!(meaning, Stored::None)
      || lookup_meaning(&crate::T_CS!("\\relax")).as_ref() == Some(meaning)
  })
}

/// Puts back the binding of a locked name that a file's `\let` cleared ([`let_i`], `"{cs}:locked@cleared"`) when
/// the file's new meaning for it is refused, so that the binding's other callers (a raw `\end` running `\csname
/// end<env>\endcsname`, alatex.sty:105-109) still meet it rather than an undefined name.
fn restore_cleared_binding(token: &Token) {
  let cleared_key = token.with_cs_name(|cs| s!("{cs}:locked@cleared"));
  if arena::get(&cleared_key).is_none() || !is_cleared_meaning(token) {
    return;
  }
  if let Some(binding) = lookup_value(&cleared_key).filter(|b| !matches!(b, Stored::None)) {
    state_mut!().assign_internal(
      TableName::Meaning,
      token.get_cs_name(),
      binding,
      Some(Scope::Global),
    );
    // Once: a later `\relax` the document gives the name is its own, and a later clearing `\let` keeps the binding
    // aside again.
    assign_value(&cleared_key, Stored::None, Some(Scope::Global));
  }
}

/// The marks of a name's lock: `:locked` alone refuses every definition and no `\let` (Perl's); `:locked@files` alone,
/// the files' definitions and `\let`s; both, the files' definitions only (`lock_yields_to_document`). Other suffixes
/// qualify these.
pub const LOCK_MARKS: [&str; 2] = [":locked", ":locked@files"];

/// Whether the control sequence named `cs` is locked against a definition made now, while state is not unlocked, by
/// either of its [`LOCK_MARKS`]: `:locked@files` leaves the document free to define it, as LaTeX and Perl do (the
/// kernel minipage: sect12.rs, OXIDIZED_DESIGN_DIVERGENCES #453).
pub fn is_name_locked(cs: &str) -> bool { !state_is_unlocked() && name_carries_lock(cs) }

/// Whether the control sequence named `cs` carries a lock ([`is_name_locked`]'s two), read as a value whatever the
/// unlocked state: Perl's `\newenvironment`/`\renewenvironment` test `LookupValue('\name:locked')` directly
/// (latex_constructs.pool.ltxml:2787-2803), so a class's `\renewenvironment{thebibliography}` that a binding's hook runs
/// unlocked (as Perl runs before/after-digest code, Primitive.pm:44/:52) still leaves the locked environment alone
/// (wiley2sp's w2sp-pss.clo:444 in `\AtEndOfClass`: 100 of run 336's PushbackLimit papers, 0710.1676, 0809.3379;
/// ptptex: 0706.0316).
pub fn name_carries_lock(cs: &str) -> bool { lock_holds_against(cs, || true) }

/// [`name_carries_lock`] for a known redefinition: `copies_interface` tells whether it takes an optional argument first
/// with a default ([`takes_optional_first`]), which a lock against the files that holds only against copies of the
/// binding's interface ([`files_lock_holds`]) reads.
pub fn lock_holds_against(cs: &str, copies_interface: impl FnOnce() -> bool) -> bool {
  // Probe-only: if "{cs}:locked" was never interned it cannot be bound, so
  // skip both the intern (which permanently grew the arena by one ":locked"
  // twin per defined cs) and the table lookup (2026-08-23 audit R6).
  let locked = |suffix: &str| arena::get_suffixed(cs, suffix).is_some_and(lookup_bool_sym);
  (locked(":locked") && !lock_yields_to_document(cs))
    || (locked(":locked@files") && files_lock_holds_here(cs, copies_interface))
}

/// [`files_lock_holds`] against a definition made now: the document's own leave it, `\AtBeginDocument`'s among them
/// (`\AtBeginDocument{\renewenvironment{proof}…}`, 2101.11179).
fn files_lock_holds_here(cs: &str, copies_interface: impl FnOnce() -> bool) -> bool {
  crate::definition::origin::current_origin()
    != crate::definition::origin::DefinitionOrigin::Document
    && files_lock_holds(cs, copies_interface)
}

/// Whether the lock on `cs` is one against the class and package files and the document's own text, not hook code, is
/// defining it: the bare `\align`, whose environment has its own `\begin{align}` (`def_macro_environment`), `\text`.
/// OXIDIZED_DESIGN_DIVERGENCES #1589.
fn lock_yields_to_document(cs: &str) -> bool {
  crate::definition::origin::current_origin()
    == crate::definition::origin::DefinitionOrigin::Document
    && arena::get_suffixed(cs, ":locked@files").is_some_and(lookup_bool_sym)
    && !state_is_relocked()
}

/// Whether `cs` has both [`LOCK_MARKS`]: a name whose definition is the document's, and whose `\let` no lock refuses.
pub fn names_document_command(cs: &str) -> bool {
  LOCK_MARKS
    .iter()
    .all(|mark| arena::get_suffixed(cs, mark).is_some_and(lookup_bool_sym))
}

/// [`lock_holds_against`] for the environment `name`, which `\X` or its own `\begin{X}` locks (Perl's
/// `\renewenvironment`, latex_constructs.pool.ltxml:2796-2803, asks about both).
pub fn environment_lock_holds_against(name: &str, copies_interface: impl FnOnce() -> bool) -> bool {
  let start = s!("\\{name}");
  lock_holds_against(&start, copies_interface)
    || (lookup_bool(&s!("\\begin{{{name}}}:locked")) && !lock_yields_to_document(&start))
}

/// Whether a lock against the class and package files on `cs` holds against this redefinition. Most such locks hold
/// against every one. One that holds only against a COPY of the binding's interface (`"{cs}:locked@copies"`: amsthm's
/// proof and `\newtheorem`, amsthm_sty.rs) holds against a redefinition that copies it ([`copies_locked_interface`]):
/// for the proof, one taking an optional argument with a default first ([`takes_optional_first`]) — amsthm.sty:431's own
/// `{proof}[1][\proofname]`, which smfart.cls:1194, ijmart.cls:336 or thuthesis.cls:4052 re-implement over a
/// `\trivlist` — and lets one with a head of its own through (fascicules.sty:142 `{\textbf{D\'emonstration:} \par}`,
/// NotesTeX.sty:124, a paper's own `\renewenvironment{proof}{…Beweisskizze:…}{…$\blacksquare$}`), whose head text
/// and end mark the binding would replace. The environment's end half (`\end<name>` of a qualified `\<name>`)
/// follows its begin half: locked while that is still the binding's (not cleared, and LaTeXML's own,
/// `DefinitionOrigin::is_latexml_owned`). OXIDIZED_DESIGN_DIVERGENCES #596.
pub fn files_lock_holds(cs: &str, copies_interface: impl FnOnce() -> bool) -> bool {
  // It keeps the binding's own meaning only while that is in force (or kept aside by a file's clearing `\let`,
  // [`let_i`]): once the document, or a definition the lock let through, has replaced or undefined the name, the
  // lock has lapsed and later definitions go through as in LaTeX (amsart, the document's `\let\proof\undefined`, then
  // a package's copy `\newenvironment{proof}[1][Nachweis]`: `perfect_kernel_batch67ps::
  // proof_lock_lapses_once_the_document_undefines_it`; 0705.0545's nccthm.sty:173 `\newcommand*{\proof}[1][]{…}` after
  // the same `\let` goes through on the copy rule alone, its default being empty). The protected
  // meaning is the one the lock names (`\proof:locked@copies` = `\@proof`), not any binding's: llncs's proof that
  // apxproof.sty:46 puts back is not amsthm's (2311.01302).
  if let Some(name) = cs.strip_prefix("\\end")
    && !name.is_empty()
  {
    let begin = s!("\\{name}");
    if let Some(protected) = copies_lock(&begin) {
      return copies_lock_in_force(&begin, &protected) || copies_lock_kept_aside(&begin);
    }
    // The end half of a begin half locked against everyone (the kernel's `\endabstract`, sect05.rs) is a file's own
    // when the file pairs it with a plain `\begin<name>`: nanosymp.sty:25-31's `\beginabstract` list (cond-mat0105361),
    // not the end of the kernel's environment that IMjournal.sty:81/83 (1702.00108, 2304.05575) and asect.sty:297's
    // `\let` (2401.14559) give.
    if arena::get_suffixed(&begin, ":locked").is_some_and(lookup_bool_sym)
      && crate::binding::def::dialect::is_defined(&s!("\\begin{name}"))
    {
      return false;
    }
  }
  if let Some(protected) = copies_lock(cs) {
    if !copies_lock_in_force(cs, &protected) && !copies_lock_kept_aside(cs) {
      return false;
    }
    return copies_interface();
  }
  true
}

/// The meaning a lock that holds only against copies protects (`"{cs}:locked@copies"`, [`files_lock_holds`]).
pub fn copies_lock(cs: &str) -> Option<Token> {
  arena::get(s!("{cs}:locked@copies"))?;
  match lookup_value(&s!("{cs}:locked@copies")) {
    Some(Stored::Token(token)) => Some(token),
    _ => None,
  }
}

/// Whether `cs` still has the meaning its copies lock protects.
fn copies_lock_in_force(cs: &str, protected: &Token) -> bool { x_equals(&T_CS!(cs), protected) }

/// Whether a file's clearing `\let` has put the protected meaning of `cs` aside (`"{cs}:locked@cleared"`, [`let_i`]).
fn copies_lock_kept_aside(cs: &str) -> bool {
  lookup_value(&s!("{cs}:locked@cleared")).is_some_and(|b| !matches!(b, Stored::None))
}

/// Whether `definition` is a value the document defines for `binding`, a locked binding that owns its calls
/// ([`install_definition`]'s call owner, OXIDIZED_DESIGN #500).
fn defines_owned_value(token: &Token, definition: &Stored, binding: &Stored) -> bool {
  matches!(definition, Stored::Expandable(defn)
    if crate::definition::origin::current_origin() == crate::definition::origin::DefinitionOrigin::Document
      && defines_value(token, defn)
      && owns_calls(token, binding))
}

/// Set at the document's class declaration (or, failing one, its `\begin{document}`): from here on the locks hold
/// against the document too ([`locks_take_hold`]).
const LOCKS_HOLD: &str = "lx@locks@hold";
/// The names whose binding a definition before the class declaration displaced, each kept as `"{cs}:lock@aside"`.
const LOCKS_ASIDE: &str = "lx@locks@aside";

/// Whether a lock waits for the class declaration (DG D-49, OXIDIZED_DESIGN_DIVERGENCES #1195): a LaTeX-route
/// document's own definition made before `\documentclass`/`\documentstyle` goes through, since a class's bindings
/// arrive with the class (Perl's timeline: the author's meaning until the class pool loads, the binding after); a
/// definition after the class stays refused. The Colli/Gilardi/Sprekels header
/// `\def\LaTeX{\let\Begin\begin\let\End\end\let\salta\relax}\LaTeX` (1307.1572, 0902.4741, 1103.4585) runs before its
/// class, after the preload has loaded the format with its locked `\LaTeX`. Not in a format build (`--init`), which
/// reads plain.tex at the document's origin and has no class declaration.
pub fn lock_waits_for_class() -> bool {
  // (the two thread-local tests first: every `\let` asks, and most come from class and package files)
  crate::definition::origin::current_origin()
    == crate::definition::origin::DefinitionOrigin::Document
    && !plain_tex_document()
    && !lookup_bool(LOCKS_HOLD)
    && !lookup_bool("INI_TEX_MODE")
}

/// Whether an assignment at `scope` is global, as [`State::assign_internal`] resolves it (`\globaldefs`, the `\global`
/// prefix; tex.web §1214).
fn assigns_globally(scope: Option<&Scope>) -> bool {
  let globaldefs = match lookup_value("\\globaldefs") {
    Some(Stored::Number(n)) => n.0,
    Some(Stored::Int(v)) => v,
    _ => 0,
  };
  match scope {
    Some(Scope::Named(_) | Scope::InPlace) => false,
    _ if globaldefs != 0 => globaldefs > 0,
    Some(scope) => matches!(scope, Scope::Global),
    None => get_prefix("global"),
  }
}

/// Whether an assignment at `scope` is local to a group open now, which the group's end undoes.
fn local_to_a_group(scope: Option<&Scope>) -> bool {
  !assigns_globally(scope)
    && !matches!(scope, Some(Scope::Named(_) | Scope::InPlace))
    && get_frame_depth() > 0
}

/// The meaning `token` has outside every open group: what a global assignment replaces for good.
fn meaning_outside_groups(token: &Token) -> Option<Stored> {
  let key = meaning_key(token);
  let state = state!();
  let in_groups: usize = state
    .undo
    .iter()
    .take_while(|frame| !frame.locked)
    .filter_map(|frame| frame.meaning.get(&key))
    .sum();
  state
    .meaning
    .get(&key)
    .and_then(|values| values.get(in_groups))
    .filter(|meaning| !matches!(meaning, Stored::None))
    .cloned()
}

/// [`lock_waits_for_class`] for `definition` of `token` at `scope` (`None` for an environment's end half, which
/// follows its begin half), which the lock would refuse. The binding it displaces is read once, for the value test
/// and for the aside: the one kept aside already, else the one a clearing `\let` set aside (`"{cs}:locked@cleared"`)
/// when the name is cleared, else the meaning (outside every group, for a global definition). A value for a binding
/// that owns its calls does not wait: the binding is back in place for OXIDIZED_DESIGN #500's call owner, and the
/// value stands past the class (`\let\title\undefined` or `\def\title#1{…}`, then `\def\title{On Widgets}`). A
/// definition local to a group keeps nothing aside, since the group's end undoes it (`\begingroup\let\LaTeX\mylogo
/// \def\LaTeX{X}\endgroup`). Otherwise the binding is kept aside (once per name) for [`locks_take_hold`] to put back,
/// with one `Info:lock`.
pub fn keep_binding_aside_before_class(
  token: &Token,
  definition: Option<&Stored>,
  scope: Option<&Scope>,
) -> bool {
  if !lock_waits_for_class() {
    return false;
  }
  let global = assigns_globally(scope);
  let in_group = local_to_a_group(scope);
  let aside_key = token.with_cs_name(|cs| s!("{cs}:lock@aside"));
  let cleared_key = token.with_cs_name(|cs| s!("{cs}:locked@cleared"));
  let aside = lookup_value(&aside_key).filter(|b| !matches!(b, Stored::None));
  let shadowed = if global {
    meaning_outside_groups(token)
  } else {
    lookup_meaning(token)
  };
  let cleared = aside.is_none() && is_cleared(shadowed.as_ref());
  let displaced = if aside.is_some() {
    aside.clone()
  } else if cleared {
    lookup_value(&cleared_key).filter(|b| !matches!(b, Stored::None))
  } else {
    shadowed
  };
  if let (Some(definition), Some(binding)) = (definition, &displaced)
    && defines_owned_value(token, definition, binding)
  {
    if lookup_meaning(token).as_ref() != Some(binding) {
      state_mut!().assign_internal(
        TableName::Meaning,
        token.get_cs_name(),
        binding.clone(),
        Some(Scope::Global),
      );
    }
    if aside.is_some() {
      assign_value(&aside_key, Stored::None, Some(Scope::Global));
    } else if cleared {
      assign_value(&cleared_key, Stored::None, Some(Scope::Global));
    }
    return false;
  }
  if in_group || aside.is_some() {
    return true;
  }
  let Some(binding) = displaced else {
    return true;
  };
  if cleared {
    assign_value(&cleared_key, Stored::None, Some(Scope::Global));
  }
  // (an earlier value's override, #500, gives way to the binding it kept: the definition replaced the value too,
  // `\def\title{On Widgets}\def\title#1{…}`)
  let binding = match binding {
    Stored::Expandable(ref defn) if defn.yields_calls() => {
      lookup_meaning(&locked_binding_token(token)).unwrap_or(binding)
    },
    binding => binding,
  };
  assign_value(&aside_key, binding, Some(Scope::Global));
  let mut names = lookup_tokens(LOCKS_ASIDE)
    .map(Tokens::unlist)
    .unwrap_or_default();
  // (once per name: a `\let` or a value may have taken an earlier aside back)
  if names.contains(token) {
    return true;
  }
  names.push(*token);
  assign_value(LOCKS_ASIDE, Tokens::new(names), Some(Scope::Global));
  let cs_name = token.with_cs_name(ToString::to_string);
  Info!(
    "lock",
    cs_name,
    s!(
      "{cs_name} is locked from the class declaration on: the document's definition before it holds until then"
    )
  );
  true
}

/// The class declaration (`\documentclass`, `\documentstyle`; `\begin{document}` without one): the locks hold from
/// here on, and every binding a definition before it displaced ([`keep_binding_aside_before_class`]) is back in place.
pub fn locks_take_hold() {
  if lookup_bool(LOCKS_HOLD) {
    return;
  }
  assign_value(LOCKS_HOLD, true, Some(Scope::Global));
  let Some(names) = lookup_tokens(LOCKS_ASIDE) else {
    return;
  };
  for token in names.unlist_ref() {
    let aside_key = token.with_cs_name(|cs| s!("{cs}:lock@aside"));
    if let Some(binding) = lookup_value(&aside_key).filter(|b| !matches!(b, Stored::None)) {
      state_mut!().assign_internal(
        TableName::Meaning,
        token.get_cs_name(),
        binding,
        Some(Scope::Global),
      );
      assign_value(&aside_key, Stored::None, Some(Scope::Global));
    }
  }
  assign_value(LOCKS_ASIDE, Stored::None, Some(Scope::Global));
}

/// Whether the document redefines a guess of the fallback class, which wins under OmniBus (BM Q3.12, DG 2026-11-14):
/// OmniBus sets `GUESSES_REDEFINABLE` for a class with no binding, so its locks yield to the document's own text — not
/// to hook code (apacite's `\AtBeginDocument{\providecommand{\doi}…}` keeps OmniBus's `\doi`). Also a name only LaTeXML
/// defines (`binding::additions::is_addition`), whatever the class.
pub fn document_redefines_guess(token: &Token) -> bool {
  crate::definition::origin::current_origin()
    == crate::definition::origin::DefinitionOrigin::Document
    && !state_is_relocked()
    && ((fallback_meaning_origin(token)
      == Some(crate::definition::origin::DefinitionOrigin::Fallback)
      && lookup_bool("GUESSES_REDEFINABLE"))
      || crate::binding::additions::is_addition(token))
}

/// [`install_definition`]'s verdict, in the locked state, on a redefinition of `cs`: [`lock_holds_against`] read
/// against its own interface, and a redefinition the lock lets through drops what a copies lock kept aside
/// ([`drop_copies_lock_aside`]) — probed only where a lock against the files is set, as every copies lock is one (so
/// a name without one costs the two probes the lock test always made).
fn redefinition_locked(cs: &str, definition: &Stored) -> bool {
  let probe = |suffix: &str| arena::get_suffixed(cs, suffix).is_some_and(lookup_bool_sym);
  if probe(":locked") {
    return !lock_yields_to_document(cs) && !another_interface(cs, definition);
  }
  if !probe(":locked@files") {
    return false;
  }
  let holds = files_lock_holds_here(cs, || copies_locked_interface(cs, definition));
  if !holds {
    drop_copies_lock_aside(cs);
  }
  holds
}

/// Whether `definition` declares parameters other than the interface the lock on `cs` protects
/// (`"{cs}:locked@arity"`), so that it is a command of its own and no copy of the binding's: sltables.sty:193's
/// `\def\multicolumn##1{\omit…\stmultispan…}`, its table's one-argument command, against latex.ltx's three, which
/// agupp.sty:599, eqnarray.sty:45 and srdp-tables.sty:1218 copy. One declaring none may read any number and stays
/// refused. This looks at a definition's parameters only; a `\let` never comes here, a plain `:locked` having never
/// refused one (`let_i`, as Perl's `Let`): `\let\multicolumn\mymc` stands.
fn another_interface(cs: &str, definition: &Stored) -> bool {
  let Some(key) = arena::get(s!("{cs}:locked@arity")) else {
    return false;
  };
  let arity = lookup_int_sym(key);
  let count = definition_parameters(definition).map_or(0, |params| params.get_num_args()) as i64;
  arity > 0 && count > 0 && count != arity
}

/// A definition the copies lock on `cs` let through replaces the protected meaning for good: nothing kept aside is
/// put back, and the end half follows (`\endproof` after a file's own `\proof`).
fn drop_copies_lock_aside(cs: &str) {
  if copies_lock(cs).is_some() && copies_lock_kept_aside(cs) {
    assign_value(
      &s!("{cs}:locked@cleared"),
      Stored::None,
      Some(Scope::Global),
    );
  }
}

/// Record the default of the optional argument a refused redefinition of `token` takes first, as
/// `"{cs}:redefined@default"` (`[1][\proofname]`), for the locked binding to title its own use with — only under a
/// lock that holds only against copies ([`copies_lock`]), whose binding reads it.
pub fn record_redefined_default(token: &Token, default: Tokens) {
  if token.with_cs_name(copies_lock).is_none() {
    return;
  }
  let key = arena::pin(token.with_cs_name(|cs| s!("{cs}:redefined@default")));
  state_mut!().assign_internal(
    TableName::Value,
    key,
    Stored::Tokens(default),
    Some(Scope::Global),
  );
}

/// Whether `definition` copies the interface the copies lock on `cs` protects ([`files_lock_holds`]): where the lock
/// names the internal its copies call (`"{cs}:locked@calls"`), a definition whose body calls it — amsthm.sty:77's
/// `\renewcommand{\newtheorem}{\@ifstar{\@xnthm *}{\@xnthm \relax}}`, which icmart.cls:1014 inlines (math0512035),
/// against a class's own `\newtheorem` (IEEEtran, asme2ej); else one taking an optional argument with a default first
/// ([`takes_optional_first`], amsthm's proof).
pub fn copies_locked_interface(cs: &str, definition: &Stored) -> bool {
  let called = arena::get(s!("{cs}:locked@calls")).and_then(|_| {
    match lookup_value(&s!("{cs}:locked@calls")) {
      Some(Stored::Token(internal)) => Some(internal),
      _ => None,
    }
  });
  // (by name: the copy defines the internal itself, so its meaning is the copy's own)
  match called {
    Some(internal) => matches!(definition, Stored::Expandable(defn)
      if matches!(defn.get_expansion(), Some(ExpansionBody::Tokens(body))
        if body.unlist_ref().contains(&internal))),
    None => takes_optional_first(definition),
  }
}

/// Whether a definition takes an optional argument first whose default is not empty — `[1][\proofname]`
/// (amsthm.sty:431), `[1][\thu@proof@name]` (thuthesis.cls:4052): the shape of a copy of amsthm's proof, whose
/// optional argument is the head's text and whose default the name, which a lock that holds only against copies reads
/// ([`files_lock_holds`]). An empty default (`[1][]`) adds to a head of the file's own (thmbox.sty:214
/// `\proofname\ #1`) or makes a command, not a proof environment (nccthm.sty:173 `\newcommand*{\proof}[1][]`).
///
/// A robust definition is judged by what it wraps, as [`owns_calls`] judges a robust binding: its own meaning is the
/// parameterless `\protect \cs␣` (`robust_wrapper_body`), defined after the inner `\cs␣` that takes the arguments
/// (`\DeclareRobustCommand\proof[1][\proofname]{…}`).
pub fn takes_optional_first(definition: &Stored) -> bool {
  copy_default(definition).is_some_and(|default| !default.is_empty())
}

/// The parameters `definition` declares.
fn definition_parameters(definition: &Stored) -> Option<&crate::parameter::Parameters> {
  match definition {
    Stored::Expandable(defn) => defn.get_parameters(),
    Stored::Constructor(defn) => defn.get_parameters(),
    Stored::Primitive(defn) => defn.get_parameters(),
    Stored::MathPrimitive(defn) => defn.get_parameters(),
    _ => None,
  }
}

/// The default of the optional argument `definition` takes first, if it takes one first ([`takes_optional_first`];
/// a robust definition's by its inner `\cs␣`).
fn copy_default(definition: &Stored) -> Option<Tokens> {
  if let Stored::Expandable(defn) = definition
    && let Some(inner) = robust_wrapper_of_any(defn)
  {
    return lookup_meaning(&inner).and_then(|inner| copy_default(&inner));
  }
  definition_parameters(definition)
    .and_then(|params| params.get_parameters().first())
    .filter(|param| param.optional)
    .and_then(|param| param.extra.first().cloned())
}

/// Whether the locked `binding` of `cs` owns its calls, so that the document's own definition of `cs` takes its other
/// uses ([`install_definition`]): its signature reads a braced argument — its first mandatory parameter is one of
/// [`BRACED_ARGUMENT_TYPES`], after optional ones only (`\text{}`, `\title[]{}`, `\cite OptionalMatch:* [][]
/// Semiverbatim`) — or it is itself such an override (a loop redefining it on every iteration). Derived from the
/// binding's own parameter list; a binding that reads its argument downstream (`\section`'s `\@startsection`,
/// `\footnote`, `\url`) or none (`\maketitle`) stays absolutely locked. So does the machinery (user ruling
/// 2026-10-11: the machinery stays absolutely locked): LaTeX's internal namespace, a name with `@`, which LaTeX's
/// convention keeps out of a document's reach until `\makeatletter` (clsguide.tex:187, latex.ltx:1797).
/// Its locks keep LaTeXML's engine model against code that re-implements it (`\alloc@{}{}{}{}{}`, called
/// `\alloc@0\count\countdef\insc@unt`; `\@startsection`, `\@caption`, `\@lbibitem`).
pub fn owns_calls(cs: &Token, binding: &Stored) -> bool {
  if cs.with_cs_name(|name| name.contains('@')) {
    return false;
  }
  // A robust binding is judged by what it wraps (user ruling 2026-10-15, D1 extends to robust bindings): its own
  // meaning is the parameterless `\protect \cs␣` ([`robust_wrapper_body`]), its signature the inner `\cs␣`'s — the
  // kernel `\cite` (sect11.rs) reads `[] Semiverbatim` there. Witnesses math0308041, math0612670, 0705.2148,
  // 0802.3843, 1207.1752, 1401.4197 (eplain.tex:346 `\edef\cite{\the\catcode`@}`; SYNC_STATUS 67n).
  if let Stored::Expandable(defn) = binding
    && !defn.yields_calls()
    && let Some(inner) = robust_wrapper_body(defn, cs)
  {
    return lookup_meaning(&inner).is_some_and(|inner_binding| owns_calls(&inner, &inner_binding));
  }
  let params = match binding {
    Stored::Expandable(defn) if defn.yields_calls() => return true,
    Stored::Expandable(defn) => defn.get_parameters(),
    Stored::Constructor(defn) => defn.get_parameters(),
    Stored::Primitive(defn) => defn.get_parameters(),
    Stored::MathPrimitive(defn) => defn.get_parameters(),
    _ => None,
  };
  params
    .and_then(|params| params.get_parameters().iter().find(|param| !param.optional))
    .is_some_and(|param| arena::with(param.name, |name| BRACED_ARGUMENT_TYPES.contains(&name)))
}

/// Whether the document's definition `defn` of `cs` is a VALUE — no parameters — rather than a command
/// ([`install_definition`]): neither it nor what it wraps reads an argument. A robust wrapper (`\protect \cs␣`,
/// [`robust_wrapper_body`]: `\DeclareRobustCommand\mathit[1]{…}`) is judged by its inner `\cs␣`, an ltcmd wrapper
/// (`\__cmd_start_optimized: \cs code`, `\__cmd_start:nNNnnn {o m}…`, `\__cmd_start_expandable:nNNNNn {…}…`:
/// `\RenewDocumentCommand\mathbf{m}{…}`) by its signature: written out (braced) in the general and expandable wrappers,
/// and for the optimized one the argument count ltcmd generates `\cs code` from right after the wrapper
/// (`\l__cmd_current_arg_int`, latex.ltx:1963-1983 `\__cmd_declare_cmd_optimized:Nnn`) (2306.08511, 2306.10719,
/// 2306.05287). A body naming `cs` itself is no value but a command that redefines itself on use (amsppt.sty's
/// `\def\title{\let\savedef@\title \def\title##1\endtitle{…}\title}`, whose inner command the lock refuses: a
/// recursion to `Fatal:oom`, math0410032) or recurses.
fn defines_value(cs: &Token, defn: &Expandable) -> bool {
  let reads_arguments = |params: Option<&crate::parameter::Parameters>| {
    params.is_some_and(|params| !params.get_parameters().is_empty())
  };
  let wrapped_reads_arguments = |inner: &Token| {
    lookup_definition(inner)
      .ok()
      .flatten()
      .is_some_and(|inner| reads_arguments(inner.get_parameters()))
  };
  if reads_arguments(defn.get_parameters()) {
    return false;
  }
  if let Some(inner) = robust_wrapper_body(defn, cs) {
    return !wrapped_reads_arguments(&inner);
  }
  let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
    return true;
  };
  let body = body.unlist_ref();
  if body.contains(cs) {
    return false;
  }
  if !body
    .first()
    .is_some_and(|first| first.with_str(|name| name.starts_with("\\__cmd_start")))
  {
    return true;
  }
  // `\__cmd_start:nNNnnn {<signature>}…`: a non-empty signature reads arguments.
  let signature_reads = body
    .get(1)
    .is_some_and(|t| t.get_catcode() == Catcode::BEGIN)
    && body.get(2).is_some_and(|t| t.get_catcode() != Catcode::END);
  let optimized_count = lookup_definition(&T_CS!("\\l__cmd_current_arg_int"))
    .ok()
    .flatten()
    .and_then(|count| count.value_of(Vec::new()))
    .is_some_and(|count| matches!(count, RegisterValue::Number(n) if n.value_of() > 0));
  let optimized = body
    .first()
    .is_some_and(|first| first.with_str(|name| name == "\\__cmd_start_optimized:"));
  // Not `\cs code`: ltcmd installs the wrapper before it rebuilds `\cs code`, which is still the previous
  // declaration's (`\RenewDocumentCommand\text{m}{…}` then `\RenewDocumentCommand\text{}{V}` is a value).
  !signature_reads && !(optimized && optimized_count)
}

/// The parameter types that read one TeX argument, a braced group (`read_arg`/`read_balanced`, base_parameter_types.rs):
/// a binding whose first mandatory parameter is one of them takes a braced argument ([`owns_calls`]).
pub const BRACED_ARGUMENT_TYPES: &[&str] = &[
  "Plain",
  "Position",
  "Semiverbatim",
  "ExpandedSemiverbatim",
  "UnexpandedSemiverbatim",
  "Undigested",
  "BracesKept",
  "Digested",
  "Expanded",
  "ExpandedPartially",
  "ProtectedExpanded",
  "Verbatim",
  "HyperVerbatim",
  "RequiredKeyVals",
  "RequiredKeyValsStar",
  "RequiredKeyValsPlus",
  "RequiredKeyValsStarPlus",
  "RequiredKeyValsWhole",
  "DisplayStyle",
  "TextStyle",
  "ScriptStyle",
  "ScriptscriptStyle",
  "InFractionStyle",
  "InScriptStyle",
];

/// `\lx@locked@<cs>`: where a document's override of the locked `cs` keeps the binding that handles its calls
/// ([`install_definition`]). The binding object itself, so its reversion still names `cs`.
pub fn locked_binding_token(cs: &Token) -> Token {
  T_CS!(cs.with_cs_name(|name| s!("\\lx@locked@{}", name.trim_start_matches('\\'))))
}

/// The inner `\cs␣` that the robust command `cs` wraps (its meaning the parameterless `\protect \cs␣`:
/// `\DeclareRobustCommand`, a binding's `robust => true`, [`let_i`]'s copy of either), whose definition takes the
/// arguments; `None` for any other meaning.
pub fn robust_inner(cs: &Token) -> Option<Token> {
  match lookup_meaning(cs) {
    // (a plain `\let`, as onto a locked name, shares its source's wrapper: `\protect\source␣`)
    Some(Stored::Expandable(ref wrapper)) => {
      robust_wrapper_body(wrapper, cs).or_else(|| robust_wrapper_of_any(wrapper))
    },
    _ => None,
  }
}

/// The definition a call of `cs` runs: a robust command's inner `\cs␣`'s ([`robust_inner`]), which a `\let` copy of it
/// shares, or its own.
pub fn lookup_run_definition(cs: &Token) -> Result<Option<Rc<dyn Definition>>> {
  lookup_definition(&robust_inner(cs).unwrap_or(*cs))
}

/// The other tokens that open a call of `binding` (a [`locked_binding_token`]) besides an explicit `{`: the `[` of
/// each optional argument its signature opens with, and the token of an `OptionalMatch:*`. A robust binding's
/// signature is its inner `\cs␣`'s, as in [`owns_calls`]: `\cite[p.~3]{x}` opens the kernel `\cite`.
pub fn call_openers(binding: &Token) -> Vec<Token> {
  let inner = robust_inner(binding);
  let Ok(Some(defn)) = lookup_definition(inner.as_ref().unwrap_or(binding)) else {
    return Vec::new();
  };
  let mut openers = Vec::new();
  if let Some(params) = defn.get_parameters() {
    for param in params
      .get_parameters()
      .iter()
      .take_while(|param| param.optional)
    {
      if arena::with(param.name, |name| name == "OptionalMatch") {
        openers.extend(
          param
            .extra
            .first()
            .and_then(|extra| extra.unlist_ref().first().copied()),
        );
      } else if !param.novalue {
        openers.push(T_OTHER!("["));
      }
    }
  }
  openers
}

/// Every control sequence carrying a `"{cs}:locked"` lock, sorted: for the census of which own their calls
/// ([`owns_calls`]).
pub fn locked_control_sequences() -> Vec<String> {
  let state = state!();
  let mut names: Vec<String> = state
    .value
    .iter()
    .filter(|(_, values)| matches!(values.front(), Some(Stored::Bool(true))))
    .filter_map(|(key, _)| {
      arena::with(*key, |key| {
        key.strip_suffix(":locked").map(ToString::to_string)
      })
    })
    .collect();
  names.sort();
  names
}

/// $meaning should be a definition (for defining active control sequences)
/// or another token, for \let
pub fn assign_meaning<T: Into<Stored>>(token: &Token, meaning: T, scope: Option<Scope>) {
  let mut meaning = meaning.into();
  // short-circuit guard to avoid e.g. T_MATH let to itself
  if let Stored::Token(ref mt) = meaning
    && token == mt
  {
    return;
  }
  // For \let chains: if the target token has an expandable/primitive definition,
  // store that definition directly instead of the Token indirection.
  // This ensures `\let \foo \bar` where \bar is expandable makes \foo expandable too.
  // Follow at most 50 \let links to avoid cycles.
  if let Stored::Token(ref target) = meaning {
    let mut current = *target;
    for _ in 0..50 {
      match lookup_meaning(&current) {
        Some(Stored::Token(next)) => {
          current = next; // follow chain
        },
        Some(Stored::None) | None => break, // dead end — keep as Token
        Some(defn) => {
          // Found a real definition — use it directly
          meaning = defn;
          break;
        },
      }
    }
  }
  note_copy_provides_assignment(token);
  let csname_sym = token.pin_cs_name();
  state_mut!().assign_internal(TableName::Meaning, csname_sym, meaning, scope);
}

/// A control sequence's binding under another meaning ([`MaskedMeaning::over`]).
pub struct MaskedMeaning {
  key:  SymStr,
  /// the binding's place, counted from the outermost
  at:   usize,
  own:  Stored,
  mask: Stored,
}

impl MaskedMeaning {
  /// Gives the binding of `token` in force, whichever group made it, the meaning `mask` until [`MaskedMeaning::unmask`]
  /// (Rust-only): code run between the two may leave a group open or close one. `None`: unbound, nothing masked.
  pub fn over(token: &Token, mask: Stored) -> Option<Self> {
    let key = meaning_key(token);
    let mut state = state_mut!();
    let at = state.meaning.get(&key)?.len().checked_sub(1)?;
    state.journal_touch(TableName::Meaning, key);
    let own = std::mem::replace(state.meaning.get_mut(&key)?.front_mut()?, mask.clone());
    Some(MaskedMeaning { key, at, own, mask })
  }

  /// Gives the binding its own meaning back; one whose group has ended, or that was assigned since, stays as it is.
  pub fn unmask(self) {
    let mut state = state_mut!();
    state.journal_touch(TableName::Meaning, self.key);
    if let Some(bindings) = state.meaning.get_mut(&self.key)
      && let Some(place) = bindings.len().checked_sub(self.at + 1)
      && bindings[place] == self.mask
    {
      bindings[place] = self.own;
    }
  }
}

/// Re-point every `\let` copy of `cs`'s current definition — any other meaning bound to that very
/// definition (the same `Rc`: taken while it was in force, and not redefined since) — to `new`.
/// Each binding is replaced in place, so a copy keeps its scope: a local copy stays local, and one
/// a group shadows is `new` again when the group ends. Returns how many bindings were re-pointed;
/// `cs` itself is left to the caller, which installs `new` for it. For a definition TeX treats as
/// fixed before any code runs but installed late here: the job's `\jobname`
/// (`core_interface::install_jobname`).
///
/// The walk over the meaning table is bounded by the definition's holders. Each holder besides
/// `cs`'s own binding and this lookup may be a copy, so a definition nobody else holds needs no
/// walk (no preload ran before the job), and the walk stops once as many copies as holders are
/// found. A holder outside the table (a snapshot) leaves the bound loose, never short.
pub fn rebind_let_copies(cs: &Token, new: &Stored) -> usize {
  let Some(Stored::Expandable(old_def)) = lookup_meaning(cs) else {
    return 0;
  };
  let mut unseen = Rc::strong_count(&old_def).saturating_sub(2);
  if unseen == 0 {
    return 0;
  }
  let own = meaning_key(cs);
  let mut rebound = 0;
  let mut state = state_mut!();
  // (the keys holding a copy, journaled — and recorded — before they are rewritten in place)
  if state.journal.is_some() || !state.meaning_recorders.is_empty() {
    let copies: Vec<SymStr> = state
      .meaning
      .iter()
      .filter(|(key, values)| {
        **key != own
          && values
            .iter()
            .any(|value| matches!(value, Stored::Expandable(def) if Rc::ptr_eq(def, &old_def)))
      })
      .map(|(key, _)| *key)
      .collect();
    for key in copies {
      state.journal_touch(TableName::Meaning, key);
    }
  }
  'walk: for (key, values) in state.table_mut(TableName::Meaning).iter_mut() {
    if *key == own {
      continue;
    }
    for value in values.iter_mut() {
      if matches!(value, Stored::Expandable(def) if Rc::ptr_eq(def, &old_def)) {
        *value = new.clone();
        rebound += 1;
        unseen -= 1;
        if unseen == 0 {
          break 'walk;
        }
      }
    }
  }
  rebound
}

/// Remove a token's meaning entirely — the token becomes undefined, as if it
/// had never been defined, so a later use takes the normal undefined-CS error
/// path naming the token itself. For a format layer retracting a definition
/// inherited from a lower layer that the emulated format must not expose
/// (e.g. plain.tex's `\+` in a LaTeX session — real LaTeX is INITEX-based and
/// never defines it). The format may load inside a group (a braced `\input`):
/// every open frame's count of the name goes too, as a `\global` assignment's
/// does (State.pm:156-168), so no group end pops a binding that is gone.
pub fn remove_meaning_global(token: &Token) {
  let key = meaning_key(token);
  let mut state = state_mut!();
  state.journal_touch(TableName::Meaning, key);
  for frame in state.undo.iter_mut() {
    let counts = frame.table_mut(TableName::Meaning);
    if counts.may_hold(key) {
      counts.remove(&key);
    }
  }
  state.meaning.remove(&key);
}

/// Begin recording what assignments change, to undo them all ([`AssignmentJournalGuard::rollback`]) or keep them
/// ([`AssignmentJournalGuard::keep`]; also on drop, so a panic leaves no journal open): a transaction over the binding
/// tables, of every assignment however scoped and of the in-place edits of the tables (`push_value`,
/// `assign_mapping`, `lookup_value_mut`, `checkout_value`/`checkin_value`, named-scope activation,
/// `rebind_let_copies`, the graphics path list), of a font's parameter array (`set_font_parameter`, saved as a copy), an input
/// stream's mouth (`input_stream_to_change`) and a box register's dimensions (`journal_box_dimension`), each edited in place,
/// and of a name's standing in the fallback-guess set
/// (`AssignmentJournal::standings`, FM S2a.2 r9: siamart's `\AND`, 2409.10200). Not of what lives outside the tables: the
/// provide-only and stand-in name sets, which change only while a package or class loads. Made for the replay of a refused
/// frontmatter setter (sect05.rs `replay_class_setter`), which a setter that errs half-way must not leave half-done
/// (jsty3-author.sty:542's expl3 author list, which its printer then looped over: 2607.24171). `None`, recording
/// nothing, while one is already open (journals do not nest); a journal its guard could not close (the state was
/// borrowed when the guard dropped) is discarded here.
pub fn begin_assignment_journal() -> Option<AssignmentJournalGuard> {
  let mut state = state_mut!();
  if state.journal.is_some() && JOURNAL_GUARD_LIVE.get() {
    return None;
  }
  let frames = state.undo.iter().rev().map(|frame| frame.id).collect();
  state.journal = Some(AssignmentJournal {
    meaning_log: None,
    frames,
    saved: rustc_hash::FxHashMap::default(),
    standings: rustc_hash::FxHashMap::default(),
    box_dimensions: Vec::new(),
    watch: WATCH.get(),
  });
  JOURNAL_GUARD_LIVE.set(true);
  WRITES_WATCHED.set(true);
  Some(AssignmentJournalGuard { open: true })
}

/// Begin recording which meanings are assigned, each with its value before its first assignment since
/// ([`end_meaning_recorder`]): what [`AssignmentJournalGuard::assigned`] reads of [`TableName::Meaning`], without the
/// journal — recorders nest, and a journal (a speculative run's, a replay's) may open and close inside one. Made for a
/// displaced setter's call (frontmatter_stores.rs `\lx@displaced@begin`), whose own code may run a speculative label
/// read (queue_digest.rs `speculative_label_ink`: utarticle.cls:125's `\address` prints its `\@makeadmark{\@tempb}`,
/// 1209.6020). Kept in the state, so a document that stops inside a call leaves none to the next. Returns its depth:
/// how many were open before it, which [`end_meaning_recorder_at`] closes it by.
pub fn begin_meaning_recorder() -> usize {
  let recorders = &mut state_mut!().meaning_recorders;
  recorders.push(rustc_hash::FxHashMap::default());
  recorders.len() - 1
}

/// Close the innermost meaning recorder ([`begin_meaning_recorder`]): the meanings assigned since it began, each with
/// its value then (`None`: unbound). Empty when none is open.
pub fn end_meaning_recorder() -> Vec<(SymStr, Option<Stored>)> {
  state_mut!()
    .meaning_recorders
    .pop()
    .map(|recorded| recorded.into_iter().collect())
    .unwrap_or_default()
}

/// Close the meaning recorder [`begin_meaning_recorder`] opened at `depth`, and every one opened inside it and left open
/// (an `Err` out of a displaced call between its begin and its end): the meanings it recorded, as
/// [`end_meaning_recorder`]; empty when it is no longer open.
pub fn end_meaning_recorder_at(depth: usize) -> Vec<(SymStr, Option<Stored>)> {
  let recorders = &mut state_mut!().meaning_recorders;
  if recorders.len() <= depth {
    return Vec::new();
  }
  recorders.truncate(depth + 1);
  recorders
    .pop()
    .map(|recorded| recorded.into_iter().collect())
    .unwrap_or_default()
}

/// A meaning assigned in the meaning log ([`begin_meaning_log`]).
#[derive(Debug, Clone, Copy)]
pub struct MeaningAssigned {
  /// the meaning's key
  pub key:    SymStr,
  /// whether globally
  pub global: bool,
  /// the token being invoked
  pub by:     Token,
}

/// Begin logging the meanings assigned on the open journal by a token with a field provenance (`Token::prov`), in order:
/// what a rehearsal reads a definition in its field by (the engine's `field_notes`), since a
/// definition leaves no box. What a token of no provenance assigns is no invocation of the field's, wherever it stands:
/// `\begin{minipage}`'s hooks, the `\size@update` that `\selectfont` puts back. One rehearsal at a time, journals not nesting
/// ([`begin_assignment_journal`]); the log goes with the journal.
pub fn begin_meaning_log() {
  if let Some(journal) = state_mut!().journal.as_mut() {
    journal.meaning_log = Some(Vec::new());
  }
}

/// Whether the meaning log ([`begin_meaning_log`]) holds nothing since it was last read.
pub fn meaning_log_is_empty() -> bool {
  state!()
    .journal
    .as_ref()
    .and_then(|journal| journal.meaning_log.as_ref())
    .is_none_or(Vec::is_empty)
}

/// Exchange what the meaning log ([`begin_meaning_log`]) holds since it was last read with `buffer`, an empty one: a field
/// token's read of the log, so it allocates nothing.
pub fn swap_meaning_log(buffer: &mut Vec<MeaningAssigned>) {
  if let Some(log) = state_mut!()
    .journal
    .as_mut()
    .and_then(|journal| journal.meaning_log.as_mut())
  {
    std::mem::swap(log, buffer);
  }
}

thread_local! {
  /// Whether an [`AssignmentJournalGuard`] is live: one that dropped while the state was borrowed leaves its journal
  /// for the next [`begin_assignment_journal`] to discard.
  static JOURNAL_GUARD_LIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
  /// The watch held on the state ([`watch_state`]): its number, 0 when none is or the state changed since.
  static WATCH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

thread_local! {
  /// Whether a write is noted: a journal's guard is live or a watch is held. The one test a write pays.
  static WRITES_WATCHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Set the watch held ([`WATCH`]), 0 to end it.
fn set_watch(watch: u64) {
  WATCH.set(watch);
  WRITES_WATCHED.set(watch != 0 || JOURNAL_GUARD_LIVE.get());
}

/// The journal's guard is gone ([`JOURNAL_GUARD_LIVE`]).
fn end_journal_guard() {
  JOURNAL_GUARD_LIVE.set(false);
  WRITES_WATCHED.set(WATCH.get() != 0);
}

thread_local! {
  /// The last watch begun: numbers only grow, so none is begun twice.
  static LAST_WATCH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// A write to `key` of `table_name`, in place or not ([`State::journal_touch`]): it ends the watch held, but a
/// LaTeXML-internal value's (a key `lx…` in the value table: a frontmatter flag, which no TeX code reads).
#[inline]
fn note_state_change(table_name: TableName, key: SymStr) {
  if WATCH.get() != 0
    && (table_name != TableName::Value || arena::first_bytes::<2>(key) != Some(*b"lx"))
  {
    set_watch(0);
  }
}

/// Begin a watch on the state, ending the one held (the title-page reading's key, `latex_constructs::title_page_reading`).
/// Every write ends it (an assignment, a write in place, a box's `\wd`, a group's end restoring a value) but an `lx…`
/// value's; a rollback ([`AssignmentJournalGuard::rollback`]) puts back the watch it began with, with the state.
pub fn watch_state() -> u64 {
  let watch = LAST_WATCH.get() + 1;
  LAST_WATCH.set(watch);
  set_watch(watch);
  watch
}

/// Is the state unchanged since `watch` began ([`watch_state`])?
pub fn state_unchanged_since(watch: u64) -> bool { watch != 0 && WATCH.get() == watch }

/// The open assignment journal ([`begin_assignment_journal`]).
#[must_use = "an assignment journal is kept or rolled back"]
pub struct AssignmentJournalGuard {
  open: bool,
}

impl AssignmentJournalGuard {
  /// The keys of `table` the journal saw assigned since it began, each with its value then (the front of its stack;
  /// `None`: unbound).
  pub fn assigned(&self, table: TableName) -> Vec<(SymStr, Option<Stored>)> {
    let state = state!();
    let Some(journal) = state.journal.as_ref() else {
      return Vec::new();
    };
    journal
      .saved
      .iter()
      .filter(|((t, _), _)| *t == table)
      .map(|((_, key), (values, _))| (*key, values.as_ref().and_then(|v| v.front().cloned())))
      .collect()
  }

  /// Close the journal, keeping every assignment made since it began.
  pub fn keep(mut self) {
    self.open = false;
    end_journal_guard();
    state_mut!().journal = None;
  }

  /// Close the journal, undoing every assignment made since it began: each key's values and its counts in the frames
  /// open then are put back as they were. Only when exactly those frames are open again — the same frames, by id,
  /// each one opened since closed and none of them closed: false, undoing nothing (the assignments stay), otherwise.
  pub fn rollback(mut self) -> bool {
    self.open = false;
    end_journal_guard();
    let mut state = state_mut!();
    let Some(journal) = state.journal.take() else {
      return false;
    };
    if !state
      .undo
      .iter()
      .rev()
      .map(|frame| frame.id)
      .eq(journal.frames.iter().copied())
    {
      return false;
    }
    for ((table_name, key), (values, counts)) in journal.saved {
      match values {
        Some(values) => {
          state.table_mut(table_name).insert(key, values);
        },
        None => {
          state.table_mut(table_name).remove(&key);
        },
      }
      for frame in state.undo.iter_mut() {
        let id = frame.id;
        let frame_table = frame.table_mut(table_name);
        frame_table.remove(&key);
        if let Some((_, n)) = counts.iter().find(|(at, _)| *at == id) {
          frame_table.insert(key, *n);
        }
      }
    }
    for (key, (standing, outside)) in journal.standings {
      state.set_standing(key, standing);
      for frame in state.undo.iter_mut() {
        frame.standings.remove(&key);
        if let Some((_, standing)) = outside.iter().find(|(at, _)| *at == frame.id) {
          frame.standings.insert(key, *standing);
        }
      }
    }
    for (a_box, property, value) in journal.box_dimensions.into_iter().rev() {
      match value {
        Some(value) => {
          a_box.try_set_property(property, value);
        },
        None => {
          a_box.try_remove_property(property);
        },
      }
    }
    set_watch(journal.watch);
    true
  }
}

impl Drop for AssignmentJournalGuard {
  fn drop(&mut self) {
    if self.open {
      end_journal_guard();
      if let Ok(mut state) = state_root().try_borrow_mut() {
        state.journal = None;
      }
    }
  }
}

/// Every control sequence whose current meaning satisfies `keep`, with that meaning: a whole-table scan, for a
/// one-off survey of what a loaded file defined (K11's reader scan, `frontmatter_stores.rs`), never a hot path.
pub fn current_meanings_where(keep: impl Fn(&Stored) -> bool) -> Vec<(SymStr, Stored)> {
  state!()
    .meaning
    .iter()
    .filter_map(|(key, entry)| match entry.front() {
      Some(stored) if !matches!(stored, Stored::None) && keep(stored) => {
        Some((*key, stored.clone()))
      },
      _ => None,
    })
    .collect()
}

/// Whether the meaning key `key` (a [`meaning_key`]) is bound now.
pub fn has_meaning_key(key: SymStr) -> bool { !matches!(meaning_by_key(key), Stored::None) }

// keep this in sync with `lookup_meaning`, it is copied over for optimization purposes
pub fn has_meaning(token: &Token) -> bool {
  if token.get_catcode().is_active_or_cs() && token.text != pin!("") {
    match state!().meaning.get(&meaning_key(token)) {
      Some(entry) => match entry.front() {
        None | Some(Stored::None) => false,
        Some(_) => true,
      },
      None => false,
    }
  } else {
    true
  }
}

/// used for expansion & various queries
/// Since we're not doing digestion here, we don't need to handle mathactive,
/// nor cs let to executable tokens
/// This returns a definition object, or undef
pub fn lookup_definition(key: &Token) -> Result<Option<Rc<dyn Definition>>> {
  Ok(
    if let Some(defs) = state!().lookup_definition_internal(key) {
      match defs.front() {
        Some(Stored::Conditional(entry)) => Some(entry.clone()),
        Some(Stored::Constructor(entry)) => Some(entry.clone()),
        Some(Stored::Expandable(entry)) => Some(entry.clone()),
        Some(Stored::MathPrimitive(entry)) => Some(entry.clone()),
        Some(Stored::Primitive(entry)) => Some(entry.clone()),
        Some(Stored::Register(entry)) => Some(entry.clone()),
        Some(Stored::None) | Some(Stored::Token(_)) | None => None,
        Some(v) => {
          let message = s!("in lookup_definition for {:?}. Value was: {:?}", key, v);
          Error!("unexpected", "value", message);
          None
        },
      }
    } else {
      None
    },
  )
}

/// Returns a definition as `Stored` so that one can call `.read_arguments`
///
/// This can't be specialized during compile-time over a trait object?
/// Instead we'll dispatch via `Stored` at runtime, to allow generic calls.
pub fn lookup_definition_stored(key: &Token) -> Result<Option<Stored>> {
  Ok(match state!().lookup_definition_internal(key) {
    Some(defs) => match defs.front() {
      // Still, good time to handle the Token case and catch weird storage errors
      Some(Stored::Conditional(entry)) => Some(Stored::Conditional(Rc::clone(entry))),
      Some(Stored::Constructor(entry)) => Some(Stored::Constructor(Rc::clone(entry))),
      Some(Stored::Expandable(entry)) => Some(Stored::Expandable(Rc::clone(entry))),
      Some(Stored::MathPrimitive(entry)) => Some(Stored::MathPrimitive(Rc::clone(entry))),
      Some(Stored::Primitive(entry)) => Some(Stored::Primitive(Rc::clone(entry))),
      Some(Stored::Register(entry)) => Some(Stored::Register(Rc::clone(entry))),
      Some(Stored::Token(entry)) => Some(Stored::Expandable(Rc::new(Expandable {
        cs: key.with_str(|k| T_CS!(k)),
        paramlist: None,
        expansion: (*entry).into(),
        ..Expandable::default()
      }))),
      // A control sequence `\let` to an undefined one (`let_i`) has no definition, as in
      // `lookup_definition`.
      Some(Stored::None) => None,
      Some(v) => {
        let message = s!("in lookup_definition for {:?}. Value was: {:?}", key, v);
        Error!("unexpected", "value", message);
        None
      },
      None => None,
    },
    _ => None,
  })
}

/// A specialized version of `lookup_definition` for registers, since we can't adequately perform
/// multi-dispatch when we have a "Self: Sized" for the Definition trait object.
pub fn lookup_register_definition(key: &Token) -> Option<Rc<Register>> {
  match state!().lookup_definition_internal(key) {
    Some(defs) => match defs.front() {
      Some(Stored::Register(entry)) => Some(Rc::clone(entry)),
      _ => None,
    },
    _ => None,
  }
}
/// Recognizes mathactive tokens in math mode and also looks for
/// cs that have been let to other `executable' tokens.
/// Returns a definition object, or a "self inserting" token.
/// Used for digestion.
pub fn lookup_digestable_definition(token: &Token) -> Option<Stored> {
  let cc = token.get_catcode();
  let t_sym = token.get_sym();
  let is_active_or_cs = cc.is_active_or_cs();
  let lookup_sym = if is_active_or_cs
    || ((cc == Catcode::LETTER || (cc == Catcode::OTHER))
      && lookup_bool_sym(crate::pin!("IN_MATH"))
      && (lookup_mathcode_sym(t_sym).unwrap_or(0) == 0x8000)
      && !crate::stomach::digesting_delimiter())
  {
    // `\special_relax`-family tokens digest under the bare `\special_relax` no-op.
    meaning_key(token)
  } else {
    // Use cached SymStr from `Catcode::name_sym` instead of re-interning
    // `cc.name()` (a &'static str) on every non-active-or-cs token —
    // saves a hashmap probe per token on the digest hot path.
    cc.name_sym()
  };
  // Debug!("Looking up digestable {:?}", lookupname);
  let state = state!();
  let entry_opt = state.meaning.get(&lookup_sym);
  if lookup_sym != pin!("") && entry_opt.is_some() && !entry_opt.as_ref().unwrap().is_empty() {
    // Debug!("Found definition for: {:?}", lookupname);
    if let Some(entry) = entry_opt
      && let Some(front) = entry.front()
    {
      if let Stored::Token(t) = front {
        if let Some(lookup_name) = t.get_executable_primitive_name() {
          let lookup_sym = arena::pin(lookup_name);
          if let Some(retry_entry) = state!().meaning.get(&lookup_sym) {
            // special case,
            // If a cs has been let to an executable token, lookup ITS defn.
            return retry_entry.front().cloned();
          }
        }
        // Also follow \let chains for CS tokens: if \foo is \let to \bar,
        // resolve \bar's definition. This handles expl3 aliases like
        // \tex_long:D → \long, \tex_gdef:D → \gdef.
        if t.get_catcode() == Catcode::CS
          && let Some(target_entry) = state.meaning.get(&t.text)
          && let Some(target_front) = target_entry.front()
          && !matches!(target_front, Stored::Token(_) | Stored::None)
        {
          return Some(target_front.clone());
        }
      }
      // Perl State.pm:474 lookupDigestableDefinition: the guard
      // `($defn = $$entry[0])` is FALSE when the entry's value is undef, so
      // execution falls through to `return $token` (self-inserting) for a
      // LETTER/OTHER token and to `return undef` for an active/CS one. A
      // math-active LETTER/OTHER character whose active meaning was `\let`
      // to an undefined CS hits exactly this case — e.g. braket-style
      // `\Pr{A|B}`: the macro body does `\mathcode`\|=32768 \let|\SetVert`
      // with `\SetVert` itself undefined (neither our nor Perl's braket
      // binding defines it), leaving `|`'s meaning an explicit
      // `Stored::None`. Returning `Some(Stored::None)` here routed the `|`
      // to generateErrorStub ("The token T_OTHER[|] is not defined"); Perl
      // instead self-inserts the literal char. Mirror Perl: a None-valued
      // entry for a non-active/CS (math-active) char self-inserts; active/CS
      // tokens still fall to the `None` return below. Witness 1602.01342.
      if matches!(front, Stored::None) && !is_active_or_cs {
        return Some(token.into());
      }
      // if a regular definition, just return.
      return Some(front.clone());
    }
  } else if is_active_or_cs {
    return None;
  }
  Some(token.into())
}

// NOTE: Common usage patterns seem to be to lookup
//   expandable definitions
//   register values
//   conditionals
//   digestibles
// or just variants on testing defined-ness
// May be will introduce more clarity (possibly efficiency)
// to collect those more uniformly and implement here, or in Package

//======================================================================
/// Starts a new level of grouping.
/// Note that this is lower level than C<\bgroup>;
/// Diagnostic helper: dump the keys in undo`0`'s value table.
/// For temporary instrumentation only — no production callers should rely on this.
/// The newest `n` values bound to `key` in the Value table, newest first —
/// one entry per frame that bound it (`LXML_TRACE_FRAMES` group-stack dump).
pub fn value_history(key: &str, n: usize) -> Vec<String> {
  let key_sym = arena::pin(key);
  state!()
    .value
    .get(&key_sym)
    .map(|d| d.iter().take(n).map(|v| v.to_string()).collect())
    .unwrap_or_default()
}

pub fn dump_top_frame_keys() -> String {
  let state = state!();
  let f0 = state.undo.front().expect("undo is non-empty");
  let mut entries: Vec<String> = Vec::new();
  for (k, v) in f0.table(TableName::Value).iter() {
    let val = state
      .value
      .get(k)
      .and_then(|vec| vec.front())
      .map(|s| format!("{s:?}"))
      .unwrap_or_else(|| "<none>".into());
    let ks: String = arena::with(*k, |s| s.to_string());
    entries.push(format!("{ks}=[{v}, {val}]"));
  }
  entries.sort();
  entries.join(", ")
}

/// The most groups open at once: one more is an endless loop's, where TeX stops at 255 (tex.web §274; OD 1622). Our
/// frames also serve boxes and modes; the deepest of 368 papers traced holds 122 (2102.05736).
pub const GROUP_DEPTH_LIMIT: usize = 10_000;

/// The Fatal of the group past [`GROUP_DEPTH_LIMIT`] (2102.08340): no `Result` reaches the caller of [`push_frame`], so
/// it is stashed (`error::record_last_fatal`) and the next digestion step raises it.
#[cold]
#[inline(never)]
fn group_limit_fatal() {
  let fatal = Error::from(ErrorData {
    target:   ErrorTarget::Timeout,
    category: ErrorCategory::GroupLimit,
    message:  s!("Group nesting limit of {GROUP_DEPTH_LIMIT} exceeded, infinite loop?"),
  });
  fatal.log_fatal();
  record_last_fatal(&fatal);
}

pub fn push_frame() {
  // Easy: just push a new undo frame.
  if *crate::stomach::TRACE_FRAMES {
    eprintln!(
      "[state] push_frame depth {} -> {}",
      get_frame_depth(),
      get_frame_depth() + 1
    );
  }
  let frames = {
    let undo = &mut state_mut!().undo;
    undo.push_front(UndoFrame::default());
    undo.len()
  };
  // (the bottom frame is no group; `==`: the frames stay open while the document is built, whose pushes raise nothing)
  if frames == GROUP_DEPTH_LIMIT + 2 {
    group_limit_fatal();
  }
}

/// Snapshot of the keys currently bound at the topmost (calling) undo frame
/// for the Meaning table. Used by Perl-style autoload triggers that need to
/// promote everything a package's load just installed at this scope to
/// GLOBAL — without that promotion, sibling autoload triggers fired AFTER
/// a group pop would re-fire on a now-undefined sibling CS (the canonical
/// case is `\begin{subequations}` triggering amsmath autoload at depth=N,
/// then a later `\begin{align}` at depth=0 finding `\align` undefined
/// because amsmath's depth=N install was popped on `\end{subequations}`).
pub fn snapshot_top_frame_meaning_keys() -> Vec<SymStr> {
  state!()
    .undo
    .front()
    .map(|f| f.meaning.keys().copied().collect())
    .unwrap_or_default()
}

/// The rest of each defined control sequence's name that begins with `prefix`: the `<type>` of latex.ltx's
/// `\ftype@<type>`, one per float type. In no particular order.
pub fn defined_names_after_prefix(prefix: &str) -> Vec<String> {
  state!()
    .meaning
    .iter()
    .filter(|(_, values)| {
      values
        .front()
        .is_some_and(|value| !matches!(value, Stored::None))
    })
    .filter_map(|(key, _)| arena::with(*key, |name| name.strip_prefix(prefix).map(str::to_string)))
    .collect()
}

/// The meanings first made in the innermost group: the control sequences bound at the topmost frame and nowhere
/// outside it (every binding they have is the frame's), with their current binding (a key bound there to nothing is
/// left out).
pub fn top_frame_new_meanings() -> Vec<(SymStr, Stored)> {
  let state = state!();
  let Some(frame) = state.undo.front() else {
    return Vec::new();
  };
  frame
    .meaning
    .iter()
    .filter_map(|(key, count)| {
      let values = state.meaning.get(key)?;
      if values.len() > *count {
        return None;
      }
      values
        .front()
        .filter(|value| !matches!(value, Stored::None))
        .map(|value| (*key, value.clone()))
    })
    .collect()
}

/// The meanings the topmost `n` frames bind — new ones and changes to what an outer frame defined — that are plain
/// groups (`{…}`, `\begingroup`): a frame an environment or a mode opened (it binds `current_environment` or `MODE`)
/// is skipped, its bindings being that construct's own machinery. Each key with the binding of the innermost such frame
/// that binds it (a key bound there to nothing is left out). For a replayed environment begin code (sect05.rs
/// `replay_class_setter`).
pub fn top_group_frames_meanings(n: usize) -> Vec<(SymStr, Stored)> {
  let state = state!();
  let environment = crate::pin!("current_environment");
  let mode = crate::pin!("MODE");
  // how many bindings of a key the frames above the current one hold: the current frame's is at that position
  let mut above: HashMap<SymStr, usize> = HashMap::default();
  let mut chosen: Vec<(SymStr, Stored)> = Vec::new();
  let mut seen: HashSet<SymStr> = HashSet::default();
  for frame in state.undo.iter().take(n) {
    let plain_group = !frame.value.contains_key(&environment) && !frame.value.contains_key(&mode);
    for (key, count) in frame.meaning.iter() {
      let offset = above.entry(*key).or_insert(0);
      if plain_group
        && *count > 0
        && seen.insert(*key)
        && let Some(value) = state
          .meaning
          .get(key)
          .and_then(|values| values.get(*offset))
        && !matches!(value, Stored::None)
      {
        chosen.push((*key, value.clone()));
      }
      *offset += *count;
    }
  }
  chosen
}

/// The keys bound at the topmost frame for the Meaning and Value tables, taken before an autoloaded package loads,
/// and the meaning recorder ([`begin_meaning_recorder`]) open over the load; see [`hoist_top_frame_package_load`],
/// which closes it (as dropping it does: a load that fails).
pub struct TopFrameKeys {
  meaning:  Vec<SymStr>,
  value:    Vec<SymStr>,
  recorder: Option<usize>,
}
pub fn snapshot_top_frame_keys() -> TopFrameKeys {
  let (meaning, value, locked) = {
    let state = state!();
    let frame = state.undo.front();
    (
      frame
        .map(|f| f.meaning.keys().copied().collect())
        .unwrap_or_default(),
      frame
        .map(|f| f.value.keys().copied().collect())
        .unwrap_or_default(),
      frame.is_none_or(|f| f.locked),
    )
  };
  // (a locked frame is where a global assignment lands: nothing there to hoist, and the lazy LaTeX.pool load at the
  // base frame records no 23,000 meanings)
  TopFrameKeys {
    meaning,
    value,
    recorder: (!locked).then(begin_meaning_recorder),
  }
}
impl Drop for TopFrameKeys {
  fn drop(&mut self) {
    if let Some(depth) = self.recorder.take() {
      end_meaning_recorder_at(depth);
    }
  }
}

/// Hoist what an autoloaded package installed at the topmost frame since `pre` was taken — its meanings and its
/// values — to GLOBAL scope. The trigger (`def_autoload`, OmniBus's `\lx@late@usepackage`, the LaTeX-pool autoload) is
/// cleared and the package's loaded-flag set globally, so what the package defines must live as long. Fired inside a
/// group, natbib's locked `\citep` was otherwise popped while its lock survived, every later `\citep` undefined (arXiv
/// 2605.08349, 2605.10423, 2605.14513, 2605.04028: `Fatal:TooManyErrors`), and its citation style reverted after the
/// group. A meaning the group had bound before the load and the load re-bound there goes too (the frame's count stays
/// 1, a local assignment replacing its binding: State.pm:169-174): natbib's `\let\bibitem\lx@nat@bibitem`,
/// loaded by OmniBus's hook in a `thebibliography` that had armed `\bibitem`, was popped at the list's end, and the
/// next list's `\bibitem` ran the hook forever (arXiv 2006.04387, KNOWN_PERL_ERRORS #1367). A value the group had
/// bound stays the group's: those are its own machinery (the mode, the font, the list's registers).
pub fn hoist_top_frame_package_load(mut pre: TopFrameKeys) {
  let recorded = pre
    .recorder
    .take()
    .map(end_meaning_recorder_at)
    .unwrap_or_default();
  let rebound: Vec<SymStr> = {
    let state = state!();
    let before: rustc_hash::FxHashSet<SymStr> = pre.meaning.iter().copied().collect();
    let frame = state.undo.front();
    recorded
      .into_iter()
      .filter(|(key, then)| {
        before.contains(key)
          && frame.is_some_and(|f| f.meaning.get(key).is_some_and(|count| *count > 0))
          && !matches!(
            (state.meaning.get(key).and_then(|stack| stack.front()), then),
            (Some(now), Some(then)) if same_meaning(now, then)
          )
      })
      .map(|(key, _)| key)
      .collect()
  };
  hoist_top_frame_delta(TableName::Meaning, &pre.meaning, &rebound, false);
  hoist_top_frame_delta(TableName::Value, &pre.value, &[], false);
}

/// Hoist the conditionals installed at the topmost frame since `pre_snapshot`
/// was taken to GLOBAL scope: for a package loaded inside a LaTeXML subfile
/// bracket (`require_package`, OXIDIZED_DESIGN #65). Idempotent: keys already
/// in `pre_snapshot` are skipped, re-bound or not, so a conditional the child's
/// own preamble set stays the child's.
pub fn hoist_top_frame_conditional_delta(pre_snapshot: &[SymStr]) {
  hoist_top_frame_delta(TableName::Meaning, pre_snapshot, &[], true);
}

/// Hoist to GLOBAL scope the keys of `table` the topmost frame bound since `pre_snapshot` (its keys then) was taken,
/// and the keys in `rebound`.
fn hoist_top_frame_delta(
  table: TableName,
  pre_snapshot: &[SymStr],
  rebound: &[SymStr],
  conditionals_only: bool,
) {
  let pre: rustc_hash::FxHashSet<SymStr> = pre_snapshot.iter().copied().collect();
  let new_keys: Vec<SymStr> = {
    let state = state!();
    state
      .undo
      .front()
      .map(|f| {
        f.table(table)
          .keys()
          .copied()
          .filter(|k| !pre.contains(k))
          .chain(rebound.iter().copied())
          .collect()
      })
      .unwrap_or_default()
  };
  for key in new_keys {
    let current = {
      let state = state!();
      state
        .table(table)
        .get(&key)
        .and_then(|stack| stack.front().cloned())
    };
    if let Some(value) = current {
      // CONDITIONALS ONLY, for a subfile bracket. The failure this exists for is a definition destroyed
      // while a GLOBAL document hook still reads it, and every witness is a
      // `\newif` conditional (`\ifpgf@external@grabshipout`, OXIDIZED_DESIGN
      // #65). Hoisting a package's ordinary macros too is what makes a second
      // sibling subfile render the FIRST one's content: promoting pkgA's
      // `\newcommand` to global makes pkgB's same-named `\newcommand` a silent
      // no-op, so sibling B shows A's body — silent wrong content, and worse
      // than Perl, which scopes both. `\newif` installs `\ifX` as a Conditional
      // (`\Xtrue`/`\Xfalse` are plain macros the hooks do not read), so this
      // filter keeps every witness working while leaving macros scoped.
      if conditionals_only && !matches!(value, Stored::Conditional(_)) {
        continue;
      }
      // Direct re-bind via assign_internal so we don't need to round-trip a
      // full Token. The Meaning table is keyed by SymStr (the CS name);
      // any future read via `assign_meaning(token, ...)` would reach the
      // same cell. Scope::Global removes higher-frame undo entries and
      // installs at the lowest non-locked frame. A scope move, not a new
      // definition: whatever origin is current, a meaning keeps its standing
      // as a fallback class's guess or not (`fallback_meanings`; the lazy
      // LaTeX.pool hoist had made a pool convenience ours and refused the
      // document's `\newcommand`). Guard:
      // `reentrancy_tests::package_load_hoist_keeps_fallback_standing`.
      let fallback = if table == TableName::Meaning {
        state!().fallback_meanings.get(&key).copied()
      } else {
        None
      };
      let mut state = state_mut!();
      state.assign_internal(table, key, value, Some(Scope::Global));
      if table == TableName::Meaning {
        state.set_standing(key, fallback);
      }
    }
  }
}
/// Ends the current level of grouping.
/// Note that this is lower level than `\egroup`;
pub fn pop_frame() -> Result<()> {
  if *crate::stomach::TRACE_FRAMES {
    eprintln!(
      "[state] pop_frame depth {} -> {}",
      get_frame_depth(),
      get_frame_depth().saturating_sub(1)
    );
  }
  let mut state = state_mut!();
  if state.undo.front().as_ref().unwrap().locked {
    fatal!(
      TargetUnexpected,
      Endgroup,
      "attempt to pop last locked stack frame"
    );
  // Fatal('unexpected', '<endgroup>', $self->getStomach,
  // "Attempt to pop last locked stack frame"); }
  } else {
    let popped_frame = state.undo.pop_front().unwrap();
    let watched = WATCH.get() != 0;
    for table_name in TableName::variants() {
      let undo_table = popped_frame.table(*table_name);
      if undo_table.is_empty() {
        continue; // (`table_mut` makes the catcode table forget its kept answers)
      }
      let state_table = state.table_mut(*table_name);
      for (key, undo_count) in undo_table.iter() {
        // (a value restored is a change of the state's: [`watch_state`])
        if watched && *undo_count > 0 {
          note_state_change(*table_name, *key);
        }
        // Typically only 1 value to shift off the table, unless scopes have been activated.
        let named_table = state_table.get_mut(key).unwrap();
        for _ in 0..*undo_count {
          named_table.pop_front();
        }
      }
    }
    for (key, standing) in popped_frame.standings {
      state.set_standing(key, standing);
    }
  }
  Ok(())
}

/// Determine depth of group nesting.
///
/// nesting created by {,},\bgroup,\egroup,\begingroup,\endgroup
/// by counting all frames which are not Daemon frames (and thus don't possess _FRAME_LOCK_).
/// This may give incorrect results for some special environments (e.g. minipage)
pub fn get_frame_depth() -> usize {
  // (the locked frames are the bottom ones: a loop that pops thousands of frames asks at each)
  let undo = &state!().undo;
  undo.len() - undo.iter().rev().take_while(|frame| frame.locked).count()
}

/// `true` when the CURRENT (front) stack frame is the locked bottom frame —
/// i.e. there is no openable group/mode frame to pop. Popping it would FATAL.
pub fn current_frame_locked() -> bool { state!().undo.front().map(|f| f.locked).unwrap_or(true) }
/// The characters a semiverbatim reading makes other when active: the shorthands. An active byte of an input encoding
/// (0x80 up) keeps its meaning. Read as catcodes here, as tokens in [`Token::neutralize`].
pub const SEMIVERBATIM_ACTIVES: std::ops::RangeInclusive<char> = '!'..='~';
/// begins a semiverbatim frame, neutralizing the usual + requested characters and babel shorthands.
pub fn begin_semiverbatim(extraspecials: Option<&[char]>) {
  begin_semiverbatim_mode(extraspecials, false);
}

/// Like [`begin_semiverbatim`], but keeps active characters (`SEMIVERBATIM_ACTIVES`) live so
/// babel shorthands in typeset semiverbatim arguments (`Semiverbatim:typeset`) keep their meaning
/// at tokenization time while `SPECIALS` and `extraspecials` are still neutralized.
pub fn begin_semiverbatim_typeset(extraspecials: Option<&[char]>) {
  begin_semiverbatim_mode(extraspecials, true);
}

fn begin_semiverbatim_mode(extraspecials: Option<&[char]>, keep_actives: bool) {
  // Is this a good/safe enough shorthand, or should we really be doing beginMode?
  push_frame();
  assign_value("MODE", "restricted_horizontal", None);
  assign_value("IN_MATH", false, None);
  let mut all_specials: Vec<char> = Vec::new();
  if let Some(extra) = extraspecials {
    for special in extra {
      all_specials.push(*special);
    }
  }
  {
    if let Some(Stored::Chars(specials_store)) = state!().lookup_value("SPECIALS") {
      for special_char in &**specials_store {
        all_specials.push(*special_char);
      }
    }
  }

  for special_char in all_specials {
    assign_catcode(special_char, Catcode::OTHER, Some(Scope::Local));
  }
  // `\dospecials` carries every ACTIVE shorthand a language registered
  // (babel.def `\bbl@add@special`), so `\url`'s `\@makeother` loop inertizes
  // babel-czech's `-`, babel-german's `"` … A live active `-` in a hyperref
  // url reached the `href` attribute's expansion, where czech.ldf:243-322's
  // `\futurelet` word scanner cannot assign and spun to PushbackLimit
  // (csbulletin `\nolinkurl{a-b}`; pdflatex/Perl clean). Guard:
  // `perfect_kernel_batch54::semiverbatim_inertizes_babel_shorthands`.
  if !keep_actives {
    for ch in SEMIVERBATIM_ACTIVES {
      if lookup_catcode(ch) == Some(Catcode::ACTIVE) {
        assign_catcode(ch, Catcode::OTHER, Some(Scope::Local));
      }
    }
  }
  assign_mathcode('\'', 0x8000u16, Some(Scope::Local));
  // try to stay as ASCII as possible
  if let Some(ref current_font) = lookup_font() {
    let local_font = current_font.merge(fontmap!(encoding => "ASCII"));
    assign_font(Rc::new(local_font), Some(Scope::Local));
  }
}
/// end by just calling `pop_frame`
pub fn end_semiverbatim() -> Result<()> { pop_frame() }

//   #======================================================================

// PARTIAL port of Perl `LaTeXML::Core::State::push/popDaemonFrame`
// (used by the Perl `latexmls` daemon to reset bindings between runs while
// keeping the loaded Pool). `pop_daemon_frame` is faithful (pop unlocked
// frames, unlock + pop the daemon frame, Fatal on the last frame).
// `push_daemon_frame` is NOT yet: Perl (State.pm L607-627) additionally
// `daemon_copy`s every mutable HASH/ARRAY value binding into the new frame —
// so IN-PLACE mutations under the daemon frame (Rust: `with_value_mut` on
// `VecDequeStored`/`HashTagData`/... values, and a font's parameter array,
// `Stored::FontDimens`, written through its own `Rc<RefCell>` without any
// state borrow) can't corrupt the pre-frame
// state — and records `_PRELOADED_POOL_`. Without that copy, a daemon reset
// only undoes frame-tracked ASSIGNMENTS, not in-place mutations. The Rust
// persistent server (`latexml_oxide --server`) instead isolates each
// conversion in a `fork()`ed child, so these are not currently wired into a
// caller — kept (with the round-trip test in `tests/00_unit_state.rs`) as the
// seed of an in-process reset primitive for a future thread-reusing daemon
// mode, which MUST add the deep-copy semantics before relying on it. See
// `lsp_server` for the chosen fork-isolation design.
pub fn push_daemon_frame() {
  let daemon_frame = UndoFrame {
    locked: true,
    ..UndoFrame::default()
  };
  state_mut!().undo.push_front(daemon_frame);
}

pub fn pop_daemon_frame() -> Result<()> {
  let mut state = state_mut!();
  // `is_some_and(!locked)` rather than `unwrap()`: an (impossible-in-practice)
  // empty undo stack must fall through to the Fatal below, not panic.
  while state.undo.front().is_some_and(|f| !f.locked) {
    drop(state);
    pop_frame()?;
    state = state_mut!();
  }
  if state.undo.len() > 1 {
    state.undo.front_mut().unwrap().locked = false;
    drop(state);
    pop_frame()?;
  } else {
    fatal!(
      TargetUnexpected,
      Endgroup,
      "Daemon Attempt to pop last stack frame"
    );
  }
  Ok(())
}

// ======================================================================
/// Set one of the definition prefixes global, etc (only global matters!)
pub fn set_prefix(prefix: &str) { state_mut!().prefixes.insert(arena::pin(prefix), true); }
/// gets the current value of a named prefix
pub fn get_prefix(prefix: &str) -> bool { state!().get_prefix(prefix) }
/// `get_prefix` with a pre-pinned SymStr key (see `crate::pin!`) — for the
/// per-`\def` prefix probes in `Expandable::new` and friends.
pub fn get_prefix_sym(prefix: SymStr) -> bool { state!().get_prefix_sym(prefix) }

/// clears the global prefixes
pub fn clear_prefixes() { state_mut!().prefixes = HashMap::default(); }
/// Whether one of TeX's own prefixes (`\global`, `\long`, `\outer`,
/// `\protected`) is waiting for its command. LaTeXML's internal prefixes (the
/// algorithm2e binding's `didpar`) are not TeX's and keep Perl's clearing.
pub fn has_tex_prefixes() -> bool {
  // Probed for every digested primitive: pre-pinned keys, no per-call interning.
  let state = state!();
  !state.prefixes.is_empty()
    && [
      pin!("global"),
      pin!("long"),
      pin!("outer"),
      pin!("protected"),
    ]
    .into_iter()
    .any(|p| state.get_prefix_sym(p))
}

// #======================================================================
/// Named scope bracketing a subfile LaTeXML included itself — a `standalone`
/// child's preamble, an `\import`ed file. Real LaTeX has no group at either spot
/// (standalone *gobbles* the child preamble; import restores its paths by plain
/// `\def` after the `\input`), so a package loaded inside one is an artifact of
/// LaTeXML executing what the real packages skip. Bindings that open such a
/// bracket activate this scope; `require_package` reads it to decide whether a
/// load must outlive the bracket. See OXIDIZED_DESIGN #65.
///
/// The name carries the frame depth of the bracket that opened it — Perl's own
/// `section:4` / `label:foo` convention (State.pm L965-975) — because activity
/// alone is not enough: `StashActive` is `Scope::Local` at the bracket's frame,
/// so a plain "is the region active?" test is ALSO true at every deeper frame,
/// and an author's `{\usepackage{…}}` written *inside* a subfile preamble would
/// be hoisted as well. That is a downgrade: pdflatex and Perl both leave such a
/// package lost. Matching the depth confines the region to the bracket's own
/// level.
pub fn subfile_scope_at_depth(depth: usize) -> SymStr { arena::pin(format!("subfile:{depth}")) }

/// The subfile scope for the CURRENT frame depth — what a bracket activates on
/// opening, and what `require_package` tests before hoisting.
pub fn subfile_scope_here() -> SymStr { subfile_scope_at_depth(get_frame_depth()) }

/// Is the named scope currently active? See `scope_active_in` for why this is a
/// front-value test and not a presence test, and `subfile_scope_at_depth` for the region
/// marker it supports.
pub fn is_scope_active(scope: SymStr) -> bool { scope_active_in(&state!(), scope) }

/// Perl's scope-activity test, shared by the three call sites that need it
/// (`is_scope_active`, `activate_scope`, `deactivate_scope`; `get_active_scopes`
/// deliberately still enumerates KEYS, faithful to Perl State.pm L722-725, which
/// has the same latent quirk — it has no callers):
/// the truthiness of the FRONT `stash_active` value — `$$self{stash_active}
/// {$scope}[0]` in `activateScope` (State.pm L682) and `deactivateScope`
/// (L700).
///
/// Presence is NOT the test, and cannot be: deactivation OVERWRITES the front
/// value with a falsy one rather than removing the key — an ordinary global
/// assignment (`assign_internal(… 'stash_active', $scope, 0, 'global')`,
/// State.pm L701; ours passes `Stored::Bool(false)`). A global assign replaces
/// rather than layers: it drops the per-frame counts down to the locked frame,
/// pops exactly that many values, and leaves ONE. So the front value is the
/// whole state. (A delete is not available anyway — `stash_active` rides the
/// generic table + undo machinery, whose per-frame pop counts a removed key
/// would desynchronise.) Pinned by
/// `reentrancy_tests::scope_activity_tracks_value_not_presence`.
///
/// Reach: the production consumers — `counter/dialect.rs` (a reference number's
/// `<ctr>:<refnum>` scope, deactivated then re-activated as the counter moves,
/// mirroring Perl `Package.pm` L774-779) and `latex_constructs.rs`'s `label:`
/// scopes — activate names that nothing currently STASHES into, so an activation
/// installs no bindings and the re-activation fix is correct but latent. It
/// becomes observable the moment a binding defines with `scope => "<ctr>:<n>"`.
/// That is why the guards are unit-level: there is no output difference to
/// assert end-to-end yet. (The one `Scope::Named` stash writer, `declare.rs`'s
/// declaration scope — `id:<unit id>` or `label:<label>` — is consumed by `rewrite.rs`
/// by prefix, not by activation.)
///
/// The local/global asymmetry is deliberate (Perl's own note above
/// `deactivateScope`): activation is `local`, so it expires with its group
/// without a teardown call — which is what makes a named scope usable as a
/// region marker (see `subfile_scope_at_depth`) — while deactivation is `global` so it
/// survives group exit. A local deactivation would be undone by the very group
/// that contained it.
fn scope_active_in(state: &State, scope: SymStr) -> bool {
  state
    .stash_active
    .get(&scope)
    .and_then(|entry| entry.front())
    .is_some_and(|v| !matches!(v, Stored::Bool(false)))
}

/// Activates all stashed definitions for the named scope. No-op if the scope is already active.
pub fn activate_scope(scope: SymStr) {
  let mut state = state_mut!();
  // Perl L682 `if (!$$self{stash_active}{$scope}[0])` — do not re-activate if
  // already active, but a scope that was DEACTIVATED must be activatable again.
  if scope_active_in(&state, scope) {
    return;
  }

  state.assign_internal(
    TableName::StashActive,
    scope,
    Stored::Bool(true),
    Some(Scope::Local),
  );
  // Also, we need to take ownership of the stashed data, so that we can assign it.
  // TODO: Potential to optimize?
  // Also x2, we are using a shared "Stored" interface for all data that passes through
  // assign_internal, but that causes both uncertainty and overhead in the Stash table
  // specifically. TODO x2: Maybe a more ambitious refactor will separate out the Stash logic
  // and use "StashTable" directly instead of Stored::Stash(StashTable) ?

  let mut actions = Vec::new();

  if let Some(Some(Stored::Stash(defns))) = state.stash.get(&scope).map(|x| x.iter().next()) {
    for (table_name, key, value) in defns {
      // copy the values out from the stashed defns, so that Rust
      // is calm we are borrowing safely.

      actions.push((*table_name, key.to_owned(), value.clone()));
    }
  }
  // Here we ALWAYS push the stashed values into the table
  // since they may be popped off by deactivateScope
  for (table_name, key, value) in actions {
    state.journal_touch(table_name, key);
    let frame = &mut state.undo[0];
    let frame_table = frame.table_mut(table_name);
    let entry = frame_table.entry(key).or_insert(0);
    *entry += 1; // Note that this many values must be undone
    let key_table = state.table_mut(table_name).entry(key).or_default();
    key_table.push_front(value); // And push new binding.
  }
}

// Probably, in most cases, the assignments made by activateScope
// will be undone by egroup or popping frames.
// But they can also be undone explicitly

/// Removes any definitions that were associated with the named `scope`.
/// Normally not needed, since a scopes definitions are locally bound anyway.
pub fn deactivate_scope(scope: SymStr) {
  let mut state = state_mut!();
  // Perl L700 `if ($$self{stash_active}{$scope}[0])` — only an ACTIVE scope is
  // deactivated; a second deactivation must not re-run the pop below.
  if !scope_active_in(&state, scope) {
    return;
  }

  state.assign_internal(
    TableName::StashActive,
    scope,
    Stored::Bool(false),
    Some(Scope::Global),
  );

  let mut collected = Vec::new();
  if let Some(Some(Stored::Stash(defns))) = state.stash.get(&scope).map(|x| x.iter().next()) {
    for (table_name, key, value) in defns {
      collected.push((table_name.to_owned(), key.to_owned(), value.to_owned()));
    }
  }

  for (table_name, key, value) in collected {
    state.journal_touch(table_name, key);
    let front_is_value = if let Some(table_entry_peek) = state.table(table_name).get(&key) {
      if let Some(table_front) = table_entry_peek.front() {
        *table_front == value
      } else {
        false
      }
    } else {
      false
    };
    let table_entry = state.table_mut(table_name).entry(key).or_default();
    if front_is_value {
      // Here we're popping off the values pushed by activateScope
      // to (possibly) reveal a local assignment in the same frame, preceding activateScope.
      (*table_entry).pop_front();

      if let Some(frame) = state.undo.front_mut() {
        let frame_table = frame.table_mut(table_name);
        let frame_count = frame_table.entry(key).or_default();
        *frame_count -= 1;
      }
    } else {
      let message = arena::with(key, |key_str| {
        s!(
          "Unassigning wrong value for {} from table {} in deactivateScopevalue is {:?} but stack \
          is {:?}",
          key_str,
          table_name,
          value,
          table_entry
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>()
            .join(", ")
        )
      });
      arena::with(key, |key_str| Warn!("internal", key_str, message));
    }
  }
}
/// return all known named scopes
pub fn get_known_scopes() -> Vec<SymStr> { state!().stash.keys().copied().collect::<Vec<_>>() }
/// return the currently activated named scopes
pub fn get_active_scopes() -> Vec<SymStr> {
  state!().stash_active.keys().copied().collect::<Vec<_>>()
}

/// A length was read whose TeX value the engine does not know: em or ex of a font whose metrics it has not
/// (`binding::content::text_metrics_known`), or a register [`note_inexact_register`] marked.
pub fn note_inexact_length_read() { state_mut!().length_reads.inexact += 1; }

/// The count of [`note_inexact_length_read`]: what was read since an earlier count is TeX's where it has not moved.
pub fn inexact_length_reads() -> u64 { state!().length_reads.inexact }

/// The lengths read so far that are not TeX's, by kind: those the engine does not know ([`note_inexact_length_read`]),
/// and those of the flow's own page where TeX has another ([`note_flow_register`]), which a drawing's share may read:
/// `page` is TeX's text width where the last of them stood.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LengthReads {
  pub inexact: u64,
  pub flow:    u64,
  pub page:    i64,
}

/// The page of a flow length that is not known: no page's text width.
pub const UNKNOWN_PAGE: i64 = i64::MIN;

/// The kinds of [`LengthReads`] a register is of at a value.
#[derive(Clone, Copy, Debug, Default)]
pub struct LengthMarks {
  inexact: bool,
  flow:    Option<i64>,
}

pub fn length_reads() -> LengthReads { state!().length_reads }

/// The length register `cs` was assigned `value`, read since the count `reads`: remembered where the read was not TeX's.
pub fn note_length_assigned(cs: SymStr, value: i64, reads: LengthReads) {
  let now = length_reads();
  if now.inexact != reads.inexact {
    note_inexact_register(cs, value);
  }
  if now.flow != reads.flow {
    note_flow_register(cs, value, Some(now.page));
    state_mut!().assigned_from_flow = Some((cs, value, now.page));
  } else if let Some(marks) = state_mut!().marked_registers.get_mut(&(cs, value))
    && marks.flow.is_some()
  {
    // (the marks do not end with a group, the assignment does: neither TeX's nor a known page's)
    marks.flow = Some(UNKNOWN_PAGE);
  }
}

/// The page of the flow's length that the assignment of `value` to `cs` in progress read, if any.
pub fn assigned_from_flow(cs: SymStr, value: i64) -> Option<i64> {
  let (by, sum, page) = state_mut!().assigned_from_flow.take()?;
  ((by, sum) == (cs, value)).then_some(page)
}

/// The page [`note_flow_register`] marked `cs` at `value` with.
pub fn flow_register_page(cs: SymStr, value: i64) -> Option<i64> {
  state!().marked_registers.get(&(cs, value))?.flow
}

/// The length register `cs` at `value` is not TeX's length (0 is, whatever its unit).
pub fn note_inexact_register(cs: SymStr, value: i64) {
  if value != 0 {
    let mut state = state_mut!();
    state
      .marked_registers
      .entry((cs, value))
      .or_default()
      .inexact = true;
  }
}

/// The length register `cs` at `value` is the flow's own, or was computed from it, where TeX has another: on the page
/// of that text width ([`UNKNOWN_PAGE`]). `None`: it is TeX's.
pub fn note_flow_register(cs: SymStr, value: i64, page: Option<i64>) {
  let mut state = state_mut!();
  if page.is_some() {
    state.marked_registers.entry((cs, value)).or_default().flow = page;
  } else if let Some(marks) = state.marked_registers.get_mut(&(cs, value)) {
    marks.flow = None;
  }
}

/// The length register `cs` is TeX's at `value` after all.
pub fn note_exact_register(cs: SymStr, value: i64) {
  state_mut!().marked_registers.remove(&(cs, value));
}

/// A box was used that was set by a length of the flow's own page.
pub fn note_flow_box_read() {
  let reads = &mut state_mut!().length_reads;
  reads.flow += 1;
  reads.page = UNKNOWN_PAGE;
}

/// The register `cs` was read at `value`.
pub fn note_register_read(cs: SymStr, value: impl FnOnce() -> Option<i64>) {
  if state!().marked_registers.is_empty() {
    return;
  }
  let Some(marks) = value().and_then(|value| state!().marked_registers.get(&(cs, value)).copied())
  else {
    return;
  };
  let reads = &mut state_mut!().length_reads;
  reads.inexact += u64::from(marks.inexact);
  if let Some(page) = marks.flow {
    reads.flow += 1;
    reads.page = page;
  }
}

/// A font-relative unit is read (`em`, `ex`).
fn note_font_unit_read() {
  if !crate::binding::content::text_metrics_known() {
    note_inexact_length_read();
  }
}

//======================================================================
// Units.
// Put here since it could concievably evolve to depend on the current font.
/// convert a unit name into a `f64` scaling factor over `sp`
pub fn convert_unit(unit_arg: &str) -> f64 {
  let unit = unit_arg.to_lowercase();
  // Font-relative units fall back to 10pt metrics when no current font is
  // set (e.g. pre-bootstrap unit conversion). Perl gets this via the
  // built-in default font; matching with a static fallback is cheaper
  // than forcing every caller to ensure a font frame exists.
  if matches!(unit.as_str(), "em" | "ex") {
    note_font_unit_read();
  }
  let font_metric =
    |getter: fn(&Font) -> i64| -> f64 { lookup_font().map(|f| getter(&f) as f64).unwrap_or(0.0) };
  match unit.as_str() {
    "em" | "zw" | "zh" => font_metric(|f| f.get_em_width()),
    "ex" => font_metric(|f| f.get_ex_height()),
    "mu" => font_metric(|f| f.get_mu_width()),
    u => match UNITS.get(u) {
      Some(sp) => *sp,
      None => {
        let message = s!("Illegal unit of measure {:?}, assuming pt.", u);
        Warn!("expected", "<unit>", message);
        *UNITS.get("pt").unwrap()
      },
    },
  }
}

/// Convert a unit name into the exact TeX `(num, den)` fraction such that a
/// dimension of `value` units is `floor(round(value·65536)·num/den)` scaled
/// points (see `numeric_ops::fixpoint_unit`).
///
/// Physical units use TeX's `set_conversion(num)(denom)` fractions verbatim
/// (tex.web §458, lines 9020-9032): `in=7227/100, pc=12/1, cm=7227/254,
/// mm=7227/2540, bp=7227/7200, dd=1238/1157, cc=14856/1157`, plus `pt=1/1` and
/// `sp=1/65536`. `px` follows LaTeXML in aliasing `bp`. Font-relative units
/// (`em`/`ex`/`mu`) return `(metric_sp, 65536)`, matching tex.web §8983's
/// `nx_plus_y(_, v, xn_over_d(v, f, 65536))` for internal units. This is the
/// exact-integer counterpart of [`convert_unit`]; each physical entry satisfies
/// `convert_unit(u) == 65536·num/den`.
pub fn convert_unit_ratio(unit_arg: &str) -> (i64, i64) {
  let unit = unit_arg.to_lowercase();
  if matches!(unit.as_str(), "em" | "ex") {
    note_font_unit_read();
  }
  let font_metric =
    |getter: fn(&Font) -> i64| -> i64 { lookup_font().map(|f| getter(&f)).unwrap_or(0) };
  // UNITY == 65536 sp per pt; font-relative and `sp` units convert via the
  // `floor(fix·v/UNITY)` path (tex.web §8983 nx_plus_y/xn_over_d).
  match unit.as_str() {
    "em" | "zw" | "zh" => (font_metric(|f| f.get_em_width()), UNITY),
    "ex" => (font_metric(|f| f.get_ex_height()), UNITY),
    "mu" => (font_metric(|f| f.get_mu_width()), UNITY),
    "pt" => (1, 1),
    "pc" => (12, 1),
    "in" => (7227, 100),
    "bp" | "px" => (7227, 7200),
    "cm" => (7227, 254),
    "mm" => (7227, 2540),
    "dd" => (1238, 1157),
    "cc" => (14856, 1157),
    "sp" => (1, UNITY),
    u => {
      let message = s!("Illegal unit of measure {:?}, assuming pt.", u);
      Warn!("expected", "<unit>", message);
      (1, 1)
    },
  }
}

// ======================================================================

// sub getStatus {
//   my ($self, $type) = @_;
//   return $$self{status}{$type}; }

// sub getStatusMessage {
//   my ($self) = @_;
//   my $status = $$self{status};
//   my @report = ();
// push(@report, colorizeString("$$status{warning} warning" . ($$status{warning} > 1 ? 's' :
// ''), 'warning'))     if $$status{warning};
// push(@report, colorizeString("$$status{error} error" . ($$status{error} > 1 ? 's' : ''),
// 'error'))     if $$status{error};
//   push(@report, "$$status{fatal} fatal error" . ($$status{fatal} > 1 ? 's' : ''))

//     if $$status{fatal};
//   my @undef = ($$status{undefined} ? keys %{ $$status{undefined} } : ());
//   push(@report, colorizeString(scalar(@undef) . " undefined macro" . (@undef > 1 ? 's' : '')
//         . "[" . join(', ', @undef) . "]", 'details'))
//     if @undef;
//   my @miss = ($$status{missing} ? keys %{ $$status{missing} } : ());
//   push(@report, colorizeString(scalar(@miss) . " missing file" . (@miss > 1 ? 's' : '')
//         . "[" . join(', ', @miss) . "]", 'details'))
//     if @miss;
//   return join('; ', @report) || colorizeString('No obvious problems', 'success'); }

// sub getStatusCode {
//   my ($self) = @_;
//   my $status = $$self{status};
//   my $code;
//   if ($$status{fatal} && $$status{fatal} > 0) {
//     $code = 3; }
//   elsif ($$status{error} && $$status{error} > 0) {
//     $code = 2; }
//   elsif ($$status{warning} && $$status{warning} > 0) {
//     $code = 1; }
//   else {
//     $code = 0; }
//   return $code; }
// #======================================================================

// TODO: Continue here -- need to diagnose why the indirect model is not returning
// an intermediate "ltx:p" when asking for "#PCDATA" inside "ltx:_CaptureBlock_",
// instead getting an intermediate "ltx:para".

/// The indirect model includes all elements allowed as direct children,
/// and all descendents of a node that can be inserted after autoOpen'ing intermediate elements.
///
/// This model therefor includes information from the Schema, as well as
/// `auto_open` information that may be introduced in binding files.
// [Thus it should NOT be modifying the Model object, which may cover several documents in Daemon]
// `imodel[tag][child] => inter` means if in `tag`, to open `child`, we must first open `inter`
pub fn compute_indirect_model() -> IndirectModel {
  let mut imodel: IndirectModel = SymHashMap::default();
  // Determine any indirect paths to each descendent via an `autoOpen-able' tag.
  // Perl Document.pm L196-199 maps the `autoOpen` property to a fractional
  // OPENABILITY. Most tags get 1.0; `ltx:picture` gets 0.5 (latex_constructs.pool.ltxml:4943) so it
  // loses path-priority against full auto-openers (para, p, text, item, …).
  // We scale to u32 (100 = full, 50 = half, `AutoOpen`) to keep integer
  // arithmetic; the `desirability * openability / 100` recursion mirrors
  // Perl's float math. An openability of 0 is no auto-opener (Perl's falsy
  // `$::OPENABILITY{$kid}`, L216).
  let mut openability: SymHashMap<u32> = SymHashMap::default();
  // Collect all known tags: from the schema model AND from state tag_properties
  let mut all_tags: HashSet<SymStr> = model::get_tags().into_iter().collect();
  for tag in state!().tag_properties.keys() {
    all_tags.insert(*tag);
  }
  for tag in &all_tags {
    if let Some(x) = state!().tag_properties.get(tag)
      && let Some(AutoOpen(priority)) = x.auto_open
      && priority > 0
    {
      openability.insert_sym(*tag, priority);
    }
  }

  for tag in &all_tags {
    let tag = *tag;
    let mut desc: SymHashMap<SymHashMap<usize>> = SymHashMap::default();
    compute_indirect_model_aux(tag, None, 100, &mut openability, &mut desc);
    let desc_keys: Vec<SymStr> = desc.keys().copied().collect();
    for kid in desc_keys {
      // Find best path to `kid`.
      let mut best = 0;
      let mut desc_kid_keys: Vec<SymStr> =
        desc.entry_sym(kid).or_default().keys().copied().collect();
      // TODO: why sort?
      // Update: it appears that "ltx:p" and "ltx:para" in ltx:_CaptureBlock_ is one reason!!!
      desc_kid_keys.sort_by(|a, b| arena::with2(*a, *b, |astr, bstr| astr.cmp(bstr)));
      for start in desc_kid_keys {
        if tag != kid && tag != start {
          let start_entry = {
            let kid_entry = desc.entry_sym(kid).or_default();
            *kid_entry.entry_sym(start).or_insert(0)
          };
          if start_entry > best {
            imodel.entry_sym(tag).or_default().insert_sym(kid, start);
            {
              best = start_entry;
            }
          }
        }
      }
    }
  }
  // PATCHUP
  if model::is_permissive() {
    // !!! Alarm!!!
    imodel
      .entry("#Document")
      .or_default()
      .insert("#PCDATA", arena::pin_static("ltx:p"));
  }

  imodel
}

// Package helpers used in core need to be localized here -- as state methods
/// `Let` macro setter
/// Run `body` with `cs` temporarily `\let` to `target` (local scope), then
/// restore `cs`'s prior meaning — the `{\let\cs\target …}` idiom of latex.ltx
/// (`\protected@edef`'s `\let\protect\@unexpandable@protect`, :1442) without
/// a save-stack group, for a reader that must not open one. The prior
/// meaning is restored whether or not `body` fails. A `cs` with no meaning
/// is restored to none.
pub fn with_let<R>(cs: &Token, target: &Token, body: impl FnOnce() -> Result<R>) -> Result<R> {
  let saved = lookup_meaning(cs);
  let_i(cs, target, None);
  let result = body();
  match saved {
    Some(meaning) => assign_meaning(cs, meaning, None),
    None => assign_meaning(cs, Stored::None, None),
  }
  result
}

/// A binding's `\let` (`Let!`): [`let_i`], unless a provide-only load declines it ([`provide_only_declines`]).
/// TeX's own `\let` and `\futurelet` are `let_i`.
pub fn let_definition(token1: &Token, token2: &Token, scope: Option<Scope>) {
  if !provide_only_declines(token1) {
    let_i(token1, token2, scope);
  }
}

pub fn let_i(token1: &Token, token2: &Token, scope: Option<Scope>) {
  {
    use crate::definition::origin::{DefinitionOrigin, current_origin, stand_in_loading};
    // (only while a stand-in binding loads, whose `\let`s a copy may meet: not every `\newif` flag of the pool)
    if stand_in_loading()
      && matches!(
        current_origin(),
        DefinitionOrigin::Unknown | DefinitionOrigin::Pool | DefinitionOrigin::Binding
      )
      && matches!(token1.get_catcode(), Catcode::CS | Catcode::ACTIVE)
    {
      let key = meaning_key(token1);
      state_mut!().binding_lets.insert(key);
    }
  }
  let meaning =// if token2.get_dont_expand().is_some() {
  //   Stored::Token(token2.clone())
  // } else {
    lookup_meaning(token2)
      .unwrap_or(Stored::None);
  // };
  let to_relax = || x_equals(token2, &crate::T_CS!("\\relax"));
  if copy_provides_keeps_saved_meaning(token1, token2, &meaning) {
    let _ = after_assignment(); // (`let_i` returns no Result; a Fatal is logged where `Fatal!` raises it)
    return;
  }
  // A lock against the class and package files (`"{cs}:locked@files"`, [`name_carries_lock`]) holds for their `\let`
  // as for their `\def` ([`install_definition`]): arabtex's asect.sty:297 `\let\endabstract\endquotation`, which its
  // own raw `\end` (alatex.sty:105-109) then calls, closed the kernel abstract's body as a quotation (2401.14559). A
  // plain `:locked` is left to a `\let` to a non-robust meaning, as Perl's `Let` checks none (Package.pm:383-390); a
  // `\let` to a robust command takes the body copy below, whose wrapper the lock refuses (OXIDIZED_DESIGN #568). So
  // are the engine's own meaning writes ([`assign_meaning`]: `\csname`'s `\relax`, restores). A `\let` to an undefined token only clears
  // the name, and is kept: the "undefine, then define anew" idiom (projlib-author.sty:243-246 `\cs_undefine:N
  // \endabstract` before `\newenvsc{abstract}`, whose scontents `\NewDocumentEnvironment` "already defined" check
  // would fail; the homework and jwjournal manuals). The binding is kept aside (`"{cs}:locked@cleared"`) and back in
  // place when the file's new meaning is refused ([`restore_cleared_binding`]), whether the name is still undefined or
  // `\csname` has made it `\relax` on the way. Read at the origins `install_definition` reads the lock at (every one
  // but the document's, [`name_carries_lock`]). OXIDIZED_DESIGN #569; guards `perfect_kernel_batch66b::file_let_*`,
  // `…::refused_*_restores_the_binding`.
  // A lock that holds only against copies of the binding's interface ([`files_lock_holds`]) judges the `\let` by the
  // meaning it copies: one taking an optional argument with a default first is refused as above; any other goes
  // through, the binding kept aside as for a clearing `\let`, so that a copy defined next and refused puts it back
  // (a package's `\let\proof\relax` … `\newenvironment{proof}[1][\proofname]`; guard
  // `perfect_kernel_batch67s::package_redefined_proof_keeps_the_binding`). Not GT.cls (2503.05183): its `\let\proof
  // \relax` (:1469-1470) is the class's, but its copy is defined inside `\AtBeginDocument` (:1488-1494), at the
  // document's origin, and honoured (OXIDIZED_DESIGN_DIVERGENCES #596).
  if crate::definition::origin::current_origin()
    != crate::definition::origin::DefinitionOrigin::Document
    && !state_is_unlocked()
    && matches!(token1.get_catcode(), Catcode::CS | Catcode::ACTIVE)
    && token1.with_cs_name(|cs| arena::get(s!("{cs}:locked@files")).is_some_and(lookup_bool_sym))
    && !token1.with_cs_name(names_document_command)
  {
    let cs = token1.with_cs_name(|cs| cs.to_string());
    let holds = files_lock_holds(&cs, || copies_locked_interface(&cs, &meaning));
    if holds && !matches!(meaning, Stored::None) {
      restore_cleared_binding(token1);
      let _ = after_assignment();
      return;
    }
    let protected = copies_lock(&cs);
    let clearing = matches!(meaning, Stored::None) || to_relax();
    if clearing {
      if !is_cleared_meaning(token1)
        && protected
          .as_ref()
          .is_none_or(|protected| copies_lock_in_force(&cs, protected))
        && let Some(binding) = lookup_meaning(token1)
      {
        let cleared_key = token1.with_cs_name(|cs| s!("{cs}:locked@cleared"));
        assign_value(&cleared_key, binding, Some(Scope::Global));
      }
    } else {
      drop_copies_lock_aside(&cs);
    }
  } else if !state_is_unlocked()
    && matches!(token1.get_catcode(), Catcode::CS | Catcode::ACTIVE)
    && token1
      .with_cs_name(|cs| arena::get_suffixed(cs, ":locked"))
      .is_some_and(lookup_bool_sym)
    && (matches!(meaning, Stored::None) || to_relax())
    && !is_cleared_meaning(token1)
    && let Some(binding) = lookup_meaning(token1)
  {
    // A plain `:locked` binding a file's `\let` clears is kept aside too, the `\let` itself going through as in Perl,
    // and back in place when the file's own new meaning is refused ([`restore_cleared_binding`]): eulerpx.sty:130-132
    // `\let\mathscr=\undefined` then `\DeclareMathAlphabet\mathscr{U}{zeus}{m}{n}`, which the lock on the kernel's
    // `\mathscr` (sect07.rs) refuses, left `\mathscr` undefined, an Error at every use (2311.14793, 2501.10505,
    // 2510.26876; KNOWN_PERL_ERRORS #863). OXIDIZED_DESIGN #569. The document's own `\let` too, at every origin: the
    // plain lock refuses the document's redefinition as it refuses a file's (`\let\mathcal\undefined
    // \DeclareMathAlphabet{\mathcal}{OMS}{cmsy}{m}{n}` left `\mathcal` undefined; `\let\mathscr\relax` before
    // `\DeclareMathAlphabet{\mathscr}{U}{rsfs}{m}{n}` lost its script font), and a stale binding a package's
    // group-local clear set aside is replaced by the current one. A document value-definition after the restore still
    // reaches the binding's call owner (OXIDIZED_DESIGN #500). The `:locked@files` branch above keeps its origin test.
    let cleared_key = token1.with_cs_name(|cs| s!("{cs}:locked@cleared"));
    assign_value(&cleared_key, binding, Some(Scope::Global));
  }
  // Deep-copy the robust-wrapper pair.
  //
  // Our `DefConstructor`/`DefMacro` with `robust => true` stores the
  // public CS (e.g. `\ref`) as an Expandable wrapper that expands to
  // `\protect \<cs><space>`. The actual body lives under a SEPARATE
  // `\<cs><space>` slot. A plain `\let \origref \ref` would copy
  // only the wrapper — leaving the `\ref<space>` body shared between
  // `\origref` and `\ref`. A subsequent `\DeclareRobustCommand \ref
  // {...}` then overwrites `\ref<space>` and `\origref` silently
  // tracks the new body — often causing an infinite loop when the
  // new body references `\origref` itself (a common LaTeX idiom for
  // adding starred-form support: `\let\origref\ref
  // \DeclareRobustCommand\ref{\@ifstar\origref\origref}`).
  //
  // So the body half is `\let` too: `\let \origref<space> \ref<space>`, and
  // the two CSes own independent body slots. This is NOT TeX's `\let`, which
  // copies the wrapper `\protect \ref<space>` itself (and loops on that idiom
  // for a robust `\ref`; latex.ltx's `\ref` is not robust, the binding's is):
  // `\meaning\origref` reads `\protect \origref  ` where TeX reads `\protect
  // \ref  `, and `\ifx` compares the bodies ([`same_robust_body`]).
  // OXIDIZED_DESIGN_DIVERGENCES #315.
  //
  // Witnesses: canvas-3 stage-23 0810.0695 (PlanarMain.tex's
  // `\ifpdf...\else \let\origref\ref \DeclareRobustCommand\ref{
  // \@ifstar\origref\origref}\fi` triggers via the else-branch
  // when `\ifpdf` is false; its `\pdfoutput=1` makes it true since K6).
  //
  // Not when the body calls `\<token1><space>` itself: copied there it would call itself, so `\<token1><space>` is left
  // alone, as TeX's `\let` leaves it, and `\<token1>` takes `\<token2>`'s wrapper. mathfixs' autobold
  // (mathfixs.sty:24-32) builds `\mafx@bfseries` by one-step expansion of the robust `\bfseries` — its body
  // `\protect\bfseries<space>\ifmmode…` — and then `\let\bfseries=\mafx@bfseries` (33 of run 336's papers ran to
  // PushbackLimit, 2205.10090, 2211.07279). A copy over an existing body slot is still a copy (`\DeclareCommandCopy`
  // onto a robust command, `\let\origref\ref` run twice).
  //
  // Not over a locked inner: the body copy writes `\<token1><space>` directly, so for a locked robust binding (the
  // kernel `\cite`, whose inner is locked against the files, OXIDIZED_DESIGN #568) a class's `\let\cite\mycite` would
  // put its body under the binding's own wrapper, whose reinstallation the lock then refuses. Such a `\let` takes
  // TeX's (and Perl's `Let`) plain path below instead. A locked binding whose inner is free (a constructor: the
  // kernel `\LaTeX`) keeps the copy, whose wrapper the lock refuses: bera.sty:12-23's `\let\LaTeX=\fveLaTeX` (a
  // `\DeclareRobustCommand`) would otherwise replace the logo with its typeset boxes (enumitem, colorspace and mathador
  // manuals); its `\let\TeX=\fveTeX` (:10-11, a `\def`) takes the plain path and replaces `\TeX`, as in Perl. Guard
  // `perfect_kernel_batch66b::robust_let_over_a_locked_constructor_keeps_it`.
  //
  // Not over a locked heading either, when the command is LaTeXML's own ([`gives_heading_away`]).
  if let Stored::Expandable(ref defn) = meaning
    && let Some(token2_space) = robust_wrapper_body(defn, token2)
    && !token1.with_str(|s| body_mentions(&token2_space, &s!("{s} ")))
    && !token1.with_str(|s| is_name_locked(&s!("{s} ")))
    && !gives_heading_away(token1, token2)
  {
    let token1_space = crate::T_CS!(token1.with_str(|s| s!("{s} ")));
    // (1) Copy `\<token2><space>` body to `\<token1><space>`
    // so the two CSes have independent body slots.
    let body_meaning = lookup_meaning(&token2_space).unwrap_or(Stored::None);
    let body_csname_sym = token1_space.pin_cs_name();
    state_mut!().assign_internal(TableName::Meaning, body_csname_sym, body_meaning, scope);
    // (2) Install `\<token1>` as a NEW robust wrapper that
    // points to `\<token1><space>` (rather than reusing
    // `\<token2>`'s wrapper, which still hardcodes
    // `\<token2><space>` in its body and would silently
    // re-track any later `\DeclareRobustCommand\<token2>{...}`).
    let new_wrapper_body = expandable::robust_expansion(token1);
    let new_wrapper = Expandable::new(
      *token1,
      None,
      Some(ExpansionBody::Tokens(new_wrapper_body)),
      Some(expandable::ExpandableOptions {
        robust: true,
        ..expandable::ExpandableOptions::default()
      }),
    );
    if let Ok(wrapper) = new_wrapper {
      carry_document_refusal_records(token1, token2, scope);
      let copy = Expandable { cs: defn.cs, ..wrapper.clone() };
      install_definition(wrapper, scope);
      // (the copy keeps its source's name, as every `\let` does: `\let\afont\tt` is read as `\tt`,
      // [`Token::defined_as`]; the body names `\afont␣`)
      if !token1.with_str(is_name_locked) {
        let key = token1.pin_cs_name();
        state_mut!().assign_internal(TableName::Meaning, key, copy.into(), scope);
      }
      let _ = after_assignment();
      return;
    }
  }
  let meaning = restored_setter(token1, meaning, scope).unwrap_or_else(setter_as_copied);
  carry_document_refusal_records(token1, token2, scope);
  let clearing = || matches!(meaning, Stored::None) || to_relax();
  let_takes_binding_from_aside(token1, clearing, scope.as_ref());
  assign_meaning(token1, meaning, scope);
  let _ = after_assignment();
}

/// A document's `\let` before the class stands, as it does with no definition before it (a plain `\let` is never
/// refused): the binding a yield kept aside ([`keep_binding_aside_before_class`]) is not put back at the class
/// (`\def\LaTeX{A}\let\LaTeX\mylogo` prints "MYLOGO", as pdflatex does), and a clearing `\let` keeps it where a clearing
/// `\let` keeps a binding (`"{cs}:locked@cleared"`), for the next definition to find. A `\let` local to a group leaves
/// it: the group's end undoes the `\let`.
fn let_takes_binding_from_aside(token: &Token, clearing: impl Fn() -> bool, scope: Option<&Scope>) {
  if !matches!(token.get_catcode(), Catcode::CS | Catcode::ACTIVE)
    || !lock_waits_for_class()
    || local_to_a_group(scope)
  {
    return;
  }
  let aside_key = token.with_cs_name(|cs| s!("{cs}:lock@aside"));
  let Some(binding) = lookup_value(&aside_key).filter(|b| !matches!(b, Stored::None)) else {
    return;
  };
  assign_value(&aside_key, Stored::None, Some(Scope::Global));
  if clearing() {
    let cleared_key = token.with_cs_name(|cs| s!("{cs}:locked@cleared"));
    assign_value(&cleared_key, binding, Some(Scope::Global));
  }
}

/// A `\let` copy of a frontmatter setter that replays the class's refused definition of itself
/// (`\lx@replay@class@setter{<name>}`, OXIDIZED_DESIGN #482), taken before any was refused (`\<name>:redefined` unset),
/// is the setter as it stood then, as TeX's `\let` (tex.web §1221) freezes it: its body runs inside
/// `\lx@setter@as@copied{<name>}{…}`, which hides a later refusal's records. tocbase.cls:647-677 `\let\orig@author
/// \author` before its `\renewcommand\author`, then `\orig@author{\toc@authors}` (1811.06821, 1811.11810, 1904.05269,
/// 2011.14174, 1905.07135, 2311.03341). OXIDIZED_DESIGN_DIVERGENCES #1078.
fn setter_as_copied(meaning: Stored) -> Stored {
  let Stored::Expandable(ref defn) = meaning else {
    return meaning;
  };
  let Some(ExpansionBody::Tokens(ref body)) = defn.expansion else {
    return meaning;
  };
  let tokens = body.unlist_ref();
  // (the setters' bodies open with their call wrapper or the replay itself; one name test for every other macro)
  let opens_setter = tokens.first().is_some_and(|t| {
    t.with_str(|s| matches!(s, "\\lx@sealed@class@call" | "\\lx@replay@class@setter"))
  });
  let Some((name, close)) = setter_call_name(tokens).filter(|_| opens_setter) else {
    return meaning;
  };
  if lookup_bool(&s!("\\{name}:redefined"))
    || !tokens
      .iter()
      .any(|t| t.with_str(|s| s == "\\lx@replay@class@setter"))
  {
    return meaning;
  }
  let mut wrapped = vec![crate::T_CS!("\\lx@setter@as@copied"), T_BEGIN!()];
  wrapped.extend_from_slice(&tokens[2..close]);
  wrapped.extend([T_END!(), T_BEGIN!()]);
  wrapped.extend_from_slice(tokens);
  wrapped.push(T_END!());
  let mut copy = (**defn).clone();
  copy.expansion = Some(ExpansionBody::Tokens(Tokens::new(wrapped)));
  copy.plan = std::cell::OnceCell::new();
  copy.stored = std::cell::OnceCell::new();
  Stored::Expandable(Rc::new(copy))
}

/// The per-name records of a lock's refusal of `\<name>` (after `:redefined`, [`note_redefined`],
/// `install_definition`): what a replay or a locked binding reads of the class's definition (OXIDIZED_DESIGN #482).
pub const REFUSAL_RECORD_SUFFIXES: [&str; 6] =
  ["", "@class", "@document", "@nargs", "@in", "@default"];

/// `\let\<name>\<copy>` of a frozen copy of `\<name>` itself ([`setter_as_copied`]) restores the setter: in TeX the
/// class's definition is gone, so the copy's body is installed unwrapped and the refusal's records are cleared in the
/// `\let`'s own scope, as TeX's `\let` (a group's restore reverts at `\endgroup`; `\lx@dropped@<name>`,
/// [`REFUSAL_RECORD_SUFFIXES`]); a later refused redefinition records itself again and replays.
/// Review SETCOPY B1 (`\let\author\orig@author` then a second `\renewcommand\author`). OXIDIZED_DESIGN_DIVERGENCES #1078.
fn restored_setter(
  token1: &Token,
  meaning: Stored,
  scope: Option<Scope>,
) -> std::result::Result<Stored, Stored> {
  let Some((name, inner)) = frozen_setter_parts(&meaning) else {
    return Err(meaning);
  };
  if !token1.with_cs_name(|cs| cs.strip_prefix('\\') == Some(name.as_str())) {
    return Err(meaning);
  }
  let Stored::Expandable(ref defn) = meaning else {
    return Err(meaning);
  };
  let mut restored = (**defn).clone();
  restored.expansion = Some(ExpansionBody::Tokens(Tokens::new(inner)));
  restored.plan = std::cell::OnceCell::new();
  restored.stored = std::cell::OnceCell::new();
  let mut state = state_mut!();
  state.assign_internal(
    TableName::Meaning,
    arena::pin(s!("\\lx@dropped@{name}")),
    Stored::None,
    scope,
  );
  for suffix in REFUSAL_RECORD_SUFFIXES {
    state.assign_internal(
      TableName::Value,
      arena::pin(s!("\\{name}:redefined{suffix}")),
      Stored::None,
      scope,
    );
  }
  Ok(Stored::Expandable(Rc::new(restored)))
}

/// The `{<name>}` of a setter call opening a macro body (`\lx@sealed@class@call{author}…`, `\lx@setter@as@copied
/// {author}{…}`), and the index of its closing brace.
fn setter_call_name(tokens: &[Token]) -> Option<(String, usize)> {
  if tokens.get(1) != Some(&T_BEGIN!()) {
    return None;
  }
  let close = tokens.iter().position(|t| *t == T_END!())?;
  Some((
    tokens[2..close]
      .iter()
      .map(|t| t.with_str(str::to_string))
      .collect(),
    close,
  ))
}

/// A frozen setter copy's name and its unwrapped body: `\lx@setter@as@copied{<name>}{<body>}` ([`setter_as_copied`]).
fn frozen_setter_parts(meaning: &Stored) -> Option<(String, Vec<Token>)> {
  let Stored::Expandable(defn) = meaning else {
    return None;
  };
  let Some(ExpansionBody::Tokens(body)) = &defn.expansion else {
    return None;
  };
  let tokens = body.unlist_ref();
  if tokens.first() != Some(&crate::T_CS!("\\lx@setter@as@copied")) {
    return None;
  }
  let (name, close) = setter_call_name(tokens)?;
  Some((name, tokens.get(close + 2..tokens.len() - 1)?.to_vec()))
}

/// Whether one of two macros is the other's copy as a setter stood ([`setter_as_copied`]): `\ifx` reads them as one
/// meaning, as TeX's are.
fn same_copied_setter(def1: &Stored, def2: &Stored) -> bool {
  let (Stored::Expandable(defn1), Stored::Expandable(defn2)) = (def1, def2) else {
    return false;
  };
  let unwrapped =
    |outer: &Expandable, inner: &Expandable| match (&outer.expansion, &inner.expansion) {
      (Some(ExpansionBody::Tokens(outer_body)), Some(ExpansionBody::Tokens(inner_body))) => {
        let outer_body = outer_body.unlist_ref();
        let inner_body = inner_body.unlist_ref();
        outer_body
          .first()
          .is_some_and(|t| t.with_str(|s| s == "\\lx@setter@as@copied"))
          && outer_body.len() > inner_body.len()
          && outer_body[outer_body.len() - inner_body.len() - 1..outer_body.len() - 1]
            == *inner_body
          && outer.paramlist == inner.paramlist
      },
      _ => false,
    };
  unwrapped(defn1, defn2) || unwrapped(defn2, defn1)
}

/// [`carry_refusal_records`] for the document's own `\let`s of `\maketitle`, the records' one reader
/// (`latex_constructs::class_maketitle_in_force`; the kernel's `\global\let\thanks\relax` keeps `\lx@dropped@thanks`). A file's
/// `\let` onto a refused `\maketitle` (a package's restore, review revPRESBXb BL3) leaves its marks unknown: the refused
/// body forgotten, the document's record kept. Not a class's replayed body, which clears its own name as it runs
/// (`\global\let\maketitle\relax`).
fn carry_document_refusal_records(token1: &Token, token2: &Token, scope: Option<Scope>) {
  use crate::definition::origin::{DefinitionOrigin, current_origin};
  let maketitle = |t: &Token| t.with_cs_name(|cs| cs == "\\maketitle");
  if state!().refused_names.is_empty() || !(maketitle(token1) || maketitle(token2)) {
    return;
  }
  match current_origin() {
    DefinitionOrigin::Document => carry_refusal_records(token1, token2, scope),
    DefinitionOrigin::File
      if maketitle(token1)
        && !lookup_bool("lx_depositing_class_maketitle")
        && !lookup_bool("lx_replaying_class_setter")
        && ["@document", "@class"]
          .iter()
          .any(|suffix| lookup_bool(&s!("\\maketitle:redefined{suffix}"))) =>
    {
      let mut state = state_mut!();
      state.assign_internal(
        TableName::Value,
        arena::pin("\\maketitle:redefined@document"),
        Stored::Bool(true),
        scope,
      );
      state.assign_internal(
        TableName::Meaning,
        arena::pin("\\lx@dropped@maketitle"),
        Stored::None,
        scope,
      );
    },
    _ => {},
  }
}
/// `XEquals` check for two token arguments
pub fn x_equals(token1: &Token, token2: &Token) -> bool {
  let def1_opt = lookup_meaning(token1); // # token, definition object or None
  let def2_opt = lookup_meaning(token2); // ditto
  match (def1_opt, def2_opt) {
    (Some(def1), Some(def2)) => {
      def1 == def2
        || same_robust_body(token1, &def1, token2, &def2)
        || same_copied_setter(&def1, &def2)
    },
    (None, None) => true, // true if both undefined
    (..) => false,        // False, if only one has 'meaning'
  }
}

/// Whether the macro `cs`'s token body mentions the control sequence named `name` (a closure body is opaque: no). By
/// name, so no token is interned for a name that may never exist.
pub fn body_mentions(cs: &Token, name: &str) -> bool {
  match lookup_meaning(cs) {
    Some(Stored::Expandable(defn)) => match defn.expansion {
      Some(ExpansionBody::Tokens(ref tks)) => {
        tks.unlist_ref().iter().any(|t| t.with_str(|s| s == name))
      },
      _ => false,
    },
    _ => false,
  }
}

/// The inner control sequence of a robust wrapper: `defn` is `cs`'s meaning,
/// a macro whose expansion is exactly `\protect \<cs><space>`, behind `\x@protect \<cs>` for a control symbol
/// (`\DeclareRobustCommand`, a binding's `robust => true`, or [`let_i`]'s copy
/// of either).
fn robust_wrapper_body(defn: &Expandable, cs: &Token) -> Option<Token> {
  let Some(ExpansionBody::Tokens(ref tks)) = defn.expansion else {
    return None;
  };
  // (a control symbol's has `\x@protect\X` in front: [`expandable::robust_expansion`])
  let body = match tks.unlist_ref().as_slice() {
    [first, named, rest @ ..] if named == cs && first.with_str(|s| s == "\\x@protect") => rest,
    body => body,
  };
  let [protect, inner] = body else {
    return None;
  };
  (Token::try_cs(s!("{cs} ")).as_ref() == Some(inner) && protect.with_str(|s| s == "\\protect"))
    .then_some(*inner)
}

/// [`robust_wrapper_body`] of a wrapper of any name: a `\let` copy's definition carries its source's ([`let_i`]).
fn robust_wrapper_of_any(defn: &Expandable) -> Option<Token> {
  let Some(ExpansionBody::Tokens(ref tks)) = defn.expansion else {
    return None;
  };
  let cs = tks
    .unlist_ref()
    .last()?
    .with_str(|name| name.strip_suffix(' ').and_then(Token::try_cs))?;
  robust_wrapper_body(defn, &cs)
}

/// `\ifx` of two robust wrappers whose inner macros have the same meaning.
/// In TeX `\let\x\bfseries` copies the wrapper `\protect \bfseries␣` itself,
/// so `\ifx\x\bfseries` is true (tex.web §507 compares the token lists);
/// [`let_i`] instead gives `\x` its own wrapper `\protect \x␣` and a copy of
/// the body under `\x␣` (arXiv 0810.0695, OXIDIZED_DESIGN_DIVERGENCES #315), so
/// the wrappers differ by name only and the bodies decide. `\ifx\reset@font
/// \normalfont` relies on it, and in the preamble amsthm.sty:209-212's
/// `\nonslanted` (`\let\@tempa\csname\f@shape shape\endcsname \ifx\@tempa
/// \itshape`; in the body the shape switches are `\protected` macros, a plain
/// meaning comparison). The bodies must be the same definition, not only
/// equal: two robust commands declared apart with the same body compare
/// false, as in TeX. A `\LetLtxMacro` copy (letltxmacro.sty) and a
/// `\NewCommandCopy`/`\DeclareCommandCopy`/`\RenewCommandCopy` copy (each its
/// own wrapper over a `\let` of the body) compare true, where TeX says false:
/// their state is [`let_i`]'s.
fn same_robust_body(token1: &Token, def1: &Stored, token2: &Token, def2: &Stored) -> bool {
  let (Stored::Expandable(defn1), Stored::Expandable(defn2)) = (def1, def2) else {
    return false;
  };
  if defn1.paramlist != defn2.paramlist {
    return false;
  }
  match (
    robust_wrapper_body(defn1, token1),
    robust_wrapper_body(defn2, token2),
  ) {
    (Some(inner1), Some(inner2)) => match (lookup_meaning(&inner1), lookup_meaning(&inner2)) {
      // The body [`let_i`] copies is the source's own `Rc<Expandable>`, so its
      // `cs` still names the inner macro it was defined as (`\bfseries␣`, as
      // the dump keeps it): equal bodies from two separate declarations
      // (`\DeclareRobustCommand\ra{x}`, `\DeclareRobustCommand\rb{x}`) stay
      // unequal, as their wrappers are in TeX.
      (Some(Stored::Expandable(body1)), Some(Stored::Expandable(body2))) => {
        body1 == body2 && body1.cs == body2.cs
      },
      (Some(body1), Some(body2)) => body1 == body2,
      _ => false,
    },
    _ => false,
  }
}

/// simple id generator for a ligature
pub fn generate_ligature_id() -> usize {
  let id = 1 + lookup_int("autogen_ligature_id");
  assign_value("autogen_ligature_id", Stored::Int(id), Scope::Global);
  id as usize
}

/// run the accumulated directives from `\afterassignment` (Package.pm:716); a value that is no token (a binding's
/// `AssignValue("afterAssignment", "Q")`) is an Error and dropped.
pub fn after_assignment() -> Result<()> {
  match remove_value_sym(pin!("afterAssignment")) {
    Some(Stored::Tokens(after)) => gullet::unread(after),
    Some(Stored::Token(after)) => gullet::unread_one(after),
    None | Some(Stored::None) => {},
    Some(other) => {
      Error!(
        "unexpected",
        "afterAssignment",
        format!("the saved \\afterassignment is not a token: {other:?}; dropped")
      );
    },
  }
  Ok(())
}

// Ported from Perl's "local" declarations

pub fn get_tag_property(tag: SymStr) -> TagOptions { state_mut!().ensure_tag_property(tag).clone() }
pub fn ensure_tag_property(tag: SymStr) { state_mut!().ensure_tag_property(tag); }

pub fn with_tag_property<R, FnR>(tag: SymStr, caller: FnR) -> R
where FnR: FnOnce(Option<&TagOptions>) -> R {
  caller(state!().tag_properties.get(&tag))
}
pub fn with_tag_property_mut<R, FnR>(tag: SymStr, caller: FnR) -> R
where FnR: FnOnce(&mut TagOptions) -> R {
  ensure_tag_property(tag);
  caller(state_mut!().tag_properties.get_mut(&tag).unwrap())
}

pub fn has_indirect_model() -> bool { state!().indirect_model.is_some() }
pub fn set_indirect_model(im: IndirectModel) {
  let mut state = state_mut!();
  state.indirect_model = Some(im);
}
pub fn get_nomathparse_flag() -> bool { state!().nomathparse }
pub fn set_nomathparse_flag(val: bool) {
  let mut state = state_mut!();
  state.nomathparse = val;
}

/// Whether source-locator (`--source-map`) tracking + emission is on.
/// Read by the source-provenance machinery (mouth token-start capture,
/// `Document::absorb` `data-sourcepos` stamping) to stay zero-cost when off.
/// See `docs/performance/SOURCE_PROVENANCE.md`.
pub fn source_map_enabled() -> bool { state!().source_map }
pub fn set_source_map_flag(val: bool) {
  let mut state = state_mut!();
  state.source_map = val;
}

/// Find-or-append a source file in the document-level `sources` table,
/// returning its integer `tag` (index). The per-element `data-sourcepos`
/// attribute carries this compact integer rather than a path — the
/// Source-Map-v3 `sources` convention (compact + anonymisable). Only
/// called on the source-map path. See `docs/performance/SOURCE_PROVENANCE.md` §0.1.
pub fn source_tag(source: SymStr) -> u32 {
  let mut state = state_mut!();
  if let Some(idx) = state.source_table.iter().position(|s| *s == source) {
    idx as u32
  } else {
    state.source_table.push(source);
    (state.source_table.len() - 1) as u32
  }
}

/// Snapshot of the `sources` table (index = tag) for emitting the
/// document-level tag→file header.
pub fn source_table_snapshot() -> Vec<SymStr> { state!().source_table.clone() }

/// Record a *named* source in the opened-sources read-log. Called from
/// `Mouth::create` for file and cached-content mouths — a cold path (one
/// call per file open, not per token).
pub fn record_opened_source(source: SymStr) { state_mut!().opened_sources.insert(source); }

/// Snapshot of the opened-sources read-log (see `record_opened_source`).
pub fn opened_sources_snapshot() -> Vec<SymStr> {
  state!().opened_sources.iter().copied().collect()
}

pub fn current_verbosity() -> i32 { state!().verbosity }

pub fn push_pending_resource(value: Resource) { state_mut!().pending_resources.push(value); }
pub fn take_pending_resources() -> Vec<Resource> {
  std::mem::take(&mut state_mut!().pending_resources)
}
pub fn reset_pending_resources() { state_mut!().pending_resources = Vec::new(); }
pub fn get_indirect_model_relationship(tag: SymStr, childtag: SymStr) -> Option<SymStr> {
  match state!().indirect_model.as_ref().unwrap().get_sym(tag) {
    Some(sub_m) => sub_m.get_sym(childtag).copied(),
    None => None,
  }
}

pub fn get_bindings_dispatch() -> Option<ResolvingBindingDispatcher> {
  state!().bindings_dispatch.clone()
}
pub fn get_extra_bindings_dispatch() -> Option<BindingDispatcher> {
  state!().extra_bindings_dispatch.clone()
}
pub fn set_bindings_dispatch(dispatcher: ResolvingBindingDispatcher) {
  let mut state = state_mut!();
  state.bindings_dispatch = Some(dispatcher);
}
pub fn set_extra_bindings_dispatch(dispatcher: BindingDispatcher) {
  let mut state = state_mut!();
  state.extra_bindings_dispatch = Some(dispatcher);
}
pub fn set_local_binding_finder(finder: LocalBindingFinder) {
  let mut state = state_mut!();
  state.local_binding_finder = Some(finder);
}
/// The binding file a user supplied for `request` in the local search paths, which the chain loads instead of any
/// compiled binding of that name (#947); `None` without one, or where runtime bindings are not built in.
pub fn local_binding_file(request: &str) -> Option<String> {
  let finder = state!().local_binding_finder.clone()?;
  finder(request)
}

std::thread_local! {
  static PLAIN_TEX_DOCUMENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Records whether the document about to be converted is a plain TeX one, by arXiv AutoTeX's test (its main file, or a
/// file a cue-less main file inputs, names neither `\documentclass`, `\documentstyle` nor `\begin{document}` before an
/// `\endinput`); set per conversion before the session's preloads load (`latexml::converter::Converter::note_main_source`).
pub fn set_plain_tex_document(plain: bool) { PLAIN_TEX_DOCUMENT.with(|c| c.set(plain)); }
/// Whether the document being converted is a plain TeX one ([`set_plain_tex_document`]): latexml.sty's preload must not
/// load the LaTeX format for it.
pub fn plain_tex_document() -> bool { PLAIN_TEX_DOCUMENT.with(std::cell::Cell::get) }
std::thread_local! {
  static DVI_DRIVER_OPTION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Records whether the main file's `\documentclass` names a DVI driver option (`dvips`, `dvipdfmx`, …) and the file sets
/// no `\pdfoutput=1`: the document is a latex+dvips one (the K6 ruling's DVI cue, stream F).
pub fn set_dvi_driver_option(dvi: bool) { DVI_DRIVER_OPTION.with(|c| c.set(dvi)); }
/// Whether the document is a latex+dvips one by its class options ([`set_dvi_driver_option`]).
pub fn dvi_driver_option() -> bool { DVI_DRIVER_OPTION.with(std::cell::Cell::get) }
std::thread_local! {
  static PDF_DRIVER_OPTION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Records whether the main file's `\documentclass` names the `pdftex` driver option: the document is a pdflatex one,
/// whatever PostScript files it also ships (the K6 ruling's PDF cue, mirroring [`set_dvi_driver_option`]).
pub fn set_pdf_driver_option(pdf: bool) { PDF_DRIVER_OPTION.with(|c| c.set(pdf)); }
/// Whether the document is a pdflatex one by its class options ([`set_pdf_driver_option`]).
pub fn pdf_driver_option() -> bool { PDF_DRIVER_OPTION.with(std::cell::Cell::get) }
/// What the figures a source includes say of its output mode (the K6 ruling's figure cue,
/// OXIDIZED_DESIGN_DIVERGENCES #537): read from the `\includegraphics`-family targets the main file and the files it
/// inputs name, resolved against the source tree, and from a pstricks load.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FigureOutputCue {
  /// No included figure resolves and no pstricks is loaded: the source tree's files decide.
  #[default]
  Undecided,
  /// Every included figure that resolves has a PostScript form, one has no other, or pstricks is loaded: latex+dvips.
  Dvi,
  /// An included figure exists only as PDF/PNG/JPEG, which latex+dvips cannot include: pdflatex.
  Pdf,
}
std::thread_local! {
  static FIGURE_OUTPUT_CUE: std::cell::Cell<FigureOutputCue> =
    const { std::cell::Cell::new(FigureOutputCue::Undecided) };
}
/// Records the output-mode cue of the figures the document's source includes ([`FigureOutputCue`]); set per conversion
/// before the session's preloads load.
pub fn set_figure_output_cue(cue: FigureOutputCue) { FIGURE_OUTPUT_CUE.with(|c| c.set(cue)); }
/// The output-mode cue of the figures the document's source includes ([`set_figure_output_cue`]).
pub fn figure_output_cue() -> FigureOutputCue { FIGURE_OUTPUT_CUE.with(std::cell::Cell::get) }
std::thread_local! {
  static SOURCE_DATE_EPOCH: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };
}
/// Records the date of the document's source (Unix seconds, UTC): the newest modification time among the TeX source
/// files of the bundle it came in (`Config::source_date_epoch`), `None` when the source carries none; set per
/// conversion before the session's preloads load. ar5iv's archival preload reads it as the job's clock.
pub fn set_source_date_epoch(epoch: Option<i64>) { SOURCE_DATE_EPOCH.with(|c| c.set(epoch)); }
/// The date of the document's source ([`set_source_date_epoch`]).
pub fn source_date_epoch() -> Option<i64> { SOURCE_DATE_EPOCH.with(std::cell::Cell::get) }

/// Snapshot of all registered (name, ext) binding pairs across all
/// dispatchers. Used by `find_file(notex=true)` to detect compiled-binding
/// existence regardless of extension (cls/sty/def/pool/code.tex/...).
pub fn get_binding_names() -> Vec<&'static [(&'static str, &'static str)]> {
  state!().binding_names.clone()
}
/// `true` when `file` is the registry entry `(name, ext)`, i.e. `file == "{name}.{ext}"`. Split at `name`'s length,
/// not at a `.`, so `pgfmath.code.tex` is `("pgfmath", "code.tex")` and `phy-ab.braket.sty` is `("phy-ab.braket", "sty")`.
pub fn binding_entry_matches(file: &str, name: &str, ext: &str) -> bool {
  let bytes = file.as_bytes();
  bytes.len() == name.len() + 1 + ext.len()
    && bytes.starts_with(name.as_bytes())
    && bytes[name.len()] == b'.'
    && bytes.ends_with(ext.as_bytes())
}
/// [`binding_entry_matches`] up to ASCII case only, where Perl's `/i` also folds Unicode (OXIDIZED_DESIGN_DIVERGENCES
/// #1280). Compared as bytes: a non-ASCII request need not have a char boundary at `name`'s length (2412.08441's
/// `babel-journal，11pt.tex`).
pub fn binding_entry_matches_nocase(file: &str, name: &str, ext: &str) -> bool {
  let bytes = file.as_bytes();
  bytes.len() == name.len() + 1 + ext.len()
    && bytes[..name.len()].eq_ignore_ascii_case(name.as_bytes())
    && bytes[name.len()] == b'.'
    && bytes[name.len() + 1..].eq_ignore_ascii_case(ext.as_bytes())
}
/// Append one crate's `(name, ext)` slice. Companion to
/// `set_bindings_dispatch` / `set_extra_bindings_dispatch` — call alongside
/// dispatcher registration so `find_file` can resolve compile-time
/// bindings. Duplicates are deduplicated by pointer so repeated calls from
/// the same crate don't inflate the fallback pool.
pub fn add_binding_names(names: &'static [(&'static str, &'static str)]) {
  let mut state = state_mut!();
  let ptr = names.as_ptr();
  if state.binding_names.iter().any(|s| s.as_ptr() == ptr) {
    return;
  }
  state.binding_names.push(names);
}

/// A binding's interface as a class's code spells it (OXIDIZED_DESIGN_DIVERGENCES #1279): `pattern`, a regex over the
/// code's comment-free lines, compiled once, and `needles`, literals one of which every match contains, which a file
/// is searched for first, so that a class without one is not split into lines.
pub struct CopySignature {
  pub binding: &'static str,
  pub needles: &'static [&'static str],
  pub pattern: &'static str,
  /// The binding's names a routed class's own definition replaces while the class is read ([`SignatureRoutedRead`]):
  /// amsthm's proof end mark family.
  pub marks:   &'static [&'static str],
  regex:       std::sync::OnceLock<Option<Regex>>,
}

impl CopySignature {
  pub const fn new(
    binding: &'static str,
    needles: &'static [&'static str],
    pattern: &'static str,
    marks: &'static [&'static str],
  ) -> Self {
    CopySignature {
      binding,
      needles,
      pattern,
      marks,
      regex: std::sync::OnceLock::new(),
    }
  }

  /// Whether `text` may match: it contains one of the needles.
  pub fn may_match(&self, text: &str) -> bool {
    self.needles.iter().any(|needle| text.contains(needle))
  }

  /// The compiled pattern; `None` for one that does not compile.
  pub fn regex(&self) -> Option<&Regex> {
    self
      .regex
      .get_or_init(|| Regex::new(self.pattern).ok())
      .as_ref()
  }
}

/// Append one crate's [`CopySignature`]s ([`State::copy_signatures`]), deduplicated by pointer as
/// [`add_binding_names`].
pub fn add_copy_signatures(signatures: &'static [CopySignature]) {
  let mut state = state_mut!();
  let ptr = signatures.as_ptr();
  if state.copy_signatures.iter().any(|s| s.as_ptr() == ptr) {
    return;
  }
  state.copy_signatures.push(signatures);
}
/// Every registered [`CopySignature`] ([`add_copy_signatures`]).
pub fn get_copy_signatures() -> Vec<&'static CopySignature> {
  state!()
    .copy_signatures
    .iter()
    .flat_map(|slice| slice.iter())
    .collect()
}

/// Filtered view of `get_binding_names()` returning ONLY class names
/// (without `.cls` suffix). Used by `load_class` for Perl's prefix-match
/// fallback (Package.pm L2702-2706). Returns a flat `Vec<&str>` rather
/// than per-crate slices — callers that need to preserve crate boundaries
/// should iterate `get_binding_names()` directly.
pub fn get_class_binding_names() -> Vec<&'static str> {
  state!()
    .binding_names
    .iter()
    .flat_map(|slice| slice.iter())
    .filter(|(_, ext)| *ext == "cls")
    .map(|(name, _)| *name)
    .collect()
}

/// `true` when at least one registered binding declares `ext` as its
/// extension. Used by `\input`'s heuristic to decide whether
/// `\input{name.<ext>}` should consult the binding registry — e.g.
/// `.sty`, `.cls`, `.def`, `.pool`, `code.tex` are all valid binding
/// extensions, while `.eps`, `.png`, `.bib` are not. Matches by extension
/// only (the `name` is checked separately by `dispatch()`'s exact lookup).
pub fn is_binding_extension(ext: &str) -> bool {
  state!()
    .binding_names
    .iter()
    .any(|slice| slice.iter().any(|(_, e)| *e == ext))
}

/// `true` when a binding is registered for the exact `(name, ext)` pair.
/// Convenience wrapper over the per-crate slices in `binding_names`.
/// Mirrors `dispatch()`'s lookup but without the side effect of loading.
pub fn binding_exists(name: &str, ext: &str) -> bool {
  state!()
    .binding_names
    .iter()
    .any(|slice| slice.iter().any(|(n, e)| *n == name && *e == ext))
}

pub fn get_label_mapping_hook() -> Option<LabelMappingHook> { state!().label_mapping_hook.clone() }
pub fn set_label_mapping_hook(hook: LabelMappingHook) {
  let mut state = state_mut!();
  state.label_mapping_hook = Some(hook);
}

/// Read SEARCHPATHS from the group-scoped value table (Perl
/// `LookupValue('SEARCHPATHS')`). Mirrors [`get_graphics_paths`]: the list is a
/// group-scoped value, not a plain field, so an `\import`/`\subimport` group
/// reverts its change at `}` and a package's global add persists.
pub fn get_search_paths() -> Vec<String> {
  lookup_value("SEARCHPATHS")
    .map(|v| match v {
      Stored::Strings(syms) => syms.iter().map(|s| arena::to_string(*s)).collect(),
      Stored::VecDequeStored(vdq) => vdq
        .iter()
        .filter_map(|item| match item {
          Stored::String(s) => Some(arena::to_string(*s)),
          _ => None,
        })
        .collect(),
      _ => Vec::new(),
    })
    .unwrap_or_default()
}
pub fn with_search_paths<R, FnR>(caller: FnR) -> R
where FnR: FnOnce(&[String]) -> R {
  caller(&get_search_paths())
}
/// Global append (Perl `PushValue(SEARCHPATHS)`) — a persistent search dir.
pub fn add_search_path(path: String) {
  let mut paths = get_search_paths();
  paths.push(path);
  set_search_paths(paths);
}
/// Global prepend (Perl `UnshiftValue(SEARCHPATHS)`) — a persistent search dir.
pub fn search_paths_push_front(path: String) {
  let mut paths = get_search_paths();
  paths.insert(0, path);
  set_search_paths(paths);
}
/// Replace SEARCHPATHS GLOBALLY (Perl `AssignValue(SEARCHPATHS => [...], 'global')`).
/// For the local-by-default `\import` scoping, use [`set_search_paths_local`].
pub fn set_search_paths(paths: Vec<String>) { assign_search_paths(paths, Scope::Global); }
/// Replace SEARCHPATHS in the CURRENT group only (Perl `AssignValue(SEARCHPATHS
/// => [...])` default-local): reverted when the enclosing `\import`/`\subimport`
/// group closes. This is what makes `import.sty` faithful without an explicit
/// save/restore stack.
pub fn set_search_paths_local(paths: Vec<String>) { assign_search_paths(paths, Scope::Local); }
fn assign_search_paths(paths: Vec<String>, scope: Scope) {
  let vdq: VecDeque<Stored> = paths
    .into_iter()
    .map(|p| Stored::String(arena::pin(&p)))
    .collect();
  assign_value("SEARCHPATHS", Stored::VecDequeStored(vdq), Some(scope));
}
pub fn has_search_paths() -> bool { !get_search_paths().is_empty() }
/// Mirror Perl's `LookupValue('GRAPHICSPATHS')` — a list value that all
/// `\graphicspath`, `\svgpath`, initial source-directory prepends, and
/// `image_candidates` consult. Always return as `Vec<String>` even if the
/// value was stored as `Strings` (initial assignValue) or `VecDequeStored`
/// (after any push/unshift).
pub fn get_graphics_paths() -> Vec<String> {
  lookup_value("GRAPHICSPATHS")
    .map(|v| match v {
      Stored::Strings(syms) => syms.iter().map(|s| arena::to_string(*s)).collect(),
      Stored::VecDequeStored(vdq) => vdq
        .iter()
        .filter_map(|item| match item {
          Stored::String(s) => Some(arena::to_string(*s)),
          _ => None,
        })
        .collect(),
      _ => Vec::new(),
    })
    .unwrap_or_default()
}

/// Zero-alloc membership test for GRAPHICSPATHS. Mirrors the Perl idiom
/// `grep { $_ eq $dir } @{ $state->lookupValue('GRAPHICSPATHS') }` but
/// without allocating an owned `Vec<String>` for a single boolean — the
/// interned-symbol `with`/`with2` family resolves each path in place.
pub fn graphics_paths_contains(needle: &str) -> bool {
  lookup_value("GRAPHICSPATHS")
    .map(|v| match v {
      Stored::Strings(syms) => syms.iter().any(|s| arena::with(*s, |p| p == needle)),
      Stored::VecDequeStored(vdq) => vdq.iter().any(|item| match item {
        Stored::String(s) => arena::with(*s, |p| p == needle),
        _ => false,
      }),
      _ => false,
    })
    .unwrap_or(false)
}

/// Mirror Perl's `$state->unshiftValue(GRAPHICSPATHS => $dir)`. Used by
/// Core.pm-style source-directory prepends.
pub fn graphics_paths_push_front(path: String) {
  let key = arena::pin("GRAPHICSPATHS");
  let entry = Stored::String(arena::pin(&path));
  let mut state = state_mut!();
  state.journal_touch(TableName::Value, key);
  if !state.value.contains_key(&key) {
    state.assign_internal(
      TableName::Value,
      key,
      Stored::VecDequeStored(VecDeque::new()),
      Some(Scope::Global),
    );
  }
  let receiver = state.value.get_mut(&key).unwrap().front_mut();
  match receiver {
    Some(Stored::VecDequeStored(vdq)) => vdq.push_front(entry),
    Some(Stored::Strings(syms)) => {
      let mut vdq: VecDeque<Stored> = syms.iter().map(|s| Stored::String(*s)).collect();
      vdq.push_front(entry);
      state.assign_internal(
        TableName::Value,
        key,
        Stored::VecDequeStored(vdq),
        Some(Scope::Global),
      );
    },
    _ => {
      let mut vdq = VecDeque::new();
      vdq.push_front(entry);
      state.assign_internal(
        TableName::Value,
        key,
        Stored::VecDequeStored(vdq),
        Some(Scope::Global),
      );
    },
  }
}

/// manage a (global) hash of values
pub fn with_mapping<R, FnR>(map: &str, key: &str, caller: FnR) -> R
where FnR: FnOnce(Option<&Stored>) -> R {
  let map_sym = arena::pin(map);
  caller(match state!().value.get(&map_sym) {
    None => None,
    Some(map_vec) => match map_vec.front() {
      Some(Stored::HashStored(h)) => h.get(key),
      _ => None,
    },
  })
}

pub fn with_mapping_sym<R, FnR>(map: SymStr, key: SymStr, caller: FnR) -> R
where FnR: FnOnce(Option<&Stored>) -> R {
  caller(match state!().value.get(&map) {
    None => None,
    Some(map_vec) => match map_vec.front() {
      Some(Stored::HashStored(h)) => h.get_sym(key),
      _ => None,
    },
  })
}

pub fn with_mapping_keys<R, FnR>(map: &str, caller: FnR) -> R
where FnR: FnOnce(Vec<SymStr>) -> R {
  caller(state!().lookup_mapping_keys(map))
}

pub fn with_font_info<R, FnR>(key: &Token, caller: FnR) -> R
where FnR: FnOnce(Result<Option<&Stored>>) -> R {
  caller(state!().lookup_font_info(key))
}

pub fn get_input_encoding() -> Option<SymStr> { state!().input_encoding.as_ref().map(arena::pin) }
pub fn set_input_encoding(val: Option<String>) {
  let mut state = state_mut!();
  state.input_encoding = val;
}

pub fn with_stacked_values<R, FnR>(key: &str, caller: FnR) -> R
where FnR: FnOnce(Vec<&Stored>) -> R {
  caller(state!().lookup_stacked_values(key))
}
/// Sym-keyed variant of `with_stacked_values`.
pub fn with_stacked_values_sym<R, FnR>(key: SymStr, caller: FnR) -> R
where FnR: FnOnce(Vec<&Stored>) -> R {
  caller(state!().lookup_stacked_values_sym(key))
}
/// Each meaning of `token`, innermost first: the current one, then the one each open group's end restores, read as
/// [`lookup_meaning`] reads one (an undefined level is skipped; a character, or the empty-named control sequence, is
/// itself).
pub fn with_stacked_meanings<R>(token: &Token, caller: impl FnOnce(Vec<&Stored>) -> R) -> R {
  if !has_meaning_entry(token) {
    return caller(vec![&Stored::Token(*token)]);
  }
  let state = state!();
  caller(
    state
      .meaning
      .get(&meaning_key(token))
      .map(|stack| {
        stack
          .iter()
          .filter(|meaning| !matches!(meaning, Stored::None))
          .collect()
      })
      .unwrap_or_default(),
  )
}

pub fn set_state(incoming_state: State) {
  // Reset state rotation to Main to prevent stale Sty/Std state from previous runs
  STATE_IN_USE.set(RotateState::Main);
  let mut global_state = state_mut!();
  *global_state = incoming_state;
}

/// Check whether a Stored value can be serialized for the kernel dump.
/// Values containing closures (Primitive, Constructor, Conditional, etc.)
/// cannot be serialized — they come from Rust engine code, not the dump.
/// This matches Perl's DumpFile which only serializes Expandable macros.
pub fn is_serializable(stored: &Stored) -> bool {
  use Stored::*;
  match stored {
    // Data types: always serializable
    None | Bool(_) | String(_) | Charcode(_) | Int(_) | Catcode(_) => true,
    Token(_) | Tokens(_) | Number(_) | Float(_) => true,
    Glue(_) | MuGlue(_) | Dimension(_) | MuDimension(_) => true,
    Reversion(_) | KeyVal(_) => true,
    Chars(_) | Strings(_) => true,
    // Expandable: serializable when body is Tokens OR None (regular
    // macros). Closure-bodied Expandables (e.g. `\expandafter`,
    // `\unexpanded`, `\the` — defined via `DefMacro!` with a closure
    // body) ALSO pass — dump_writer's `serialize_stored` emits a PA
    // alias to the canonical CS so `\let \tex_expandafter:D
    // \expandafter`-style aliases survive the dump. (Bug C parity fix
    // — see project_kernel_dump_tdd.md.) The dump reader skips a
    // self-alias (the key is the canonical CS of the compiled engine),
    // so primary CSes don't double-bind.
    Expandable(_) => true,
    // Register: serializable (stores value + type, no closures)
    Register(_) => true,
    // Font: serializable (data only)
    Font(_) => true,
    // A font's parameter array: serializable (data only), as an `IA` record.
    FontDimens(_) => true,
    // Primitives/MathPrimitives/Conditionals: the CLOSURE can't be
    // serialized, but each carries its own canonical CS name. If the
    // entry's key differs from that canonical CS, this is a `\let`-alias
    // we CAN capture (as a "PA" pointer) so the dump reader replays the
    // `\let` at load time. dump_writer returns the PA tag; dump_reader
    // re-applies via state::let_i. This is how \tex_let:D, \tex_def:D,
    // \tex_ifx:D, \if_meaning:w, and the hundreds of other expl3-renamed
    // primitives + conditionals survive the dump without needing to re-run
    // 36k lines of expl3-code.tex.
    //
    // Returning true here only means "pass to dump_writer"; the writer's
    // serialize_stored emits the PA target. Self-aliases (primary CSes
    // not yet aliased anywhere) typically don't appear in the diff because
    // they're in the pre-snapshot — but if they do, the dump reader skips
    // them by comparing key to target.
    Primitive(_) | MathPrimitive(_) | Conditional(_) => true,
    // Constructor: same logic as Primitive/Conditional. Constructors carry a
    // closure body the dump can't serialize, BUT they each carry a canonical
    // CS field. When the entry key differs from that CS, it's a `\let`-alias
    // (e.g. `\let \tex_par:D \par` where `\par` is itself a `Let!` alias to
    // `\lx@normal@par` — a Constructor). dump_writer emits `PA\t<cs>`;
    // dump_reader replays via `state::let_i`. Mirrors Perl's writer:
    // `dump_constructor` is undefined in `Dumper.pm`, but TeX_Job.pool
    // `DumpFile`'s let-detection branch (L184-198) catches the (key !=
    // value->getCSName) case and emits `Lt(key, letkey)`. Without this,
    // `\tex_par:D`, `\tex_cr:D`, `\tex_noindent:D`, etc. drop from the dump
    // because diff_from_snapshot filters them before the writer's
    // Constructor arm sees them.
    Constructor(_) => true,
    // Collections: serializable if contents are
    VecDequeStored(_) | HashStored(_) | HashString(_) => true,
    // Everything else: skip for safety
    _ => false,
  }
}

/// Take a snapshot of the current State (for dump diff).
pub fn take_snapshot() -> rustc_hash::FxHashMap<(TableName, SymStr), Stored> { state!().snapshot() }

/// Compute diff from snapshot and return changed serializable entries.
pub fn diff_snapshot(
  snap: &rustc_hash::FxHashMap<(TableName, SymStr), Stored>,
) -> Vec<(TableName, SymStr, Stored)> {
  state!().diff_from_snapshot(snap)
}

// Thread-local holder for the snapshot taken at a named init phase.
// Currently only "bootstrap" is used: when `latex.rs` finishes loading
// `latex_bootstrap`, it stashes the state snapshot here. `ini_tex::dump_format`
// reads it so its diff matches Perl's `DumpFile` semantics — "what did raw
// latex.ltx + the rest of the engine init add on top of pure bootstrap".
// Without this hook the snapshot is taken after `_base.rs` + `_constructs.rs`
// have also run, making the diff far narrower than Perl's dump. See
// SYNC_STATUS D0 (d.1).
type StateSnapshot = rustc_hash::FxHashMap<(TableName, SymStr), Stored>;
type StagedSnapshotMap = rustc_hash::FxHashMap<&'static str, StateSnapshot>;

thread_local! {
  static STAGED_SNAPSHOTS: RefCell<StagedSnapshotMap> =
    RefCell::new(rustc_hash::FxHashMap::default());
}

/// Take a snapshot now and store it under a named key for later retrieval.
/// Intended for phased engine init (e.g. `stage_snapshot("bootstrap")` called
/// right after `latex_bootstrap` has loaded).
pub fn stage_snapshot(name: &'static str) {
  let snap = take_snapshot();
  STAGED_SNAPSHOTS.with(|m| {
    m.borrow_mut().insert(name, snap);
  });
}

/// Stage an already-taken snapshot under a named key. Used by callers
/// (like `ini_tex`) that want to snapshot at a specific point without
/// waiting for a pool hook.
pub fn stage_snapshot_value(
  name: &'static str,
  snap: rustc_hash::FxHashMap<(TableName, SymStr), Stored>,
) {
  STAGED_SNAPSHOTS.with(|m| {
    m.borrow_mut().insert(name, snap);
  });
}

/// Retrieve a previously staged snapshot, if present.
pub fn get_staged_snapshot(
  name: &str,
) -> Option<rustc_hash::FxHashMap<(TableName, SymStr), Stored>> {
  STAGED_SNAPSHOTS.with(|m| m.borrow().get(name).cloned())
}

#[cfg(test)]
mod conditional_counter_tests {
  use super::*;

  /// Perl `Conditional.pm:61-62` assigns `if_count` *globally* so the
  /// per-conditional id keeps climbing across group exits; the typed field
  /// must not revert with the frame it was bumped in, and the limit is a
  /// plain global (`$LaTeXML::IF_LIMIT`), unlimited when `0`.
  #[test]
  fn if_ids_climb_across_group_exits() {
    reset_thread_state();
    let first = next_if_id();
    push_frame();
    let inner = next_if_id();
    pop_frame().expect("pop the probe frame");
    let after = next_if_id();
    assert_eq!((first, inner, after), (1, 2, 3));
    assert_eq!(
      if_limit(),
      0,
      "unlimited until latexml.sty's iflimit sets it"
    );
    set_if_limit(3_999_999);
    assert_eq!(if_limit(), 3_999_999);
    // The absorb counter is the same mechanism (Perl Object.pm:165).
    push_frame();
    assert_eq!(next_absorb_id(), 1);
    pop_frame().expect("pop the probe frame");
    assert_eq!(next_absorb_id(), 2);
    set_absorb_limit(7);
    assert_eq!(absorb_limit(), 7);
    reset_thread_state();
    assert_eq!(next_if_id(), 1, "a fresh conversion restarts the counter");
    assert_eq!(if_limit(), 0, "and forgets the previous limit");
    assert_eq!((next_absorb_id(), absorb_limit()), (1, 0));
  }
}

#[cfg(test)]
mod reentrancy_tests {
  use super::*;

  /// A package-load hoist moves a meaning to global scope without changing whether it is a fallback class's
  /// guess (`fallback_meanings`), whatever origin is current while it runs.
  #[test]
  fn package_load_hoist_keeps_fallback_standing() {
    use crate::definition::origin::{DefinitionOrigin, with_origin};
    let guess = T_CS!("\\p1a_hoisted_fallback_probe");
    let own = T_CS!("\\p1a_hoisted_own_probe");
    push_frame();
    let pre = snapshot_top_frame_keys();
    with_origin(DefinitionOrigin::Fallback, || {
      let_i(&guess, &T_LETTER!("x"), None)
    });
    let_i(&own, &T_LETTER!("y"), None);
    with_origin(DefinitionOrigin::Fallback, || {
      hoist_top_frame_package_load(pre)
    });
    assert!(pop_frame().is_ok());
    assert!(
      lookup_meaning(&guess).is_some() && lookup_meaning(&own).is_some(),
      "both hoisted to global scope"
    );
    assert!(is_fallback_meaning(&guess), "a fallback guess stays one");
    assert!(
      !is_fallback_meaning(&own),
      "a hoist under a fallback origin makes nothing a guess"
    );
  }

  /// A package-load hoist takes a meaning the frame had bound before the load and the load re-bound there (natbib's
  /// `\let\bibitem\lx@nat@bibitem` in a `thebibliography` that had armed `\bibitem`, arXiv 2006.04387), not one the
  /// load re-bound to the very same definition object, nor one it left alone.
  #[test]
  fn package_load_hoist_takes_a_rebound_meaning() {
    let rebound = T_CS!("\\p1a_hoist_rebound_probe");
    let restored = T_CS!("\\p1a_hoist_restored_probe");
    let untouched = T_CS!("\\p1a_hoist_untouched_probe");
    push_frame();
    for cs in [&rebound, &restored, &untouched] {
      let_i(cs, &T_LETTER!("a"), None);
    }
    let pre = snapshot_top_frame_keys();
    let_i(&rebound, &T_LETTER!("b"), None);
    let_i(&restored, &T_LETTER!("b"), None);
    let_i(&restored, &T_LETTER!("a"), None);
    hoist_top_frame_package_load(pre);
    assert!(pop_frame().is_ok());
    assert!(
      matches!(lookup_meaning(&rebound), Some(Stored::Token(t)) if t == T_LETTER!("b")),
      "the re-bound meaning outlives the group"
    );
    assert!(lookup_meaning(&restored).is_none(), "put back: the group's");
    assert!(
      lookup_meaning(&untouched).is_none(),
      "untouched: the group's"
    );
    assert!(
      state!().meaning_recorders.is_empty(),
      "the hoist closes its recorder"
    );
  }

  /// `with_let` binds for the body only and restores the prior meaning —
  /// including "no meaning" — even when the body fails.
  #[test]
  fn with_let_restores_the_prior_meaning() {
    let cs = T_CS!("\\p1a_with_let_probe");
    // A character token is its own meaning even in a bare State (no engine).
    let target = T_OTHER!("x");
    assert!(lookup_meaning(&cs).is_none());
    let seen: Result<bool> = with_let(&cs, &target, || Ok(lookup_meaning(&cs).is_some()));
    assert_eq!(seen.ok(), Some(true));
    assert!(lookup_meaning(&cs).is_none(), "restored to no meaning");
    let_i(&cs, &T_LETTER!("y"), None);
    let before = lookup_meaning(&cs);
    assert!(before.is_some());
    let failed: Result<()> = with_let(&cs, &target, || Err("boom".into()));
    assert!(failed.is_err());
    assert_eq!(lookup_meaning(&cs), before, "restored after a failing body");
  }

  /// `try_lookup_int` must degrade to `None` under a live mutable borrow
  /// (contention) instead of panicking, while behaving like `lookup_int`
  /// otherwise. This is the load-bearing primitive of the `Error!`-during-
  /// `state_mut()` fix (tikz-cd 2001.08973).
  #[test]
  fn try_lookup_int_degrades_on_contention() {
    // Absent key, no contention → Some(0), matching lookup_int's default.
    assert_eq!(try_lookup_int("p1a_absent_key_xyz"), Some(0));
    // A live mutable borrow → None (cannot read), no panic.
    let _guard = state_root().borrow_mut();
    assert_eq!(try_lookup_int("MAX_ERRORS"), None);
  }

  /// Reproduces tikz-cd 2001.08973: `push_value` into a non-VecDeque field
  /// hits the BUG-path `Error!`, which reads `MAX_ERRORS`. Before the fix,
  /// `push_value` held `state_mut!()` across that `Error!`, panicking
  /// "RefCell already mutably borrowed". It must now report the BUG and
  /// return Ok without panicking.
  #[test]
  fn push_value_bug_path_is_borrow_safe() {
    assign_value("p1a_bug_key", Stored::Int(7), Some(Scope::Global));
    let r = push_value("p1a_bug_key", Stored::Int(1));
    assert!(r.is_ok());
    // Same guarantee for the pop side.
    let r2 = pop_value("p1a_bug_key");
    assert!(r2.is_ok());
  }

  /// `Scope::InPlace` (Perl `State.pm:175` 'inplace') is the same-level
  /// reassignment behind the Rhai `LookupDefinition(cs).push*` hook-splice
  /// (`install_definition(d, Some(Scope::InPlace))`). It must be neither Global
  /// nor Local across a group boundary — this is exactly the divergence
  /// @xworld21 flagged in PR #333 (r3623947537). Exercised on the Value table,
  /// which funnels through the identical `assign_internal` arm.
  #[test]
  fn inplace_scope_keeps_the_bindings_level() {
    // Scenario 1: a value bound ABOVE the group, mutated in-place from INSIDE
    // the group, PERSISTS past group exit (Local would have reverted it). This
    // is BookML's real case: patch an already-global def, mutation stays.
    assign_value("ip_above", Stored::Int(1), Some(Scope::Global));
    push_frame();
    assign_value("ip_above", Stored::Int(2), Some(Scope::InPlace));
    assert_eq!(
      lookup_int("ip_above"),
      2,
      "in-place mutation is active at once"
    );
    pop_frame().expect("pop group");
    assert_eq!(
      lookup_int("ip_above"),
      2,
      "in-place patch of an outer-bound value rode the outer binding past group \
       exit (Local would revert to 1)"
    );

    // Scenario 2: a value LOCALLY redefined in the group, then mutated in-place,
    // REVERTS to the outer value at group exit (Global would have kept the
    // patch). The in-place edit rode the LOCAL binding, which is discarded.
    assign_value("ip_local", Stored::Int(1), Some(Scope::Global));
    push_frame();
    assign_value("ip_local", Stored::Int(2), Some(Scope::Local));
    assign_value("ip_local", Stored::Int(3), Some(Scope::InPlace));
    assert_eq!(
      lookup_int("ip_local"),
      3,
      "in-place mutated the local front"
    );
    pop_frame().expect("pop group");
    assert_eq!(
      lookup_int("ip_local"),
      1,
      "in-place patch of a locally-bound value was discarded with the group \
       (Global would keep 3)"
    );
  }

  /// `is_scope_active` must track the FRONT value's truthiness, not key presence:
  /// `deactivate_scope` OVERWRITES the front value with `Stored::Bool(false)`
  /// instead of removing the entry, so a presence test reports a deactivated
  /// scope as still active.
  /// Perl writes the same test inline as `$$self{stash_active}{$scope}[0]`
  /// (State.pm L682). The region property `subfile_scope_at_depth` relies on
  /// (OXIDIZED_DESIGN #65) is the second assertion: an activation made inside a
  /// group is undone by that group, with no matching teardown call.
  #[test]
  fn scope_activity_tracks_value_not_presence() {
    let scope = arena::pin("t@scope@activity");
    assert!(!is_scope_active(scope), "unknown scope must be inactive");

    activate_scope(scope);
    assert!(is_scope_active(scope), "activated scope must read active");

    deactivate_scope(scope);
    assert!(
      !is_scope_active(scope),
      "a deactivated scope must read INACTIVE — `stash_active` still holds the \
       key, carrying Stored::Bool(false)"
    );
    // Deactivation is a GLOBAL assign, which replaces rather than layers: the
    // stack collapses to exactly that one falsy value. This is why the front
    // value is the whole state, and why presence cannot be the activity test.
    let depth = state!()
      .stash_active
      .get(&scope)
      .map(|entry| entry.len())
      .unwrap_or(0);
    assert_eq!(
      depth, 1,
      "global assign must overwrite, leaving one value — not stack a second"
    );

    // A second deactivation must be a silent no-op. Perl gates on `[0]` being
    // TRUE (State.pm L700) precisely so the binding-pop below it does not run
    // twice; re-running it pops values `activate_scope` never pushed, which is
    // what Perl's "Unassigning wrong value for KEY from table T in
    // deactivateScope" warning reports.
    deactivate_scope(scope);
    assert!(
      !is_scope_active(scope),
      "still inactive after a second deactivate"
    );
    let depth2 = state!()
      .stash_active
      .get(&scope)
      .map(|entry| entry.len())
      .unwrap_or(0);
    assert_eq!(
      depth2, 1,
      "a second deactivation must not stack another value"
    );
  }

  /// A DEACTIVATED scope must be activatable again — Perl gates `activateScope`
  /// on `!$$self{stash_active}{$scope}[0]` (State.pm L682), the front value's
  /// truthiness. Gating on key presence instead made the first deactivation
  /// permanent, since `deactivate_scope` leaves `Stored::Bool(false)` behind.
  /// Reached in Perl by the counter/label scopes, which deactivate the old
  /// reference number before activating the next (`Package.pm` L774-779).
  #[test]
  fn a_deactivated_scope_can_be_reactivated() {
    let scope = arena::pin("t@scope@reactivate");
    activate_scope(scope);
    deactivate_scope(scope);
    assert!(!is_scope_active(scope), "precondition: deactivated");

    activate_scope(scope);
    assert!(
      is_scope_active(scope),
      "re-activation after deactivation must take effect (Perl State.pm L682)"
    );
  }

  /// The self-terminating half: `activate_scope` marks `StashActive` with
  /// `Scope::Local`, so the enclosing group ends the region by construction.
  #[test]
  fn scope_activation_is_bounded_by_its_group() {
    let scope = arena::pin("t@scope@bounded");
    push_frame();
    activate_scope(scope);
    assert!(
      is_scope_active(scope),
      "active inside the group that opened it"
    );
    pop_frame().expect("pop group");
    assert!(
      !is_scope_active(scope),
      "the region must end with its group — no explicit deactivate_scope"
    );
  }
}

#[cfg(test)]
mod let_copy_tests {
  use super::*;

  fn macro_of(cs: &str, body: &str) -> Stored {
    Stored::Expandable(Rc::new(Expandable {
      cs: T_CS!(cs),
      paramlist: None,
      expansion: Tokens::new(Explode!(body)).into(),
      ..Expandable::default()
    }))
  }

  fn holds(cs: &str, def: &Stored) -> bool {
    matches!((lookup_meaning(&T_CS!(cs)), def),
      (Some(Stored::Expandable(a)), Stored::Expandable(b)) if Rc::ptr_eq(&a, b))
  }

  fn body_of(cs: &str) -> String {
    match lookup_meaning(&T_CS!(cs)) {
      Some(Stored::Expandable(def)) => match def.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => body.to_string(),
        None => String::new(),
        Some(ExpansionBody::Closure(_)) => "<closure>".to_string(),
      },
      other => format!("{other:?}"),
    }
  }

  /// A `\let` copy still sharing the definition follows it to the late one — a copy a group
  /// shadows as well, once the group ends; a copy of an older definition keeps its own; the source
  /// itself is left to the caller; no copies, nothing moves. No clone of the placeholder is held,
  /// so its holders are exactly its bindings and the walk ends on the last copy found.
  #[test]
  fn let_copies_follow_a_late_definition() {
    reset_thread_state();
    let job = T_CS!("\\lcjob");
    let older = macro_of("\\lcjob", "older");
    install_definition(older.clone(), None);
    let_i(&T_CS!("\\lcstale"), &job, None);
    install_definition(macro_of("\\lcjob", ""), None);
    let_i(&T_CS!("\\lccopy"), &job, None);
    let_i(&T_CS!("\\lcshadowed"), &job, None);
    push_frame();
    let_i(&T_CS!("\\lcshadowed"), &T_CS!("\\lcstale"), None);

    let name = macro_of("\\lcjob", "name");
    assert_eq!(rebind_let_copies(&job, &name), 2);
    assert!(holds("\\lccopy", &name));
    assert!(
      holds("\\lcshadowed", &older),
      "the group's own binding is untouched"
    );
    pop_frame().expect("pop the probe frame");
    assert!(
      holds("\\lcshadowed", &name),
      "the shadowed copy was re-pointed in place"
    );
    assert!(
      holds("\\lcstale", &older),
      "a copy of an older definition keeps it"
    );
    assert_eq!(
      body_of("\\lcjob"),
      "",
      "the source is the caller's to install"
    );

    install_definition(macro_of("\\lcsolo", "x"), None);
    assert_eq!(
      rebind_let_copies(&T_CS!("\\lcsolo"), &macro_of("\\lcsolo", "y")),
      0
    );
  }
}

#[cfg(test)]
mod assignment_journal_tests {
  use super::*;

  /// A group's end puts back a meaning's standing (`fallback_meanings`) with the meaning, each group its own; a global
  /// assignment ends the ones it hides.
  #[test]
  fn a_group_end_restores_the_standing() {
    use crate::definition::origin::{DefinitionOrigin, with_origin};
    let guess = T_CS!("\\r1_group_standing_probe");
    let assign = |origin, scope| {
      with_origin(origin, || let_i(&guess, &T_LETTER!("x"), scope));
    };
    assign(DefinitionOrigin::Fallback, Some(Scope::Global));
    push_frame();
    assign(DefinitionOrigin::Document, None);
    assign(DefinitionOrigin::Document, None);
    assert!(!is_fallback_meaning(&guess), "the group's own");
    push_frame();
    assign(DefinitionOrigin::Stub, None);
    let journal = begin_assignment_journal().expect("no journal open");
    assign(DefinitionOrigin::Document, Some(Scope::Global));
    assert!(!is_fallback_meaning(&guess));
    assert!(journal.rollback(), "the frames it began with are open");
    assert_eq!(
      fallback_meaning_origin(&guess),
      Some(DefinitionOrigin::Stub)
    );
    assert!(pop_frame().is_ok());
    assert!(!is_fallback_meaning(&guess), "the outer group's own again");
    assert!(pop_frame().is_ok());
    assert_eq!(
      fallback_meaning_origin(&guess),
      Some(DefinitionOrigin::Fallback)
    );
    push_frame();
    assign(DefinitionOrigin::Document, None);
    assign(DefinitionOrigin::Document, Some(Scope::Global));
    assert!(pop_frame().is_ok());
    assert!(!is_fallback_meaning(&guess), "globally the document's");
  }

  /// A rollback puts back a meaning's standing as a fallback guess with the meaning (`fallback_meanings`): a `\let` of it
  /// under the journal cleared the standing (FM S2a.2 r9: the observer rehearsal's `\let\AND`, OmniBus's `\AND` under
  /// the siamart binding, 2409.10200); and a name the journal saw become a guess is none after it.
  #[test]
  fn rollback_restores_a_fallback_standing() {
    use crate::definition::origin::{DefinitionOrigin, with_origin};
    let guess = T_CS!("\\r9_fallback_standing_probe");
    let fresh = T_CS!("\\r9_fallback_fresh_probe");
    with_origin(DefinitionOrigin::Fallback, || {
      let_i(&guess, &T_LETTER!("x"), Some(Scope::Global))
    });
    assert!(is_fallback_meaning(&guess));
    let journal = begin_assignment_journal().expect("no journal open");
    let_i(&guess, &T_LETTER!("y"), Some(Scope::Global));
    with_origin(DefinitionOrigin::Fallback, || {
      let_i(&fresh, &T_LETTER!("z"), Some(Scope::Global))
    });
    assert!(!is_fallback_meaning(&guess), "the document's");
    assert!(journal.rollback(), "the frames it began with are open");
    assert!(is_fallback_meaning(&guess), "the rollback puts it back");
    assert!(!is_fallback_meaning(&fresh) && lookup_meaning(&fresh).is_none());
  }

  /// The mark of a later release's name stands with the meaning it is put on: it ends with the group that holds that
  /// meaning, not with the one open when it is put, and any assignment or a rollback ends it. A name of no meaning gets
  /// none, and a borrowed one keeps its own standing.
  #[test]
  fn a_later_name_is_marked_as_long_as_its_meaning() {
    use crate::definition::origin::{DefinitionOrigin, with_origin};
    let [outer, inner, unbound, borrowed] =
      ["outer", "inner", "unbound", "borrowed"].map(|name| T_CS!(s!("\\later_name_{name}")));
    let assign = |cs: &Token| let_i(cs, &T_LETTER!("x"), None);
    let mark = |cs: &Token| cs.with_str(|name| mark_later_names(&[name]));
    with_origin(DefinitionOrigin::Borrowed, || assign(&borrowed));
    push_frame();
    assign(&outer);
    push_frame();
    assign(&inner);
    [outer, inner, unbound, borrowed].iter().for_each(mark);
    assert!(is_later_name(&outer) && is_later_name(&inner));
    assert!(!is_later_name(&unbound) && is_fallback_meaning(&borrowed));
    assert!(pop_frame().is_ok());
    assert!(is_later_name(&outer), "its group is open");
    assert!(
      !is_later_name(&inner),
      "ended with the group of its meaning"
    );
    push_frame();
    assign(&outer);
    assert!(!is_later_name(&outer), "the group's own");
    assert!(pop_frame().is_ok());
    assert!(is_later_name(&outer), "the marked meaning again");
    assert!(pop_frame().is_ok());
    assert!(!is_later_name(&outer), "ended with its group");
    assign(&outer);
    let journal = begin_assignment_journal().expect("no journal open");
    mark(&outer);
    assert!(is_later_name(&outer));
    assert!(journal.rollback(), "the frames it began with are open");
    assert!(!is_later_name(&outer), "the rollback ends it");
  }

  /// A rollback puts back a global and a local assignment made since the journal began; a kept journal keeps them.
  #[test]
  fn rollback_undoes_and_keep_keeps() {
    assign_value("j65e_probe", "before", Some(Scope::Global));
    let journal = begin_assignment_journal().expect("no journal open");
    push_frame();
    assign_value("j65e_probe", "inner", None);
    assign_value("j65e_probe", "global", Some(Scope::Global));
    assert!(pop_frame().is_ok());
    assert_eq!(lookup_string("j65e_probe"), "global");
    assert!(journal.rollback(), "the frames it began with are open");
    assert_eq!(lookup_string("j65e_probe"), "before");
    let journal = begin_assignment_journal().expect("no journal open");
    assign_value("j65e_probe", "kept", Some(Scope::Global));
    journal.keep();
    assert_eq!(lookup_string("j65e_probe"), "kept");
  }

  /// A journal that began inside a frame closed since cannot roll back: the assignments stay.
  #[test]
  fn rollback_refused_when_its_frames_changed() {
    push_frame();
    let journal = begin_assignment_journal().expect("no journal open");
    assign_value("j65e_frames", "set", Some(Scope::Global));
    assert!(pop_frame().is_ok());
    assert!(!journal.rollback(), "a frame it began with is gone");
    assert_eq!(lookup_string("j65e_frames"), "set");
  }

  /// A guard dropped while the state is borrowed leaves its journal stale: nothing records into it, and the next begin
  /// discards it.
  #[test]
  fn stale_journal_records_nothing_and_is_discarded() {
    let journal = begin_assignment_journal().expect("no journal open");
    {
      let _held = state_root().borrow_mut();
      drop(journal);
    }
    assert!(state!().journal.is_some(), "the guard could not close it");
    assign_value("j65e_stale", "x", Some(Scope::Global));
    assert!(
      state!()
        .journal
        .as_ref()
        .is_some_and(|j| j.saved.is_empty()),
      "a stale journal records nothing"
    );
    let journal = begin_assignment_journal().expect("the stale journal is discarded");
    journal.keep();
    assert!(state!().journal.is_none());
  }
}
