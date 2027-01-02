//! Bibliography generation processor.
//!
//! Port of `LaTeXML::Post::MakeBibliography` (818 lines of Perl).
//! Collects bibliographic entries from `.bib.xml` files and the ObjectDB,
//! formats them according to the bibliography style (numeric, author-year, alpha),
//! and fills in `ltx:bibliography` elements with `ltx:biblist` + `ltx:bibitem`.
//!
//! Pipeline:
//! 1. Find bibliography sources (xml files, bib files, literals)
//! 2. Scan bibentry elements for cited keys (via BIBLABEL:* in ObjectDB)
//! 3. Transitively include entries cited from within included entries
//! 4. Extract names, dates, titles for sorting
//! 5. Detect duplicate author+year pairs → assign suffixes (a, b, c...)
//! 6. Format each entry into ltx:bibitem with ltx:tags + ltx:bibblock sections
//! 7. Optionally split by initial letter

use latexml_core::common::{
  cleaners::{class_token, normalize_bib_key, substr},
  xml::name_is,
};
use libxml::tree::Node;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::{
  document::{NodeData, PostDocument, PostDocumentOptions},
  object_db::{Entry, ObjectDB},
  processor::{ProcessResult, Processor, find_documentclass_and_packages},
  radix::radix_alpha,
};

// ================================================================================
// The injected raw-`.bib` converter
// ================================================================================

/// A raw bibliography source that still needs converting.
///
/// Perl accumulates these across all `\bibliography{}` names and converts them
/// in ONE pass (`MakeBibliography.pm` L146-165), so an `@string` macro defined in
/// the first file is in scope for the last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawBibSource {
  /// A resolved path to a `.bib` file on disk.
  Path(String),
  /// Literal BibTeX data, without the `literal:` protocol prefix.
  Literal(String),
}

/// Everything the recursive BibTeX session needs, gathered post-side.
///
/// Port of the inputs `convertBibliography` (`MakeBibliography.pm` L180-242)
/// assembles before calling `LaTeXML->get_converter`.
#[derive(Debug, Clone)]
pub struct BibConversionRequest {
  /// The raw sources, in document order.
  pub sources:      Vec<RawBibSource>,
  /// `$$doc{searchpaths}` — the inner session's `paths`.
  pub search_paths: Vec<String>,
  /// `[options]name.cls` / `[options]name.sty` specs recovered from the
  /// document's `<?latexml?>` processing instructions (Perl L186-199): the
  /// bibliography's fields are the article's TeX, so they need the article's
  /// class and packages to mean anything.
  pub preloads:     Vec<String>,
  /// The keys the document cites, or `None` to convert every entry.
  ///
  /// A `.bib` is a library: the converter should digest the cited entries (and
  /// their `crossref`/`\cite` closure) rather than the whole file, exactly as
  /// `bibtex(1)` does from the `.aux`'s `\citation` records. `None` means no
  /// citation record was available, or the document said `\nocite{*}`.
  pub wanted_keys:  Option<Vec<String>>,
  /// The style and the citations of the list to run its `.bst` for, or `None` when some of its entries are not raw
  /// `.bib` data (a compiled `.bib.xml`) and no style can order the whole.
  pub list:         Option<BibListRequest>,
}

/// What BibTeX reads of a list in the `.aux`, as the document's XML has it; the live session knows more.
#[derive(Debug, Clone, Default)]
pub struct BibListRequest {
  /// `ltx:bibliography@bibstyle`.
  pub bibstyle: Option<String>,
  /// `ltx:bibliography@lists`.
  pub lists:    String,
  /// The keys the document cites, in document order (`*` for all).
  pub cited:    Vec<String>,
}

/// The bibliography a raw `.bib` became.
pub struct BibConversion {
  /// The `ltx:bibentry`s.
  pub entries: PostDocument,
  /// The list the document's BibTeX style makes of them, when it was run.
  pub listing: Option<BibListing>,
}

/// The list a BibTeX style makes, or biber: which works, in what order, under which labels.
pub struct BibListing {
  pub keys:   Vec<String>,
  /// The works the style read and lists not (IEEEtran's `@IEEEtranBSTCTL`): not missing.
  pub silent: Vec<String>,
  /// The works whose text the style starts with their `key` field.
  pub keyed:  Vec<String>,
  /// The `ltx:bibitem`s of the style's `\\bibitem[label]{key}`s, without text.
  pub heads:  Option<PostDocument>,
}

impl BibListing {
  /// `keys` with their places.
  fn order(&self) -> HashMap<String, usize> {
    let mut order: HashMap<String, usize> = HashMap::default();
    for key in &self.keys {
      let next = order.len();
      order.entry(key.to_lowercase()).or_insert(next);
    }
    order
  }

  /// The tags of each work, by key.
  fn tags(&self) -> HashMap<String, Node> {
    let Some(heads) = &self.heads else {
      return HashMap::default();
    };
    let tags = |item: Node| {
      let key = item.get_attribute("key")?.to_lowercase();
      heads.findnode_at("ltx:tags", &item).map(|tags| (key, tags))
    };
    let mut items = heads.findnodes("//ltx:bibitem");
    // (the first of a key)
    items.reverse();
    items.into_iter().filter_map(tags).collect()
  }
}

/// Convert raw BibTeX into a document containing `ltx:bibentry` elements.
///
/// `latexml_post` cannot run this itself: a conversion needs the model loader
/// and `convert_document`, which live in `latexml_oxide` (depending the other
/// way would be a cycle). The orchestrating binary installs an implementation
/// with [`set_bib_converter`] before running the pipeline.
pub type BibConverterFn = fn(&BibConversionRequest) -> Option<BibConversion>;

thread_local! {
  static BIB_CONVERTER: std::cell::Cell<Option<BibConverterFn>> =
    const { std::cell::Cell::new(None) };
  /// Whether the bibliography being formatted prints its URLs
  /// ([`style_prints_urls`]); set per `ltx:bibliography`, read by `format_links`.
  static URLS_AS_TEXT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
  /// How the bibliography being formatted prints given names
  /// ([`style_given_name_form`]); set per `ltx:bibliography`, read by [`do_name`].
  static GIVEN_NAME_FORM: std::cell::Cell<GivenNameForm> =
    const { std::cell::Cell::new(GivenNameForm::Initials) };
  /// Which marks already end a unit for the bibliography being formatted
  /// ([`PeriodRule`]); set per `ltx:bibliography`, read by `format_blocks`.
  static PERIOD_RULE: std::cell::Cell<PeriodRule> =
    const { std::cell::Cell::new(PeriodRule::AddPeriod) };
  /// Whether the bibliography being formatted is biblatex's (its `bibstyle` is
  /// one the biblatex binding records): its drivers print rows a `.bst` does not.
  static BIBLATEX_BIBLIOGRAPHY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Which marks already end a unit, so that the period a row adds after it
/// (a `post` or `punct` of "." or ". ") is not printed twice: "What is X?
/// A survey", not "What is X?. A survey". Perl's `formatBibEntry`
/// (MakeBibliography.pm:527-531) pushes every `$punct` and `$post`
/// unconditionally, so a title ending in a mark prints "?." there; both
/// bibliography engines skip the period, each by its own rule, which the
/// style decides. Beyond Perl; guards
/// `cluster_package_guards::bibliography_names_fields` (`title_mark_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PeriodRule {
  /// BibTeX's `add.period$`: a period is added "if the last non-`}`
  /// character isn't a `.`, `?`, or `!`" (btxhak.tex:326-329) — every
  /// `.bst`, and the rule when the style is unknown.
  AddPeriod,
  /// biblatex's punctuation tracker ([`ends_with_punctuation`]).
  Tracker,
}

/// Whether the bibliography being formatted is biblatex's.
fn is_biblatex_bibliography() -> bool { BIBLATEX_BIBLIOGRAPHY.with(std::cell::Cell::get) }

/// The editor names that stand in for missing authors in a label or sort key,
/// found by `find` (`tail` selects inside each, e.g. `/ltx:surname`). In a
/// biblatex bibliography that is biblatex's `editor` field wherever the reader
/// filed it: an in-book entry's (`@incollection`, `@inreference` and
/// `@bookinbook` once aliased) is under its host, where it comes first — biber
/// "Grabowski (2022)", biblatex-apa-test — and any other entry's is its own. The
/// two are tried in order, not joined: an untyped `editora` is also an own
/// `editor` name and is not in biblatex's label. A `.bst` labels only by the
/// entry's own editor (Perl), an incollection by author or key.
fn label_editors(tail: &str, find: impl Fn(&str) -> Vec<Node>) -> Vec<Node> {
  if is_biblatex_bibliography() {
    let host = find(&format!(
      "ltx:bib-related[@role='host']/ltx:bib-name[@role='editor']{tail}"
    ));
    if !host.is_empty() {
      return host;
    }
  }
  find(&format!("ltx:bib-name[@role='editor']{tail}"))
}

impl PeriodRule {
  /// The rule of the style an `ltx:bibliography` records in `bibstyle`:
  /// the biblatex binding records `biblatex` or `biblatex-giveninits`
  /// ([`style_given_name_form`]); any other name is a `.bst`.
  fn of_style(bibstyle: Option<&str>) -> Self {
    if bibstyle.is_some_and(|style| style.starts_with("biblatex")) {
      PeriodRule::Tracker
    } else {
      PeriodRule::AddPeriod
    }
  }

  /// Whether `text` already ends in a mark that takes the place of a period.
  fn absorbs_period(self, text: &str) -> bool {
    match self {
      PeriodRule::AddPeriod => text.trim_end().ends_with(['.', '?', '!']),
      PeriodRule::Tracker => ends_with_punctuation(text),
    }
  }
}

/// How a bibliography style prints an author's given names.
///
/// Perl's `do_name` (MakeBibliography.pm:555-566) always abbreviates, and its
/// :557 NOTE says this "should be a formatting option". The style decides in
/// pdflatex: the `.bst` name template (plain.bst:191 `{ff~}` spells them out,
/// abbrv.bst:191 `{f.~}` abbreviates) or biblatex's `giveninits` option
/// (default false). Beyond Perl; guards
/// `cluster_package_guards::bibliography_names_fields` (witnesses
/// bookshelf/spines, windycity, biblatex-chicago cms-*-sample, biblatex-fiwi).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GivenNameForm {
  /// Initials, each whitespace-separated given name reduced to its first
  /// character plus "." — Perl's form, and the fallback whenever the style
  /// is unknown or its template unreadable.
  Initials,
  /// The given names as written.
  Full,
}

/// Install the recursive-BibTeX-session implementation for this thread.
pub fn set_bib_converter(convert: BibConverterFn) {
  BIB_CONVERTER.with(|slot| slot.set(Some(convert)));
}

fn bib_converter() -> Option<BibConverterFn> { BIB_CONVERTER.with(|slot| slot.get()) }

/// Citation style.
#[derive(Debug, Clone, PartialEq)]
pub enum CitationStyle {
  /// Numeric: `[1]`, `[2]`, ...
  Numbers,
  /// Author-Year: Author (Year)
  AuthorYear,
  /// Alphabetic: `[ABC24]`
  Alpha,
}

/// A collected bibliography entry with metadata.
///
/// Port of the `%entries` hash entries in `getBibEntries`.
#[derive(Debug)]
struct BibEntryData {
  bib_key:      String,
  cited_key:    Option<String>,
  sort_key:     String,
  initial:      String,
  author_year:  String,
  suffix:       Option<String>,
  /// Sort-form of author names.
  sort_names:   String,
  year:         String,
  /// BibTeX type (article, book, inproceedings, etc.).
  entry_type:   String,
  /// Reference style (number within bibliography): its place in the list.
  number:       u32,
  /// The number its backend gave it ([`given_number`]), printed instead of [`Self::number`] ([`Self::shown_number`]).
  label_number: Option<u32>,
  /// IDs that cite this entry (from outside bibliography).
  referrers:    HashSet<String>,
  /// Bib keys that cite this entry (from other bib entries).
  bibreferrers: HashSet<String>,
  /// Keys cited from within this entry.
  citations:    Vec<String>,
  /// The bibentry XML node (from .bib.xml), if available.
  bibentry:     Option<Node>,
  /// The `ltx:tags` its BibTeX style labels it with ([`BibListing`]).
  style_tags:   Option<Node>,
  /// Whether its BibTeX style starts its text with its `key` field.
  key_heads:    bool,
  /// The entry's position in the database (`.bib` order; `usize::MAX` when it has none): BibTeX's order for the
  /// entries no citation places in an unsorted style ([`order_entry_keys`]).
  db_index:     usize,
}

impl BibEntryData {
  /// Get the normalized bibliography type for CSS class.
  fn bib_type(&self) -> &str {
    if self.entry_type.is_empty() {
      "misc"
    } else {
      &self.entry_type
    }
  }

  /// Get the canonical format type (for FMT_SPEC mapping).
  ///
  /// Port of `%FMT_SPEC` aliases.
  fn format_type(&self) -> &str {
    match self.entry_type.as_str() {
      "article" => "article",
      "book" | "periodical" | "collection" | "proceedings" | "manual" | "misc" | "unpublished"
      | "booklet" => "book",
      "incollection"
      | "collection.article"
      | "proceedings.article"
      | "inproceedings"
      | "inbook" => "incollection",
      "report" | "techreport" => "report",
      "thesis" | "mastersthesis" | "phdthesis" => "thesis",
      "website" | "online" => "website",
      // (`software` too, which Perl gives a format without author and year, MakeBibliography.pm:792-800; a `.bst`
      // runs `default.type`, misc, for it, plain.bst:839; KNOWN_PERL_ERRORS #1775. 2511.04010, 2605.07862)
      _ => "book", // Default fallback
    }
  }
}

/// MakeBibliography post-processor.
///
/// Port of `LaTeXML::Post::MakeBibliography`.
pub struct MakeBibliography {
  name:           String,
  pub db:         ObjectDB,
  split:          bool,
  bibliographies: Vec<String>,
  /// An author-year entry's first-block year, left to its label (`drop_first_year`), by bibitem id: the entry
  /// printed whole (CrossRef's `FullEntry`) carries it again.
  dropped_years:  std::cell::RefCell<HashMap<String, String>>,
}

impl MakeBibliography {
  pub fn new(db: ObjectDB, split: bool) -> Self {
    MakeBibliography {
      name: "MakeBibliography".to_string(),
      db,
      split,
      bibliographies: Vec::new(),
      dropped_years: Default::default(),
    }
  }

  pub fn set_bibliographies(&mut self, bibs: Vec<String>) { self.bibliographies = bibs; }

  /// Load bibliography source documents.
  ///
  /// Port of `getBibliographies`.
  /// Locates .bib.xml files from:
  ///   - Command-line options (overrides)
  ///   - the `@files` of `bib_node`, the `ltx:bibliography` being processed
  ///
  /// `wanted_keys` is forwarded to the recursive raw-`.bib` conversion so it
  /// digests only the cited entries; see [`BibConversionRequest::wanted_keys`].
  fn get_bibliographies(
    &self,
    doc: &PostDocument,
    bib_node: &Node,
    wanted_keys: Option<&Vec<String>>,
    lists: &str,
  ) -> (Vec<PostDocument>, Option<BibListing>) {
    let mut listing = None;
    let mut bibnames: Vec<String> = Vec::new();
    let mut from_bibliography = false;

    // Use command-line bibliographies if explicitly given
    if !self.bibliographies.is_empty() {
      bibnames = self.bibliographies.clone();
    } else {
      // Otherwise, read the files of the bibliography being processed, then
      // its parent's (Perl's `!!!!!` fallback), then the first bibliography
      // that names any. Perl MakeBibliography.pm:101 reads the FIRST
      // `//ltx:bibliography` for every one, so an inline `{thebibliography}`
      // before `\bibliography{refs}` (no `@files`) left the real one empty,
      // "Missing bibkeys" for every citation (lshort-german/l2kurz,
      // latex-via-exemplos; KNOWN_PERL_ERRORS #277). A bibliography naming no
      // files of its own — biblatex's second `\printbibliography` after the
      // first took the resource list (biblatex_sty.rs) — still reads the
      // first one's.
      // Perl's `||` skips an empty value as well as an absent one. A list the
      // document wrote itself (an empty `{thebibliography}`, a `.bbl`'s
      // entries) holds an `ltx:biblist` and names no files: it borrows none.
      let files_of = |node: &Node| node.get_attribute("files").filter(|f| !f.is_empty());
      let files = files_of(bib_node)
        .or_else(|| bib_node.get_parent().as_ref().and_then(files_of))
        .or_else(|| {
          if !doc.findnodes_at("ltx:biblist", Some(bib_node)).is_empty() {
            return None;
          }
          doc
            .findnodes("//ltx:bibliography[@files]")
            .iter()
            .find_map(files_of)
        });
      if let Some(f) = files {
        from_bibliography = true;
        bibnames = f.split(',').map(|s| s.trim().to_string()).collect();
      }
    }

    let search_paths = doc.get_search_paths();
    let mut bibs: Vec<PostDocument> = Vec::new();
    // Raw sources accumulate rather than converting one-by-one, so that a
    // single recursive session sees them all (Perl L110, L146-165): `@string`
    // macros are file-scoped in BibTeX but shared across a combined payload,
    // and one session is also far cheaper than N.
    let mut rawbibs: Vec<RawBibSource> = Vec::new();

    for bib in &bibnames {
      let mut loaded = false;
      // Perl reaches the raw-`.bib` lookup only from inside the
      // `.bib`/`\bibliography` branch (`MakeBibliography.pm` L126-140), and it
      // is that branch alone whose failure is an `Error`. Hoisting the lookup
      // out of the branch (below) is what lost the raise, so carry the branch
      // condition along instead.
      let is_bib_style = bib.ends_with(".bib") || bib.ends_with(".bib.xml") || from_bibliography;

      // Literal BibTeX handed in on the command line (Perl L121-123).
      if let Some(data) = bib.strip_prefix("literal:") {
        rawbibs.push(RawBibSource::Literal(data.to_string()));
        continue;
      }

      // Try as .xml file
      if bib.ends_with(".xml") {
        if let Some(path) = find_file(bib, search_paths) {
          match PostDocument::new_from_file(&path, PostDocumentOptions {
            source_directory: Some(".".to_string()),
            ..PostDocumentOptions::default()
          }) {
            Ok(bibdoc) => {
              bibs.push(bibdoc);
              loaded = true;
            },
            Err(e) => Warn!("I/O", bib, "Failed to load bibliography '{}': {}", bib, e),
          }
        }
      }
      // Try as .bib or from \bibliography command
      else if is_bib_style {
        let xmlbib = if from_bibliography && !bib.ends_with(".bib") {
          format!("{}.bib", bib)
        } else {
          bib.clone()
        };
        // Look for pre-compiled .bib.xml
        let xml_candidate = if xmlbib.ends_with(".xml") {
          xmlbib.clone()
        } else {
          format!("{}.xml", xmlbib)
        };
        if let Some(path) = find_file(&xml_candidate, search_paths) {
          match PostDocument::new_from_file(&path, PostDocumentOptions {
            source_directory: Some(".".to_string()),
            ..PostDocumentOptions::default()
          }) {
            Ok(bibdoc) => {
              bibs.push(bibdoc);
              loaded = true;
            },
            Err(e) => Warn!("I/O", path, "Failed to load bibliography '{}': {}", path, e),
          }
        }
      }

      // If not loaded yet, queue the raw `.bib` for the recursive session.
      // `kpsewhich` is the last resort, matching Perl's
      // `pathname_find(...) || pathname_kpsewhich($bib)` (L133-134) — a `.bib`
      // installed in the host texmf tree (revtex's `apsrev`, say) resolves
      // there and nowhere else.
      if !loaded {
        let bib_file = if from_bibliography && !bib.ends_with(".bib") {
          format!("{}.bib", bib)
        } else {
          bib.clone()
        };
        // A `.bib` written by `filecontents` lives in the session's virtual
        // file store, never on disk (Perl admits the gap at
        // MakeBibliography.pm:92-93 — `pathname_find` only). Serve it as
        // literal data, as `\input` does for such a file (docsurvey, chet,
        // xreview, koma-moderncvclassic, rub-kunstgeschichte, chemplants).
        // Beyond Perl (OXIDIZED_DESIGN_DIVERGENCES #231). Guard:
        // `06_cluster_bibliography::filecontents_bib_feeds_the_bibliography`.
        if let Some(contents) = latexml_core::binding::virtual_files::vfs_read(&bib_file) {
          rawbibs.push(RawBibSource::Literal(contents));
          loaded = true;
        } else if let Some(bib_path) =
          // (one lookup of the `.bib` the document named, a refusal named as the engine's lookup names it)
          latexml_core::util::pathname::requested_as(&bib_file, || {
              bib_lookup_candidates(&bib_file).iter().find_map(|c| {
                find_file(c, search_paths)
                  .or_else(|| latexml_core::util::pathname::kpsewhich(&[c.as_str()]))
              })
            })
        {
          rawbibs.push(RawBibSource::Path(bib_path));
          loaded = true;
        } else if is_bib_style {
          // Perl L138-140 raises this BEFORE falling through to the Info
          // below, and both reach the log. Dropping it is what let a whole
          // family of lost bibliographies report telemetry `ok`: the shipped
          // `bu1.bbl`/`bu2.bbl` of a bibunits paper are never consulted, the
          // named `.bib` does not exist, and the only trace was an Info.
          // 14 silent papers in the 2605+2606 sandboxes, 691 corpus-wide;
          // witness 2606.04416 (same loss under Perl, which DOES raise here).
          // Audit `docs/parity/BIB_ABSENCE_AUDIT_2026-07-29.md` family F2.
          Error!(
            "missing_file",
            bib,
            "Couldn't find Bibliography '{}'\nSearchpaths were {}",
            bib,
            search_paths.join(",")
          );
        }
      }

      if !loaded {
        Info!(
          "bibliography",
          "missing",
          "Couldn't find usable bibliography for '{}'",
          bib
        );
      }
    }

    // Lastly, if we found any raw .bib files / literal data, convert them —
    // in ONE pass (Perl L146-165).
    if !rawbibs.is_empty() {
      match bib_converter() {
        Some(convert) => {
          let (class, packages) = find_documentclass_and_packages(doc);
          // Perl L188-199: `[$classoptions]$class.cls` then `[$options]$pkg.sty`.
          let mut preloads = Vec::with_capacity(1 + packages.len());
          preloads.push(if class.options.is_empty() {
            format!("{}.cls", class.name)
          } else {
            format!("[{}]{}.cls", class.options, class.name)
          });
          for pkg in &packages {
            preloads.push(if pkg.options.is_empty() {
              format!("{}.sty", pkg.name)
            } else {
              format!("[{}]{}.sty", pkg.options, pkg.name)
            });
          }
          let request = BibConversionRequest {
            sources: rawbibs,
            search_paths: search_paths.to_vec(),
            preloads,
            wanted_keys: wanted_keys.cloned(),
            list: bibs.is_empty().then(|| BibListRequest {
              bibstyle: bib_node.get_attribute("bibstyle"),
              lists:    lists.to_string(),
              cited:    self.cited_in_order(doc, wanted_keys),
            }),
          };
          match convert(&request) {
            Some(converted) => {
              bibs.push(converted.entries);
              listing = converted.listing;
            },
            None => Error!(
              "bibliography",
              "convert",
              "Recursive BibTeX conversion produced no bibliography"
            ),
          }
        },
        // Never silently drop the sources: an uninstalled converter would
        // otherwise render an empty References section with no diagnostic,
        // which is the exact fail-open shape this codebase forbids.
        None => Error!(
          "bibliography",
          "converter",
          "No BibTeX converter installed; cannot convert {} raw bibliography source(s) \
           (call make_bibliography::set_bib_converter before post-processing)",
          rawbibs.len()
        ),
      }
    }

    Info!(
      "bibliography",
      "using",
      "MakeBibliography: using {} bibliographies",
      bibs.len()
    );
    (bibs, listing)
  }

