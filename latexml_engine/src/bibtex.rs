//! BibTeX.pool.ltxml — bibliographic-entry processing for LaTeXML.
//!
//! Perl: `LaTeXML/blib/lib/LaTeXML/Engine/BibTeX.pool.ltxml`. Loaded
//! via `LoadPool('BibTeX')` (e.g. from `amsrefs.sty.ltxml`) or as a
//! preload when the conversion mode is BibTeX
//! (`Common/Config.pm:406`: `unshift(... 'BibTeX.pool')`).
//!
//! ## Status (2026-05-15): Phase 1 foundation
//!
//! Per [`docs/archive/BIBTEX_PORT_PLAN_2026-06-20.md`](../../../docs/archive/BIBTEX_PORT_PLAN_2026-06-20.md),
//! the full port is split into 6 phases. This file is at **Phase 1**:
//! the `BibEntry` data structure + current-entry tracking + field
//! accessors are in place; no Def\* bindings yet.
//!
//! The Perl pool stores entries in the State Value table under keys
//! like `BIBENTRY@<normalized-key>`. Rust uses a thread-local
//! registry instead to avoid threading a custom `Stored::BibEntry`
//! variant through dump_writer / dump_reader / Stored::PartialEq.
//! (BibEntries don't round-trip through dumps anyway — they're
//! created and consumed entirely within a single conversion.)
//!
//! Bind‐wise still TODO (Phases 2-6):
//! - `\bib` / `\bibitem` family (Perl ~L80-200)
//! - Bib entry-type constructors (`@article`, `@book`, ... ~L220-500)
//! - Field handlers (`bib@field@*` family ~60 macros)
//! - BibTeX special-character handling (~L800-956)
//! - `bibAddToContainer` / `processBibNameList` (need Document API integration)

use std::{cell::RefCell, rc::Rc};

use latexml_core::tokens::{BodyPiece, Tokens};
use rustc_hash::FxHashSet;

use crate::prelude::*;

pub mod bst;
mod field_bounds;
mod identifier;
mod title_case;
use identifier::{identifier_data, identifier_in_markup, url_in_markup};
pub use title_case::set_printed_titles;

// Note: do NOT add `use std::collections::HashMap` here. The
// `DefConstructor!(... literal-template)` proc-macro expansion
// references an unqualified `HashMap` and expects the
// `rustc_hash::FxHashMap as HashMap` re-export from `crate::prelude::*`
// — bringing std's HashMap into scope shadows it and breaks the
// literal-template flavor of constructors.

/// One BibTeX-style bibliography entry. Mirrors Perl's per-entry hash
/// object (`LaTeXML/Engine/BibTeX.pool.ltxml` uses
/// `$entry->getField(...)`, `$entry->addField(...)` etc.).
///
/// `fields` are *processed* token values (the post-digestion form).
/// `raw_fields` are the *raw* verbatim source strings as they
/// appeared in the input (used by BibTeX-flavoured re-rendering in
/// `\bib@@title`'s case-folding and the `\bib@@origbibentry`
/// roundtrip).
#[derive(Debug, Clone, Default)]
pub struct BibEntry {
  pub key:        String,
  pub entry_type: String,
  fields:         Vec<(String, Tokens)>,
  raw_fields:     Vec<(String, String)>,
  /// The raw fields, by index, whose names print surname first (amsrefs `inverted={yes}`).
  inverted:       Vec<usize>,
}

impl BibEntry {
  pub fn new(key: impl Into<String>, entry_type: impl Into<String>) -> Self {
    Self {
      key: key.into(),
      entry_type: entry_type.into(),
      ..Self::default()
    }
  }

  /// Perl: `$entry->getField($name)` — first match wins (Perl uses
  /// the same first-set-wins semantics; multiple `addField` calls
  /// for the same name are stored in order, and `getField` returns
  /// the first).
  pub fn get_field(&self, name: &str) -> Option<&Tokens> {
    self.fields.iter().find(|(k, _)| k == name).map(|(_, v)| v)
  }

  /// Perl: `$entry->addField($name, $value)`. If the field already
  /// exists, the new value is *appended* — Perl's behaviour for
  /// authors/editors that name-merge across entries. For typical
  /// single-value fields the caller adds at most once.
  pub fn add_field(&mut self, name: impl Into<String>, value: Tokens) {
    self.fields.push((name.into(), value));
  }

  /// Perl: `$entry->getRawField($name)` — raw source string.
  pub fn get_raw_field(&self, name: &str) -> Option<&str> {
    self
      .raw_fields
      .iter()
      .find(|(k, _)| k == name)
      .map(|(_, v)| v.as_str())
  }

  pub fn add_raw_field(&mut self, name: impl Into<String>, value: impl Into<String>) {
    self.raw_fields.push((name.into(), value.into()));
  }

  /// The names of the raw field added last print surname first.
  pub fn invert_last_raw_field(&mut self) {
    self.inverted.extend(self.raw_fields.len().checked_sub(1));
  }

  /// Iterate all field names (in insertion order). Used by
  /// crossref-copy and entry-completion logic.
  pub fn field_names(&self) -> impl Iterator<Item = &str> {
    self.fields.iter().map(|(k, _)| k.as_str())
  }

  /// Render the entry in BibTeX source format. Perl
  /// `LaTeXML::Util::BibTeX::Entry::prettyPrint`. Output shape:
  /// ```text
  /// @article{Smith2020,
  ///   author = {John Smith},
  ///   title = {On Examples},
  ///   year = {2020}
  /// }
  /// ```
  /// Uses raw fields (not digested), since the goal is to capture
  /// the original BibTeX-flavoured source for the
  /// `\bib@@origbibentry` round-trip.
  pub fn pretty_print(&self) -> String {
    let mut out = format!("@{}{{{}", self.entry_type, self.key);
    if self.raw_fields.is_empty() {
      out.push_str("}\n");
      return out;
    }
    for (k, v) in &self.raw_fields {
      // Skip internal `_*` raw fields (e.g. `_raw_keyvals` added by
      // the amsrefs Phase-2 stub).
      if k.starts_with('_') {
        continue;
      }
      // Match Perl's source reconstruction: each field on its own line,
      // the name right-justified so the `=` aligns — `max(1, 10 - len)`
      // leading spaces (≥1 space even for names ≥10 chars). The entry's
      // closing `}` follows the last value directly (no newline before it),
      // and the whole entry ends with one — Perl `Pre/BibTeX/Entry.pm:60-64`
      // joins the lines and appends `"}\n"`.
      let lead = 10usize.saturating_sub(k.len()).max(1);
      out.push_str(",\n");
      out.push_str(&" ".repeat(lead));
      out.push_str(k);
      out.push_str(" = {");
      out.push_str(v);
      out.push('}');
    }
    out.push_str("}\n");
    out
  }
}

