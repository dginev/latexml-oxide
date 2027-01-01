//! Pre-BibTeX: low-level `.bib` file parser.
//!
//! Perl: `LaTeXML/blib/lib/LaTeXML/Pre/BibTeX.pm` (~350 LOC) +
//! `LaTeXML/blib/lib/LaTeXML/Pre/BibTeX/Entry.pm` (~70 LOC).
//!
//! Responsible for the lowest-level parsing of BibTeX files: scans
//! `.bib` source, identifies `@preamble`, `@string`, `@comment`, and
//! entry blocks, performs `@string`-macro substitution, and stores
//! parsed entries. It does NOT analyze fields semantically — that is
//! `BibTeX.pool.ltxml` (Rust: `bibtex.rs`).
//!
//! Per Perl `Pre/BibTeX.pm` L23-32, the result `toTeX()` is wrapped in
//! a `\begin{bibtex@bibliography}…\end{bibtex@bibliography}` block
//! whose body is a sequence of `\ProcessBibTeXEntry{<key>}` macro
//! calls. The bibtex.rs orchestration then drives field dispatch +
//! XML construction from the registered `BibEntry`.
//!
//! ## Faithful-port notes
//!
//! - `parse_entry_type` / `parse_entry_name` / `parse_field_name` character classes are
//!   byte-for-byte the Perl regex `[BIBNAME_re ++ BIBNOISE_re]` (Perl L221-222). Entry-name
//!   additionally allows `"#%&'()={` (Perl L233); field-name additionally allows `&` (Perl L238).
//!   Entry-type and field-name are lower-cased; entry-name preserves case at the parse layer (the
//!   registry then normalises via `register_entry`).
//!
//! - `parse_string` reads `"…"` (allowing balanced `{…}` inside that defeat the closing quote) OR
//!   `{…}` (balanced braces, outer braces stripped) — exact match for Perl L252-274.
//!
//! - `parse_value` concatenates simple values separated by `#`. A simple value is either a
//!   delimited string or a name; a name matching `^\d+$` is taken literally, otherwise looked up in
//!   the macro table.
//!
//! - `skip_junk` is greedy: everything up to the next `@` is discarded (Perl L335-346: "anything
//!   until @ as an implied comment").

use std::{
  cell::{Cell, RefCell},
  collections::VecDeque,
};

use latexml_core::s;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::{
  biber::Request,
  bibtex::{BibEntry, register_entry},
};

thread_local! {
  /// The cited-key filter for the next `.bib` digestion — see
  /// [`set_wanted_keys`]. `None` means "digest every entry".
  static WANTED_KEYS: RefCell<Option<HashSet<String>>> = const { RefCell::new(None) };
  /// Whether [`WANTED_KEYS`] is the whole list, as the document's BibTeX style made it ([`set_listed_keys`]).
  static KEYS_ARE_THE_LIST: Cell<bool> = const { Cell::new(false) };
  /// What biblatex asks biber for, and then the keys of the list biber made ([`list_as_biber`]).
  static BIBER: RefCell<Option<Request>> = const { RefCell::new(None) };
  static BIBER_LIST: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

/// Restrict the next [`PreBibTeX::to_tex`] to the entries a document actually
/// cites — what `bibtex(1)` itself has always done.
///
/// A `.bib` is a *library*, not a document: `anthology.bib` ships 80,558 ACL
/// entries and the citing paper wants 10 of them. Parsing all of them is cheap
/// (a string scan), but DIGESTING all of them is not — since the raw `.bib` is
/// converted through the engine rather than by a string parser, each entry now
/// costs a full expand/digest/construct cycle. Measured on 2605.07796
/// (`anthology.bib`, 43.6 MB, 80 576 entries, 13 cited): 112 s and 4.8 GB RSS,
/// which trips the memory budget and yields **zero** bibentries — the paper
/// loses its whole bibliography and the conversion is killed by the 60 s
/// timeout. The same shape covers 59 of the 69 papers in the corpus's
/// `never_completed_with_retries` bucket (median 80 597 entries each).
///
/// `bibtex(1)` reads the `.aux`'s `\citation` records and emits only those
/// entries (plus `crossref` targets, plus everything under `\nocite{*}`), so
/// filtering here is *more* faithful to the real pipeline than digesting the
/// library whole. Every entry is still REGISTERED — registration is a HashMap
/// insert of already-parsed strings, and keeping it complete is what lets
/// `crossref` and any by-key lookup still resolve against an uncited entry.
///
/// Pass `None` to digest everything (`\nocite{*}`, or no citation record at
/// all). Cleared by [`clear_wanted_keys`]; the caller must do so, since the
/// engine State is shared with the outer document.
pub fn set_wanted_keys(keys: Option<Vec<String>>) {
  WANTED_KEYS.with(|w| {
    *w.borrow_mut() = keys.map(|ks| ks.iter().map(|k| k.to_lowercase()).collect());
  });
}

/// [`set_wanted_keys`] for the list a BibTeX style made: an entry whose `crossref` parent is not in it stands alone.
pub fn set_listed_keys(keys: Vec<String>) {
  set_wanted_keys(Some(keys));
  KEYS_ARE_THE_LIST.set(true);
}

/// The next `.bib` is read for biblatex: its list is the one biber makes, given back by [`take_biber_list`].
pub fn list_as_biber(request: Request) {
  BIBER.set(Some(request));
  BIBER_LIST.set(None);
}

/// The keys in the order biber lists them, where [`list_as_biber`] asked for a list.
pub fn take_biber_list() -> Option<Vec<String>> { BIBER_LIST.take() }

/// Drop the cited-key filter installed by [`set_wanted_keys`].
pub fn clear_wanted_keys() {
  BIBER.set(None);
  WANTED_KEYS.with(|w| *w.borrow_mut() = None);
  KEYS_ARE_THE_LIST.set(false);
  crate::bibtex::set_printed_titles(Vec::new());
}

/// The months' macros.
pub(crate) const MONTHS: [(&str, &str); 12] = [
  ("jan", "January"),
  ("feb", "February"),
  ("mar", "March"),
  ("apr", "April"),
  ("may", "May"),
  ("jun", "June"),
  ("jul", "July"),
  ("aug", "August"),
  ("sep", "September"),
  ("oct", "October"),
  ("nov", "November"),
  ("dec", "December"),
];

/// Default `@string`-style macros, populated on every new
/// `PreBibTeX`. Mirrors Perl L34-57 `%default_macros`.
fn default_macros() -> HashMap<String, String> {
  let pairs: &[(&str, &str)] = &[
    ("acmcs", "ACM Computing Surveys"),
    ("acta", "Acta Informatica"),
    ("cacm", "Communications of the ACM"),
    ("ibmjrd", "IBM Journal of Research and Development"),
    ("ibmsj", "IBM Systems Journal"),
    ("ieeese", "IEEE Transactions on Software Engineering"),
    ("ieeetc", "IEEE Transactions on Computers"),
    (
      "ieeetcad",
      "IEEE Transactions on Computer-Aided Design of Integrated Circuits",
    ),
    ("ipl", "Information Processing Letters"),
    ("jacm", "Journal of the ACM"),
    ("jcss", "Journal of Computer and System Sciences"),
    ("scp", "Science of Computer Programming"),
    ("sicomp", "SIAM Journal on Computing"),
    ("tocs", "ACM Transactions on Computer Systems"),
    ("tods", "ACM Transactions on Database Systems"),
    ("tog", "ACM Transactions on Graphics"),
    ("toms", "ACM Transactions on Mathematical Software"),
    ("toois", "ACM Transactions on Office Information Systems"),
    (
      "toplas",
      "ACM Transactions on Programming Languages and Systems",
    ),
    ("tcs", "Theoretical Computer Science"),
  ];
  MONTHS
    .iter()
    .chain(pairs)
    .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
    .collect()
}

/// The `MACRO {name} {"value"}` definitions of the `.bst` named `style`, found beside the document or through kpathsea;
/// `None` when there is no style name or no such file. Names are in lower case, as BibTeX macro names are
/// case-insensitive (and `parse_field_name` lower-cases uses).
fn bst_macros(style: &str) -> Option<HashMap<String, String>> {
  Some(macro_values(crate::bibtex::bst::find_style(style)?))
}

fn macro_values(style: crate::bibtex::bst::Style) -> HashMap<String, String> {
  style
    .macros
    .into_iter()
    .map(|(name, value)| {
      (
        name,
        latexml_core::mouth::decode_input_bytes(&value).to_string(),
      )
    })
    .collect()
}

/// Match Perl's `%CLOSE = ("{" => "}", "(" => ")")` (L154).
fn close_for(open: char) -> char {
  match open {
    '{' => '}',
    '(' => ')',
    _ => open,
  }
}

/// List of `(field-name, value)` pairs returned by `parse_fields`.
/// Aliased to keep the clippy::type_complexity check happy on
/// `parse_fields`' tuple return.
type BibFieldList = Vec<(String, String)>;

/// `Pre::BibTeX` — low-level .bib parser state.
///
/// Perl object hash keys → Rust fields:
/// * `source` → `source`
/// * `file`   → `file_label` (display only)
/// * `lines`  → `lines` (remaining tail; current line lives in `line`)
/// * `line`   → `line` (current scan buffer)
/// * `lineno` → `lineno`
/// * `preamble`  → `preamble`
/// * `entries`   → `entries` as `(type, key, fields, rawfields)` quadruples
/// * `macros`    → `macros`
/// * `parsed` flag → `parsed`
pub struct PreBibTeX {
  pub source:       Option<String>,
  pub file_label:   String,
  /// The unread tail, popped from the FRONT one physical line at a time.
  /// A `VecDeque` (not a `Vec`) because `Vec::remove(0)` shifts the whole
  /// remainder per line, making a `.bib` parse O(lines²): a 16k-entry file
  /// took 1.42 s, 15× the per-entry cost of a 1k-entry one. `pop_front` is
  /// O(1) and makes it linear.
  lines:            VecDeque<String>,
  line:             String,
  lineno:           usize,
  pub preamble:     Vec<String>,
  pub entries:      Vec<ParsedEntry>,
  macros:           HashMap<String, String>,
  parsed:           bool,
  /// Raw-source witness for `parse_value`. When `Some`, it holds the
  /// value's starting `line` plus every continuation `extend_line`
  /// has appended since — so `line` stays a true *suffix* of it, and
  /// the consumed span is `witness[..witness.len() - line.len()]`.
  /// Without this, a value spanning physical lines made `line` longer
  /// than (and unrelated to) the snapshot it was diffed against.
  raw_witness:      Option<String>,
  /// biber's reader treats `%` to the end of the line as a comment between an
  /// entry's tokens (`@Book{a2004,% see also …`); bibtex 0.99d, and Perl's
  /// `skipWhite` (BibTeX.pm:320-330), do not, and lose the entry (windycity: 27
  /// entries). Set when the document uses biblatex, whose `.bib` biber reads
  /// (DIVERGENCES #296).
  percent_comments: bool,
  /// The undefined macros `parse_value` met in the value being parsed: an
  /// `@string` or `@preamble` reports them at once, an entry keeps them for
  /// `to_tex` (`ParsedEntry::undefined_macros`).
  undefined_macros: Vec<(String, usize)>,
  /// Whether the `MACRO`s of the bibliography style are known: its `.bst` was
  /// read, or the reader is biber's (`percent_comments`), whose only macros are
  /// the month names. When not (no style, or a `.bst` that cannot be found) a
  /// name the `.bib` leaves undefined may be the style's, so it is reported as a
  /// Warning.
  style_known:      bool,
}

/// One parsed entry. Mirrors Perl `LaTeXML::Pre::BibTeX::Entry` (only
/// the data is kept here; processed‐Tokens fields live in
/// `bibtex::BibEntry` and are populated by the pool orchestration).
#[derive(Debug, Clone)]
pub struct ParsedEntry {
  pub entry_type:       String,
  pub key:              String,
  /// (field-name, macro-expanded-value) — Perl `fieldlist`.
  pub fields:           Vec<(String, String)>,
  /// (field-name, raw-source-value, *before* macro expansion) — Perl
  /// `rawfieldlist`.
  pub raw_fields:       Vec<(String, String)>,
  /// The undefined `@string` macros its fields use, with their line: reported
  /// only if the entry is digested (`to_tex`), as bibtex reports them only for
  /// the entries it reads for the `.bbl`.
  pub undefined_macros: Vec<(String, usize)>,
}

/// Parse errors. The Perl side calls `Error(...)` (recoverable) for
/// most issues; we surface them as `Err` instead so the caller can
/// decide whether to keep parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BibParseError {
  /// `parse_match` couldn't find any of `delims` at the head of the
  /// current line.
  Expected { delims: String, lineno: usize },
  /// `parse_value` saw neither a delimited string nor a name.
  ExpectedValue { lineno: usize },
  /// `parse_string` saw something that wasn't `"` or `{`.
  ExpectedDelimitedString { lineno: usize },
  /// `extend_line` hit EOF while scanning a string.
  UnexpectedEof { lineno: usize },
  /// An `@string`/`@preamble` used a name that isn't a defined macro. Perl
  /// emits an Error and defaults the value to the name itself, and so do we;
  /// this variant only carries the parse out once that Error has escalated to
  /// a Fatal (too many errors).
  UndefinedMacro { name: String, lineno: usize },
}