  /// `wanted` (all, for `None`) in the order of the document's citations, those another document lends last.
  fn cited_in_order(&self, doc: &PostDocument, wanted: Option<&Vec<String>>) -> Vec<String> {
    let Some(wanted) = wanted else {
      return vec!["*".to_string()];
    };
    let order = citation_order(doc);
    let mut keys = wanted.clone();
    keys.sort();
    keys.sort_by_key(|key| {
      order
        .get(&key.to_lowercase())
        .copied()
        .unwrap_or(usize::MAX)
    });
    keys
  }

  /// Collect all cited bibliography entries.
  ///
  /// Port of `getBibEntries`.
  /// Scans BIBLABEL:* entries in ObjectDB, resolves to ID:* entries,
  /// extracts author/year/title, transitively includes cited-from-cited entries,
  /// assigns suffixes for duplicate author+year pairs.
  /// Fold every `ltx:bibentry` of one source document into `entries`, keyed by
  /// the lowercased bibkey. Later sources win for a repeated key, matching the
  /// upstream `getBibEntries` loop.
  fn scan_bibentries(entries: &mut HashMap<String, BibEntryData>, srcdoc: &PostDocument) {
    for bibentry in srcdoc.findnodes("//ltx:bibentry") {
      let bibkey = match bibentry.get_attribute("key") {
        Some(k) => k,
        None => continue,
      };
      let lc_key = bibkey.to_lowercase();
      let citations = Self::entry_citations(srcdoc, &bibentry);

      // A key repeated in a later source keeps its first position (bibtex keeps the first entry, "Repeated
      // entry"), its content from the later source as Perl.
      // Two entries whose keys differ only in case are one key here (lowercased, as Perl's `lc` and bibtex's
      // case-insensitive keys), so one of them is lost: bibtex reports it as an error ("Repeated entry"), and amsrefs,
      // whose keys are case-sensitive, prints both — an honest Error naming the entry that is replaced.
      if let Some(previous) = entries.get(&lc_key)
        && previous.bib_key != bibkey
      {
        Error!(
          "unexpected",
          &bibkey,
          "Bibliography entries '{}' and '{}' differ only in case: they share one key and the entry '{}' is replaced",
          previous.bib_key,
          bibkey,
          previous.bib_key
        );
      }
      let db_index = entries.get(&lc_key).map_or(entries.len(), |e| e.db_index);
      entries.insert(lc_key, BibEntryData {
        bib_key: bibkey,
        cited_key: None,
        sort_key: String::new(),
        initial: String::new(),
        author_year: String::new(),
        suffix: None,
        sort_names: String::new(),
        year: String::new(),
        entry_type: String::new(),
        number: 0,
        label_number: None,
        referrers: HashSet::default(),
        bibreferrers: HashSet::default(),
        citations,
        bibentry: Some(bibentry.clone()),
        style_tags: None,
        key_heads: false,
        db_index,
      });
    }
  }

  /// The keys the citations inside `bibentry` cite.
  fn entry_citations(srcdoc: &PostDocument, bibentry: &Node) -> Vec<String> {
    srcdoc
      .findnodes_at(".//@bibrefs", Some(bibentry))
      .iter()
      .filter_map(|n| {
        let val = n.get_content();
        if val.is_empty() { None } else { Some(val) }
      })
      .flat_map(|s| s.split(',').map(String::from).collect::<Vec<_>>())
      .filter(|s| !s.is_empty())
      .collect()
  }

  /// The bib keys this document cites, for the recursive raw-`.bib` conversion
  /// to digest instead of the whole library.
  ///
  /// Reads the same `BIBLABEL:<list>:<key>` ObjectDB records that Step 2 of
  /// [`Self::get_bib_entries`] scans — they are written during the document
  /// conversion, so they are already complete by the time post-processing asks.
  /// Returns `None` (= convert everything) for `\nocite{*}`, and also when no
  /// `BIBLABEL` record exists at all: an empty filter and "no citation data"
  /// are indistinguishable here, and dropping every entry on a missing record
  /// would be a silent, unrecoverable loss.
  fn cited_keys(&self, lists: &[&str]) -> Option<Vec<String>> {
    let mut keys: Vec<String> = Vec::new();
    for db_key in self.db.get_keys() {
      let Some(rest) = db_key.strip_prefix("BIBLABEL:") else {
        continue;
      };
      let Some((list, bibkey)) = rest.split_once(':') else {
        continue;
      };
      // (another document of the site that prints its own bibliography, and lends no citations)
      let lent = |entry: &Entry| entry.is_own() || entry.has_value("referrers");
      if !lists.contains(&list) || !self.db.lookup(db_key).is_some_and(lent) {
        continue;
      }
      if bibkey == "*" {
        return None; // `\nocite{*}` — the document wants the whole library.
      }
      keys.push(bibkey.to_string());
    }
    (!keys.is_empty()).then_some(keys)
  }

  /// Whether this document cites `key` itself.
  fn cites(&self, lists: &[&str], key: &str) -> bool {
    lists.iter().any(|list| {
      self
        .db
        .lookup(&format!("BIBLABEL:{list}:{key}"))
        .is_none_or(|entry| entry.own_value("referrers").is_some())
    })
  }

  /// Whether `key` is an entry of a document this one declares (`\externaldocument`).
  fn imported(&self, lists: &[&str], key: &str) -> bool {
    lists.iter().any(|list| {
      let entry = self.db.lookup(&format!("BIBLABEL:{list}:{key}"));
      entry.is_some_and(|entry| entry.has_value(crate::site_db::IMPORTED))
    })
  }

  /// Whether another document of the site prints a bibliography.
  fn site_has_bibliographies(&self) -> bool {
    self.db.keys_iter().any(|key| {
      key.starts_with("ID:")
        && self.db.lookup(key).is_some_and(|entry| {
          !entry.is_own() && entry.get_string("type") == Some("ltx:bibliography")
        })
    })
  }

  fn get_bib_entries(
    &self,
    doc: &PostDocument,
    bib_node: &Node,
  ) -> (
    HashMap<String, BibEntryData>,
    Vec<PostDocument>,
    Option<BibListing>,
  ) {
    let lists_str = bib_node
      .get_attribute("lists")
      .unwrap_or_else(|| "bibliography".to_string());
    let lists: Vec<&str> = lists_str.split_whitespace().collect();

    // Step 1: Scan bibliography source documents for ltx:bibentry elements.
    // Build a map: lc(bibkey) → { bibkey, bibentry, citations }
    // Import bibentry nodes into the main document so that XPath queries
    // (which use the main document's namespace context) work correctly.
    let mut entries: HashMap<String, BibEntryData> = HashMap::default();
    let (bib_docs, style_listing) =
      self.get_bibliographies(doc, bib_node, self.cited_keys(&lists).as_ref(), &lists_str);
    for bibdoc in &bib_docs {
      Self::scan_bibentries(&mut entries, bibdoc);
    }
    // Also scan the MAIN document for INLINE `ltx:bibentry` elements.
    // OXIDIZED_DESIGN #57 (beyond-Perl). amsrefs writes its bibliography
    // straight into the document — `\begin{bibdiv}\begin{biblist}
    // \bib{key}{article}{...}` — instead of into an external `.bib`, so the
    // entries are already children of `ltx:biblist` and there is no `@files`
    // for `getBibliographies` to resolve. Upstream `getBibEntries` only ever
    // scans `getBibliographies()`, and `process` then deletes every
    // `//ltx:bibentry`, so an amsrefs bibliography is silently dropped WHOLE:
    // empty References plus every `\cite` left dangling, with zero errors
    // reported. Confirmed identical on installed AND vendored Perl 0.8.8
    // (rev 51fea96a) — a shared upstream bug (KNOWN_PERL_ERRORS #49), fixed
    // here rather than reproduced. Papers with an external `.bib` carry no
    // inline `ltx:bibentry`, so this scan is a no-op for them.
    // Witness 2605.01646 (AIPFa.tex, 23 entries), 2605.00783, 2605.03852.
    Self::scan_bibentries(&mut entries, doc);
    // A key several bibliographies list inline is formatted from this bibliography's own entry: the scan above kept
    // the document's last copy, another list's — its data and its `labelnumber` ([`given_number`]). biblatex's
    // refsections each print their own list, numbered on their own (probe r1: refsection 1's list read [3] Knuth,
    // [2] Lamport where pdflatex prints [1], [2]; arXiv 2308.00515, 2406.01695).
    for own in doc.findnodes_at(".//ltx:bibentry", Some(bib_node)) {
      let Some(key) = own.get_attribute("key") else {
        continue;
      };
      if let Some(entry) = entries.get_mut(&key.to_lowercase())
        && entry.bib_key == key
      {
        entry.citations = Self::entry_citations(doc, &own);
        entry.bibentry = Some(own);
      }
    }
    // This bibliography's own entries (an amsrefs `biblist`) are its References as written: amsrefs typesets every
    // `\bib` of a biblist, cited or not, where a `.bib` is a library to take the cited entries from (1012.2719: 34
    // entries, 29 cited, the PDF lists 34). Each bibliography prints its own (two `bibdiv`s, two lists).
    // An entry an amsrefs `\bibselect` read from its database (`class="ltx_bib_library"`) is a library entry:
    // printed when cited, as amsrefs.sty:1291 selects them (1904.05225).
    let mut inline_keys: Vec<String> = doc
      .findnodes_at(".//ltx:bibentry", Some(bib_node))
      .iter()
      .filter(|entry| {
        !entry
          .get_attribute("class")
          .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_bib_library"))
      })
      .filter_map(|entry| entry.get_attribute("key"))
      .collect();
    inline_keys.sort();
    // An inline entry inside ANOTHER bibliography (a second `bibdiv`) is that one's, even when cited from here; an entry
    // in no bibliography (a lone `biblist`) stays anyone's.
    let own_id = crate::document::get_xml_id(bib_node);
    let foreign_keys: HashSet<String> = doc
      .findnodes("//ltx:bibentry")
      .iter()
      .filter(|entry| {
        let mut up = entry.get_parent();
        while let Some(node) = up {
          if name_is(&node, "bibliography") {
            return crate::document::get_xml_id(&node) != own_id;
          }
          up = node.get_parent();
        }
        false
      })
      .filter_map(|entry| entry.get_attribute("key"))
      .map(|key| key.to_lowercase())
      .filter(|key| !inline_keys.iter().any(|own| own.to_lowercase() == *key))
      .collect();

    // Step 2: Collect all cited bibliography keys from BIBLABEL entries in ObjectDB.
    // Note referrers (from outside the bibliography).
    let cite_star = lists
      .iter()
      .any(|list| self.db.lookup(&format!("BIBLABEL:{}:*", list)).is_some());

    let mut queue: Vec<String> = Vec::new();
    for db_key in self.db.get_keys() {
      if !db_key.starts_with("BIBLABEL:") {
        continue;
      }
      let parts: Vec<&str> = db_key.splitn(3, ':').collect();
      if parts.len() < 3 {
        continue;
      }
      let (list, bibkey) = (parts[1], parts[2]);
      if !lists.contains(&list) {
        continue;
      }

      let lc_key = bibkey.to_lowercase();
      if let Some(bentry) = self.db.lookup(db_key) {
        let has_refs = bentry
          .get_value("referrers")
          .map(|v| v.is_truthy())
          .unwrap_or(false);
        if has_refs {
          let mut asked_for = false;
          // Filter referrers: walk up parent chain, skip if inside ltx:bibitem
          if let Some(crate::object_db::Value::Hash(refs)) = bentry.get_value("referrers") {
            for (ref_id, place) in refs {
              let mut rid = ref_id.clone();
              let mut is_from_bib = false;
              while let Some(entry) = self.db.lookup(&format!("ID:{}", rid)) {
                let entry_type = entry.get_string("type").unwrap_or("");
                if entry_type == "ltx:bibitem" {
                  is_from_bib = true;
                  break;
                }
                match entry.get_string("parent").map(String::from) {
                  Some(parent) => rid = parent,
                  None => break,
                }
              }
              if !is_from_bib {
                // Check for case mismatch
                if let Some(existing) = entries.get(&lc_key) {
                  if let Some(ref prev_key) = existing.cited_key {
                    if prev_key != bibkey {
                      Warn!(
                        "bibliography",
                        "case_mismatch",
                        "Case mismatch in bib key '{}' vs '{}'",
                        prev_key,
                        bibkey
                      );
                    }
                  }
                }
                let entry = entries
                  .entry(lc_key.clone())
                  .or_insert_with(|| BibEntryData {
                    bib_key:      bibkey.to_string(),
                    cited_key:    None,
                    sort_key:     String::new(),
                    initial:      String::new(),
                    author_year:  String::new(),
                    suffix:       None,
                    sort_names:   String::new(),
                    year:         String::new(),
                    entry_type:   String::new(),
                    number:       0,
                    label_number: None,
                    referrers:    HashSet::default(),
                    bibreferrers: HashSet::default(),
                    citations:    Vec::new(),
                    bibentry:     None,
                    style_tags:   None,
                    key_heads:    false,
                    db_index:     usize::MAX,
                  });
                entry.cited_key = Some(bibkey.to_string());
                asked_for = true;
                // (a hash: only a `\nocite` stands there, `Scan::bibref_handler`)
                if !matches!(place, crate::object_db::Value::Hash(_)) {
                  entry.referrers.insert(ref_id.clone());
                }
              }
            }
          }
          if asked_for {
            queue.push(bibkey.to_string());
          }
        }
      }
    }

    // `\nocite{*}` asks for the WHOLE library — that is bibtex's own semantic
    // for the star key, and `cited_keys` above already returns None for it so
    // every entry is read. Queue them all.
    //
    // Queueing per BIBLABEL record cannot do this: in a document whose only
    // citation is `\nocite{*}` the sole record IS `*`, Step 3 skips that key by
    // name, and the result was "N bibentries, **0 cited**" over an empty
    // References list — while `pdflatex`+`bibtex` on the same source prints the
    // full list. 7 papers of the 2605+2606 residual are `\nocite{*}`-only;
    // 6-line reproducer: `\nocite{*}` + `\bibliography{t}` with a 2-entry
    // `.bib` gave 0 items against bibtex's 2. Perl skips the star key the same
    // way (`MakeBibliography.pm` L279-313), so this is deliberately BEYOND Perl.
    if cite_star {
      let mut all: Vec<String> = entries.values().map(|e| e.bib_key.clone()).collect();
      all.sort();
      queue.extend(all);
    }
    // an inline key already queued under another case (`\cite{able}` for `\bib{Able}`) is the same entry
    let queued: HashSet<String> = queue.iter().map(|key| key.to_lowercase()).collect();
    queue.extend(
      inline_keys
        .into_iter()
        .filter(|key| !queued.contains(&key.to_lowercase())),
    );
    // A backend's listing ([`given_listing`]) is the entry list: the backend
    // already selected what the document cites (and reported what it could not
    // find — biblatex_sty.rs `\blx@bbl@missing`), so it is printed whole and a
    // citation outside it is not looked for again.
    if let Some(listing) = given_listing(doc, bib_node) {
      let listed: HashSet<String> = listing.iter().map(|key| key.to_lowercase()).collect();
      queue.retain(|key| listed.contains(&key.to_lowercase()));
      queue.extend(listing);
    }

    // So is the list the document's BibTeX style makes: a cited work it leaves out is not printed (a `crossref` parent
    // one child names, 2511.10863), and one it adds is.
    if let Some(listing) = &style_listing {
      let silent: HashSet<String> = listing
        .silent
        .iter()
        .map(|key| key.to_lowercase())
        .collect();
      queue.retain(|key| !silent.contains(&key.to_lowercase()));
      let queued: HashSet<String> = queue.iter().map(|key| key.to_lowercase()).collect();
      queue.extend(
        listing
          .keys
          .iter()
          .filter(|key| !queued.contains(&key.to_lowercase()))
          .cloned(),
      );
    }

    // Step 3: Process queue — transitively include cited entries.
    // For each key, extract names/year/title from bibentry XML.
    let mut seen: HashSet<String> = HashSet::default();
    let mut included: HashMap<String, BibEntryData> = HashMap::default();
    let mut missing_keys: Vec<String> = Vec::new();

    while let Some(bibkey) = queue.pop() {
      if seen.contains(&bibkey) || bibkey == "*" || foreign_keys.contains(&bibkey.to_lowercase()) {
        continue;
      }
      seen.insert(bibkey.clone());
      let lc_key = bibkey.to_lowercase();

      match entries.remove(&lc_key) {
        Some(mut entry) => {
          // Extract metadata from bibentry XML node (if available)
          if let Some(ref bibentry) = entry.bibentry {
            // Perl L318-328 computes TWO name strings and uses them for
            // different things: `$sortnames` (every "Surname Givenname",
            // joined) keys the sort, while `$names` (the SHORT form — "A and
            // B", "A et al") keys `{ay}` and `{initial}`. `extract_names`
            // already carries Perl's bib-key → bib-title fallback (both
            // strings then hold the same text), so no second fallback chain is
            // needed here.
            let (sort_names, short_names, _full_names) = extract_names(doc, bibentry);
            entry.sort_names = sort_names.clone();

            // Year
            let date_content =
              PostDocument::findnodes_foreign("ltx:bib-date[@role='publication']", bibentry)
                .into_iter()
                .next()
                .map(|n| n.get_content())
                .unwrap_or_default();
            let year = extract_four_digit_year(&date_content);
            entry.year = year.clone();

            // The {ay}/sortkey date is the publication date ALONE, on purpose.
            // Perl L330 unions it with `ltx:bib-type`
            // (`ltx:bib-date[@role="publication"] | ltx:bib-type`, whichever
            // comes first in document order); querying the two separately is a
            // settled decision here, so that a `type` field cannot displace the
            // year — see BIBLIOGRAPHY_WORKLIST, "bib-type is safe to emit".
            // A "date else type" stand-in was written while porting the sortkey
            // and REMOVED on review: it contradicts that decision, it is not
            // Perl's rule anyway for an entry carrying both, and it would move
            // sort keys (and with them numbering) with no test or witness.

            // Title
            let title = PostDocument::findnodes_foreign("ltx:bib-title", bibentry)
              .into_iter()
              .next()
              .map(|n| n.get_content())
              .unwrap_or_default();

            // Type
            let entry_type = bibentry
              .get_attribute("type")
              .unwrap_or_else(|| "misc".to_string());
            entry.entry_type = entry_type;

            // Author+year for suffix detection — Perl L336 `"$names.$date"`,
            // i.e. the SHORT names. Using the full sort-names here silently
            // disabled disambiguation for every 3+-author paper: two entries
            // that Perl groups as "Smith et al.1999" carry different coauthor
            // lists, so their full-name keys never collide and neither entry
            // ever got its `a`/`b` suffix.
            // (biblatex's own names of the label, where its bibliography has them)
            let label = given_names(bibentry).map(|names| names.get_content());
            entry.author_year = format!("{}.{}", label.as_ref().unwrap_or(&short_names), year);
            entry.initial = PostDocument::initial(&short_names, true);

            // Sort key — Perl L338, from the FULL sort-names.
            let sort_key = format!("{}.{}.{}.{}", sort_names, year, title, bibkey).to_lowercase();
            entry.sort_key = sort_key.clone();

            // Enqueue transitive citations
            let citations = entry.citations.clone();
            // (the style has listed what its entries cite)
            if style_listing.is_none() {
              queue.extend(citations.iter().cloned());
            }
            included.insert(sort_key, entry);
          } else {
            // A cited key with no entry in this bibliography's files is
            // missing here (Perl MakeBibliography.pm:342-343), also when
            // another list holds its item — a `{thebibliography}`, or an
            // earlier bibliography of a multi-bibliography document, each read
            // from its own `@files` since batch 56jt; bibtex warns for such a
            // `\citation` too. A pseudo-item built from that other item's
            // ObjectDB record read "[n] Cited by: …" with no content and took
            // over the citation's link (arXiv 2605.06049: five, for the keys
            // of its supplement's `{thebibliography}`).
            missing_keys.push(bibkey);
          }
        },
        _ => {
          // Not found in entries map
          missing_keys.push(bibkey);
        },
      }
    }

    // A key of a document this one declares is answered there (xr.sty:104, `\XR@test`'s `\bibcite`).
    missing_keys.retain(|key| !self.imported(&lists, key));
    // What only the site's other documents cite may stand in the bibliography of a third.
    if missing_keys.iter().any(|key| !self.cites(&lists, key)) && self.site_has_bibliographies() {
      missing_keys.retain(|key| self.cites(&lists, key));
    }
    if !missing_keys.is_empty() {
      Warn!(
        "bibliography",
        "missing_keys",
        "Missing bibkeys: {}",
        missing_keys.join(", ")
      );
    }

    // Step 4: Note bibreferrers — for each included entry's citations,
    // mark the cited entry as having this entry as a bibreferrer.
    let citations_map: Vec<(String, Vec<String>)> = included
      .values()
      .map(|e| (e.bib_key.clone(), e.citations.clone()))
      .collect();
    for (bibkey, citations) in &citations_map {
      for cited in citations {
        let lc = cited.to_lowercase();
        // Find which sort_key corresponds to this lc bibkey
        for entry in included.values_mut() {
          if entry.bib_key.to_lowercase() == lc {
            entry.bibreferrers.insert(bibkey.clone());
          }
        }
      }
    }

    Info!(
      "bibliography",
      "count",
      "MakeBibliography: {} bibentries, {} cited",
      entries.len() + included.len(),
      included.len()
    );

    // Step 5: Sort and detect duplicate author+year → assign suffixes.
    // Perl L357 `$doc->unisort(keys %$included)`.
    let mut sorted_keys: Vec<String> = included.keys().cloned().collect();
    unisort(&mut sorted_keys);

    // Port of suffix detection: track by author_year, assign suffixes when duplicated.
    let mut ay_last: HashMap<String, String> = HashMap::default(); // ay → last sort_key with this ay
    for key in &sorted_keys {
      if let Some(entry) = included.get(key) {
        let ay = entry.author_year.clone();
        if let Some(prev_key) = ay_last.get(&ay) {
          let prev_key = prev_key.clone();
          // Previous entry with same ay needs a suffix too
          if let Some(prev) = included.get_mut(&prev_key) {
            if prev.suffix.is_none() {
              prev.suffix = Some(radix_alpha(1));
            }
          }
          let prev_counter = included
            .get(&prev_key)
            .and_then(|p| p.suffix.as_ref())
            .map(|s| suffix_to_counter(s))
            .unwrap_or(1);
          if let Some(e) = included.get_mut(key) {
            e.suffix = Some(radix_alpha(prev_counter + 1));
          }
        }
        ay_last.insert(ay, key.clone());
      }
    }

    // Step 6: Remove sort ERROR nodes from bibentries
    for entry in included.values() {
      if let Some(ref bibentry) = entry.bibentry {
        let sort_errors = PostDocument::findnodes_foreign(".//ltx:ERROR[@class='sort']", bibentry);
        for mut sortnode in sort_errors {
          sortnode.unlink();
        }
      }
    }

    // Numbering is NOT done here: Perl assigns it in FORMAT order
    // (`++$NUMBER` inside `formatBibEntry` L418), which is initial-major once
    // `--splitbibliography` is on. It happens in `process`, alongside the walk
    // that builds the biblists.

    (included, bib_docs, style_listing)
  }