thread_local! {
  /// Map from normalized bibkey (Perl: `NormalizeBibKey(<raw-key>)`)
  /// to the registered entry. Populated by `\bib`'s entry-create
  /// path (Phase 4); read by `current_entry`-based field helpers.
  static BIB_ENTRIES: RefCell<HashMap<String, Rc<RefCell<BibEntry>>>> =
    RefCell::new(HashMap::default());

  /// The normalized key of the entry currently being processed.
  /// Set by the per-entry pipeline at `\bib@entry@<type>@prepare`
  /// time; cleared after `\bib@entry@<type>@complete`.
  static CURRENT_ENTRY_KEY: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Register a fresh `BibEntry` under its normalized key, and set it
/// as the current entry. Returns an `Rc<RefCell<...>>` so callers
/// can hold a handle while the registry retains its copy.
///
/// Perl roughly: `AssignValue('BIBENTRY@'.NormalizeBibKey($key),
/// $entry, 'global'); AssignValue('current_bib_entry', $entry,...)`.
pub fn register_entry(key: &str, entry: BibEntry) -> Rc<RefCell<BibEntry>> {
  use latexml_core::common::cleaners::normalize_bib_key;
  let normkey = normalize_bib_key(key);
  let cell = Rc::new(RefCell::new(entry));
  BIB_ENTRIES.with(|m| {
    m.borrow_mut().insert(normkey.clone(), cell.clone());
  });
  CURRENT_ENTRY_KEY.with(|k| *k.borrow_mut() = Some(normkey));
  cell
}

/// Switch the "current" pointer to a previously-registered entry.
/// Returns `false` if `key` isn't registered.
pub fn set_current_entry(key: &str) -> bool {
  use latexml_core::common::cleaners::normalize_bib_key;
  let normkey = normalize_bib_key(key);
  let exists = BIB_ENTRIES.with(|m| m.borrow().contains_key(&normkey));
  if exists {
    CURRENT_ENTRY_KEY.with(|k| *k.borrow_mut() = Some(normkey));
  }
  exists
}

/// Clear the "current" pointer. Called at entry-complete time so a
/// stray `currentBibEntry()` outside a `\bib{...}` block returns
/// `None` instead of leaking the previous entry.
pub fn clear_current_entry() { CURRENT_ENTRY_KEY.with(|k| *k.borrow_mut() = None); }

/// Perl: `currentBibEntry()` — return a handle to the entry being
/// processed, or `None` if not inside a `\bib{...}` block.
pub fn current_entry() -> Option<Rc<RefCell<BibEntry>>> {
  CURRENT_ENTRY_KEY.with(|k| {
    let key = k.borrow();
    let key_ref = key.as_deref()?;
    BIB_ENTRIES.with(|m| m.borrow().get(key_ref).cloned())
  })
}

/// Perl `currentBibKey()` (`BibTeX.pool.ltxml:192`) — return the
/// normalized key of the entry currently being processed, or `None`
/// if not inside a `\bib{...}` block.
///
/// Divergence B1 (see `docs/archive/BIBTEX_PORT_PLAN_2026-06-20.md`): Perl stores this
/// as a State Value `CURRENT@BIBKEY` (group-scoped via Perl
/// `\bgroup`/`\egroup`); Rust stores it as a thread-local, which
/// does NOT auto-pop on group exit. `\bibentry@prepare` runs the
/// preparers in a group as Perl L126-132 does, and the key stays set after
/// its `\egroup`: latent, since `\bibentry@create`'s `{bib@entry}` sets it
/// again and entries never nest.
pub fn current_bib_key() -> Option<String> { CURRENT_ENTRY_KEY.with(|k| k.borrow().clone()) }

/// Look up a *registered* entry by raw (un-normalized) key. Perl
/// equivalent: `LookupValue('BIBENTRY@'.NormalizeBibKey($k))`. Used
/// by `\bib@@field`'s crossref path (`\bib@entry@default@prepare`
/// pulls listed fields from the crossref'd parent).
pub fn lookup_entry(key: &str) -> Option<Rc<RefCell<BibEntry>>> {
  use latexml_core::common::cleaners::normalize_bib_key;
  let normkey = normalize_bib_key(key);
  BIB_ENTRIES.with(|m| m.borrow().get(&normkey).cloned())
}

/// Resolve an entry type through its alias: `\bib@entry@<type>@alias`, when
/// defined, expands to the type the entry is processed as (Perl L119-122,
/// L139-142). Most aliases are pure-text macros ("thesis"), so one expansion
/// is enough.
pub fn resolve_entry_type(origtype: &str) -> Result<String> {
  let alias_tok = T_CS!(format!("\\bib@entry@{origtype}@alias").as_str());
  Ok(match lookup_definition(&alias_tok)? {
    Some(_) => match do_expand(alias_tok) {
      Ok(toks) => toks.to_string(),
      Err(_) => origtype.to_string(),
    },
    None => origtype.to_string(),
  })
}

/// The defined `\bib@entry@<type>@<phase>` hooks for `phase` "prepare" or
/// "complete", in Perl's order: the resolved type, the original type when an
/// alias changed it, then `default` (Perl L127-130, L158-164).
fn entry_hooks(resolved_type: &str, origtype: &str, phase: &str) -> Result<Vec<String>> {
  let mut types = vec![resolved_type];
  if origtype != resolved_type {
    types.push(origtype);
  }
  types.push("default");
  let mut defined = Vec::new();
  for t in types {
    let cs_name = format!("\\bib@entry@{t}@{phase}");
    if lookup_definition(&T_CS!(cs_name.as_str()))?.is_some() {
      defined.push(cs_name);
    }
  }
  Ok(defined)
}

/// Perl: `currentBibEntryField('fieldname')` — get the *processed*
/// value of a field on the current entry.
///
/// Falls back to the raw source field, and that fallback is what makes this
/// function work at all: Perl's `Pre::BibTeX::Entry` is built with BOTH lists
/// populated (for amsrefs, `new(…, [@fields], [@fields])` passes the *same*
/// list twice), whereas here [`BibEntry::add_field`] is only ever called by
/// [`copy_crossref_fields`] — so outside a `crossref` the `fields` store is
/// EMPTY and an unguarded `get_field` returned `None` for every field that
/// exists. That silently disabled every caller which asks Perl's question:
/// `\bib@synthesize@mr`/`@zbl` never emitted a MathReview/ZentralBlatt link,
/// and `\bib@field@default@year`'s "is `date` already set?" guard never fired,
/// so an entry with both emitted a duplicate `<ltx:bib-date>`.
///
/// Perl's `getField` yields the field's STRING; callers that need the source
/// text verbatim (e.g. `\bib@field@unknownasdata`) should therefore prefer
/// [`current_entry_raw_field`] — tokenizing here is lossy in one direction, in
/// Text for an `ltx:bib-extract` field, read from the entry's stored field
/// rather than from the macro argument.
///
/// Perl's own idiom for a `Verbatim`-read field — `\bib@field@default@default
/// Verbatim Verbatim` -> `\bib@field@unknownasdata{#1}`, whose comment reads
/// "IGNORE the tokenized data" (`BibTeX.pool.ltxml` L346) — is to consume the
/// value verbatim so it cannot be interpreted, then recover it from
/// `currentBibEntryField` at construction time. The verbatim token form is a
/// dead end: it does not survive into a macro expansion body (measured — `#1`
/// substitutes to nothing, leaving `\bib@@field`'s `Digested` slot empty, which
/// opens `ltx:bib-extract` and never closes it: 203 errors on 2605.00184 as
/// every later field nests inside).
///
/// Raw-first, same as [`bib@field@unknownasdata`](install_bibtex_definitions)
/// and for the same reason: a Tokens round-trip eats the space that terminates
/// a control word.
fn bib_extract_text(field: &str) -> String {
  current_entry_raw_field(field)
    .or_else(|| current_entry_field(field).map(|t| t.to_string()))
    .unwrap_or_default()
}

/// The TeX specials that a `.bib` field can only have meant literally, and whose
/// escape is simply `\` + the character.
///
/// Not `~` — a tie is plausible in a name. `^` belongs to the same authorized
/// set but is NOT here, because `\^` is the circumflex accent and not an escaped
/// caret; it gets its own arm and [`BIB_DATA_CARET`].
const BIB_DATA_SPECIALS: [char; 4] = ['_', '&', '#', '%'];

/// The escape for a bare `^`, which cannot be spelled `\` + the character.
///
/// `^` is `_`'s twin in this flow — both are TeX scripting characters, both are
/// plain data to `bibtex(1)` (its lexer gives neither any meaning inside an
/// entry), and both raise "Script … can only appear in math mode" once outside
/// math. So the DATA-regime rule that covers `_` covers `^` on the same ground.
///
/// The escape spelling is where the symmetry stops, and it is a silent trap:
/// `\_` is the underscore text command, but `\^` is the **circumflex accent**,
/// so the generic `\` + character arm would turn `\Dbar okovi^c` into a "ĉ" and
/// `^o` into "ô" — a wrong glyph rather than a diagnostic. `\textasciicircum` is
/// the actual caret; the braces are load-bearing, so a following letter is not
/// absorbed as the control word's continuation.
const BIB_DATA_CARET: &str = "\\textasciicircum{}";

/// The `.bib`-data -> TeX-source boundary: escape the specials a `.bst` would
/// have escaped, so the synthesized entry line is valid TeX.
///
/// Real BibTeX has TWO regimes and latexml-oxide collapses them into one pass.
/// In the DATA regime (`.bib` read by `bibtex(1)`) a field's bytes are data:
/// `%` is not a comment, `&` is not an alignment tab, `_` is not a subscript,
/// `^` is not a superscript, `#` is not a parameter. Only in the TeX regime (the `.bbl` read by
/// `pdflatex`) do those catcodes exist — and what lands in the `.bbl` is
/// whatever the `.bst` chose to write. We read `.bib` directly, with no `.bst`
/// in the loop, so we are the component that decides what reaches the
/// tokenizer, and the author's intent for a bare `&` in `AT&T` is plainly the
/// character. Escaping here — emitting what a careful `.bst` author would have
/// written — is "be bibtex first, then be pdflatex on the `.bbl` you just
/// synthesized". OXIDIZED_DESIGN #74.
///
/// Escaping at the boundary rather than neutralizing catcodes during digestion
/// is what keeps the TeX regime intact **by construction**: `\emph{…}`,
/// `{\v S}pakov` and `$x_1+x_2$` are already valid TeX and simply pass through.
/// Two hazards, both guarded by
/// `06_cluster_bibliography::bib_field_specials_are_data_not_tex`:
///
/// * **Math.** `_`/`^` inside `$…$` are a real subscript and superscript, so
///   math spans are skipped. `$` toggles, `$$` opening a display that a `$$`
///   closes ([`display_closes`]); `\(`/`\[` open and `\)`/`\]` close.
/// * **Idempotency.** Most `.bib` files already write `\&`, `\%`, `\_`,
///   `\textasciicircum`. A backslash therefore consumes the next character as a
///   pair and neither is re-examined, so `\&` stays `\&` and `\^{}` stays
///   `\^{}`; a control WORD is copied whole, so `\textasciicircum` survives. The
///   tricky case falls out of the same rule: in `\\&` the `\\` is consumed as
///   one pair, leaving a genuinely bare `&` that IS escaped.
///
/// An UNMATCHED `$` is data too, and gets the same treatment — see
/// [`demote_unmatched_dollars`].
pub(crate) fn escape_bib_data_specials(value: &str) -> String { scan_bib_data(value, false).text }

/// [`escape_bib_data_specials`]'s text with what was found on the way. `read_once`: the value goes to TeX as text, so
/// its `\verb` reads its own argument; a title or name is tokenized first.
fn scan_bib_data(value: &str, read_once: bool) -> BibDataScan {
  // Pass 1 measures the `$` toggles; pass 2 emits, demoting the ones that
  // cannot be math delimiters. Running the same scanner twice, rather than
  // writing a second one, is what keeps the (subtle) skip rules in one place.
  // A `.bib`'s field only (`BIB_FIELD_DATA`): a biber `.bbl` is document text pdflatex reads, and keeps TeX's reading,
  // its fields followed by what the style puts there (`bib_field_tail`).
  let lenient = lookup_value(BIB_FIELD_DATA).is_some();
  let scan = |value: &str| {
    let demote =
      demote_unmatched_dollars(&scan_bib_data_specials(value, &[], lenient, read_once).toggles);
    scan_bib_data_specials(value, &demote, lenient, read_once)
  };
  let scan = match scan(value) {
    broken if broken.unbalanced => BibDataScan {
      unbalanced: true,
      ..scan(&field_bounds::mend_escaped_braces(value))
    },
    whole => whole,
  };
  // Once per entry and value: `\bib@@title` escapes the title, recased, again after `\ProcessBibTeXEntry` did.
  let key = current_bib_key().unwrap_or_default();
  let seen = s!("lx@bib@undisplayed {key} {}", value.to_ascii_lowercase());
  if scan.undisplayed && lookup_value(&seen).is_none() {
    assign_value(&seen, true, Scope::Global);
    Warn!(
      "expected",
      "$$",
      s!(
        "Display math should end with $$ in a field of bibliography entry '{key}'; the $$ is read as an empty formula"
      )
    );
  }
  scan
}

/// Does the `$$` just read (`chars` after it) open a display TeX closes, its next `$` doubled? A Google Scholar title's
/// `$$$\backslash$Lambda $$` or `$$\backslash$alpha $` does not: TeX errs "Display math should end with $$" (tex.web
/// §1197) and the display swallows the field (2605.03831, 2605.00125; OXIDIZED_DESIGN_DIVERGENCES #1335).
fn display_closes(chars: &std::iter::Peekable<std::str::Chars>) -> bool {
  let mut rest = chars.clone();
  while let Some(c) = rest.next() {
    match c {
      '\\' => {
        rest.next();
      },
      '$' => return rest.peek() == Some(&'$'),
      _ => {},
    }
  }
  false
}

/// A `$` that never finds its partner cannot be a math shift — it is a currency
/// sign the author typed, and `\$` is what a careful `.bst` would have written.
///
/// Without this, one stray `$` opens an inline-math group that swallows the rest
/// of the entry AND every entry after it: the `.bib` is one digestion, so the
/// leak crosses `\end{bib@entry}` and every following element lands inside
/// `<ltx:XMath>` — `<ltx:bib-organization> isn't allowed in <ltx:XMath>`, ~100
/// times, tripping the 100-error cap and taking the document Fatal. Witness
/// 2605.00166 (`annote = {... costs ... of the order of $10 million ...}`, a
/// literal currency dollar): 0 errors before, 103 and a Fatal after.
///
/// SURPASS-PERL, and deliberately: same-host Perl cascades identically here
/// (`latexmlc` on 2605.00166 — 102 errors, `Fatal:too_many_errors:100`, rc=1),
/// because `\bibentry@create` interpolates the field raw into a fresh Mouth
/// (`BibTeX.pool.ltxml` L155-166) with no escaping of any kind. Perl only
/// balances `$` in `\bib@@title`, where it raises `expected:$` and DELETES the
/// stray (L324-330) — so upstream already agrees an unmatched `$` is not math;
/// it just applies that judgement to one field and drops the character instead
/// of keeping it. Nothing is suppressed here: this removes the CAUSE of the
/// cascade, so the ~100 `malformed:` errors are gone because the entry is now
/// well-formed, not because they stopped being reported. It costs no fidelity
/// against `pdflatex` either — a real `.bst` never emits `annote`, so the
/// character only reaches a tokenizer because we read the `.bib` directly.
/// OXIDIZED_DESIGN #79.
///
/// `toggles[i]` says whether the i-th `$` toggle is immediately followed by an
/// ASCII digit. With pure toggling an even count is always balanced, so only an
/// odd count has an unmatched member. Which one to demote is a judgement call,
/// and "followed by a digit" is the tell that settles the common cases:
///
/// * `of the order of $10 million` — the lone toggle is currency. Demote it.
/// * `$x$ costs $10` — demoting the digit one leaves `$x$` intact as math.
/// * `costs $10 and $x$` — likewise, and note the *last* toggle would have been
///   the wrong pick here.
/// * `$1 and $2 and $3` — all three are currency; demoting all three balances.
/// * No digit anywhere: fall back to the last toggle, which is the unmatched one
///   under pure toggling.
fn demote_unmatched_dollars(toggles: &[bool]) -> Vec<usize> {
  if toggles.len().is_multiple_of(2) {
    return Vec::new(); // balanced — every `$` has a partner
  }
  let mut demote: Vec<usize> = (0..toggles.len()).filter(|&i| toggles[i]).collect();
  // Still odd (no digit tell, or an even number of them): the trailing toggle
  // is the one left without a partner.
  if !(toggles.len() - demote.len()).is_multiple_of(2)
    && let Some(last) = (0..toggles.len()).rev().find(|i| !demote.contains(i))
  {
    demote.push(last);
  }
  demote
}

/// The shared scanner behind [`escape_bib_data_specials`].
///
/// Toggles whose ordinal is in `demote` are emitted as the literal `\$` and do
/// NOT flip math mode. A `lenient` (`.bib`) value comes out balanced for TeX
/// ([`field_bounds::mend_escaped_braces`] first): a `}` too many goes (tex.web
/// §1068), a missing one is added at the end, and a last single `\` goes, for it
/// would escape the `}` we write after the value (2604.18778).
fn scan_bib_data_specials(
  value: &str,
  demote: &[usize],
  lenient: bool,
  read_once: bool,
) -> BibDataScan {
  let mut undisplayed = false;
  let mut depth = 0usize;
  let mut unbalanced = false;
  let mut out = String::with_capacity(value.len() + 8);
  let mut toggles: Vec<bool> = Vec::new();
  let mut chars = value.chars().peekable();
  let mut in_math = false;
  // Whether the currently-open math span was opened by a `$$` pair, so that
  // only such a span is closed by a pair (TeX's own rule).
  let mut math_is_display = false;
  while let Some(c) = chars.next() {
    match c {
      '\\' => {
        out.push('\\');
        match chars.peek() {
          // A control WORD. Copy it whole (the terminating space is emitted by
          // the next iteration, so `\ndash 693` keeps its space), then — if it
          // reads its own argument verbatim — copy that argument untouched too.
          Some(n) if n.is_alphabetic() => {
            let mut word = String::new();
            while let Some(&n) = chars.peek() {
              if !n.is_alphabetic() {
                break;
              }
              word.push(n);
              chars.next();
            }
            out.push_str(&word);
            if VERBATIM_ARG_COMMANDS.contains(&word.as_str()) {
              copy_balanced_group(&mut chars, &mut out);
            } else if read_once && word == "verb" {
              copy_verb_argument(&mut chars, &mut out);
            }
          },
          // A control SYMBOL. Copy the pair. This one arm is the whole of the
          // idempotency rule (`\&` stays `\&`) AND of "leave `\` alone" — and
          // it is what makes the tricky `\\&` case fall out for free: `\\` is
          // consumed here as one pair, leaving a genuinely bare `&` to escape.
          Some(_) => {
            let n = chars.next().unwrap_or('\\');
            out.push(n);
            match n {
              '(' | '[' => in_math = true,
              ')' | ']' => in_math = false,
              _ => {},
            }
          },
          None if lenient => {
            unbalanced = true;
            out.pop();
          },
          None => {},
        }
      },
      '$' => {
        // Display-ness is decided when math OPENS, exactly as TeX decides it:
        // `$$` in text is one display shift, but while math is already open the
        // first `$` CLOSES it and the next opens the following span. So
        // `$x$$y$` is two ADJACENT inline formulas — pdflatex on a `\bibitem`
        // carrying it renders "a xy b" with no error — and only a pair that
        // opened as a display is closed by a pair.
        //
        // BALANCE, though, is counted per `$` CHARACTER, as Perl's restricted
        // horizontal `bib@entry` digests it (`TeX_Math.pool.ltxml` L64-67), where
        // every character toggles; a display pair is two. Counting a display pair as ONE toggle made `$x$$y$` look
        // odd, and the odd-count balancer then demoted a REAL math shift to
        // `\$`, leaving math open to the end of the entry. That leak crosses
        // `\end{bib@entry}`, lands every later element in `<ltx:XMath>` and
        // trips the 100-error cap: 66 of the 69 `bibliography:convert` papers
        // in the 2605+2606 sandboxes, all from exporter mangles like
        // `$\{$Multi-Turn$\}$$\{$LLM$\}$` (Google Scholar) or
        // `${\mathrm{La}}_{2}$${\mathrm{CuO}}_{4}$` (APS). Witnesses 2605.01115,
        // 2605.00125, 2605.03129, 2605.27979; audit
        // `docs/parity/BIB_ABSENCE_AUDIT_2026-07-29.md` family F1.
        let doubled = if in_math {
          math_is_display && chars.peek() == Some(&'$')
        } else {
          chars.peek() == Some(&'$')
        };
        // A `$$` whose display TeX never closes is read as Perl's restricted horizontal reads it, two toggles: an
        // empty formula, its `{}` keeping the `$$` from opening a display when digested ([`display_closes`]).
        let doubled = doubled && {
          let mut after = chars.clone();
          after.next();
          in_math || !lenient || display_closes(&after) || {
            undisplayed = true;
            false
          }
        };
        if doubled {
          chars.next();
        }
        // One toggle entry per `$` character. The interior of a pair can never
        // be the digit tell — the character after it is the other `$`.
        let first = toggles.len();
        if doubled {
          toggles.push(false);
        }
        toggles.push(chars.peek().is_some_and(char::is_ascii_digit));
        let live = (first..toggles.len())
          .filter(|o| !demote.contains(o))
          .count();
        for ordinal in first..toggles.len() {
          // Demoted: data, not a math shift — emit the character and stay in
          // whatever mode we were in.
          out.push_str(if demote.contains(&ordinal) {
            "\\$"
          } else {
            "$"
          });
        }
        if !in_math && !doubled && chars.peek() == Some(&'$') && !demote.contains(&first) {
          out.push_str("{}");
        }
        // A live pair is one display shift; otherwise each live character is
        // its own toggle, so an even number of them cancels out.
        if if doubled { live == 2 } else { live == 1 } {
          if !in_math {
            math_is_display = doubled;
          }
          in_math = !in_math;
        }
      },
      '}' if lenient && depth == 0 => unbalanced = true,
      '{' | '}' => {
        depth = if c == '{' {
          depth + 1
        } else {
          depth.saturating_sub(1)
        };
        out.push(c);
      },
      // Before the generic arm, and deliberately: `\^` is the circumflex
      // accent, so the generic `\` + character escape would render `^o` as "ô".
      // See [`BIB_DATA_CARET`].
      '^' if !in_math => out.push_str(BIB_DATA_CARET),
      _ if !in_math && BIB_DATA_SPECIALS.contains(&c) => {
        out.push('\\');
        out.push(c);
      },
      _ => out.push(c),
    }
  }
  if lenient && depth > 0 {
    unbalanced = true;
    out.extend(std::iter::repeat_n('}', depth));
  }
  BibDataScan {
    text: out,
    toggles,
    undisplayed,
    unbalanced,
  }
}

/// What [`scan_bib_data_specials`] made of a value.
struct BibDataScan {
  text:        String,
  /// Per `$` toggle in order, whether an ASCII digit follows it at once.
  toggles:     Vec<bool>,
  /// A `$$` was read as an empty formula ([`display_closes`]).
  undisplayed: bool,
  /// The value's braces did not balance for TeX, or it ended in a single `\`; `text` is mended.
  unbalanced:  bool,
}

/// Copy `\verb`'s argument through untouched: a `*` or none, then all from one character to its next (latex.ltx
/// `\@sverb`). `\verb+er_edge+` printed `er\_edge` (2603.12241, 2603.26926, 2604.23751).
fn copy_verb_argument(chars: &mut std::iter::Peekable<std::str::Chars>, out: &mut String) {
  if let Some(star) = chars.next_if_eq(&'*') {
    out.push(star);
  }
  // (an unclosed `\verb` takes no argument: the rest of the value is read as data)
  let Some(&delimiter) = chars.peek() else {
    return;
  };
  if chars.clone().skip(1).any(|c| c == delimiter) {
    out.extend(chars.next());
    out.extend(chars.by_ref().take_while(|&c| c != delimiter));
    out.push(delimiter);
  }
}

/// Control words that read their own next argument as DATA, so the escaper must
/// leave that argument alone.
///
/// url.sty's `\url`/`\nolinkurl`/`\path` take a Verbatim argument and `\href`
/// takes a Semiverbatim URL — a percent-encoded `%20` inside one is not a
/// comment and must not become `\%`, which would land a literal backslash in
/// the href. `howpublished = {\url{http://x.org/a%20b}}` is the measured case
/// (`docs/parity/BIBLIOGRAPHY_WORKLIST.md` records it as a working probe, and
/// blind escaping regressed it). Only ONE group is skipped, so `\href`'s second
/// argument — real prose — is still escaped.
const VERBATIM_ARG_COMMANDS: [&str; 5] = ["url", "nolinkurl", "path", "href", "doi"];

/// Copy one balanced `{...}` group through untouched, leading spaces included.
/// A no-op when the next non-space character is not `{`.
fn copy_balanced_group(chars: &mut std::iter::Peekable<std::str::Chars>, out: &mut String) {
  let mut pending = String::new();
  while let Some(&c) = chars.peek() {
    if c == ' ' {
      pending.push(c);
      chars.next();
    } else {
      break;
    }
  }
  if chars.peek() != Some(&'{') {
    out.push_str(&pending);
    return;
  }
  out.push_str(&pending);
  out.push('{');
  chars.next();
  let mut depth = 1usize;
  for c in chars.by_ref() {
    out.push(c);
    match c {
      '{' => depth += 1,
      '}' => {
        depth -= 1;
        if depth == 0 {
          break;
        }
      },
      _ => {},
    }
  }
}

/// The field value to write into the synthesized entry line for `handler`.
///
/// A handler that declares a `Verbatim`/`Semiverbatim` first parameter reads the
/// field's characters itself, under its own catcode table, and hands them on as
/// a string — a `url` href, a `doi` id. Escaping those would put a literal
/// backslash in the value, so they are passed through raw. Perl declares
/// exactly which fields those are (`BibTeX.pool.ltxml` L740 `url` **Verbatim**,
/// L684/L750-783 `crossref`/`doi`/`isbn`/`issn`/`lccn`/`pii` **Semiverbatim**),
/// and this reads that declaration back off the definition instead of keeping a
/// second copy of the list that could drift from it. A field read as TeX ends in `tail` ([`bib_field_tail`]).
fn bib_field_source(
  key: &str,
  field: &str,
  value: &str,
  tail: &str,
  handler: &Rc<dyn Definition>,
) -> Result<String> {
  let first = handler
    .get_parameters()
    .and_then(|params| params.get_parameters().first());
  Ok(match first {
    Some(p) if reads_field_raw(p) && with(p.name, |name| name != "Verbatim") => {
      identifier_in_markup(identifier_data(&raw_field_data(key, field, value)))?
    },
    Some(p) if reads_field_raw(p) && uses_field(handler) => {
      url_in_markup(raw_field_data(key, field, value))?
    },
    Some(p) if reads_field_raw(p) => value.to_string(),
    _ => {
      let scan = scan_bib_data(value, true);
      if scan.unbalanced {
        field_bounds::warn_unbalanced(key, field, value);
      }
      scan.text + tail
    },
  })
}

/// Registers the command (letters only: the entry's mouth reads `@` as other) that a style's format of `field` puts
/// behind the value in a `.bbl`, for entries of `entry_type` or, as `default`, of every type.
pub fn set_bib_field_tail(entry_type: &str, field: &str, command: &str) {
  let key = s!("bib@field@tail@{entry_type}@{field}");
  assign_value(&key, Stored::String(pin(command)), Scope::Global);
}

/// What follows the value of `field` where the style prints it, never the `}` of our own argument: a macro that ends the
/// value takes it as its argument (2310.03011, 2104.10698). Empty in a `.bib`, whose fields are data.
fn bib_field_tail(entry_type: &str, field: &str) -> String {
  if lookup_value(BIB_FIELD_DATA).is_some() {
    return String::new();
  }
  [entry_type, "default"]
    .iter()
    .find_map(
      |of| match lookup_value(&s!("bib@field@tail@{of}@{field}")) {
        Some(Stored::String(command)) => Some(to_string(command)),
        _ => None,
      },
    )
    .unwrap_or_default()
}

/// Does `handler` digest the field it reads — a constructor, or a macro whose expansion holds its parameter — rather
/// than drop it, as `\bib@field@default@abstract`'s `\bib@field@extract{abstract}` does (it stores the entry's raw
/// value, biblatex.sty:7871; a C1 control there is stored text, perfect_kernel_batchencurl)?
fn uses_field(handler: &Rc<dyn Definition>) -> bool {
  match handler.get_expansion() {
    Some(ExpansionBody::Tokens(body)) => body
      .substitution_plan()
      .iter()
      .any(|piece| matches!(piece, BodyPiece::Parameter(1..))),
    _ => true,
  }
}

/// A field read and digested as data (`Verbatim`/`Semiverbatim`, [`bib_field_source`]) without its control characters
/// (Unicode Cc: C0, DEL — pdflatex's catcode-15 invalid character — and C1) but tab, LF and CR, one Warning for the
/// field: with inputenc they are active error characters (utf8.def:164-170; a form feed reads as `\par`), and LaTeXML
/// digests fields the `.bst` may never print — a `doi` holding U+0002 that TeX never reads (2606.13031). XML 1.0 cannot
/// carry C0 either. A field read as TeX is untouched (OXIDIZED_DESIGN #1177).
fn raw_field_data(key: &str, field: &str, value: &str) -> String {
  let Some(first) = value.chars().find(|&c| is_dropped_control(c)) else {
    return value.to_string();
  };
  warn_dropped_control(
    &s!("The {field} field of the bibliography entry {key}"),
    first,
  );
  value.chars().filter(|&c| !is_dropped_control(c)).collect()
}

/// A control character bibliography data drops where TeX may never print it (`raw_field_data`; natbib's
/// `\bibitem[...]` label): Unicode Cc but tab, LF and CR.
pub fn is_dropped_control(c: char) -> bool { c.is_control() && !matches!(c, '\t' | '\n' | '\r') }

/// The one Warning for bibliography data (`what`: "The doi field of the bibliography entry k") whose control
/// characters were dropped, `first` the first of them.
pub fn warn_dropped_control(what: &str, first: char) {
  Warn!(
    "unexpected",
    s!("U+{:04X}", u32::from(first)),
    s!(
      "{what} holds the control character U+{:04X}, dropped",
      u32::from(first)
    )
  );
}

/// Whether `p` consumes its argument's characters as data rather than as TeX.
///
/// Both halves are needed, and the asymmetry is a trap worth naming: only
/// `Semiverbatim` sets the `semiverbatim` DESCRIPTOR field; `Verbatim` calls
/// `begin_semiverbatim(Some(&['%', '\\']))` inside its reader closure instead
/// and leaves the descriptor empty (`base_parameter_types.rs`). Testing the
/// descriptor alone therefore silently misses `url` — measured, it put a
/// literal `\%` in a `url` href. `Parameter::name` is the declared type name
/// (it is explicitly preserved when a descriptor is merged in), so it is the
/// reliable half for `Verbatim`.
fn reads_field_raw(p: &Parameter) -> bool {
  p.semiverbatim.is_some()
    || with(p.name, |name| {
      matches!(name, "Verbatim" | "Semiverbatim" | "OptionalSemiverbatim")
    })
}

/// that a control word's terminating space is consumed (`\ndash 693`).
pub fn current_entry_field(name: &str) -> Option<Tokens> {
  let entry = current_entry()?;
  let entry = entry.borrow();
  if entry.get_raw_field(name).is_some_and(is_blank_field) {
    return None;
  }
  if let Some(tokens) = entry.get_field(name) {
    return Some(tokens.clone());
  }
  // `assembled`: a *raw* field is the .bib source text verbatim, straight off
  // the BibTeX lexer — never a flattened `Tokens`, so no control word can have
  // been welded to what follows it.
  entry
    .get_raw_field(name)
    .map(|raw| tokenize_bib_field(TeXString::assembled(raw.to_string())))
}

/// Does a field say nothing (BibTeX's `empty$`, a false value in Perl's tests)? `type = {}` prints as no `type` at all.
fn is_blank_field(value: &str) -> bool { value.trim().is_empty() }

/// `Tokenize!` for a string that came out of the BibTeX lexer.
///
/// The standard catcode table, as Perl's `Tokenize` uses — except that `%`, `&`
/// and `#` are ordinary characters. BibTeX has no comment syntax inside an entry
/// (`Pre::BibTeX` only skips `%` in the junk BETWEEN entries), no alignment and
/// no parameters, so all three are data; under catcode 14 a `%` comments out the
/// rest of the string and takes any brace still open with it, under catcode 4 an
/// `&` is a stray alignment tab, and under catcode 6 a `#` reaches the Stomach as
/// a parameter. Witnesses 2605.02131 (a percent-encoded URL in a `title`'s
/// `\href`, 24 `malformed:ltx:bibentry`) and 2605.01936
/// (`publisher = {Taylor & Francis}` and six more, 7 `unexpected:&`).
///
/// **Treatment 1 of `OXIDIZED_DESIGN #74`** — the same rule the per-entry Mouth
/// applies (see `\ProcessBibTeXEntry` below); it has to be repeated here because
/// the handlers that re-read a raw field — `\bib@@title` recasing, name
/// splitting, date/pages/MR/Zbl assembly — build their tokens from the stored
/// string and never go through that mouth.
///
/// `_` and `^` are NOT in this set: a catcode is fixed at tokenization, before
/// anything knows whether it is inside `$…$`, and a sub/superscript in a title's
/// math is legitimate TeX. Both are handled by treatment 2
/// ([`bib_tex_tokens`]) instead, which is the only one of the two that can be
/// math-aware.
fn tokenize_bib_field(text: impl Into<TeXString>) -> Tokens { mouth::tokenize_bib_literal(text) }

/// Both treatments, for a raw `.bib` string that is about to become TeX tokens.
///
/// Treatment 2 (`escape_bib_data_specials`) makes the data valid TeX — it is the
/// only one of the two that can be math-aware, so it is what covers `_` and `^`;
/// then treatment 1 ([`tokenize_bib_field`]) reads the result with `% & #` still inert,
/// covering whatever the escaper deliberately left alone (the inside of a
/// `\url{…}`).
///
/// Every site that re-reads a RAW field and hands it to the tokenizer uses this:
/// `\bib@@title`, `\bib@@pages`, name splitting, date assembly, MR/Zbl. They are
/// listed explicitly in `BIBLIOGRAPHY_WORKLIST.md` — "any change here must cover
/// all three, plus the name-, date- and MR/Zbl-assembly sites that share that
/// path". Escaping is idempotent, so a value already escaped upstream (a recased
/// title) is unharmed by passing through again.
///
/// The `impl Into<TeXString>` is the guard, and this is the site that has needed
/// it: a caller must hand over either a raw `.bib` string (`TeXString::assembled`
/// — lexer output, never a flattened `Tokens`) or a reverted token list
/// ([`Tokens::untex_string`]). A bare `Tokens::to_string()` no longer compiles
/// here, which is what made `MRREVIEWER = {Fran\c cois\ Digne}` come back as
/// `undefined:\ccois`. See [`latexml_core::tokens::TeXString`].
fn bib_tex_tokens(text: impl Into<TeXString>) -> Tokens {
  // `escape_bib_data_specials` is a TeX-preserving transform of TeX-valid input,
  // so re-asserting `assembled` over its output carries the caller's assertion
  // through rather than laundering a new one.
  let text = text.into();
  tokenize_bib_field(TeXString::assembled(escape_bib_data_specials(
    text.as_str(),
  )))
}

/// Collapse an HTML-escaped ampersand — `&amp;` — back to the single `&` the
/// author wrote, in whichever of its three spellings a `.bib` export used.
///
/// This is a DOUBLE escape, not a TeX construct: a reference manager rendered
/// the field to HTML (`&` -> `&amp;`), then a second pass TeX-escaped the
/// ampersand of that entity, so the file carries `\&amp;` / `{\&}amp;` /
/// `&amp;` where the source said `&`. TeX has no idea: `\&` produces the glyph
/// and `amp;` is four more ordinary characters, so the entry renders
/// "Computer Engineering, &amp; Applied Computing". pdflatex prints exactly the
/// same thing — this is not a parity gap in either direction, it is an input
/// corruption that only the `.bib` reader is positioned to undo, and we read
/// `.bib` directly (see OXIDIZED_DESIGN #73's framing of that position).
///
/// Distinct from a BARE `&`, which is catcode 4 and is neutralized at the mouth
/// (`tokenize_bib_field` above, `#75`). Decoding here deliberately yields a
/// plain `&` and lets that mechanism give it its catcode, rather than escaping
/// it to `\&` behind the mechanism's back.
///
/// Measured over 6000 arXiv/2605 sources: `\&amp;` in `booktitle` (2605.00833,
/// 2605.01362), in `journal` (2605.00922, 2605.01200, 2605.01224), in `title`
/// (2605.01353 `{{A}}\&amp;{{AS}}`); `{\&}amp;` in `title` (2605.01224 "Shake
/// {\&}amp; Bake"); bare `&amp;` in `publisher` (2605.00859 "European
/// Association of Geoscientists &amp; Engineers") and `journal` (2605.01187).
///
/// Only `amp;` DIRECTLY after an ampersand is touched, so a field that merely
/// contains the letters "amp" is untouched, and a lone `&` is left exactly as
/// it was.
fn undouble_escaped_ampersand(value: &str) -> String {
  if !value.contains("amp;") {
    return value.to_string();
  }
  let mut out = String::with_capacity(value.len());
  let mut rest = value;
  while let Some(i) = rest.find("amp;") {
    let (head, tail) = rest.split_at(i);
    out.push_str(head);
    // `{\&}` first: its last character is `}`, not `&`.
    if !(head.ends_with("{\\&}") || head.ends_with('&')) {
      out.push_str("amp;");
    }
    rest = &tail["amp;".len()..];
  }
  out.push_str(rest);
  out
}

/// Perl: `currentBibEntryRawField('fieldname')` — get the *raw*
/// source string of a field on the current entry.
pub fn current_entry_raw_field(name: &str) -> Option<String> {
  current_entry()?
    .borrow()
    .get_raw_field(name)
    .map(str::to_string)
}

/// `\bib@@names{<role>}` for a biblatex `editora`/`editorb`/`editorc` list, the
/// role read from its `type_field` (`editoratype = {compiler}`), `editor` when
/// unset (biblatex.def:3002). The name list itself follows in the input.
pub fn bib_typed_names(type_field: &str) -> Tokens {
  let role = current_entry_raw_field(type_field)
    .map(|t| t.trim().to_string())
    .filter(|t| !t.is_empty())
    .unwrap_or_else(|| "editor".to_string());
  let mut tokens = vec![T_CS!("\\bib@@names"), T_BEGIN!()];
  tokens.extend(Explode!(&role));
  tokens.push(T_END!());
  Tokens::new(tokens)
}

/// The handlers of biblatex's own field names (biblatex manual §2.2.2), each `\bib@field@<type>@<field>` that
/// files its value in the entry's structure. `declared`: `None` for every field — the biblatex binding's, on both of
/// biblatex's routes (a `.bbl`'s entries, a `.bib` rendered without biber: `\printbibliography` falls back to
/// `\bibliography{…}`, biblatex_sty.rs `\biblatex@printbibliography`) —, else only the fields the document's `.bst`
/// declares in its `ENTRY` list ([`bst_declared_fields`]), which are the fields bibtex(1) passes to the style.
///
/// The classic reader filed them as unprinted `ltx:bib-data`, losing about 7,000 words of reference text in 78
/// manuals of sweep 120 (publisher locations, journal names, access dates, addenda). Rust-only: Perl has no biblatex
/// binding and prints no bibliography without a `.bbl`. Defined for every route (batches 56ie-57), they printed under
/// natbib/BibTeX what the style never prints — "Accessed: 2025-08-15", "Note: ⟨addendum⟩" where plainnat and apsrev4-1
/// declare neither field (arXiv 2602.10008, 2606.11822), and a `journaltitle={\undefinedmacro Jt}` raised
/// `Error:undefined` —, where Perl keeps them as `\bib@field@default@default`'s raw `bib-data`; a style that declares
/// one prints it (ACM-Reference-Format.bst:38 `location`, sn-mathphys.bst and mdpi.bst `urldate`), as
/// here (OXIDIZED_DESIGN_DIVERGENCES #823). Guards `perfect_kernel_batch78i::{natbib_biblatex_only_fields_are_raw_data,
/// biblatex_prints_its_own_fields, bst_declared_biblatex_field_is_printed}`. An entry giving both `journal` and
/// `journaltitle` (or `subtitle` and `titleaddon`) gets both; biber rejects such entries.
pub fn define_biblatex_fields(declared: Option<&FxHashSet<String>>) -> Result<()> {
  let want = |field: &str| declared.is_none_or(|fields| fields.contains(field));
  if want("journaltitle") {
    DefMacro!(
      "\\bib@field@default@journaltitle",
      "\\bib@addto@related{journal}{host}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("location") {
    DefMacro!(
      "\\bib@field@default@location",
      "\\bib@@field{ltx:bib-place}"
    );
    DefMacro!(
      "\\bib@field@inbook@location",
      "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-place}"
    );
    DefMacro!(
      "\\bib@field@incollection@location",
      "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-place}"
    );
  }
  if want("urldate") {
    DefMacro!(
      "\\bib@field@default@urldate",
      "\\bib@@field{ltx:bib-date}[role=accessed]"
    );
  }
  if want("titleaddon") {
    DefMacro!(
      "\\bib@field@default@titleaddon",
      "\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("addendum") {
    DefMacro!(
      "\\bib@field@default@addendum",
      "\\bib@@field{ltx:bib-note}[role=addendum]"
    );
  }
  // biblatex's second-tier fields, which its standard styles print too
  // (standard.bbx:211/260/309/311/578/710; biblatex.def:2999-3017 `byeditorx`,
  // :3173-3185 `booktitle`, :3230-3240 `issue`): unprinted `ltx:bib-data` lost
  // ~305-636 words over 19-31 manuals of sweep 123 (biblatex-chicago
  // cms-trad/dates/notes-sample, biblatex-fiwi ×4, biblatex-apa-test).
  // Rust-only, as above. They keep their place in the entry's structure:
  // - the main title is the multi-volume work, the HOST of a volume: nested in
  //   the part's book (proceedings) host, else the entry's own host;
  if want("maintitle") {
    DefMacro!(
      "\\bib@field@default@maintitle",
      "\\bib@addto@related{mvbook}{host}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("mainsubtitle") {
    DefMacro!(
      "\\bib@field@default@mainsubtitle",
      "\\bib@addto@related{mvbook}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("maintitleaddon") {
    DefMacro!(
      "\\bib@field@default@maintitleaddon",
      "\\bib@addto@related{mvbook}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("maintitle") {
    DefMacro!(
      "\\bib@field@inbook@maintitle",
      "\\bib@addto@related{book}{host}\\bib@addto@related{mvbook}{host}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("mainsubtitle") {
    DefMacro!(
      "\\bib@field@inbook@mainsubtitle",
      "\\bib@addto@related{book}{host}\\bib@addto@related{mvbook}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("maintitleaddon") {
    DefMacro!(
      "\\bib@field@inbook@maintitleaddon",
      "\\bib@addto@related{book}{host}\\bib@addto@related{mvbook}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("maintitle") {
    DefMacro!(
      "\\bib@field@incollection@maintitle",
      "\\bib@addto@related{book}{host}\\bib@addto@related{mvbook}{host}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("mainsubtitle") {
    DefMacro!(
      "\\bib@field@incollection@mainsubtitle",
      "\\bib@addto@related{book}{host}\\bib@addto@related{mvbook}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("maintitleaddon") {
    DefMacro!(
      "\\bib@field@incollection@maintitleaddon",
      "\\bib@addto@related{book}{host}\\bib@addto@related{mvbook}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("maintitle") {
    DefMacro!(
      "\\bib@field@inproceedings@maintitle",
      "\\bib@addto@related{proceedings}{host}\\bib@addto@related{mvproceedings}{host}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("mainsubtitle") {
    DefMacro!(
      "\\bib@field@inproceedings@mainsubtitle",
      "\\bib@addto@related{proceedings}{host}\\bib@addto@related{mvproceedings}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("maintitleaddon") {
    DefMacro!(
      "\\bib@field@inproceedings@maintitleaddon",
      "\\bib@addto@related{proceedings}{host}\\bib@addto@related{mvproceedings}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  // - the book subtitle and addon belong to the host book (proceedings);
  if want("booksubtitle") {
    DefMacro!(
      "\\bib@field@default@booksubtitle",
      "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("booktitleaddon") {
    DefMacro!(
      "\\bib@field@default@booktitleaddon",
      "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("booksubtitle") {
    DefMacro!(
      "\\bib@field@inproceedings@booksubtitle",
      "\\bib@addto@related{proceedings}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("booktitleaddon") {
    DefMacro!(
      "\\bib@field@inproceedings@booktitleaddon",
      "\\bib@addto@related{proceedings}{host}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  // - the issue is a PART of the journal: nested in an article's journal host,
  //   directly in a `@periodical` (which is the journal);
  if want("issuetitle") {
    DefMacro!(
      "\\bib@field@default@issuetitle",
      "\\bib@addto@related{journal}{host}\\bib@addto@related{issue}{part}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("issuesubtitle") {
    DefMacro!(
      "\\bib@field@default@issuesubtitle",
      "\\bib@addto@related{journal}{host}\\bib@addto@related{issue}{part}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("issuetitle") {
    DefMacro!(
      "\\bib@field@periodical@issuetitle",
      "\\bib@addto@related{issue}{part}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("issuesubtitle") {
    DefMacro!(
      "\\bib@field@periodical@issuesubtitle",
      "\\bib@addto@related{issue}{part}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  // - the event (a conference, a performance, a screening) is its own object,
  //   the proceedings' event for an `@inproceedings`;
  if want("eventtitle") {
    DefMacro!(
      "\\bib@field@default@eventtitle",
      "\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("eventtitleaddon") {
    DefMacro!(
      "\\bib@field@default@eventtitleaddon",
      "\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("venue") {
    DefMacro!(
      "\\bib@field@default@venue",
      "\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-place}"
    );
  }
  if want("eventdate") {
    DefMacro!(
      "\\bib@field@default@eventdate",
      "\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-date}"
    );
  }
  if want("eventtitle") {
    DefMacro!(
      "\\bib@field@inproceedings@eventtitle",
      "\\bib@addto@related{proceedings}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("eventtitleaddon") {
    DefMacro!(
      "\\bib@field@inproceedings@eventtitleaddon",
      "\\bib@addto@related{proceedings}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("venue") {
    DefMacro!(
      "\\bib@field@inproceedings@venue",
      "\\bib@addto@related{proceedings}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-place}"
    );
  }
  if want("eventdate") {
    DefMacro!(
      "\\bib@field@inproceedings@eventdate",
      "\\bib@addto@related{proceedings}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-date}"
    );
  }
  // In a part of a book the event nests in the book host too, so the "In" rows
  // (make_bibliography.rs, the `incollection` spec: `ltx:bib-related[@type]/
  // ltx:bib-title`, `ltx:bib-related/ltx:bib-place`) do not print it as the
  // book's title and place before the event rows print it again. (biblatex's
  // standard drivers print an event for `@inproceedings`, `@proceedings` and
  // `@unpublished` only, standard.bbx:311/578/710; sbl.bbx:293 prints the
  // event of an `@incollection`.) Witnesses: biblatex-chicago cms-*-sample;
  // repro index-bib/biblatex_title_units_events (guard
  // `bibliography_names_fields::biblatex_title_units_and_events_print_once`).
  if want("eventtitle") {
    DefMacro!(
      "\\bib@field@incollection@eventtitle",
      "\\bib@addto@related{book}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("eventtitleaddon") {
    DefMacro!(
      "\\bib@field@incollection@eventtitleaddon",
      "\\bib@addto@related{book}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("venue") {
    DefMacro!(
      "\\bib@field@incollection@venue",
      "\\bib@addto@related{book}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-place}"
    );
  }
  if want("eventdate") {
    DefMacro!(
      "\\bib@field@incollection@eventdate",
      "\\bib@addto@related{book}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-date}"
    );
  }
  if want("eventtitle") {
    DefMacro!(
      "\\bib@field@inbook@eventtitle",
      "\\bib@addto@related{book}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-title}"
    );
  }
  if want("eventtitleaddon") {
    DefMacro!(
      "\\bib@field@inbook@eventtitleaddon",
      "\\bib@addto@related{book}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-subtitle}"
    );
  }
  if want("venue") {
    DefMacro!(
      "\\bib@field@inbook@venue",
      "\\bib@addto@related{book}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-place}"
    );
  }
  if want("eventdate") {
    DefMacro!(
      "\\bib@field@inbook@eventdate",
      "\\bib@addto@related{book}{host}\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-date}"
    );
  }
  // - `editora`-`editorc` are name lists whose role is `editor[abc]type`
  //   (`compiler`, `director`, …; biblatex.def:3002 `bytypestrg{editora}{editor}`
  //   defaults it to `editor`).
  if want("editora") {
    DefMacro!("\\bib@field@default@editora", sub[_args] { Ok(bib_typed_names("editoratype")) });
  }
  if want("editorb") {
    DefMacro!("\\bib@field@default@editorb", sub[_args] { Ok(bib_typed_names("editorbtype")) });
  }
  if want("editorc") {
    DefMacro!("\\bib@field@default@editorc", sub[_args] { Ok(bib_typed_names("editorctype")) });
  }
  // biblatex's name for BibTeX's `annote` (biblatex manual §2.2.2 "annotation";
  // `annote` is its alias there): docsurvey's 126 annotated entries were read
  // and dropped (OXIDIZED_DESIGN_DIVERGENCES #289).
  if want("annotation") {
    DefMacro!(
      "\\bib@field@default@annotation",
      "\\bib@@field{ltx:bib-note}[role=annotation]"
    );
  }
  Ok(())
}

/// The fields the document's bibliography style declares (`\bibliographystyle{<style>}`, the `BIBSTYLE` value): the
/// `ENTRY { … }` field list of `<style>.bst`, lowercased, which is what bibtex(1) copies from a `.bib` entry for the
/// style to print. `None` without a style or a `.bst` on the search path.
pub fn bst_declared_fields() -> Option<FxHashSet<String>> {
  Some(bst::find_style(&lookup_string("BIBSTYLE"))?.declared_fields())
}

/// Perl: `copyCrossrefFields(@fields)` — for each named field, if
/// the current entry doesn't already have it but its crossref'd
/// parent does, copy the value over (processed and raw paths). The
/// crossref field itself is read from `current_entry().get_field`.
pub fn copy_crossref_fields(fields: &[&str]) {
  let Some(current) = current_entry() else {
    return;
  };
  // Get the crossref target's raw key; if no crossref, nothing to do.
  let xref_key = current
    .borrow()
    .get_raw_field("crossref")
    .map(str::to_string);
  let Some(xref_key) = xref_key else {
    return;
  };
  let Some(parent) = lookup_entry(&xref_key) else {
    return;
  };
  // Self-crossref is a paper bug; skip silently to avoid infinite
  // looping if a user writes `crossref={selfkey}`.
  if Rc::ptr_eq(&current, &parent) {
    return;
  }
  let parent_b = parent.borrow();
  let mut current_b = current.borrow_mut();
  for field in fields {
    if current_b.get_field(field).is_none()
      && let Some(v) = parent_b.get_field(field)
    {
      current_b.add_field(*field, v.clone());
    }
    if current_b.get_raw_field(field).is_none()
      && let Some(v) = parent_b.get_raw_field(field)
    {
      current_b.add_raw_field(*field, v.to_string());
    }
  }
}

/// Reset all bibtex thread-local state. Used between conversions so
/// one paper's entries don't leak into the next. Future hook for
/// `Converter::reset_session` integration.
pub fn reset() {
  BIB_ENTRIES.with(|m| m.borrow_mut().clear());
  CURRENT_ENTRY_KEY.with(|k| *k.borrow_mut() = None);
}

/// FxHashMap alias used by `bib_add_to_container` — matches
/// `latexml_core::document::Document::insert_element`'s expected
/// attribute-map type.
type FxAttrMap = rustc_hash::FxHashMap<String, String>;

/// Build the find-or-create XPath used by `bib_add_to_container`.
/// Perl `BibTeX.pool.ltxml:248-250`: `$tag[@k1='v1' and @k2='v2']`
/// with the attribute keys sorted so identical attr sets always
/// produce identical xpaths (cache hit on the second call).
fn bib_container_xpath(tag: &str, attrs: &FxAttrMap) -> String {
  if attrs.is_empty() {
    return tag.to_string();
  }
  let mut keys: Vec<&String> = attrs.keys().collect();
  keys.sort();
  let preds: Vec<String> = keys
    .iter()
    .map(|k| format!("@{}='{}'", k, attrs.get(*k).unwrap()))
    .collect();
  format!("{tag}[{}]", preds.join(" and "))
}

/// Perl `bibAddToContainer($document, $tag, $data, %attr)` —
/// `BibTeX.pool.ltxml:242-257`. Find-or-create a child of the
/// current `<ltx:bibentry>` / `<ltx:bib-related>` ancestor with
/// matching tag+attrs. If found, absorb `data` into it; if not,
/// insert a fresh element with `data` as content.
///
/// Used by `\bib@addto@related` (deduplicates same-(type,role)
/// bib-related groups, e.g. all authors collected in one
/// `<ltx:bib-related role='authors'>`).
pub fn bib_add_to_container(
  doc: &mut Document,
  tag: &str,
  data: Option<&Digested>,
  attrs: FxAttrMap,
) -> Result<()> {
  let current = doc.get_node().clone();
  let entry = doc.findnode(
    "ancestor-or-self::ltx:bibentry | ancestor-or-self::ltx:bib-related",
    Some(&current),
  );
  let xpath = bib_container_xpath(tag, &attrs);
  match doc.findnode(&xpath, entry.as_ref()) {
    Some(rel) => {
      doc.set_node(&rel);
      if let Some(d) = data {
        doc.absorb(d, None)?;
      }
      doc.set_node(&current);
    },
    _ => {
      let content: Vec<&Digested> = match data {
        Some(d) => vec![d],
        None => vec![],
      };
      doc.insert_element(tag, content, Some(attrs))?;
    },
  }
  Ok(())
}

/// A single parsed BibTeX-style author/editor name.
///
/// Perl returns this implicitly inside `Invocation(T_CS('\bib@surname'),
/// Tokenize($surname))` etc. We expose the parsed triple so later
/// phases can wrap it however they need (Tokens, XML, post-processed
/// metadata) — splitting concerns at the parser/output boundary.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BibName {
  pub given:   String,
  pub surname: String,
  /// "Jr.", "Sr.", "III" — Perl `$jr`, `\bib@lineage` in TeX output.
  pub lineage: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BibNameList {
  pub names: Vec<BibName>,
  /// True if the input ended with `and others` / `and et al.` —
  /// Perl's `$etal` flag, post-processed to append a final
  /// `\bib@surname{others}` invocation.
  pub etal:  bool,
}

/// Perl `splitWords` (`BibTeX.pool.ltxml` L921-949). Split a name
/// string into words on whitespace / comma / tilde, but treat
/// `{balanced}` groups as a single word. Commas survive as their
/// own tokens. `\~` is preserved (Perl protects it via the
/// `####` placeholder trick — we use a sentinel `\x00` byte
/// which can't appear in TeX source).
fn split_words(input: &str) -> Vec<String> {
  // 1. Protect `\~`, normalise leading whitespace + `%\n` line continuations.
  const PLACEHOLDER: &str = "\x00";
  let s = input.replace("\\~", PLACEHOLDER);
  let s = s.trim_start_matches(|c: char| c.is_whitespace() || c == '~');
  let s = s.replace("%\n", "");

  let mut words: Vec<String> = Vec::new();
  let mut word = String::new();
  // Scanned by character, not by byte index — see `CharCursor`'s module docs.
  // Author names are the most reliably non-ASCII field in a `.bib`.
  let mut cur = CharCursor::new(&s);
  const SEP: [char; 5] = [' ', '\t', '\n', '\r', '~'];
  while let Some(c) = cur.peek() {
    // Check for `(comma?) whitespace+` separators. Perl regex:
    // s/^(,?)[\s~]+//
    if c == ',' || SEP.contains(&c) {
      let had_comma = c == ',';
      cur.next();
      // Either a leading comma we just consumed, or a pure whitespace/tilde
      // run — either way, absorb the trailing whitespace.
      cur.take_while(|c| SEP.contains(&c));
      // Flush accumulated word
      if !word.is_empty() {
        words.push(std::mem::take(&mut word));
      }
      if had_comma {
        words.push(",".to_string());
      }
    } else if c == '{' {
      // Extract balanced group; include the braces.
      let start = cur.pos();
      let mut depth = 0i32;
      while let Some(c) = cur.next() {
        match c {
          '{' => depth += 1,
          '}' => {
            depth -= 1;
            if depth == 0 {
              break;
            }
          },
          _ => {},
        }
      }
      // Append the entire braced chunk (including the braces) to the
      // current word so it stays atomic across word splits — matches
      // Perl `$word .= $t`.
      word.push_str(cur.slice_from(start));
    } else {
      // Greedily accumulate until the next separator / `{`.
      let start = cur.pos();
      cur.take_while(|c| !SEP.contains(&c) && c != ',' && c != '{');
      word.push_str(cur.slice_from(start));
    }
  }
  if !word.is_empty() {
    words.push(word);
  }
  // 6. Restore `\~`.
  for w in words.iter_mut() {
    if w.contains(PLACEHOLDER) {
      *w = w.replace(PLACEHOLDER, "\\~");
    }
  }
  words
}

/// Perl `processBibNameList` (`BibTeX.pool.ltxml` L872-918): parse a
/// BibTeX-style author/editor list into structured names. The input
/// is a raw string (Perl uses `UnTeX($names, 1)` to flatten Tokens
/// first). Returns the parsed names plus an `etal` flag.
///
/// Name shapes recognised (BibTeX `bibtex.web` convention):
///   - `First Last` — given before surname; the surname starts at the first lowercase word (e.g.
///     `von`, `de la`) or, in the no-lowercase case, at the LAST word.
///   - `Last, First` — surname first; one comma.
///   - `Last, Jr., First` — surname + lineage + given; two commas.
///
/// Multiple names separated by ` and ` (case-insensitive). A
/// trailing `and others` / `and et al.` sets `etal = true`.
pub fn process_bib_name_list(input: &str) -> BibNameList {
  let mut words = split_words(input);
  let mut etal = false;
  // Detect trailing `and others` / `and et al(.)?` and strip the
  // last two words if present. Perl L878.
  if words.len() >= 2 {
    let last = &words[words.len() - 1];
    let prev = &words[words.len() - 2];
    if prev.eq_ignore_ascii_case("and") {
      let last_lc = last.to_ascii_lowercase();
      let last_lc = last_lc.trim_end_matches('.');
      if matches!(last_lc, "others" | "et al" | "etal") {
        words.pop();
        words.pop();
        etal = true;
      }
    }
  }
  let mut names: Vec<BibName> = Vec::new();
  while !words.is_empty() {
    // Collect words for one name, splitting comma-delimited phrases.
    let mut phrases: Vec<Vec<String>> = Vec::new();
    let mut phrase: Vec<String> = Vec::new();
    while !words.is_empty() {
      let word = words.remove(0);
      if word.eq_ignore_ascii_case("and") {
        break;
      }
      if word == "," {
        phrases.push(std::mem::take(&mut phrase));
      } else {
        phrase.push(word);
      }
    }
    if phrase.is_empty() && phrases.is_empty() {
      // Empty name (consecutive `and`s, or stray comma+and). Perl
      // emits Warn; we silently skip — the caller's Tokens output
      // would be a no-op anyway.
      continue;
    }
    if !phrase.is_empty() {
      phrases.push(phrase);
    }

    let (given, surname, lineage) = match phrases.len() {
      3 => {
        // "von Last, Jr, First"
        let surname = phrases[0].join(" ");
        let lineage = phrases[1].join(" ");
        let given = phrases[2].join(" ");
        (given, surname, lineage)
      },
      2 => {
        // "von Last, First"
        let surname = phrases[0].join(" ");
        let given = phrases[1].join(" ");
        (given, surname, String::new())
      },
      _ => {
        // "First [von] Last" — words before the FIRST lowercase
        // word are given; the rest are surname. If no lowercase
        // word, the LAST word is surname and the rest are given.
        let pwords = &phrases[0];
        let mut first: Vec<String> = Vec::new();
        let mut rest: Vec<String> = pwords.clone();
        while !rest.is_empty() && !starts_lowercase(&rest[0]) {
          first.push(rest.remove(0));
        }
        if rest.is_empty() && !first.is_empty() {
          // No lowercase word — move the last `first` word into rest.
          rest.push(first.pop().unwrap());
        }
        let given = first.join(" ");
        let surname = rest.join(" ");
        (given, surname, String::new())
      },
    };
    names.push(BibName { given, surname, lineage });
  }
  BibNameList { names, etal }
}

/// Helper for `process_bib_name_list`: does a word start with a
/// lowercase letter? Perl test: `$word !~ /^[a-z]/` (NOT lowercase).
/// We invert that. Word may have a leading `{...}` group — peek past
/// it to find the first actual letter. Words starting with a control
/// sequence like `\von` are treated as lowercase by inspecting the
/// CS name's first letter (matches Perl behaviour for `\von Last`
/// where the regex sees `\` which IS lowercase via the
/// `[a-z]` heuristic — Perl's comment "This case test is not
/// correct!!!" acknowledges this is approximate).
fn starts_lowercase(word: &str) -> bool {
  // Strip a single leading `{...}` envelope (BibTeX convention for
  // forcing capitalisation: `{Smith}` should be opaque).
  let stripped = if let Some(rest) = word.strip_prefix('{') {
    rest.trim_end_matches('}')
  } else {
    word
  };
  // Skip a leading `\` (control sequence) — peek at the next char.
  let stripped = stripped.strip_prefix('\\').unwrap_or(stripped);
  stripped.chars().next().is_some_and(|c| c.is_lowercase())
}

/// BibTeX title-case modes recognised by `recase_title`. Perl
/// `BibTeX.pool.ltxml:283-291`. Default is `Capitalize1` per the
/// pool's `LookupValue('BibTeX_title_case') || 'capitalize1'`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleCaseMode {
  /// Leave the title alone.
  AsIs,
  /// BibTeX's `change.case$` with "t", which Perl's name describes.
  Capitalize1,
  /// Downcase everything, then capitalise each word.
  Capitalize,
  /// All-uppercase.
  Uppercase,
  /// All-lowercase.
  Lowercase,
}

impl TitleCaseMode {
  /// Parse a Perl-style mode string. Unknown values fall back to
  /// `Capitalize1` (matching `LookupValue(...) || 'capitalize1'`).
  pub fn parse(s: &str) -> Self {
    match s {
      "asis" => Self::AsIs,
      "capitalize" => Self::Capitalize,
      "uppercase" => Self::Uppercase,
      "lowercase" => Self::Lowercase,
      _ => Self::Capitalize1,
    }
  }
}

/// Perl `\bib@@title` body (`BibTeX.pool.ltxml:293-332`): re-case a
/// title string while preserving brace-grouped and `$math$`-delimited
/// regions verbatim. Words are runs of `\w` chars or `\<word>`/
/// `\<single-char>` control-sequence escapes; whitespace separates
/// words and may modify the next word's "first" status. A letter outside
/// ASCII is one of its word (`Über`, never `ÜBer`: 2606.01548, 2606.31678)
/// and keeps its case, as in BibTeX's `change.case$`; Perl's `lc` changes it.
///
/// `Capitalize1` is BibTeX's own rule (`title_case::title_case`): Perl's scan of words lowers the letter after a colon and
/// raises the first one, and changes no letter of a first `BERT` (KNOWN_PERL_ERRORS #1692).
pub fn recase_title(title: &str, mode: TitleCaseMode) -> String {
  recase_title_with(title, mode, |_| true)
}

/// [`recase_title`], re-casing a control word `\name` of a word only when
/// `recased_cs_defined` accepts the re-cased name. BibTeX's `change.case$`
/// re-cases a bare control word too (it spares only braces), and Perl's
/// `lc($1)` over `\\(?:\w+|.)` does the same; the command then has to exist
/// under the new name. When it does not, pdflatex would stop on the undefined
/// `\latexe`, so a document that compiles clean either braces the word or uses
/// a style that keeps the title's case (unsrtdin): the name as written is right
/// in both. `\O` still becomes `\o` (defined); `\LaTeXe`, `\TeX` stay.
/// Witness lshort-german/l2kurz (`title = {… \LaTeXe}` under unsrtdin: three
/// "undefined \latexe/\latex/\tex" once its bibliography was read, batch 56jt).
pub fn recase_title_with(
  title: &str,
  mode: TitleCaseMode,
  recased_cs_defined: impl Fn(&str) -> bool,
) -> String {
  if mode == TitleCaseMode::Capitalize1 {
    return title_case::title_case(title, recased_cs_defined);
  }
  // Re-case `word` with `f`, keeping each control word whose re-cased name
  // `recased_cs_defined` rejects.
  let recase_word = |word: &str, f: fn(&str) -> String| -> String {
    let mut out = String::with_capacity(word.len());
    let mut rest = word;
    while !rest.is_empty() {
      if let Some(after) = rest.strip_prefix('\\') {
        out.push('\\');
        let n = after.chars().take_while(char::is_ascii_alphabetic).count();
        if n > 0 {
          // ASCII letters: `n` bytes.
          let (name, tail) = after.split_at(n);
          let recased = f(name);
          out.push_str(if recased == name || recased_cs_defined(&recased) {
            &recased
          } else {
            name
          });
          rest = tail;
        } else if let Some(symbol) = after.chars().next() {
          // A control symbol (`\"`, `\\`): the character after the
          // backslash is its name, never the start of the next control word.
          out.push_str(&f(&after[..symbol.len_utf8()]));
          rest = &after[symbol.len_utf8()..];
        } else {
          rest = after;
        }
        continue;
      }
      // `rest` does not start with `\`, so the next one is past its first char.
      let end = rest.find('\\').unwrap_or(rest.len());
      out.push_str(&f(&rest[..end]));
      rest = &rest[end..];
    }
    out
  };
  // Scanned through `char_indices`, NOT `as_bytes()` + a hand-rolled index.
  //
  // Every index this yields is a char boundary by construction, so the
  // `&title[a..b]` slices below cannot panic — which they previously could:
  // the `\<char>` escape arm advanced a fixed ONE byte past the backslash, so
  // `\“` left the cursor inside the codepoint and the next slice aborted the
  // whole document (a panic is not a recoverable conversion error). Witness
  // 2605.22125, found by the 2026-07-26 sandbox sweep.
  //
  // The class, not just the instance: a byte walker re-admits the bug on every
  // future edit, because `usize` carries no boundary invariant and nothing in
  // the type system objects. Perl cannot have it at all — `\bib@@title`
  // (BibTeX.pool.ltxml L293-333) works in characters. Rust rules
  // `anti-index-over-iter` / `perf-iter-over-index`.
  let mut cur = CharCursor::new(title);
  let mut out = String::with_capacity(title.len());
  let mut wb: bool = true;

  while let Some(c) = cur.peek() {
    // Whitespace run — copy verbatim, set word-beginning.
    if matches!(c, ' ' | '\t' | '\n' | '\r') {
      let start = cur.pos();
      cur.take_while(|c| matches!(c, ' ' | '\t' | '\n' | '\r'));
      out.push_str(cur.slice_from(start));
      wb = true;
      continue;
    }
    // Balanced `{...}` — copy verbatim, atomic word.
    if c == '{' {
      let start = cur.pos();
      let mut depth = 0i32;
      while let Some(c) = cur.next() {
        match c {
          '{' => depth += 1,
          '}' => {
            depth -= 1;
            if depth == 0 {
              break;
            }
          },
          _ => {},
        }
      }
      out.push_str(cur.slice_from(start));
      wb = false;
      continue;
    }
    // Balanced `$...$` — copy verbatim.
    if c == '$' {
      let start = cur.pos();
      cur.next();
      cur.take_while(|c| c != '$');
      cur.next(); // the closing `$`, if any
      out.push_str(cur.slice_from(start));
      wb = false;
      continue;
    }
    // Word: alphanumeric/underscore OR `\<word>` / `\<char>` escape.
    let word_start = cur.pos();
    let mut consumed_word = false;
    while let Some(c) = cur.peek() {
      if c.is_alphanumeric() || c == '_' {
        cur.next();
        consumed_word = true;
        continue;
      }
      if c == '\\' && cur.peek_second().is_some() {
        cur.next(); // the backslash
        // `\<word>`: a run of ASCII letters. `\<char>`: exactly one character,
        // of whatever width — the cursor advances by the CHARACTER, so a
        // multi-byte escape can no longer split.
        if cur.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
          cur.take_while(|c| c.is_ascii_alphabetic());
        } else {
          cur.next();
        }
        consumed_word = true;
        continue;
      }
      break;
    }
    if consumed_word {
      let word = cur.slice_from(word_start);
      let recased = match mode {
        TitleCaseMode::AsIs => word.to_string(),
        TitleCaseMode::Uppercase => recase_word(word, str::to_ascii_uppercase),
        _ if !wb || mode == TitleCaseMode::Lowercase => recase_word(word, str::to_ascii_lowercase),
        _ => ucfirst(word),
      };
      out.push_str(&recased);
      wb = false;
      continue;
    }
    // Fallback single char (e.g. punctuation).
    let ch_start = cur.pos();
    cur.next();
    out.push_str(cur.slice_from(ch_start));
    wb = true;
  }
  out
}

/// Perl `processIdentifier($string)` (`BibTeX.pool.ltxml:784-789`) —
/// trim leading and trailing whitespace from a stringified identifier.
/// Used by the doi/isbn/issn/lccn/pii constructors to normalise raw
/// Semiverbatim input before urlencoding or attribute-emitting.
pub fn process_identifier(s: &str) -> String { s.trim().to_string() }

/// The auxiliary properties of the amsrefs value before it (`author={…}*{inverted={yes}}`), as [`parse_amsrefs_keyvals`]
/// returns them, under a name no entry can write: a key starts with no `*`.
pub const AMSREFS_AUX: &str = "*aux";
/// What rkeyval calls an error in an entry, as [`parse_amsrefs_keyvals`] returns it, for the caller to report.
pub const AMSREFS_PROBLEM: &str = "*problem";
/// The state value under which `\bib@@@name` marks a name as printed surname first.
const NAMES_INVERTED: &str = "bib_names_inverted";

/// Moves `cur` to the first character outside braces that `stop` accepts, or to the `}` of the group it began in. A `\`
/// takes the next character with it: `\{` and `\}` are no braces, as in TeX.
fn skip_balanced(cur: &mut CharCursor, stop: impl Fn(char) -> bool) {
  let mut depth = 0usize;
  while let Some(c) = cur.peek() {
    match c {
      _ if depth == 0 && (c == '}' || stop(c)) => return,
      '{' => depth += 1,
      '}' => depth -= 1,
      _ => {},
    }
    cur.next();
    if matches!(c, '\\') {
      cur.next();
    }
  }
}

/// A macro argument as TeX reads it: blanks skipped, then a balanced group (without its braces) or one character.
fn read_argument(cur: &mut CharCursor) -> String {
  cur.take_while(|c| c.is_ascii_whitespace());
  if cur.peek() != Some('{') {
    return cur.next().map(String::from).unwrap_or_default();
  }
  cur.next();
  let start = cur.pos();
  skip_balanced(cur, |_| false);
  let group = cur.slice_from(start).to_string();
  cur.next(); // the closing `}`
  group
}

/// `s.trim()`, keeping the blank of a final `\ `: a bare `\` would take the `}` put behind it.
fn trim_source(s: &str) -> String {
  let trimmed = s.trim();
  let backslashes = trimmed.len() - trimmed.trim_end_matches('\\').len();
  format!("{trimmed}{}", if backslashes % 2 == 1 { " " } else { "" })
}

/// Parse an amsrefs-style keyval string `"key = {value}*{aux}, key = value, ..."`
/// into a list of `(name, value)` pairs. Names are lowercased; values
/// have their outer `{...}` envelope stripped (if any).
///
/// Used by the amsrefs `\bib{key}{type}{keyvals}` stub to populate
/// `BibEntry::raw_fields` for downstream `\ProcessBibTeXEntry`
/// dispatch. Mirrors Perl `$keyvals->getPairs` + `lc()` + `UnTeX()`
/// from `amsrefs.sty.ltxml:42-50`, but reads as rkeyval.sty:269-450 does (KNOWN_PERL_ERRORS #1785): a `*` right behind a
/// braced value starts its auxiliary properties ([`AMSREFS_AUX`]; 2210.06595, 2510.11826, 1401.1261, 0907.5283,
/// 1012.0342, 1304.1015). Each name and value returned is balanced; what rkeyval errs on is an [`AMSREFS_PROBLEM`].
pub fn parse_amsrefs_keyvals(s: &str) -> Vec<(String, String)> {
  // `CharCursor`, not `as_bytes()` + an index: see its module docs (witness 2605.22125).
  let mut cur = CharCursor::new(s);
  let mut out: Vec<(String, String)> = Vec::new();
  let problem = |what: &str| (AMSREFS_PROBLEM.to_string(), what.to_string());
  loop {
    cur.take_while(|c| c.is_ascii_whitespace() || c == ',');
    match cur.peek() {
      None => break,
      // `\rsk@errc`: a suffix behind a blank or a line end, or a second one.
      Some('*') => {
        cur.next();
        read_argument(&mut cur);
        out.push(problem("Invalid key name character `*'"));
        continue;
      },
      // `\rsk@errb`
      Some('{') => {
        read_argument(&mut cur);
        out.push(problem("Missing key name"));
        continue;
      },
      Some('}' | '=') => {
        cur.next();
        continue;
      },
      Some(_) => {},
    }
    // `\rsk@cb` takes any other character into the key, a `*` too (`month* = {August}`, 1801.01177).
    let start = cur.pos();
    skip_balanced(&mut cur, |c| matches!(c, '=' | ',' | '{'));
    let key = trim_source(cur.slice_from(start)).to_ascii_lowercase();
    match cur.peek() {
      // `\rsk@d` skips each further `=` (`date=={2020}`: 1701.04738, 1410.2459, 1704.00950, 2005.09515, 2108.00982).
      Some('=') => cur.take_while(|c| c.is_ascii_whitespace() || c == '='),
      // `\rsk@noequal` keeps the value (`number{1}`, cs0606109); a command (`\bib{…}` behind a lost `}`) is no key.
      Some('{') => {
        out.push(problem("Missing equal sign"));
        if !key.starts_with(|c: char| c.is_alphabetic()) {
          read_argument(&mut cur);
          continue;
        }
      },
      _ => {
        out.push((key, String::new()));
        continue;
      },
    }
    if cur.peek() != Some('{') {
      // A bare value, for which rkeyval has no suffix.
      let start = cur.pos();
      skip_balanced(&mut cur, |c| c == ',');
      out.push((key, trim_source(cur.slice_from(start))));
      continue;
    }
    let value = read_argument(&mut cur);
    let is_blank = is_blank_field(&value);
    out.push((key, value));
    // rkeyval.sty:44-50 `\star@`: the very next character; :193-198 a blank value drops its properties.
    if cur.peek() == Some('*') {
      cur.next();
      let aux = read_argument(&mut cur);
      if !is_blank {
        out.push((AMSREFS_AUX.to_string(), aux));
      }
    }
  }
  out
}

/// amsrefs' `Surname, Given, Jr.` (amsrefs.sty:1939-1956) in BibTeX's order `Surname, Jr., Given`, which the pool reads
/// (KNOWN_PERL_ERRORS #1787; 1908.07672, 0705.0140, 1112.3058, 1403.5191), its parts behind the third dropped as amsrefs does
/// (1504.03674). None leaves a name as it is: of fewer parts, a list of names (`and`), or `York, Jr., James W.`, in order already.
pub fn amsrefs_name_as_bibtex(name: &str) -> Option<String> {
  if split_words(name)
    .iter()
    .any(|word| word.eq_ignore_ascii_case("and"))
  {
    return None;
  }
  let mut cur = CharCursor::new(name);
  let mut parts: Vec<String> = Vec::new();
  while !cur.is_done() {
    let start = cur.pos();
    skip_balanced(&mut cur, |c| c == ',');
    parts.push(trim_source(cur.slice_from(start)));
    cur.next(); // the comma
  }
  while parts.last().is_some_and(|part| is_blank_field(part)) {
    parts.pop();
  }
  match parts.as_slice() {
    [surname, second, third, more @ ..] if !parts[..3].iter().any(|part| is_blank_field(part)) => {
      if is_generation(second) && !is_generation(third) {
        (!more.is_empty()).then(|| format!("{surname}, {second}, {third}"))
      } else {
        Some(format!("{surname}, {third}, {second}"))
      }
    },
    _ => None,
  }
}

/// Do the auxiliary properties of an amsrefs name print its surname first? `inverted` must be exactly `yes`, the last one
/// given (amsrefs.sty:2480-2490; `Yes` in 1310.3771), and the name have a given part.
pub fn amsrefs_name_is_inverted(name: &str, aux: &str) -> bool {
  let inverted = parse_amsrefs_keyvals(aux)
    .into_iter()
    .rfind(|(key, value)| key == "inverted" && !is_blank_field(value));
  let mut cur = CharCursor::new(name);
  skip_balanced(&mut cur, |c| c == ',');
  cur.next(); // the comma
  let start = cur.pos();
  skip_balanced(&mut cur, |c| c == ',');
  inverted.is_some_and(|(_, value)| value == "yes") && !is_blank_field(cur.slice_from(start))
}

/// Is a part of a name a word of generation: `Jr.`, `Sr.` or a roman numeral (`V.` with its dot is an initial)?
fn is_generation(part: &str) -> bool {
  let word = part.trim_matches(|c| matches!(c, ' ' | '~' | '{' | '}'));
  let stem = word.strip_suffix('.').unwrap_or(word);
  matches!(stem.to_ascii_lowercase().as_str(), "jr" | "sr")
    || (!stem.is_empty()
      && stem.chars().all(|c| matches!(c, 'I' | 'V' | 'X'))
      && (stem == word || stem.len() > 1))
}

/// Perl `ucfirst($s)` — uppercase the first char, an ASCII letter (`change.case$`), leave the rest.
fn ucfirst(s: &str) -> String {
  let mut chars = s.chars();
  match chars.next() {
    Some(c) => {
      let mut out = String::with_capacity(s.len());
      out.push(c.to_ascii_uppercase());
      out.push_str(chars.as_str());
      out
    },
    None => String::new(),
  }
}

LoadDefinitions!({
  // Perl BibTeX.pool.ltxml L19: `LoadPool('LaTeX')` — BibTeX
  // pool is built on top of the full LaTeX format, since bib
  // entries digest LaTeX-flavored markup in titles/authors/etc.
  LoadPool!("LaTeX");

  // -------- Phase 2: core supporters (Perl L230-278, L951-953) --------

  // \bib@@field {} OptionalKeyVals Digested
  // Perl L230-232: insert element with tag, attrs, and content.
  // Tag comes in as digested tokens (e.g. "ltx:bib-title"); attrs is
  // an OptionalKeyVals digested arg (or absent); content is the
  // already-digested body to absorb under the new element.
  DefConstructor!("\\bib@@field {} OptionalKeyValsWhole Digested",
  sub [document, args] {
    let tag = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let attrs = if let Some(kv_d) = &args[1] {
      if let DigestedData::KeyVals(kv) = kv_d.data() {
        kv.get_hash()
      } else {
        FxAttrMap::default()
      }
    } else {
      FxAttrMap::default()
    };
    let content: Vec<&Digested> = match &args[2] {
      Some(d) => vec![d],
      None => vec![],
    };
    document.insert_element(&tag, content, Some(attrs))?;
  });

  // \bib@addtype{}
  // Perl L235-240: emit `\bib@field@default@type{<type>}` only if
  // the current entry has no `type` field set yet. Used by
  // entry-type prepare macros to add a default type after copying
  // crossref fields. Returning an empty Tokens stream is the
  // Perl "do nothing" branch.
  DefMacro!("\\bib@addtype{}", sub[args] {
    if current_entry_field("type").is_some() {
      Ok(Tokens!())
    } else {
      Ok(Invocation!(T_CS!("\\bib@field@default@type"),
        vec![args[0].clone().owned_tokens().unwrap_or_default()]))
    }
  });

  // \bib@addto@related {}{} Digested
  // Perl L261-263: find-or-create `<ltx:bib-related type='#1' role='#2'>`
  // and absorb the digested body into it. Uses bib_add_to_container's
  // sorted-xpath dedup so two `\bib@addto@related{book}{host}{...}`
  // calls accumulate into one bib-related node.
  DefConstructor!("\\bib@addto@related {}{} Digested",
  sub [document, args] {
    let type_s = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let role_s = args[1].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let mut attrs = FxAttrMap::default();
    attrs.insert("type".to_string(), type_s);
    attrs.insert("role".to_string(), role_s);
    let data = args[2].as_ref();
    bib_add_to_container(document, "ltx:bib-related", data, attrs)?;
  });

  // \bib@@@name{}{} → emit `<ltx:bib-name role='#1'>#2</ltx:bib-name>`.
  // Perl L266-267.
  DefConstructor!(
    "\\bib@@@name{}{}",
    "<ltx:bib-name role='#1' class='#class'>#2</ltx:bib-name>",
    properties => sub[_args] {
      Ok(if lookup_bool(NAMES_INVERTED) {
        stored_map!("class" => "ltx_bib_inverted")
      } else {
        SymHashMap::default()
      })
    }
  );
  // amsrefs `inverted={yes}`, for the names of one field: `\bibentry@create` sets it inside a group.
  DefPrimitive!("\\lx@bib@names@inverted", {
    AssignValue!(NAMES_INVERTED => true);
  });

  // \bib@@@names{} — wrapper that turns multi-name tokens into one
  // Whatsit. Perl L270.
  DefConstructor!("\\bib@@@names{}", "#1");

  // \bib@@names{}{} — DefMacro that processes a names string and
  // emits a `\bib@@@names{ <name-invocations> }` group. Perl L271-278.
  //
  // The Perl version processes names via `processBibNameList(UnTeX($names))`
  // which returns a list of name Tokens (each Tokens being the
  // surname/given/lineage invocations for one name). We mirror that:
  // parse the names string with `process_bib_name_list`, then for each
  // name emit `Invocation(\bib@@@name, field, name_tokens)`.
  DefMacro!("\\bib@@names{}{}", sub[args] {
    let field_tokens = args[0].clone().owned_tokens().unwrap_or_default();
    // `untex()`, NOT `to_string()` — Perl L277 is `processBibNameList(UnTeX($names, 1))`,
    // and the two are not interchangeable. `Display for Tokens` says so itself:
    // "NOT for creating valid TeX (use revert or UnTeX for that!)". It concatenates
    // token texts, so the SPACE that terminated a control word — consumed by the
    // tokenizer, and therefore absent as data — is never re-emitted: `\v` + `S`
    // comes back as `\vS`, a control sequence that exists in no LaTeX.
    //
    // That silently mangles every space-form accent in an author name — `{\v S}`,
    // `{\c c}`, `{\"a}`, `{\'e}`, i.e. most non-English names — into an undefined
    // macro, rendering `\vSpakov` where Perl renders `Špakov`. Measured on the
    // 2026-07-26 sweep of sandbox-arxiv-2605/2606: ~+2800 error documents per
    // corpus. `\v{S}` (braced argument) was unaffected, which is what made it look
    // like a brace bug rather than a reversion bug.
    // Guard: `bib_name_space_form_accent_survives_reversion`.
    let names_str = args[1]
      .clone()
      .owned_tokens()
      .map(Tokens::untex)
      .unwrap_or_default();
    let parsed = process_bib_name_list(&names_str);

    // Build the `\bib@@@names{ <name-invocations> }` Tokens stream.
    // Each name expands into invocations of `\bib@surname`,
    // `\bib@given`, `\bib@lineage` over `\bib@@@name{field}{...}`.
    //
    // Note: `Invocation!()` internally uses `?` (it calls `build_invocation(...)?`),
    // so the enclosing closure body must propagate Result. The outer
    // `sub[args] { ... }` closure does (via `.into_tokens_result()`),
    // so we can use `?` at this level. We inline name-construction
    // here (rather than a nested `|name| -> Tokens` helper) because
    // `?` only propagates one level up — from a nested closure it
    // would try to early-return from that closure.
    // Perl L912-917 runs the name parts through Tokenize() — full
    // catcode-aware tokenization — so TeX accents in .bib names
    // (`S\"okmen`, `Hu\ssmann`) become live macros and render as
    // o-umlaut / sharp-s. Explode!() here (verbatim catcode-Other
    // chars) leaked the raw `\"okmen` text into the HTML (witness
    // 2605.00223). mouth::tokenize is synchronous, like Explode.
    let mut body: Vec<Token> = Vec::new();
    body.push(T_CS!("\\bib@@@names"));
    body.push(T_BEGIN!());
    // `assembled`: every part below is a slice of `names_str`, which came out of
    // `Tokens::untex` just above — already valid TeX, with the spaces that
    // terminate control words restored. That is exactly the obligation
    // `TeXString::assembled` names.
    let part = |s: &str| TeXString::assembled(s.to_string());
    for name in &parsed.names {
      let mut name_tks: Vec<Token> = Vec::new();
      if !name.surname.is_empty() {
        let inv = Invocation!(T_CS!("\\bib@surname"),
          vec![bib_tex_tokens(part(&name.surname))]);
        name_tks.extend(inv.unlist());
      }
      if !name.given.is_empty() {
        let inv = Invocation!(T_CS!("\\bib@given"),
          vec![bib_tex_tokens(part(&name.given))]);
        name_tks.extend(inv.unlist());
      }
      if !name.lineage.is_empty() {
        let inv = Invocation!(T_CS!("\\bib@lineage"),
          vec![bib_tex_tokens(part(&name.lineage))]);
        name_tks.extend(inv.unlist());
      }
      let inv = Invocation!(T_CS!("\\bib@@@name"),
        vec![field_tokens.clone(), Tokens::new(name_tks)]);
      body.extend(inv.unlist());
    }
    if parsed.etal {
      // Perl L917: trailing `\bib@surname{others}` as etal marker.
      let others = Invocation!(T_CS!("\\bib@surname"),
        vec![Tokenize!("others")]);
      let inv = Invocation!(T_CS!("\\bib@@@name"),
        vec![field_tokens, others]);
      body.extend(inv.unlist());
    }
    body.push(T_END!());
    Ok(Tokens::new(body))
  });

  // Name-component constructors. Perl L951-953. Schema nodes:
  // <ltx:surname>, <ltx:givenname>, <ltx:lineage>.
  DefConstructor!("\\bib@surname{}", "<ltx:surname>#1</ltx:surname>");
  DefConstructor!("\\bib@given{}", "<ltx:givenname>#1</ltx:givenname>");
  DefConstructor!("\\bib@lineage{}", "<ltx:lineage>#1</ltx:lineage>");

  // -------- Phase 3: title-case logic + default field handlers --------

  // \bib@@title{field}{tag}{ignoretitle}
  // Perl L293-333: re-case the named field as the list's style prints it, or per the BibTeX_title_case
  // state value (`title_case::listed_title`), then emit `\bib@@field{tag}{}{<recased>}`. The
  // `ignoretitle` arg is unused (matches Perl — likely vestigial).
  DefMacro!("\\bib@@title{}{}{}", sub[args] {
    let field_name = if args[0].is_some() { args[0].to_string() } else { String::new() };
    let tag_tokens = args[1].clone().owned_tokens().unwrap_or_default();
    // Perl: `LookupValue('BibTeX_title_case') || 'capitalize1'`.
    let mode_str = lookup_value("BibTeX_title_case")
      .and_then(|s| match s {
        Stored::String(sym) => Some(to_string(sym)),
        Stored::Tokens(t) => Some(t.to_string()),
        _ => None,
      })
      .unwrap_or_else(|| "capitalize1".to_string());
    let mode = TitleCaseMode::parse(&mode_str);
    // Both treatments, in the order the real toolchain applies them, because
    // `\bib@@title` re-reads the RAW field rather than the argument the entry
    // line passed it (Perl L294 — that slot is the vestigial `ignoretitle`), so
    // neither the decode nor the escaping in `\ProcessBibTeXEntry` reaches a
    // title. Witnesses: 2605.01353, a `title` reading `{{A}}\&amp;{{AS}}`
    // (decode); `title = {AT&T dataset AT1G01010_v2}` (escape).
    //
    // The case is changed first, as BibTeX does, on the field as entered: `AT&T` and `AT\&T` are recased alike.
    // Guard case: `barespecials` vs `preescaped` in `bib_field_specials.bib`.
    let entered = current_entry_raw_field(&field_name).unwrap_or_default();
    let key = current_bib_key().unwrap_or_default();
    let recased = title_case::listed_title(&entered, &key, mode, |name| {
      lookup_meaning(&T_CS!(&*format!("\\{name}"))).is_some()
    });
    let recased = escape_bib_data_specials(&undouble_escaped_ampersand(&recased));
    // Emit `\bib@@field{tag}{}{<recased>}`. The empty `{}` slot
    // is the OptionalKeyVals arg (absent → no attributes).
    // Perl L333: Tokenize($recap) — catcode-aware, so TeX macros in
    // titles stay live (accents, math). Explode leaked them verbatim.
    // `tokenize_bib_field`, not `Tokenize!`: treatment 1 is the safety net under
    // the escaping above — anything the escaper deliberately left alone (a
    // `%` inside `\url{…}`) is still read as data rather than as a comment.
    // `assembled`: `recased` is a re-cased *raw* field, i.e. .bib source text.
    let mut recased_tokens = bib_tex_tokens(TeXString::assembled(recased)).unlist();
    // (the raw field has no tail: `bib_field_source` gave it to the argument this macro leaves unread)
    let entry_type = current_entry()
      .map(|entry| entry.borrow().entry_type.clone())
      .unwrap_or_default();
    let tail = bib_field_tail(&entry_type, &field_name);
    if !tail.is_empty() {
      recased_tokens.push(T_CS!(tail.as_str()));
    }
    let inv = Invocation!(T_CS!("\\bib@@field"),
      vec![tag_tokens, Tokens!(), Tokens::new(recased_tokens)]);
    Ok(inv)
  });

  // \bib@@booktitle{field}{tag} — Perl L336-337.
  // Aliased to `\bib@@field`, NOT to `\bib@@title`. Perl L335
  // explicitly notes "I'd thought booktitle were treated like title,
  // but I think I was mistaken."
  DefMacro!("\\bib@@booktitle{}{}", "\\bib@@field{#1}{#2}");

  // Field handlers — Perl L342-351.

  // Ignore the field (used for fields the entry-type doesn't want).
  // `Verbatim Verbatim` reads two raw arg slots and discards both.
  def_macro_noop("\\bib@field@@ignore Verbatim Verbatim")?;

  // Default field handler: route to `\bib@field@unknownasdata`, which
  // emits a `<ltx:bib-data role='<field>'>` with the raw value. The
  // second `Verbatim` arg is captured but the body discards it (Perl
  // L346 comment: "IGNORE the tokenized data.").
  DefMacro!(
    "\\bib@field@default@default Verbatim Verbatim",
    "\\bib@field@unknownasdata{#1}"
  );

  // Emit `<ltx:bib-data role='<field>'>#rawdata</ltx:bib-data>` where
  // `#rawdata` is the current entry's PROCESSED (digested) field value.
  //
  // Perl L347-351: the `afterDigest` closure calls
  // `currentBibEntryField($field)` which returns the DIGESTED Tokens
  // form of the field (not the raw source string). Falls back to the
  // raw source only if the processed form is absent — handles fields
  // that were never digested.
  DefConstructor!("\\bib@field@unknownasdata Verbatim",
  "<ltx:bib-data role='#1'>#rawdata</ltx:bib-data>",
  // The `#rawdata` content must be set in `properties` (evaluated at
  // construction, BEFORE the body), NOT `after_digest` (which runs after the
  // body is already built — the previous code set the property too late, so
  // every unknown bib field came out as an EMPTY `<ltx:bib-data role=.../>`,
  // dropping its value entirely; Perl emits the value). `args[0]` is the field
  // name (#1).
  properties => sub[args] {
    let field = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    // The value goes out as a STRING, not Tokens: the constructor's `#prop`
    // content-insertion handles `Stored::String` and silently drops
    // `Stored::Tokens` (the old `after_digest` + `Stored::Tokens(...)` produced
    // an EMPTY `<ltx:bib-data role=.../>`, dropping every unknown field's value).
    // Read the RAW field first: this element reproduces the field's source text,
    // and a Tokens round-trip eats the space that terminates a control word
    // (`\ndash 693` -> `\ndash693`). Perl reads `currentBibEntryField`, but
    // there that IS the string.
    let s = current_entry_raw_field(&field)
      .or_else(|| current_entry_field(&field).map(|t| t.to_string()))
      .unwrap_or_default();
    Ok(stored_map!("rawdata" => Stored::String(pin(&s))))
  });

  // -------- Phase 4: entry-type prepare/complete + field aliases --------
  // Perl `BibTeX.pool.ltxml:355-543` — every standard BibTeX entry
  // type (article, book, inbook, incollection, inproceedings,
  // manual, thesis variants, proceedings, report, unpublished) gets
  // a `*@prepare` macro that calls copyCrossrefFields() for its
  // required-field set, plus per-(type,field) routing macros that
  // direct fields into the right XML containers.

  // --- Default entry handlers (Perl L207-211) ---

  // \bib@entry@default@prepare — copy date/year/month/day across.
  DefMacro!("\\bib@entry@default@prepare", sub[_args] {
    copy_crossref_fields(&["date", "year", "month", "day"]);
    Ok(Tokens!())
  });

  // \bib@entry@default@complete — invoke MR/Zbl/origbibentry synth.
  // (The synth macros themselves are Phase 5 — not yet ported. The
  // bindings will resolve to undefined CSes until then, but the
  // entry-complete macro itself must exist for Phase 4 dispatch.)
  DefMacro!(
    "\\bib@entry@default@complete",
    "\\bib@synthesize@mr\\bib@synthesize@zbl\\bib@@origbibentry"
  );

  // --- article (Perl L366-370) ---
  DefMacro!("\\bib@entry@article@prepare", sub[_args] {
    copy_crossref_fields(&["author", "title", "journal"]);
    Ok(Tokens!())
  });
  DefMacro!(
    "\\bib@field@article@journal",
    "\\bib@addto@related{journal}{host}\\bib@@field{ltx:bib-title}"
  );

  // --- book (Perl L377) ---
  DefMacro!("\\bib@entry@book@prepare", sub[_args] {
    copy_crossref_fields(&["author", "editor", "title", "publisher"]);
    Ok(Tokens!())
  });

  // --- booklet (Perl L384) ---
  DefMacro!("\\bib@entry@booklet@prepare", sub[_args] {
    copy_crossref_fields(&["title"]);
    Ok(Tokens!())
  });

  // --- conference alias → inproceedings (Perl L388) ---
  DefMacro!("\\bib@entry@conference@alias", "inproceedings");

  // --- inbook (Perl L396-413) ---
  DefMacro!("\\bib@entry@inbook@prepare", sub[_args] {
    copy_crossref_fields(&["author", "editor", "title", "chapter", "pages", "publisher"]);
    Ok(Tokens!())
  });
  DefMacro!(
    "\\bib@field@inbook@booktitle",
    "\\bib@addto@related{book}{host}\\bib@@booktitle{ltx:bib-title}"
  );
  DefMacro!(
    "\\bib@field@inbook@editor",
    "\\bib@addto@related{book}{host}\\bib@@names{editor}"
  );
  DefMacro!(
    "\\bib@field@inbook@publisher",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-publisher}"
  );
  DefMacro!(
    "\\bib@field@inbook@number",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-part}[role=number]"
  );
  DefMacro!(
    "\\bib@field@inbook@volume",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-part}[role=volume]"
  );
  DefMacro!(
    "\\bib@field@inbook@series",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-part}[role=series]"
  );
  DefMacro!(
    "\\bib@field@inbook@address",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-place}"
  );
  DefMacro!(
    "\\bib@field@inbook@edition",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-edition}"
  );

  // --- incollection (Perl L422-440) ---
  DefMacro!("\\bib@entry@incollection@prepare", sub[_args] {
    copy_crossref_fields(&["author", "title", "booktitle", "publisher"]);
    Ok(Tokens!())
  });
  DefMacro!(
    "\\bib@field@incollection@booktitle",
    "\\bib@addto@related{book}{host}\\bib@@booktitle{ltx:bib-title}"
  );
  DefMacro!(
    "\\bib@field@incollection@editor",
    "\\bib@addto@related{book}{host}\\bib@@names{editor}"
  );
  DefMacro!(
    "\\bib@field@incollection@publisher",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-publisher}"
  );
  DefMacro!(
    "\\bib@field@incollection@number",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-part}[role=number]"
  );
  DefMacro!(
    "\\bib@field@incollection@volume",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-part}[role=volume]"
  );
  DefMacro!(
    "\\bib@field@incollection@series",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-part}[role=series]"
  );
  DefMacro!(
    "\\bib@field@incollection@address",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-place}"
  );
  DefMacro!(
    "\\bib@field@incollection@edition",
    "\\bib@addto@related{book}{host}\\bib@@field{ltx:bib-edition}"
  );

  // --- inproceedings (Perl L449-474) ---
  DefMacro!("\\bib@entry@inproceedings@prepare", sub[_args] {
    copy_crossref_fields(&["author", "title", "booktitle", "publisher"]);
    Ok(Tokens!())
  });
  DefMacro!(
    "\\bib@field@inproceedings@booktitle",
    "\\bib@addto@related{proceedings}{host}\\bib@@booktitle{ltx:bib-title}"
  );
  DefMacro!(
    "\\bib@field@inproceedings@editor",
    "\\bib@addto@related{proceedings}{host}\\bib@@names{editor}"
  );
  DefMacro!(
    "\\bib@field@inproceedings@number",
    "\\bib@addto@related{proceedings}{host}\\bib@@field{ltx:bib-part}[role=number]"
  );
  DefMacro!(
    "\\bib@field@inproceedings@volume",
    "\\bib@addto@related{proceedings}{host}\\bib@@field{ltx:bib-part}[role=volume]"
  );
  DefMacro!(
    "\\bib@field@inproceedings@series",
    "\\bib@addto@related{proceedings}{host}\\bib@@field{ltx:bib-part}[role=series]"
  );
  DefMacro!(
    "\\bib@field@inproceedings@organization",
    "\\bib@addto@related{proceedings}{host}\\bib@@field{ltx:bib-organization}"
  );
  DefMacro!(
    "\\bib@field@inproceedings@publisher",
    "\\bib@addto@related{proceedings}{host}\\bib@@field{ltx:bib-publisher}"
  );
  DefMacro!(
    "\\bib@field@inproceedings@conference",
    "\\bib@addto@related{conference}{event}\\bib@@field{ltx:bib-title}"
  );
  DefMacro!(
    "\\bib@field@inproceedings@meeting",
    "\\bib@addto@related{conference}{event}\\bib@@field{ltx:bib-title}"
  );
  DefMacro!(
    "\\bib@field@inproceedings@location",
    "\\bib@addto@related{conference}{event}\\bib@@field{ltx:bib-place}"
  );
  DefMacro!(
    "\\bib@field@inproceedings@place",
    "\\bib@addto@related{conference}{event}\\bib@@field{ltx:bib-place}"
  );

  // --- manual (Perl L481) ---
  DefMacro!("\\bib@entry@manual@prepare", sub[_args] {
    copy_crossref_fields(&["title"]);
    Ok(Tokens!())
  });

  // --- thesis / mastersthesis / phdthesis (Perl L488-504) ---
  DefMacro!("\\bib@entry@thesis@prepare", sub[_args] {
    copy_crossref_fields(&["author", "title", "school"]);
    Ok(Tokens!())
  });
  DefMacro!("\\bib@entry@mastersthesis@alias", "thesis");
  DefMacro!(
    "\\bib@entry@mastersthesis@complete",
    "\\bib@addtype{Master's Thesis}"
  );
  DefMacro!("\\bib@entry@phdthesis@alias", "thesis");
  DefMacro!(
    "\\bib@entry@phdthesis@complete",
    "\\bib@addtype{Ph.D. Thesis}"
  );

  // --- proceedings (Perl L512-520) ---
  DefMacro!("\\bib@entry@proceedings@prepare", sub[_args] {
    copy_crossref_fields(&["title"]);
    Ok(Tokens!())
  });
  // Perl L514: if entry already has a title field, EAT the booktitle
  // arg and emit nothing; else route booktitle as the title.
  DefMacro!("\\bib@field@proceedings@booktitle {}", sub[args] {
    if current_entry_field("title").is_some() {
      // Discard the arg; emit nothing.
      Ok(Tokens!())
    } else {
      // Re-emit as `\bib@@field{ltx:bib-title}{<arg>}`.
      let body = args[0].clone().owned_tokens().unwrap_or_default();
      Ok(Invocation!(T_CS!("\\bib@@field"),
        vec![Tokens::new(Explode!("ltx:bib-title")), Tokens!(), body]))
    }
  });

  // --- techreport / report (Perl L526-528) ---
  DefMacro!("\\bib@entry@techreport@alias", "report");
  DefMacro!("\\bib@entry@report@prepare", sub[_args] {
    copy_crossref_fields(&["author", "title", "institution"]);
    Ok(Tokens!())
  });
  DefMacro!(
    "\\bib@entry@techreport@complete",
    "\\bib@addtype{Technical report}"
  );

  // --- unpublished (Perl L535) ---
  DefMacro!("\\bib@entry@unpublished@prepare", sub[_args] {
    copy_crossref_fields(&["author", "title"]);
    Ok(Tokens!())
  });

  // --- website aliases (Perl L539-542) ---
  DefMacro!("\\bib@entry@online@alias", "website");
  DefMacro!("\\bib@entry@electronic@alias", "website");
  DefMacro!("\\bib@entry@www@alias", "website");
  DefMacro!("\\bib@entry@webpage@alias", "website");

  // -------- Phase 4 (continued): default field handlers --------
  // Perl L549-783. Routing macros that direct each known field name
  // to the right XML container/role.

  // Agents — name lists.
  DefMacro!("\\bib@field@default@author", "\\bib@@names{author}");
  DefMacro!("\\bib@field@default@editor", "\\bib@@names{editor}");
  DefMacro!("\\bib@field@default@translator", "\\bib@@names{translator}");

  // Titles.
  DefMacro!(
    "\\bib@field@default@title",
    "\\bib@@title{title}{ltx:bib-title}"
  );
  DefMacro!(
    "\\bib@field@default@subtitle",
    "\\bib@@field{ltx:bib-subtitle}"
  );

  // Origin info.
  DefMacro!(
    "\\bib@field@default@date",
    "\\bib@@field{ltx:bib-date}[role=publication]"
  );
  DefMacro!(
    "\\bib@field@default@edition",
    "\\bib@@field{ltx:bib-edition}"
  );
  DefMacro!("\\bib@field@default@address", "\\bib@@field{ltx:bib-place}");
  // biblatex's own field names (journaltitle, location, urldate, titleaddon, addendum, maintitle, the event and
  // issue titles, editora-c, annotation, …) are read by the biblatex binding (biblatex_sty.rs, after its
  // `LoadPool!("BibTeX")`) and, on the BibTeX route, only where the document's `.bst` declares them; elsewhere they
  // stay `\bib@field@default@default`'s raw `bib-data`, as in Perl (OXIDIZED_DESIGN_DIVERGENCES #823).
  if let Some(declared) = bst_declared_fields() {
    define_biblatex_fields(Some(&declared))?;
  }
  DefMacro!(
    "\\bib@field@default@publisher",
    "\\bib@@field{ltx:bib-publisher}"
  );
  DefMacro!(
    "\\bib@field@default@institution",
    "\\bib@@field{ltx:bib-organization}"
  );
  DefMacro!(
    "\\bib@field@default@organization",
    "\\bib@@field{ltx:bib-organization}"
  );
  DefMacro!(
    "\\bib@field@default@school",
    "\\bib@@field{ltx:bib-organization}"
  );
  DefMacro!("\\bib@field@default@status", "\\bib@@field{ltx:bib-status}");

  // year — Perl L623-638: synthesize a date if no date field exists.
  // Take the raw year, optionally append `-<month>` (mapped from
  // English/abbrev names to digit) and `-<day>`. Then re-emit as a
  // `\bib@field@default@date{<date>}` invocation. If a `date` field
  // is already set, ignore the year (per Perl `currentBibEntryField('date')`).
  DefMacro!("\\bib@field@default@year {}", sub[args] {
    if current_entry_field("date").is_some() {
      return Ok(Tokens!());
    }
    let mut date = if args[0].is_some() { args[0].to_string() } else {
      current_entry_field("year").map(|t| t.to_string())
        .or_else(|| current_entry_raw_field("year"))
        .unwrap_or_default()
    };
    let month_lookup = |s: &str| -> Option<&'static str> {
      match s.to_lowercase().as_str() {
        "jan" | "january" => Some("1"),
        "feb" | "february" => Some("2"),
        "mar" | "march" => Some("3"),
        "apr" | "april" => Some("4"),
        "may" => Some("5"),
        "jun" | "june" => Some("6"),
        "jul" | "july" => Some("7"),
        "aug" | "august" => Some("8"),
        "sep" | "september" => Some("9"),
        "oct" | "october" => Some("10"),
        "nov" | "november" => Some("11"),
        "dec" | "december" => Some("12"),
        _ => None,
      }
    };
    let month_str: Option<String> = current_entry_raw_field("month")
      .as_deref()
      .and_then(month_lookup)
      .map(str::to_string)
      .or_else(|| {
        current_entry_field("month").and_then(|t| {
          let s = t.to_string();
          month_lookup(&s).map(str::to_string).or(Some(s))
        })
      });
    if let Some(mstr) = month_str {
      // Pad single digit month with leading 0.
      let mpad = if mstr.len() == 1 && mstr.chars().all(|c| c.is_ascii_digit()) {
        format!("0{mstr}")
      } else { mstr };
      date.push('-');
      date.push_str(&mpad);
      if let Some(day) = current_entry_field("day") {
        let day_s = day.to_string();
        let dpad = if day_s.len() == 1 && day_s.chars().all(|c| c.is_ascii_digit()) {
          format!("0{day_s}")
        } else { day_s };
        date.push('-');
        date.push_str(&dpad);
      }
    }
    // Emit `\bib@field@default@date{<date>}` literally — `Invocation!`
    // would strip the arg here since `\bib@field@default@date` is a
    // parameter-less DefMacro whose expansion expects the value to be
    // sitting in the input stream (so `\bib@@field`'s Digested arg
    // picks it up post-expansion). Mirrors Perl L638:
    // `(T_CS('\bib@field@default@date'), T_BEGIN, Tokenize($date)->unlist, T_END)`.
    let mut out_toks: Vec<Token> = Vec::new();
    out_toks.push(T_CS!("\\bib@field@default@date"));
    out_toks.push(T_BEGIN!());
    // `assembled`: `date` is assembled here from digits and `-` separators.
    out_toks.extend(bib_tex_tokens(TeXString::assembled(date)).unlist());
    out_toks.push(T_END!());
    Ok(Tokens::new(out_toks))
  });

  DefMacro!(
    "\\bib@field@default@howpublished",
    "\\bib@@field{ltx:bib-note}[role=publication]"
  );

  // Part info.
  DefMacro!(
    "\\bib@field@default@chapter",
    "\\bib@@field{ltx:bib-part}[role=chapter]"
  );
  DefMacro!(
    "\\bib@field@default@number",
    "\\bib@@field{ltx:bib-part}[role=number]"
  );
  DefMacro!(
    "\\bib@field@default@volume",
    "\\bib@@field{ltx:bib-part}[role=volume]"
  );
  DefMacro!(
    "\\bib@field@default@part",
    "\\bib@@field{ltx:bib-part}[role=part]"
  );
  DefMacro!(
    "\\bib@field@default@series",
    "\\bib@@field{ltx:bib-part}[role=series]"
  );
  DefMacro!(
    "\\bib@field@default@pages",
    "\\bib@@field{ltx:bib-part}[role=pages]\\bib@@pages"
  );

  // \bib@@pages — Perl L670-674: post-digestion fixup that takes the
  // raw `pages` field, normalises `-` runs to `--` (so the em-dash
  // ligature kicks in), and stuffs the result back into the
  // construction property.
  DefConstructor!("\\bib@@pages{}", "#pages",
  after_digest => sub[whatsit] {
    let raw = current_entry_raw_field("pages").unwrap_or_default();
    // Collapse runs of `-` to `--` (matches Perl `s/-+/--/g`).
    let mut normalised = String::with_capacity(raw.len() + 2);
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
      if c == '-' {
        while chars.peek() == Some(&'-') { chars.next(); }
        normalised.push_str("--");
      } else {
        normalised.push(c);
      }
    }
    // Perl L674: `Digest(Tokenize($pages))` — tokenize (so `\ndash` &co stay
    // live control sequences), then DIGEST. The digest step is load-bearing:
    // `#pages` is a content slot, and `prop_digested!` only renders
    // `Stored::Digested`/`VecDigested` — a `Stored::Tokens` fell through to its
    // catch-all and rendered as NOTHING, so every amsrefs `pages` field came
    // out as an empty `<ltx:bib-part role="pages"/>`. Witness arXiv 2508.17585.
    // Third and last door from `.bib` data into the TeX regime — `\bib@@pages`
    // also re-reads the raw field rather than using the entry line's value, so
    // it escapes too, on the same rule (`escape_bib_data_specials`).
    whatsit.set_property(
      "pages",
      // `assembled`: `normalised` is the raw `pages` field, `-` runs collapsed.
      Stored::Digested(digest(bib_tex_tokens(TeXString::assembled(normalised)))?),
    );
  });

  // Standard BibTeX fields.
  DefMacro!(
    "\\bib@field@default@annote",
    "\\bib@@field{ltx:bib-note}[role=annotation]"
  );

  // crossref — Perl L684-686: emit a `<ltx:bib-related role='host'
  // bibrefs='<key>'>` empty placeholder. Used by post-processing to
  // resolve the cross-reference into the actual bib-related XML.
  DefConstructor!("\\bib@field@default@crossref Semiverbatim",
  sub [document, args] {
    let raw_key = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let clean = clean_bib_key(&raw_key);
    let mut attrs = FxAttrMap::default();
    attrs.insert("role".to_string(), "host".to_string());
    attrs.insert("bibrefs".to_string(), clean);
    bib_add_to_container(document, "ltx:bib-related", None, attrs)?;
  });

  DefConstructor!(
    "\\bib@field@default@key Digested",
    "<ltx:bib-key>#1</ltx:bib-key>"
  );

  DefMacro!(
    "\\bib@field@default@note",
    "\\bib@@field{ltx:bib-note}[role=annotation]"
  );

  DefConstructor!(
    "\\bib@field@default@type Digested",
    "<ltx:bib-type>#1</ltx:bib-type>"
  );

  // Non-standard fields.
  // The three `ltx:bib-extract` fields are read VERBATIM, not digested as TeX.
  //
  // Perl digests them (BibTeX.pool.ltxml L708/716/732) and that is a bug both
  // engines shared: `abstract` and `keywords` are bulk prose, and real BibTeX
  // never lets them reach LaTeX at all. A `.bst` declares a closed ENTRY field
  // list — plain/unsrt/alpha/abbrv all omit `abstract` and `keywords` — so
  // bibtex(1) drops them when writing the `.bbl`, and pdflatex never sees them.
  // Verified by running bibtex 0.99d: the `.bbl` for an entry with
  // `abstract = {... 64.84% ...}` contains author/title/journal/year and no
  // trace of the abstract.
  //
  // Digesting them is therefore an artifact of reading `.bib` DIRECTLY instead
  // of running bibtex+bst, and it is destructive: a `%` in an abstract (a
  // percentage — utterly routine) is a TeX comment, so it eats the rest of the
  // line including the field's closing brace, the entry's group never closes,
  // and `\end{bib@entry}` fails. Entries then stack open and the WHOLE
  // bibliography is lost. Witness 2605.00184 (`warm-ref.bib`, a Mendeley export
  // with an abstract on every entry): 52 entries, 0 emitted, 102 errors — and
  // same-host Perl is worse, 101 errors plus a `too_many_errors` Fatal and no
  // output at all. Perl's own `\bib@field@default@abstract` cannot survive its
  // own input.
  //
  // The KEY is still supported, exactly as Perl supports it — the same
  // `ltx:bib-extract[@role]` element is emitted with its value (recovered via
  // `bib_extract_text`, Perl's own "IGNORE the tokenized data" idiom — see that
  // helper). Only the READING changes: `Verbatim` neutralizes `%` and `\`
  // (`base_parameter_types.rs`, `begin_semiverbatim(Some(&['%', '\\']))`), so
  // the content cannot break the entry. Nothing renders `ltx:bib-extract` —
  // no FMT_SPEC in `make_bibliography.rs` queries it — so losing markup inside
  // it costs nothing.
  //
  // SURPASS-PERL, with pdflatex as ground truth rather than preference.
  // OXIDIZED_DESIGN #73. Guard:
  // `06_cluster_bibliography::bib_abstract_percent_does_not_sink_the_entry`.
  // The value is a macro's argument, never digested (Perl's `\bib@field@default@default` idiom, L346 "IGNORE the
  // tokenized data"): TeX only stores it (biblatex.sty:7871 `\blx@bbl@fielddef`; a `.bst` drops it), so a character
  // that errs where typeset (utf8.def's C1 controls, arXiv 2302.06923, 2304.01940) raises nothing here.
  DefMacro!(
    "\\bib@field@default@abstract Verbatim",
    "\\bib@field@extract{abstract}"
  );
  // `?#rawdata(...)()`: emit NOTHING when the field is empty. `abstract = {},` is a routine reference-manager export
  // (witness 2605.00555 `refs.bib` L956), and an element opened with no content is never closed — every later field
  // then nests inside `ltx:bib-extract`. Same guard fixture case: `emptyabstract`.
  DefConstructor!(
    "\\bib@field@extract{}",
    "?#rawdata(<ltx:bib-extract role='#1'>#rawdata</ltx:bib-extract>)()",
    properties => sub[args] {
      let field = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
      let text = bib_extract_text(&field);
      Ok(if text.is_empty() {
        stored_map!()
      } else {
        stored_map!("rawdata" => Stored::String(pin(&text)))
      })
    }
  );
  DefMacro!("\\bib@field@default@archive", "\\bib@@field{ltx:bib-links}");
  DefMacro!(
    "\\bib@field@default@contents Verbatim",
    "\\bib@field@extract{contents}"
  );
  DefMacro!(
    "\\bib@field@default@copyright",
    "\\bib@@field{ltx:bib-date}[role=copyright]"
  );
  DefMacro!("\\bib@field@default@eprint", "\\bib@@field{ltx:bib-links}");
  DefMacro!(
    "\\bib@field@default@preprint",
    "\\bib@@field{ltx:bib-links}"
  );
  DefMacro!(
    "\\bib@field@default@keywords Verbatim",
    "\\bib@field@extract{keywords}"
  );
  DefMacro!(
    "\\bib@field@default@language",
    "\\bib@@field{ltx:bib-language}"
  );

  DefConstructor!(
    "\\bib@field@default@url Verbatim",
    "<ltx:bib-url href='#1'>Link</ltx:bib-url>"
  );

  DefMacro!(
    "\\bib@field@default@enote",
    "\\bib@@field{ltx:bib-note}[role=electronic-annotation]"
  );

  // Identifiers — doi/isbn/issn/lccn/pii. All take a Semiverbatim
  // value, run it through `process_identifier` (trim+sanitise), and
  // emit a `<ltx:bib-identifier scheme=...>` element. doi additionally
  // builds an https://dx.doi.org/ href and percent-encodes any non
  // url-safe chars.
  DefConstructor!("\\bib@field@default@doi Semiverbatim",
  "<ltx:bib-identifier scheme='doi' id='#id' href='#href'>Document</ltx:bib-identifier>",
  properties => sub[args] {
    let raw = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let id = process_identifier(&raw);
    // Percent-encode `[^0-9a-zA-Z./\-+]` chars for the URL. An address that holds no DOI (`http://hdl.handle.net/…`)
    // is its own link.
    let is_address = id.contains("://");
    let mut href = String::from(if is_address { "" } else { "https://dx.doi.org/" });
    for c in id.chars() {
      let keeps = matches!(c, '.' | '/' | '-' | '+')
        || (is_address && matches!(c, ':' | '?' | '#' | '&' | '=' | '%' | '~' | '_'));
      if c.is_ascii_alphanumeric() || keeps {
        href.push(c);
      } else {
        let mut buf = [0u8; 4];
        for &b in c.encode_utf8(&mut buf).as_bytes() {
          href.push_str(&format!("%{:02X}", b));
        }
      }
    }
    Ok(stored_map!("id" => id, "href" => href))
  });

  DefConstructor!("\\bib@field@default@isbn Semiverbatim",
  "<ltx:bib-identifier scheme='isbn' id='#id'>ISBN #1</ltx:bib-identifier>",
  properties => sub[args] {
    let raw = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    Ok(stored_map!("id" => process_identifier(&raw)))
  });

  DefConstructor!("\\bib@field@default@issn Semiverbatim",
  "<ltx:bib-identifier scheme='issn' id='#id'>ISSN #1</ltx:bib-identifier>",
  properties => sub[args] {
    let raw = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    Ok(stored_map!("id" => process_identifier(&raw)))
  });

  DefConstructor!("\\bib@field@default@lccn Semiverbatim",
  "<ltx:bib-identifier scheme='lccn' id='#id'>LCCN #1</ltx:bib-identifier>",
  properties => sub[args] {
    let raw = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    Ok(stored_map!("id" => process_identifier(&raw)))
  });

  DefConstructor!("\\bib@field@default@pii Semiverbatim",
  "<ltx:bib-identifier scheme='pii' id='#id'>PII #1</ltx:bib-identifier>",
  properties => sub[args] {
    let raw = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    Ok(stored_map!("id" => process_identifier(&raw)))
  });

  // Review (Perl L794-795).
  DefConstructor!(
    "\\bib@field@default@review Digested",
    "<ltx:bib-review>Review #1</ltx:bib-review>"
  );

  // -------- Phase 5: MR / Zbl synthesis + origbibentry --------
  // Perl L803-860. Emits `<ltx:bib-review>` / `<ltx:bib-identifier>`
  // nodes for AMS MathSciNet (mrnumber, mrreviewer) and
  // Zentralblatt (zblno, zblreviewer) fields; embeds a verbatim
  // BibTeX-source roundtrip of the entry as a `<ltx:bib-data role='self'>`.

  // \bib@synthesize@mr — Perl L803-810. Emit \bib@@mr if either
  // mrnumber or mrreviewer is set, else nothing.
  // `untex()`, NOT `to_string()`, on all four MR/Zbl fields. Perl's
  // `currentBibEntryField` returns a plain STRING (`Pre/BibTeX/Entry.pm` L38:
  // `$$self{fieldmap}{$key}`), so `Tokenize($mrnumber)` at L806-807 never had a
  // Tokens round trip to get wrong. Our `current_entry_field` returns `Tokens`,
  // so recovering Perl's string requires `untex()` — `to_string()` drops the
  // space that terminates a control word and welds it to the following text.
  // Witness 2605.11579 (`biblo.bib`), five reviewer names, one per shape:
  // `MRREVIEWER = {Fran\c cois\ Digne}` -> `undefined:\ccois`;
  // `{S. I. Gel\cprime fand}` -> `\cprimefand`; `{Sait Hal\i c\i o\u{g}lu}`
  // -> `\ic` and `\io`; `{Dragomir \v{Z}. \Dbar okovi\'{c}}` -> `\Dbarokovi`.
  // Third site of this defect after `\bib@@names` (PR #399) and dcolumn/overpic
  // (PR #400). Guard: `06_cluster_bibliography::bib_mr_reviewer_accent_survives_reversion`.
  DefMacro!("\\bib@synthesize@mr", sub[_args] {
    let mrnumber = current_entry_field("mrnumber").map(Tokens::untex_string);
    let mrreviewer = current_entry_field("mrreviewer").map(Tokens::untex_string);
    if mrnumber.is_none() && mrreviewer.is_none() {
      return Ok(Tokens!());
    }
    let mr_tks = bib_tex_tokens(mrnumber.unwrap_or_default());
    let rev_tks = match mrreviewer {
      Some(r) => bib_tex_tokens(r),
      None => Tokens!(),
    };
    let inv = Invocation!(T_CS!("\\bib@@mr"), vec![mr_tks, rev_tks]);
    Ok(inv)
  });

  // \bib@@mr {}{} — Perl L812-826. Conditional template:
  //   isreview=true, reviewer set → bib-review (MR with reviewer)
  //   isreview=true, no reviewer → bib-review (plain MR)
  //   isreview=false → bib-identifier (just the MR id)
  // Id may arrive as "MR12345" or "12345" or "12345 (foo)"; strip
  // any MR prefix and a trailing parenthesised note, and flag
  // isreview if a note appears.
  DefConstructor!("\\bib@@mr {}{}",
  "?#isreview\
   (?#reviewer\
     (<ltx:bib-review scheme='mr' id='#id' href='#href'>MathReview (#reviewer)</ltx:bib-review>)\
     (<ltx:bib-review scheme='mr' id='#id' href='#href'>MathReview</ltx:bib-review>))\
   (<ltx:bib-identifier scheme='mr' id='#id' href='#href'>MathReview Entry</ltx:bib-identifier>)",
  properties => sub[args] {
    let raw_id = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let reviewer = args[1].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let mut id = raw_id.trim().to_string();
    let mut isreview = !reviewer.is_empty();
    // Perl regex: /^\s*(?:MR)?(\d+)\s+\(.*\)\s*$/ — strip optional
    // MR prefix; if a trailing `(...)` note exists, flag isreview.
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
      Regex::new(r"^(?:MR)?(\d+)\s+\(.*\)$").unwrap()
    });
    if let Some(caps) = re.captures(&id) {
      id = caps[1].to_string();
      isreview = true;
    }
    let href = format!("https://www.ams.org/mathscinet-getitem?mr={}", id);
    Ok(stored_map!(
      "isreview" => isreview,
      "id" => id,
      "href" => href,
      "reviewer" => reviewer))
  });

  // \bib@synthesize@zbl — Perl L828-835. Same shape as mr but
  // unconditional `isreview` (no MR-style id stripping).
  DefMacro!("\\bib@synthesize@zbl", sub[_args] {
    let zblno = current_entry_field("zblno").map(Tokens::untex_string);
    let zblreviewer = current_entry_field("zblreviewer").map(Tokens::untex_string);
    if zblno.is_none() && zblreviewer.is_none() {
      return Ok(Tokens!());
    }
    let zbl_tks = bib_tex_tokens(zblno.unwrap_or_default());
    let rev_tks = match zblreviewer {
      Some(r) => bib_tex_tokens(r),
      None => Tokens!(),
    };
    let inv = Invocation!(T_CS!("\\bib@@zbl"), vec![zbl_tks, rev_tks]);
    Ok(inv)
  });

  // \bib@@zbl {}{} — Perl L837-845. Simpler than MR; always emits
  // bib-review, but the suffix `(reviewer)` is conditional.
  DefConstructor!("\\bib@@zbl {}{}",
  "?#reviewer\
   (<ltx:bib-review scheme='zbl' id='#id' href='#href'>ZentralBlatt (#reviewer)</ltx:bib-review>)\
   (<ltx:bib-review scheme='zbl' id='#id' href='#href'>ZentralBlatt</ltx:bib-review>)",
  properties => sub[args] {
    let id = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let reviewer = args[1].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let href = format!("https://zbmath.org/{}", id);
    Ok(stored_map!(
      "id" => id,
      "href" => href,
      "reviewer" => reviewer))
  });

  // \bib@field@default@links — Perl L850-851.
  DefConstructor!(
    "\\bib@field@default@links Digested",
    "<ltx:bib-links>#1</ltx:bib-links>"
  );

  // \bib@@origbibentry — Perl L856-860. Embed the BibTeX-source
  // form of the current entry into the XML as `<ltx:bib-data
  // role='self' type='BibTeX'>`. Uses `BibEntry::pretty_print`.
  DefConstructor!("\\bib@@origbibentry",
  "<ltx:bib-data role='self' type='BibTeX'>#bibentry</ltx:bib-data>",
  // Set `#bibentry` in `properties` (before the body) as a `Stored::String` —
  // same fix as `\bib@field@unknownasdata`: the constructor's `#prop`
  // content-insertion drops `Stored::Tokens`, so the old `after_digest` +
  // `Stored::Tokens(...)` left the embedded BibTeX source EMPTY.
  properties => sub[_args] {
    let pp = current_entry()
      .map(|e| e.borrow().pretty_print())
      .unwrap_or_default();
    Ok(stored_map!("bibentry" => Stored::String(pin(&pp))))
  });

  // -------- Phase 6: orchestration (Perl L111-190) --------
  // `\ProcessBibTeXEntry{key}` drives the per-entry pipeline in Perl's two
  // steps (L111-112):
  //   `\bibentry@prepare` — resolve the type alias; run ALL entry preparers
  //     (type → alias → default) in a group, now;
  //   `\bibentry@create` — open `<ltx:bibentry>` (the `{bib@entry}`
  //     environment), dispatch each field via its most specific handler, run
  //     the completers, close.
  // The order is load-bearing: a preparer's `copyCrossrefFields` adds the
  // fields a crossref'd entry inherits (a child `@incollection`'s `year`,
  // `publisher`, `booktitle`), and `\bibentry@create` must read the field list
  // AFTER that, or the inherited fields get no handler (they reached only
  // `<bib-data>`). Guard: `bibliography_crossref::crossref_child_inherits_its_fields`.
  //
  // CURRENT@BIBKEY is a thread-local here, not a group-scoped state value:
  // audit divergence B1 (`current_bib_key` rustdoc +
  // `docs/archive/BIBTEX_PORT_PLAN_2026-06-20.md`).
  DefMacro!(
    "\\ProcessBibTeXEntry Semiverbatim",
    "\\bibentry@prepare{#1}\\bibentry@create{#1}"
  );

  // Perl L114-132.
  DefPrimitive!("\\bibentry@prepare Semiverbatim", sub[args] {
    let key = args[0].to_string();
    let Some(entry_rc) = lookup_entry(&key) else {
      return Ok(Vec::new());
    };
    let origtype = entry_rc.borrow().entry_type.clone();
    let resolved_type = resolve_entry_type(&origtype)?;
    let preparers: Vec<Token> = entry_hooks(&resolved_type, &origtype, "prepare")?
      .iter()
      .map(|cs| T_CS!(cs.as_str()))
      .collect();
    bgroup();
    set_current_entry(&key);
    // `egroup` before propagating, so a failing preparer does not leak the frame.
    let digested = digest(Tokens::from(preparers));
    egroup()?;
    digested?;
    Ok(Vec::new())
  });

  // Perl L134-167.
  DefMacro!("\\bibentry@create Semiverbatim", sub[args] {
    let key = if args[0].is_some() { args[0].to_string() } else {
      return Ok(Tokens!());
    };
    let entry_rc = match lookup_entry(&key) {
      Some(e) => e,
      None => return Ok(Tokens!()),
    };
    let entry = entry_rc.borrow();
    let origtype = entry.entry_type.clone();

    let resolved_type = resolve_entry_type(&origtype)?;

    // Set the current bib key so the per-field handlers (which call
    // `current_entry_field` etc.) see the right entry.
    set_current_entry(&key);

    // Perl L134-166 assembles the entry as TeX *source lines* and hands
    // the join to a fresh Mouth. That is load-bearing, not incidental:
    // the field values come from the document, so they must be tokenized
    // under live catcodes (`\MR{...}` / `\ndash` in an amsrefs entry are
    // real control sequences), and tokenizing lazily from a Mouth is what
    // lets the handlers' `Verbatim`/`Semiverbatim` parameter types set
    // their catcodes *first* — which is what keeps `%`/`#`/`~` in a `url`
    // value intact. Building a pre-tokenized stream with `Explode!`
    // (catcode-12 OTHER throughout) did neither: `\MR{849427}` reached the
    // XML as the literal characters `\MR{849427}`. Witness arXiv 2508.17585.
    //
    // Handler names carry `@`, which is catcode-OTHER under the standard
    // table a Mouth reads with, so — exactly as Perl does — they are
    // invoked through `\csname ...\endcsname` rather than written bare.
    let mut fields: Vec<(&str, String)> = Vec::new();

    // Dispatch each field via the most specific handler. Perl L147-157.
    for (at, (field, value)) in entry.raw_fields.iter().enumerate() {
      if field.starts_with('_') { continue; }  // internal fields
      let candidates = [
        format!("\\bib@field@{}@{}", resolved_type, field),
        if origtype != resolved_type { format!("\\bib@field@{}@{}", origtype, field) } else { String::new() },
        format!("\\bib@field@default@{}", field),
      ];
      // A blank field prints nothing, as the styles' `empty$` tests have it, except where a style prints something for
      // a field that is there but blank (`missing$`, abntex2-num.bst:597-605): `\bib@field@blank@<field>`.
      let is_blank = is_blank_field(value);
      let candidates = if is_blank {
        [format!("\\bib@field@blank@{field}"), String::new(), String::new()]
      } else {
        candidates
      };
      let mut handler: Option<(&str, Rc<dyn Definition>)> = None;
      for c in candidates.iter() {
        if c.is_empty() { continue; }
        if let Some(def) = lookup_definition(&T_CS!(c.as_str()))? {
          handler = Some((c.as_str(), def));
          break;
        }
      }
      let value = &undouble_escaped_ampersand(value);
      match handler {
        Some((h, def)) => {
          let tail = if is_blank { String::new() } else { bib_field_tail(&origtype, field) };
          let v = bib_field_source(&key, field, value, &tail, &def)?;
          let mut line = format!("\\csname {}\\endcsname{{{}}}", &h[1..], v);
          if entry.inverted.contains(&at) {
            line = format!("\\begingroup\\csname lx@bib@names@inverted\\endcsname{line}\\endgroup");
          }
          fields.push((field, line));
        },
        None if is_blank => {},
        None => {
          // Fallback per Perl L157: `\bib@field@default@default{field}{value}`.
          // Both of its slots are `Verbatim`, so the value is passed raw — the
          // same rule `bib_field_source` applies, reached without a lookup.
          fields.push((field, format!(
            "\\csname bib@field@default@default\\endcsname{{{}}}{{{}}}",
            field, value
          )));
        },
      }
    }

    // Dispatch complete macros (Perl L158-164).
    for cs_name in entry_hooks(&resolved_type, &origtype, "complete")? {
      fields.push(("derived", format!("\\csname {}\\endcsname", &cs_name[1..])));
    }

    if lookup_value(BIB_FIELD_DATA).is_some() {
      return Ok(field_bounds::entry_in_bounds(&resolved_type, &key, fields));
    }
    // `\begin{bib@entry}{<type>}{<key>}` … `\end{bib@entry}`
    let mut lines: Vec<String> = vec![format!("\\begin{{bib@entry}}{{{resolved_type}}}{{{key}}}")];
    lines.extend(fields.into_iter().map(|(_, line)| line));
    lines.push("\\end{bib@entry}".to_string());

    // Release the entry borrow before handing control to the gullet.
    drop(entry);
    // Perl L165-166: `openMouth(Mouth->new($tex))` — autoclose (Perl passes
    // no `$noautoclose`), so the mouth pops itself once drained.
    //
    // OPAQUE to a balanced read, which is what Perl's readBalanced is for every
    // mouth (Gullet.pm L465-472 reads the current mouth only). This entry is a
    // self-contained input, not a continuation of the enclosing wrapper, so an
    // unbalanced field must cost only the rest of THIS entry. Left transparent,
    // one runaway argument — a bare `%` in a title is enough, since BibTeX has
    // no comment syntax inside an entry but TeX does — consumed every following
    // `\ProcessBibTeXEntry` and `\end{bibtex@bibliography}` too, so a 3-entry
    // `.bib` produced ONE entry and a single error where Perl produces all three
    // and four errors. Guard: `55_bibtex::runaway_field_costs_only_its_own_entry`.
    //
    // `% & # _` are read as ordinary characters in this mouth — treatment 1 of
    // OXIDIZED_DESIGN #74, "be `bibtex`". BibTeX's lexer has no comment syntax
    // inside an entry, no alignment, no parameters and no subscripts, so the
    // values `PreBibTeX` just handed us hold all four literally. Under TeX's
    // catcodes each misfires: `%` (14) comments out the rest of its line — the
    // field's own closing `}` included — so the entry's group never closes and
    // every later entry nests inside it; `&` (4) is a stray alignment tab and
    // is dropped, so "Taylor & Francis" printed as "Taylor Francis"; `#` (6)
    // reaches the Stomach as a parameter; `_` (8) is a subscript outside math.
    //
    // Witnesses — `%`: 2605.01196 (`doi={%doi:...}`) and 2605.02131 (a
    // percent-encoded URL in a `title`'s `\href`), 28 errors each with Perl
    // breaking identically (29 / 31 same-host), 2605.00879 (103).
    // `&`: 2605.01936 (7), 2605.06249 (3), 2605.00462 / 2605.03054 /
    // 2605.06624 / 2605.08753 / 2605.10409 (1 each).
    // `_`: 2605.06926 (8), 2605.01936 (6), 2605.04604 / 2605.08986 (2 each),
    // 2605.11300 / 2605.05898 (1 each).
    // Same-host Perl and bibtex+pdflatex break the same way on all three — the
    // decision that a field's content is DATA is what overrides them, and it is
    // ours to make because we read the `.bib` directly.
    //
    // Treatment 2 (`escape_bib_data_specials`, applied to the values written
    // into `lines` above) makes the synthesized `.bbl` valid TeX in the first
    // place; this mouth is the safety net under it, covering the values that
    // deliberately go through unescaped — a `url` href, a `doi` id, the inside
    // of a `\url{…}`.
    //
    // Guards: `06_cluster_bibliography::bib_field_percent_is_an_ordinary_character`,
    // `::bib_bare_ampersand_is_literal_data`, `::bib_field_specials_are_data_not_tex`.
    open_mouth_with(
      Mouth::new(&lines.join("\n"), None)?.with_bib_data_literals(),
      true,
      BalancedBoundary::Opaque,
    );
    Ok(Tokens!())
  });

  // One field of a `.bib` entry, digested in bounds of its own (`bibtex/field_bounds.rs`). The `\relax` takes the line's
  // end, a space inside what the field left open.
  DefPrimitive!("\\lx@bib@field{}{}", sub[args] {
    let (field, line) = (args[0].to_string(), s!("{}\\relax", args[1]));
    digest_bib_field(Mouth::new(&line, None)?.with_bib_data_literals(), &field)
  });

  // `{bib@entry}` environment — Perl L185-190. Wraps an entry's
  // dispatched contents in `<ltx:bibentry>`, sets the auto-id via
  // `RefStepCounter('@bibitem')`, and snapshots the key on the
  // Whatsit. The CURRENT@BIBKEY state-value is NOT mirrored here —
  // see audit divergence B1 (Rust uses a thread-local already set by
  // `\ProcessBibTeXEntry`).
  DefEnvironment!("{bib@entry} Semiverbatim Semiverbatim",
  "<ltx:bibentry type='#1' key='#key' class='#class' xml:id='#id'>#body</ltx:bibentry>",
  after_digest_begin => sub[whatsit] {
    let key_arg = whatsit.get_arg(2).map(|a| a.to_string()).unwrap_or_default();
    set_current_entry(&key_arg);
    assign_value(BIB_ENTRY, true, None);
    // An entry of a `.bib` (`{bibtex@bibliography}`), not of a biber `.bbl`: its fields are data (OD 1335).
    if lookup_value(BIB_FIELD_DATA).is_some() {
      assign_value(BIB_FIELD_DATA, key_arg.clone(), None);
    }
    whatsit.set_property("key", Stored::String(pin(&key_arg)));
    // An entry read from an amsrefs database by `\bibselect` (amsrefs_sty.rs) is a library entry: the
    // bibliography prints it when cited, as an entry of a `.bib` (latexml_post make_bibliography).
    if lookup_bool(&s!("BIBENTRY_LIBRARY:{}", key_arg.to_lowercase())) {
      whatsit.set_property("class", Stored::String(pin("ltx_bib_library")));
    }
    // Merge in the {id, refnum, ...} from the @bibitem counter step.
    let id_props = RefStepCounter!("@bibitem")?;
    whatsit.set_properties(id_props);
  });

  // `{bibtex@bibliography}` environment — Perl
  // `BibTeX.pool.ltxml:175-183`. The outer wrapper for the entries
  // emitted by `Pre::BibTeX::toTeX`. Delegates the heavy lifting
  // (id allocation, title resolution, bibstyle/citestyle lookup) to
  // `before_digest_bibliography` / `begin_bibliography_clean` in
  // `latex_constructs.rs`, which already port the Perl helpers used by
  // `\thebibliography`.
  //
  // OXIDIZED_DESIGN #75: `begin_bibliography_clean`, NOT
  // `begin_bibliography` — the `setupPseudoBibitem` half is deliberately
  // skipped here. Perl `BibTeX.pool.ltxml:183` calls the full
  // `beginBibliography`, which `\let`s `\par` AND `\\` to
  // `\par@in@bibliography`, a heuristic that starts a fresh
  // `\save@bibitem{}` whenever it fires. That rescue exists for
  // HAND-WRITTEN `thebibliography` lists whose author separated entries
  // with blank lines instead of `\bibitem`. This body is machine-generated
  // — one `\ProcessBibTeXEntry{key}` per line, never a missing `\bibitem`
  // — so the heuristic can only misfire, and it does: a blank line or a
  // `\\` inside a `.bib` FIELD VALUE injects a spurious `<ltx:bibitem>`
  // mid-field, which the model rejects and which is then never closed, so
  // every later entry nests inside the dangling `<ltx:surname>` /
  // `<ltx:bib-title>` / `<ltx:bib-note>`.
  // Witnesses: 2605.03313 (7 errors), 2605.03693 (7), 2605.11080 (1).
  //
  // A `.bib` is data arXiv's build never reads (pdflatex, no bibtex; DG 2026-12-19), so digesting its fields adds no
  // TeX error (OXIDIZED_DESIGN_DIVERGENCES #1335). While `BIB_FIELD_DATA` is bound, an argument scan meeting a `}` ends
  // before it with a Warning (gullet.rs; `G{\"}unther`, 2605.18416); each field is digested in bounds of its own; a
  // field's `$$x^2$$` stays a display (#1284), and a `$$` TeX never closes is an empty formula (`display_closes`;
  // `$$$\backslash$Lambda $$`, 2605.03831). A biber `.bbl`'s entries (biblatex_sty.rs) are document text pdflatex
  // reads, and keep the errors TeX has there: a value is followed by its format's tail (`bib_field_tail`).
  DefEnvironment!("{bibtex@bibliography}",
  "<ltx:bibliography xml:id='#id' \
     bibstyle='#bibstyle' citestyle='#citestyle' sort='#sort'>\
     <ltx:title font='#titlefont' _force_font='1'>#title</ltx:title>\
     <ltx:biblist>#body</ltx:biblist>\
   </ltx:bibliography>",
  before_digest => sub {
    crate::latex_constructs::before_digest_bibliography()?;
    provide_mathscinet_export_macros()?;
  },
  after_digest_begin => sub[whatsit] {
    crate::latex_constructs::begin_bibliography_clean(whatsit)?;
    assign_value(BIB_FIELD_DATA, String::new(), None);
  });
});

/// The macros MathSciNet's `.bib` export defines in its `@preamble` (`\def\cprime{$'$}`, the Vietnamese double
/// accent `\cftil`) and its fields use — `MRREVIEWER = {A.\ A.\ Arsen\cprime ev}`, `FJOURNAL =
/// {Differentsial\cprime nye Uravneniya}`, `MRREVIEWER = {Nguy\cftil en Qu\^oc Th\'ang}` — for a `.bib` whose
/// entries were copied without it (2609.00627, 2609.11266; 15 2609 papers erred). Provided while the bibliography's
/// entries are digested only, each where it is free (an `@preamble`, `mathscinet.sty` or the document's own definition
/// wins), never always-on (the stub `latex_constructs_rust_only.rs` retracted; user ruling 2026-10-06). The letters
/// are `mathscinet_sty`'s (ʹ, ʺ); `\cftil{e}` is ễ, a tilde over the circumflex, as the export's box construction draws.
fn provide_mathscinet_export_macros() -> Result<()> {
  for (proto, body) in [
    ("\\cprime", "\u{02B9}"),
    ("\\Cprime", "\u{02B9}"),
    ("\\cdprime", "\u{02BA}"),
    ("\\Cdprime", "\u{02BA}"),
    ("\\cftil{}", "\\~{\\^{#1}}"),
  ] {
    let (cs, params) = parse_prototype(proto, true)?;
    if lookup_meaning(&cs).is_none() {
      def_macro(
        cs,
        params,
        ExpansionBody::Tokens(mouth::tokenize_internal(body)),
        None,
      )?;
    }
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  fn fresh() { reset(); }

  #[test]
  fn entry_round_trips_fields_and_raw_fields() {
    fresh();
    let mut e = BibEntry::new("Smith2020", "article");
    e.add_field("title", Tokens::new(Vec::new())); // placeholder Tokens
    e.add_raw_field("title", "On Examples");
    e.add_raw_field("year", "2020");
    assert_eq!(e.key, "Smith2020");
    assert_eq!(e.entry_type, "article");
    assert_eq!(e.get_raw_field("title"), Some("On Examples"));
    assert_eq!(e.get_raw_field("year"), Some("2020"));
    assert_eq!(e.get_raw_field("missing"), None);
    let names: Vec<&str> = e.field_names().collect();
    assert_eq!(names, vec!["title"]);
  }

  #[test]
  fn current_entry_round_trip() {
    fresh();
    let mut e = BibEntry::new("MyKey", "book");
    e.add_raw_field("year", "1999");
    register_entry("MyKey", e);
    let cur = current_entry().expect("current entry registered");
    assert_eq!(cur.borrow().key, "MyKey");
    assert_eq!(current_entry_raw_field("year").as_deref(), Some("1999"));
    clear_current_entry();
    assert!(current_entry().is_none());
    // Re-set via set_current_entry
    assert!(set_current_entry("MyKey"));
    assert!(current_entry().is_some());
    // Unknown key
    assert!(!set_current_entry("Nope"));
  }

  #[test]
  fn normalized_key_makes_lookup_case_insensitive() {
    fresh();
    register_entry("FooBar", BibEntry::new("FooBar", "article"));
    // Perl NormalizeBibKey lowercases; both `foobar` and `FOOBAR`
    // resolve to the same entry.
    assert!(lookup_entry("foobar").is_some());
    assert!(lookup_entry("FOOBAR").is_some());
    assert!(lookup_entry("foo bar").is_some()); // SPACES_RE strips ws
    assert!(lookup_entry("Other").is_none());
  }

  #[test]
  fn copy_crossref_fields_pulls_from_parent() {
    fresh();
    // Set up a parent with author + journal, then a child with
    // crossref=parent. copy_crossref_fields should copy author into
    // child but not overwrite child's existing journal.
    let mut parent = BibEntry::new("Parent2020", "article");
    parent.add_raw_field("author", "Parent A.");
    parent.add_raw_field("journal", "Parent Journal");
    register_entry("Parent2020", parent);

    let mut child = BibEntry::new("Child2020", "article");
    child.add_raw_field("crossref", "Parent2020");
    child.add_raw_field("journal", "Child Journal");
    register_entry("Child2020", child);

    copy_crossref_fields(&["author", "journal"]);

    let c = current_entry().unwrap();
    assert_eq!(c.borrow().get_raw_field("author"), Some("Parent A."));
    // child's journal NOT overwritten
    assert_eq!(c.borrow().get_raw_field("journal"), Some("Child Journal"));
  }

  #[test]
  fn copy_crossref_handles_missing_crossref() {
    fresh();
    register_entry("Solo", BibEntry::new("Solo", "article"));
    // No-op: no crossref → no panic, no copy
    copy_crossref_fields(&["author", "title"]);
    let c = current_entry().unwrap();
    assert_eq!(c.borrow().get_raw_field("author"), None);
  }

  #[test]
  fn copy_crossref_handles_self_crossref() {
    fresh();
    let mut e = BibEntry::new("Loop", "article");
    e.add_raw_field("crossref", "Loop");
    e.add_raw_field("title", "Self-referential");
    register_entry("Loop", e);
    // Should NOT recurse / overwrite. Silently skip.
    copy_crossref_fields(&["title"]);
    let c = current_entry().unwrap();
    assert_eq!(c.borrow().get_raw_field("title"), Some("Self-referential"));
  }

  #[test]
  fn current_entry_returns_none_outside_block() {
    fresh();
    assert!(current_entry().is_none());
    assert!(current_entry_field("title").is_none());
    assert!(current_entry_raw_field("title").is_none());
  }

  // --- process_bib_name_list tests (Perl `processBibNameList`) ---

  #[test]
  fn name_first_last() {
    let r = process_bib_name_list("Jane Smith");
    assert_eq!(r.names.len(), 1);
    assert_eq!(r.names[0].given, "Jane");
    assert_eq!(r.names[0].surname, "Smith");
    assert_eq!(r.names[0].lineage, "");
    assert!(!r.etal);
  }

  #[test]
  fn name_last_comma_first() {
    let r = process_bib_name_list("Smith, Jane");
    assert_eq!(r.names.len(), 1);
    assert_eq!(r.names[0].given, "Jane");
    assert_eq!(r.names[0].surname, "Smith");
    assert_eq!(r.names[0].lineage, "");
  }

  #[test]
  fn name_with_lineage() {
    let r = process_bib_name_list("Smith, Jr., Bob");
    assert_eq!(r.names.len(), 1);
    assert_eq!(r.names[0].surname, "Smith");
    assert_eq!(r.names[0].lineage, "Jr.");
    assert_eq!(r.names[0].given, "Bob");
  }

  #[test]
  fn name_with_von_particle() {
    // "First von Last" — lowercase `von` triggers the split:
    // first = ["Ludwig"], rest = ["von", "Beethoven"] → surname.
    let r = process_bib_name_list("Ludwig von Beethoven");
    assert_eq!(r.names.len(), 1);
    assert_eq!(r.names[0].given, "Ludwig");
    assert_eq!(r.names[0].surname, "von Beethoven");
  }

  #[test]
  fn name_all_capital_falls_back_to_last_word() {
    // No lowercase word — last word becomes surname per Perl
    // L909 `push(@pwords, pop(@first)) unless @pwords;`.
    let r = process_bib_name_list("John Q Public");
    assert_eq!(r.names.len(), 1);
    assert_eq!(r.names[0].given, "John Q");
    assert_eq!(r.names[0].surname, "Public");
  }

  #[test]
  fn multiple_names_separated_by_and() {
    let r = process_bib_name_list("Jane Smith and John Doe and Alice Brown");
    assert_eq!(r.names.len(), 3);
    assert_eq!(r.names[0].surname, "Smith");
    assert_eq!(r.names[1].surname, "Doe");
    assert_eq!(r.names[2].surname, "Brown");
    assert!(!r.etal);
  }

  #[test]
  fn etal_others_marker() {
    let r = process_bib_name_list("Jane Smith and others");
    assert_eq!(r.names.len(), 1);
    assert_eq!(r.names[0].surname, "Smith");
    assert!(r.etal);
  }

  #[test]
  fn etal_etal_single_word_marker() {
    // Perl's etal regex (`^(others|et\s*al\.?)$/i`) requires the
    // whole "et al" token to be ONE word — splitWords splits on
    // whitespace so "et al." becomes two words and the regex
    // doesn't fire. Match Perl-faithful: only `etal` / `etal.` as
    // a single word triggers etal detection. The multi-word
    // "et al." case becomes a second author with surname="et al."
    // — same as Perl LaTeXML.
    let r = process_bib_name_list("Smith and etal.");
    assert_eq!(r.names.len(), 1);
    assert_eq!(r.names[0].surname, "Smith");
    assert!(r.etal);
  }

  #[test]
  fn et_al_multi_word_is_not_etal_per_perl() {
    // Perl-faithful: split words case stays as a second "author".
    let r = process_bib_name_list("Smith and et al.");
    assert_eq!(r.names.len(), 2);
    assert_eq!(r.names[0].surname, "Smith");
    assert_eq!(r.names[1].surname, "et al.");
    assert!(!r.etal);
  }

  #[test]
  fn braced_group_stays_atomic() {
    // BibTeX convention: `{De Long}` is a single surname token, the
    // braces protect "De" from being treated as a separate (capital)
    // word. After unwrapping for the lowercase check, it starts with
    // 'D' which is uppercase, so it falls into the "First Last"
    // branch and our heuristic puts the whole `{De Long}` as
    // surname.
    let r = process_bib_name_list("John {De Long}");
    assert_eq!(r.names.len(), 1);
    assert_eq!(r.names[0].given, "John");
    assert_eq!(r.names[0].surname, "{De Long}");
  }

  #[test]
  fn tilde_treated_as_space() {
    // `~` is the LaTeX non-breaking space; BibTeX names use it for
    // initials. Perl's splitWords treats it as a hard space.
    let r = process_bib_name_list("J.~K. Rowling");
    assert_eq!(r.names.len(), 1);
    assert_eq!(r.names[0].given, "J. K.");
    assert_eq!(r.names[0].surname, "Rowling");
  }

  #[test]
  fn empty_input_returns_empty_list() {
    let r = process_bib_name_list("");
    assert!(r.names.is_empty());
    assert!(!r.etal);
  }

  // --- bib_container_xpath (find-or-create xpath construction) ---

  #[test]
  fn xpath_bare_tag_when_no_attrs() {
    let attrs = FxAttrMap::default();
    assert_eq!(bib_container_xpath("ltx:bib-name", &attrs), "ltx:bib-name");
  }

  #[test]
  fn xpath_single_attr() {
    let mut attrs = FxAttrMap::default();
    attrs.insert("role".to_string(), "authors".to_string());
    assert_eq!(
      bib_container_xpath("ltx:bib-related", &attrs),
      "ltx:bib-related[@role='authors']"
    );
  }

  #[test]
  fn xpath_sorts_attr_keys_for_cache_stability() {
    // Perl's `sort keys %attr` ensures the same (type,role) pair
    // always produces the same xpath, regardless of hash iteration
    // order. We mirror that — alphabetic order by attribute name.
    let mut attrs = FxAttrMap::default();
    attrs.insert("type".to_string(), "book".to_string());
    attrs.insert("role".to_string(), "host".to_string());
    let xpath = bib_container_xpath("ltx:bib-related", &attrs);
    assert_eq!(xpath, "ltx:bib-related[@role='host' and @type='book']");
  }

  // --- escape_bib_data_specials (the `.bib`-data -> TeX-source boundary) ---

  #[test]
  fn escape_specials_bare_are_escaped() {
    assert_eq!(
      escape_bib_data_specials("AT&T AT1G01010_v2 95% #3"),
      r"AT\&T AT1G01010\_v2 95\% \#3"
    );
  }

  /// `^` is `_`'s twin — data to `bibtex(1)`, "Script … can only appear in math
  /// mode" to TeX — but its escape is NOT `\` + the character: `\^` is the
  /// circumflex accent, so `\^o` would silently render "ô" instead of "^o".
  /// The braces are load-bearing too: without them `\textasciicircum` would
  /// absorb a following letter into the control word.
  #[test]
  fn escape_specials_caret_is_textasciicircum_not_an_accent() {
    assert_eq!(
      escape_bib_data_specials("x^2 and ^o"),
      r"x\textasciicircum{}2 and \textasciicircum{}o"
    );
    assert!(!escape_bib_data_specials("^o").starts_with(r"\^"));
  }

  /// Idempotency. Most real `.bib` files already write `\&`, `\%`, `\_` — a
  /// blind escaper would turn `\&` into `\\&`, i.e. a line break followed by an
  /// ampersand. Escaping twice must equal escaping once.
  #[test]
  fn escape_specials_is_idempotent() {
    let once = escape_bib_data_specials("AT&T at 95% with x_1 and x^2");
    assert_eq!(escape_bib_data_specials(&once), once);
    assert_eq!(
      escape_bib_data_specials(r"AT\&T at 95\% with x\_1"),
      r"AT\&T at 95\% with x\_1"
    );
    // Both spellings a `.bib` uses for an already-escaped caret survive: the
    // control WORD is copied whole, the control SYMBOL as a pair.
    assert_eq!(
      escape_bib_data_specials(r"x\textasciicircum{}2"),
      r"x\textasciicircum{}2"
    );
    assert_eq!(escape_bib_data_specials(r"x\^{}2"), r"x\^{}2");
  }

  /// The tricky case the idempotency rule has to get right: in `\\&` the `\\`
  /// is a genuine line break, so the `&` after it is BARE and must be escaped —
  /// the second backslash is not an escape character, it is escaped itself.
  #[test]
  fn escape_specials_double_backslash_then_bare_special() {
    assert_eq!(
      escape_bib_data_specials(r"break \\& more"),
      r"break \\\& more"
    );
    assert_eq!(escape_bib_data_specials(r"break \\_x"), r"break \\\_x");
    assert_eq!(
      escape_bib_data_specials(r"break \\^x"),
      r"break \\\textasciicircum{}x"
    );
  }

  /// Math is the other hazard: `_`/`^` inside `$…$` are a real subscript and
  /// superscript and must stay catcode 8/7, while the same characters outside
  /// are data.
  #[test]
  fn escape_specials_skips_math() {
    assert_eq!(
      escape_bib_data_specials("Bounds on $x_1+x_2$ for AT1G_v2"),
      r"Bounds on $x_1+x_2$ for AT1G\_v2"
    );
    assert_eq!(
      escape_bib_data_specials("display $$a_1$$ then b_2"),
      r"display $$a_1$$ then b\_2"
    );
    assert_eq!(
      escape_bib_data_specials(r"open \(x_1\) then y_2"),
      r"open \(x_1\) then y\_2"
    );
    assert_eq!(
      escape_bib_data_specials("Bounds on $x^2+y_1$ for 10^6 cells"),
      r"Bounds on $x^2+y_1$ for 10\textasciicircum{}6 cells"
    );
    assert_eq!(
      escape_bib_data_specials(r"open \[x^2\] then y^3"),
      r"open \[x^2\] then y\textasciicircum{}3"
    );
  }

  // --- unmatched `$` is currency, not a math shift (OXIDIZED_DESIGN #79) ----
  //
  // One stray `$` used to open an inline-math group that never closed, and
  // since a `.bib` is digested as ONE unit the leak crossed `\end{bib@entry}`
  // and swallowed every following entry: ~100 `isn't allowed in <ltx:XMath>`,
  // the 100-error cap, and a Fatal. Witness 2605.00166 (0 -> 103 errors).

  /// A balanced field must keep behaving exactly as before — this is the
  /// regression risk of the whole change.
  #[test]
  fn escape_specials_balanced_math_is_untouched() {
    assert_eq!(
      escape_bib_data_specials("Bounds on $x_1+x_2$ for AT1G_v2"),
      r"Bounds on $x_1+x_2$ for AT1G\_v2"
    );
    assert_eq!(
      escape_bib_data_specials("display $$a_1$$ then b_2"),
      r"display $$a_1$$ then b\_2"
    );
    // Four toggles, all paired.
    assert_eq!(
      escape_bib_data_specials("$X$-band and $Y$-band"),
      "$X$-band and $Y$-band"
    );
  }

  /// The witness: a lone currency dollar in an `annote`.
  #[test]
  fn escape_specials_lone_dollar_is_currency_not_math() {
    assert_eq!(
      escape_bib_data_specials("costs of the order of $10 million."),
      r"costs of the order of \$10 million."
    );
    // …and the escaped form stays escaped (idempotency).
    assert_eq!(
      escape_bib_data_specials(r"costs of the order of \$10 million."),
      r"costs of the order of \$10 million."
    );
  }

  /// With an odd count, the digit tell picks the currency dollar and leaves a
  /// genuine math span alone — in BOTH orders, which is why "demote the last
  /// toggle" alone would be wrong.
  #[test]
  fn escape_specials_digit_dollar_is_preferred_over_the_last() {
    assert_eq!(escape_bib_data_specials("$x$ costs $10"), r"$x$ costs \$10");
    assert_eq!(
      escape_bib_data_specials("costs $10 and $x$"),
      r"costs \$10 and $x$"
    );
  }

  /// Two ADJACENT inline formulas are four toggles, not three: `$x$$y$` is how
  /// exporters spell a juxtaposition, and TeX reads the middle `$$` as
  /// close-then-open (a bib entry is `restricted_horizontal`, so there is no
  /// display math to pair off). Pairing them made the count odd and demoted a
  /// real math shift, leaving math open for the rest of the bibliography —
  /// audit family F1, witnesses 2605.01115 / 2605.00125 / 2605.03129.
  #[test]
  fn escape_specials_adjacent_inline_math_is_two_spans_not_a_display() {
    assert_eq!(escape_bib_data_specials("a $x$$y$ b"), "a $x$$y$ b");
    // Google Scholar's brace mangle (2605.03129) and backslash mangle
    // (2605.00125), plus the APS exporter juxtaposition (2605.27979).
    assert_eq!(
      escape_bib_data_specials(r"The crescendo $\{$Multi-Turn$\}$$\{$LLM$\}$ attack"),
      r"The crescendo $\{$Multi-Turn$\}$$\{$LLM$\}$ attack"
    );
    assert_eq!(
      escape_bib_data_specials(r"${\mathrm{La}}_{2}$${\mathrm{CuO}}_{4}$"),
      r"${\mathrm{La}}_{2}$${\mathrm{CuO}}_{4}$"
    );
    // The scripting rule still holds across the seam: `_` between the two
    // spans is text, inside them it is a subscript.
    assert_eq!(
      escape_bib_data_specials("$a_1$_mid_$b_2$"),
      r"$a_1$\_mid\_$b_2$"
    );
  }

  /// A display pair contributes TWO characters to the balance, so a field that
  /// mixes one with a stray `$` still comes out even for digestion.
  #[test]
  fn escape_specials_display_pair_counts_two_toward_balance() {
    assert_eq!(escape_bib_data_specials("$$a$$ and $b"), r"$$a$$ and \$b");
  }

  #[test]
  fn escape_specials_all_currency_dollars_demote() {
    assert_eq!(
      escape_bib_data_specials("$1 and $2 and $3"),
      r"\$1 and \$2 and \$3"
    );
  }

  /// No digit anywhere: the trailing toggle is the one left without a partner.
  #[test]
  fn escape_specials_unmatched_dollar_without_a_digit_falls_back_to_the_last() {
    assert_eq!(escape_bib_data_specials("a $ b"), r"a \$ b");
    assert_eq!(
      escape_bib_data_specials("$x$ and a stray $ here"),
      r"$x$ and a stray \$ here"
    );
  }

  /// Demoting must not strand the `_`/`^` rule: text after the demoted `$` is
  /// OUT of math, so its scripting characters are data again.
  #[test]
  fn escape_specials_demoted_dollar_leaves_following_text_out_of_math() {
    assert_eq!(
      escape_bib_data_specials("cost $10 for x_1"),
      r"cost \$10 for x\_1"
    );
  }

  /// Markup passes through by construction — the escaper never touches `\`,
  /// `{` or `}`, so control words and their braces are untouched, and a
  /// space-form accent keeps the space that terminates its control word.
  #[test]
  fn escape_specials_leaves_markup_and_accents_alone() {
    assert_eq!(
      escape_bib_data_specials(r"\emph{Drosophila} genetics"),
      r"\emph{Drosophila} genetics"
    );
    assert_eq!(escape_bib_data_specials(r"{\v S}pakov"), r"{\v S}pakov");
    assert_eq!(escape_bib_data_specials(r"\ndash 693"), r"\ndash 693");
    // …but a special INSIDE an ordinary command's argument is still data.
    assert_eq!(escape_bib_data_specials(r"\emph{AT&T}"), r"\emph{AT\&T}");
  }

  /// url.sty reads `\url`'s argument verbatim, so it is a nested DATA region
  /// and a percent-encoded `%20` inside it must NOT become `\%20`.
  /// `\href`'s SECOND argument is prose and is still escaped.
  #[test]
  fn escape_specials_skips_a_verbatim_argument() {
    assert_eq!(
      escape_bib_data_specials(r"\url{http://x.org/a%20b?c=1&d=2^3}"),
      r"\url{http://x.org/a%20b?c=1&d=2^3}"
    );
    assert_eq!(
      escape_bib_data_specials(r"\href{http://x.org/a%20b}{AT&T}"),
      r"\href{http://x.org/a%20b}{AT\&T}"
    );
  }

  // --- recase_title (Perl `\bib@@title` body) ---

  #[test]
  fn recase_asis_is_identity() {
    assert_eq!(
      recase_title("On The Theory Of LATEX", TitleCaseMode::AsIs),
      "On The Theory Of LATEX"
    );
  }

  #[test]
  fn recase_uppercase_is_all_caps() {
    assert_eq!(
      recase_title("Hello World", TitleCaseMode::Uppercase),
      "HELLO WORLD"
    );
  }

  #[test]
  fn recase_lowercase_is_all_lower() {
    assert_eq!(
      recase_title("Hello WORLD", TitleCaseMode::Lowercase),
      "hello world"
    );
  }

  #[test]
  fn recase_capitalize1_is_change_case_t() {
    // bibtex(1), TeX Live 2025, unsrt.bst; Perl's scan gives "ON the theory", "graphs: a survey", "Ngram", "BERT".
    for (entered, printed) in [
      ("ON THE THEORY OF NUMBERS", "On the theory of numbers"),
      ("Graphs and Trees: A Survey", "Graphs and trees: A survey"),
      ("ngram models: the Next Step", "ngram models: the next step"),
      ("BERT:Pre-training of Models", "Bert:pre-training of models"),
    ] {
      assert_eq!(recase_title(entered, TitleCaseMode::Capitalize1), printed);
    }
  }

  #[test]
  fn recase_counts_an_accented_letter_as_one_of_its_word() {
    // (BibTeX 0.99e, plain.bst: "Über die Ökonomie der Österreichischen École", "étude sur les Équations")
    for (entered, printed) in [
      (
        "Über Die Ökonomie Der ÖSTERREICHISCHEN École",
        "Über die Ökonomie der Österreichischen École",
      ),
      ("étude Sur les Équations", "étude sur les Équations"),
      ("Schrödinger Operators On ℝ", "Schrödinger operators on ℝ"),
    ] {
      assert_eq!(recase_title(entered, TitleCaseMode::Capitalize1), printed);
    }
  }

  #[test]
  fn recase_capitalize_caps_every_word() {
    assert_eq!(
      recase_title("on the theory of numbers", TitleCaseMode::Capitalize),
      "On The Theory Of Numbers"
    );
  }

  #[test]
  fn recase_preserves_braced_groups() {
    // BibTeX convention: `{SomeName}` is opaque — the contents stay
    // verbatim regardless of mode.
    assert_eq!(
      recase_title("THE {LaTeX} BOOK", TitleCaseMode::Capitalize1),
      "The {LaTeX} book"
    );
  }

  /// A bare control word is re-cased only when the re-cased command exists:
  /// `\O` becomes `\o` as BibTeX's `change.case$` makes it, `\LaTeXe` stays
  /// (an undefined `\latexe` stops pdflatex). Witness lshort-german/l2kurz.
  #[test]
  fn recase_keeps_a_control_word_whose_recased_name_is_undefined() {
    let defined = |name: &str| name == "o";
    assert_eq!(
      recase_title_with(
        "Imported Graphics in \\LaTeXe, \\TeX and \\O Stergaard \\\"Ost \\\\Line",
        TitleCaseMode::Capitalize1,
        defined
      ),
      "Imported graphics in \\LaTeXe, \\TeX and \\o stergaard \\\"ost \\\\line"
    );
  }

  /// `recase_title` must survive EVERY character width at every scanner
  /// position — the deterministic stand-in for a property test.
  ///
  /// The hazard is small and fully enumerable (4 widths x 6 positions x 5
  /// modes), so a table gives complete coverage of it where random generation
  /// would only sample; and it needs no new dev-dependency, which for this tree
  /// means no addition to the license inventory or `cargo-deny` surface.
  ///
  /// What it is guarding: the scanner used to walk raw BYTE indices, and its
  /// `\<char>` arm advanced a fixed one byte past the backslash — fine for
  /// `\&`, fatal for `\“`, where the cursor landed inside the codepoint and the
  /// next `&title[a..b]` slice PANICKED, aborting the whole document. Witness
  /// 2605.22125 from the 2026-07-26 sandbox sweep. The scanner is now written
  /// on `char_indices` (see `CharCursor`), so the class is gone structurally
  /// rather than patched at the one arm that happened to fire.
  ///
  /// Perl is immune by construction: `\bib@@title` (BibTeX.pool.ltxml
  /// L293-333) works in characters, not bytes.
  #[test]
  fn recase_title_handles_every_character_width_at_every_position() {
    // One representative per UTF-8 encoded length.
    let chars = ['a', 'é', '“', '𝔄'];
    let modes = [
      TitleCaseMode::AsIs,
      TitleCaseMode::Uppercase,
      TitleCaseMode::Lowercase,
      TitleCaseMode::Capitalize,
      TitleCaseMode::Capitalize1,
    ];
    for c in chars {
      // Each position exercises a different scanner arm: after a backslash
      // (the arm that broke), inside a word run, in a brace group, in math,
      // as bare punctuation, and at end-of-input.
      for title in [
        format!("\\{c} tail"),      // `\<char>` escape  <-- the witness shape
        format!("word\\{c}more"),   // escape mid-word
        format!("{{brace {c}}} x"), // inside a braced group
        format!("$math {c}$ x"),    // inside math
        format!("bare {c} text"),   // standalone
        format!("trailing \\{c}"),  // escape at end of input
      ] {
        for mode in modes {
          // Returning at all is the primary assertion: the bug was a panic.
          let out = recase_title(&title, mode);
          // And nothing may be dropped — a "fix" that skips the escape would
          // pass a panic-only check while silently eating the author's text.
          // Checked across case forms, since re-casing is the function's JOB:
          // `Uppercase` turns `a` into `A`, which is not a loss.
          let survives = out.contains(c)
            || c.to_lowercase().all(|lc| out.contains(lc))
            || c.to_uppercase().all(|uc| out.contains(uc));
          assert!(
            survives,
            "recase_title({title:?}, {mode:?}) lost {c:?}: {out:?}"
          );
        }
      }
    }
    // A lone trailing backslash: the `peek_second` guard's edge.
    for mode in modes {
      assert_eq!(recase_title("x \\", mode).matches('\\').count(), 1);
    }
  }

  #[test]
  fn recase_preserves_math_groups() {
    // `$...$` math: copied verbatim.
    let title = "Proof Of $L^2$ {$L^2$}";
    assert_eq!(
      recase_title(title, TitleCaseMode::Lowercase),
      "proof of $L^2$ {$L^2$}"
    );
    assert_eq!(
      recase_title(title, TitleCaseMode::Capitalize1),
      "Proof of $L^2$ {$L^2$}"
    );
  }

  #[test]
  fn recase_handles_cs_escape_in_word() {
    // `\foo` should be consumed as part of the word run.
    // Lowercase mode → entire word run including the `\foo`
    // becomes lowercase (per Perl's `lc($1)`).
    let r = recase_title("Hello \\TeX World", TitleCaseMode::Lowercase);
    assert_eq!(r, "hello \\tex world");
  }

  #[test]
  fn recase_empty_string() {
    assert_eq!(recase_title("", TitleCaseMode::Capitalize1), "");
  }

  // --- TitleCaseMode::parse ---

  #[test]
  fn title_case_mode_parse_known_values() {
    assert_eq!(TitleCaseMode::parse("asis"), TitleCaseMode::AsIs);
    assert_eq!(TitleCaseMode::parse("uppercase"), TitleCaseMode::Uppercase);
    assert_eq!(TitleCaseMode::parse("lowercase"), TitleCaseMode::Lowercase);
    assert_eq!(
      TitleCaseMode::parse("capitalize"),
      TitleCaseMode::Capitalize
    );
    assert_eq!(
      TitleCaseMode::parse("capitalize1"),
      TitleCaseMode::Capitalize1
    );
  }

  #[test]
  fn title_case_mode_parse_unknown_falls_back_to_capitalize1() {
    // Perl: `LookupValue(...) || 'capitalize1'` — but if a non-empty
    // garbage value is stored, Perl treats it as that string. We
    // treat unknown strings as `capitalize1` to avoid silent
    // misbehavior; matches the documented default per L286.
    assert_eq!(TitleCaseMode::parse(""), TitleCaseMode::Capitalize1);
    assert_eq!(TitleCaseMode::parse("nonsense"), TitleCaseMode::Capitalize1);
  }

  // --- BibEntry::pretty_print (Perl `prettyPrint` for `\bib@@origbibentry`) ---

  #[test]
  fn pretty_print_no_fields_is_empty_braced() {
    let e = BibEntry::new("Solo", "misc");
    // Trailing newline included — Perl `Pre/BibTeX/Entry.pm:64` appends `"}\n"`
    // on every entry, fields or not.
    assert_eq!(e.pretty_print(), "@misc{Solo}\n");
  }

  #[test]
  fn pretty_print_emits_bibtex_source_shape() {
    let mut e = BibEntry::new("Smith2020", "article");
    e.add_raw_field("author", "John Smith");
    e.add_raw_field("title", "On Examples");
    e.add_raw_field("year", "2020");
    let out = e.pretty_print();
    // Order matches insertion order (Vec<(String,String)>). Field names are
    // right-justified to width 10 so the `=` aligns (Perl source-reconstruction
    // shape): author→4sp, title→5sp, year→6sp; entry `}` follows the last value,
    // and the whole thing ends with a newline (Perl `Entry.pm:64` `. "}\n"`).
    assert_eq!(
      out,
      "@article{Smith2020,\n    author = {John Smith},\n     title = {On Examples},\n      year = {2020}}\n"
    );
  }

  #[test]
  fn pretty_print_skips_underscore_internal_fields() {
    // `_raw_keyvals` is a Phase-2-stub-internal field added by the
    // amsrefs `\bib{}{}{}` closure; it shouldn't surface in
    // `\bib@@origbibentry`'s BibTeX-source output.
    let mut e = BibEntry::new("X", "misc");
    e.add_raw_field("_raw_keyvals", "author=John");
    e.add_raw_field("title", "T");
    let out = e.pretty_print();
    assert!(!out.contains("_raw_keyvals"));
    assert!(out.contains("title = {T}"));
  }

  // --- process_identifier (Perl L784) ---

  #[test]
  fn identifier_data_drops_tex_escapes_and_braces() {
    assert_eq!(
      identifier_data(r"10.1007/978-3-642-29849-3\{_}10"),
      "10.1007/978-3-642-29849-3_10"
    );
    assert_eq!(identifier_data(r"10.1000/a{\_}b"), "10.1000/a_b");
    assert_eq!(identifier_data(r"10.1000/c\_d"), "10.1000/c_d");
    // Markup around the identifier is left for the field's reader.
    assert_eq!(
      identifier_data(r"\href{https://doi.org/10.1/x}{10.1/x}"),
      r"\href{https://doi.org/10.1/x}{10.1/x}"
    );
  }

  #[test]
  fn an_identifier_loses_the_resolver_before_it() -> Result<()> {
    for value in [
      "10.1145/3579522",
      "https://doi.org/10.1145/3579522",
      "http://dx.doi.org/10.1145/3579522",
      "https://www.doi.org/10.1145/3579522",
      "doi.org/10.1145/3579522",
      "doi:10.1145/3579522",
      "DOI: 10.1145/3579522",
      "http://doi.acm.org/10.1145/3579522",
      "https://doi-org.proxy.example.edu/10.1145/3579522",
    ] {
      assert_eq!(
        identifier_in_markup(value.to_string())?,
        "10.1145/3579522",
        "{value}"
      );
    }
    // no resolver before it: a DOI whose suffix looks like one, a handle, an ISBN
    for value in [
      "10.1000/10.1234/a",
      "http://hdl.handle.net/2065/29115",
      "978-3-16-148410-0",
    ] {
      assert_eq!(identifier_in_markup(value.to_string())?, value);
    }
    Ok(())
  }

  #[test]
  fn process_identifier_trims_whitespace() {
    assert_eq!(process_identifier("  10.1234/foo  "), "10.1234/foo");
    assert_eq!(process_identifier("\tabc\n"), "abc");
    assert_eq!(process_identifier("no-whitespace"), "no-whitespace");
    assert_eq!(process_identifier(""), "");
  }

  // --- parse_amsrefs_keyvals ---

  #[test]
  fn parse_kv_simple_pairs() {
    let r = parse_amsrefs_keyvals("author = {Smith}, year = 2020");
    assert_eq!(r, vec![
      ("author".to_string(), "Smith".to_string()),
      ("year".to_string(), "2020".to_string()),
    ]);
  }

  #[test]
  fn parse_kv_lowercases_keys() {
    let r = parse_amsrefs_keyvals("Author={S}, TITLE={T}");
    assert_eq!(r[0].0, "author");
    assert_eq!(r[1].0, "title");
  }

  #[test]
  fn parse_kv_preserves_braced_commas() {
    // Internal commas in `{...}` shouldn't split the value.
    let r = parse_amsrefs_keyvals("author = {Smith, John and Doe, Jane}, year=2020");
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].1, "Smith, John and Doe, Jane");
    assert_eq!(r[1].1, "2020");
  }

  #[test]
  fn parse_kv_nested_braces() {
    let r = parse_amsrefs_keyvals("title = {On {Foo} bar}");
    assert_eq!(r, vec![("title".to_string(), "On {Foo} bar".to_string())]);
  }

  #[test]
  fn parse_kv_unbraced_value() {
    let r = parse_amsrefs_keyvals("year = 1999, volume = 12");
    assert_eq!(r, vec![
      ("year".to_string(), "1999".to_string()),
      ("volume".to_string(), "12".to_string()),
    ]);
  }

  #[test]
  fn parse_kv_empty_input() {
    assert!(parse_amsrefs_keyvals("").is_empty());
    assert!(parse_amsrefs_keyvals("   ").is_empty());
    assert!(parse_amsrefs_keyvals(",,, ,").is_empty());
  }

  fn pairs(source: &str) -> Vec<(String, String)> { parse_amsrefs_keyvals(source) }

  fn owned(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected
      .iter()
      .map(|(k, v)| (k.to_string(), v.to_string()))
      .collect()
  }

  #[test]
  fn parse_kv_suffix_directly_behind_a_braced_value() {
    let fields = [
      ("author", "Li, L."),
      (AMSREFS_AUX, "inverted={yes}"),
      ("year", "1"),
    ];
    for source in [
      "author={Li, L.}*{inverted={yes}}, year={1}",
      "author={Li, L.}* \n{inverted={yes}} year={1},",
    ] {
      assert_eq!(pairs(source), owned(&fields), "{source}");
    }
    // one character is an argument; a blank value drops its suffix; the last field of the entry
    assert_eq!(
      pairs("note={}*{language={de}}, title={T}*x"),
      owned(&[("note", ""), ("title", "T"), (AMSREFS_AUX, "x")])
    );
    // no suffix: inside the value, or behind a bare one
    assert_eq!(
      pairs("note={See *{this}}, pages={1*}, year=1*{x}"),
      owned(&[("note", "See *{this}"), ("pages", "1*"), ("year", "1*{x}")])
    );
  }

  #[test]
  fn parse_kv_misplaced_suffix_is_a_problem_and_no_field() {
    let star = (AMSREFS_PROBLEM, "Invalid key name character `*'");
    for blank in [" ", "\n  "] {
      let source = format!("author={{A}}{blank}*{{inverted={{yes}}}}, year={{1}}");
      assert_eq!(
        pairs(&source),
        owned(&[("author", "A"), star, ("year", "1")])
      );
    }
    assert_eq!(
      pairs("author={A}*{a}*{b}, year={1}"),
      owned(&[("author", "A"), (AMSREFS_AUX, "a"), star, ("year", "1")])
    );
  }

  #[test]
  fn parse_kv_keys_and_equal_signs_as_rkeyval() {
    assert_eq!(
      pairs(r"month* = {May}, date=={2020} , title = = {T}"),
      owned(&[("month*", "May"), ("date", "2020"), ("title", "T")])
    );
    let noequal = (AMSREFS_PROBLEM, "Missing equal sign");
    let nokey = (AMSREFS_PROBLEM, "Missing key name");
    assert_eq!(
      pairs(r"number{1}, \bib{b}{article}{title={N}}, {x}, year={1}"),
      owned(&[
        noequal,
        ("number", "1"),
        noequal,
        nokey,
        nokey,
        nokey,
        ("year", "1")
      ])
    );
  }

  #[test]
  fn parse_kv_returns_only_balanced_text() {
    assert_eq!(
      pairs(r"title={Half $[0,1\}$ x}, note=a {b, c} d, edition=2\ , year={1}"),
      owned(&[
        ("title", r"Half $[0,1\}$ x"),
        ("note", "a {b, c} d"),
        ("edition", r"2\ "),
        ("year", "1"),
      ])
    );
  }

  #[test]
  fn amsrefs_name_order() {
    for (name, expected) in [
      ("Lawson, H. Blaine, Jr.", Some("Lawson, Jr., H. Blaine")),
      (
        "Lawson, H.~Blaine, {Jr.}, ",
        Some("Lawson, {Jr.}, H.~Blaine"),
      ),
      ("{Vega, de la}, V, III", Some("{Vega, de la}, III, V")),
      (r"Mac\,Lane, {S, T}, Sr.", Some(r"Mac\,Lane, Sr., {S, T}")),
      ("York, Jr., James W.", None),
      ("York, II, James W.", None),
      ("Smith, V., Jr.", Some("Smith, Jr., V.")),
      ("Smith, John", None),
      ("Smith, John,", None),
      ("Smith, , Jr.", None),
      ("Smith, John, Jr., MD", Some("Smith, Jr., John")),
      ("York, Jr., James W., MD", Some("York, Jr., James W.")),
      ("Smith, John, Jr. and Doe, Ann", None),
      ("Bourbaki", None),
    ] {
      assert_eq!(amsrefs_name_as_bibtex(name).as_deref(), expected, "{name}");
    }
  }

  #[test]
  fn parse_kv_key_without_value() {
    let r = parse_amsrefs_keyvals("draft, year=2020");
    assert_eq!(r, vec![
      ("draft".to_string(), String::new()),
      ("year".to_string(), "2020".to_string()),
    ]);
  }
}