impl PreBibTeX {
  /// Perl `newFromString` (L77-86).
  pub fn new_from_string(s: &str) -> Self {
    let mut lines: VecDeque<String> = s.split('\n').map(String::from).collect();
    let first = lines.pop_front().unwrap_or_default();
    Self {
      source: None,
      file_label: s!("<anonymous>"),
      lines,
      line: first,
      lineno: 1,
      preamble: Vec::new(),
      entries: Vec::new(),
      macros: default_macros(),
      parsed: false,
      raw_witness: None,
      percent_comments: false,
      undefined_macros: Vec::new(),
      style_known: true,
    }
  }

  /// Perl `newFromFile` (L60-75). Reads the file at `path` directly;
  /// search-path resolution is the caller's responsibility (we do not
  /// reach into `state` here so the parser stays unit-testable).
  ///
  /// Decoded via `decode_input_bytes`, not `read_to_string`: a `.bib` has no
  /// `\inputencoding` to declare, real `bibtex` is 8-bit clean, and a strict
  /// UTF-8 read turns one stray Cp1252 byte into a lost bibliography
  /// (witness 2605.00490).
  pub fn new_from_file(path: &str) -> std::io::Result<Self> {
    let content = latexml_core::mouth::decode_input_bytes(&std::fs::read(path)?);
    let mut me = Self::new_from_string(&content);
    me.source = Some(path.to_string());
    me.file_label = path.to_string();
    Ok(me)
  }

  /// Perl `newFromGullet` (L89-104). Drains *raw* lines from the
  /// gullet mouths (with `close_mouth` between exhausted mouths) and
  /// builds a `PreBibTeX` from the concatenated body. Mirrors the
  /// integration point in `Core.pm` L160-162: after `InputContent`
  /// has opened a mouth onto the `.bib` file, drain that mouth here.
  ///
  /// Requires that the calling thread has a live `State`/gullet
  /// (i.e. is being run as part of a `digest_file` flow). Not
  /// available from `#[cfg(test)]` unit tests.
  pub fn new_from_gullet(name: &str) -> Self {
    use latexml_core::gullet;
    let mut lines: Vec<String> = Vec::new();
    while gullet::has_more_input() {
      while let Some(line) = gullet::read_raw_line_decoded() {
        lines.push(s!("{line}\n"));
      }
      // `close_mouth` may pop a stacked mouth; we then re-check
      // `has_more_input` on the next iteration. Forced=false is fine
      // because we've drained the mouth to EOF.
      let _ = gullet::close_mouth(false);
    }
    let joined = lines.join("");
    let mut me = Self::new_from_string(&joined);
    me.source = Some(name.to_string());
    me.file_label = name.to_string();
    // `BIBSTYLE` is set by `\printbibliography` in the one-process run
    // (`biblatex`, or `biblatex-giveninits`: biblatex_sty.rs
    // `\biblatex@printbibliography`); a split post session (`--whatsin=xml`)
    // only has biblatex loaded from the preloads.
    // With no `\bibliographystyle`, a class's implicit one (REVTeX's apsrev,
    // revtex4_support_sty.rs `record_implicit_bibstyle`) supplies the MACROs.
    let named_style = latexml_core::state::lookup_string("BIBSTYLE");
    let bibstyle = if named_style.is_empty() {
      latexml_core::state::lookup_string("lx@implicit@bibstyle")
    } else {
      named_style
    };
    me.percent_comments =
      bibstyle.starts_with("biblatex") || latexml_core::state::package_loaded("biblatex");
    // bibtex(1) runs the style's `MACRO` commands before its `READ` of the
    // `.bib`s, so `journal = apj` resolves against the `.bst` in force
    // (btxhak.tex:174-177 "all MACRO commands … must precede the READ
    // command"; :236 "The user's database may override any definition").
    // Perl seeds only its fixed `%default_macros` (BibTeX.pm:34-57) and so
    // raises `undefined` for every abbreviation a journal style supplies;
    // resolving the style first keeps the report for the names that really
    // are undefined. The style's value wins over the default, as in bibtex
    // (IEEEtran.bst:238 `MACRO {jan} {"Jan."}`). A biblatex `.bib` is read by
    // biber, which knows only the month names (Perl's defaults cover them).
    if !me.percent_comments {
      match bst_macros(&bibstyle) {
        Some(macros) => me.macros.extend(macros),
        None => me.style_known = false,
      }
    }
    me
  }

  /// Convenience for callers that want both the entries AND the
  /// `\begin{bibtex@bibliography}…\end{...}` wrapper TeX.
  pub fn into_parsed(mut self) -> Result<Self, BibParseError> {
    self.parse_top_level()?;
    Ok(self)
  }

  // ---- toString / locator ---------------------------------------------------

  /// Perl `toString` (L106-108).
  pub fn to_string_label(&self) -> String {
    s!(
      "Bibliography[{}]",
      self.source.as_deref().unwrap_or("<Unknown>")
    )
  }

  /// Perl `getLocator` (L125-129). We don't model the full
  /// `LaTeXML::Common::Locator` here; just `(source, lineno)`.
  pub fn locator(&self) -> (Option<&str>, usize) { (self.source.as_deref(), self.lineno) }

  // ---- top-level parse ------------------------------------------------------

  /// Perl `parseTopLevel` (L138-151).
  ///
  /// DIVERGENCE (OXIDIZED_DESIGN #58): a malformed entry is reported and
  /// **resynced at the next `@`** instead of aborting the file. Perl lets the
  /// first parse error propagate out of `parseTopLevel`, so a single unbalanced
  /// `{` anywhere in a `.bib` silently costs every LATER entry — the tail of the
  /// bibliography just disappears. Real BibTeX does not: on "I was expecting a
  /// `,' or a `}'" it reports the error and skips to the next entry
  /// (`bibtex.web`), which is the behaviour authors' `.bbl` files are built
  /// against. `skip_junk` is already exactly that resync, so the loop simply
  /// keeps going. The malformed entry itself is dropped (as BibTeX drops it).
  /// The resync is the divergence; the report is not: each lost entry raises
  /// the Error Perl raises at the point of failure (`parseMatch`'s
  /// `Error('expected', $delims, …)`, BibTeX.pm:248; `extendLine`'s
  /// `Error('unexpected', '<EOF>', …)`, :292), so the paper is flagged as one
  /// whose bibliography lost entries. Corpus: 19 papers / 298 messages carried
  /// the former `Warning:bibtex:unbalanced`.
  pub fn parse_top_level(&mut self) -> Result<(), BibParseError> {
    while self.skip_junk() {
      let typ = match self.parse_entry_type() {
        Some(t) => t,
        None => continue,
      };
      let outcome = match typ.as_str() {
        "preamble" => self.parse_preamble(),
        "string" => self.parse_macro(),
        "comment" => self.parse_comment(),
        _ => self.parse_entry(&typ),
      };
      match outcome {
        Ok(()) => {},
        // Already reported, and the report escalated to a Fatal (too many
        // errors): stop, as Perl's `Fatal` would.
        Err(BibParseError::UndefinedMacro { .. }) => break,
        Err(e) => {
          // The lost entry's macros are not reported: bibtex skips it whole.
          self.undefined_macros.clear();
          if self.report_parse_error(&e).is_err() {
            break;
          }
        },
      }
    }
    self.parsed = true;
    Ok(())
  }