  /// Format a bibliography list.
  ///
  /// Port of `makeBibliographyList`.
  fn make_bibliography_list(
    &self,
    doc: &PostDocument,
    bib_id: &str,
    initial: Option<&str>,
    entries: &HashMap<String, BibEntryData>,
    style: &CitationStyle,
  ) -> NodeData {
    let id = if let Some(init) = initial {
      format!("{}.L1.{}", bib_id, init)
    } else {
      format!("{}.L1", bib_id)
    };

    // Order the rendered list by the number already assigned in `process`. Perl
    // re-`unisort`s here (L398), but the number was likewise assigned in
    // `unisort` order, so for a sorted style the result is identical; for a
    // citation-order style (`sort='false'`, html_feedback #6294) the number
    // carries the citation order and the list must follow it, not re-alphabetize.
    // Keying on the number makes "list order == numbering order" an invariant.
    let mut ordered: Vec<&BibEntryData> = entries.values().collect();
    ordered.sort_by_key(|e| e.number);
    // Every entry here has its `ltx:bibentry`: `get_bib_entries` includes only
    // those, and a cited key without one is missing (Perl MakeBibliography.pm:342).
    let items: Vec<NodeData> = ordered
      .iter()
      .filter_map(|entry| {
        debug_assert!(
          entry.bibentry.is_some(),
          "included entry {} has no bibentry",
          entry.bib_key
        );
        let bibentry = entry.bibentry.as_ref()?;
        Some(self.format_bib_entry(doc, bib_id, entry, bibentry, style))
      })
      .collect();

    NodeData::Element {
      tag:        "ltx:biblist".to_string(),
      attributes: Some(HashMap::from_iter([("xml:id".to_string(), id)])),
      children:   items,
    }
  }

  /// Format a single bibentry into a bibitem.
  ///
  /// Port of `formatBibEntry`.
  fn format_bib_entry(
    &self,
    doc: &PostDocument,
    bib_id: &str,
    entry: &BibEntryData,
    bibentry: &Node,
    style: &CitationStyle,
  ) -> NodeData {
    // ID generation: match Perl's $id =~ s/^bib//; $id = $bibid . $id;
    // (MakeBibliography.pm L407-415; NS-aware read — the bare form always
    // returned None, so every bibitem fell to the .bibN numbering fallback)
    let id = bibitem_id(bib_id, entry, bibentry);

    let cited_key = entry.cited_key.as_deref().unwrap_or(&entry.bib_key);
    let mut children = Vec::new();

    // --- Tags ---
    let mut tags = Vec::new();

    // Number tag — except for an entry its backend labelled
    // ([`entry_given_label`]), which, like a `\bibitem[label]`, has none: its
    // citations print the label.
    let given_label = entry_given_label(entry, style);
    if given_label.is_none() {
      tags.push(NodeData::Element {
        tag:        "ltx:tag".to_string(),
        attributes: Some(HashMap::from_iter([
          ("role".to_string(), "number".to_string()),
          ("class".to_string(), "ltx_bib_number".to_string()),
        ])),
        children:   vec![NodeData::Text(entry.shown_number().to_string())],
      });
    }

    // Authors/fullauthors tags — extracted from bibentry XML if available
    let (author_tag_nodes, has_names, has_key, has_year, has_typetag) =
      self.build_author_year_tags(doc, entry, bibentry, style);
    tags.extend(author_tag_nodes);

    // Refnum tag: depends on citation style
    let mut effective_style = style.clone();
    // Perl: $style = 'numbers' unless (@names || $keytag) && (@year || $typetag)
    if !((has_names || has_key) && (has_year || has_typetag)) {
      effective_style = CitationStyle::Numbers;
    }

    let mut skip_first_block = false;
    match effective_style {
      _ if given_label.is_some() => {
        tags.push(NodeData::Element {
          tag:        "ltx:tag".to_string(),
          attributes: Some(HashMap::from_iter([
            ("role".to_string(), "refnum".to_string()),
            ("class".to_string(), "ltx_bib_abbrv".to_string()),
            ("open".to_string(), "[".to_string()),
            ("close".to_string(), "]".to_string()),
          ])),
          children:   vec![NodeData::Text(given_label.unwrap_or_default())],
        });
      },
      CitationStyle::Numbers => {
        tags.push(NodeData::Element {
          tag:        "ltx:tag".to_string(),
          attributes: Some(HashMap::from_iter([
            ("role".to_string(), "refnum".to_string()),
            ("class".to_string(), "ltx_bib_key".to_string()),
            ("open".to_string(), "[".to_string()),
            ("close".to_string(), "]".to_string()),
          ])),
          children:   vec![NodeData::Text(entry.shown_number().to_string())],
        });
      },
      CitationStyle::Alpha => {
        // AY-style: abbreviation from author names + 2-digit year
        let aa = self.make_alpha_label(doc, entry, bibentry);
        let yy = alpha_label_year(&entry.year);
        let suffix = entry.suffix.as_deref().unwrap_or("");
        tags.push(NodeData::Element {
          tag:        "ltx:tag".to_string(),
          attributes: Some(HashMap::from_iter([
            ("role".to_string(), "refnum".to_string()),
            ("class".to_string(), "ltx_bib_abbrv".to_string()),
            ("open".to_string(), "[".to_string()),
            ("close".to_string(), "]".to_string()),
          ])),
          children:   vec![NodeData::Text(format!("{aa}{yy}{suffix}"))],
        });
      },
      CitationStyle::AuthorYear => {
        // Author-year refnum. Perl (MakeBibliography.pm else-branch L505-517)
        // builds this label from `do_authors`→`do_names`, i.e. EVERY author,
        // with "et al." only for a literal BibTeX "and others"; and it then
        // drops the first block ("Skip redundant 1st block!!") because the
        // authors are already in the label.
        //
        // We use the SHORT form instead — intentional divergence
        // OXIDIZED_DESIGN #71. On a collaboration paper Perl's rule yields a
        // 5104-character citation label (witness arXiv 2607.21432, reported as
        // arXiv/html_feedback#6797) and, with the block skipped, that label is
        // essentially the whole entry.
        //
        // pdflatex is the ground truth for the shape. `aa.bst` over the witness
        // emits
        //   \bibitem[{Abitbol {et~al.}(2025)Abitbol, Abril-Cabezas, …}]{…}
        //   Abitbol, M., Abril-Cabezas, I., Adachi, S., {et~al.} 2025, JCAP …
        // — natbib's SHORT form is the citation label, the long surname list is
        // only natbib's optional full-author form (never printed), and the
        // authors live in the entry BODY. So: short label, and keep the block.
        //
        // Perl already carries the right helper — `do_names_short`
        // (MakeBibliography.pm L586) — defined and never called; `do_names_short`
        // below is its port. Perl's own role="authors" tag likewise truncates at
        // >2 (L433-437), so the full-list label was internally inconsistent.
        skip_first_block = false;
        let suffix = entry.suffix.as_deref().unwrap_or("");
        let authors = PostDocument::findnodes_foreign("ltx:bib-name[@role='author']", bibentry);
        let mut refnum_children: Vec<NodeData> = if let Some(names) = given_names(bibentry) {
          field_content(&names)
        } else if !authors.is_empty() {
          do_names_short(authors)
        } else {
          let editors = label_editors("", |x| PostDocument::findnodes_foreign(x, bibentry));
          if !editors.is_empty() {
            do_editors_a(editors)
          } else {
            // Perl: $keytag->childNodes.
            let key = PostDocument::findnodes_foreign("ltx:bib-key", bibentry)
              .into_iter()
              .next()
              .map(|k| k.get_content())
              .unwrap_or_else(|| entry.bib_key.clone());
            vec![NodeData::Text(key)]
          }
        };
        // Perl always wraps the year part in " ( … )": @year+suffix, else the
        // type tag (the L482 style guard guarantees one of them is present).
        let year_text = if !entry.year.is_empty() {
          format!("{}{}", entry.year, suffix)
        } else {
          PostDocument::findnodes_foreign("ltx:bib-type", bibentry)
            .into_iter()
            .next()
            .map(|t| t.get_content())
            .unwrap_or_default()
        };
        refnum_children.push(NodeData::Text(format!(" ({})", year_text)));
        tags.push(NodeData::Element {
          tag:        "ltx:tag".to_string(),
          attributes: Some(HashMap::from_iter([
            ("role".to_string(), "refnum".to_string()),
            ("class".to_string(), "ltx_bib_author-year".to_string()),
          ])),
          children:   refnum_children,
        });
      },
    }

    // The style's own label takes the place of ours; the title is no part of a `\bibitem`'s. The author and the year stay
    // ours unless natbib took them from the label (`key`): abntex2-alf.bst gives them in the entry's text
    // (`\abntrefinfo`), a jurabib label in jurabib's own fields.
    if let Some(style_tags) = &entry.style_tags {
      let given = style_tags.get_child_elements();
      let kept = if gives_role(style_tags, "key") && !entry.has_nameless_label() {
        &["title"][..]
      } else {
        &["title", "authors", "fullauthors", "year"]
      };
      tags.retain(|tag| kept.iter().any(|role| has_role(tag, role)));
      tags.splice(0..0, given.into_iter().map(NodeData::XmlNode));
    }
    // The year the label shown says, whoever made it: a number (natbib with ieeetr, `[super]`: 2512.00205, 2602.11060)
    // and a letter alone ("Twin [a]") say none. Asked of both tags, as a key may hold digits ("WMO2021").
    let label_year = (*style == CitationStyle::AuthorYear)
      .then(|| tag_text(&tags, "year"))
      .flatten()
      .filter(|year| tag_text(&tags, "refnum").is_some_and(|label| label.contains(year.as_str())));
    if !tags.is_empty() {
      children.push(NodeData::Element {
        tag:        "ltx:tags".to_string(),
        attributes: None,
        children:   tags,
      });
    }

    // --- Content blocks ---
    let mut dropped_year = None;
    let blocks = self.format_blocks(
      doc,
      entry,
      bibentry,
      skip_first_block,
      label_year.as_deref(),
      &mut dropped_year,
    );
    if let Some(year) = dropped_year {
      self.dropped_years.borrow_mut().insert(id.clone(), year);
    }
    children.extend(blocks);

    // --- Cited-by block ---
    let mut citedby: Vec<NodeData> = Vec::new();
    let mut sorted_referrers: Vec<&String> = entry.referrers.iter().collect();
    sorted_referrers.sort();
    for ref_id in &sorted_referrers {
      citedby.push(NodeData::Element {
        tag:        "ltx:ref".to_string(),
        attributes: Some(HashMap::from_iter([
          ("idref".to_string(), (*ref_id).clone()),
          ("show".to_string(), "typerefnum".to_string()),
        ])),
        children:   vec![],
      });
    }
    if !entry.bibreferrers.is_empty() {
      let mut sorted_bibrefs: Vec<&String> = entry.bibreferrers.iter().collect();
      sorted_bibrefs.sort();
      citedby.push(NodeData::Element {
        tag:        "ltx:bibref".to_string(),
        attributes: Some(HashMap::from_iter([
          (
            "bibrefs".to_string(),
            sorted_bibrefs
              .iter()
              .map(|s| s.as_str())
              .collect::<Vec<_>>()
              .join(","),
          ),
          ("show".to_string(), "refnum".to_string()),
        ])),
        children:   vec![],
      });
    }
    if !citedby.is_empty() {
      let conjoined = PostDocument::conjoin(
        crate::document::Conjunction::Simple(",\n".to_string()),
        citedby,
      );
      let mut block_children = vec![NodeData::Text("Cited by: ".to_string())];
      block_children.extend(conjoined);
      block_children.push(NodeData::Text(".".to_string()));
      children.push(NodeData::Element {
        tag:        "ltx:bibblock".to_string(),
        attributes: Some(HashMap::from_iter([(
          "class".to_string(),
          "ltx_bib_cited".to_string(),
        )])),
        children:   block_children,
      });
    }

    let mut attributes = HashMap::from_iter([
      ("xml:id".to_string(), id),
      ("key".to_string(), cited_key.to_string()),
      ("type".to_string(), entry.entry_type.clone()),
    ]);
    // The entry type is the author's (`@my+type`, a stray `misc@misc`): one clean token, or none.
    if let Some(class) = class_token("ltx_bib_", entry.bib_type()) {
      attributes.insert("class".to_string(), class);
    }
    NodeData::Element {
      tag: "ltx:bibitem".to_string(),
      attributes: Some(attributes),
      children,
    }
  }

  /// Build author/year/key/title/type tags from bibentry XML.
  ///
  /// Returns: (tag nodes, has_names, has_key, has_year, has_typetag)
  fn build_author_year_tags(
    &self,
    doc: &PostDocument,
    entry: &BibEntryData,
    bibentry: &Node,
    style: &CitationStyle,
  ) -> (Vec<NodeData>, bool, bool, bool, bool) {
    let mut tags = Vec::new();
    let mut has_names = false;
    let mut has_key = false;
    let mut has_year = false;
    let mut has_typetag = false;

    // Author surnames from bibentry XML
    let mut surnames: Vec<Node> =
      doc.findnodes_at("ltx:bib-name[@role='author']/ltx:surname", Some(bibentry));
    if surnames.is_empty() {
      surnames = label_editors("/ltx:surname", |x| doc.findnodes_at(x, Some(bibentry)));
    }

    if surnames.len() > 2 {
      has_names = true;
      // Short: first author + et al.
      let first_text = surnames[0].get_content();
      tags.push(NodeData::Element {
        tag:        "ltx:tag".to_string(),
        attributes: Some(HashMap::from_iter([
          ("role".to_string(), "authors".to_string()),
          ("class".to_string(), "ltx_bib_author".to_string()),
        ])),
        children:   vec![NodeData::Text(first_text), NodeData::Element {
          tag:        "ltx:text".to_string(),
          attributes: Some(HashMap::from_iter([(
            "class".to_string(),
            "ltx_bib_etal".to_string(),
          )])),
          children:   vec![NodeData::Text(" et al.".to_string())],
        }],
      });
      // Full: all names
      let mut full_children: Vec<NodeData> = Vec::new();
      for (i, surname) in surnames.iter().enumerate() {
        if i > 0 && i < surnames.len() - 1 {
          full_children.push(NodeData::Text(", ".to_string()));
        } else if i == surnames.len() - 1 {
          full_children.push(NodeData::Text(" and ".to_string()));
        }
        full_children.push(NodeData::Text(surname.get_content()));
      }
      tags.push(NodeData::Element {
        tag:        "ltx:tag".to_string(),
        attributes: Some(HashMap::from_iter([
          ("role".to_string(), "fullauthors".to_string()),
          ("class".to_string(), "ltx_bib_author".to_string()),
        ])),
        children:   full_children,
      });
    } else if surnames.len() == 2 {
      has_names = true;
      tags.push(NodeData::Element {
        tag:        "ltx:tag".to_string(),
        attributes: Some(HashMap::from_iter([
          ("role".to_string(), "authors".to_string()),
          ("class".to_string(), "ltx_bib_author".to_string()),
        ])),
        children:   vec![
          NodeData::Text(surnames[0].get_content()),
          NodeData::Text(" and ".to_string()),
          NodeData::Text(surnames[1].get_content()),
        ],
      });
    } else if !surnames.is_empty() {
      has_names = true;
      tags.push(NodeData::Element {
        tag:        "ltx:tag".to_string(),
        attributes: Some(HashMap::from_iter([
          ("role".to_string(), "authors".to_string()),
          ("class".to_string(), "ltx_bib_author".to_string()),
        ])),
        children:   vec![NodeData::Text(surnames[0].get_content())],
      });
    }
    if let Some(names) = given_names(bibentry) {
      has_names = true;
      tags.retain(|tag| !has_role(tag, "authors"));
      tags.push(NodeData::Element {
        tag:        "ltx:tag".to_string(),
        attributes: Some(HashMap::from_iter([
          ("role".to_string(), "authors".to_string()),
          ("class".to_string(), "ltx_bib_author".to_string()),
        ])),
        children:   field_content(&names),
      });
    }

    // Key tag
    if let Some(key_node) = PostDocument::findnodes_foreign("ltx:bib-key", bibentry)
      .into_iter()
      .next()
    {
      has_key = true;
      tags.push(NodeData::Element {
        tag:        "ltx:tag".to_string(),
        attributes: Some(HashMap::from_iter([
          ("role".to_string(), "key".to_string()),
          ("class".to_string(), "ltx_bib_key".to_string()),
        ])),
        children:   vec![NodeData::Text(key_node.get_content())],
      });
    }

    // Year tag
    if let Some(date_node) =
      PostDocument::findnodes_foreign("ltx:bib-date[@role='publication']", bibentry)
        .into_iter()
        .next()
    {
      has_year = true;
      let year_text = extract_four_digit_year(&date_node.get_content());
      // natbib.sty:645-674: numbered citations print no same-author-year letter (`\natexlab##1{}`), so neither
      // does `\citeyear`, which reads this tag; Perl adds it in every style (MakeBibliography.pm:465;
      // KNOWN_PERL_ERRORS #1445).
      let suffix = if *style == CitationStyle::Numbers {
        ""
      } else {
        entry.suffix.as_deref().unwrap_or("")
      };
      tags.push(NodeData::Element {
        tag:        "ltx:tag".to_string(),
        attributes: Some(HashMap::from_iter([
          ("role".to_string(), "year".to_string()),
          ("class".to_string(), "ltx_bib_year".to_string()),
        ])),
        children:   vec![NodeData::Text(format!("{}{}", year_text, suffix))],
      });
    }

    // Type tag
    if let Some(type_node) = PostDocument::findnodes_foreign("ltx:bib-type", bibentry)
      .into_iter()
      .next()
    {
      has_typetag = true;
      tags.push(NodeData::Element {
        tag:        "ltx:tag".to_string(),
        attributes: Some(HashMap::from_iter([
          ("role".to_string(), "bibtype".to_string()),
          ("class".to_string(), "ltx_bib_type".to_string()),
        ])),
        children:   vec![NodeData::Text(type_node.get_content())],
      });
    }

    // Title tag
    if let Some(title_node) = PostDocument::findnodes_foreign("ltx:bib-title", bibentry)
      .into_iter()
      .next()
    {
      tags.push(NodeData::Element {
        tag:        "ltx:tag".to_string(),
        attributes: Some(HashMap::from_iter([
          ("role".to_string(), "title".to_string()),
          ("class".to_string(), "ltx_bib_title".to_string()),
        ])),
        children:   vec![NodeData::Text(title_node.get_content())],
      });
    }

    (tags, has_names, has_key, has_year, has_typetag)
  }

  /// Generate alphabetic label for AY/alpha citation style.
  ///
  /// Port of the alpha refnum logic in `formatBibEntry`.
  fn make_alpha_label(&self, doc: &PostDocument, entry: &BibEntryData, bibentry: &Node) -> String {
    let mut surnames: Vec<Node> =
      doc.findnodes_at("ltx:bib-name[@role='author']/ltx:surname", Some(bibentry));
    if surnames.is_empty() {
      surnames = label_editors("/ltx:surname", |x| doc.findnodes_at(x, Some(bibentry)));
    }
    if surnames.len() > 1 {
      // Perl L497-500: `join('', map { substr($_->textContent, 0, 1) })`,
      // truncated to `substr($aa, 0, 3) . "+"` past three. Both are
      // CHARACTER operations, and neither uppercases — only the single-name
      // branch below carries Perl's `uc`. Byte indexing here used to panic
      // outright on a multi-byte initial (`Ångström`), which the citestyle
      // repair makes reachable for every `\bibliographystyle{alpha}`
      // document rather than the handful that spelled the style `alpha`.
      let initials: Vec<char> = surnames
        .iter()
        .map(|n| n.get_content().chars().next().unwrap_or('?'))
        .collect();
      if initials.len() > 3 {
        format!("{}+", initials[..3].iter().collect::<String>())
      } else {
        initials.iter().collect::<String>()
      }
    } else if !surnames.is_empty() {
      let text = surnames[0].get_content();
      substr(&text, 0, 3).to_uppercase()
    } else {
      entry
        .bib_key
        .chars()
        .take(3)
        .collect::<String>()
        .to_uppercase()
    }
  }

  /// Format content blocks using the FMT_SPEC table.
  ///
  /// Port of the block formatting loop in `formatBibEntry` + `%FMT_SPEC`.
  fn format_blocks(
    &self,
    doc: &PostDocument,
    entry: &BibEntryData,
    bibentry: &Node,
    skip_first: bool,
    drop_first_year: Option<&str>,
    dropped_year: &mut Option<String>,
  ) -> Vec<NodeData> {
    let format_type = entry.format_type();
    let block_specs = get_fmt_spec(format_type);
    let mut blocks = Vec::new();
    let mut year_left_out: Option<String> = None;

    for (i, block_spec) in block_specs.iter().enumerate() {
      if skip_first && i == 0 {
        continue;
      }

      let mut items: Vec<NodeData> = Vec::new();
      for field_spec in block_spec {
        // The head of an entry without an author is its key where the style prints it there (`BibListing::keyed`;
        // 2609.13555, 2602.20222), not where it only sorts by it (2609.35104's 40 digits).
        if i == 0
          && field_spec.class == "year"
          && entry.key_heads
          && let Some(key) = PostDocument::findnodes_foreign("ltx:bib-key", bibentry).first()
          && PostDocument::findnodes_foreign("ltx:bib-name[@role='author']", bibentry).is_empty()
        {
          if !items.is_empty() {
            push_unit_text(&mut items, ", ");
          }
          items.push(NodeData::Element {
            tag:        "ltx:text".to_string(),
            attributes: Some(HashMap::from_iter([(
              "class".to_string(),
              "ltx_bib_key".to_string(),
            )])),
            children:   field_content(key),
          });
        }
        // Author-year: a label that reads "Author (Year)" says the year, so the first block leaves it out. Perl drops
        // the whole block, and with it the author list (KNOWN_PERL_ERRORS #61, 2607.21432); biblatex's author-year
        // entries read "[Smith (2020)] John Smith …" too.
        if i == 0
          && field_spec.class == "year"
          && let Some(said) = drop_first_year
        {
          let nodes = PostDocument::findnodes_foreign(
            field_spec.xpath.trim_start_matches('!').trim(),
            bibentry,
          );
          let year = node_data_text(&apply_formatter(doc, field_spec.formatter, &nodes));
          if said.contains(year.trim_matches([' ', '(', ')'])) {
            year_left_out = (!nodes.is_empty()).then_some(year);
            continue;
          }
        }
        let (nodes_found, negated) = {
          let xpath = field_spec.xpath.trim_start_matches('!').trim();
          let negated = field_spec.xpath.starts_with('!');
          if xpath == "true" {
            (true, false)
          } else {
            let found = !PostDocument::findnodes_foreign(xpath, bibentry).is_empty();
            (found, negated)
          }
        };

        // Check condition
        if field_spec.xpath != "true" {
          if negated {
            if nodes_found {
              continue;
            }
          } else {
            if !nodes_found {
              continue;
            }
          }
        }

        // Add punctuation if there are preceding items
        if !field_spec.punct.is_empty() && !items.is_empty() {
          push_unit_text(&mut items, field_spec.punct);
        }
        // Pre-text
        if !field_spec.pre.is_empty() {
          items.push(NodeData::Text(field_spec.pre.to_string()));
        }
        // Content (wrapped in ltx:text with class)
        if !field_spec.class.is_empty() {
          let xpath = field_spec.xpath.trim_start_matches('!').trim();
          let content = if xpath == "true" {
            Vec::new()
          } else {
            let nodes = PostDocument::findnodes_foreign(xpath, bibentry);
            apply_formatter(doc, field_spec.formatter, &nodes)
          };
          if !content.is_empty() {
            items.push(NodeData::Element {
              tag:        "ltx:text".to_string(),
              attributes: Some(HashMap::from_iter([(
                "class".to_string(),
                format!("ltx_bib_{}", field_spec.class),
              )])),
              children:   content,
            });
          }
        }
        // Post-text
        if !field_spec.post.is_empty() {
          push_unit_text(&mut items, field_spec.post);
        }
      }

      if !items.is_empty() {
        blocks.push(make_bibblock("", &items));
        // The left-out year follows the first block with content: the author's, else (no author or editor) the
        // title's.
        if dropped_year.is_none()
          && items
            .iter()
            .any(|item| matches!(item, NodeData::Element { .. }))
        {
          *dropped_year = year_left_out.take();
        }
      }
    }

    // Note + External Links are part of every type's FMT_SPEC via the
    // `meta_block` appended in get_fmt_spec, so the loop above already emits
    // them. (A second, hard-coded copy here previously duplicated every
    // entry's final Note/External-Links bibblock.)

    blocks
  }
}

impl Processor for MakeBibliography {
  fn get_name(&self) -> &str { &self.name }

  fn to_process(&self, doc: &PostDocument) -> Vec<Node> { doc.findnodes("//ltx:bibliography") }

  fn process(&mut self, mut doc: PostDocument, nodes: Vec<Node>) -> ProcessResult {
    // An inline `ltx:bibentry` (amsrefs' `\bib`, a biblatex `.bbl`,
    // biblatex_sty.rs) is the document's own element, and its id — `bib.bib1`,
    // from the `@bibitem` counter — is the one the bibitem made from it is
    // given (`format_bib_entry`, `bib.bib<number>` once released). Held by the
    // entry, which is removed only after formatting, it made the bibitem's id
    // clash: the bibitem was renamed `bib.bib1a`, while its citations and the
    // ObjectDB point at `bib.bib1`, so the list item lost its HTML id and every
    // link to it dangled. An external `.bib`'s entries live in their own
    // document. Beyond Perl, which reads no inline entries (KNOWN_PERL_ERRORS #49).
    for mut entry in doc.findnodes("//ltx:bibentry[@xml:id]") {
      doc.release_id(&mut entry);
    }
    for bib in &nodes {
      // Set before the entries are read: their sort names consult it.
      let biblatex = bib
        .get_attribute("bibstyle")
        .is_some_and(|style| style.starts_with("biblatex"));
      BIBLATEX_BIBLIOGRAPHY.with(|flag| flag.set(biblatex));
      // Skip if already populated
      if !doc.findnodes_at(".//ltx:bibitem", Some(bib)).is_empty() {
        continue;
      }

      // Read citation style from element attributes
      // Perl L481 is `$STYLE{citestyle} || 'numbers'`, and `||` is falsy on the
      // EMPTY string as well as on absent — so an empty attribute must reach
      // `numbers`, not the `else` branch. Before the mapping repair below an
      // empty value fell through to `_ => Numbers` by luck; with `_` now
      // meaning author-year it has to be excluded explicitly, or the repair
      // would introduce an unfaithfulness of its own. Our own engine cannot
      // emit `citestyle=""` (`Document::set_attribute` skips empty values), but
      // `latexml_post` also consumes XML it did not produce.
      let citestyle_str = bib
        .get_attribute("citestyle")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "numbers".to_string());
      // Perl L481-517 branches on exactly three cases, and the mapping was
      // inverted here: `AY` is the ABBREVIATED `[AS64]` label (L485, class
      // `ltx_bib_abbrv`), NOT the spelled-out author-year one, and ANY other
      // non-`numbers` value takes the author-year `else` branch rather than
      // falling back to numbers. `\bibliographystyle{alpha}` sets
      // `CITE_STYLE=AY` (`latex_constructs.rs::lookup_bibstyle_params`, Perl
      // `$BIBSTYLES` L3953-3961), so every alpha-styled document was getting
      // author-year refnums where Perl — and the `.bst` the author chose —
      // give `[AS64]`.
      let style = match citestyle_str.as_str() {
        "numbers" => CitationStyle::Numbers,
        "AY" => CitationStyle::Alpha,
        _ => CitationStyle::AuthorYear,
      };

      // bib_docs must be kept alive as long as entries (bibentry Nodes reference them)
      let (mut entries, _bib_docs, style_listing) = self.get_bib_entries(&doc, bib);
      if entries.is_empty() {
        Info!(
          "bibliography",
          "empty",
          "MakeBibliography: no entries to process"
        );
        continue;
      }

      // Perl MakeBibliography.pm L393-394: bib's id, else the document
      // element's id, else the literal 'bib'. NS-aware reads — the bare
      // forms always fell through to the literal.
      let bib_id = crate::document::get_xml_id(bib)
        .or_else(|| {
          doc
            .get_document_element()
            .as_ref()
            .and_then(crate::document::get_xml_id)
        })
        .unwrap_or_else(|| "bib".to_string());

      // Perl `local $LaTeXML::Post::MakeBibliography::NUMBER = 0` (L55) —
      // reset per `ltx:bibliography`, then incremented once per entry as it is
      // FORMATTED (L418). Under `--splitbibliography` that walk is
      // initial-major, so the counter follows the initial groups rather than
      // the document-global sortkey order; the two coincide whenever an
      // entry's `initial` is the first letter of its sortkey, which is the
      // common case but not guaranteed (`initial` skips leading non-letters).
      //
      // NOTE ON REACH: `self.split` is currently always false — `post.rs`
      // constructs this processor with `split = false` and
      // `--splitbibliography` sits in the deferred CLI cluster. So moving the
      // counter here changes NO production output today; the non-split walk
      // numbers in the same order the old in-`get_bib_entries` pass did. It is
      // done for when that flag lands, and because the counter belongs with
      // the walk it counts.
      let mut number = 0u32;
      // The numbers the list prints ([`number_entry`]): an entry its backend labelled takes none.
      let mut shown = 0u32;

      // Citation-order numbering for an UNSORTED style: the References are
      // numbered by first citation, not alphabetically — matching the `.bst` and
      // the published PDF (html_feedback #6294). Perl always `unisort`s (it reads
      // the sort flag into `%STYLE` but ignores it), so this is a deliberate
      // surpass-Perl. Read from the node's `sort`, which the engine writes from the
      // style (`CITE_SORT`; OXIDIZED_DESIGN_DIVERGENCES #116).
      // Only the non-split walk uses it; `--splitbibliography` is inherently
      // initial-major (alphabetical) and never combines with it.
      //
      // Gated on a NUMERIC list: an author-year bibliography is always ordered
      // alphabetically by author regardless of the `.bst` sort flag, so a numeric
      // style is a precondition. This matters for the natbib/revtex arm
      // (#5930/#6095): natbib now records `bibstyle` even when it stays in
      // author-year mode (no `[numbers]`), and reordering that list by citation
      // would be wrong. An absent `citestyle` defaults to numeric (Perl L481).
      let is_numeric = bib
        .get_attribute("citestyle")
        .as_deref()
        .map(|s| s.is_empty() || s == "numbers")
        .unwrap_or(true);
      let unsorted_style = bib.with_attribute(c"sort", |v| v == "false") == Some(true);
      let cite_order = (is_numeric && unsorted_style).then(|| citation_order(&doc));
      // A listing in the document keeps its own order in every style: biber applied the style's sorting scheme (the
      // `.bbl` order is the PDF's) and biblatex numbers in list order; amsrefs prints each `\bib` where it stands.
      let cite_order = given_listing(&doc, bib)
        .or_else(|| inline_listing(&doc, bib))
        .map(|listing| {
          let mut order: HashMap<String, usize> = HashMap::default();
          for key in listing {
            let next = order.len();
            order.entry(key.to_lowercase()).or_insert(next);
          }
          order
        })
        .or_else(|| style_listing.as_ref().map(BibListing::order))
        .or(cite_order);
      if let Some(listing) = &style_listing {
        let mut tags = listing.tags();
        let keyed: HashSet<String> = listing
          .keyed
          .iter()
          .map(|key| normalize_bib_key(key))
          .collect();
        for entry in entries.values_mut() {
          let key = entry.bib_key.to_lowercase();
          entry.style_tags = tags.remove(&key);
          entry.key_heads = keyed.contains(&key);
        }
        if is_biblatex_bibliography() {
          let order = order_entry_keys(&entries, cite_order.as_ref());
          take_given_letters(&mut entries, &order, &style);
        }
      }
      let prints_urls = bib
        .get_attribute("bibstyle")
        .as_deref()
        .is_some_and(style_prints_urls);
      URLS_AS_TEXT.with(|flag| flag.set(prints_urls));
      let given_names = bib
        .get_attribute("bibstyle")
        .map_or(GivenNameForm::Initials, |style| {
          style_given_name_form(&style, doc.get_search_paths())
        });
      GIVEN_NAME_FORM.with(|form| form.set(given_names));
      let period_rule = PeriodRule::of_style(bib.get_attribute("bibstyle").as_deref());
      PERIOD_RULE.with(|rule| rule.set(period_rule));

      if self.split {
        // Split by initial letter
        let mut by_initial: HashMap<String, Vec<String>> = HashMap::default();
        for (key, entry) in &entries {
          by_initial
            .entry(entry.initial.clone())
            .or_default()
            .push(key.clone());
        }
        let mut initials: Vec<String> = by_initial.keys().cloned().collect();
        initials.sort();
        for group in by_initial.values_mut() {
          unisort(group);
        }
        for initial in &initials {
          // Number this group, then format it — the order Perl's single
          // `++$NUMBER`-as-you-format walk produces.
          // The keys came out of `entries` a few lines above, so a miss is a
          // logic error, not input-dependent — `debug_assert` makes it loud in
          // dev/test without risking a production abort (`maxperf` sets
          // `panic = "abort"`). Incrementing INSIDE the lookup also means a
          // miss could never silently burn a number and shift the whole list.
          for key in &by_initial[initial] {
            debug_assert!(entries.contains_key(key), "grouped key {key} left entries");
            if let Some(entry) = entries.get_mut(key) {
              number_entry(entry, &mut number, &mut shown, &style);
            }
          }
          // Build a subset HashMap for this initial
          let subset: HashMap<String, BibEntryData> = by_initial[initial]
            .iter()
            .filter_map(|k| entries.get(k).map(|e| (k.clone(), clone_entry(e))))
            .collect();
          let biblist = self.make_bibliography_list(&doc, &bib_id, Some(initial), &subset, &style);
          let mut bib_mut = bib.clone();
          doc.add_nodes(&mut bib_mut, &[biblist]);
        }
      } else {
        let sorted_keys = order_entry_keys(&entries, cite_order.as_ref());
        for key in &sorted_keys {
          debug_assert!(entries.contains_key(key), "sorted key {key} left entries");
          if let Some(entry) = entries.get_mut(key) {
            number_entry(entry, &mut number, &mut shown, &style);
          }
        }
        let biblist = self.make_bibliography_list(&doc, &bib_id, None, &entries, &style);
        let mut bib_mut = bib.clone();
        doc.add_nodes(&mut bib_mut, &[biblist]);
      }

      Info!(
        "bibliography",
        "formatted",
        "MakeBibliography: formatted {} entries",
        entries.len()
      );

      // Register formatted bibitems in ObjectDB so CrossRef can resolve citations.
      // Port of Perl's approach where bibitems are registered during Scan,
      // but here we must register them after MakeBibliography creates them.
      let lists_str = bib
        .get_attribute("lists")
        .unwrap_or_else(|| "bibliography".to_string());
      for entry in entries.values() {
        let cited_key = entry.cited_key.as_deref().unwrap_or(&entry.bib_key);
        // The id format_bib_entry gave its bibitem.
        debug_assert!(
          entry.bibentry.is_some(),
          "included entry {} has no bibentry",
          entry.bib_key
        );
        let Some(bibentry) = entry.bibentry.as_ref() else {
          continue;
        };
        let bibitem_id = bibitem_id(&bib_id, entry, bibentry);

        // Register BIBLABEL:{list}:{key} → id
        for list in lists_str.split_whitespace() {
          let label_key = format!("BIBLABEL:{}:{}", list, cited_key);
          self.db.register(&label_key, vec![(
            "id",
            crate::object_db::Value::from(bibitem_id.as_str()),
          )]);
        }

        // Register ID:{id} with type, location, and number for CrossRef URL
        // generation. The author-year metadata (`authors`/`year`/`refnum`/…) the
        // fill phase needs is registered by the rescan below, read from the
        // bibitem's own `<ltx:tag>` children — see the rescan comment.
        let location = doc.site_relative_destination().unwrap_or_default();
        let mut values = vec![
          ("type", crate::object_db::Value::from("ltx:bibitem")),
          ("location", crate::object_db::Value::from(location.as_str())),
          ("fragid", crate::object_db::Value::from(bibitem_id.as_str())),
        ];
        // A labelled entry is cited by its label (its refnum), not a number.
        // (a style's label brings its number, if it has one: the rescan below)
        if entry.style_tags.is_none() && entry_given_label(entry, &style).is_none() {
          values.push((
            "number",
            crate::object_db::Value::from(entry.shown_number().to_string().as_str()),
          ));
        }
        if entry.has_nameless_label() {
          values.push(("namelesslabel", crate::object_db::Value::from(true)));
        }
        self.db.register(&format!("ID:{}", bibitem_id), values);
      }
    }

    // Stand in for Perl's rescan of the generated subtree.
    //
    // Perl `Collector::rescan` (Collector.pm L97) re-runs the WHOLE Scan over
    // the post-MakeBibliography document (called at MakeBibliography.pm L71,
    // L78), so every id-bearing node in the generated bibliography — the
    // enclosing `ltx:biblist`, and any id'd markup CLONED IN from a bibentry
    // (an `ltx:Math` in a title, a styled `ltx:text`, …) — lands in the
    // ObjectDB. That entry is what `CrossRef::fill_in_frags` ("Any nodes with
    // an ID will get a fragid", CrossRef.pm L312-324) needs before it will
    // stamp `fragid`, and the HTML5 XSLT's `add_id` emits the HTML `id` from
    // `@fragid` ALONE. So an unregistered node reaches HTML with NO id.
    //
    // This port hand-registers the bibitems just above (Perl's Scan is what
    // registers them there) but nothing else, so both classes were lost:
    // Perl's `<ul id="bib.L1">` was a bare `<ul>` here, and a `$…$` inside a
    // bib title lost the `bib.bib1.m1a` id Perl emits (measured on same-host
    // 0.8.8). Registering the whole generated subtree covers both.
    //
    // Deliberately narrower than Perl's rescan: this restores the id/fragid
    // half only. It does NOT re-derive `labels`, relations or the richer
    // per-type values a full Scan would, and it never overwrites an entry
    // that already exists — the bibitem registrations above (which carry
    // `type`/`number`) win. Wiring a real `Collector::rescan` is tracked in
    // SYNC_STATUS.
    let location = doc.site_relative_destination().unwrap_or_default();
    for node in doc.findnodes("//ltx:bibliography//*[@xml:id]") {
      let Some(id) = crate::document::get_xml_id(&node) else {
        continue;
      };
      let key = format!("ID:{}", id);
      let qname = doc
        .get_qname(&node)
        .unwrap_or_else(|| "ltx:text".to_string());
      if qname == "ltx:bibitem" {
        // Faithful to Perl's rescan (MakeBibliography.pm L78 re-runs Scan, whose
        // `bibitem_handler` reads the bibitem's `<ltx:tag role="…">` children
        // into the DB): augment this bibitem's already-registered ID entry with
        // its author-year metadata, read from its OWN generated tags via the
        // handler oxide's Scan also uses. CrossRef's fill phase (make_bibcite /
        // `fill_in_bibrefs`) then renders an author-year inline citation matching
        // the References list; without these values it fell back to the bare
        // number (`\cite{beta}` → `2` vs the list's `Beta (2002)`).
        // html_feedback #6276/#6302 (inline-vs-list label mismatch).
        let props = crate::scan::bibitem_tag_props(&doc, &node);
        // The entry as set, for a citation that prints it whole (CrossRef's `FullEntry`, biblatex's `\fullcite`;
        // Scan marks `FULLENTRY` when one exists): a copy that outlives this page, so a citation on another split page
        // finds it.
        let copy = if self.db.lookup("FULLENTRY").is_some() {
          self.db.adopt_xml(&node)
        } else {
          None
        };
        let year = self.dropped_years.borrow_mut().remove(&id);
        if !props.is_empty() || copy.is_some() {
          let entry = self.db.register(&key, vec![]);
          for (k, v) in props {
            entry.set_value(&k, v);
          }
          if let Some(copy) = copy {
            entry.set_value("fullentry", copy);
          }
          if let Some(year) = year {
            entry.set_value("droppedyear", crate::object_db::Value::from(year.as_str()));
          }
        }
      } else if !self.db.lookup(&key).is_some_and(Entry::is_own) {
        // A non-bibitem id-bearing node (an ltx:Math in a title, a styled
        // ltx:text, …) cloned into the generated bibliography: register its
        // id/fragid so CrossRef can stamp it (Perl's rescan covers these too).
        self.db.register(&key, vec![
          ("type", crate::object_db::Value::from(qname.as_str())),
          ("location", crate::object_db::Value::from(location.as_str())),
          ("fragid", crate::object_db::Value::from(id.as_str())),
        ]);
      }
    }

    // Remove any remaining bibentry elements (they've been converted to bibitems)
    let bibentries = doc.findnodes("//ltx:bibentry");
    if !bibentries.is_empty() {
      doc.remove_nodes(&bibentries);
    }

    // Remove empty biblists
    let biblists = doc.findnodes("//ltx:biblist");
    let empty_lists: Vec<Node> = biblists
      .into_iter()
      .filter(|n| {
        n.get_first_child()
          .map(|c| {
            let mut has_element = false;
            let mut current = Some(c);
            while let Some(ref node) = current {
              if node.get_type() == Some(libxml::tree::NodeType::ElementNode) {
                has_element = true;
                break;
              }
              current = node.get_next_sibling();
            }
            !has_element
          })
          .unwrap_or(true)
      })
      .collect();
    if !empty_lists.is_empty() {
      doc.remove_nodes(&empty_lists);
    }

    Ok(vec![doc])
  }
}

// ======================================================================
// FMT_SPEC table — defines the block structure for each bibliography type.
//
// Port of the `%FMT_SPEC` table from MakeBibliography.pm.
// Each type has a sequence of blocks.
// Each block has a sequence of field specifications.

/// A field specification for bibliography formatting.
#[derive(Clone)]
struct FieldSpec {
  /// XPath expression (or "true" for unconditional). Prefix "!" for negation.
  xpath:     &'static str,
  /// Punctuation to insert before this field (if preceding content exists).
  punct:     &'static str,
  /// Text prefix.
  pre:       &'static str,
  /// CSS class (without ltx_bib_ prefix).
  class:     &'static str,
  /// Formatter function name.
  formatter: Formatter,
  /// Text suffix.
  post:      &'static str,
}

#[derive(Clone, Copy)]
enum Formatter {
  Any,
  /// Each matched field a unit of its own, joined by biblatex's
  /// `\newunitpunct` ". ": the rows of `ltx:bib-subtitle`, which holds both a
  /// title's `subtitle` and its `titleaddon` (bibtex.rs; `booksubtitle` and
  /// `booktitleaddon`, `mainsubtitle` and `maintitleaddon` likewise). biblatex
  /// prints the subtitle inside the title unit and the addon after `\newunit`
  /// (biblatex.def:3159-3171 `title`, :3173-3185 `booktitle`, :3187-3199
  /// `maintitle`): "Relativistic groups and analyticity. Proceedings of the
  /// Eighth Nobel Symposium" (biblatex-examples.bib `salam`). The fields keep
  /// their `.bib` order.
  Units,
  Authors,
  EditorsA,
  EditorsB,
  OtherNames,
  Year,
  Type,
  Title,
  ThesisType,
  Edition,
  Pages,
  CrossRef,
  Links,
  None,
}