  /// Report a parse error as Perl does, with Perl's `category:object` and
  /// message; the locator line names WHICH entry is lost, since the caller
  /// resyncs at the next `@`. NB the diagnostic macros take a pre-formatted
  /// message and append further args as detail LINES — they do not
  /// interpolate `{}`, so every message is built with `s!` first.
  fn report_parse_error(&self, error: &BibParseError) -> latexml_core::Result<()> {
    let (category, object, message) = match error {
      // BibTeX.pm:248 `Error('expected', $delims, undef, "Expected one of " . join(' ', split(//, $delims)))`
      BibParseError::Expected { delims, .. } => {
        let one_of = delims
          .chars()
          .map(String::from)
          .collect::<Vec<_>>()
          .join(" ");
        ("expected", delims.clone(), s!("Expected one of {one_of}"))
      },
      // BibTeX.pm:315 `Error('expected', '<value>', undef, "Expected a BibTeX value")`
      BibParseError::ExpectedValue { .. } => {
        ("expected", s!("<value>"), s!("Expected a BibTeX value"))
      },
      // BibTeX.pm:269-270
      BibParseError::ExpectedDelimitedString { .. } => (
        "expected",
        s!("<delimitedstring>"),
        s!("Expected a string delimited by \"..\", (..) or {{..}}"),
      ),
      // BibTeX.pm:292-293 `Error('unexpected', '<EOF>', undef, "Input ended while parsing string")`
      BibParseError::UnexpectedEof { .. } => (
        "unexpected",
        s!("<EOF>"),
        s!("Input ended while parsing string"),
      ),
      BibParseError::UndefinedMacro { name, .. } => (
        "unexpected",
        name.clone(),
        s!("The BibTeX macro '{name}' is not defined"),
      ),
    };
    self.report_at(
      true,
      category,
      &object,
      &message,
      self.lineno,
      "resyncing at the next '@'",
    );
    Ok(())
  }

  /// Emit a diagnostic at the `.bib`'s own line (`at refs.bib; line 9`, #794; a bare
  /// `\bibliography` name stays bare), not at the
  /// anonymous string the reader was handed — an improvement on Perl, whose report
  /// says `at String; line 0 col 1` (OXIDIZED_DESIGN #518).
  /// The cap bookkeeping is `emit_error`'s (no `Error!` here: its location is
  /// the gullet's).
  fn report_at(
    &self,
    error: bool,
    category: &str,
    object: &str,
    message: &str,
    lineno: usize,
    detail: &str,
  ) {
    let file = std::path::Path::new(&self.file_label)
      .file_name()
      .and_then(|name| name.to_str())
      .unwrap_or(&self.file_label);
    let text = s!("{message}\n\tat {file}; line {lineno}\n\t{detail}\n");
    if error {
      latexml_core::common::error::emit_error(category, object, &text);
    } else {
      latexml_core::common::error::emit_warn(category, object, &text);
    }
  }

  /// BibTeX.pm:307-310: an undefined macro is an Error, and the recovery
  /// leaves the name as-is. bibtex(1) only warns ("Warning--string name
  /// "june" is undefined") and uses the empty string, so this is a Warning
  /// with the name kept as the value (OXIDIZED_DESIGN #1096, KNOWN_PERL_ERRORS #1292;
  /// DG 2026-11-19: `june`, `sept`, … in some 190 run-397 papers). The table
  /// holds the `.bst`'s `MACRO`s (see `new_from_gullet`), so only a name
  /// neither the style nor the `.bib` defines lands here. Reported for an
  /// `@string`/`@preamble` and for a digested entry only: Perl reports every
  /// entry's, but bibtex reads only the cited ones — a 41 MB `crypto.bib`
  /// against an older `abbrev3.bib` (2606.21799) has a thousand uses in
  /// uncited entries.
  fn report_undefined_macro(&self, name: &str, lineno: usize) -> latexml_core::Result<()> {
    let message = if self.style_known {
      s!("The BibTeX macro '{name}' is not defined")
    } else {
      s!(
        "The BibTeX macro '{name}' is not defined by the .bib, and the bibliography style that may define it is unknown"
      )
    };
    self.report_at(
      false,
      "unexpected",
      name,
      &message,
      lineno,
      "its name is kept as the value",
    );
    Ok(())
  }

  /// Perl `parsePreamble` (L158-164).
  fn parse_preamble(&mut self) -> Result<(), BibParseError> {
    let open = self.parse_match("({")?;
    let (value, _raw) = self.parse_value()?;
    self.preamble.push(value);
    self.report_undefined_macros()?;
    self.parse_match(&close_for(open).to_string())?;
    Ok(())
  }

  /// Perl `parseMacro` (L168-174).
  fn parse_macro(&mut self) -> Result<(), BibParseError> {
    let open = self.parse_match("({")?;
    let (fields, _raw) = self.parse_fields("@string", open)?;
    for (name, value) in fields {
      self.macros.insert(name, value);
    }
    self.report_undefined_macros()
  }

  /// Report the undefined macros of the `@string`/`@preamble` just parsed: bibtex
  /// reads those whatever is cited.
  fn report_undefined_macros(&mut self) -> Result<(), BibParseError> {
    for (name, lineno) in std::mem::take(&mut self.undefined_macros) {
      if self.report_undefined_macro(&name, lineno).is_err() {
        return Err(BibParseError::UndefinedMacro { name, lineno });
      }
    }
    Ok(())
  }

  /// Perl `parseComment` (L177-181). The value is parsed and discarded.
  ///
  /// An **undelimited** `@Comment` is not an error: BibTeX simply ignores
  /// everything after `@comment` up to the next entry (`bibtex.web` never
  /// scans it), and `.bib` files in the wild use bare separator banners like
  /// `@Comment ------AAAAAA------`. Perl demands a delimited string here and
  /// errors out; we discard the junk and carry on, which `skip_junk` in the
  /// caller does anyway. OXIDIZED_DESIGN #60, witness 2605.06974 (26 such
  /// banners, each costing the entry that followed it).
  fn parse_comment(&mut self) -> Result<(), BibParseError> {
    self.skip_white();
    if self.line.starts_with('"') || self.line.starts_with('{') {
      let _ = self.parse_string()?;
    }
    Ok(())
  }

  /// Perl `parseEntry` (L185-193).
  fn parse_entry(&mut self, entry_type: &str) -> Result<(), BibParseError> {
    let open = self.parse_match("({")?;
    let key = self.parse_entry_name().unwrap_or_default();
    self.parse_match(",")?;
    let (fields, raw_fields) = self.parse_fields("@entry", open)?;
    self.entries.push(ParsedEntry {
      entry_type: entry_type.to_string(),
      key,
      fields,
      raw_fields,
      undefined_macros: std::mem::take(&mut self.undefined_macros),
    });
    Ok(())
  }

  /// Perl `parseFields` (L195-209).
  fn parse_fields(
    &mut self,
    for_: &str,
    open: char,
  ) -> Result<(BibFieldList, BibFieldList), BibParseError> {
    let mut fields = Vec::new();
    let mut raw_fields = Vec::new();
    let close = close_for(open);
    loop {
      let name = match self.parse_field_name() {
        Some(n) if !n.is_empty() => n,
        _ => break,
      };
      self.parse_match("=")?;
      let (value, raw) = self.parse_value()?;
      // (BibTeX keeps the spaces at the ends of an `@string`)
      let value = if for_ == "@string" {
        value
      } else {
        trim_field(&value)
      };
      fields.push((name.clone(), value));
      raw_fields.push((name, raw));
      self.skip_white();
      // Perl: `($$self{line} =~ s/^,//) && skipWhite && ($$self{line} !~ /^\Q$CLOSE{$open}\E/)`
      if !self.consume_prefix(",") {
        break;
      }
      self.skip_white();
      if self.line.starts_with(close) {
        break;
      }
    }
    self.parse_match(&close.to_string())?;
    Ok((fields, raw_fields))
  }

  // ---- low-level lexers -----------------------------------------------------

  /// Perl `parseEntryType` (L224-227). Lowercased.
  fn parse_entry_type(&mut self) -> Option<String> {
    self.skip_white();
    let s = self.consume_while(is_bib_name_or_noise);
    if s.is_empty() {
      None
    } else {
      Some(s.to_ascii_lowercase())
    }
  }

  /// Perl `parseEntryName` (L229-233). Case preserved.
  fn parse_entry_name(&mut self) -> Option<String> {
    self.skip_white();
    // Allows the BibName+BibNoise classes *plus* the literal set:
    //   "  #  %  &  '  (  )  =  {
    let s = self.consume_while(|c| {
      is_bib_name_or_noise(c) || matches!(c, '"' | '#' | '%' | '&' | '\'' | '(' | ')' | '=' | '{')
    });
    if s.is_empty() { None } else { Some(s) }
  }

  /// Perl `parseFieldName` (L235-238). Lowercased; allows `&` in
  /// addition to the BibName+BibNoise classes.
  fn parse_field_name(&mut self) -> Option<String> {
    self.skip_white();
    let s = self.consume_while(|c| is_bib_name_or_noise(c) || c == '&');
    if s.is_empty() {
      None
    } else {
      Some(s.to_ascii_lowercase())
    }
  }

  /// Perl `parseMatch` (L240-249). On success consumes exactly one
  /// of `delims` and returns it. On miss returns
  /// `BibParseError::Expected`.
  fn parse_match(&mut self, delims: &str) -> Result<char, BibParseError> {
    self.skip_white();
    if delims.is_empty() {
      return Err(BibParseError::Expected {
        delims: String::new(),
        lineno: self.lineno,
      });
    }
    let head = self.line.chars().next();
    if let Some(c) = head
      && delims.contains(c)
    {
      // pop the matched character (always ASCII single-byte here)
      let mut new_line = String::with_capacity(self.line.len() - c.len_utf8());
      let mut it = self.line.chars();
      it.next();
      for ch in it {
        new_line.push(ch);
      }
      self.line = new_line;
      return Ok(c);
    }
    Err(BibParseError::Expected {
      delims: delims.to_string(),
      lineno: self.lineno,
    })
  }

  /// Perl `parseString` (L252-274), the spaces at its ends kept: the whole value is trimmed (`trim_field`).
  fn parse_string(&mut self) -> Result<String, BibParseError> {
    self.skip_white();
    let mut out = String::new();
    if self.line.starts_with('"') {
      // opening "; consume it
      self.line.replace_range(0..1, "");
      // loop until we find the closing "
      loop {
        if self.line.starts_with('"') {
          self.line.replace_range(0..1, "");
          break;
        }
        if self.line.is_empty() {
          if !self.extend_line()? {
            return Err(BibParseError::UnexpectedEof { lineno: self.lineno });
          }
        } else if self.line.starts_with('{') {
          out.push_str(&self.parse_balanced_braces()?);
        } else {
          // pull off everything except a brace or "
          let idx = self.line.find(['"', '{']).unwrap_or(self.line.len());
          out.push_str(&self.line[..idx]);
          self.line.replace_range(..idx, "");
        }
      }
    } else if self.line.starts_with('{') {
      let mut s = self.parse_balanced_braces()?;
      // strip the surrounding delimiters (Perl L267-268)
      if s.starts_with('{') {
        s.remove(0);
      }
      if s.ends_with('}') {
        s.pop();
      }
      out = s;
    } else {
      return Err(BibParseError::ExpectedDelimitedString { lineno: self.lineno });
    }
    Ok(out)
  }

  /// Perl `parseBalancedBraces` (L276-283). Uses our own balanced-
  /// brace extractor (no Perl `Text::Balanced` dependency). Pulls
  /// in further lines via `extend_line` until a balanced pair is
  /// found. Brace counting follows `Text::Balanced::extract_bracketed`
  /// semantics for `'{}'`: nested braces count, and a `\{` / `\}`
  /// pair is treated as a single escaped brace (Perl's
  /// `extract_bracketed` honours backslash-escaped delimiters when
  /// the delimiter class is just the pair).
  fn parse_balanced_braces(&mut self) -> Result<String, BibParseError> {
    // Make sure there's at least one `}` to *potentially* close.
    while !self.line.contains('}') {
      if !self.extend_line()? {
        return Err(BibParseError::UnexpectedEof { lineno: self.lineno });
      }
    }
    loop {
      if let Some(end) = find_balanced_brace_end(&self.line) {
        let s = self.line[..end].to_string();
        self.line.replace_range(..end, "");
        return Ok(s);
      }
      if !self.extend_line()? {
        return Err(BibParseError::UnexpectedEof { lineno: self.lineno });
      }
    }
  }

  /// Perl `extendLine` (L285-295). Returns Ok(true) if a line was
  /// appended, Ok(false) on EOF (Perl's `Error('unexpected', ...)`).
  fn extend_line(&mut self) -> Result<bool, BibParseError> {
    if self.lines.is_empty() {
      return Ok(false);
    }
    let next = match self.lines.pop_front() {
      Some(n) => n,
      None => return Ok(false),
    };
    // Perl `<$BIB>` lines keep the trailing newline; `split /\n/` on a
    // string does not. Re-insert one to preserve line semantics so
    // that a `%`-comment inside a continued value still terminates on
    // the next physical line (BibTeX itself doesn't treat `%` as a
    // comment but other downstream digesters might).
    self.line.push('\n');
    self.line.push_str(&next);
    // Mirror the append into the raw witness so `line` remains a suffix
    // of it across a multi-line value (see `raw_witness`).
    if let Some(w) = self.raw_witness.as_mut() {
      w.push('\n');
      w.push_str(&next);
    }
    self.lineno += 1;
    Ok(true)
  }

  /// Perl `parseValue` (L299-318). Returns `(macro_expanded, raw)`.
  /// `raw` is the byte-for-byte concatenation of the simple values'
  /// source — Perl actually stores the same `raw` per element of
  /// `rawfieldlist`, but never re-emits it as a single string. We
  /// preserve the convention here so `BibEntry.add_raw_field` gets the
  /// pre-macro-expansion text.
  fn parse_value(&mut self) -> Result<(String, String), BibParseError> {
    let mut value = String::new();
    let mut raw = String::new();
    loop {
      self.skip_white();
      let head = self.line.chars().next();
      if matches!(head, Some('"') | Some('{')) {
        // Pull the raw form *before* macro expansion (parse_string
        // strips delimiters; for the raw side we want the actual
        // source bytes, delimiters and all).
        self.raw_witness = Some(self.line.clone());
        let s = self.parse_string()?;
        let witness = self.raw_witness.take().unwrap_or_default();
        let raw_consumed = consumed_diff(&witness, &self.line);
        raw.push_str(&raw_consumed);
        push_piece(&mut value, &s);
      } else if let Some(name) = self.parse_field_name() {
        let is_digits = !name.is_empty() && name.chars().all(|c| c.is_ascii_digit());
        let resolved = if is_digits {
          name.clone()
        } else if let Some(value) = self.macros.get(&name) {
          value.clone()
        } else {
          self.undefined_macros.push((name.clone(), self.lineno));
          name.clone()
        };
        raw.push_str(&name);
        push_piece(&mut value, &resolved);
      } else {
        return Err(BibParseError::ExpectedValue { lineno: self.lineno });
      }
      self.skip_white();
      if !self.consume_prefix("#") {
        break;
      }
      // Perl spelling: a `#`-separated value re-emits as a `#` in raw.
      raw.push('#');
    }
    Ok((value, raw))
  }

  /// Perl `skipWhite` (L320-330). Returns true if the cursor is now
  /// on a non-empty line, false on EOF.
  fn skip_white(&mut self) -> bool {
    loop {
      // Trim leading whitespace (BibTeX's, `is_bib_white`).
      let trimmed = self.line.trim_start_matches(is_bib_white);
      if trimmed.len() < self.line.len() {
        self.line = trimmed.to_string();
      }
      if self.percent_comments && self.line.starts_with('%') {
        self.line.clear();
      }
      if !self.line.is_empty() {
        return true;
      }
      if self.lines.is_empty() {
        return false;
      }
      self.line = self.lines.pop_front().unwrap_or_default();
      self.lineno += 1;
    }
  }

  /// Perl `skipJunk` (L335-346). Discards everything up to the next
  /// `@` (or `%`, which Perl treats as the start of a one-line
  /// comment though BibTeX itself doesn't). Returns true when an `@`
  /// was found and consumed; false on EOF.
  fn skip_junk(&mut self) -> bool {
    loop {
      if let Some(idx) = self.line.find(['@', '%']) {
        // Drop everything before the marker.
        self.line.replace_range(..idx, "");
        // Perl L340: `return '@' if $$self{line} =~ s/^@//;`. If we
        // landed on `%`, the line is treated as a comment — drop the
        // rest of it and fetch the next line.
        if self.line.starts_with('@') {
          self.line.replace_range(0..1, "");
          return true;
        }
        // %-comment: drop the rest of this line and continue.
        self.line.clear();
      } else {
        self.line.clear();
      }
      if self.lines.is_empty() {
        return false;
      }
      self.line = self.lines.pop_front().unwrap_or_default();
      self.lineno += 1;
    }
  }

  // ---- small helpers --------------------------------------------------------

  fn consume_while(&mut self, predicate: impl Fn(char) -> bool) -> String {
    let end = self
      .line
      .char_indices()
      .find(|(_, c)| !predicate(*c))
      .map(|(i, _)| i)
      .unwrap_or(self.line.len());
    let head = self.line[..end].to_string();
    self.line.replace_range(..end, "");
    head
  }

  fn consume_prefix(&mut self, p: &str) -> bool {
    if self.line.starts_with(p) {
      self.line.replace_range(..p.len(), "");
      true
    } else {
      false
    }
  }

  // ---- public emitters ------------------------------------------------------

  /// Perl `toTeX` (L110-122). Registers every parsed entry into the
  /// `bibtex.rs` thread-local registry (Perl: `assignValue
  /// 'BIBENTRY@<lc-key>'`), then returns the wrapper TeX that the
  /// digester will read back.
  pub fn to_tex(&mut self) -> Result<String, BibParseError> {
    if !self.parsed {
      self.parse_top_level()?;
    }
    // BibTeX and biber keep the first of a repeated key and skip the rest, where Perl's registry keeps the last
    // (KNOWN_PERL_ERRORS #1642; 2608.10530). biber's keys differ by case too.
    let mut known: HashSet<String> = HashSet::default();
    let cased = self.percent_comments;
    self.entries.retain(|entry| {
      let first = known.insert(if cased {
        entry.key.clone()
      } else {
        entry.key.to_lowercase()
      });
      if !first {
        latexml_core::Info!(
          "bibtex",
          &entry.key,
          s!("Repeated entry '{}': the first is used", entry.key)
        );
      }
      first
    });
    if let Some(request) = BIBER.take() {
      self.take_biber_fields(&request);
    }
    let wanted = WANTED_KEYS.with(|w| w.borrow().clone());
    if let Some(listed) = wanted.as_ref().filter(|_| KEYS_ARE_THE_LIST.get()) {
      self.inherit_from_unlisted(listed);
    }
    for parsed in &self.entries {
      let mut entry = BibEntry::new(parsed.key.clone(), parsed.entry_type.clone());
      // Perl `Pre::BibTeX::Entry::new` stores both processed `fields`
      // (post-macro-expansion, delimiter-stripped) and `rawfields`
      // (verbatim source). The processed form is what the field
      // dispatcher consumes; the verbatim form survives only for
      // `\bib@@origbibentry`'s source-style re-rendering. The Rust
      // BibEntry's `raw_fields: Vec<(String,String)>` slot is the
      // dispatcher input and `pretty_print` source. Feed the
      // *processed* value so dispatched handlers see macro-expanded
      // text (e.g. `tcs` → "Theoretical Computer Science").
      for (name, value) in &parsed.fields {
        entry.add_raw_field(name.clone(), value.clone());
      }
      register_entry(&parsed.key, entry);
    }
    let selected = wanted.as_ref().map(|w| self.select_cited(w));
    if let (Some(sel), Some(_)) = (selected.as_ref(), wanted.as_ref()) {
      latexml_core::Info!(
        "bibliography",
        "filtered",
        s!(
          "Digesting {} of {} .bib entries (the cited set and its crossref/\\cite closure)",
          sel.len(),
          self.entries.len()
        )
      );
    }

    let mut out = String::new();
    // `@preamble` is the one part of a `.bib` that is NOT data — `bibtex(1)`
    // copies it verbatim to the top of the `.bbl` (plain.bst `begin.bib`:
    // `preamble$ write$`, ahead of `\begin{thebibliography}`), so pdflatex has
    // its definitions before the first `\bibitem`. Perl L118-122 emits it in
    // the same position, and so must we: it is how a `.bib` ships the macros
    // its own fields use, and MathSciNet exports lean on it
    // (`@preamble{"\def\cprime{$'$} "}` — 2605.00097 `referLiu.bib` L11,
    // 2605.11579 `biblo.bib` L4768/L6910/… fourteen times).
    //
    // It goes out RAW, and must keep going out raw. In the two-treatment frame
    // (`docs/parity/BIBLIOGRAPHY_WORKLIST.md`) this is treatment 2 — TeX
    // source — so it must never pass through `escape_bib_data_specials` (which
    // would turn `\def\cprime{$'$}` into inert text) nor be read under
    // `Mouth::with_bib_data_literals`. Guard:
    // `06_cluster_bibliography::bib_preamble_defines_macros_for_the_whole_bibliography`
    // — `to_tex_includes_preamble` below only checks the emitted STRING, so it
    // stays green if the string is later escaped or never executed.
    for pre in &self.preamble {
      out.push_str(pre);
      out.push('\n');
    }
    out.push_str("\\begin{bibtex@bibliography}\n");
    let mut reporting = true;
    for (i, entry) in self.entries.iter().enumerate() {
      if selected.as_ref().is_some_and(|s| !s.contains(&i)) {
        continue;
      }
      // Stop reporting once a report escalated to the too-many-errors Fatal.
      for (name, lineno) in &entry.undefined_macros {
        reporting = reporting && self.report_undefined_macro(name, *lineno).is_ok();
      }
      out.push_str("\\ProcessBibTeXEntry{");
      out.push_str(&entry.key);
      out.push_str("}\n");
    }
    out.push_str("\\end{bibtex@bibliography}");
    Ok(out)
  }