/// Get the FMT_SPEC block specifications for a bibliography type.
fn get_fmt_spec(format_type: &str) -> Vec<Vec<FieldSpec>> {
  let meta_block: Vec<Vec<FieldSpec>> = vec![
    // A translator (bibtex.rs `\bib@field@default@translator`) is read into
    // `ltx:bib-name[@role='translator']` and was never printed (Perl's
    // FMT_SPEC has no row either); biblatex's standard styles print
    // "Trans. by …" (OXIDIZED_DESIGN_DIVERGENCES #289).
    vec![FieldSpec {
      xpath:     "ltx:bib-name[@role='translator']",
      punct:     "",
      pre:       "Translated by ",
      class:     "translator",
      formatter: Formatter::Authors,
      post:      "",
    }],
    // biblatex's `editora`-`editorc` under their `editor[abc]type` roles
    // (bibtex.rs `\bib@field@default@editora`): "Karl Kilo (compiler)" where
    // biblatex prints "Comp. by Karl Kilo" (biblatex.def:2999-3017). The
    // formatter selects the names the rows above do not print.
    vec![FieldSpec {
      xpath:     "ltx:bib-name",
      punct:     "",
      pre:       "",
      class:     "editor",
      formatter: Formatter::OtherNames,
      post:      "",
    }],
    // biblatex's event (`eventtitle`, `venue`, `eventdate`; bibtex.rs
    // `\bib@field@default@eventtitle`): "Delta Symposium (Echo City),
    // 2002-05-06." (biblatex.def `event+venue+date`).
    vec![
      FieldSpec {
        xpath:     "ltx:bib-related[@type='event']/ltx:bib-title",
        punct:     "",
        pre:       "",
        class:     "event",
        formatter: Formatter::Title,
        post:      "",
      },
      FieldSpec {
        xpath:     "ltx:bib-related[@type='event']/ltx:bib-subtitle",
        punct:     ". ",
        pre:       "",
        class:     "subtitle",
        formatter: Formatter::Units,
        post:      "",
      },
      FieldSpec {
        xpath:     "ltx:bib-related[@type='event']/ltx:bib-place",
        punct:     " ",
        pre:       "(",
        class:     "place",
        formatter: Formatter::Any,
        post:      ")",
      },
      FieldSpec {
        xpath:     "ltx:bib-related[@type='event']/ltx:bib-date",
        punct:     ", ",
        pre:       "",
        class:     "date",
        formatter: Formatter::Any,
        post:      "",
      },
      FieldSpec {
        xpath:     "true",
        punct:     ".",
        pre:       "",
        class:     "",
        formatter: Formatter::None,
        post:      "",
      },
    ],
    // A `@periodical`'s issue (an article's is in the journal block).
    vec![
      FieldSpec {
        xpath:     "ltx:bib-related[@type='issue']/ltx:bib-title",
        punct:     "",
        pre:       "",
        class:     "issuetitle",
        formatter: Formatter::Title,
        post:      "",
      },
      FieldSpec {
        xpath:     "ltx:bib-related[@type='issue']/ltx:bib-subtitle",
        punct:     ". ",
        pre:       "",
        class:     "subtitle",
        formatter: Formatter::Units,
        post:      "",
      },
      FieldSpec {
        xpath:     "true",
        punct:     ".",
        pre:       "",
        class:     "",
        formatter: Formatter::None,
        post:      "",
      },
    ],
    // An entry's notes — `note`, `howpublished` and `addendum` are all
    // `ltx:bib-note` (bibtex.rs) — are units of their own, as BibTeX's
    // `new.block` and biblatex's `\newunit` print them: "Note: Novemberhow.
    // Limanote. Mikeaddendum". Perl's `do_any` (MakeBibliography.pm:688) ran
    // them together (KNOWN_PERL_ERRORS #280; witness
    // biblatex-chicago/cms-notes-sample).
    vec![FieldSpec {
      xpath:     "ltx:bib-note",
      punct:     "",
      pre:       "Note: ",
      class:     "note",
      formatter: Formatter::Units,
      post:      "",
    }],
    // biblatex's `urldate` (bibtex.rs `\bib@field@default@urldate`).
    vec![FieldSpec {
      xpath:     "ltx:bib-date[@role='accessed']",
      punct:     "",
      pre:       "Accessed: ",
      class:     "accessed",
      formatter: Formatter::Any,
      post:      "",
    }],
    vec![FieldSpec {
      xpath:     "ltx:bib-links | ltx:bib-review | ltx:bib-identifier | ltx:bib-url",
      punct:     "",
      pre:       "External Links: ",
      class:     "links",
      formatter: Formatter::Links,
      post:      "",
    }],
  ];

  let mut blocks = match format_type {
    "article" => vec![
      // Block 1: authors + year
      vec![
        FieldSpec {
          xpath:     "ltx:bib-name[@role='author']",
          punct:     "",
          pre:       "",
          class:     "author",
          formatter: Formatter::Authors,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-date[@role='publication']",
          punct:     "",
          pre:       "",
          class:     "year",
          formatter: Formatter::Year,
          post:      "",
        },
      ],
      // Block 2: title
      vec![
        FieldSpec {
          xpath:     "ltx:bib-title",
          punct:     "",
          pre:       "",
          class:     "title",
          formatter: Formatter::Title,
          post:      ".",
        },
        FieldSpec {
          xpath:     "ltx:bib-subtitle",
          punct:     " ",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      ".",
        },
      ],
      // Block 3: journal details
      vec![
        FieldSpec {
          xpath:     "ltx:bib-part[@role='part']",
          punct:     "",
          pre:       "",
          class:     "part",
          formatter: Formatter::Any,
          post:      "",
        },
        // The journal host's title: an article's only titled related object
        // until biblatex's main title (`mvbook`) and event (bibtex.rs
        // `\bib@field@default@maintitle` / `@eventtitle`) became two more.
        FieldSpec {
          xpath:     "ltx:bib-related[@type='journal']/ltx:bib-title",
          punct:     ", ",
          pre:       "",
          class:     "journal",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='volume']",
          punct:     " ",
          pre:       "",
          class:     "volume",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='number']",
          punct:     " ",
          pre:       "(",
          class:     "number",
          formatter: Formatter::Any,
          post:      ")",
        },
        // biblatex's issue title, a part of the journal host: "Journal Name
        // (2003): Foxtrot Special Issue" (biblatex.def:3230-3240 `issue`).
        FieldSpec {
          xpath:     "ltx:bib-related/ltx:bib-related[@type='issue']/ltx:bib-title",
          punct:     ": ",
          pre:       "",
          class:     "issuetitle",
          formatter: Formatter::Title,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-related/ltx:bib-related[@type='issue']/ltx:bib-subtitle",
          punct:     ". ",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-status",
          punct:     ", ",
          pre:       "(",
          class:     "status",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='pages']",
          punct:     ", ",
          pre:       "",
          class:     "pages",
          formatter: Formatter::Pages,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-language",
          punct:     " ",
          pre:       "(",
          class:     "language",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "true",
          punct:     ".",
          pre:       "",
          class:     "",
          formatter: Formatter::None,
          post:      "",
        },
      ],
    ],
    "book" => vec![
      vec![
        FieldSpec {
          xpath:     "ltx:bib-name[@role='author']",
          punct:     "",
          pre:       "",
          class:     "author",
          formatter: Formatter::Authors,
          post:      "",
        },
        // ", " after the author, as the editor follows other fields
        // (`do_editorsB` rows); Perl's "" glued "HandelAtlanta Symphony (Ed.)"
        // (MakeBibliography.pm:708, :752, :769, :783; KNOWN_PERL_ERRORS #280;
        // witness biblatex-chicago/cms-notes-sample).
        FieldSpec {
          xpath:     "ltx:bib-name[@role='editor']",
          punct:     ", ",
          pre:       "",
          class:     "editor",
          formatter: Formatter::EditorsA,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-date[@role='publication']",
          punct:     "",
          pre:       "",
          class:     "year",
          formatter: Formatter::Year,
          post:      "",
        },
      ],
      vec![
        FieldSpec {
          xpath:     "ltx:bib-title",
          punct:     "",
          pre:       "",
          class:     "title",
          formatter: Formatter::Title,
          post:      ".",
        },
        FieldSpec {
          xpath:     "ltx:bib-subtitle",
          punct:     " ",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      ".",
        },
      ],
      vec![
        FieldSpec {
          xpath:     "ltx:bib-type",
          punct:     "",
          pre:       "",
          class:     "type",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-edition",
          punct:     ", ",
          pre:       "",
          class:     "edition",
          formatter: Formatter::Edition,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='series']",
          punct:     ", ",
          pre:       "",
          class:     "series",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='volume']",
          punct:     ", ",
          pre:       "Vol. ",
          class:     "volume",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='part']",
          punct:     ", ",
          pre:       "Part ",
          class:     "part",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-publisher",
          punct:     ", ",
          pre:       " ",
          class:     "publisher",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-organization",
          punct:     ", ",
          pre:       " ",
          class:     "publisher",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-place",
          punct:     ", ",
          pre:       "",
          class:     "place",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-status",
          punct:     " ",
          pre:       "(",
          class:     "status",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "ltx:bib-language",
          punct:     " ",
          pre:       "(",
          class:     "language",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "true",
          punct:     ".",
          pre:       "",
          class:     "",
          formatter: Formatter::None,
          post:      "",
        },
      ],
    ],
    "incollection" => vec![
      vec![
        FieldSpec {
          xpath:     "ltx:bib-name[@role='author']",
          punct:     "",
          pre:       "",
          class:     "author",
          formatter: Formatter::Authors,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-date[@role='publication']",
          punct:     "",
          pre:       "",
          class:     "year",
          formatter: Formatter::Year,
          post:      "",
        },
      ],
      vec![
        FieldSpec {
          xpath:     "ltx:bib-title",
          punct:     "",
          pre:       "",
          class:     "title",
          formatter: Formatter::Title,
          post:      ".",
        },
        FieldSpec {
          xpath:     "ltx:bib-subtitle",
          punct:     " ",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      ".",
        },
      ],
      vec![
        FieldSpec {
          xpath:     "ltx:bib-type",
          punct:     "",
          pre:       "",
          class:     "type",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-related[@bibrefs]",
          punct:     " ",
          pre:       "See ",
          class:     "crossref",
          formatter: Formatter::CrossRef,
          post:      ",",
        },
        // "In <main title>. <main subtitle>. <book title>, <book subtitle>,":
        // biblatex's main title is the host of the book, nested in it (bibtex.rs
        // `\bib@field@inbook@maintitle`), and precedes it (biblatex.def
        // `maintitle+booktitle`, standard.bbx:260). The "In " is its own row so
        // that whichever title comes first carries it; an entry without a
        // main title prints exactly Perl's row (MakeBibliography.pm:720-721).
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-title",
          punct:     " ",
          pre:       "In ",
          class:     "",
          formatter: Formatter::None,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-related[@role='host']/ltx:bib-title",
          punct:     "",
          pre:       "",
          class:     "maintitle",
          formatter: Formatter::Title,
          post:      ". ",
        },
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-related[@role='host']/ltx:bib-subtitle",
          punct:     "",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      ". ",
        },
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-title",
          punct:     "",
          pre:       "",
          class:     "inbook",
          formatter: Formatter::Title,
          post:      ",",
        },
        // biblatex's `booksubtitle`/`booktitleaddon` (bibtex.rs
        // `\bib@field@default@booksubtitle`).
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-subtitle",
          punct:     " ",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      ",",
        },
        // The event of the proceedings (biblatex's `eventtitle`/`venue`/
        // `eventdate` of an `@inproceedings`, bibtex.rs
        // `\bib@field@inproceedings@eventtitle`): "Delta Symposium (Echo City),
        // 2002-05-06" (biblatex.def `event+venue+date`).
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-related[@type='event']/ltx:bib-title",
          punct:     " ",
          pre:       "",
          class:     "event",
          formatter: Formatter::Title,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-related[@type='event']/ltx:bib-subtitle",
          punct:     ". ",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-related[@type='event']/ltx:bib-place",
          punct:     " ",
          pre:       "(",
          class:     "place",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-related[@type='event']/ltx:bib-date",
          punct:     ", ",
          pre:       "",
          class:     "date",
          formatter: Formatter::Any,
          post:      "",
        },
        // An event whose host has no title, as an amsrefs `conference` beside a `book` of series and publisher
        // (amsrefs.sty:418-419), takes the comma of that title (1410.4173).
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])][not(ltx:bib-title)]/ltx:bib-related[@type='event']",
          punct:     "",
          pre:       "",
          class:     "",
          formatter: Formatter::None,
          post:      ",",
        },
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-name[@role='editor']",
          punct:     " ",
          pre:       " ",
          class:     "editor",
          formatter: Formatter::EditorsA,
          post:      ",",
        },
      ],
      vec![
        // The host's edition: `\bib@field@inbook@edition` and
        // `\bib@field@incollection@edition` (bibtex.rs) file it under the host
        // `bib-related`, where no row read it — an in-book/in-collection entry lost
        // its edition, as `@inreference`/`@bookinbook` do once aliased (Oxford
        // English Dictionary "2nd ed.", cms-notes-sample).
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-edition",
          punct:     "",
          pre:       "",
          class:     "edition",
          formatter: Formatter::Edition,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-edition",
          punct:     "",
          pre:       "",
          class:     "edition",
          formatter: Formatter::Edition,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-name[@role='editor']",
          punct:     ", ",
          pre:       "",
          class:     "editor",
          formatter: Formatter::EditorsB,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-related/ltx:bib-part[@role='series']",
          punct:     ", ",
          pre:       "",
          class:     "series",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-related/ltx:bib-part[@role='volume']",
          punct:     ", ",
          pre:       "Vol. ",
          class:     "volume",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-related/ltx:bib-part[@role='part']",
          punct:     ", ",
          pre:       "Part ",
          class:     "part",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-publisher",
          punct:     ", ",
          pre:       " ",
          class:     "publisher",
          formatter: Formatter::Any,
          post:      "",
        },
        // The host's publisher and place: the `.bib` reader files them under
        // `ltx:bib-related` for `@inbook`/`@incollection`/`@inproceedings`
        // (bibtex.rs `\bib@field@incollection@publisher`, BibTeX.pool.ltxml:402),
        // which the direct-child specs never reached. Perl's formatter
        // (MakeBibliography.pm:742-744) reads only the direct children too, so it
        // drops the host's publisher and place (DIVERGENCES #286): the biblatex
        // manuals' "New York: Springer-Verlag" (sweep 120). Gated like Perl's
        // other host rows (:732-734): a crossref'd entry shows "See [parent]"
        // instead, as plain.bst's `format.incoll.inproc.crossref` does.
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-publisher",
          punct:     ", ",
          pre:       " ",
          class:     "publisher",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-organization",
          punct:     ", ",
          pre:       "",
          class:     "publisher",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-place",
          punct:     ", ",
          pre:       "",
          class:     "place",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]/ltx:bib-place",
          punct:     ", ",
          pre:       "",
          class:     "place",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='pages']",
          punct:     ", ",
          pre:       "",
          class:     "pages",
          formatter: Formatter::Pages,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-status",
          punct:     " ",
          pre:       "(",
          class:     "status",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "ltx:bib-language",
          punct:     " ",
          pre:       "(",
          class:     "language",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "true",
          punct:     ".",
          pre:       "",
          class:     "",
          formatter: Formatter::None,
          post:      "",
        },
      ],
    ],
    "report" => vec![
      vec![
        FieldSpec {
          xpath:     "ltx:bib-name[@role='author']",
          punct:     "",
          pre:       "",
          class:     "author",
          formatter: Formatter::Authors,
          post:      "",
        },
        // ", " after the author, as the editor follows other fields
        // (`do_editorsB` rows); Perl's "" glued "HandelAtlanta Symphony (Ed.)"
        // (MakeBibliography.pm:708, :752, :769, :783; KNOWN_PERL_ERRORS #280;
        // witness biblatex-chicago/cms-notes-sample).
        FieldSpec {
          xpath:     "ltx:bib-name[@role='editor']",
          punct:     ", ",
          pre:       "",
          class:     "editor",
          formatter: Formatter::EditorsA,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-date[@role='publication']",
          punct:     "",
          pre:       "",
          class:     "year",
          formatter: Formatter::Year,
          post:      "",
        },
      ],
      vec![
        FieldSpec {
          xpath:     "ltx:bib-title",
          punct:     "",
          pre:       "",
          class:     "title",
          formatter: Formatter::Title,
          post:      ".",
        },
        FieldSpec {
          xpath:     "ltx:bib-subtitle",
          punct:     " ",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      ".",
        },
      ],
      vec![FieldSpec {
        xpath:     "ltx:bib-type",
        punct:     "",
        pre:       "",
        class:     "type",
        formatter: Formatter::Any,
        post:      "",
      }],
      vec![
        // The number follows the entry's type, "Technical Report" where it has none (plain.bst:445-454 `format.tr.number`);
        // Perl's row prints both: "Technical report Technical Report 7" (KNOWN_PERL_ERRORS #1680).
        FieldSpec {
          xpath:     "ltx:bib-part[@role='number'][../ltx:bib-type]",
          punct:     "",
          pre:       " ",
          class:     "number",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='number'][not(../ltx:bib-type)]",
          punct:     "",
          pre:       "Technical Report ",
          class:     "number",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='series']",
          punct:     ", ",
          pre:       "",
          class:     "series",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='volume']",
          punct:     ", ",
          pre:       "Vol. ",
          class:     "volume",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='part']",
          punct:     ", ",
          pre:       "Part ",
          class:     "part",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-publisher",
          punct:     ", ",
          pre:       " ",
          class:     "publisher",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-organization",
          punct:     ", ",
          pre:       " ",
          class:     "publisher",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-place",
          punct:     ", ",
          pre:       " ",
          class:     "place",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-status",
          punct:     ", ",
          pre:       "(",
          class:     "status",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "ltx:bib-language",
          punct:     " ",
          pre:       "(",
          class:     "language",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "true",
          punct:     ".",
          pre:       "",
          class:     "",
          formatter: Formatter::None,
          post:      "",
        },
      ],
    ],
    "thesis" => vec![
      vec![
        FieldSpec {
          xpath:     "ltx:bib-name[@role='author']",
          punct:     "",
          pre:       "",
          class:     "author",
          formatter: Formatter::Authors,
          post:      "",
        },
        // ", " after the author, as the editor follows other fields
        // (`do_editorsB` rows); Perl's "" glued "HandelAtlanta Symphony (Ed.)"
        // (MakeBibliography.pm:708, :752, :769, :783; KNOWN_PERL_ERRORS #280;
        // witness biblatex-chicago/cms-notes-sample).
        FieldSpec {
          xpath:     "ltx:bib-name[@role='editor']",
          punct:     ", ",
          pre:       "",
          class:     "editor",
          formatter: Formatter::EditorsA,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-date[@role='publication']",
          punct:     "",
          pre:       "",
          class:     "year",
          formatter: Formatter::Year,
          post:      "",
        },
      ],
      vec![
        FieldSpec {
          xpath:     "ltx:bib-title",
          punct:     "",
          pre:       "",
          class:     "title",
          formatter: Formatter::Title,
          post:      ".",
        },
        FieldSpec {
          xpath:     "ltx:bib-subtitle",
          punct:     " ",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      ".",
        },
      ],
      vec![
        FieldSpec {
          xpath:     "ltx:bib-type",
          punct:     " ",
          pre:       "",
          class:     "type",
          formatter: Formatter::ThesisType,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-part[@role='part']",
          punct:     ", ",
          pre:       "Part ",
          class:     "part",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-publisher",
          punct:     ", ",
          pre:       "",
          class:     "publisher",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-organization",
          punct:     ", ",
          pre:       "",
          class:     "publisher",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-place",
          punct:     ", ",
          pre:       "",
          class:     "place",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-status",
          punct:     ", ",
          pre:       "(",
          class:     "status",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "ltx:bib-language",
          punct:     ", ",
          pre:       "(",
          class:     "language",
          formatter: Formatter::Any,
          post:      ")",
        },
        FieldSpec {
          xpath:     "true",
          punct:     ".",
          pre:       "",
          class:     "",
          formatter: Formatter::None,
          post:      "",
        },
      ],
    ],
    "website" => vec![
      vec![
        FieldSpec {
          xpath:     "ltx:bib-name[@role='author']",
          punct:     "",
          pre:       "",
          class:     "author",
          formatter: Formatter::Authors,
          post:      "",
        },
        // ", " after the author, as the editor follows other fields
        // (`do_editorsB` rows); Perl's "" glued "HandelAtlanta Symphony (Ed.)"
        // (MakeBibliography.pm:708, :752, :769, :783; KNOWN_PERL_ERRORS #280;
        // witness biblatex-chicago/cms-notes-sample).
        FieldSpec {
          xpath:     "ltx:bib-name[@role='editor']",
          punct:     ", ",
          pre:       "",
          class:     "editor",
          formatter: Formatter::EditorsA,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-date[@role='publication']",
          punct:     "",
          pre:       "",
          class:     "year",
          formatter: Formatter::Year,
          post:      "",
        },
        // The website's title and type share the name block (Perl
        // MakeBibliography.pm:781-787), all with "" punctuation: "V.
        // JacobsonModified TCP…(Website)". The title follows the name and year
        // after a space, as a title's block follows theirs in every other type,
        // and the type after a space, as Perl's other parenthesized rows
        // (`status`, `language`) do (KNOWN_PERL_ERRORS #280; witness
        // biblatex-ieee/biblatex-ieee).
        FieldSpec {
          xpath:     "ltx:bib-title",
          punct:     " ",
          pre:       "",
          class:     "title",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-subtitle",
          punct:     " ",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-type",
          punct:     " ",
          pre:       "",
          class:     "type",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "! ltx:bib-type",
          punct:     " ",
          pre:       "",
          class:     "type",
          formatter: Formatter::None,
          post:      "(Website)",
        },
      ],
      vec![
        FieldSpec {
          xpath:     "ltx:bib-organization",
          punct:     ", ",
          pre:       " ",
          class:     "publisher",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-place",
          punct:     ", ",
          pre:       "",
          class:     "place",
          formatter: Formatter::Any,
          post:      "",
        },
        FieldSpec {
          xpath:     "true",
          punct:     ".",
          pre:       "",
          class:     "",
          formatter: Formatter::None,
          post:      "",
        },
      ],
    ],
    _ => vec![
      // Default: same as book
      vec![
        FieldSpec {
          xpath:     "ltx:bib-name[@role='author']",
          punct:     "",
          pre:       "",
          class:     "author",
          formatter: Formatter::Authors,
          post:      "",
        },
        FieldSpec {
          xpath:     "ltx:bib-date[@role='publication']",
          punct:     "",
          pre:       "",
          class:     "year",
          formatter: Formatter::Year,
          post:      "",
        },
      ],
      vec![
        FieldSpec {
          xpath:     "ltx:bib-title",
          punct:     "",
          pre:       "",
          class:     "title",
          formatter: Formatter::Title,
          post:      ".",
        },
        FieldSpec {
          xpath:     "ltx:bib-subtitle",
          punct:     " ",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      ".",
        },
      ],
    ],
  };
  // biblatex's main title, the multi-volume work (an entry's own `mvbook` host
  // unless the entry is a part, whose book host carries it; bibtex.rs
  // `\bib@field@default@maintitle`), precedes the title in every format:
  // "Hotel Collected Papers. Golf Letters." (standard.bbx:211 `maintitle+title`).
  for block in &mut blocks {
    if let Some(at) = block.iter().position(|spec| spec.xpath == "ltx:bib-title") {
      let main_title = [
        FieldSpec {
          xpath:     "ltx:bib-related[@type='mvbook']/ltx:bib-title",
          punct:     "",
          pre:       "",
          class:     "maintitle",
          formatter: Formatter::Title,
          post:      ". ",
        },
        FieldSpec {
          xpath:     "ltx:bib-related[@type='mvbook']/ltx:bib-subtitle",
          punct:     "",
          pre:       "",
          class:     "subtitle",
          formatter: Formatter::Units,
          post:      ". ",
        },
      ];
      block.splice(at..at, main_title);
      break;
    }
  }
  // biblatex's article driver prints the editors after the journal and before
  // the pages (standard.bbx:46-48 `byeditor+others` then `note+pages`: "In:
  // Chronicle. Ed. by Clare Naudziunas, pp. 12–14."); a `.bst`'s `article`
  // prints none (plain.bst), so the row is biblatex's only. Witnesses
  // biblatex-chicago cms-notes/dates/trad-sample.
  let editors = FieldSpec {
    xpath:     "ltx:bib-name[@role='editor']",
    punct:     ". ",
    pre:       "Edited by ",
    class:     "editor",
    formatter: Formatter::Authors,
    post:      "",
  };
  // its `version` where the entry's driver prints one (standard.bbx:365 `dataset`, :406 `manual`, :451 `misc`, which an
  // unknown type takes, :482 `online`, :632 `report`), and what an `online` entry says of its state and language.
  let version = |xpath| FieldSpec {
    xpath,
    punct: ", ",
    pre: "",
    class: "version",
    formatter: Formatter::Any,
    post: "",
  };
  let remark = |xpath, class| FieldSpec {
    xpath,
    punct: " ",
    pre: "(",
    class,
    formatter: Formatter::Any,
    post: ")",
  };
  let own_rows = match format_type {
    "article" => vec![("ltx:bib-part[@role='pages']", editors)],
    "report" => vec![(
      "ltx:bib-part[@role='series']",
      version("ltx:bib-part[@role='version']"),
    )],
    "website" => vec![
      (
        "ltx:bib-organization",
        version("ltx:bib-part[@role='version']"),
      ),
      ("true", remark("ltx:bib-status", "status")),
      ("true", remark("ltx:bib-language", "language")),
    ],
    "book" => vec![(
      "ltx:bib-edition",
      version(
        "ltx:bib-part[@role='version'][not(contains(' book booklet collection periodical proceedings unpublished ', concat(' ',../@type,' ')))]",
      ),
    )],
    _ => vec![],
  };
  for (before, row) in own_rows.into_iter().filter(|_| is_biblatex_bibliography()) {
    for block in &mut blocks {
      if let Some(at) = block.iter().position(|spec| spec.xpath == before) {
        block.insert(at, row);
        break;
      }
    }
  }
  blocks.extend(meta_block);
  blocks
}

// ======================================================================
// Formatting helpers

/// The renderable content of one bibliography field node.
///
/// Perl's field formatters are all `do_any`-shaped — they receive
/// `$doc->cloneNodes(@nodes)` and return the CLONED NODES (`MakeBibliography.pm`
/// L525-531, L550-552), so an `ltx:ref`/`ltx:emph`/`ltx:Math` inside a field
/// reaches the bibitem intact. Taking `get_content()` here instead threw all of
/// that away and kept only the text, which is how `note = {\url{...}}` rendered
/// as dead text even once the field XML carried a proper link.
///
/// Fields whose content is plain text — the overwhelming majority — keep
/// returning a single `Text` node, so their output is byte-identical to before;
/// only a field that actually holds markup takes the cloning path. (Perl clones
/// the field element itself and lets the XSLT render it transparently; we clone
/// its CHILDREN, which yields the same HTML without changing our flatter
/// intermediate shape.)
fn field_content(node: &Node) -> Vec<NodeData> {
  let mut children = Vec::new();
  let mut child = node.get_first_child();
  let mut has_element = false;
  while let Some(n) = child {
    has_element |= n.get_type() == Some(libxml::tree::NodeType::ElementNode);
    child = n.get_next_sibling();
    children.push(n);
  }
  if has_element {
    children.into_iter().map(NodeData::XmlNode).collect()
  } else {
    vec![NodeData::Text(node.get_content())]
  }
}

/// biblatex's punctuation tracker (biblatex.sty:2118-2130 `\blx@addpunct`):
/// `\addperiod` adds nothing after a text that already ends in a mark, since
/// `\DeclarePunctuationPairs{period}{}` (:2026) pairs the period with none of
/// them. Closing brackets and quotes are transparent (space-factor code 0,
/// biblatex.sty:549, :1749-1754). pdflatex + biber print "What is X? A
/// survey", "Second (2nd ed.) Addon", "In the U.S.A. Addon", "Ends with colon:
/// Addon".
fn ends_with_punctuation(text: &str) -> bool {
  text
    .trim_end()
    .trim_end_matches([')', ']', '>', '\'', '`', '’', '”', '"'])
    .ends_with(['.', '?', '!', ',', ';', ':', '…'])
}

/// The fields `nodes` in order, `separator` between two of them: after a field
/// whose printed text already ends in a mark ([`node_trailing_text`],
/// [`ends_with_punctuation`]) only its space, and a blank field prints nothing.
/// A field is blank when it has neither text nor an element — a
/// `note = {\citet{knuth}}` holds an `ltx:bibref` CrossRef fills only later
/// (as `crossref.rs` `fill_in_glossaryrefs` tests emptiness); such a reference,
/// like a formula, ends in no mark.
fn join_fields(nodes: &[Node], separator: &str) -> Vec<NodeData> {
  let space = separator.trim_start_matches(|c: char| !c.is_whitespace());
  let mut result = Vec::new();
  // Whether a field was printed, and whether it ended in a mark.
  let mut previous: Option<bool> = None;
  for node in nodes {
    if node.get_content().trim().is_empty() && node.get_first_element_child().is_none() {
      continue;
    }
    if let Some(ends_in_mark) = previous {
      let joint = if ends_in_mark { space } else { separator };
      result.push(NodeData::Text(joint.to_string()));
    }
    result.extend(field_content(node));
    previous = Some(node_trailing_text(node).is_some_and(|text| ends_with_punctuation(&text)));
  }
  result
}

/// Push a row's `punct` or `post` text onto the block's `items`. A leading
/// period ("." ending a unit, ". " separating two) is dropped when the text
/// before it already ends in a mark, by the style's [`PeriodRule`].
fn push_unit_text(items: &mut Vec<NodeData>, text: &str) {
  let text = match text.strip_prefix('.') {
    Some(rest)
      if trailing_text(items)
        .is_some_and(|last| PERIOD_RULE.with(std::cell::Cell::get).absorbs_period(&last)) =>
    {
      rest
    },
    _ => text,
  };
  if !text.is_empty() {
    items.push(NodeData::Text(text.to_string()));
  }
}

/// The last non-blank text of `items`, as it will print. A formula ends in
/// no mark — "$n!$" ends in math: after `$` BibTeX's `add.period$` sees no
/// mark, and the space factor biblatex's tracker reads is reset — and
/// neither does a reference whose text the cross-referencer fills in later;
/// both read as the empty text.
fn trailing_text(items: &[NodeData]) -> Option<String> {
  items.iter().rev().find_map(|item| match item {
    NodeData::Text(text) => (!text.trim().is_empty()).then(|| text.clone()),
    NodeData::Element { tag, children, .. } => {
      element_trailing_text(tag, || trailing_text(children))
    },
    NodeData::XmlNode(node) => node_trailing_text(node),
  })
}

fn node_trailing_text(node: &Node) -> Option<String> {
  match node.get_type() {
    Some(libxml::tree::NodeType::ElementNode) => element_trailing_text(&node.get_name(), || {
      let mut child = node.get_last_child();
      while let Some(n) = child {
        if let Some(text) = node_trailing_text(&n) {
          return Some(text);
        }
        child = n.get_prev_sibling();
      }
      None
    }),
    Some(libxml::tree::NodeType::TextNode) | Some(libxml::tree::NodeType::CDataSectionNode) => {
      let text = node.get_content();
      (!text.trim().is_empty()).then_some(text)
    },
    _ => None,
  }
}

/// [`trailing_text`] of an element named `tag` (qualified or not), whose
/// children give `children_text`.
fn element_trailing_text(
  tag: &str,
  children_text: impl FnOnce() -> Option<String>,
) -> Option<String> {
  match tag.rsplit(':').next().unwrap_or(tag) {
    "Math" => Some(String::new()),
    "ref" | "bibref" | "cite" => children_text().or(Some(String::new())),
    _ => children_text(),
  }
}

/// Apply a formatter function to the given nodes.
///
/// Port of the various `do_*` functions.
fn apply_formatter(doc: &PostDocument, formatter: Formatter, nodes: &[Node]) -> Vec<NodeData> {
  match formatter {
    // Several fields read into one element (`organization` and `institution`
    // are both `ltx:bib-organization`, bibtex.rs) form a list, ", " between
    // its items as between the fields of a block; Perl's `do_any`
    // (MakeBibliography.pm:550) ran them together, "OscarorgCobaltinstitution"
    // (KNOWN_PERL_ERRORS #280).
    Formatter::Any => join_fields(nodes, ", "),
    // biblatex's `\newunit` between the units of one title: `\newunitpunct`
    // is `\addperiod\space` (biblatex.def:173), which the punctuation tracker
    // drops after a unit that already ends in a mark ([`ends_with_punctuation`]).
    Formatter::Units => join_fields(nodes, ". "),
    Formatter::Authors => do_names(nodes.to_vec()),
    Formatter::EditorsA => do_editors_a(nodes.to_vec()),
    Formatter::EditorsB => {
      let mut result = vec![NodeData::Text("(".to_string())];
      result.extend(do_names(nodes.to_vec()));
      let suffix = if nodes.len() > 1 { " Eds.)" } else { " Ed.)" };
      result.push(NodeData::Text(suffix.to_string()));
      result
    },
    Formatter::OtherNames => {
      // The names in a role other than the author, editor and translator the
      // specs print: one `do_names` list per role, in order of appearance, each
      // followed by its role; biblatex-chicago's `none` type prints no role.
      let mut groups: Vec<(String, Vec<Node>)> = Vec::new();
      for node in nodes {
        let role = node.get_attribute("role").unwrap_or_default();
        if matches!(role.as_str(), "author" | "editor" | "translator") {
          continue;
        }
        match groups.iter_mut().find(|(r, _)| *r == role) {
          Some((_, group)) => group.push(node.clone()),
          None => groups.push((role, vec![node.clone()])),
        }
      }
      let mut result = Vec::new();
      for (role, names) in groups {
        if !result.is_empty() {
          result.push(NodeData::Text("; ".to_string()));
        }
        result.extend(do_names(names));
        if role != "none" {
          result.push(NodeData::Text(format!(" ({role})")));
        }
      }
      result
    },
    Formatter::Year => {
      // NO disambiguation suffix here, deliberately — see KNOWN_PERL_ERRORS
      // #67. Perl `do_year` (L613-615) reads `@…::SUFFIX`, the ARRAY, while
      // `formatBibEntry` L417 binds `$…::SUFFIX`, the SCALAR: two different
      // Perl variables, so the array is always empty and the letter never
      // reaches the entry body. Measured, not assumed — same-host Perl 0.8.8
      // on `bib_alpha_style.tex` prints `[SBC99a]` as the label and ` (1999)`
      // as the body year. `alpha.bst` agrees, so this is the right output and
      // there is no gap to close; the audit item that flagged one was read off
      // the sigil.
      let suffix = "";
      let content: Vec<NodeData> = nodes
        .iter()
        .map(|n| {
          let text = n.get_content();
          let year = extract_four_digit_year(&text);
          NodeData::Text(year)
        })
        .collect();
      let mut result = vec![NodeData::Text(" (".to_string())];
      result.extend(content);
      result.push(NodeData::Text(format!("{})", suffix)));
      result
    },
    Formatter::Type => {
      let mut result = vec![NodeData::Text("(".to_string())];
      result.extend(nodes.iter().flat_map(field_content));
      result.push(NodeData::Text(")".to_string()));
      result
    },
    Formatter::Title => nodes.iter().flat_map(field_content).collect(),
    Formatter::ThesisType => nodes.iter().flat_map(field_content).collect(),
    Formatter::Edition => {
      let mut result: Vec<NodeData> = nodes.iter().flat_map(field_content).collect();
      result.push(NodeData::Text(" edition".to_string()));
      result
    },
    Formatter::Pages => {
      let mut result = vec![NodeData::Text("pp.\u{00A0}".to_string())]; // Non-breaking space
      result.extend(nodes.iter().flat_map(field_content));
      result
    },
    Formatter::CrossRef => {
      // Port of do_crossref
      if let Some(node) = nodes.first() {
        if let Some(bibrefs) = node.get_attribute("bibrefs") {
          return vec![NodeData::Element {
            tag:        "ltx:cite".to_string(),
            attributes: None,
            children:   vec![NodeData::Element {
              tag:        "ltx:bibref".to_string(),
              attributes: Some(HashMap::from_iter([
                ("bibrefs".to_string(), bibrefs),
                ("show".to_string(), "title, author".to_string()),
              ])),
              children:   vec![],
            }],
          }];
        }
      }
      Vec::new()
    },
    Formatter::Links => format_links(doc, nodes),
    Formatter::None => Vec::new(),
  }
}

/// Format external links.
///
/// Port of `do_links`.
fn format_links(doc: &PostDocument, nodes: &[Node]) -> Vec<NodeData> {
  let mut links: Vec<NodeData> = Vec::new();

  for node in nodes {
    let tag = doc.get_qname(node).unwrap_or_default();
    let scheme = node.get_attribute("scheme").unwrap_or_default();
    let href = node.get_attribute("href");
    // TeX prints the field as written (`\url` reads it verbatim), so a printed URL keeps its escapes.
    let printed_url = href.as_deref().map(force_absolute_url);
    let content_text = node.get_content();

    // General rule (user, 2026-07-04): bibliography links are EXTERNAL.
    // DOIs always resolve via https://doi.org/, and scheme-less hrefs are
    // an authoring mistake that would resolve relative to the article —
    // normalize here so every source path (post .bib conversion,
    // .bbl-borne XML, pre-compiled .bib.xml) gets absolute links.
    let href = href.map(|h| unescape_tex_url(&h));
    let href = match (&href, scheme.as_str()) {
      (None, "doi") if !content_text.trim().is_empty() && content_text.contains('/') => {
        Some(doi_href(&content_text))
      },
      (Some(h), "doi") if !h.contains("://") => Some(doi_href(h.trim_start_matches('/'))),
      (Some(h), _) => Some(force_absolute_url(h)),
      (None, _) => None,
    };
    // Perl `MakeBibliography.pm:do_links` L655-667 uses
    // `$doc->cloneNodes($node->childNodes)` as the child list in EVERY branch —
    // it copies the marked-up children, it does not flatten them. Taking
    // `get_content()` (a plain-text collapse) instead silently dropped any
    // nested element: an amsrefs `review={\MR{849427}}` digests to
    // `<ltx:bib-review>Review <ltx:ref class="ltx_mathreviews" href="…">
    // MathReviews</ltx:ref></ltx:bib-review>`, and the flattening rendered a
    // dead "Review MathReviews" with the MathSciNet link gone. Witness
    // arXiv 2508.17585.
    let children: Vec<NodeData> = node
      .get_child_nodes()
      .into_iter()
      .map(NodeData::XmlNode)
      .collect();
    // `ltx_bib_doi ltx_bib_external` (Perl MakeBibliography.pm:657, 660 writes the bare scheme `doi`).
    let external = match class_token("ltx_bib_", &scheme) {
      Some(scheme_class) => format!("{scheme_class} ltx_bib_external"),
      None => "ltx_bib_external".to_string(),
    };
    match tag.as_str() {
      "ltx:bib-identifier" | "ltx:bib-review" => {
        if let Some(href) = href {
          links.push(NodeData::Element {
            tag: "ltx:ref".to_string(),
            attributes: Some(HashMap::from_iter([
              ("href".to_string(), href),
              ("class".to_string(), external.clone()),
            ])),
            children,
          });
        } else {
          links.push(NodeData::Element {
            tag: "ltx:text".to_string(),
            attributes: Some(HashMap::from_iter([("class".to_string(), external)])),
            children,
          });
        }
      },
      "ltx:bib-links" => {
        links.push(NodeData::Element {
          tag: "ltx:text".to_string(),
          attributes: Some(HashMap::from_iter([(
            "class".to_string(),
            "ltx_bib_external".to_string(),
          )])),
          children,
        });
      },
      "ltx:bib-url" => {
        if let Some(href) = href {
          // A style that prints its URLs (biblatex, the natbib `*nat` styles)
          // shows the address itself where the reader's `Link` placeholder
          // stands (bibtex.rs `\bib@field@default@url`; Perl always prints
          // `Link`). OXIDIZED_DESIGN_DIVERGENCES #289.
          let children = if URLS_AS_TEXT.with(|flag| flag.get()) && content_text.trim() == "Link" {
            vec![NodeData::Text(printed_url.unwrap_or_else(|| href.clone()))]
          } else {
            children
          };
          links.push(NodeData::Element {
            tag: "ltx:ref".to_string(),
            attributes: Some(HashMap::from_iter([
              ("href".to_string(), href),
              ("class".to_string(), "ltx_bib_external".to_string()),
            ])),
            children,
          });
        }
      },
      _ => {},
    }
  }

  // Join with ",\n"
  if links.len() > 1 {
    let mut result = Vec::new();
    for (i, link) in links.into_iter().enumerate() {
      if i > 0 {
        result.push(NodeData::Text(",\n".to_string()));
      }
      result.push(link);
    }
    result
  } else {
    links
  }
}

// ======================================================================
// Utility functions

/// Sort bibliography sort-keys the way Perl's `Post::unisort` does.
///
/// Perl (`Post.pm` L1399-1403) hands the keys to a `Unicode::Collate::Locale`
/// built with `variable => 'non-ignorable'` and `upper_before_lower => 1` — a
/// full UCA collation, so `Šmith` lands next to `Smith` rather than after every
/// ASCII letter, which is what a plain codepoint `sort()` produces.
///
/// **Documented approximation** (OXIDIZED_DESIGN #84): we reproduce UCA's
/// PRIMARY level for Latin script only — NFD-decompose, drop the combining
/// marks, case-fold — and break ties on the raw string. That is exact for
/// accented Latin (the input this actually sees: author surnames and titles).
/// Perl's `upper_before_lower` needs no counterpart because it is MOOT: the
/// sort keys are `to_lowercase()`d when built, so no comparison here can see a
/// case difference. It diverges from Perl for script-crossing orders,
/// non-decomposable letters (`Ø`, `Æ`, `Ł`) and locale tailorings — none of
/// which a DUCET table could be added for without a new dependency carrying
/// embedded collation data. `Post.pm` L123-128 shows Perl itself falling back
/// to a codepoint `DumbCollator` when `Unicode::Collate` is unavailable, so a
/// documented approximation stays inside the range of behaviours Perl ships.
///
/// The sort is otherwise total and deterministic: equal primary keys fall back
/// to the raw key, and the raw keys are the (unique) hash keys of the entry
/// map.
fn unisort(keys: &mut [String]) {
  keys.sort_by_cached_key(|k| (collation_primary_key(k), k.clone()));
}

/// Whether a bibliography style prints an entry's `url` field. biblatex's
/// standard styles do (`url=true`, the biblatex binding records `biblatex` —
/// or `biblatex-giveninits`, [`style_given_name_form`] — as the style), and so
/// do natbib's `plainnat`/`abbrvnat`/`unsrtnat` ("URL …", plainnat.bst
/// `format.url`), and abnTeX2's ("Disponível em: …", abntex2-num.bst
/// `format.url` :993-1001); the classic `plain`/`alpha`/`unsrt` know no `url`
/// field. Other url-printing `.bst`s (IEEEtran, achemso, …) keep the "Link"
/// placeholder until they are listed here.
fn style_prints_urls(bibstyle: &str) -> bool {
  bibstyle.starts_with("biblatex")
    || matches!(
      bibstyle,
      "plainnat" | "abbrvnat" | "unsrtnat" | "abntex2-num" | "abntex2-alf"
    )
}

/// First-citation order of bib keys (lowercased) → 0-based rank, read from the
/// document's inline `<ltx:bibref>`s in reading order.
///
/// This is bibtex's `\citation`-record order for `\cite`: an UNSORTED `.bst`
/// (`unsrt`/`unsrtnat`/`ieeetr`/`IEEEtran`) numbers the References by it. bibrefs
/// INSIDE the bibliography (a `\bibitem` crossref, the "Cited by" back-links)
/// are excluded via `not(ancestor::ltx:bibliography)` so only real in-text
/// citations count. Verified key-for-key against pdflatex+bibtex on witness
/// arXiv 2510.05438.
///
/// `\nocite` emits its bibref too, but BOTH engines defer it to end-of-document
/// (`\nocite`→`@at@end@document`), so a mid-document `\nocite` ranks after the
/// cited entries rather than at bibtex's `\nocite` position — a documented
/// shared-Perl residual (OXIDIZED_DESIGN #116), not exact bibtex parity.
fn citation_order(doc: &PostDocument) -> HashMap<String, usize> {
  let mut order: HashMap<String, usize> = HashMap::default();
  let mut next = 0usize;
  for node in doc.findnodes("//ltx:bibref[not(ancestor::ltx:bibliography)]") {
    let Some(refs) = node.get_attribute("bibrefs") else {
      continue;
    };
    for key in refs.split(',') {
      let k = key.trim().to_lowercase();
      if k.is_empty() {
        continue;
      }
      order.entry(k).or_insert_with(|| {
        let i = next;
        next += 1;
        i
      });
    }
  }
  order
}

/// The order to number entries in. With `cite_order = Some(..)` (a `sort='false'`
/// style) cited entries come first in first-citation order, and any entry not
/// directly cited — pulled in transitively (a crossref) or via `\nocite{*}` —
/// follows in database order, as an unsorted BibTeX style lists them (no SORT:
/// `\nocite{*}` takes the `.bib` order; figbib.bst, unsrt.bst); Perl and earlier
/// Rust put them alphabetically. Residual: BibTeX keeps citation order only for
/// the citations before the `*` and lists everything else, later `\cite`s too, in
/// database order (`\nocite{*}` at the start is pure `.bib` order); the deferred
/// `\nocite` leaves no position for the `*`, so later citations keep theirs here.
/// Otherwise plain `unisort` (Perl's always-alphabetical).
fn order_entry_keys(
  entries: &HashMap<String, BibEntryData>,
  cite_order: Option<&HashMap<String, usize>>,
) -> Vec<String> {
  match cite_order {
    Some(order) => {
      let mut cited: Vec<(usize, String)> = Vec::new();
      let mut uncited: Vec<String> = Vec::new();
      for (sort_key, entry) in entries {
        match order.get(&entry.bib_key.to_lowercase()) {
          Some(&idx) => cited.push((idx, sort_key.clone())),
          None => uncited.push(sort_key.clone()),
        }
      }
      cited.sort_by_key(|(idx, _)| *idx);
      uncited.sort_by(|a, b| {
        entries[a]
          .db_index
          .cmp(&entries[b].db_index)
          .then_with(|| a.cmp(b))
      });
      cited.into_iter().map(|(_, k)| k).chain(uncited).collect()
    },
    None => {
      let mut keys: Vec<String> = entries.keys().cloned().collect();
      unisort(&mut keys);
      keys
    },
  }
}