  /// Biber's list is the list, and its entries take the fields biber writes in the `.bbl`.
  fn take_biber_fields(&mut self, request: &Request) {
    let listed = request.list(&self.entries);
    let places = listed.iter().map(|work| work.place);
    let keys: Vec<String> = places
      .map(|place| self.entries[place].key.clone())
      .collect();
    let lower = |key: &String| key.to_lowercase();
    let all: HashSet<String> = self.entries.iter().map(|entry| lower(&entry.key)).collect();
    let own: HashSet<String> = keys.iter().map(lower).collect();
    for work in listed {
      let entry = &self.entries[work.place];
      let crossref = entry.fields.iter().find(|(name, _)| name == "crossref");
      if let Some((_, parent)) = crossref
        && !parent.trim().is_empty()
        && !all.contains(&parent.trim().to_lowercase())
      {
        latexml_core::Warn!(
          "bibliography",
          "missing_keys",
          s!(
            "The crossref '{}' of the entry '{}' is no entry: ignored",
            parent,
            entry.key
          )
        );
      }
      let names = |name: &str| work.fields.iter().any(|(own, _)| own == name);
      let fields = &mut self.entries[work.place].fields;
      fields.retain(|(name, value)| {
        !names(name) && (name != "crossref" || own.contains(&value.trim().to_lowercase()))
      });
      fields.extend(work.fields);
    }
    set_listed_keys(keys.clone());
    BIBER_LIST.set(Some(keys));
  }

  /// BibTeX's `crossref` (btxdoc.tex §2.1.5): an entry takes the fields it lacks from its parent, and where the parent
  /// is not in the list itself the field is gone, so the style prints the parent's data and no "See [parent]"
  /// (2511.10863).
  fn inherit_from_unlisted(&mut self, listed: &HashSet<String>) {
    let mut places: HashMap<String, usize> = HashMap::default();
    for (i, entry) in self.entries.iter().enumerate() {
      places.entry(entry.key.to_lowercase()).or_insert(i);
    }
    for i in 0..self.entries.len() {
      let entry = &self.entries[i];
      if !listed.contains(&entry.key.to_lowercase()) {
        continue;
      }
      let Some((_, parent)) = entry.fields.iter().find(|(name, _)| name == "crossref") else {
        continue;
      };
      let parent = parent.trim_matches(is_bib_white).to_lowercase();
      let Some(&place) = places.get(&parent).filter(|_| !listed.contains(&parent)) else {
        continue;
      };
      let inherited: Vec<(String, String)> = self.entries[place]
        .fields
        .iter()
        .filter(|(name, _)| !entry.fields.iter().any(|(own, _)| own == name))
        .cloned()
        .collect();
      let entry = &mut self.entries[i];
      entry.fields.retain(|(name, _)| name != "crossref");
      entry.fields.extend(inherited);
    }
  }

  /// Indices of the entries to digest: those `wanted` by the citing document,
  /// closed transitively over `crossref` targets and `\cite`s made from inside
  /// an already-selected entry.
  ///
  /// The closure is what keeps the filter behaviour-preserving. `crossref` is
  /// BibTeX's own inheritance link (an `@inproceedings` naming its
  /// `@proceedings`), and `MakeBibliography`'s `getBibEntries` separately
  /// pulls in entries a *bibentry* cites (a `note = {see also \cite{foo}}`),
  /// so both edges have to be followed or a filtered run would drop an entry
  /// the unfiltered one kept. Keys compare lowercased, matching
  /// `register_entry` and `getBibEntries`.
  fn select_cited(&self, wanted: &HashSet<String>) -> HashSet<usize> {
    let mut by_key: HashMap<String, usize> = HashMap::default();
    for (i, e) in self.entries.iter().enumerate() {
      // First definition wins, as `register_entry`'s registry lookup would.
      by_key.entry(e.key.to_lowercase()).or_insert(i);
    }

    let mut selected: HashSet<usize> = HashSet::default();
    let mut queue: Vec<String> = wanted.iter().cloned().collect();
    while let Some(key) = queue.pop() {
      let Some(&i) = by_key.get(&key.to_lowercase()) else {
        continue;
      };
      if !selected.insert(i) {
        continue;
      }
      for (name, value) in &self.entries[i].fields {
        if name == "crossref" {
          queue.push(value.trim_matches(is_bib_white).to_string());
        } else {
          collect_cited_keys(value, &mut queue);
        }
      }
    }
    selected
  }
}

/// BibTeX's whitespace: ASCII only (bibtex.web's `white_space` class is the space and the tab, every character above 127
/// `alpha`), where Perl's `\s` (BibTeX.pm:272-273, :324) takes Unicode's. Under the byte mouth (CJK, kotex) a `.bib`
/// line arrives one character per byte, and Unicode's whitespace would take the continuation bytes 0x85 and 0xA0
/// (★ E2 98 85, † E2 80 A0) and cut a field short (2606.26332's `keywords={★}`; "Università" → "UniversitÃ"); the
/// bytes stay as they are, for the byte mouth's readers to decode in whatever encoding the document declares.
/// Guard: `perfect_kernel_batch64::byte_mouth_bib_field_last_character`.
fn is_bib_white(c: char) -> bool { c.is_ascii_whitespace() }

/// Adds a piece of a `#` value with its spaces, where Perl trims each (BibTeX.pm:272-273): BibTeX joins `knuth # " and " #
/// lam` to two authors (2606.01928), one space where both sides have some. KNOWN_PERL_ERRORS 1771.
fn push_piece(value: &mut String, piece: &str) {
  let joined = value.ends_with(is_bib_white);
  value.push_str(if joined {
    piece.trim_start_matches(is_bib_white)
  } else {
    piece
  });
}

/// A field's value without the spaces at its ends. Beyond Perl, one stays after an odd run of backslashes: a lone `\` at the
/// end of `type = {Memo No.\ }` took the closing brace and the next entries (asmejour; OXIDIZED_DESIGN_DIVERGENCES #229).
/// Guard: `06_cluster_bibliography::bib_field_trailing_control_space_survives_trimming`.
fn trim_field(value: &str) -> String {
  let trimmed = value.trim_end_matches(is_bib_white);
  let backslashes = trimmed.chars().rev().take_while(|&c| c == '\\').count();
  let keep_space = backslashes % 2 == 1 && trimmed.len() < value.len();
  let mut field = trimmed.trim_start_matches(is_bib_white).to_string();
  if keep_space {
    field.push(' ');
  }
  field
}

/// The keys the text of `entry` cites.
pub(crate) fn cited_in(entry: &ParsedEntry) -> Vec<String> {
  let mut keys = Vec::new();
  for (_, value) in &entry.fields {
    collect_cited_keys(value, &mut keys);
  }
  keys
}

/// Push every key of every `\cite`-family call in `value` onto `out`. Deliberately loose — over-collecting only keeps an extra entry,
/// while missing one would silently drop it from the bibliography.
pub(crate) fn collect_cited_keys(value: &str, out: &mut Vec<String>) {
  let mut rest = value;
  while let Some(at) = rest.find("\\cite") {
    rest = &rest[at + "\\cite".len()..];
    // `\cite` + command tail (`p`, `t`, `year`, `*`, …) + any `[optional]`
    // arguments + the `{...}` key list, in that order.
    let mut tail = rest
      .trim_start_matches(|c: char| c.is_ascii_alphabetic() || c == '*')
      .trim_start();
    while let Some(stripped) = tail.strip_prefix('[') {
      match stripped.find(']') {
        Some(end) => tail = stripped[end + 1..].trim_start(),
        None => return,
      }
    }
    let Some(stripped) = tail.strip_prefix('{') else {
      continue;
    };
    let Some(end) = stripped.find('}') else {
      continue;
    };
    for k in stripped[..end].split(',') {
      let k = k.trim_matches(is_bib_white);
      if !k.is_empty() {
        out.push(k.to_string());
      }
    }
  }
}

// =============================================================================
// Pure helpers