/// The entries of a backend's listing, in its order: the `ltx:bibentry`s a
/// biblatex bibliography holds when it says `sort='false'` — a biber `.bbl`
/// read by biblatex_sty.rs (`bbl_flush`), whose list biber already selected
/// and sorted by the style's scheme. `None` for any other bibliography: an
/// external `.bib` under an unsorted style takes its order from the
/// citations, and amsrefs' inline entries are all printed
/// (OXIDIZED_DESIGN_DIVERGENCES #57) in their [`inline_listing`] order.
fn given_listing(doc: &PostDocument, bib: &Node) -> Option<Vec<String>> {
  if bib.with_attribute(c"sort", |v| v == "false") != Some(true)
    || !bib
      .get_attribute("bibstyle")
      .is_some_and(|style| style.starts_with("biblatex"))
  {
    return None;
  }
  entry_keys(doc, bib)
}

/// The keys of an amsrefs bibliography's `ltx:bibentry`s (class `ltx_bibliography_inline`, amsrefs_sty.rs), in
/// document order: the `\bib`s of its `biblist` (and those its `\bibselect` took, in database order), which
/// amsrefs.sty:810 `\bib@print` typesets and numbers where they stand, whatever the `sorted` option or
/// `\bibliographystyle` (arXiv 2402.14969). `None` for any other bibliography: a `.bib`'s entries, also one converted
/// on its own or by another converter, are a database, sorted.
fn inline_listing(doc: &PostDocument, bib: &Node) -> Option<Vec<String>> {
  if !bib.get_attribute("class").is_some_and(|class| {
    class
      .split_whitespace()
      .any(|c| c == "ltx_bibliography_inline")
  }) {
    return None;
  }
  entry_keys(doc, bib)
}

/// The keys of the `ltx:bibentry`s a bibliography holds, in document order; `None` when it holds none.
fn entry_keys(doc: &PostDocument, bib: &Node) -> Option<Vec<String>> {
  let keys: Vec<String> = doc
    .findnodes_at(".//ltx:bibentry", Some(bib))
    .iter()
    .filter_map(|entry| entry.get_attribute("key"))
    .collect();
  (!keys.is_empty()).then_some(keys)
}

/// The label a backend gave the entry, as its style prints it: biber's
/// `labelalpha` and `extraalpha`, which a `.bbl`'s entries carry
/// (biblatex_sty.rs) — alphabetic.bbx:22-25 prints
/// `\printfield{labelalpha}\printfield{extraalpha}`, the latter through
/// `\mknumalph` (biblatex.def:476): "Knu84", "Knu84a". Perl has no such
/// label; its alphabetic refnum is its own (`make_alpha_label`).
///
/// In a biblatex bibliography an entry's `shorthand` is its label in every style that labels (biblatex.sty:8920
/// `\let\abx@field@labelnumber\abx@field@shorthand`; biber's default labelalpha template starts with it): such an
/// entry takes no number (arXiv 2406.00136's `[SAG]`, `[HTT]` beside [1]-[17]).
///
/// Only a biblatex bibliography's: under natbib/BibTeX a `.bib` field `labelalpha`, `extraalpha` or `shorthand` is
/// data the `.bst` never prints, and the entry keeps its number (`labelalpha={Knu84}` under natbib numbers prints
/// `[1]`, cited `[1]`; it printed `[Knu84]`, cited `[, 1]`). Guard
/// `06_cluster_bibliography::natbib_labelalpha_field_is_no_label`.
fn given_label(bibentry: &Node) -> Option<String> {
  if !is_biblatex_bibliography() {
    return None;
  }
  let field = |role: &str| {
    PostDocument::findnodes_foreign(&format!("ltx:bib-data[@role='{role}']"), bibentry)
      .first()
      .map(|node| node.get_content().trim().to_string())
      .filter(|text| !text.is_empty())
  };
  if let Some(shorthand) = field("shorthand") {
    return Some(shorthand);
  }
  let mut label = field("labelalpha")?;
  if let Some(extra) = field("extraalpha").and_then(|n| n.parse::<u32>().ok()) {
    label.push_str(&mknumalph(extra));
  }
  Some(label)
}

/// The letter of the entry's year, biber's `extradate`.
fn given_letter(entry: &BibEntryData) -> Option<String> {
  let field = "ltx:bib-data[@role='extradate']";
  let nodes = PostDocument::findnodes_foreign(field, entry.bibentry.as_ref()?);
  Some(radix_alpha(
    nodes.first()?.get_content().trim().parse().ok()?,
  ))
}

/// Biber's letters in place of ours. Where two entries without one would print one label still (we print the year of
/// `2019/2020` alone), the letters that no other of that label has tell them apart.
fn take_given_letters(
  entries: &mut HashMap<String, BibEntryData>,
  order: &[String],
  style: &CitationStyle,
) {
  let mut same: HashMap<String, Vec<&String>> = HashMap::default();
  let mut taken: HashSet<String> = HashSet::default();
  for key in order {
    let Some(entry) = entries.get_mut(key) else {
      continue;
    };
    entry.suffix = given_letter(entry);
    match &entry.suffix {
      Some(letter) => {
        taken.insert(format!("{}{letter}", entry.author_year));
      },
      None => same.entry(entry.author_year.clone()).or_default().push(key),
    }
  }
  same.retain(|_, keys| keys.len() > 1 && *style == CitationStyle::AuthorYear);
  for (label, keys) in same {
    let letters = (1..).map(radix_alpha);
    let mut free = letters.filter(|letter| !taken.contains(&format!("{label}{letter}")));
    for key in keys {
      if let Some(entry) = entries.get_mut(key) {
        entry.suffix = free.next();
      }
    }
  }
}

/// The names a citation prints, as biber cut them and the document's language joins them (biblatex_sty/strings.rs,
/// `labelname`), for the works biber listed.
fn given_names(bibentry: &Node) -> Option<Node> {
  if !is_biblatex_bibliography() {
    return None;
  }
  let field = "ltx:bib-data[@role='labelname']";
  let mut nodes = PostDocument::findnodes_foreign(field, bibentry).into_iter();
  nodes
    .next()
    .filter(|names| !names.get_content().trim().is_empty())
}

/// The number a backend gave the entry: biblatex's `labelnumber`, which a `.bbl`'s entries carry (biblatex_sty.rs
/// `\biblatex@bbl@number`) — its place in its refsection's datalist, the same in every list of that refsection
/// (biblatex numbers each refsection on its own, biblatex.sty:8891-8923), or with `defernumbers=true` the one it got
/// where it was first printed. Read from this bibliography's own copy of the entry ([`MakeBibliography::get_bib_entries`]):
/// another refsection's list numbers the key apart. MakeBibliography's own number restarts at 1 in each
/// `ltx:bibliography`, so the filtered lists of one `.bbl` (`\printbibliography[type=…]`) gave two entries one label.
/// Only a biblatex bibliography's: a `.bib` field `labelnumber` under natbib is no label. Witnesses arXiv 2406.00136,
/// 2308.00515, 2406.01695.
fn given_number(entry: &BibEntryData) -> Option<u32> {
  if !is_biblatex_bibliography() {
    return None;
  }
  let bibentry = entry.bibentry.as_ref()?;
  PostDocument::findnodes_foreign("ltx:bib-data[@role='labelnumber']", bibentry)
    .first()
    .and_then(|node| node.get_content().trim().parse().ok())
}

/// Numbers the next entry of the list: [`BibEntryData::number`], its place (its id, `bib.bib<number>`), and the
/// number it prints, [`BibEntryData::label_number`]: the one its backend gave it ([`given_number`]), else its place
/// among the entries that print a number — one with a label of its own ([`entry_given_label`], a biblatex `shorthand`
/// or alphabetic label) takes none, as biblatex gives a `shorthand` entry no `labelnumber` (biblatex.sty:8920). On a
/// `.bib` read without a `.bbl` the list of `balbes` (`shorthand={Balbes \& Dwinger}`) and four others printed
/// `[Balbes & Dwinger] [2] [3] [4] [5]`; pdflatex prints [1]-[4]. Guard
/// `06_cluster_bibliography::biblatex_bib_route_shorthand_takes_no_number`.
fn number_entry(
  entry: &mut BibEntryData,
  number: &mut u32,
  shown: &mut u32,
  style: &CitationStyle,
) {
  *number += 1;
  entry.number = *number;
  entry.label_number = given_number(entry);
  if entry_given_label(entry, style).is_none() {
    *shown += 1;
    if entry.label_number.is_none() && *shown != *number {
      entry.label_number = Some(*shown);
    }
  }
}

/// [`given_label`] of an entry of a bibliography cited in `style`: an
/// author-year bibliography labels by author and year instead.
fn entry_given_label(entry: &BibEntryData, style: &CitationStyle) -> Option<String> {
  if matches!(style, CitationStyle::AuthorYear) {
    return None;
  }
  entry.bibentry.as_ref().and_then(given_label)
}

/// biblatex's `\mknumalph` (biblatex.sty:13285-13303): 1-26 as "a"-"z",
/// 27-702 as two letters ("aa" … "zz"), beyond that the number.
fn mknumalph(n: u32) -> String {
  let letter = |i: u32| char::from(b'a' + (i - 1) as u8);
  match n {
    1..=26 => letter(n).to_string(),
    27..=702 => {
      let first = (n - 1) / 26;
      format!("{}{}", letter(first), letter(n - first * 26))
    },
    _ => n.to_string(),
  }
}

/// The primary-level collation weight of a sort-key: NFD, combining marks
/// dropped, case-folded. See [`unisort`].
fn collation_primary_key(s: &str) -> String {
  use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
  s.nfd()
    .filter(|c| !is_combining_mark(*c))
    .flat_map(char::to_lowercase)
    .collect()
}

/// Extract author names from a bibentry node.
///
/// Port of the name extraction logic in `getBibEntries`.
/// Returns (sort_names, short_names, full_names).
fn extract_names(doc: &PostDocument, bibentry: &Node) -> (String, String, String) {
  let mut name_nodes: Vec<Node> =
    PostDocument::findnodes_foreign("ltx:bib-name[@role='author']", bibentry);
  if name_nodes.is_empty() {
    name_nodes = label_editors("", |x| PostDocument::findnodes_foreign(x, bibentry));
  }

  if name_nodes.is_empty() {
    // Try bib-key
    if let Some(key_node) = PostDocument::findnodes_foreign("ltx:bib-key", bibentry)
      .into_iter()
      .next()
    {
      let text = key_node.get_content();
      return (text.clone(), text.clone(), text);
    }
    // Try bib-title
    if let Some(title_node) = PostDocument::findnodes_foreign("ltx:bib-title", bibentry)
      .into_iter()
      .next()
    {
      let text = title_node.get_content();
      return (text.clone(), text.clone(), text);
    }
    return (String::new(), String::new(), String::new());
  }

  // Sort names: "Surname Givenname" for each
  let sort_names: String = name_nodes
    .iter()
    .map(|n| get_name_text(doc, n))
    .collect::<Vec<_>>()
    .join(" ");

  // Short names: surnames only, with "et al" for >2
  let surnames: Vec<String> = name_nodes
    .iter()
    .filter_map(|n| {
      PostDocument::findnodes_foreign("ltx:surname", n)
        .into_iter()
        .next()
        .map(|s| s.get_content())
    })
    .collect();

  let short_names = if surnames.len() > 2 {
    format!("{} et al", surnames[0])
  } else if surnames.len() == 2 {
    format!("{} and {}", surnames[0], surnames[1])
  } else if !surnames.is_empty() {
    surnames[0].clone()
  } else {
    String::new()
  };

  let full_names = surnames.join(", ");
  (sort_names, short_names, full_names)
}

/// Perl MakeBibliography `do_name` (L555-566): the given name, in the
/// style's [`GivenNameForm`], followed by the surname — givenname "Aaron D." +
/// surname "Ames" gives "A. D. Ames" (initials) or "Aaron D. Ames" (full). For
/// initials, each whitespace-split given-name word already ending in "." is
/// kept verbatim (+ space); otherwise its first char + ". " is used. The one
/// name renderer: the `ltx:bib-name` formatters ([`do_name_node`]) come here.
/// (We flatten the surname to text, consistent with the rest of this file's
/// name handling; Perl clones the surname's child nodes to preserve any markup,
/// which bibliography surnames essentially never carry.)
fn do_name(given: Option<&str>, surname: &str) -> String {
  let mut out = String::new();
  if let Some(given) = given {
    match GIVEN_NAME_FORM.with(std::cell::Cell::get) {
      GivenNameForm::Full => {
        for word in given.split_whitespace() {
          out.push_str(word);
          out.push(' ');
        }
      },
      GivenNameForm::Initials => {
        for word in given.split_whitespace() {
          if word.ends_with('.') {
            out.push_str(word);
            out.push(' ');
          } else if let Some(c) = word.chars().next() {
            out.push(c);
            out.push_str(". ");
          }
        }
      },
    }
  }
  out.push_str(surname);
  out
}

/// [`do_name`] for one `ltx:bib-name` node.
fn do_name_node(namenode: &Node) -> String {
  let first_text = |xpath: &str| {
    PostDocument::findnodes_foreign(xpath, namenode)
      .into_iter()
      .next()
      .map(|n| n.get_content())
  };
  let given = first_text("ltx:givenname");
  let surname = first_text("ltx:surname").unwrap_or_default();
  // amsrefs `inverted={yes}` prints surname, blank, given (amsrefs.sty:2450-2453 `nameBE`).
  let is_inverted = namenode
    .get_attribute("class")
    .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_bib_inverted"));
  if is_inverted {
    return format!("{surname} {}", do_name(given.as_deref(), "").trim_end());
  }
  do_name(given.as_deref(), &surname)
}

/// The given-name form of the style an `ltx:bibliography` records in its
/// `bibstyle` attribute. The biblatex binding records `biblatex`, or
/// `biblatex-giveninits` when the `giveninits`/`firstinits` option is on
/// (biblatex_sty.rs `\biblatex@printbibliography`; biblatex's default is
/// full names). Any other name is a `.bst`, found beside the document or through
/// kpsewhich as a `.bib` is ([`bst_given_name_form`]).
fn style_given_name_form(bibstyle: &str, search_paths: &[String]) -> GivenNameForm {
  match bibstyle {
    "biblatex" => GivenNameForm::Full,
    "biblatex-giveninits" => GivenNameForm::Initials,
    _ => {
      let bst = if bibstyle.ends_with(".bst") {
        bibstyle.to_string()
      } else {
        format!("{bibstyle}.bst")
      };
      find_file(&bst, search_paths)
        .or_else(|| latexml_core::util::pathname::kpsewhich(&[bst.as_str()]))
        .and_then(|path| std::fs::read(path).ok())
        .map_or(GivenNameForm::Initials, |bytes| {
          bst_given_name_form(&String::from_utf8_lossy(&bytes))
        })
    },
  }
}

/// The given-name form a `.bst` asks for, read off the name template of its
/// author list: plain.bst:191 `"{ff~}{vv~}{ll}{, jj}" format.name$` spells the
/// given names out (`ff`), abbrv.bst:191 `"{f.~}{vv~}{ll}{, jj}"` abbreviates
/// them (`f`, as do `{f~}`, `{f}` and apalike.bst:215 `{, f.}`): "Within
/// each piece a double letter tells BibTeX to use whole tokens, and a single
/// letter, to abbreviate them (these letters must be at brace-level 1)"
/// (btxhak.tex:580-581).
///
/// The walk takes the `format.name$` calls in file order, skipping literal
/// templates without a given-name part (a label's `"{vv~}{ll}"`) and calls
/// whose result is compared with `"others"`, and stops at the first that has
/// one. A template held in a variable (IEEEtran.bst:1213
/// `name.format.string`, apsrev4-2.bst:1469) is unreadable, and so is a style
/// with no template at all: both give Perl's initials. Stopping there, rather
/// than reading on, keeps the later sort templates (plain.bst's
/// `sort.format.names` `"{vv{ } }{ll{ }}{  ff{ }}{  jj{ }}"`, which every
/// base style carries) from deciding.
///
/// One family decides before the walk: the abnTeX `.bst`s read `{, ff}` and
/// abbreviate in their own code, so their `#0`/`#1 'abnt.full.initials :=`
/// default (abntex2-num.bst:2045) is the form (unbtex-example "L. C. Araujo").
fn bst_given_name_form(bst: &str) -> GivenNameForm {
  let code: String = bst
    .lines()
    .map(strip_bst_comment)
    .collect::<Vec<_>>()
    .join("\n");
  // The abnTeX family (abntex2-*.bst, unbtex-*.bst, fcavtex.bst, …) reads the whole given names
  // (`{, ff}`, abntex2-num.bst:448) and abbreviates them in its own code, as its
  // `abnt.full.initials` variable says: `#0 'abnt.full.initials :=` (the default, :2045) gives
  // "FARIA, J. E.", `#1` the names as written.
  // (The option's own assignment, `abnt-full-initials "yes" = 'abnt.full.initials :=` at :1476,
  // is not the default: only a literal `#0`/`#1` is.)
  for (at, _) in code.match_indices("'abnt.full.initials :=") {
    match code[..at].trim_end().rsplit(char::is_whitespace).next() {
      Some("#0") => return GivenNameForm::Initials,
      Some("#1") => return GivenNameForm::Full,
      _ => {},
    }
  }
  let mut rest = code.as_str();
  while let Some(at) = rest.find("format.name$") {
    let before = rest[..at].trim_end();
    rest = &rest[at + "format.name$".len()..];
    // A name compared with "others" is the "et al." test, not the printed
    // form (achemso.bst:514 `"{ff }{vv }{ll}{ jj}" format.name$ "others" =`,
    // which prints `{,~f.}` at :874; biochem.bst:514 likewise).
    if rest.trim_start().starts_with("\"others\"") {
      continue;
    }
    // The template is the string literal right before the call.
    let Some(open) = before.strip_suffix('"').and_then(|body| body.rfind('"')) else {
      return GivenNameForm::Initials;
    };
    let template = &before[open + 1..before.len() - 1];
    if let Some(form) = template_given_name_form(template) {
      return form;
    }
  }
  GivenNameForm::Initials
}

/// A `.bst` line without its `%` comment (a `%` inside a string literal is
/// data).
fn strip_bst_comment(line: &str) -> &str {
  let mut in_string = false;
  for (i, c) in line.char_indices() {
    match c {
      '"' => in_string = !in_string,
      '%' if !in_string => return &line[..i],
      _ => {},
    }
  }
  line
}

/// The given-name part of one `format.name$` template: the brace-level-1
/// piece whose name-part letters start with `f`. `None` when the template
/// prints no given names.
fn template_given_name_form(template: &str) -> Option<GivenNameForm> {
  let mut depth = 0usize;
  let mut letters = String::new();
  // This piece's letters are read (any later letter in it is verbatim text).
  let mut read = false;
  for c in template.chars() {
    if depth == 1 && !read {
      if c.is_ascii_alphabetic() {
        letters.push(c);
        continue;
      }
      if !letters.is_empty() {
        read = true;
        if letters.starts_with('f') {
          return Some(if letters == "ff" {
            GivenNameForm::Full
          } else {
            GivenNameForm::Initials
          });
        }
      }
    }
    match c {
      '{' => {
        depth += 1;
        if depth == 1 {
          letters.clear();
          read = false;
        }
      },
      '}' => depth = depth.saturating_sub(1),
      _ => {},
    }
  }
  None
}

/// The SHORT author form used for the author-year citation label: surnames
/// only, `>2` collapsing to "First et al.".
///
/// Port of Perl's `do_names_short` (MakeBibliography.pm L586-593) — which is
/// **defined there and never called**; Perl's author-year refnum uses the full
/// `do_names` instead, producing labels thousands of characters long on
/// collaboration papers. See OXIDIZED_DESIGN #71 for why we call it, and
/// `cluster_bib_long_author_list_refnum` for the guard.
///
/// Beyond Perl's version: a trailing BibTeX `others` is dropped and forces the
/// "et al." form, so `Smith and others` reads "Smith et al." rather than
/// "Smith and others". Perl's unused helper has no `others` handling at all;
/// `do_names` (its called sibling) does, so this keeps the two consistent.
fn do_names_short(mut names: Vec<Node>) -> Vec<NodeData> {
  let surname_text = |n: &Node| -> String {
    PostDocument::findnodes_foreign("ltx:surname", n)
      .into_iter()
      .next()
      .map(|s| s.get_content())
      .unwrap_or_else(|| n.get_content())
      .trim()
      .to_string()
  };
  let mut etal = names
    .last()
    .map(|n| n.get_content().trim() == "others")
    .unwrap_or(false);
  if etal {
    names.pop();
  }
  if names.len() > 2 {
    etal = true;
  }
  let etal_span = || NodeData::Element {
    tag:        "ltx:text".to_string(),
    attributes: Some(HashMap::from_iter([(
      "class".to_string(),
      "ltx_bib_etal".to_string(),
    )])),
    children:   vec![NodeData::Text("et al.".to_string())],
  };
  match (names.len(), etal) {
    (0, _) => Vec::new(),
    (_, true) => vec![
      NodeData::Text(surname_text(&names[0])),
      NodeData::Text(" ".to_string()),
      etal_span(),
    ],
    (1, false) => vec![NodeData::Text(surname_text(&names[0]))],
    (_, false) => vec![
      NodeData::Text(surname_text(&names[0])),
      NodeData::Text(" and ".to_string()),
      NodeData::Text(surname_text(&names[1])),
    ],
  }
}

/// Perl MakeBibliography `do_names` (L568-584) / `do_authors` (L595-597): the
/// full author list for the author-year refnum. Each name is rendered via
/// `do_name` (initials + surname) and joined with ", " (>2 names) or " " (≤2),
/// with "and " before the last; a trailing BibTeX "others" (from "and others")
/// collapses to a trailing "et al." span instead.
fn do_names(mut names: Vec<Node>) -> Vec<NodeData> {
  let sep = if names.len() > 2 { ", " } else { " " };
  let mut etal = false;
  if names
    .last()
    .map(|n| n.get_content().trim() == "others")
    .unwrap_or(false)
  {
    names.pop();
    etal = true;
  }
  let last = names.len().saturating_sub(1);
  let mut out: Vec<NodeData> = Vec::new();
  for (i, name) in names.iter().enumerate() {
    if !out.is_empty() {
      out.push(NodeData::Text(sep.to_string()));
      if !etal && i == last {
        out.push(NodeData::Text("and ".to_string()));
      }
    }
    out.push(NodeData::Text(do_name_node(name)));
  }
  if etal {
    out.push(NodeData::Text(sep.to_string()));
    out.push(NodeData::Element {
      tag:        "ltx:text".to_string(),
      attributes: Some(HashMap::from_iter([(
        "class".to_string(),
        "ltx_bib_etal".to_string(),
      )])),
      children:   vec![NodeData::Text("et al.".to_string())],
    });
  }
  out
}