fn is_bib_name_or_noise(c: char) -> bool {
  // BIBNAME: [a-zA-Z0-9]
  if c.is_ascii_alphanumeric() {
    return true;
  }
  // ...plus `\`. Perl excludes it ON PURPOSE (`BibTeX.pm` L215-217: "Especially
  // \", which BibTeX allows, but it throws us off (semiverbatim vs verbatim)
  // when we store the bibentries before digesting the key!"). But excluding it
  // does not avoid the hazard, it just loses the entry: `@misc{apple\_rl,`
  // ends the key at the backslash and the whole entry is dropped, and a bogus
  // `\author={...}` field name kills its entry outright. BibTeX accepts both —
  // it takes `apple\_rl` as the key verbatim, and treats `\author` as an
  // unknown field (hence its "empty author" warning), keeping the entry. We do
  // the same: the key is matched byte-for-byte against the `\cite`, which
  // carries the identical bytes, and an unknown field name is simply never
  // consumed by any downstream handler.
  // OXIDIZED_DESIGN #60. Witnesses 2605.14212 (`apple\_rl`), 2605.06974
  // (`\author=`/`\title=` field names).
  if c == '\\' {
    return true;
  }
  // ...plus any non-ASCII. Perl's class is the literal `a-zA-Z0-9`
  // (`BibTeX.pm` L221), so it stops dead at the first accent — a Zotero-style
  // key like `alvarado-leañosLasing2022` yields `Expected ","` and the entry
  // is lost. BibTeX itself is byte-oriented and accepts such keys (verified:
  // `bibtex` 0.99d cites `alvarado-leañosLasing2022` with only a benign
  // "empty journal" warning), and the `\cite` in the .tex carries the same
  // bytes, so the two match. Non-ASCII is never a BibTeX *delimiter*, so
  // admitting it here cannot swallow structure.
  // OXIDIZED_DESIGN #60. Witnesses 2605.28695 (`ñ`), 2605.00121 (a stray
  // U+FE0F VARIATION SELECTOR-16 the author typed into the key).
  if !c.is_ascii() {
    return true;
  }
  // BIBNOISE: . + - * / ^ _ : ; @ ` ? ! ~ | < > $ [ ]
  matches!(
    c,
    '.'
      | '+'
      | '-'
      | '*'
      | '/'
      | '^'
      | '_'
      | ':'
      | ';'
      | '@'
      | '`'
      | '?'
      | '!'
      | '~'
      | '|'
      | '<'
      | '>'
      | '$'
      | '['
      | ']'
  )
}

/// Compute the byte-slice that was consumed from `before` to produce
/// `after`. Used by `parse_value` to recover the raw source of a
/// just-parsed string without re-parsing.
///
/// `after` must be a *suffix* of `before` — the parser only ever pops
/// a prefix off `line`, and `raw_witness` mirrors `extend_line`'s
/// appends so that holds across multi-line values too. Slicing at
/// `before.len() - after.len()` is then a char boundary by
/// construction. Callers that break the suffix invariant get an empty
/// raw rather than a panic or a torn string: byte arithmetic on
/// unrelated strings used to slice mid-codepoint and panic on any
/// non-ASCII `.bib` (witnesses 2605.02644, 2605.15313).
fn consumed_diff(before: &str, after: &str) -> String {
  match before.len().checked_sub(after.len()) {
    Some(idx) if before.is_char_boundary(idx) && &before[idx..] == after => {
      before[..idx].to_string()
    },
    _ => {
      debug_assert!(
        false,
        "consumed_diff: {after:?} is not a suffix of {before:?}"
      );
      String::new()
    },
  }
}

/// Find the byte index immediately after the closing brace of a
/// `{`-prefixed balanced-brace group in `s`. Returns `None` if no
/// balanced close exists in `s`.
///
/// Braces are counted **literally**: a backslash does NOT escape them.
/// This is BibTeX's own rule (`bibtex.web`'s brace-depth scan knows
/// nothing about `\`), and it is deliberately NOT Perl's — Perl uses
/// `Text::Balanced::extract_bracketed($line, '{}')`, which treats `\}`
/// as escaped and so returns undef for a title like
/// `"...boldsymbol\{Q\}..."`. Perl then extends line after line to EOF
/// and abandons the whole file, losing every remaining entry.
///
/// Ground truth is the real tool: `bibtex` 0.99d parses that same entry
/// with only a benign "empty journal" warning, so the references exist
/// in the author's PDF. OXIDIZED_DESIGN #60, KNOWN_PERL_ERRORS #52.
/// Witness 2605.00264 (`\{Q\}` in `chen2017ucb`): of the file's 1170
/// entries, 1144 parsed before, all 1170 after.
fn find_balanced_brace_end(s: &str) -> Option<usize> {
  let bytes = s.as_bytes();
  if bytes.first() != Some(&b'{') {
    return None;
  }
  let mut depth: i32 = 0;
  for (i, b) in bytes.iter().enumerate() {
    match b {
      b'{' => depth += 1,
      b'}' => {
        depth -= 1;
        if depth == 0 {
          return Some(i + 1);
        }
      },
      _ => {},
    }
  }
  None
}

// =============================================================================
// Tests

#[cfg(test)]
mod tests {
  use super::*;

  fn parse(s: &str) -> PreBibTeX {
    let mut p = PreBibTeX::new_from_string(s);
    p.parse_top_level().expect("parse_top_level");
    p
  }