/// Perl MakeBibliography `do_editorsA` (L599-604): `do_names` plus a trailing
/// " (Eds.)" (more than one editor) or " (Ed.)" (a single editor).
fn do_editors_a(names: Vec<Node>) -> Vec<NodeData> {
  let n = names.len();
  let mut out = do_names(names);
  if n > 1 {
    out.push(NodeData::Text(" (Eds.)".to_string()));
  } else if n == 1 {
    out.push(NodeData::Text(" (Ed.)".to_string()));
  }
  out
}

/// Get sort-friendly name text from a bib-name node.
///
/// Port of `getNameText`.
fn get_name_text(_doc: &PostDocument, namenode: &Node) -> String {
  let surname = PostDocument::findnodes_foreign("ltx:surname", namenode)
    .into_iter()
    .next()
    .map(|n| n.get_content());
  let givenname = PostDocument::findnodes_foreign("ltx:givenname", namenode)
    .into_iter()
    .next()
    .map(|n| n.get_content());
  match (surname, givenname) {
    (Some(s), Some(g)) => format!("{} {}", s, g),
    (Some(s), None) => s,
    (None, Some(g)) => g,
    (None, None) => String::new(),
  }
}

/// Extract a 4-digit year from a date string.
fn extract_four_digit_year(text: &str) -> String {
  if let Some(start) = text.find(|c: char| c.is_ascii_digit()) {
    let digits: String = text[start..]
      .chars()
      .take_while(|c| c.is_ascii_digit())
      .collect();
    if digits.len() >= 4 {
      return digits[..4].to_string();
    }
  }
  text.to_string()
}

/// The year part of an alpha label: alpha.bst:1047 `year field.or.null purify$ #-1 #2 substring$`, the last two
/// characters of the purified year, as BibTeX labels it (`{99}` → `99`, `{in press}` → `ss`, `{1--250, 2023}`
/// → `23`, 2308.14725). Perl's `substr($yrtext, 2, 2)` (MakeBibliography.pm:501) drops a short year (KNOWN_PERL_ERRORS
/// #1288). `year` is the date's four-digit year where it has one, as Perl's year tag (:462): a date the `year` field's
/// `month` extended (`1999-05`), an amsrefs `date={2010nov}` or `{200401}` (2308.14725), and a lettered `{2023a}`.
fn alpha_label_year(year: &str) -> String {
  let purified: Vec<char> = purify(year).chars().collect();
  purified[purified.len().saturating_sub(2)..]
    .iter()
    .collect()
}

/// BibTeX's `purify$` (bibtex.web §431) on digested text: a letter or digit is kept, white space and the
/// `sep_char`s `-` `~` become a space (as do the dashes and the tie `--`/`~` digest to), any other character goes.
fn purify(text: &str) -> String {
  text
    .chars()
    .filter_map(|c| match c {
      c if c.is_alphanumeric() => Some(c),
      c if c.is_whitespace() || matches!(c, '-' | '~' | '\u{2010}'..='\u{2015}') => Some(' '),
      _ => None,
    })
    .collect()
}

/// Convert a suffix string back to a counter value.
fn suffix_to_counter(suffix: &str) -> u32 {
  let mut n = 0u32;
  for c in suffix.chars() {
    n = n * 26 + (c as u32 - 'a' as u32 + 1);
  }
  n
}

/// The id of `entry`'s bibitem in the bibliography `bib_id`: Perl's
/// `$id =~ s/^bib//; $id = $bibid . $id` (MakeBibliography.pm L407-415), or
/// `<bib_id>.bib<number>` for a bibentry with no `xml:id` (a raw `.bib`).
fn bibitem_id(bib_id: &str, entry: &BibEntryData, bibentry: &Node) -> String {
  let orig_id = crate::document::get_xml_id(bibentry).unwrap_or_default();
  if orig_id.is_empty() {
    format!("{}.bib{}", bib_id, entry.number)
  } else {
    let stripped = orig_id.strip_prefix("bib").unwrap_or(&orig_id);
    format!("{}{}", bib_id, stripped)
  }
}

impl BibEntryData {
  /// The number its label prints: the one its backend gave it, else its place in the list.
  fn shown_number(&self) -> u32 { self.label_number.unwrap_or(self.number) }
}

/// Clone a BibEntryData (for split operation).
fn clone_entry(e: &BibEntryData) -> BibEntryData {
  BibEntryData {
    bib_key:      e.bib_key.clone(),
    cited_key:    e.cited_key.clone(),
    sort_key:     e.sort_key.clone(),
    initial:      e.initial.clone(),
    author_year:  e.author_year.clone(),
    suffix:       e.suffix.clone(),
    sort_names:   e.sort_names.clone(),
    year:         e.year.clone(),
    entry_type:   e.entry_type.clone(),
    number:       e.number,
    label_number: e.label_number,
    referrers:    e.referrers.clone(),
    bibreferrers: e.bibreferrers.clone(),
    citations:    e.citations.clone(),
    bibentry:     e.bibentry.clone(),
    style_tags:   e.style_tags.clone(),
    key_heads:    e.key_heads,
    db_index:     e.db_index,
  }
}

impl BibEntryData {
  /// Whether natbib found no author and year in the label of the entry's style (`[Knu84]`, or none): its citations are
  /// numbers then, whatever `authors` and `year` tags of ours the entry has beside it (crossref.rs `force_numeric`).
  fn has_nameless_label(&self) -> bool {
    let nameless = |tags| {
      gives_role(tags, "key")
        && !["authors", "fullauthors", "year"]
          .iter()
          .any(|role| gives_role(tags, role))
    };
    self.style_tags.as_ref().is_some_and(nameless)
  }
}

/// Whether the `ltx:tags` node `tags` has a tag of the role `role`.
fn gives_role(tags: &Node, role: &str) -> bool {
  let has = |tag: &Node| tag.get_attribute("role").as_deref() == Some(role);
  tags.get_child_elements().iter().any(has)
}

/// Whether `data` is a tag of the role `role`.
fn has_role(data: &NodeData, role: &str) -> bool {
  matches!(data, NodeData::Element { attributes: Some(attributes), .. }
    if attributes.get("role").is_some_and(|given| given == role))
}

/// The text of the tag of the role `role` among `tags`.
fn tag_text(tags: &[NodeData], role: &str) -> Option<String> {
  tags.iter().find_map(|tag| match tag {
    NodeData::XmlNode(node) if node.get_attribute("role").as_deref() == Some(role) => {
      Some(node.get_content())
    },
    _ => has_role(tag, role).then(|| node_data_text(std::slice::from_ref(tag))),
  })
}

/// The text of formatted content (a field's `apply_formatter` result), elements flattened.
fn node_data_text(nodes: &[NodeData]) -> String {
  nodes
    .iter()
    .map(|node| match node {
      NodeData::Text(text) => text.clone(),
      NodeData::Element { children, .. } => node_data_text(children),
      NodeData::XmlNode(node) => node.get_content(),
    })
    .collect()
}

/// Create a bibblock element with xml:space="preserve".
fn make_bibblock(class: &str, content: &[NodeData]) -> NodeData {
  let mut attrs = HashMap::default();
  attrs.insert("xml:space".to_string(), "preserve".to_string());
  if !class.is_empty() {
    attrs.insert("class".to_string(), class.to_string());
  }
  NodeData::Element {
    tag:        "ltx:bibblock".to_string(),
    attributes: Some(attrs),
    children:   content.to_vec(),
  }
}

/// Find a file in the given search paths.
/// Resolve a bibliography source file (`.bib`/`.bbl`/`.bib.xml`).
///
/// Delegates to the core `pathname::find`, the faithful translation of Perl's
/// `pathname_find` (`LaTeXML/Util/Pathname.pm`): a strict-case search over `.`
/// plus the search paths, falling back to a CASE-INSENSITIVE directory scan when
/// no strict match exists (Perl's `return @paths ? @paths : @nocase_paths`).
/// The bibliography path previously used a bespoke case-SENSITIVE lookup, so an
/// author on a case-insensitive filesystem citing `\bibliography{EvoFlock.bib}`
/// against an on-disk `Evoflock.bib` (arXiv:2606.25280) lost the ENTIRE
/// reference list on Linux — a parity gap, since Perl's `pathname_find` resolves
/// it. Delegating restores parity (Perl resolves it silently too; no warning,
/// matching how the engine already resolves e.g. `PASJ95.STY`).
fn find_file(name: &str, search_paths: &[String]) -> Option<String> {
  latexml_core::util::pathname::find(name, latexml_core::util::pathname::PathnameFindOptions {
    paths: Some(search_paths.to_vec()),
    ..Default::default()
  })
}

/// Percent-encode a DOI into its canonical absolute resolver URL.
/// Mirrors the engine's `\bib@field@default@doi` (bibtex.rs; Perl
/// BibTeX.pool L750-756): `[^0-9a-zA-Z./\-+]` chars are %-encoded.
fn doi_href(doi: &str) -> String {
  let mut href = String::from("https://doi.org/");
  for c in doi.trim().chars() {
    if c.is_ascii_alphanumeric() || matches!(c, '.' | '/' | '-' | '+') {
      href.push(c);
    } else {
      let mut buf = [0u8; 4];
      for &b in c.encode_utf8(&mut buf).as_bytes() {
        href.push_str(&format!("%{:02X}", b));
      }
    }
  }
  href
}

/// A bibliography href without TeX's escapes: `\_ \% \# \& \$ \~ \{ \}` read as the character (`\~{}` as `~`), since
/// a backslash is never valid in a URL (issue 808; a `url` field is Verbatim, BibTeX.pool.ltxml:740). Any other
/// backslash is left alone. OXIDIZED_DESIGN_DIVERGENCES #1039.
fn unescape_tex_url(href: &str) -> String {
  let mut out = String::with_capacity(href.len());
  let mut rest = href;
  while let Some(at) = rest.find('\\') {
    out.push_str(&rest[..at]);
    rest = &rest[at + 1..];
    match rest.chars().next() {
      Some(c @ ('_' | '%' | '#' | '&' | '$' | '~' | '{' | '}')) => {
        out.push(c);
        rest = &rest[1..];
        if c == '~' {
          rest = rest.strip_prefix("{}").unwrap_or(rest);
        }
      },
      _ => out.push('\\'),
    }
  }
  out.push_str(rest);
  out
}

/// Bibliography links are external: a scheme-less href would resolve
/// relative to the article. Prepend https:// when no scheme is present.
fn force_absolute_url(url: &str) -> String {
  let u = url.trim();
  if u.is_empty() || u.contains("://") || u.starts_with("mailto:") {
    u.to_string()
  } else {
    format!("https://{}", u)
  }
}

/// The names a biblatex/bibtex resource is looked up under, in order — the
/// exact name first, so it always wins: (1) as given; (2) with `.bib` when it
/// carries no extension (biber tries the name, then `name.bib`; a legacy
/// `\begin{refsection}[refs]` names its resources that way,
/// biblatex-apa6-test.tex:444); (3)/(4) the same two by basename when the
/// name has a directory — `\addglobalbib{../bibtex/bib/biblatex-apa-test-
/// references.bib}` (biblatex-apa-test.tex:69) mirrors the TeX Live SOURCE
/// tree while the `.bib` ships beside the `.tex`, and no search path can
/// climb out of the document directory. Perl's `pathname_find` fails the
/// same way (SHARED at the file layer); beyond Perl. The whole 283-entry
/// apa bibliography hinged on it (16 % recall).
fn bib_lookup_candidates(bib_file: &str) -> Vec<String> {
  let mut out = vec![bib_file.to_string()];
  let base = latexml_core::util::pathname::file_name(bib_file);
  let extensionless = !base.contains('.');
  if extensionless {
    out.push(format!("{bib_file}.bib"));
  }
  if !base.is_empty() && base != bib_file && bib_file.contains('/') {
    out.push(base.clone());
    if extensionless {
      out.push(format!("{base}.bib"));
    }
  }
  out
}

#[cfg(test)]
mod tests {
  use super::*;

  /// TeX's escapes leave a bibliography href; any other backslash, and a URL without one, stays (issue 808).
  #[test]
  fn unescape_tex_url_drops_only_tex_escapes() {
    for (raw, href) in [
      (
        r"https://x.org/a\_b\%20c\#f\&q=1\$\{\}",
        "https://x.org/a_b%20c#f&q=1${}",
      ),
      (r"https://x.org/\~{}u/\~v", "https://x.org/~u/~v"),
      (r"https://x.org/a_b%20c", "https://x.org/a_b%20c"),
      (r"C:\dir\file\", r"C:\dir\file\"),
    ] {
      assert_eq!(unescape_tex_url(raw), href, "{raw}");
    }
  }

  /// `join_fields` judges the joint by the text a field prints: after a field
  /// ending in a formula (whose own content ends in ".") or in a reference
  /// CrossRef fills later, the full separator; after "Ends." only the space.
  #[test]
  fn join_fields_reads_the_printed_text() {
    let xml = r#"<r xmlns="http://dlmf.nist.gov/LaTeXML"><bib-note>Bounds on <Math><XMath><XMTok>n!.</XMTok></XMath></Math></bib-note><bib-note>See <bibref bibrefs="k"/></bib-note><bib-note>Ends.</bib-note><bib-note>Last</bib-note></r>"#;
    let doc = libxml::parser::Parser::default()
      .parse_string(xml)
      .expect("parse");
    let nodes = doc.get_root_element().expect("root").get_child_elements();
    let printed: String = join_fields(&nodes, ". ")
      .iter()
      .map(|item| match item {
        NodeData::Text(text) => text.clone(),
        NodeData::XmlNode(node) if node.get_type() == Some(libxml::tree::NodeType::ElementNode) => {
          format!("[{}]", node.get_name())
        },
        NodeData::XmlNode(node) => node.get_content(),
        NodeData::Element { tag, .. } => format!("[{tag}]"),
      })
      .collect();
    assert_eq!(printed, "Bounds on [Math]. See [bibref]. Ends. Last");
  }

  #[test]
  fn test_extract_four_digit_year() {
    assert_eq!(extract_four_digit_year("2024"), "2024");
    assert_eq!(
      extract_four_digit_year("Published in 2024, January"),
      "2024"
    );
    assert_eq!(extract_four_digit_year("99"), "99");
    assert_eq!(extract_four_digit_year(""), "");
  }

  #[test]
  fn test_find_file_case_insensitive_bib() {
    // An author on a case-insensitive filesystem cites `\bibliography{EvoFlock.bib}`
    // but the file on disk is `Evoflock.bib` (arXiv:2606.25280). `find_file`
    // delegates to the core pathname resolver, which mirrors Perl's
    // case-insensitive fallback, so the reference list is recovered on
    // case-sensitive Linux too — a parity fix (Perl's pathname_find resolves it).
    let dir = std::env::temp_dir().join("lxo_bib_case_test");
    let _ = std::fs::create_dir_all(&dir);
    let on_disk = dir.join("Evoflock.bib");
    std::fs::write(&on_disk, "@article{k, title={T}}\n").unwrap();
    let dirs = vec![dir.to_str().unwrap().to_string()];
    // Exact-case still resolves.
    assert!(find_file("Evoflock.bib", &dirs).is_some());
    // Case-mismatched request resolves via the pathname fallback.
    let hit = find_file("EvoFlock.bib", &dirs);
    assert!(
      hit.is_some(),
      "case-mismatched bib filename should resolve via the pathname fallback"
    );
    assert!(hit.unwrap().to_lowercase().ends_with("evoflock.bib"));
    // A genuinely-absent file still returns None (no phantom match).
    assert!(find_file("NoSuchBib.bib", &dirs).is_none());
    let _ = std::fs::remove_dir_all(&dir);
  }

  #[test]
  fn test_suffix_to_counter() {
    assert_eq!(suffix_to_counter("a"), 1);
    assert_eq!(suffix_to_counter("b"), 2);
    assert_eq!(suffix_to_counter("z"), 26);
    assert_eq!(suffix_to_counter("aa"), 27);
  }

  #[test]
  fn test_period_rule() {
    use PeriodRule::{AddPeriod, Tracker};
    assert_eq!(PeriodRule::of_style(None), AddPeriod);
    assert_eq!(PeriodRule::of_style(Some("plainnat")), AddPeriod);
    assert_eq!(PeriodRule::of_style(Some("biblatex-giveninits")), Tracker);
    // add.period$: `.`, `?`, `!` only; a closer or quote is not skipped.
    for text in ["What is X?", "Stop!", "Pub, Inc.", "Inc. "] {
      assert!(AddPeriod.absorbs_period(text), "{text}");
    }
    for text in ["Title", "Ends with colon:", "Second (2nd ed.)", "“Quoted.”"] {
      assert!(!AddPeriod.absorbs_period(text), "{text}");
    }
    // biblatex's tracker: every mark, seen through closers and quotes.
    for text in [
      "What is X?",
      "Ends with colon:",
      "Second (2nd ed.)",
      "“Quoted.”",
    ] {
      assert!(Tracker.absorbs_period(text), "{text}");
    }
    assert!(!Tracker.absorbs_period("Title"));
    // A formula ends in no mark; neither does a reference filled in later.
    let items = vec![
      NodeData::Text("Bounds on ".to_string()),
      NodeData::Element {
        tag:        "ltx:Math".to_string(),
        attributes: None,
        children:   vec![NodeData::Text("n!".to_string())],
      },
    ];
    assert_eq!(trailing_text(&items).as_deref(), Some(""));
    let items = vec![NodeData::Text("What?".to_string()), NodeData::Element {
      tag:        "ltx:bibref".to_string(),
      attributes: None,
      children:   vec![],
    }];
    assert_eq!(trailing_text(&items).as_deref(), Some(""));
  }

  #[test]
  fn test_do_name() {
    assert_eq!(do_name(Some("John"), "Smith"), "J. Smith");
    assert_eq!(do_name(Some("J."), "Smith"), "J. Smith");
    assert_eq!(do_name(Some("John Robert"), "Smith"), "J. R. Smith");
    assert_eq!(do_name(None, "Smith"), "Smith");
  }

  #[test]
  fn test_do_name_full_given_names() {
    GIVEN_NAME_FORM.with(|form| form.set(GivenNameForm::Full));
    assert_eq!(do_name(Some("John Robert"), "Smith"), "John Robert Smith");
    assert_eq!(do_name(Some("J."), "Smith"), "J. Smith");
    assert_eq!(do_name(None, "Smith"), "Smith");
    GIVEN_NAME_FORM.with(|form| form.set(GivenNameForm::Initials));
    assert_eq!(do_name(Some("John Robert"), "Smith"), "J. R. Smith");
  }

  #[test]
  fn test_bst_given_name_form() {
    use GivenNameForm::{Full, Initials};
    let call = |template: &str| format!("{{ s nameptr \"{template}\" format.name$ 't := }}");
    // plain.bst:191, abbrv.bst:191, bookshelf.bst:29, asmeconf.bst:689,
    // apalike.bst:215, splncs04.bst:471.
    assert_eq!(bst_given_name_form(&call("{ff~}{vv~}{ll}{, jj}")), Full);
    assert_eq!(bst_given_name_form(&call("{f.~}{vv~}{ll}{, jj}")), Initials);
    assert_eq!(
      bst_given_name_form(&call("{ff{ } }{vv{ } }{ll{ }}{, jj}")),
      Full
    );
    assert_eq!(bst_given_name_form(&call("{vv~}{ll}{, ff}{, jj}")), Full);
    assert_eq!(
      bst_given_name_form(&call("{vv~}{ll}{, jj}{, f.}")),
      Initials
    );
    assert_eq!(
      bst_given_name_form(&call("{vv~}{ll}{, jj}{, f{.}.}")),
      Initials
    );
    assert_eq!(bst_given_name_form(&call("{f}{ll}")), Initials);
    // The abnTeX family: its literal `abnt.full.initials` default decides over the name template
    // (abntex2-num.bst:448, :2045); the option's own assignment (:1476) does not. Each row's
    // template reads the other way, so only the default can give the expected form.
    let abnt = |template: &str, default: &str| {
      format!(
        "{}\n{{ abnt-full-initials \"yes\" = 'abnt.full.initials := }}\n{{ {default} 'abnt.full.initials := }}",
        call(template)
      )
    };
    assert_eq!(
      bst_given_name_form(&abnt("{vv }{ll}{, jj}{, ff}", "#0")),
      Initials
    );
    assert_eq!(
      bst_given_name_form(&abnt("{vv }{ll}{, jj}{, f.}", "#1")),
      Full
    );
    let option_only = format!(
      "{}\n{{ abnt-full-initials \"yes\" = 'abnt.full.initials := }}",
      call("{f.~}{ll}")
    );
    assert_eq!(bst_given_name_form(&option_only), Initials);
    // A label template without given names is skipped; the author list's decides.
    let label_first = format!("{}\n{}", call("{vv~}{ll}"), call("{ff~}{ll}"));
    assert_eq!(bst_given_name_form(&label_first), Full);
    // A comment is not a template.
    let commented = format!("% \"{{ff~}}{{ll}}\" format.name$\n{}", call("{f.~}{ll}"));
    assert_eq!(bst_given_name_form(&commented), Initials);
    // A template held in a variable (IEEEtran.bst:1213) is unreadable: Perl's
    // initials, and the later sort template (`{  ff{ }}`) does not decide.
    let variable = format!(
      "{{ s nameptr name.format.string format.name$ }}\n{}",
      call("{vv{ } }{ll{ }}{  ff{ }}{  jj{ }}")
    );
    assert_eq!(bst_given_name_form(&variable), Initials);
    assert_eq!(bst_given_name_form("ENTRY { author } {} {}"), Initials);
    // The "et al." test is not the printed form (achemso.bst:514, :874).
    let others_test = format!(
      "{{ names.str #2 \"{{ff }}{{vv }}{{ll}}{{ jj}}\" format.name$\n  \"others\" = }}\n{}",
      call("{vv~}{ll}{,~f.}{,~jj}")
    );
    assert_eq!(bst_given_name_form(&others_test), Initials);
  }

  #[test]
  fn test_fmt_spec_coverage() {
    // Ensure all format types produce non-empty specs
    for fmt in &[
      "article",
      "book",
      "incollection",
      "report",
      "thesis",
      "website",
    ] {
      let specs = get_fmt_spec(fmt);
      assert!(
        !specs.is_empty(),
        "FMT_SPEC for '{}' should not be empty",
        fmt
      );
    }
  }
}