  fn raw_field<'a>(e: &'a ParsedEntry, name: &str) -> &'a str {
    e.raw_fields
      .iter()
      .find(|(n, _)| n == name)
      .map(|(_, v)| v.as_str())
      .unwrap_or_else(|| panic!("no raw field {name:?} in {:?}", e.raw_fields))
  }

  /// A value spanning physical lines whose first line holds a
  /// multi-byte char used to slice mid-codepoint and panic:
  /// `end byte index 3 is not a char boundary` — every non-ASCII
  /// `.bib` with a wrapped field. Witnesses: 2605.02644, 2605.15313
  /// (21 papers in the 2605 rerun).
  #[test]
  fn multiline_value_with_utf8_does_not_panic() {
    let p = parse("@article{k,\n  title = {Müller and Sons\n    and More}, year = {20},\n}\n");
    assert_eq!(p.entries.len(), 1);
    let e = &p.entries[0];
    assert_eq!(
      e.fields
        .iter()
        .find(|(n, _)| n == "title")
        .map(|(_, v)| v.as_str()),
      Some("Müller and Sons\n    and More")
    );
  }

  /// `\{`/`\}` inside a value do NOT escape the brace count — BibTeX's own
  /// rule. Perl's `Text::Balanced` disagrees, fails to extract, extends to
  /// EOF and abandons the rest of the file; real `bibtex` 0.99d parses this
  /// entry fine (only "empty journal"), so the reference is in the PDF.
  /// Witness 2605.00264 `chen2017ucb` — 25 entries were lost this way.
  #[test]
  fn escaped_braces_do_not_escape_the_brace_count() {
    let p = parse(concat!(
      "@article{chen2017ucb,\n",
      "    title = \"{UCB} via {\\textdollar}{\\textbackslash}boldsymbol\\{Q\\}{\\textdollar}-Ensembles\"\n",
      "}\n\n",
      "@article{after2018,\n  title = \"An entry that follows\"\n}\n"
    ));
    // BOTH entries survive: the escaped-brace title parses, and nothing ran
    // away to EOF and swallowed its successor.
    let keys: Vec<&str> = p.entries.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(keys, vec!["chen2017ucb", "after2018"], "entries: {keys:?}");
  }

  /// A non-ASCII cite key (Zotero writes these constantly) must not end the
  /// key. Perl's class is the literal `a-zA-Z0-9`, so it stops at the accent
  /// and reports `Expected ","`; real `bibtex` 0.99d accepts the key, and the
  /// `\cite` carries the same bytes. Witness 2605.28695.
  #[test]
  fn non_ascii_cite_key_is_not_truncated() {
    let p = parse(concat!(
      "@article{alvarado-lea\u{f1}osLasing2022,\n  title = {Lasing},\n  year = {2022}\n}\n\n",
      "@article{after2018,\n  title = {Follows}\n}\n"
    ));
    let keys: Vec<&str> = p.entries.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(
      keys,
      vec!["alvarado-lea\u{f1}osLasing2022", "after2018"],
      "entries: {keys:?}"
    );
  }

  /// A backslash inside a cite key must not end the key: `bibtex` 0.99d emits
  /// `\bibitem{apple\_rl}`, so the entry exists. Perl excludes `\` from the
  /// name class deliberately, which merely loses the entry instead.
  ///
  /// SCOPE — this pins the PARSER only. Perl's stated worry
  /// (`BibTeX.pm` L215-217, "semiverbatim vs verbatim ... before digesting the
  /// key") is REAL and still unresolved downstream: `\cite{apple\_rl}` digests
  /// to `bibrefs="apple_rl"` while the entry keeps the verbatim key
  /// `apple\_rl`, so the citation still dangles (`Missing bibkeys: apple_rl`).
  /// Admitting `\` is still strictly better — the entry survives rather than
  /// being dropped, and the sibling `\author=` case (below) resolves fully —
  /// but making such a cite LINK needs key normalisation at the
  /// `\ProcessBibTeXEntry` seam. Witness 2605.14212.
  #[test]
  fn backslash_in_cite_key_is_not_truncated() {
    let p = parse(concat!(
      "@misc{apple\\_rl,\n  title={Reinforcement Learning},\n  year={2024}\n}\n\n",
      "@article{after2018,\n  title = {Follows}\n}\n"
    ));
    let keys: Vec<&str> = p.entries.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(keys, vec!["apple\\_rl", "after2018"], "entries: {keys:?}");
  }

  /// A bogus `\author={...}` field name must not cost the whole entry.
  /// `bibtex` 0.99d keeps `DrmotaTichy2006` and merely warns "empty author
  /// and editor" — i.e. the unrecognised field is ignored, the entry stands.
  /// Witness 2605.06974.
  #[test]
  fn backslash_field_name_does_not_drop_the_entry() {
    let p = parse(concat!(
      "@book {DrmotaTichy2006,\n",
      "\\author={Drmota, M.},\n",
      "\\title={Sequences and applications},\n",
      "year={2006}\n}\n"
    ));
    let keys: Vec<&str> = p.entries.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(keys, vec!["DrmotaTichy2006"], "entries: {keys:?}");
    // `year` still lands as a real field; the bogus ones do not masquerade
    // as `author`/`title` (bibtex reports those as EMPTY).
    let e = &p.entries[0];
    assert_eq!(
      e.fields
        .iter()
        .find(|(n, _)| n == "year")
        .map(|(_, v)| v.as_str()),
      Some("2006")
    );
    assert!(
      e.fields.iter().all(|(n, _)| n != "author" && n != "title"),
      "a `\\author=` field must not be read as `author`: {:?}",
      e.fields
    );
  }

  /// A bare `@Comment` banner (no braces/quotes) is legal junk that BibTeX
  /// ignores. Demanding a delimited string made it an Err, which
  /// `parse_top_level` then reported as `bibtex:unbalanced ... resyncing` —
  /// a warning that claims an entry was LOST when none was (`skip_junk`
  /// recovers the next `@` regardless). Witness 2605.06974: 26 banners, 26
  /// false alarms, 0 real losses.
  ///
  /// Asserted at the `parse_comment` layer because that is exactly what
  /// changed: at the `parse_top_level` layer the resync masks it, so an
  /// entries-based assertion would pass either way (it did).
  #[test]
  fn undelimited_comment_banner_is_not_an_error() {
    let mut p = PreBibTeX::new_from_string(" -----------AAAAAAA-------------\n");
    assert!(
      p.parse_comment().is_ok(),
      "a bare `@Comment` banner must not raise a parse error"
    );
    // A properly delimited comment still parses (and is discarded).
    let mut q = PreBibTeX::new_from_string(" {a delimited comment}\n");
    assert!(q.parse_comment().is_ok());
  }

  /// The same defect without the panic: on an all-ASCII wrapped value
  /// the bogus arithmetic still landed on a char boundary and silently
  /// returned a *truncated* raw. Guards the torn-string half.
  #[test]
  fn multiline_value_raw_keeps_the_whole_consumed_span() {
    let p = parse("@article{k,\n  title = {A title that\n    wraps},\n}\n");
    assert_eq!(
      raw_field(&p.entries[0], "title"),
      "{A title that\n    wraps}"
    );
  }

  #[test]
  fn simple_article() {
    let p = parse(
      r#"
@article{Smith2020,
  author = {John Smith},
  title  = {On Examples},
  journal = {JMP},
  year   = 2020
}
"#,
    );
    assert_eq!(p.entries.len(), 1);
    let e = &p.entries[0];
    assert_eq!(e.entry_type, "article");
    assert_eq!(e.key, "Smith2020");
    let fields: Vec<(&str, &str)> = e
      .fields
      .iter()
      .map(|(k, v)| (k.as_str(), v.as_str()))
      .collect();
    assert_eq!(fields, vec![
      ("author", "John Smith"),
      ("title", "On Examples"),
      ("journal", "JMP"),
      ("year", "2020"),
    ]);
  }

  #[test]
  fn preamble_block() {
    let p = parse(
      r#"
@preamble{ "\newcommand{\noopsort}[1]{}" }
@article{a,k={v}}
"#,
    );
    assert_eq!(p.preamble, vec![r"\newcommand{\noopsort}[1]{}".to_string()]);
    assert_eq!(p.entries.len(), 1);
  }

  #[test]
  fn string_macro_then_use() {
    let p = parse(
      r#"
@string{tcs = "Theoretical CS"}
@article{a, journal = tcs, year = 2024}
"#,
    );
    let e = &p.entries[0];
    assert_eq!(
      e.fields[0],
      ("journal".to_string(), "Theoretical CS".to_string())
    );
    assert_eq!(e.fields[1], ("year".to_string(), "2024".to_string()));
    // Raw side keeps the macro NAME, not the expansion.
    assert_eq!(e.raw_fields[0], ("journal".to_string(), "tcs".to_string()));
  }

  #[test]
  fn default_macro_jan() {
    let p = parse(
      r#"
@article{a, month = jan}
"#,
    );
    assert_eq!(p.entries[0].fields[0].1, "January");
  }

  #[test]
  fn bst_macros_are_read_with_comments_and_strings_skipped() {
    let macros = macro_values(crate::bibtex::bst::Style::parse(
      br#"% MACRO {commented} {"no"}
MACRO {jan} {"Jan."}
macro {ApJ}
  { "Astrophys. J." }
FUNCTION {f} { "MACRO {inside} {\"no\"}" write$ }
MACRO {mnras} {"MNRAS"} % trailing comment
MACRO {cra} {"Comptes Rendus des S{\'e}ances de l'Acad{\'e}mie"}
MACRO {andgeo} {"Annales de Geophysique"}
"#,
    ));
    assert_eq!(macros.len(), 5, "{macros:?}");
    // A brace in a value is TeX, kept as bibtex passes it on.
    assert_eq!(
      macros["cra"],
      "Comptes Rendus des S{\\'e}ances de l'Acad{\\'e}mie"
    );
    assert_eq!(macros["andgeo"], "Annales de Geophysique");
    assert_eq!(macros["jan"], "Jan.");
    assert_eq!(macros["apj"], "Astrophys. J.");
    assert_eq!(macros["mnras"], "MNRAS");
  }

  #[test]
  fn quoted_string_with_braces_inside() {
    let p = parse(
      r#"
@article{a, title = "On {Theorems} and proofs"}
"#,
    );
    assert_eq!(p.entries[0].fields[0].1, "On {Theorems} and proofs");
  }

  #[test]
  fn brace_string_with_nested_braces() {
    let p = parse(
      r#"
@article{a, title = {On {Hot} {Topics}}}
"#,
    );
    assert_eq!(p.entries[0].fields[0].1, "On {Hot} {Topics}");
  }

  #[test]
  fn value_concat_with_hash() {
    // The values bibtex itself gives, dumped by a style that only writes its fields.
    let p = parse(
      r#"
@string{and = " and "} @string{lam = "Leslie Lamport "} @string{sp = " "} @string{nul = ""}
@string{conf = "Conference on "} @string{made = conf # sp # " x "} @string{memo = "Memo No.\ "}
@article{a, author = {Knuth} # and # lam, title = { Proc. } # conf # {Testing}, journal = {A} # sp # {B},
  note = "a " # " b", month = jan # " 5", year = 20 # 03, x1 = nul # " x", x2 = { } # sp # {}, x3 = lam,
  x4 = made # made, x5 = memo, x6 = memo # { 5}, x7 = { Solo }, x8 = "a\\ "}
"#,
    );
    let values: Vec<&str> = p.entries[0]
      .fields
      .iter()
      .map(|(_, v)| v.as_str())
      .collect();
    let expected = [
      "Knuth and Leslie Lamport",
      "Proc. Conference on Testing",
      "A B",
      "a b",
      "January 5",
      "2003",
      "x",
      "",
      "Leslie Lamport",
      "Conference on x Conference on x",
      r"Memo No.\ ", // (bibtex: `Memo No.\`, OXIDIZED_DESIGN_DIVERGENCES #229)
      r"Memo No.\ 5",
      "Solo",
      r"a\\",
    ];
    assert_eq!(values, expected);
  }

  #[test]
  fn case_preservation_of_key_but_lowercase_field_and_type() {
    let p = parse(
      r#"
@Article{MyKey, Author = {X}, TITLE = {y}}
"#,
    );
    let e = &p.entries[0];
    assert_eq!(e.entry_type, "article");
    assert_eq!(e.key, "MyKey");
    let names: Vec<&str> = e.fields.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(names, vec!["author", "title"]);
  }

  #[test]
  fn skip_junk_before_at() {
    let p = parse(
      r#"This text should be discarded
even multi-line junk... @article{a, k = "v"}
"#,
    );
    assert_eq!(p.entries.len(), 1);
    assert_eq!(p.entries[0].key, "a");
  }

  #[test]
  fn paren_delimited_entry() {
    let p = parse(
      r#"
@article(a, k = "v")
"#,
    );
    assert_eq!(p.entries.len(), 1);
    assert_eq!(p.entries[0].key, "a");
  }

  #[test]
  fn trailing_comma_after_last_field() {
    let p = parse(
      r#"
@article{a, k1 = {v1}, k2 = {v2}, }
"#,
    );
    let e = &p.entries[0];
    assert_eq!(e.fields.len(), 2);
    assert_eq!(e.fields[0], ("k1".to_string(), "v1".to_string()));
    assert_eq!(e.fields[1], ("k2".to_string(), "v2".to_string()));
  }

  #[test]
  fn multiline_brace_value() {
    let p = parse(
      r#"
@article{a, title = {Some
multi-line
value} }
"#,
    );
    let v = &p.entries[0].fields[0].1;
    assert!(v.contains("multi-line"));
  }

  #[test]
  fn comment_entry_is_skipped() {
    let p = parse(
      r#"
@comment{this is ignored}
@article{a, k = {v}}
"#,
    );
    assert_eq!(p.entries.len(), 1);
  }

  #[test]
  fn multiple_string_definitions_in_one_block() {
    let p = parse(
      r#"
@string{a = "X", b = "Y"}
@article{e, f1 = a, f2 = b}
"#,
    );
    let e = &p.entries[0];
    assert_eq!(e.fields, vec![
      ("f1".to_string(), "X".to_string()),
      ("f2".to_string(), "Y".to_string()),
    ]);
  }

  #[test]
  fn to_tex_emits_processbibtexentry_for_each_entry() {
    crate::bibtex::reset();
    let mut p = PreBibTeX::new_from_string(
      r#"
@article{Smith2020, title = {T}}
@book{Doe1999, title = {B}}
"#,
    );
    let tex = p.to_tex().expect("to_tex");
    assert!(tex.contains("\\begin{bibtex@bibliography}"));
    assert!(tex.contains("\\ProcessBibTeXEntry{Smith2020}"));
    assert!(tex.contains("\\ProcessBibTeXEntry{Doe1999}"));
    assert!(tex.contains("\\end{bibtex@bibliography}"));
    // Registry side-effect:
    assert!(crate::bibtex::lookup_entry("Smith2020").is_some());
    assert!(crate::bibtex::lookup_entry("Doe1999").is_some());
    crate::bibtex::reset();
  }

  #[test]
  fn to_tex_includes_preamble() {
    crate::bibtex::reset();
    let mut p = PreBibTeX::new_from_string(
      r#"@preamble{ "\providecommand{\noop}[1]{}" }
@article{x, k = {v}}
"#,
    );
    let tex = p.to_tex().unwrap();
    assert!(tex.starts_with("\\providecommand{\\noop}[1]{}"));
    crate::bibtex::reset();
  }

  // --- the cited-key filter (set_wanted_keys) ------------------------------
  //
  // A `.bib` is a library: `anthology.bib` is 80 576 entries and the citing
  // paper wants 9. Digesting the library whole cost 112 s / 4.8 GB and lost
  // the bibliography outright on witness 2605.07796.

  /// Run `to_tex` under a cited-key filter, always clearing it again — a leaked
  /// filter would silently shrink every later `.bib` in the same thread.
  fn to_tex_wanted(src: &str, wanted: Option<&[&str]>) -> String {
    crate::bibtex::reset();
    set_wanted_keys(wanted.map(|w| w.iter().map(|s| s.to_string()).collect()));
    let mut p = PreBibTeX::new_from_string(src);
    let tex = p.to_tex().expect("to_tex");
    clear_wanted_keys();
    tex
  }

  const LIBRARY: &str = r#"
@article{cited, title = {C}}
@article{uncited, title = {U}}
@article{alsouncited, title = {A}}
"#;

  #[test]
  fn no_filter_digests_every_entry() {
    let tex = to_tex_wanted(LIBRARY, None);
    assert!(tex.contains("\\ProcessBibTeXEntry{cited}"));
    assert!(tex.contains("\\ProcessBibTeXEntry{uncited}"));
    assert!(tex.contains("\\ProcessBibTeXEntry{alsouncited}"));
    crate::bibtex::reset();
  }

  #[test]
  fn filter_digests_only_the_cited_entries() {
    let tex = to_tex_wanted(LIBRARY, Some(&["cited"]));
    assert!(tex.contains("\\ProcessBibTeXEntry{cited}"));
    assert!(!tex.contains("\\ProcessBibTeXEntry{uncited}"));
    assert!(!tex.contains("\\ProcessBibTeXEntry{alsouncited}"));
    crate::bibtex::reset();
  }

  /// Registration stays COMPLETE even when digestion is filtered: it is a cheap
  /// map insert, and `crossref` / by-key lookup must still resolve an entry the
  /// document never cited.
  #[test]
  fn filter_still_registers_every_entry() {
    let _ = to_tex_wanted(LIBRARY, Some(&["cited"]));
    assert!(crate::bibtex::lookup_entry("cited").is_some());
    assert!(crate::bibtex::lookup_entry("uncited").is_some());
    crate::bibtex::reset();
  }

  #[test]
  fn filter_is_case_insensitive_like_the_registry() {
    let tex = to_tex_wanted(LIBRARY, Some(&["CiTeD"]));
    assert!(tex.contains("\\ProcessBibTeXEntry{cited}"));
    crate::bibtex::reset();
  }

  /// BibTeX's own inheritance edge: an `@inproceedings` naming its
  /// `@proceedings` needs that parent digested even though nobody cites it.
  #[test]
  fn filter_follows_crossref() {
    let tex = to_tex_wanted(
      r#"
@inproceedings{paper, title = {P}, crossref = {proc}}
@proceedings{proc, title = {Proceedings}}
@article{unrelated, title = {U}}
"#,
      Some(&["paper"]),
    );
    assert!(tex.contains("\\ProcessBibTeXEntry{paper}"));
    assert!(tex.contains("\\ProcessBibTeXEntry{proc}"));
    assert!(!tex.contains("\\ProcessBibTeXEntry{unrelated}"));
    crate::bibtex::reset();
  }

  /// `getBibEntries` transitively includes entries a *bibentry* cites, so the
  /// filter has to follow that edge too or a filtered run would drop one the
  /// unfiltered run kept.
  #[test]
  fn filter_follows_a_cite_from_inside_an_entry() {
    let tex = to_tex_wanted(
      r#"
@article{outer, title = {O}, note = {see also \cite{inner}}}
@article{inner, title = {I}, note = {and \citep[cf.][]{deep}}}
@article{deep, title = {D}}
@article{unrelated, title = {U}}
"#,
      Some(&["outer"]),
    );
    assert!(tex.contains("\\ProcessBibTeXEntry{outer}"));
    assert!(tex.contains("\\ProcessBibTeXEntry{inner}"));
    assert!(tex.contains("\\ProcessBibTeXEntry{deep}"));
    assert!(!tex.contains("\\ProcessBibTeXEntry{unrelated}"));
    crate::bibtex::reset();
  }

  /// A cited key that the `.bib` does not define must not abort the selection —
  /// `MakeBibliography` reports it as a missing key downstream.
  #[test]
  fn filter_tolerates_a_cited_key_with_no_entry() {
    let tex = to_tex_wanted(LIBRARY, Some(&["cited", "nosuchkey"]));
    assert!(tex.contains("\\ProcessBibTeXEntry{cited}"));
    assert!(tex.contains("\\begin{bibtex@bibliography}"));
    crate::bibtex::reset();
  }

  #[test]
  fn cite_key_scanner_handles_the_cite_family() {
    let mut got = Vec::new();
    collect_cited_keys(r"a \cite{one} b \citep[see][p.2]{two,three} c", &mut got);
    assert_eq!(got, vec!["one", "two", "three"]);

    let mut got = Vec::new();
    collect_cited_keys(r"\cite*{Star} and \citeyear{Y}", &mut got);
    assert_eq!(got, vec!["Star", "Y"]);

    // No key list, and an unterminated optional argument: neither may panic.
    let mut got = Vec::new();
    collect_cited_keys(r"\cite and \cite[oops", &mut got);
    assert!(got.is_empty());
  }

  // Internal helper tests.

  #[test]
  fn balanced_brace_finder() {
    assert_eq!(find_balanced_brace_end("{abc}xyz"), Some(5));
    assert_eq!(find_balanced_brace_end("{a{b}c}d"), Some(7));
    // A backslash does NOT escape the brace count (BibTeX's rule), so the
    // group closes at the FIRST `}` — this asserted Some(6) while we mirrored
    // Perl's Text::Balanced, which is what lost real entries (#60).
    assert_eq!(find_balanced_brace_end(r"{a\}b}"), Some(4));
    assert_eq!(find_balanced_brace_end("{abc"), None);
    assert_eq!(find_balanced_brace_end("noleadingbrace"), None);
  }

  /// Witness 2605.00490: a JabRef `.bib` self-declaring `% Encoding: Cp1252`.
  /// `read_to_string` rejected the whole file ("stream did not contain valid
  /// UTF-8"), so the paper rendered a References section with zero entries and
  /// NO error — a silent, total loss. Real `bibtex` 0.99d is 8-bit clean, and
  /// Perl cannot lose the file either: its `.bib` reader (`Pre/BibTeX.pm`
  /// L70-71) is a bare `open` + `[<$BIB>]` byte slurp with no encoding layer,
  /// so a stray byte simply passes through. It never routes a `.bib` through
  /// the Mouth, and the per-line fallback below is ours, not Perl's — Perl has
  /// no such rule. What we match is the outcome: the read cannot fail.
  #[test]
  fn non_utf8_bib_file_is_read_not_rejected() {
    // `\xe9` is `é` in Cp1252/Latin-1 — a lone continuation byte that is
    // invalid UTF-8, exactly what a JabRef-era file carries in an author name.
    let mut bytes = b"@article{Cafe2020,\n  author = {Caf".to_vec();
    bytes.push(0xe9);
    bytes.extend_from_slice(b" and R\xe9mi},\n  year = {2020}\n}\n");

    let path = std::env::temp_dir().join("latexml_oxide_cp1252_witness.bib");
    std::fs::write(&path, &bytes).expect("write fixture");
    let mut p = PreBibTeX::new_from_file(path.to_str().unwrap()).expect("non-UTF-8 .bib must read");
    p.parse_top_level().expect("parse_top_level");
    let _ = std::fs::remove_file(&path);

    let keys: Vec<&str> = p.entries.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(keys, vec!["Cafe2020"], "entries: {keys:?}");
    // The accented bytes survive as the Latin-1 characters they encode,
    // rather than being replaced or dropped.
    let author = p.entries[0]
      .fields
      .iter()
      .find(|(n, _)| n == "author")
      .map(|(_, v)| v.as_str())
      .unwrap_or_default();
    assert_eq!(author, "Café and Rémi", "author: {author:?}");
  }

  /// The Latin-1 fallback is per LINE, so one stray byte in a mostly-UTF-8
  /// `.bib` must not mojibake the correctly-encoded names around it.
  #[test]
  fn one_bad_byte_does_not_mojibake_the_rest_of_the_file() {
    let mut bytes = b"@article{Mixed2021,\n  author = {Zo\xebe},\n".to_vec();
    // A properly UTF-8-encoded name on its own line: it must survive verbatim.
    bytes.extend_from_slice("  title = {Ünicode Bewahren},\n  year = {2021}\n}\n".as_bytes());

    let path = std::env::temp_dir().join("latexml_oxide_mixed_encoding_witness.bib");
    std::fs::write(&path, &bytes).expect("write fixture");
    let mut p = PreBibTeX::new_from_file(path.to_str().unwrap()).expect("mixed-encoding .bib");
    p.parse_top_level().expect("parse_top_level");
    let _ = std::fs::remove_file(&path);

    let field = |n: &str| {
      p.entries[0]
        .fields
        .iter()
        .find(|(f, _)| f == n)
        .map(|(_, v)| v.clone())
        .unwrap_or_default()
    };
    // The bad line decodes as Latin-1 ...
    assert_eq!(field("author"), "Zoëe", "author: {:?}", field("author"));
    // ... while the valid-UTF-8 line is untouched (a whole-buffer Latin-1
    // fallback would have turned this into "Ãnicode").
    assert_eq!(
      field("title"),
      "Ünicode Bewahren",
      "title: {:?}",
      field("title")
    );
  }
}
