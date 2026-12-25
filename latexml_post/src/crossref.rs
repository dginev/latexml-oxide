//! Cross-reference resolution processor.
//!
//! Port of `LaTeXML::Post::CrossRef` (946 lines of Perl).
//! Resolves cross-references (`ltx:ref`, `ltx:bibref`, etc.) by looking up
//! referenced IDs in the ObjectDB and filling in the reference text,
//! titles, and navigation links.

use std::{
  cell::{OnceCell, RefCell},
  collections::VecDeque,
  rc::Rc,
  sync::LazyLock,
};

use latexml_core::common::xml::name_is;
use libxml::tree::{Node, NodeType};
use regex::Regex;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::{
  document::{NodeData, PostDocument, get_xml_id},
  object_db::{Entry, ObjectDB, SITE_DOCUMENT, Value},
  processor::{ProcessResult, Processor},
  scan::{title_node_text, title_text_content},
};

mod external_refs;
pub(crate) use external_refs::is_external_ref;
pub use external_refs::settle_copies;
use external_refs::states_number_of;

/// Perl CrossRef.pm `$normaltoctypes` (L202-206): the sectional element types
/// used by `gentoc_context`'s UPWARD ancestor/sibling enclosure. This is NOT
/// the normal `gen_toc` path — that filters purely by the TOC's
/// `select`/`inlist` (issue #291). Deliberately excludes
/// `ltx:abstract`/`ltx:acknowledgements` (matching Perl exactly) so frontmatter
/// does not clutter the navigation breadcrumb's sibling rows.
const NORMAL_TOC_TYPES: &[&str] = &[
  "ltx:document",
  "ltx:part",
  "ltx:chapter",
  "ltx:section",
  "ltx:subsection",
  "ltx:subsubsection",
  "ltx:paragraph",
  "ltx:subparagraph",
  "ltx:index",
  "ltx:bibliography",
  "ltx:glossary",
  "ltx:appendix",
];

/// Memoized result of `get_child_page_ids` for one ObjectDB entry: the
/// distinct descendant page ids, plus a position index so
/// `find_previous_page_id`/`find_next_page_id` can locate a sibling in O(1)
/// instead of the Perl pop/shift scan.
struct ChildPages {
  ids:      Vec<String>,
  index_of: HashMap<String, usize>,
  /// The `(relation, pageid)` head links these pages contribute, filled on first use by
  /// [`CrossRef::related_pages`].
  related:  OnceCell<Vec<(&'static str, String)>>,
}

/// The page types whose sibling/child relation `fill_in_relations` keeps: the footer navigation of
/// `LaTeXML-webpage-xhtml.xsl` reads `rel='bibliography'`/`'index'`/`'glossary'`. The sectional
/// relations (`chapter`, `section`, …) and `sidebar` are read by nothing but the head-link copy
/// (OXIDIZED_DESIGN_DIVERGENCES #1134).
const KEPT_RELATIONS: &[&str] = &["bibliography", "index", "glossary"];

/// Fallback fields when a requested ref show key is not found.
fn ref_fallbacks(key: &str) -> &'static [&'static str] {
  match key {
    "typerefnum" => &["refnum"],
    // cleveref's label format (cleveref_sty.rs `\lx@creflabel@@`), for a target numbered without its tag.
    "creflabel" => &["refnum"],
    "toctitle" => &["title", "toccaption"],
    "title" => &["toccaption"],
    "rawtoctitle" => &["toctitle", "title", "toccaption"],
    "rawtitle" => &["title", "toccaption"],
    _ => &[],
  }
}

/// A stored tag's text in a tooltip: a tag with markup (Scan stores its copy) as [`value_text`] reads it, its math in
/// reading order; a tag of text alone as it is.
fn tag_text(doc: &PostDocument, val: &Value) -> String {
  match val {
    Value::Xml(_) => value_text(doc, val),
    other => other.to_string(),
  }
}

/// Derive the STRING form of a stored value (page `<title>`, `title=` tooltip).
/// Perl `CrossRef::getTextContent` (`CrossRef.pm` L853-859). A `Value::Xml` title
/// is flattened tag-aware and math-aware, the stored node itself first, as Perl's
/// `getTextContent_rec($doc, $title)`: a stored `ltx:tag` (a `refnum`) reads as its
/// plain text inside its `open`/`close` ([`title_node_text`]), an `ltx:title` by
/// its children, with `ltx:Math` through `unicodemath`. Any other value uses its
/// plain string form. Either way the result is whitespace-collapsed like Perl: trim
/// both ends, then `s/\s+/ /g` — so a multi-line math serialization cannot bloat a
/// `title=` tooltip (issue #761).
fn value_text(doc: &PostDocument, val: &Value) -> String {
  let raw = match val {
    Value::Xml(node) if node.get_type() == Some(NodeType::ElementNode) => {
      title_node_text(doc, node)
    },
    Value::Xml(node) => title_text_content(doc, node),
    other => other.to_string(),
  };
  collapsed(&raw)
}

/// Perl `getTextContent`'s `s/^\s+//; s/\s+$//; s/\s+/ /g`.
fn collapsed(text: &str) -> String { text.split_whitespace().collect::<Vec<_>>().join(" ") }

/// Build the child nodes of an `<ltx:ref>` from a stored value, as stored.
///
/// Port of Perl `CrossRef::prepRefText` = `cloneNodes(trimChildNodes($value))`
/// without its `fillInTitle`, which [`CrossRef::ref_text_children`] adds:
/// deep-clone the title's child nodes — `<ltx:Math>` included — trimming
/// whitespace at the two edges. Element children become [`NodeData::XmlNode`]
/// (deep-copied at materialization by `PostDocument::add_xml_node`, which
/// uniquifies their `xml:id`s); text children become [`NodeData::Text`]. A
/// plain-string value keeps the single flat-text child.
fn ref_content_children(val: &Value) -> Vec<NodeData> {
  match val {
    Value::Xml(node) => trim_child_data(child_nodes_data(node)),
    other => vec![NodeData::Text(other.to_string())],
  }
}

/// Perl `Post::Document::trimChildNodes` on ref content: left-trim the first text child, right-trim the last; drop
/// either if it becomes empty.
fn trim_child_data(mut out: Vec<NodeData>) -> Vec<NodeData> {
  if let Some(NodeData::Text(s)) = out.first_mut() {
    let t = s.trim_start().to_string();
    if t.is_empty() {
      out.remove(0);
    } else {
      *s = t;
    }
  }
  if let Some(NodeData::Text(s)) = out.last_mut() {
    let t = s.trim_end().to_string();
    if t.is_empty() {
      out.pop();
    } else {
      *s = t;
    }
  }
  out
}

/// Strip `fragid` from everything inside an `<ltx:ref>` (TOC entries, inline
/// refs, navigation).
///
/// Reference content is a non-anchor DISPLAY copy of a title, so it must not
/// carry a `fragid` — the XSLT `add_id` template emits the HTML `id` from
/// `fragid`, and a display copy with an `id` would spuriously duplicate the
/// real target's anchor. Perl gets this for free: its ref content is cloned
/// from Scan's `cleanNode` snapshot, taken before `fragid` is assigned
/// (`Scan.pm` L290 / `CrossRef.pm` fillInFrags). We clone the live (already
/// `fragid`'d) title, so we drop `fragid` here to match (issue #356). The
/// uniquified `xml:id` is kept, as in Perl's snapshot. Content authored in a
/// ref (`\hyperlink{a}{… \hypertarget{b}{…}}`), whose id is in `authored` (the
/// ids inside refs before CrossRef copies anything; a copy's id is uniquified
/// against them), is no copy and keeps the `fragid` Perl's fillInFrags gives
/// it (CrossRef.pm:312-324).
fn strip_ref_display_fragids(doc: &PostDocument, authored: &HashSet<String>) {
  for mut n in doc.findnodes("//ltx:ref//*[@fragid]") {
    if !get_xml_id(&n).is_some_and(|id| authored.contains(&id)) {
      let _ = n.remove_attribute("fragid");
    }
  }
}

/// URL style for cross-references (Perl `--urlstyle`; `Config.pm` accepts
/// `server`, `negotiated`, `file`). Selects how [`CrossRef`]'s URL generation
/// rewrites a generated cross-reference URL for the serving environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrlStyle {
  /// Keep the full `file.html#fragment` — nothing stripped. Correct for
  /// `file://` viewing and servers that do not rewrite `index.html`.
  File,
  /// Strip a trailing `index.ext` so a directory index links as `dir/`
  /// (Perl's `latexml` default; for servers that serve `dir/` → `dir/index.ext`).
  Server,
  /// Content negotiation: strip the `.ext` extension AND a trailing `index`
  /// (for servers that hide the extension, e.g. BookML's `--urlstyle=negotiated`).
  Negotiated,
}

impl UrlStyle {
  /// Parse a CLI `--urlstyle` value. Returns `None` for an unrecognized value
  /// (the caller reports it, mirroring Perl `_checkOptionValue`).
  pub fn from_cli(s: &str) -> Option<Self> {
    match s {
      "file" => Some(UrlStyle::File),
      "server" => Some(UrlStyle::Server),
      "negotiated" => Some(UrlStyle::Negotiated),
      _ => None,
    }
  }

  /// The canonical CLI tag — round-trips through [`UrlStyle::from_cli`]. Used to
  /// serialize the style across the parallel page-render worker manifest.
  pub fn as_cli(self) -> &'static str {
    match self {
      UrlStyle::File => "file",
      UrlStyle::Server => "server",
      UrlStyle::Negotiated => "negotiated",
    }
  }
}

/// Rewrite a generated cross-reference `url` for the given [`UrlStyle`], mirroring
/// Perl `CrossRef::generateURL` (CrossRef.pm L656-663) verbatim — including its
/// `(^|\/)` path boundary: a trailing `index[.ext]` is stripped only at the very
/// start of the URL or right after a `/`, so a filename like `myindex.html` is
/// left intact. `extension` is the output file extension (e.g. `html`).
fn apply_url_style(url: &str, style: UrlStyle, extension: &str) -> String {
  match style {
    // Perl: s/(^|\/)index.\Q$ext\E$/($1 ? $1 : '.\/')/e
    UrlStyle::Server => {
      let index_suffix = format!("index.{extension}");
      if let Some(prefix) = url.strip_suffix(&index_suffix) {
        if prefix.is_empty() {
          return "./".to_string(); // matched at start ($1 empty → './')
        } else if prefix.ends_with('/') {
          return prefix.to_string(); // matched after '/' ($1 = '/', kept)
        } // else: no path boundary before `index` → leave url unchanged
      }
      url.to_string()
    },
    // Perl: s/\.\Q$ext\E$// then s/(^|\/)index$/$1/
    UrlStyle::Negotiated => {
      let stripped = url.strip_suffix(&format!(".{extension}")).unwrap_or(url);
      if stripped == "index" {
        String::new() // matched at start ($1 empty)
      } else if let Some(prefix) = stripped.strip_suffix("index") {
        if prefix.ends_with('/') {
          prefix.to_string() // matched after '/' ($1 = '/', kept)
        } else {
          stripped.to_string() // no path boundary → leave (e.g. `myindex`)
        }
      } else {
        stripped.to_string()
      }
    },
    UrlStyle::File => url.to_string(),
  }
}

/// One memoized [`CrossRef::generate_ref`] content: its `show`, `is_nameref` and the content.
type RefMemoEntry = (String, bool, Vec<NodeData>);

/// One memoized [`CrossRef::generate_title`] entry for an ID: `(shown, title)`.
/// Each ID only takes 1-2 `shown` values (`""`, `"title"`), so a tiny `Vec`
/// avoids allocating an inner `HashMap` per page ID across 100K+ split pages.
type TitleMemoEntry = (String, Option<String>);

/// Upper bound on distinct IDs retained in `title_memo` / `ref_memo`. Hot
/// ancestors (`start`, `up`, chapters) re-warm immediately after a clear while
/// 100K+ one-shot leaf `prev`/`next` entries cannot grow RAM without bound.
const MAX_MEMO_IDS: usize = 16_384;

/// CrossRef post-processor.
///
/// Port of `LaTeXML::Post::CrossRef`.
pub struct CrossRef {
  name:           String,
  /// Reference to the shared ObjectDB.
  pub db:         ObjectDB,
  /// URL style for cross-references.
  url_style:      UrlStyle,
  /// File extension used for output (e.g. "html", "xml").
  extension:      String,
  /// Default show format for TOC refs.
  toc_show:       String,
  /// Default show format for regular refs.
  ref_show:       String,
  /// Minimum useful content length for refs.
  min_ref_length: usize,
  /// Join string between parent+child ref text.
  ref_join:       String,
  /// Type of navigation TOC to add (e.g. "context").
  navigation_toc: Option<String>,
  /// Track missing references for reporting.
  missing:        HashMap<String, HashMap<String, HashMap<String, u32>>>,
  /// Memoized `get_child_page_ids` results, keyed by entry id. The ObjectDB
  /// is read-only for the whole CrossRef pass, so a given entry's child pages
  /// never change — caching them across all split pages turns the per-page
  /// O(siblings) recomputation (Perl's unpruned `getChildPages`) into O(1)
  /// lookups, eliminating the `fill_in_relations` O(n²).
  child_pages:    RefCell<HashMap<String, Rc<ChildPages>>>,
  /// The entries whose stored values are being filled in, innermost last: a value whose own refs lead back to its
  /// entry (`\section{On \nameref{s}}\label{s}`) is used as stored the second time, where Perl's `fillInTitle`
  /// recurses without end.
  filling:        RefCell<Vec<String>>,
  /// Memoized [`Self::generate_title`] results, keyed by id then `shown` (bounded by [`MAX_MEMO_IDS`]).
  /// Only a title read from no math is kept: `unicodemath` realizes an `XMRef` against the page.
  title_memo:     RefCell<HashMap<String, Vec<TitleMemoEntry>>>,
  /// Memoized [`Self::generate_ref`] content by id, then (show, is_nameref) (bounded by [`MAX_MEMO_IDS`]):
  /// it reads the ObjectDB alone.
  ref_memo:       RefCell<HashMap<String, Vec<RefMemoEntry>>>,
}

/// One cited entry as Perl `make_bibcite` collects it (`CrossRef.pm` L516-562):
/// the trimmed display parts each `show` role clones, and the attributes of
/// every `<ltx:ref>` made for it.
struct BibciteDatum {
  key:         String,
  authors:     Vec<NodeData>,
  fullauthors: Vec<NodeData>,
  /// Text of `authors || fullauthors` — the key that groups consecutive
  /// same-author entries under one author label (L610). `''` without either,
  /// and for a missing entry (whose undef compares `eq` to `''`).
  authortext:  String,
  year:        Vec<NodeData>,
  /// The `(\d\d\d\d)(\w)` split of a suffixed year (`2001a`), so a same-author
  /// run shows `2001a, b` (L613).
  rawyear:     Option<String>,
  suffix:      Option<String>,
  number:      Vec<NodeData>,
  refnum:      Vec<NodeData>,
  title:       Vec<NodeData>,
  /// The entry as the bibliography list sets it, inline: its bibitem's `ltx:bibblock`s but "Cited by" (`FullEntry`,
  /// biblatex's `\fullcite`, biblatex.def:2481-2495, which typesets the entry's driver where it is cited).
  fullentry:   Vec<NodeData>,
  attr:        HashMap<String, String>,
  /// A key with no bibliography entry (L559-561): one `ltx_missing_citation`
  /// ref showing the key, whatever the `show`.
  missing:     bool,
  /// An entry with no name to print under a textual numeric `show` ([`nameless_numeric_show`]): its label keeps the
  /// phrases and the number alone.
  nameless:    bool,
}

impl BibciteDatum {
  /// Whether the entry has no year to print after its name.
  fn yearless(&self) -> bool { self.year.is_empty() && !self.missing }

  /// Whether the entry has nothing to show for the field citation's `role` ([`field_label_show`]).
  fn lacks(&self, role: &str) -> bool {
    match role {
      "year" => self.year.is_empty(),
      "title" => self.title.is_empty(),
      _ => self.nameless,
    }
  }

  /// The entry's number, which a sorting citation orders by: its `number` (else `refnum`) when that is a whole
  /// number, as natbib's `\NAT@ifcat@num` and cite.sty's `\@cite@posnumtest` take it; none for a missing entry.
  fn entry_number(&self) -> Option<u64> {
    let text = self.sort_label()?;
    (!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
      .then(|| text.parse().ok())
      .flatten()
  }

  /// The entry's sort number as cite.sty computes it ([`cite_sty_sort_key`]); none for a missing entry or a label it
  /// cannot sort.
  fn cite_sty_key(&self) -> Option<u64> { cite_sty_sort_key(&self.sort_label()?) }

  /// The label a sorting citation reads: the entry's `number`, else its `refnum`, trimmed; none for a missing entry.
  fn sort_label(&self) -> Option<String> {
    if self.missing {
      return None;
    }
    let label = if self.number.is_empty() {
      &self.refnum
    } else {
      &self.number
    };
    Some(text_content(label).trim().to_string())
  }
}

/// cite.sty's sort number of a citation label (cite.sty:127-222 `\@addto@cite@list`): a number `n` is `256n`; a
/// `[prefix]number[suffix]` label, one character each, `(16384p + n)·256 + s` (the characters' codes, `p` zero
/// without a prefix: "2a" sorts after 2, before 3); a number, a separator and a number (`1.2`) `((16384p + n)·256 +
/// sep)·4096 + m`, while the part before `m` is below 262144. Any other label (`Knu84`) has none: cite.sty prints it
/// at once, before the sorted ones (`\@cite@gobbledump@now`).
fn cite_sty_sort_key(label: &str) -> Option<u64> {
  let chars: Vec<char> = label.chars().collect();
  if chars.is_empty() {
    return None;
  }
  if chars.iter().all(char::is_ascii_digit) {
    return label.parse::<u64>().ok().map(|n| n * 256);
  }
  let (prefix, rest) = if chars[0].is_ascii_digit() {
    (0, &chars[..])
  } else {
    (u64::from(u32::from(chars[0])), &chars[1..])
  };
  let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
  if digits == 0 {
    return None;
  }
  let number: u64 = rest[..digits].iter().collect::<String>().parse().ok()?;
  let mut key = (prefix * 16384 + number) * 256;
  let Some((mark, tail)) = rest[digits..].split_first() else {
    return Some(key);
  };
  key += u64::from(u32::from(*mark));
  if tail.is_empty() {
    return Some(key);
  }
  if tail.iter().all(char::is_ascii_digit) && key < 262144 {
    let last: u64 = tail.iter().collect::<String>().parse().ok()?;
    return Some(key * 4096 + last);
  }
  None
}

/// Perl `Post::Document::trimChildNodes` (`Post.pm` L1374-1397) of a stored
/// bibitem tag value: its children with the leading whitespace of the first
/// text child and the trailing whitespace of the last trimmed away, a child left
/// empty dropped. A string value stands for the tag's text: trimmed, or nothing.
fn trim_child_nodes(val: Option<&Value>) -> Vec<NodeData> {
  match val {
    None | Some(Value::Null) => Vec::new(),
    Some(v @ Value::Xml(_)) => ref_content_children(v),
    Some(v) => {
      let s = v.to_string();
      let t = s.trim();
      if t.is_empty() {
        Vec::new()
      } else {
        vec![NodeData::Text(t.to_string())]
      }
    },
  }
}

/// A bibliography entry's text, inline (show `FullEntry`), as biblatex's `\fullcite` typesets the entry's driver
/// where it cites (biblatex.def:2481-2495): the `ltx:bibblock`s of its `ltx:bibitem` but the "Cited by" one, one space
/// apart. `dropped_year` is the year an author-year entry's first block left to its label (MakeBibliography
/// `drop_first_year`); it comes back after the first block with content (the author's, else the title's), as a numeric
/// entry's block carries it. The closing period
/// goes: `\usedriver` lets `\finentry` set no punctuation (biblatex.sty:4135, :4245 `\blx@finentry@usedrv`);
/// MakeBibliography sets it as a text node `.` of its own (field content is always in an `ltx:text`), and only such
/// a node is dropped. Empty for a bibitem with no blocks.
fn full_entry(bibitem: &Node, dropped_year: Option<&str>) -> Vec<NodeData> {
  let mut text = Vec::new();
  let blocks = crate::document::element_children(bibitem)
    .into_iter()
    .filter(|block| {
      name_is(block, "bibblock")
        && !block
          .get_attribute("class")
          .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_bib_cited"))
    });
  let mut dropped_year = dropped_year;
  for (i, block) in blocks.enumerate() {
    if i > 0 {
      text.push(NodeData::Text(" ".to_string()));
    }
    text.extend(child_nodes_data(&block));
    // After the first block with content, as MakeBibliography left it out (`format_blocks`).
    if !crate::document::element_children(&block).is_empty()
      && let Some(year) = dropped_year.take()
    {
      text.push(NodeData::Element {
        tag:        "ltx:text".to_string(),
        attributes: Some(HashMap::from_iter([(
          "class".to_string(),
          "ltx_bib_year".to_string(),
        )])),
        children:   vec![NodeData::Text(year.to_string())],
      });
    }
  }
  if matches!(text.last(), Some(NodeData::Text(last)) if last.trim() == ".") {
    text.pop();
  }
  text
}

/// A node's children as insertable data, untrimmed: text by value, elements by
/// reference (deep-copied on insertion). Perl hands `addNodes` the live
/// `childNodes`, which it copies the same way.
fn child_nodes_data(node: &Node) -> Vec<NodeData> {
  let mut out: Vec<NodeData> = Vec::new();
  let mut child = node.get_first_child();
  while let Some(c) = child {
    match c.get_type() {
      Some(NodeType::TextNode) => out.push(NodeData::Text(c.get_content())),
      Some(NodeType::ElementNode) => out.push(NodeData::XmlNode(c.clone())),
      _ => {},
    }
    child = c.get_next_sibling();
  }
  out
}

/// Whether a stored title holds what Perl `CrossRef::fillInTitle` (CrossRef.pm:882-904) replaces before the title
/// is reused: an `ltx:ref` never filled — Scan stored the title before CrossRef ran, so a `\ref`, `\eqref`,
/// `\autoref`, `\cref` or `\nameref` in a section title is still empty there (1011.3492, 1111.3672) — or an
/// `ltx:break`, or a zref-clever list to settle. Math is not entered: its copy keeps the ids its own references point
/// to.
fn needs_fill_in(node: &Node) -> bool {
  let mut child = node.get_first_child();
  while let Some(c) = child {
    if c.get_type() == Some(NodeType::ElementNode) {
      match c.get_name().as_str() {
        "ref" if is_unfilled_ref(&c) => return true,
        "break" => return true,
        "text" if is_zcref_list(&c) => return true,
        "Math" => {},
        _ if needs_fill_in(&c) => return true,
        _ => {},
      }
    }
    child = c.get_next_sibling();
  }
  false
}

/// Does a stored value read the page it is shown on? Its math does (`unicodemath` realizes an `XMRef` against the
/// page), and so may the targets of refs still to fill in it.
fn value_reads_page(val: &Value) -> bool {
  fn holds_math(node: &Node) -> bool {
    let mut child = node.get_first_child();
    while let Some(c) = child {
      if c.get_type() == Some(NodeType::ElementNode) && (c.get_name() == "Math" || holds_math(&c)) {
        return true;
      }
      child = c.get_next_sibling();
    }
    false
  }
  match val {
    Value::Xml(node) => {
      (node.get_type() == Some(NodeType::ElementNode) && node.get_name() == "Math")
        || holds_math(node)
        || needs_fill_in(node)
    },
    _ => false,
  }
}

/// A zref-clever list not yet settled (zref_clever_sty.rs `\lx@zcref@runs`).
fn is_zcref_list(node: &Node) -> bool {
  node
    .get_attribute("class")
    .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_zcref_list"))
}

/// A zref-clever list's references and the slots between them (`\lx@zcref@slot`), its own children.
fn zcref_list_parts(list: &Node) -> (Vec<Node>, Vec<Node>) {
  let (mut refs, mut slots) = (Vec::new(), Vec::new());
  for child in list.get_child_elements() {
    if name_is(&child, "ref") {
      refs.push(child);
    } else if child
      .get_attribute("class")
      .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_zcref_sep"))
    {
      slots.push(child);
    }
  }
  (refs, slots)
}

/// What [`CrossRef::zcref_plan`] does with one reference of a zref-clever list.
#[derive(Clone)]
enum ZcrefFate {
  /// As it is.
  Keep,
  /// Shown so.
  Show(String),
  /// Gone with the separator before it (`noref` after the first of its run).
  Drop,
}

/// An `ltx:ref` naming its target (`idref`/`labelref`) whose text is still to be generated (Perl `next if
/// $ref->textContent`).
fn is_unfilled_ref(node: &Node) -> bool {
  (node.has_attribute("idref") || node.has_attribute("labelref")) && node.get_content().is_empty()
}

/// The text of ref content as Perl `getTextContent` reads a filled title (`CrossRef.pm` L861-879): a tag with its
/// `open`/`close`, math in its Unicode reading.
fn node_data_text(doc: &PostDocument, data: &[NodeData]) -> String {
  let mut out = String::new();
  for datum in data {
    match datum {
      NodeData::Text(text) => out.push_str(text),
      NodeData::XmlNode(node) => out.push_str(&title_node_text(doc, node)),
      // A note rebuilt to fill a `\ref` or `\\` inside it adds no text, as in [`title_node_text`].
      NodeData::Element { tag, .. } if tag == "ltx:note" => {},
      NodeData::Element { tag, attributes, children } => {
        let attr = |key: &str| {
          attributes
            .as_ref()
            .and_then(|attributes| attributes.get(key))
            .map_or("", String::as_str)
        };
        let tagged = tag == "ltx:tag";
        if tagged {
          out.push_str(attr("open"));
        }
        out.push_str(&node_data_text(doc, children));
        if tagged {
          out.push_str(attr("close"));
        }
      },
    }
  }
  out
}

/// `['ltx:ref', $attr, @children]`.
fn bib_ref(attr: &HashMap<String, String>, children: Vec<NodeData>) -> NodeData {
  NodeData::Element {
    tag: "ltx:ref".to_string(),
    attributes: Some(attr.clone()),
    children,
  }
}

/// A textual citation's closing phrase (`, p. 2)`) without the bracket that closes `open`'s (`(see `).
fn without_closing_bracket(mut closing: Vec<NodeData>, open: Option<&str>) -> Vec<NodeData> {
  let mate = match open.and_then(|open| open.trim_start().chars().next()) {
    Some('(') => ')',
    Some('[') => ']',
    Some('{') => '}',
    Some('<') => '>',
    Some('\u{27E8}') => '\u{27E9}',
    _ => return closing,
  };
  match closing.last_mut() {
    Some(NodeData::Text(text)) if text.ends_with(mate) => {
      text.pop();
    },
    Some(last) if text_content(std::slice::from_ref(last)).trim() == mate.to_string() => {
      closing.pop();
    },
    _ => {},
  }
  closing
}

/// Perl `make_bibcite`'s show walk (`CrossRef.pm` L564-643) for one cited
/// entry, returning `(stuff, didref)`. The show string is a sequence of role
/// words — lowercased with one trailing `s` stripped (L585), so `Authors`,
/// `author` and `authors` are one role — among `{literal}` text, `~` (a
/// no-break space), whitespace and other punctuation, which pass through.
/// `author`/`fullauthor`/`title`/`refnum`/`phraseN` clone their values;
/// `year`/`number`/`super` make the `<ltx:ref>` link themselves (`didref`),
/// and absorb the following entries of the same authors when `checkdups`
/// (`Smith (2001a, b)`). Without a link made inside, the caller wraps the
/// whole label in one.
fn bibcite_show_walk(
  saveshow: &str,
  datum: &BibciteDatum,
  data: &mut VecDeque<BibciteDatum>,
  preformatted: &[NodeData],
  phrases: &[Node],
  yysep: &str,
  checkdups: bool,
) -> (Vec<NodeData>, bool, Option<bool>) {
  static YEAR_DELIM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(\w)year").unwrap());
  static PHRASE_DELIM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(\w)phrase").unwrap());
  static PHRASE_NUM_DELIM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)phrase(\d)(\w)").unwrap());
  static ROLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\w+").unwrap());
  static LITERAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\{([^}]*)\}").unwrap());
  static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s+").unwrap());
  static PUNCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\W+").unwrap());
  // What follows a phrase that separates the year, up to the phrase that closes it.
  static YEAR_SLOT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:\{\})+year(?:\{\}phrase(\d))?").unwrap());
  // The citing package's word on the date's place, the empty literals before it (natbib_sty.rs `DATE_PLACE_KEPT`).
  static DATE_PLACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)phrase\d\{\}(\{\}(\{\})?)year").unwrap());

  let mut didref = false;
  // The entry's form (issue #857): `Some(true)` when it printed only numbers or labels, `None` when no role.
  let mut numeric: Option<bool> = None;
  let mut stuff: Vec<NodeData> = Vec::new();
  let mut show = saveshow;
  if show == "none" && !preformatted.is_empty() {
    stuff = preformatted.to_vec();
    numeric = Some(false);
    show = "";
  } else if datum.missing {
    stuff = vec![bib_ref(&datum.attr, vec![NodeData::Text(
      datum.key.clone(),
    )])];
    didref = true;
    show = "";
  }
  // Add delimiters for parsing (L579-582): `Phrase1Year` → `Phrase1{}year`.
  let show = YEAR_DELIM.replace_all(show, "${1}{}year");
  let show = PHRASE_DELIM.replace_all(&show, "${1}{}phrase");
  let show = PHRASE_NUM_DELIM.replace_all(&show, "phrase${1}{}${2}");
  let mut rest: &str = &show;
  let date_place = DATE_PLACE.captures(&show);
  // Without a year natbib prints the name alone; a yearless entry is merged into its author's run only where the package
  // keeps the date's place and merges.
  let name_alone = datum.yearless() && date_place.is_none();
  let merges_yearless = date_place.is_some_and(|kept| kept.get(2).is_none());
  // The same-author run after `datum` (L610, L620, L627): the entries
  // `year`/`number`/`super` absorb.
  let same_authors = |data: &VecDeque<BibciteDatum>| {
    data
      .front()
      .is_some_and(|n| n.authortext == datum.authortext)
  };
  // `$phrases[$n - 1]`: `phrase0` is Perl's index -1, the last.
  let phrase = |n: usize| match n {
    0 => phrases.last(),
    n => phrases.get(n - 1),
  };
  while !rest.is_empty() {
    if let Some(m) = ROLE.find(rest) {
      let mut role = m.as_str().to_lowercase();
      rest = &rest[m.end()..];
      if role.ends_with('s') {
        role.pop();
      }
      match role.as_str() {
        "refnum" | "number" | "super" => numeric = Some(numeric.unwrap_or(true)),
        "author" | "fullauthor" | "title" | "fullentry" | "year" => numeric = Some(false),
        _ => {},
      }
      match role.as_str() {
        "author" => stuff.extend(datum.authors.iter().cloned()),
        "fullauthor" => stuff.extend(datum.fullauthors.iter().cloned()),
        "title" => stuff.extend(datum.title.iter().cloned()),
        "refnum" => stuff.extend(datum.refnum.iter().cloned()),
        // An entry with no text to copy (no blocks) links its number instead, as `refnum` would.
        "fullentry" if datum.fullentry.is_empty() => {
          stuff.push(bib_ref(&datum.attr, datum.refnum.clone()));
          didref = true;
        },
        "fullentry" => {
          stuff.extend(datum.fullentry.iter().cloned());
          didref = true;
        },
        "year" => {
          // (L605-606's "Date for citation" warning is unreachable: the year
          // list is always defined, possibly empty.)
          if !datum.year.is_empty() {
            stuff.push(bib_ref(&datum.attr, datum.year.clone()));
            didref = true;
            while checkdups && same_authors(data) && (merges_yearless || !data[0].yearless()) {
              let next = data.pop_front().unwrap();
              stuff.push(NodeData::Text(yysep.to_string()));
              stuff.push(NodeData::Text(" ".to_string()));
              let same_year = datum.rawyear.as_deref().unwrap_or("no_year_1")
                == next.rawyear.as_deref().unwrap_or("no_year_2");
              match next.suffix {
                Some(ref suffix) if same_year => {
                  stuff.push(bib_ref(&next.attr, vec![NodeData::Text(suffix.clone())]))
                },
                _ => stuff.push(bib_ref(&next.attr, next.year.clone())),
              }
            }
          }
        },
        "number" | "super" => {
          let mut r = vec![bib_ref(&datum.attr, datum.number.clone())];
          didref = true;
          while checkdups && same_authors(data) {
            let next = data.pop_front().unwrap();
            r.push(NodeData::Text(yysep.to_string()));
            r.push(NodeData::Text(" ".to_string()));
            r.push(bib_ref(&next.attr, next.number.clone()));
          }
          if role == "super" {
            stuff.push(NodeData::Element {
              tag:        "ltx:sup".to_string(),
              attributes: None,
              children:   r,
            });
          } else {
            stuff.extend(r);
          }
        },
        _ => match role.strip_prefix("phrase").and_then(|d| {
          let mut ds = d.chars();
          ds.next()
            .and_then(|c| c.to_digit(10))
            .filter(|_| ds.next().is_none())
        }) {
          // natbib.sty:530, :560, :594-595 `\NAT@citex`: an entry without a year prints its name alone, with no separator,
          // bracket or prenote; a textual citation's postnote follows its last entry (2211.09760, 1706.05394).
          Some(n) if name_alone && YEAR_SLOT.is_match(rest) => {
            let slot = YEAR_SLOT.captures(rest).unwrap();
            while let Some(NodeData::Text(text)) = stuff.last_mut() {
              text.truncate(text.trim_end().len());
              if !text.is_empty() {
                break;
              }
              stuff.pop();
            }
            if !didref && !stuff.is_empty() {
              stuff = vec![bib_ref(&datum.attr, std::mem::take(&mut stuff))];
              didref = true;
            }
            if data.iter().all(|later| later.missing)
              && let Some(closing) = slot.get(1).and_then(|c| phrase(c.as_str().parse().ok()?))
            {
              let open = phrase(n as usize).map(Node::get_content);
              stuff.extend(without_closing_bracket(
                child_nodes_data(closing),
                open.as_deref(),
              ));
            }
            rest = &rest[slot[0].len()..];
          },
          // L594-603. HACK (Perl's): an author-year show frozen before the
          // entry had a year drops the empty `( )` of `Phrase1{}Year{}Phrase2`.
          Some(n) => {
            let short = |i: usize| {
              phrases
                .get(i)
                .is_none_or(|p| p.get_content().chars().count() <= 1)
            };
            if n == 1
              && datum.year.is_empty()
              && short(0)
              && short(1)
              && let Some(slot) = YEAR_SLOT.captures(rest)
              && slot.get(1).is_some_and(|closing| closing.as_str() == "2")
            {
              rest = &rest[slot[0].len()..];
            } else if let Some(phrase) = phrase(n as usize) {
              stuff.extend(child_nodes_data(phrase));
            }
          },
          None => Info!("unexpected", role, "CITE ignoring show key '{}'", role),
        },
      }
    } else if let Some(c) = LITERAL.captures(rest) {
      // Pass-thru literal, quoted with {}.
      if !c[1].is_empty() {
        stuff.push(NodeData::Text(c[1].to_string()));
      }
      rest = &rest[c[0].len()..];
    } else if let Some(r) = rest.strip_prefix('~') {
      if !stuff.is_empty() {
        stuff.push(NodeData::Text("\u{A0}".to_string()));
      }
      rest = r;
    } else if let Some(m) = SPACES.find(rest) {
      if !stuff.is_empty() {
        stuff.push(NodeData::Text(m.as_str().to_string()));
      }
      rest = &rest[m.end()..];
    } else if let Some(m) = PUNCT.find(rest) {
      stuff.push(NodeData::Text(m.as_str().to_string()));
      rest = &rest[m.end()..];
    } else {
      // Unreachable: every character is `\w` or `\W`.
      break;
    }
  }
  (stuff, didref, numeric)
}

impl CrossRef {
  pub fn new(db: ObjectDB, url_style: UrlStyle, number_sections: bool) -> Self {
    CrossRef {
      name: "CrossRef".to_string(),
      db,
      url_style,
      extension: "xml".to_string(),
      toc_show: "toctitle".to_string(),
      ref_show: if number_sections {
        "refnum".to_string()
      } else {
        "title".to_string()
      },
      min_ref_length: 1,
      ref_join: " \u{2023} ".to_string(), // TRIANGULAR BULLET
      navigation_toc: None,
      missing: HashMap::default(),
      child_pages: RefCell::new(HashMap::default()),
      filling: RefCell::new(Vec::new()),
      title_memo: RefCell::new(HashMap::default()),
      ref_memo: RefCell::new(HashMap::default()),
    }
  }

  /// Set the file extension for URL generation.
  pub fn set_extension(&mut self, ext: &str) { self.extension = ext.to_string(); }

  /// Set the navigation TOC format.
  pub fn set_navigation_toc(&mut self, format: &str) {
    self.navigation_toc = Some(format.to_string());
  }

  /// Note a missing reference.
  fn note_missing(&mut self, severity: &str, ref_type: &str, key: &str) {
    self
      .missing
      .entry(severity.to_string())
      .or_default()
      .entry(ref_type.to_string())
      .or_default()
      .entry(key.to_string())
      .and_modify(|c| *c += 1)
      .or_insert(1);
  }

  /// Generate a URL for a referenced ID.
  ///
  /// Port of `CrossRef::generateURL`.
  fn generate_url(&mut self, doc: &PostDocument, id: &str) -> Option<String> {
    let entry = self.db.lookup(&format!("ID:{}", id))?;
    let location = entry.get_string("location")?;

    let doc_location = doc.site_relative_destination().unwrap_or_default();
    let mut url = relative_url(location, &doc_location);

    url = apply_url_style(&url, self.url_style, &self.extension);

    if url.is_empty() {
      url = ".".to_string();
    }

    // Add fragment ID
    let fragid = entry.get_string("fragid").map(String::from);
    let loc = location.to_string();
    if let Some(fid) = fragid {
      if url == "." || loc == doc_location {
        url.clear();
      }
      url = format!("{}#{}", url, fid);
    } else if loc == doc_location {
      url.clear();
    }

    Some(url)
  }

  /// Generate a title string for a referenced ID, traversing parents for context.
  ///
  /// Port of `CrossRef::generateTitle`.
  fn generate_title(&self, doc: &PostDocument, id: &str, shown: &str) -> Option<String> {
    if let Some(title) = self.title_memo.borrow().get(id).and_then(|by_shown| {
      by_shown
        .iter()
        .find(|(s, _)| s == shown)
        .map(|(_, t)| t.clone())
    }) {
      return title;
    }
    let (title, reads_page) = self.generate_title_uncached(doc, id, shown);
    if !reads_page {
      let mut memo = self.title_memo.borrow_mut();
      if memo.len() >= MAX_MEMO_IDS && !memo.contains_key(id) {
        memo.clear();
      }
      let by_shown = memo.entry(id.to_string()).or_default();
      by_shown.push((shown.to_string(), title.clone()));
    }
    title
  }

  /// [`Self::generate_title`] and whether the title read the page: a value with math (or with refs to fill, whose
  /// targets may hold math) is read against `doc`.
  fn generate_title_uncached(
    &self,
    doc: &PostDocument,
    id: &str,
    shown: &str,
  ) -> (Option<String>, bool) {
    let mut reads_page = false;
    let mut current_id = id.to_string();
    let mut result = String::new();
    let mut prefix = String::new();
    let mut shown_so_far = shown.to_string();

    while let Some(entry) = self.db.lookup(&format!("ID:{}", current_id)) {
      let mut pieces = Vec::new();
      let mut is_dup = false;

      // Try title, then typerefnum, then refnum
      if let Some(title_val) = entry.get_value("title") {
        if title_val.is_truthy() {
          is_dup = shown_so_far.contains("title");
          // The title is stored as a NODE (`Value::Xml`) for sections; derive
          // its string form tag-aware (Perl `getTextContent`). A plain-string
          // title (e.g. abstract/bibliography names) is used verbatim.
          reads_page |= value_reads_page(title_val);
          pieces.push(self.filled_value_text(doc, &current_id, title_val));
        }
      }
      if pieces.is_empty() {
        let has_type = entry
          .get_value("tag:creftypecap")
          .or_else(|| entry.get_value("tag:creftype"));
        let has_refnum = entry.get_value("refnum");
        // (cleveref's `creflabel` is the refnum in its label format: OXIDIZED_DESIGN_DIVERGENCES #845)
        let shows_refnum = shown_so_far.contains("refnum") || shown_so_far.contains("creflabel");
        if has_type.is_some() && has_refnum.is_some() {
          is_dup = shown_so_far.contains("type") && shows_refnum;
          if let Some(t) = has_type {
            reads_page |= value_reads_page(t);
            pieces.push(tag_text(doc, t));
          }
          if let Some(r) = has_refnum {
            reads_page |= value_reads_page(r);
            pieces.push(tag_text(doc, r));
          }
        } else if let Some(tr) = entry.get_value("typerefnum") {
          is_dup = shown_so_far.contains("type") && shows_refnum;
          reads_page |= value_reads_page(tr);
          pieces.push(tag_text(doc, tr));
        } else if let Some(r) = has_refnum {
          is_dup = shows_refnum;
          reads_page |= value_reads_page(r);
          pieces.push(tag_text(doc, r));
        }
      }

      if is_dup {
        prefix = "In ".to_string();
        shown_so_far.clear();
      } else {
        let title = pieces.join(" ");
        let title = title.trim();
        if !title.is_empty() {
          result.push_str(&prefix);
          prefix = self.ref_join.clone();
          result.push_str(title);
        }
      }

      // Walk to parent for more context
      match entry.get_string("parent").map(String::from) {
        Some(pid) => current_id = pid,
        None => break,
      }
    }

    let title = if result.is_empty() {
      None
    } else {
      Some(result)
    };
    (title, reads_page)
  }

  /// Generate a title for the document itself.
  ///
  /// Port of `CrossRef::generateDocumentTitle`.
  fn generate_document_title(&self, doc: &PostDocument) -> Option<String> {
    // Try to generate from the document's root ID. Use `get_xml_id` so we
    // pick up ids stored in the xml namespace (Scan's default placement)
    // as well as the bare "xml:id" attribute form.
    if let Some(docid) = doc.get_document_element().as_ref().and_then(get_xml_id) {
      // Perl `generateDocumentTile` (CrossRef.pm L809) calls
      // `generateTitle($doc, $docid)` with NO `$shown` arg → `$shown=''`. Passing
      // "toctitle" here is WRONG: `generate_title`'s dup test is `shown.contains("title")`
      // (Perl `$shown =~ /title/`), and "toctitle" contains "title", so the page's OWN
      // (deepest) title is falsely flagged a duplicate and dropped — every split section
      // page's <title> collapsed to "In <parent>" instead of "<section> ‣ <ancestors>".
      let title = self.generate_title(doc, &docid, "");
      if title.as_ref().map(|t| !t.is_empty()).unwrap_or(false) {
        return title;
      }
    }
    // Fallback: look for a title element in the document
    if let Some(node) =
      doc.findnode("//ltx:title | //ltx:toctitle | //ltx:caption | //ltx:toccaption")
    {
      let text = collapsed(&title_node_text(doc, &node));
      if !text.is_empty() {
        return Some(text);
      }
    }
    None
  }

  /// Generate content for a glossary reference.
  ///
  /// Port of `CrossRef::generateGlossaryRefTitle` (CrossRef.pm:906-925): the
  /// entry's `phrase:<show>` — failing that, `<base>-plural` appends an `s` and
  /// `<base>-indefinite` prefixes `a`/`an` to `phrase:<base>` — wrapped in an
  /// `ltx_glossary_<show>` text, its content `prepRefText` (the stored node's
  /// trimmed children, cloned: markup survives).
  fn generate_glossary_ref_title(&self, entry_key: &str, show: &str) -> Vec<NodeData> {
    let Some(entry) = self.db.lookup(entry_key) else {
      return vec![];
    };
    let wrap = |children: Vec<NodeData>| {
      vec![NodeData::Element {
        tag: "ltx:text".to_string(),
        attributes: Some(HashMap::from_iter([(
          "class".to_string(),
          format!("ltx_glossary_{show}"),
        )])),
        children,
      }]
    };
    if let Some(val) = entry.get_value(&format!("phrase:{show}")) {
      return wrap(self.entry_text_children(entry_key, val, false));
    }
    if let Some(base) = show.strip_suffix("-plural")
      && let Some(val) = entry.get_value(&format!("phrase:{base}"))
    {
      let mut children = self.entry_text_children(entry_key, val, false);
      children.push(NodeData::Text("s".to_string()));
      return wrap(children);
    }
    if let Some(base) = show.strip_suffix("-indefinite")
      && let Some(val) = entry.get_value(&format!("phrase:{base}"))
    {
      // Perl tests `$phrase->textContent` against `/^[aeiou]/i`.
      let article = if val
        .as_string()
        .starts_with(|c: char| "aeiouAEIOU".contains(c))
      {
        "an "
      } else {
        "a "
      };
      let mut children = vec![NodeData::Text(article.to_string())];
      children.extend(self.entry_text_children(entry_key, val, false));
      return wrap(children);
    }
    vec![]
  }

  /// Copy linked resources (non-idref hrefs) to the destination.
  ///
  /// Port of `CrossRef::copy_resources`.
  fn copy_resources(&self, doc: &PostDocument) {
    let refs = doc.findnodes("//ltx:ref[@href and not(@idref) and not(@labelref)]");
    for ref_node in &refs {
      if let Some(url) = ref_node.get_attribute("href") {
        // Only copy relative URLs (no protocol, not absolute)
        if !url.contains("://") && !url.starts_with('/') {
          // Would copy resource from search path to destination
          log::trace!("CrossRef: would copy resource '{}'", url);
        }
      }
    }
  }

  /// Perl `CrossRef::prepRefText` (CrossRef.pm:791-793), `cloneNodes(trimChildNodes(fillInTitle($value)))`, for the
  /// value from the entry `id`: its children with nested refs filled ([`Self::filled_children`]), trimmed. For
  /// a `\nameref` its leading `ltx:tag` goes (`generateRef_aux` L774-777, which unbinds it from the stored value
  /// itself; the copy loses it here, the stored title keeping its tag for the TOC).
  fn entry_text_children(&self, id: &str, val: &Value, is_nameref: bool) -> Vec<NodeData> {
    trim_child_data(self.entry_children(id, val, is_nameref))
  }

  /// [`Self::entry_text_children`] untrimmed. A tag's copy (Scan stores a tag with markup as its copy) keeps its
  /// spaces, as a tag stored as text does: a document's multi format's second position `{ and~(#2#1#3)}` with math
  /// in its number is " and (P1)" after "Problems (P)" (2609.28438).
  fn entry_children(&self, id: &str, val: &Value, is_nameref: bool) -> Vec<NodeData> {
    let Value::Xml(node) = val else {
      return ref_content_children(val);
    };
    // (an entry whose own title refs lead back to it stops at the first return, whichever of its keys it shows)
    let mut out =
      if needs_fill_in(node) && !self.filling.borrow().iter().any(|filling| filling == id) {
        self.filling.borrow_mut().push(id.to_string());
        let filled = self.filled_children(node);
        self.filling.borrow_mut().pop();
        filled
      } else {
        child_nodes_data(node)
      };
    if is_nameref
      && let Some(at) = out
        .iter()
        .position(|datum| !matches!(datum, NodeData::Text(_)))
      && matches!(&out[at], NodeData::XmlNode(first) if name_is(first, "tag"))
    {
      out.remove(at);
    }
    out
  }

  /// Perl `CrossRef::fillInTitle` (CrossRef.pm:882-904) on a copy of a stored value's children: a nested `ltx:ref`
  /// still empty becomes the content its target's entry generates for the ref's `show` (else the default), unlinked
  /// (`replaceNode($ref, generateRef_aux(...))`); an `ltx:break` becomes a space. Perl edits the stored title in
  /// place, once; here each use fills a copy and the ObjectDB stays read-only. A wrapper around a filled ref is
  /// rebuilt without its `xml:id`/`fragid`, display copies as in MakeIndex's see-also chunks. A nested
  /// `ltx:bibref` is left to `fill_in_bibrefs`, which fills the copy where it lands; a tooltip reads it empty.
  fn filled_children(&self, node: &Node) -> Vec<NodeData> {
    let mut out = Vec::new();
    let mut child = node.get_first_child();
    while let Some(c) = child {
      match c.get_type() {
        Some(NodeType::TextNode) => out.push(NodeData::Text(c.get_content())),
        Some(NodeType::ElementNode) => out.extend(self.filled_node(&c)),
        _ => {},
      }
      child = c.get_next_sibling();
    }
    out
  }

  /// One element of [`Self::filled_children`].
  fn filled_node(&self, node: &Node) -> Vec<NodeData> {
    let in_ltx = node
      .get_namespace()
      .is_some_and(|ns| ns.get_href() == crate::document::LTX_NSURI);
    match node.get_name().as_str() {
      "ref" if in_ltx && is_unfilled_ref(node) => {
        match self.filled_ref_target(node) {
          Some(id) => {
            let show = node
              .get_attribute("show")
              .filter(|show| !show.is_empty())
              .unwrap_or_else(|| self.ref_show.clone());
            // A nested `\nameref` drops its target's number as one in the text does; Perl's `fillInTitle` passes no
            // `$is_nameref` and keeps it (KNOWN_PERL_ERRORS #531).
            let is_nameref = node
              .get_attribute("class")
              .is_some_and(|class| class.contains("ltx_refmacro_nameref"));
            self.generate_ref_aux(&id, &show, is_nameref)
          },
          None => vec![NodeData::XmlNode(node.clone())],
        }
      },
      "break" if in_ltx => vec![NodeData::Element {
        tag:        "ltx:text".to_string(),
        attributes: None,
        children:   vec![NodeData::Text(" ".to_string())],
      }],
      "Math" => vec![NodeData::XmlNode(node.clone())],
      "text" if in_ltx && is_zcref_list(node) => self.filled_zcref_list(node),
      name if in_ltx && needs_fill_in(node) => {
        // (its `xml:` attributes keep their namespace — `get_properties` names them bare — and a display copy carries
        // no `labels`, as `append_clone` drops them)
        let xml_ns = latexml_core::common::xml::XML_NS;
        let attributes: HashMap<String, String> = node
          .get_properties()
          .into_iter()
          .filter(|(k, _)| k != "fragid" && k != "labels")
          .filter_map(|(k, v)| match node.get_attribute_ns(&k, xml_ns) {
            Some(_) if k == "id" => None,
            Some(_) => Some((format!("xml:{k}"), v)),
            None => Some((k, v)),
          })
          .collect();
        vec![NodeData::Element {
          tag:        format!("ltx:{name}"),
          attributes: Some(attributes),
          children:   self.filled_children(node),
        }]
      },
      _ => vec![NodeData::XmlNode(node.clone())],
    }
  }

  /// The entry a nested ref of a stored value names, by its `idref` or its `labelref`, if the ObjectDB holds it.
  fn filled_ref_target(&self, reference: &Node) -> Option<String> {
    let target = match reference.get_attribute("idref") {
      Some(id) => Some(id),
      None => reference.get_attribute("labelref").and_then(|label| {
        self
          .db
          .lookup(&label)
          .and_then(|entry| entry.get_string("id").map(String::from))
      }),
    };
    target.filter(|id| self.db.lookup(&format!("ID:{id}")).is_some())
  }

  /// Perl `getTextContent($doc, fillInTitle($title))` (CrossRef.pm:846): the string form of a value of the entry `id`, nested refs filled, whitespace collapsed as [`value_text`] does.
  fn filled_value_text(&self, doc: &PostDocument, id: &str, val: &Value) -> String {
    match val {
      Value::Xml(node) if needs_fill_in(node) => {
        let children = self.entry_text_children(id, val, false);
        node_data_text(doc, &children)
          .split_whitespace()
          .collect::<Vec<_>>()
          .join(" ")
      },
      _ => value_text(doc, val),
    }
  }

  /// Generate reference content for a given ID and show pattern; a `\nameref`'s (`is_nameref`) drops the titles'
  /// tags.
  ///
  /// Port of `CrossRef::generateRef`.
  fn generate_ref(
    &mut self,
    _doc: &PostDocument,
    req_id: &str,
    req_show: &str,
    is_nameref: bool,
  ) -> Vec<NodeData> {
    if let Some(stuff) = self.ref_memo.borrow().get(req_id).and_then(|by_show| {
      by_show
        .iter()
        .find(|(show, nameref, _)| show == req_show && *nameref == is_nameref)
        .map(|(_, _, stuff)| stuff.clone())
    }) {
      return stuff;
    }
    match self.generate_ref_uncached(req_id, req_show, is_nameref) {
      Some(stuff) => {
        let mut memo = self.ref_memo.borrow_mut();
        if memo.len() >= MAX_MEMO_IDS && !memo.contains_key(req_id) {
          memo.clear();
        }
        let by_show = memo.entry(req_id.to_string()).or_default();
        by_show.push((req_show.to_string(), is_nameref, stuff.clone()));
        stuff
      },
      // (not kept: each use is noted missing)
      None => {
        self.note_missing("info", "Usable title for ID", req_id);
        vec![NodeData::Text(req_id.to_string())]
      },
    }
  }

  /// [`Self::generate_ref`]'s content, none where no entry up the chain has a usable one.
  fn generate_ref_uncached(
    &self,
    req_id: &str,
    req_show: &str,
    is_nameref: bool,
  ) -> Option<Vec<NodeData>> {
    // A format of the document's (a `|` show's alternative before the last, cleveref_sty.rs `cref_multi`) is the whole
    // reference as cleveref prints it: kept as it is when the target has it, with no context sought for a format
    // with no letter or digit in it — siamart's `\crefformat{equation}{\textup{#2(#1)#3}}` with `\tag{$\star$}`
    // prints "(⋆)", not "(⋆) ‣ section 1" (1905.03839). OXIDIZED_DESIGN_DIVERGENCES #845; guard
    // `perfect_kernel_batch78j::cleveref_symbol_format_stands_alone`.
    let alternatives = show_alternatives(req_show);
    if let Some((_default, formats)) = alternatives.split_last() {
      for format in formats {
        let stuff = self.generate_ref_aux(req_id, format, is_nameref);
        if !stuff.is_empty() {
          return Some(stuff);
        }
      }
    }
    let show_options = if !req_show.contains("title") {
      vec![req_show.to_string(), "title".to_string()]
    } else {
      vec![req_show.to_string(), "refnum".to_string()]
    };

    for show in &show_options {
      let mut stuff = Vec::new();
      let mut id = req_id.to_string();
      let mut pending = String::new();
      while let Some(entry) = self.db.lookup(&format!("ID:{}", id)) {
        // The target's own content is the reference whatever it is made of, as `\ref` prints `\@currentlabel`
        // alone: `\tag{+}` gives "+", not Perl's "+ ‣ 1" (CrossRef.pm:693 climbs while `checkRefContent`, :720-727,
        // finds no `\w`; KNOWN_PERL_ERRORS #1420). A refnum that is only the tag as shown still climbs (OD #1267).
        let own = id == req_id && entry.get_value("refnum:shown").is_none();
        let s = self.generate_ref_aux(&id, show, is_nameref);
        if !s.is_empty() {
          if !pending.is_empty() {
            stuff.push(NodeData::Text(pending.clone()));
          }
          stuff.extend(s);
          if (own && !text_content(&stuff).trim().is_empty()) || self.check_ref_content(&stuff) {
            return Some(stuff);
          }
          pending = self.ref_join.clone();
        }
        match entry.get_string("parent") {
          Some(pid) => id = pid.to_string(),
          None => break,
        }
      }
      if !stuff.is_empty() {
        return Some(stuff);
      }
    }
    None
  }

  /// Generate ref content from a single DB entry. A `show` of `|`-separated alternatives (outside `{…}` literals)
  /// prints the first the entry has: cleveref's format of the document's for the target's type, else its default
  /// (cleveref_sty.rs `cref_multi`; OXIDIZED_DESIGN_DIVERGENCES #845). Rust-only; Perl's shows have none.
  fn generate_ref_aux(&self, id: &str, show: &str, is_nameref: bool) -> Vec<NodeData> {
    let alternatives = show_alternatives(show);
    if alternatives.len() > 1 {
      return alternatives
        .into_iter()
        .map(|alternative| self.generate_ref_aux(id, alternative, is_nameref))
        .find(|stuff| !stuff.is_empty())
        .unwrap_or_default();
    }
    let entry = match self.db.lookup(&format!("ID:{}", id)) {
      Some(e) => e,
      None => return vec![],
    };

    let mut stuff = Vec::new();
    let mut ok = false;
    // A `\cref` of a target without a number is its unit's, type and number (cleveref reads both from
    // `\@currentlabel`'s counter), not the target's type alone (1304.7952).
    let mut lacks_number = false;
    let mut remaining = show.to_string();

    while !remaining.is_empty() {
      if remaining.starts_with(|c: char| c.is_alphanumeric()) {
        let keyword: String = remaining
          .chars()
          .take_while(|c| c.is_alphanumeric())
          .collect();
        remaining = remaining[keyword.len()..].to_string();
        let key = keyword.to_lowercase();
        let class = if key.contains("title") {
          "ltx_ref_title"
        } else {
          "ltx_ref_tag"
        };

        let mut keys_to_try = vec![key.clone(), format!("tag:{}", key)];
        keys_to_try.extend(ref_fallbacks(&key).iter().map(|s| s.to_string()));
        let shown_before = stuff.len();

        for k in &keys_to_try {
          if let Some(val) = entry.get_value(k) {
            if val.is_truthy() {
              ok = true;
              // Perl `generateRef_aux` L779: `['ltx:text', {class}, prepRefText]`
              // where `prepRefText` = `cloneNodes(trimChildNodes($value))` — a
              // DEEP CLONE of the title's child nodes, `<ltx:Math>` included.
              // The CrossRef pass runs before the MathML pass, so the cloned
              // `<ltx:Math>` is later turned into `<math>` just like the body
              // copy (issue #356). A plain-string value keeps the flat-text
              // rendering.
              stuff.push(NodeData::Element {
                tag:        "ltx:text".to_string(),
                attributes: Some(HashMap::from_iter([(
                  "class".to_string(),
                  class.to_string(),
                )])),
                children:   if k.starts_with("tag:") || k.ends_with("refnum") {
                  self.entry_children(id, val, is_nameref)
                } else {
                  self.entry_text_children(id, val, is_nameref)
                },
              });
              break;
            }
          }
        }
        lacks_number |= key == "creflabel" && stuff.len() == shown_before;
      } else if remaining.starts_with('{') {
        if let Some(end) = remaining[1..].find('}') {
          let literal = &remaining[1..1 + end];
          if !literal.is_empty() {
            stuff.push(NodeData::Text(literal.to_string()));
          }
          remaining = remaining[2 + end..].to_string();
        } else {
          remaining.clear();
        }
      } else if remaining.starts_with('~') {
        remaining = remaining[1..].to_string();
        if !stuff.is_empty() {
          stuff.push(NodeData::Text("\u{00A0}".to_string()));
        }
      } else if remaining.starts_with(|c: char| c.is_whitespace()) {
        let ws: String = remaining
          .chars()
          .take_while(|c| c.is_whitespace())
          .collect();
        remaining = remaining[ws.len()..].to_string();
        if !stuff.is_empty() {
          stuff.push(NodeData::Text(ws));
        }
      } else {
        let sym: String = remaining
          .chars()
          .take_while(|c| !c.is_alphanumeric() && *c != '{' && *c != '~')
          .collect();
        remaining = remaining[sym.len()..].to_string();
        stuff.push(NodeData::Text(sym));
      }
    }

    if ok && !lacks_number { stuff } else { vec![] }
  }

  /// Check if ref content is "good enough".
  fn check_ref_content(&self, stuff: &[NodeData]) -> bool {
    let text = text_content(stuff);
    let cleaned = text.replace("in ", "");
    cleaned.chars().any(|c| c.is_alphanumeric())
  }

  // ======================================================================
  // Fill-in methods

  fn fill_in_relations(&mut self, doc: &mut PostDocument) {
    // Same get_xml_id trick as generate_document_title: Scan stores ids
    // in the xml namespace by default; without this, sub-docs would skip
    // relation filling and never gain the prev/next/up navigation.
    let page_id = match doc.get_document_element().as_ref().and_then(get_xml_id) {
      Some(id) => id,
      None => return,
    };

    // 1. up / "up up" / "up up up" — walk ancestors that have a title.
    let mut current_id = page_id.clone();
    let mut rel = "up".to_string();
    let mut topmost = current_id.clone();
    loop {
      let parent_id = self
        .db
        .lookup(&format!("ID:{}", current_id))
        .and_then(|e| e.get_string("parent").map(String::from));
      match parent_id {
        Some(pid) => {
          let has_title = self
            .db
            .lookup(&format!("ID:{}", pid))
            .and_then(|e| e.get_value("title"))
            .map(|v| v.is_truthy())
            .unwrap_or(false);
          if has_title {
            doc.add_navigation(&rel, &pid);
            rel = format!("{} up", rel);
          }
          current_id = pid.clone();
          topmost = pid;
        },
        None => break,
      }
    }

    // 2. start — the topmost ancestor (root page), if different from us.
    if topmost != page_id {
      if let Some(top_pageid) = self
        .db
        .lookup(&format!("ID:{}", topmost))
        .and_then(|e| e.get_string("pageid").map(String::from))
      {
        doc.add_navigation("start", &top_pageid);
      }
    }

    // 3. prev / next — walk the page tree.
    if let Some(prev) = self.find_previous_page_id(&page_id) {
      doc.add_navigation("prev", &prev);
    }
    if let Some(next) = self.find_next_page_id(&page_id) {
      doc.add_navigation("next", &next);
    }

    // 4. Relation-typed links (Perl CrossRef.pm L105-130): the sibling pages of each
    // ancestor (walking up), then this page's own child pages, keyed by the page's
    // element name. Perl links every one ("this gets way too much. But how to prune?",
    // CrossRef.pm:110) — a quadratic set of head links, 66 % of a split book's bytes; we
    // keep only the relations something reads (KEPT_RELATIONS, OXIDIZED_DESIGN_DIVERGENCES #1134).
    let mut xentry = page_id.clone();
    while let Some(parent) = self.get_parent_page_id(&xentry) {
      for (rel, sib) in self.related_pages(&parent) {
        if sib != page_id {
          doc.add_navigation(rel, &sib);
        }
      }
      xentry = parent;
    }
    for (rel, child) in self.related_pages(&page_id) {
      doc.add_navigation(rel, &child);
    }
  }

  /// The child pages of `entry_id` that `fill_in_relations` links, with their relation:
  /// primary pages whose element name (Perl `$type =~ s/^(\w+)://`) is in
  /// [`KEPT_RELATIONS`], in page order. Memoized on the entry's [`ChildPages`].
  fn related_pages(&self, entry_id: &str) -> Vec<(&'static str, String)> {
    let pages = self.child_pages(entry_id);
    let related = pages.related.get_or_init(|| {
      let mut related = Vec::new();
      for id in pages.ids.iter() {
        if !self.is_primary_page(id) {
          continue; // Perl's `sidebar` relation: unread, dropped.
        }
        let typ = self
          .db
          .lookup(&format!("ID:{}", id))
          .and_then(|e| e.get_string("type").map(String::from));
        let name = typ.as_deref().map(|t| t.rsplit(':').next().unwrap_or(t));
        if let Some(rel) = name.and_then(|n| KEPT_RELATIONS.iter().find(|k| **k == n)) {
          related.push((*rel, id.clone()));
        }
      }
      related
    });
    related.clone()
  }

  /// Return whether the given xml:id is registered as a primary page.
  /// Port of `$entry->getValue('primary')`.
  fn is_primary_page(&self, page_id: &str) -> bool {
    self
      .db
      .lookup(&format!("ID:{}", page_id))
      .and_then(|e| e.get_value("primary"))
      .map(|v| v.is_truthy())
      .unwrap_or(false)
  }

  /// Resolve `entry_id` to the pageid of the page that *contains* its
  /// parent. Port of Perl `CrossRef::getParentPage`.
  fn get_parent_page_id(&self, entry_id: &str) -> Option<String> {
    let entry = self.db.lookup(&format!("ID:{}", entry_id))?;
    let pageid = entry.get_string("pageid")?.to_string();
    let page_entry = self.db.lookup(&format!("ID:{}", pageid))?;
    let parent_id = page_entry.get_string("parent")?.to_string();
    let parent_entry = self.db.lookup(&format!("ID:{}", parent_id))?;
    Some(parent_entry.get_string("pageid")?.to_string())
  }

  /// Memoized `get_child_page_ids`. The ObjectDB is immutable for the whole
  /// CrossRef pass, so a given entry's child-page list is stable and shared
  /// across every page (see the `child_pages` field). Also records each id's
  /// position so the sibling finders skip the Perl pop/shift scan.
  fn child_pages(&self, entry_id: &str) -> Rc<ChildPages> {
    if let Some(cached) = self.child_pages.borrow().get(entry_id) {
      return cached.clone();
    }
    let ids = self.compute_child_page_ids(entry_id);
    let mut index_of = HashMap::default();
    // Last occurrence wins, matching the Perl scan that peels from the end.
    for (i, id) in ids.iter().enumerate() {
      index_of.insert(id.clone(), i);
    }
    let rc = Rc::new(ChildPages {
      ids,
      index_of,
      related: OnceCell::new(),
    });
    self
      .child_pages
      .borrow_mut()
      .insert(entry_id.to_string(), rc.clone());
    rc
  }

  /// Recursively collect distinct child page ids under `entry_id`.
  /// Port of Perl `CrossRef::getChildPages` (the uncached recursion body;
  /// recursion reuses the cache via [`child_pages`](Self::child_pages)).
  fn compute_child_page_ids(&self, entry_id: &str) -> Vec<String> {
    let entry = match self.db.lookup(&format!("ID:{}", entry_id)) {
      Some(e) => e,
      None => return Vec::new(),
    };
    let here_pageid = entry.get_string("pageid").map(String::from);
    let children = entry.get_children();
    let mut out = Vec::new();
    for ch in children {
      let ch_entry = match self.db.lookup(&format!("ID:{}", ch)) {
        Some(e) => e,
        None => continue,
      };
      let ch_pageid = match ch_entry.get_string("pageid") {
        Some(p) => p.to_string(),
        None => continue,
      };
      if here_pageid.as_deref() != Some(&ch_pageid) {
        out.push(ch_pageid);
      } else {
        out.extend(self.child_pages(&ch).ids.iter().cloned());
      }
    }
    out
  }

  /// Page immediately preceding `page_id` in tree order, restricted to
  /// `primary` pages. Port of Perl `CrossRef::findPreviousPage`: previous
  /// sibling if any, drilled into rightmost descendant.
  fn find_previous_page_id(&self, page_id: &str) -> Option<String> {
    let parent_id = self.get_parent_page_id(page_id)?;
    let siblings = self.child_pages(&parent_id);
    // Our position among the parent's child pages (None = "broken database").
    let pos = *siblings.index_of.get(page_id)?;
    // Nearest primary sibling strictly before us (Perl: peel following sibs,
    // drop self, keep primaries, take the last one). If there is NONE, Perl's
    // `$pentry` is still the PARENT page, so the previous page is the parent
    // itself (e.g. the first `\section` of a `\chapter` → the chapter page).
    // The old `?` returned None here, dropping the `rel="prev"` link entirely.
    let mut current = match siblings.ids[..pos]
      .iter()
      .rev()
      .find(|s| self.is_primary_page(s))
    {
      Some(sib) => sib.clone(),
      None => return Some(parent_id),
    };
    // Drill into the rightmost primary descendant.
    loop {
      let kids = self.child_pages(&current);
      match kids.ids.iter().rev().find(|s| self.is_primary_page(s)) {
        Some(deepest) => current = deepest.clone(),
        None => break,
      }
    }
    Some(current)
  }

  /// Page immediately following `page_id` in tree order, restricted to
  /// `primary` pages. Port of Perl `CrossRef::findNextPage`: first child,
  /// else walk up to find next sibling at progressively higher levels.
  fn find_next_page_id(&self, page_id: &str) -> Option<String> {
    // First primary child page, if any.
    if let Some(first) = self
      .child_pages(page_id)
      .ids
      .iter()
      .find(|s| self.is_primary_page(s))
    {
      return Some(first.clone());
    }
    let mut current = page_id.to_string();
    loop {
      let parent = self.get_parent_page_id(&current)?;
      let siblings = self.child_pages(&parent);
      // Our position among the parent's child pages (None = "broken database").
      let pos = *siblings.index_of.get(&current)?;
      // First primary sibling strictly after us.
      if let Some(first) = siblings.ids[pos + 1..]
        .iter()
        .find(|s| self.is_primary_page(s))
      {
        return Some(first.clone());
      }
      current = parent;
    }
  }

  fn fill_in_tocs(&mut self, doc: &mut PostDocument) {
    // Perl Post.pm L946-948: Document::findnodes defaults the XPath
    // context to documentElement. oxide's `findnodes(None)` defaults to
    // the XML document node, where libxml2's `descendant::` axis evaluates
    // differently — `descendant::ltx:TOC` matches zero from the doc node
    // even though `//ltx:TOC` matches one. Pin the root explicitly so the
    // user's `\tableofcontents` placeholder is reachable.
    let tocs = match doc.get_document_element() {
      Some(root) => doc.findnodes_at("descendant::ltx:TOC[not(ltx:toclist)]", Some(&root)),
      None => Vec::new(),
    };
    for toc in &tocs {
      // Use the unified get_xml_id helper: Scan's `Document` fallback
      // assigns xml:id via the xml namespace, which is invisible to a
      // bare `get_attribute("xml:id")` lookup but is found by
      // `get_attribute_ns("id", XML_NS)` (which get_xml_id tries first).
      let mut id = doc
        .get_document_element()
        .as_ref()
        .and_then(get_xml_id)
        .unwrap_or_default();
      // `scope="global"` retargets the TOC to the root page. Perl
      // fill_in_tocs L227-231 resolves this via `getRootPage`, walking up the
      // *page* hierarchy (parent → its pageid → …) and taking the root page's
      // `pageid`. Default scope (`current` or absent) keeps the current-page id,
      // so the inline `\tableofcontents` placeholder stays page-local.
      // Any other scope is the xml:id of the unit whose children it lists (LaTeXML.rnc `TOC_attributes`: "otherwise
      // an xml:id"; etoc's `\localtableofcontents`, etoc_sty.rs; Perl reads only `global`).
      let scope = toc.get_attribute("scope").unwrap_or_default();
      let unit = match scope.as_str() {
        "global" => {
          id = self.get_root_page_id(&id);
          None
        },
        "" | "current" => None,
        unit => Some(unit),
      };
      let show = toc
        .get_attribute("show")
        .unwrap_or_else(|| self.toc_show.clone());

      // Perl CrossRef.pm fill_in_tocs L213-233: the `select` attribute (built
      // by `\tableofcontents` from `tocdepth`) restricts which element types
      // reach the ToC; absent `select` ⇒ no type restriction. The `lists`
      // attribute names which inlist buckets to draw from (default `toc`;
      // `lof`/`lot` for the figure/table lists).
      let select_attr = toc.get_attribute("select");
      let types: Option<HashSet<&str>> = select_attr.as_deref().map(|s| {
        s.split('|')
          .map(str::trim)
          .filter(|t| !t.is_empty())
          .collect()
      });
      let lists_attr = toc.get_attribute("lists");
      let lists: HashSet<&str> = match lists_attr.as_deref() {
        Some(l) => l.split_whitespace().collect(),
        None => HashSet::from_iter(["toc"]),
      };

      // Perl fill_in_tocs L232-236 dispatches on `format`: `normal` (or absent)
      // builds a plain downward TOC; `context` builds the navigation breadcrumb
      // (`gentoc_context`), which forces `lists={toc}`. Any other value yields
      // no toclist (Perl leaves `@list` empty).
      let format = toc.get_attribute("format").unwrap_or_default();
      let list = if let Some(unit) = unit {
        let children = self
          .db
          .lookup(&format!("ID:{unit}"))
          .map(|e| e.get_children().to_vec());
        children
          .unwrap_or_default()
          .iter()
          .flat_map(|child| self.gen_toc(child, &show, types.as_ref(), &lists, None, None))
          .collect()
      } else if format.is_empty() || format.starts_with("normal") {
        self.gen_toc(&id, &show, types.as_ref(), &lists, None, None)
      } else if format == "context" {
        let toc_lists: HashSet<&str> = HashSet::from_iter(["toc"]);
        self.gen_toc_context(&id, &show, types.as_ref(), &toc_lists)
      } else {
        Vec::new()
      };
      if !list.is_empty() {
        let toclist = NodeData::Element {
          tag:        "ltx:toclist".to_string(),
          attributes: None,
          children:   list,
        };
        let mut toc_mut = toc.clone();
        doc.add_nodes(&mut toc_mut, &[toclist]);
      }
    }
  }

  /// Perl CrossRef.pm getRootPage L179-186 + its caller (fill_in_tocs L229):
  /// walk up the *page* hierarchy — `parent` → that parent's `pageid` → that
  /// page's `parent` → … — to the topmost page, and return its `pageid`. For a
  /// single-page document this resolves back to the document id.
  fn get_root_page_id(&self, start_id: &str) -> String {
    let mut root_id = start_id.to_string();
    let mut cursor = start_id.to_string();
    // (no further than the document: see `gen_toc`)
    while !self.is_document_of_site(&cursor)
      && let Some(page_id) = self.parent_page_of(&cursor)
    {
      root_id = page_id.clone();
      cursor = page_id;
    }
    // Caller reads `$root->getValue('pageid')`.
    self
      .db
      .lookup(&format!("ID:{}", root_id))
      .and_then(|e| e.get_string("pageid"))
      .map(String::from)
      .unwrap_or(root_id)
  }

  /// Whether `id` is the root of a document of a site ([`crate::site_db`]).
  fn is_document_of_site(&self, id: &str) -> bool {
    self
      .db
      .lookup(&format!("ID:{id}"))
      .is_some_and(|entry| entry.has_value(SITE_DOCUMENT))
  }

  /// One `getRootPage` step (Perl L182-184): the `pageid` of this entry's
  /// parent, provided that page entry exists. `None` ends the upward walk.
  fn parent_page_of(&self, id: &str) -> Option<String> {
    // $x = $x->getValue('parent')
    let parent_id = self
      .db
      .lookup(&format!("ID:{}", id))
      .and_then(|e| e.get_string("parent"))
      .filter(|s| !s.is_empty())?;
    // $x = lookup(parent)->getValue('pageid')
    let page_id = self
      .db
      .lookup(&format!("ID:{}", parent_id))
      .and_then(|e| e.get_string("pageid"))
      .filter(|s| !s.is_empty())?
      .to_string();
    // $x = lookup(pageid) — the page entry must exist to continue.
    self.db.lookup(&format!("ID:{}", page_id)).map(|_| page_id)
  }

  /// Perl CrossRef.pm gentoc L246-262. Generate the TOC for `id` and its
  /// children. `localto` (when `Some`) restricts the downward recursion to
  /// entries on that page's `location` — the mechanism a context TOC uses to
  /// stop at the current page's boundary. `selfid` marks the matching entry
  /// with `ltx_ref_self` ("you are here").
  fn gen_toc(
    &self,
    id: &str,
    show: &str,
    types: Option<&HashSet<&str>>,
    lists: &HashSet<&str>,
    localto: Option<&str>,
    selfid: Option<&str>,
  ) -> Vec<NodeData> {
    let entry = match self.db.lookup(&format!("ID:{}", id)) {
      Some(e) => e,
      None => return vec![],
    };

    // gentoc L250-252: recurse into children only when unrestricted, or this
    // entry lives on the target page.
    let recurse = match localto {
      None => true,
      Some(target) => entry.get_string("location").unwrap_or("") == target,
    };
    let kids: Vec<NodeData> = if recurse {
      entry
        .get_children()
        .iter()
        // A document of a site lists its own sections in its `\tableofcontents`; the navigation bar's context TOC, which
        // is local to a page, also shows the site's other documents (OD #1563).
        .filter(|child_id| localto.is_some() || !self.is_document_of_site(child_id))
        .flat_map(|child_id| self.gen_toc(child_id, show, types, lists, localto, selfid))
        .collect()
    } else {
      Vec::new()
    };

    let entry_type = entry.get_string("type").unwrap_or("");
    // gentoc L255-256: include this entry iff its type passes the `select`
    // filter (no `select` ⇒ unrestricted) AND its `inlist` shares a list with
    // the TOC's `lists`. This is what makes `\setcounter{tocdepth}` (#291) take
    // effect — the level filter rides on `select`.
    let type_ok = types.map(|t| t.contains(entry_type)).unwrap_or(true);
    let in_toc = entry
      .get_value("inlist")
      .map(|v| match v {
        Value::Hash(h) => lists.iter().any(|l| h.contains_key(*l)),
        _ => false,
      })
      .unwrap_or(false);

    if type_ok && in_toc {
      vec![self.gen_tocentry(entry, selfid, show, kids)]
    } else {
      kids
    }
  }

  /// Perl CrossRef.pm gentocentry L268-283. Build one `ltx:tocentry` for an
  /// entry: the `before < show > after` split (`generateRef_simple` for the
  /// before/after halves), the `ltx:ref` body, the `ltx_ref_self` marker when
  /// this is the `selfid`, and a nested `ltx:toclist` of `children`.
  fn gen_tocentry(
    &self,
    entry: &Entry,
    selfid: Option<&str>,
    show: &str,
    children: Vec<NodeData>,
  ) -> NodeData {
    let id = entry
      .get_string("id")
      .or_else(|| entry.get_key().strip_prefix("ID:"))
      .unwrap_or("")
      .to_string();
    let entry_type = entry.get_string("type").unwrap_or("");
    let type_name = entry_type.strip_prefix("ltx:").unwrap_or(entry_type);

    // gentocentry L272-273: `before < show > after`.
    let (mut before, mut after): (Option<&str>, Option<&str>) = (None, None);
    let mut show_mid = show;
    if let Some((b, rest)) = show_mid.split_once('<') {
      before = Some(b);
      show_mid = rest;
    }
    if let Some((mid, a)) = show_mid.split_once('>') {
      show_mid = mid;
      after = Some(a);
    }

    let self_class = if selfid == Some(id.as_str()) {
      " ltx_ref_self"
    } else {
      ""
    };

    let mut kids: Vec<NodeData> = Vec::new();
    if let Some(b) = before.filter(|b| !b.is_empty()) {
      kids.extend(self.generate_ref_simple(&id, b));
    }
    kids.push(NodeData::Element {
      tag:        "ltx:ref".to_string(),
      attributes: Some(HashMap::from_iter([
        ("show".to_string(), show_mid.to_string()),
        ("idref".to_string(), id.clone()),
      ])),
      children:   vec![],
    });
    if let Some(a) = after.filter(|a| !a.is_empty()) {
      kids.extend(self.generate_ref_simple(&id, a));
    }
    if !children.is_empty() {
      kids.push(NodeData::Element {
        tag: "ltx:toclist".to_string(),
        attributes: Some(HashMap::from_iter([(
          "class".to_string(),
          format!("ltx_toclist_{}", type_name),
        )])),
        children,
      });
    }

    NodeData::Element {
      tag:        "ltx:tocentry".to_string(),
      attributes: Some(HashMap::from_iter([(
        "class".to_string(),
        format!("ltx_tocentry_{}{}", type_name, self_class),
      )])),
      children:   kids,
    }
  }

  /// Perl CrossRef.pm generateRef_simple L...: look the entry up and, if found,
  /// render `req_show` against it. Used only by `gentocentry`'s before/after.
  fn generate_ref_simple(&self, req_id: &str, req_show: &str) -> Vec<NodeData> {
    if !req_show.is_empty()
      && !req_id.is_empty()
      && self.db.lookup(&format!("ID:{}", req_id)).is_some()
    {
      self.generate_ref_aux(req_id, req_show, false)
    } else {
      Vec::new()
    }
  }

  /// Perl CrossRef.pm gentoc_context L288-311. A "context" TOC: the current
  /// page's own contents (downward, page-local), enclosed upward within its
  /// ancestors and their sibling sections — the navigation-bar breadcrumb.
  fn gen_toc_context(
    &self,
    id: &str,
    show: &str,
    types: Option<&HashSet<&str>>,
    lists: &HashSet<&str>,
  ) -> Vec<NodeData> {
    let start = match self.db.lookup(&format!("ID:{}", id)) {
      Some(e) => e,
      None => return vec![],
    };

    // Downward TOC covering items WITHIN the current page (localto = this page's
    // location; selfid = this id so the current entry is marked ltx_ref_self).
    let location = start.get_string("location").unwrap_or("").to_string();
    let mut navtoc = self.gen_toc(id, show, types, lists, Some(&location), Some(id));

    // Enclose it upward, along with siblings & ancestors. `came_from` is the id
    // of the child we ascended through; its slot in each parent's sibling row is
    // replaced by the accumulated `navtoc` subtree.
    let mut came_from = id.to_string();
    let mut parent_id = start.get_string("parent").map(String::from);

    while let Some(pid) = parent_id {
      let parent = match self.db.lookup(&format!("ID:{}", pid)) {
        Some(e) => e,
        None => break,
      };

      // gentoc_context L297-303: the parent's normal-type children become plain
      // tocentries, except the one we came from (spliced with `navtoc`).
      let mut row: Vec<NodeData> = Vec::new();
      for child_id in parent.get_children() {
        let child = match self.db.lookup(&format!("ID:{}", child_id)) {
          Some(e) => e,
          None => continue,
        };
        if !NORMAL_TOC_TYPES.contains(&child.get_string("type").unwrap_or("")) {
          continue;
        }
        let child_id_val = child.get_string("id").unwrap_or(&child_id);
        if child_id_val == came_from {
          row.append(&mut navtoc);
        } else {
          row.push(self.gen_tocentry(child, None, show, Vec::new()));
        }
      }
      navtoc = row;

      // gentoc_context L304-306: wrap in the parent's own tocentry, but only if
      // the parent passes the type filter AND is itself nested (never wrap the
      // top-level document).
      let parent_type = parent.get_string("type").unwrap_or("");
      let parent_ok = types.map(|t| t.contains(parent_type)).unwrap_or(true);
      let parent_has_parent = parent
        .get_string("parent")
        .map(|s| !s.is_empty())
        .unwrap_or(false);
      if parent_ok && parent_has_parent {
        navtoc = vec![self.gen_tocentry(parent, None, show, navtoc)];
      }

      came_from = pid;
      parent_id = parent.get_string("parent").map(String::from);
    }

    navtoc
  }

  fn fill_in_frags(&self, doc: &PostDocument) {
    // Perl (CrossRef.pm L312-324) walks the page's own `//@xml:id` nodes and
    // sets `fragid` on any that have a DB entry. Iterating the ObjectDB
    // instead (one lookup per DB key) wins ONLY when a single page has far
    // more id-nodes than the DB has entries (math-heavy single documents:
    // ~60K XM* ids vs ~1K DB entries). On a *split* document the DB holds
    // every page's entries (tens of thousands) while each page has a handful
    // of id-nodes, so that inverted loop is O(db_keys) per page = O(n²)
    // overall. Pick whichever loop is bounded by the smaller set — both
    // assign fragids to exactly the same nodes, so the output is identical.
    if doc.idcache_len() <= self.db.len() {
      // Perl semantics: iterate the page's id-nodes (bounded by page size).
      for (id, node) in doc.idcache_iter() {
        if let Some(entry) = self.db.lookup(&format!("ID:{}", id)) {
          if let Some(fragid) = entry.get_string("fragid") {
            let mut n = node.clone();
            n.set_attribute("fragid", fragid).ok();
          }
        }
      }
    } else {
      // Inverted loop: fewer DB entries than page id-nodes. `find_node_by_id`
      // restricts to this page's nodes, so only page-local fragids are set.
      for key in self.db.keys_iter() {
        let id = match key.strip_prefix("ID:") {
          Some(rest) => rest,
          None => continue,
        };
        let entry = match self.db.lookup(key) {
          Some(e) => e,
          None => continue,
        };
        let fragid = match entry.get_string("fragid") {
          Some(f) => f,
          None => continue,
        };
        if let Some(node) = doc.find_node_by_id(id) {
          let mut n = node.clone();
          n.set_attribute("fragid", fragid).ok();
        }
      }
    }
  }

  fn fill_in_refs(&mut self, doc: &mut PostDocument) {
    let mut refs = doc.findnodes("//*[@idref]");
    refs.extend(doc.findnodes("//*[@labelref]"));
    for ref_node in &refs {
      let tag = doc.get_qname(ref_node).unwrap_or_default();
      // (a note's `idref` names the first copy of the note it repeats, OXIDIZED_DESIGN_DIVERGENCES #1059: a copy, no
      // reference to fill)
      if tag == "ltx:XMRef" || tag == "ltx:note" {
        continue;
      }

      let mut ref_mut = ref_node.clone();
      let mut id = ref_node.get_attribute("idref");
      let show = ref_node
        .get_attribute("show")
        .unwrap_or_else(|| self.ref_show.clone());

      if id.is_none() {
        if let Some(label) = ref_node.get_attribute("labelref") {
          // A reference printing the text xr imported for another document's label (`ltx_ref_external`, sect11.rs
          // `external_ref_properties`) is not missing; where this document holds the label after all, the text and the
          // class go and the reference is filled from the target here, as LaTeX's own `.aux` redefines the `\r@<label>`
          // xr made in the preamble. So it is where the site holds the document xr read (`external_refs`).
          let classes = ref_node.get_attribute("class").unwrap_or_default();
          let external = is_external_ref(ref_node);
          let target = self.db.lookup(&label).and_then(|entry| {
            let id = entry.get_string("id")?.to_string();
            Some((id, entry.has_value(crate::site_db::IMPORTED)))
          });
          let target =
            target.filter(|(id, imported)| !external || *imported || self.is_of_document(doc, id));
          if let Some((resolved_id, _)) = &target {
            ref_mut.set_attribute("idref", resolved_id).ok();
            id = Some(resolved_id.clone());
          }
          if id.is_none() && !external {
            self.note_missing("warn", "Target for Label", &label);
            PostDocument::add_class(&mut ref_mut, "ltx_missing_label");
            // An empty reference shows its label key, `broken` (Perl CrossRef.pm:346-348); text "0" is not empty
            // (KNOWN_PERL_ERRORS #1360).
            if ref_mut.get_content().is_empty() {
              doc.add_nodes(&mut ref_mut, &[NodeData::Text(label.clone())]);
              ref_mut.set_attribute("broken", "1").ok();
            }
          } else if id.is_some() && external {
            let kept: Vec<&str> = classes
              .split_whitespace()
              .filter(|class| *class != "ltx_ref_external")
              .collect();
            if kept.is_empty() {
              ref_mut.remove_attribute("class").ok();
            } else {
              ref_mut.set_attribute("class", &kept.join(" ")).ok();
            }
            let imported = target.is_some_and(|(_, imported)| imported);
            if !(imported && self.leads_out_of_the_site(doc, &ref_mut)) {
              ref_mut.remove_attribute("href").ok();
            }
            if !(imported
              && states_number_of(&self.db, &ref_mut, id.as_deref().unwrap_or_default()))
            {
              let children: Vec<Node> = ref_mut.get_child_nodes();
              doc.remove_nodes(&children);
            }
          }
        }
      }

      if let Some(ref id_str) = id {
        if !ref_mut.has_attribute("href") {
          if let Some(url) = self.generate_url(doc, id_str) {
            ref_mut.set_attribute("href", &url).ok();
          }
        }
        if !ref_mut.has_attribute("title") {
          if let Some(titlestring) = self.generate_title(doc, id_str, &show) {
            ref_mut.set_attribute("title", &titlestring).ok();
          }
          // Perl CrossRef.pm L358-361: a ref carrying a `rel` (a navigation ref)
          // ALSO gets a `fulltitle` — `generateTitle($doc, $id)` with an EMPTY
          // `show`, i.e. the full contextual breadcrumb with NO "In <context>"
          // dup-collapse (that collapse only fires for `show=~/title/`). The XSLT
          // `head-links` template prefers `@fulltitle` over `@title` for the head
          // `<link rel=… title=…>` entries, so without this split pages emitted
          // empty (or "In X") nav-link titles.
          if let Some(rel) = ref_mut.get_attribute("rel") {
            if !rel.is_empty() {
              if let Some(fulltitle) = self.generate_title(doc, id_str, "") {
                ref_mut.set_attribute("fulltitle", &fulltitle).ok();
              }
            }
          }
        }
        if ref_mut.get_first_child().is_none() && tag != "ltx:graphics" && tag != "ltx:picture" {
          // Perl CrossRef.pm:364
          let is_nameref = ref_node
            .get_attribute("class")
            .is_some_and(|class| class.contains("ltx_refmacro_nameref"));
          let content = self.generate_ref(doc, id_str, &show, is_nameref);
          doc.add_nodes(&mut ref_mut, &content);
        }
      }
    }
  }

  /// The conjunctions between the references of a `\cref` list whose document set a multi-reference format
  /// (cleveref_sty.rs `\lx@cref@conjunction`): dropped before a reference that printed the document's format, which
  /// holds its own (cleveref.sty:1514-1519), and unwrapped elsewhere. OXIDIZED_DESIGN_DIVERGENCES #845.
  fn settle_cref_conjunctions(&mut self, doc: &mut PostDocument) {
    for conjunction in
      doc.findnodes("//ltx:text[contains(concat(' ', @class, ' '), ' ltx_cref_conjunction ')]")
    {
      let mut next = conjunction.get_next_sibling();
      while let Some(node) = next.as_ref().filter(|node| {
        node.get_type() == Some(NodeType::TextNode) && node.get_content().trim().is_empty()
      }) {
        next = node.get_next_sibling();
      }
      let formatted = next
        .filter(|node| name_is(node, "ref"))
        .and_then(|node| Some((node.get_attribute("idref")?, node.get_attribute("show")?)))
        .is_some_and(|(id, show)| {
          let alternatives = show_alternatives(&show);
          alternatives.len() > 1
            && !self
              .generate_ref_aux(&id, alternatives[0], false)
              .is_empty()
        });
      if formatted {
        doc.remove_nodes(&[conjunction]);
      } else {
        doc.unwrap_node(&conjunction);
      }
    }
  }

  /// A zref-clever list (zref_clever_sty.rs `\lx@zcref@runs`) names each run of references to one type once, on its
  /// first, in the plural for several (DG 2026-12-17; zref-clever sorts first, which is not modelled), and takes the
  /// separators zref-clever puts within a type and between types (zref-clever.sty:4380-4470). A copy of one (a title's
  /// in the TOC, a `\nameref`) is settled where it is filled ([`Self::filled_zcref_list`]). OXIDIZED_DESIGN_DIVERGENCES
  /// #1309.
  fn settle_zcref_runs(&mut self, doc: &mut PostDocument) {
    for list in doc.findnodes("//ltx:text[contains(concat(' ', @class, ' '), ' ltx_zcref_list ')]")
    {
      let (refs, slots) = zcref_list_parts(&list);
      let targets: Vec<(Option<String>, String)> = refs
        .iter()
        .map(|reference| {
          let show = reference.get_attribute("show").unwrap_or_default();
          (reference.get_attribute("idref"), show)
        })
        .collect();
      let (fates, separators) = self.zcref_plan(&targets, slots.len());
      for (index, mut reference) in refs.iter().cloned().enumerate() {
        let ZcrefFate::Show(new_show) = &fates[index] else {
          continue;
        };
        reference.set_attribute("show", new_show).ok();
        if let Some(id) = reference.get_attribute("idref") {
          let children = reference.get_child_nodes();
          doc.remove_nodes(&children);
          let content = self.generate_ref(doc, &id, new_show, false);
          doc.add_nodes(&mut reference, &content);
        }
      }
      for (index, slot) in slots.iter().enumerate() {
        let wanted = format!("ltx_zcref_{}", separators[index]);
        for alternative in slot.get_child_elements() {
          if alternative.get_attribute("class").as_deref() == Some(wanted.as_str()) {
            doc.unwrap_node(&alternative);
          } else {
            doc.remove_nodes(&[alternative]);
          }
        }
      }
      // (a reference that only named its type, `noref`, goes with the separator before it)
      for (index, fate) in fates.iter().enumerate() {
        if matches!(fate, ZcrefFate::Drop) {
          doc.remove_nodes(&[refs[index].clone(), slots[index - 1].clone()]);
        }
      }
      for slot in slots.iter().filter(|slot| slot.get_parent().is_some()) {
        doc.unwrap_node(slot);
      }
      doc.unwrap_node(&list);
    }
  }

  /// How one zref-clever list is settled, from its references' targets and `show`s and its slot count: each reference's
  /// fate and each slot's separator. A target's type is its `zctype` tag (its names where it has none); a missing
  /// target is a run of its own. A list whose slots do not fall between its references keeps each slot's separator by
  /// position alone.
  fn zcref_plan(
    &self,
    refs: &[(Option<String>, String)],
    slot_count: usize,
  ) -> (Vec<ZcrefFate>, Vec<&'static str>) {
    let by_position = |index: usize, count: usize| match count {
      2 => "pairsep",
      _ if index + 2 == count => "lastsep",
      _ => "listsep",
    };
    if refs.is_empty() || slot_count + 1 != refs.len() {
      let separators = (0..slot_count)
        .map(|index| by_position(index, slot_count + 1))
        .collect();
      return (vec![ZcrefFate::Keep; refs.len()], separators);
    }
    let types: Vec<Option<String>> = refs
      .iter()
      .map(|(id, _)| {
        let id = id.as_deref()?;
        let kind = text_content(&self.generate_ref_aux(id, "zctype", false));
        if !kind.is_empty() {
          return Some(kind);
        }
        let names = self.generate_ref_aux(id, "zcname", false);
        let plural = self.generate_ref_aux(id, "zcnames", false);
        Some(format!(
          "\u{0}{}\u{0}{}",
          text_content(&names),
          text_content(&plural)
        ))
      })
      .collect();
    // Each reference's run and its place in it.
    let mut runs: Vec<usize> = Vec::with_capacity(refs.len());
    for (index, kind) in types.iter().enumerate() {
      let same = index > 0 && kind.is_some() && types[index - 1] == *kind;
      runs.push(match runs.last() {
        Some(&run) if same => run,
        Some(&run) => run + 1,
        None => 0,
      });
    }
    let run_count = runs.last().map_or(0, |run| run + 1);
    let run_start = |run: usize| runs.iter().position(|&r| r == run).unwrap_or(0);
    let run_len = |run: usize| runs.iter().filter(|&&r| r == run).count();
    let fates = refs
      .iter()
      .enumerate()
      .map(|(index, (_, show))| {
        let run = runs[index];
        let Some((name, rest)) = show.strip_prefix("zcname").map(|form| {
          form
            .split_once('~')
            .map_or((form, None), |(f, r)| (f, Some(r)))
        }) else {
          return ZcrefFate::Keep;
        };
        match (run_start(run) == index, rest) {
          (true, _) if run_len(run) == 1 => ZcrefFate::Keep,
          // (the plural of each form: zcname → zcnames, zcnamecap → zcnamescap, zcnamelc → zcnameslc)
          (true, Some(rest)) => ZcrefFate::Show(format!("zcnames{name}~{rest}")),
          (true, None) => ZcrefFate::Show(format!("zcnames{name}")),
          (false, Some(rest)) => ZcrefFate::Show(rest.to_string()),
          (false, None) => ZcrefFate::Drop,
        }
      })
      .collect();
    let separators = (0..slot_count)
      .map(|index| {
        let (before, after) = (runs[index], runs[index + 1]);
        if before != after {
          match run_count {
            2 => "tpairsep",
            _ if after + 1 == run_count => "tlastsep",
            _ => "tlistsep",
          }
        } else {
          by_position(index - run_start(after), run_len(after))
        }
      })
      .collect();
    (fates, separators)
  }

  /// A copy of a zref-clever list ([`Self::filled_children`]: a title or caption in the TOC, a `\nameref`, a
  /// tooltip), settled as [`Self::settle_zcref_runs`] settles the list itself, while its references still name their
  /// targets: each filled with its run's `show`, each slot its one separator, the wrappers gone.
  fn filled_zcref_list(&self, list: &Node) -> Vec<NodeData> {
    let (refs, slots) = zcref_list_parts(list);
    let targets: Vec<(Option<String>, String)> = refs
      .iter()
      .map(|reference| {
        let show = reference.get_attribute("show").unwrap_or_default();
        (self.filled_ref_target(reference), show)
      })
      .collect();
    let (fates, separators) = self.zcref_plan(&targets, slots.len());
    let dropped_slots: Vec<&Node> = fates
      .iter()
      .enumerate()
      .filter(|(_, fate)| matches!(fate, ZcrefFate::Drop))
      .map(|(index, _)| &slots[index - 1])
      .collect();
    let mut out = Vec::new();
    let mut child = list.get_first_child();
    while let Some(c) = child {
      if let Some(index) = refs.iter().position(|reference| *reference == c) {
        match (&fates[index], &targets[index].0) {
          (ZcrefFate::Drop, _) => {},
          (ZcrefFate::Show(show), Some(id)) => out.extend(self.generate_ref_aux(id, show, false)),
          _ => out.extend(self.filled_node(&c)),
        }
      } else if let Some(index) = slots.iter().position(|slot| *slot == c) {
        if !dropped_slots.contains(&&c) {
          let wanted = format!("ltx_zcref_{}", separators[index]);
          if let Some(alternative) = c.get_child_elements().into_iter().find(|alternative| {
            alternative.get_attribute("class").as_deref() == Some(wanted.as_str())
          }) {
            out.extend(self.filled_children(&alternative));
          }
        }
      } else {
        match c.get_type() {
          Some(NodeType::TextNode) => out.push(NodeData::Text(c.get_content())),
          Some(NodeType::ElementNode) => out.extend(self.filled_node(&c)),
          _ => {},
        }
      }
      child = c.get_next_sibling();
    }
    out
  }

  fn fill_in_glossaryrefs(&mut self, doc: &mut PostDocument) {
    // Port of Perl CrossRef.pm:454-482 fill_in_glossaryrefs: resolve each
    // `<ltx:glossaryref key=… inlist=… show=…>` against the GLOSSARY:list:key
    // entry registered by Scan (+ MakeIndex), set `idref` (a later fill_in_refs
    // pass turns it into `href`) and the `title` tooltip, and fill an EMPTY ref
    // with the entry's `show` phrase (acronym.sty's `\ac`/`\acs`/`\acl` emit
    // empty refs: without this they rendered as their key, "NN (NN)").
    for ref_node in &doc.findnodes("descendant::ltx:glossaryref") {
      let mut ref_mut = ref_node.clone();
      let key = ref_node.get_attribute("key").unwrap_or_default();
      let list = ref_node.get_attribute("inlist").unwrap_or_default();
      let show = ref_node
        .get_attribute("show")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "name".to_string());
      // `show="none"` is a location-only reference — glossaries' `\glsadd`
      // (glossaries_sty.rs), which lists its entry and prints no text: there
      // is nothing to fill and nothing missing. Rust-only; Perl emits none.
      if show == "none" {
        continue;
      }
      let is_empty = |n: &Node| n.get_content().is_empty() && n.get_first_element_child().is_none();

      let gkey = format!("GLOSSARY:{}:{}", list, key);
      let found = self.db.lookup(&gkey).map(|entry| {
        // Perl L464-466: the tooltip is `phrase:definition`'s text (acronym's
        // role); glossaries and nomencl call it `phrase:description`, which the
        // Rust port has always used, so it stands as the fallback. The text is
        // `value_text`'s whitespace-collapsed, math-aware form (issue #761),
        // where Perl copies the raw `textContent`.
        let title = entry
          .get_value("phrase:definition")
          .or_else(|| entry.get_value("phrase:description"))
          .map(|val| value_text(doc, val))
          .filter(|t| !t.is_empty());
        (title, entry.get_string("id").map(str::to_string))
      });
      if let Some((title, id)) = found {
        if !ref_mut.has_attribute("title")
          && let Some(title) = title
        {
          ref_mut.set_attribute("title", &title).ok();
        }
        if let Some(id) = id {
          ref_mut.set_attribute("idref", &id).ok();
        }
        if is_empty(&ref_mut) {
          let stuff = self.generate_glossary_ref_title(&gkey, &show);
          if stuff.is_empty() {
            self.note_missing("warn", &format!("Glossary contents ({show}) for key"), &key);
            doc.add_nodes(&mut ref_mut, &[NodeData::Text(key.clone())]);
            PostDocument::add_class(&mut ref_mut, "ltx_missing");
          } else {
            doc.add_nodes(&mut ref_mut, &stuff);
          }
        }
      } else {
        self.note_missing("warn", "Glossary Entry for key", &key);
      }

      if is_empty(&ref_mut) {
        doc.add_nodes(&mut ref_mut, &[NodeData::Text(key.clone())]);
        PostDocument::add_class(&mut ref_mut, "ltx_missing");
      }
    }
  }

  /// Resolve the RDFa subject/object references — `aboutidref`/`aboutlabelref`
  /// into `about`, and `resourceidref`/`resourcelabelref` into `resource`.
  ///
  /// Port of `CrossRef.pm::fill_in_RDFa_refs` (L372-398), and runs in Perl's
  /// position: after `fill_in_refs`, before `fill_in_bibrefs`.
  ///
  /// `lxRDFa.sty` deliberately records an intra-document RDFa subject as an
  /// `…idref`/`…labelref` pair rather than a URL, because the URL is not knowable
  /// until the document has been split and paginated — see the
  /// `LaTeXML-common.rnc` L301 note, "it will be converted to `aboutidref` and
  /// `about` during post-processing". Without this pass that conversion never
  /// happened, so `\lxRDFa{about=#thm1}` produced an `aboutidref` that no
  /// consumer reads and **no `about` at all** — the RDFa triple lost its subject.
  /// Visible on math once `outer_wrapper` began copying `about` onto `<m:math>`:
  /// Perl emits `about="#thm1"` there and Rust emitted nothing.
  ///
  /// An id that the ObjectDB knows becomes a real (possibly cross-page) URL via
  /// `generate_url`; an id it does not know still becomes a bare `#id` fragment,
  /// because — as Perl's comment puts it — "RDF 'id' need not be real, valid,
  /// ids!!!": an author may name a subject that is not a document node at all.
  ///
  /// Perl also re-runs `set_RDFa_prefixes` at the end. Not ported, and it cannot
  /// matter here: this pass only ever writes `about`/`resource` values that are
  /// absolute URLs or `#id` fragments, never prefixed CURIEs, so there is no new
  /// prefix to declare. (Prefix management itself already happens core-side, in
  /// `latexml_core::document::set_rdfa_prefixes`, as it does in Perl's
  /// `Core/Document.pm:366`.)
  fn fill_in_rdfa_refs(&mut self, doc: &mut PostDocument) {
    for key in ["about", "resource"] {
      // One query with `or`, as Perl has it — two queries concatenated would
      // visit a node carrying BOTH attributes twice and in the wrong order.
      let refs = doc.findnodes(&format!("//*[@{key}idref or @{key}labelref]"));
      for ref_node in &refs {
        let mut ref_mut = ref_node.clone();
        let idref_attr = format!("{key}idref");
        // Perl's `if (!$id)` and `if ($id)` are truth tests, so an empty
        // `aboutidref=""` counts as absent rather than resolving to `about="#"`.
        let mut id = ref_node
          .get_attribute(&idref_attr)
          .filter(|v| !v.is_empty());

        // A label reference resolves through the ObjectDB to an id, which is
        // written back so the `if let Some(id)` below treats both spellings
        // alike (Perl L379-387).
        if id.is_none()
          && let Some(label) = ref_node.get_attribute(&format!("{key}labelref"))
        {
          if let Some(entry) = self.db.lookup(&label)
            && let Some(resolved) = entry.get_string("id")
          {
            ref_mut.set_attribute(&idref_attr, resolved).ok();
            id = Some(resolved.to_string());
          }
          if id.is_none() {
            self.note_missing("warn", &format!("Target for {key} Label"), &label);
          }
        }

        // Never overwrite an `about`/`resource` the author gave outright.
        if let Some(ref id_str) = id
          && ref_mut.get_attribute(key).is_none()
        {
          let value = if self.db.lookup(&format!("ID:{id_str}")).is_some() {
            self.generate_url(doc, id_str)
          } else {
            Some(format!("#{id_str}"))
          };
          if let Some(value) = value {
            ref_mut.set_attribute(key, &value).ok();
          }
        }
      }
    }
  }

  /// Port of Perl `CrossRef::fill_in_bibrefs` (`CrossRef.pm` L486-493): every
  /// `<ltx:bibref>` is replaced by the citation
  /// [`make_bibcite`](Self::make_bibcite) builds for it — by nothing, when that
  /// is empty. An `<ltx:cite>` whose every bibref (at any depth) shows only numbers or labels
  /// gets the class `ltx_cite_numeric` (issue #857), which Perl drops with the bibref's `show`.
  /// A key-less citation keeps its notes and loses only its bare delimiters (OXIDIZED_DESIGN_DIVERGENCES #1216).
  fn fill_in_bibrefs(&mut self, doc: &mut PostDocument) {
    // A `FullEntry` copy of a bibliography entry brings the entry's own bibrefs (a crossref'd parent, a `\cite` in a
    // note), copied before they were filled: fill again until none is left. Bounded, for an entry that copies itself.
    for _ in 0..3 {
      let bibrefs = doc.findnodes("//ltx:bibref");
      if bibrefs.is_empty() {
        return;
      }
      let mut cites: HashMap<usize, (Node, bool)> = HashMap::default();
      let mut keyless_cites: Vec<(Node, [String; 2])> = Vec::new();
      for bibref in &bibrefs {
        let keyless = bibref
          .get_attribute("bibrefs")
          .unwrap_or_default()
          .split(',')
          .all(str::is_empty);
        let separators = bibref_separators(bibref);
        let (cite, numeric) = self.make_bibcite(doc, bibref);
        // The nearest `ltx:cite` ancestor: natbib `[super]` sets the bibref in a `<sup>` inside it.
        let mut ancestor = bibref.get_parent();
        while let Some(node) = ancestor.as_ref()
          && doc.get_qname(node).as_deref() != Some("ltx:cite")
        {
          ancestor = node.get_parent();
        }
        if let Some(parent) = ancestor {
          if keyless {
            keyless_cites.push((parent.clone(), separators));
          }
          cites
            .entry(parent.to_hashable())
            .or_insert((parent, true))
            .1 &= numeric;
        }
        doc.replace_node(bibref, &cite);
      }
      for (mut parent, _) in cites.into_values().filter(|(_, numeric)| *numeric) {
        PostDocument::add_class(&mut parent, "ltx_cite_numeric");
      }
      // A key-less citation left with only its delimiters (`\citep{}`'s "()") is emptied, so the stylesheet drops it.
      for (cite, separators) in keyless_cites {
        if !carries_a_note(&child_nodes_data(&cite), &separators) {
          for mut text in cite.get_child_nodes() {
            text.unlink_node();
          }
        }
      }
    }
    let left = doc.findnodes("//ltx:bibref").len();
    if left > 0 {
      Warn!(
        "unexpected",
        "bibref",
        "{left} citation(s) inside copied bibliography entries left unfilled (entries that print each other whole)"
      );
    }
  }

  /// Port of Perl `CrossRef::make_bibcite` (`CrossRef.pm` L495-644): the links
  /// to a bibref's keys, each labelled by the bibref's `show` pattern filled
  /// with that entry's bibliography data (see [`bibcite_show_walk`]). Every link
  /// carries the entry's title as its `title` (L530-539, L555-557): the
  /// tooltip naming the work behind a bare `[1]`. The flag says the citation
  /// shows only numbers or labels (`[1]`, `[Kho00]`, `[1, Section 7]`).
  fn make_bibcite(&mut self, doc: &PostDocument, bibref: &Node) -> (Vec<NodeData>, bool) {
    let keys_str = bibref.get_attribute("bibrefs").unwrap_or_default();
    let keys: Vec<&str> = keys_str.split(',').filter(|k| !k.is_empty()).collect();
    let preformatted = child_nodes_data(bibref);
    let mut show = bibref
      .get_attribute("show")
      .filter(|s| !s.is_empty())
      .unwrap_or_else(|| "refnum".to_string());
    if show == "none" && preformatted.is_empty() {
      show = "refnum".to_string();
    }
    // Perl CrossRef.pm:507-508: `\nocite`'s bibref (`show='nothing'`,
    // latex_constructs.pool.ltxml:4214) only marks its keys for the
    // bibliography stage; `make_bibcite` returns nothing for it, so the node
    // is replaced by nothing. Filling it in printed the keys — for
    // `\nocite{*}` a visible `*` as a missing citation plus its warning.
    if show == "nothing" {
      return (Vec::new(), false);
    }
    let [sep, yysep] = bibref_separators(bibref);
    // The `<ltx:bibrefphrase>`s that `phraseN` selects.
    let phrases = crate::document::element_children(bibref);
    // No key (`\citet[see][p.~2]{}`, 2405.17989): natbib's loop over the keys prints nothing, the notes stay
    // (natbib.sty \NAT@citex). Keep the phrases, in the show's order, when they carry a note; Perl's loop drops them.
    if keys.is_empty() {
      return (keyless_phrases(&show, &phrases, &[sep, yysep]), false);
    }
    // The lists to search, most-specific first. Perl CrossRef.pm L515 reads
    // `inlist || 'bibliography'` — an *exclusive* choice, which strands every
    // citation of a document that loads `bibunits`/`chapterbib` but keeps a
    // single main `\bibliography`: Perl's `\cite` stamps CITE_UNIT=bu0 onto the
    // bibref, while the bibitems register under the default `bibliography`
    // list, so the unit-only lookup never matches (witness 2303.06077: 93
    // bibitems, 93 dangling keys, 0 links). Ours stamps only inside a unit
    // (KNOWN_PERL_ERRORS #1223); a unit's cite with no unit bibliography
    // still needs this fallback.
    //
    // Perl's own Scan.pm L379-380 spells the intended chain — unit lists
    // PLUS the main one ("Citation specifies main 'bibliography', as well as
    // any specific others (eg. per chapter)") — and registers the reference
    // under both. We follow Scan's convention here so the two agree; the unit
    // list still wins, since the search breaks on the first list that yields
    // an id. OXIDIZED_DESIGN #59, KNOWN_PERL_ERRORS #50.
    let inlist = bibref.get_attribute("inlist").unwrap_or_default();
    let mut lists: Vec<&str> = inlist.split_whitespace().collect();
    if !lists.contains(&"bibliography") {
      lists.push("bibliography");
    }
    // Each key's bibitem id: from the first list that has it.
    let ids: Vec<Option<String>> = keys
      .iter()
      .map(|key| {
        lists.iter().find_map(|list| {
          self
            .db
            .lookup(&format!("BIBLABEL:{}:{}", list, key))
            .and_then(|be| be.get_string("id"))
            .map(String::from)
        })
      })
      .collect();
    // \NAT@force@numbers (natbib): a numeric `.bbl` — plain `\bibitem{key}`
    // with no `[author(year)]` label — forces numbers mode globally, so every
    // `\cite` prints the bracketed number `[N]`/`[N, M]` even when a numeric
    // `\bibliographystyle{unsrt}` sits AFTER the cites (witness arXiv:2308.06262
    // / html_feedback#62). Single-pass LaTeXML froze this bibref's author-year
    // `show`; Perl `CrossRef.pm:542` keeps it because its `|| $keytag` guard is
    // always satisfied, so both engines render the raw key. When natbib's frozen
    // show (its capitalized `Authors`/`Year` keywords) wants author-year yet
    // EVERY cited entry is numeric-only (has a number, no real author/year),
    // collapse to natbib's numeric form. SURPASS-PERL: OXIDIZED_DESIGN #123,
    // KNOWN_PERL_ERRORS #89.
    // A field citation's label form, for an entry without the field ([`field_label_show`]): no frozen author-year show.
    let field_label = field_label_show(&show, phrases.len());
    let show_wants_ay = (show.contains("Author") || show.contains("Year")) && field_label.is_none();
    // A textual numeric show keeps its brackets for an entry with not even a key tag to name it by
    // ([`nameless_numeric_show`]; natbib's `\bibitem[Knu84]{k}` is collapsed still).
    let nameless_form = nameless_numeric_show(&show).is_some();
    let names_and_year = show.contains("Author") && show.contains("Year");
    let force_numeric = show_wants_ay
      && !ids.is_empty()
      && ids.iter().all(|id| {
        let Some(id) = id else {
          return false;
        };
        match self.db.lookup(&format!("ID:{}", id)) {
          Some(e) => {
            let nonempty = |k: &str| {
              e.get_value(k)
                .is_some_and(|v| !v.to_string().trim().is_empty())
            };
            let nameless = !nonempty("authors") && !nonempty("fullauthors") && !nonempty("year");
            // (names of ours beside a style's label without any: `\citeauthor` prints them)
            let nameless_label = names_and_year && nonempty("namelesslabel");
            (nameless || nameless_label)
              && (nonempty("number") || nonempty("refnum"))
              && !(nameless_form && !nonempty("keytag"))
          },
          None => false,
        }
      });
    // Do the frozen author-year delimiters sit INSIDE the bibref (a Phrase
    // after Year — `\cite`/`\citet` carry their own `( )`) or as sibling text
    // (`\citep`, whose macro adds the parens outside the bibref)? Only bracket
    // our numeric group in the former case, else `\citep`'s parens double up.
    let internal_delims = show
      .find("Year")
      .is_some_and(|yp| show[yp + "Year".len()..].contains("Phrase"));

    let wants_fullentry = show.to_ascii_lowercase().contains("fullentry");
    // Collect all the data from the bibliography (L516-562).
    static SUFFIXED_YEAR: LazyLock<Regex> =
      LazyLock::new(|| Regex::new(r"^(\d\d\d\d)(\w)$").unwrap());
    let mut data: Vec<BibciteDatum> = Vec::new();
    for (key, id) in keys.iter().zip(ids) {
      let found = id.and_then(|id| {
        let entry = self.db.lookup(&format!("ID:{}", id))?;
        let val = |k: &str| entry.get_value(k).filter(|v| !matches!(v, Value::Null));
        let (authors, fauthors, keytag) = (val("authors"), val("fullauthors"), val("keytag"));
        let (year, typetag, title) = (val("year"), val("typetag"), val("title"));
        let titlestring = title
          .map(|t| {
            t.to_string()
              .split_whitespace()
              .collect::<Vec<_>>()
              .join(" ")
          })
          .filter(|s| !s.is_empty());
        let (rawyear, suffix) = year
          .and_then(|y| {
            let text = y.to_string();
            SUFFIXED_YEAR
              .captures(&text)
              .map(|c| (Some(c[1].to_string()), Some(c[2].to_string())))
          })
          .unwrap_or_default();
        // Disable the author-year format (L542) for an entry with nothing to
        // name it by. Perl's `$show` persists: the whole citation turns refnum.
        // A textual numeric citation (`Authors Phrase1NumberPhrase2`: biblatex's
        // numeric `\textcite`, natbib's numbers-mode `\citet`) instead keeps, for
        // that entry alone, its phrases around the number, as its style brackets
        // the number whatever the name: Perl's bare "2" for biblatex's "No Author
        // Misc [2]" (numeric.cbx:23-41, the labeltitle before the bracket) and
        // "2, 1" for natbib's "Smith [2], ano [1]" (plainnat's key-prefix label)
        // are "[2]" and "Smith [2], [1]" (OXIDIZED_DESIGN_DIVERGENCES #786).
        // Guards `perfect_kernel_batch78a::biblatex_numeric_textcite_without_author_keeps_its_brackets`,
        // `bibref_show::natbib_numbers_citet_merges_same_authors`.
        // A citation of a phrase alone names nothing of the entry's (`\b@<key>`'s label, natbib's `\citetalias`).
        let nameless = !(show == "none"
          || show.eq_ignore_ascii_case("phrase1")
          || show.eq_ignore_ascii_case("fullentry")
          || authors.is_some()
          || fauthors.is_some()
          || keytag.is_some());
        if nameless && nameless_numeric_show(&show).is_none() && field_label.is_none() {
          show = "refnum".to_string();
        }
        let mut attr = HashMap::default();
        attr.insert("idref".to_string(), id.clone());
        if let Some(title) = titlestring {
          attr.insert("title".to_string(), title);
        }
        // MakeBibliography's copy of the bibitem (it outlives a split page), else a `\bibitem`'s own node.
        let fullentry = if wants_fullentry {
          let dropped_year = val("droppedyear").map(Value::to_string);
          match val("fullentry") {
            Some(Value::Xml(bibitem)) => full_entry(bibitem, dropped_year.as_deref()),
            _ => doc
              .find_node_by_id(&id)
              .map(|bibitem| full_entry(bibitem, dropped_year.as_deref()))
              .unwrap_or_default(),
          }
        } else {
          Vec::new()
        };
        Some((id, BibciteDatum {
          key: key.to_string(),
          authors: trim_child_nodes(authors.or(fauthors).or(keytag)),
          fullauthors: trim_child_nodes(fauthors.or(authors).or(keytag)),
          authortext: authors
            .or(fauthors)
            .map(Value::to_string)
            .unwrap_or_default(),
          year: trim_child_nodes(year.or(typetag)),
          rawyear,
          suffix,
          // An entry its backend labelled has no number tag (make_bibliography.rs `given_label`): its label is what
          // its style brackets where a number would stand (biblatex.sty:8920 `\let\abx@field@labelnumber
          // \abx@field@shorthand`; alphabetic.cbx:14-21, :23-42 as numeric.cbx:18), so "Name [SH21]", not
          // "Name []" (arXiv 2202.12012, 1612.02057; OXIDIZED_DESIGN_DIVERGENCES #786).
          number: trim_child_nodes(val("number").or_else(|| val("refnum"))),
          refnum: trim_child_nodes(val("refnum")),
          title: trim_child_nodes(title.or(keytag)),
          fullentry,
          attr,
          missing: false,
          nameless,
        }))
      });
      match found {
        Some((id, mut datum)) => {
          if let Some(url) = self.generate_url(doc, &id) {
            datum.attr.insert("href".to_string(), url);
          }
          data.push(datum);
        },
        None => {
          self.note_missing("warn", "Entry for citation", key);
          data.push(BibciteDatum {
            key:         key.to_string(),
            authors:     Vec::new(),
            fullauthors: Vec::new(),
            authortext:  String::new(),
            year:        Vec::new(),
            rawyear:     None,
            suffix:      None,
            number:      Vec::new(),
            refnum:      vec![NodeData::Text(key.to_string())],
            title:       vec![NodeData::Text(key.to_string())],
            fullentry:   vec![NodeData::Text(key.to_string())],
            attr:        HashMap::from_iter([
              ("idref".to_string(), key.to_string()),
              ("title".to_string(), key.to_string()),
              ("class".to_string(), "ltx_missing_citation".to_string()),
            ]),
            missing:     true,
            nameless:    false,
          });
        },
      }
    }

    // The package's ordering (`ltx_cite_sort`/`ltx_cite_compress` on the bibref, sect11.rs `cite_order_class`): the
    // entries by number, those without one after them in their order (natbib.sty:1185-1200 `\NAT@sort@cites@`, its
    // `\NAT@nonsort@list`); a bare-number citation (`\citep`, `\cite`, a superscript one: natbib.sty:401 compresses
    // only in `\NAT@citexnum`'s parenthetical branch) joins a run of three or more consecutive numbers with an en dash,
    // a run of two with the separator (natbib.sty:401-421, cite.sty:272-297). KNOWN_PERL_ERRORS #1072.
    let order_classes = bibref.get_attribute("class").unwrap_or_default();
    let has_class = |name: &str| order_classes.split_whitespace().any(|c| c == name);
    // (cite.sty prints the keys with no number first, at once: cite.sty:225-230 `\@cite@gobbledump@now`,
    // `ltx_cite_unsorted_first`; natbib after them)
    // (cite.sty's sort numbers, `cite_sty_sort_key`, and its two kinds of run: consecutive numbers, 256 apart, or
    // consecutive suffixes of one number, 1 apart, cite.sty:266-297 `\@compress@cite`; natbib's whole numbers)
    let cite_sty = has_class("ltx_cite_unsorted_first");
    let sort_key = |datum: &BibciteDatum| {
      if cite_sty {
        datum.cite_sty_key()
      } else {
        datum.entry_number()
      }
    };
    let steps: &[u64] = if cite_sty { &[256, 1] } else { &[1] };
    if has_class("ltx_cite_sort") {
      let unsorted = if has_class("ltx_cite_unsorted_first") {
        0
      } else {
        2
      };
      data.sort_by_key(|datum| sort_key(datum).map_or((unsorted, 0), |n| (1, n)));
    }
    let bare_number = matches!(
      show.to_ascii_lowercase().as_str(),
      "number" | "refnum" | "super"
    );
    let joints = if has_class("ltx_cite_compress") && (force_numeric || bare_number) {
      compressed_joints(&data.iter().map(sort_key).collect::<Vec<_>>(), steps)
    } else {
      vec![CiteJoint::Separator; data.len()]
    };
    let mut refs: Vec<NodeData> = Vec::new();
    if force_numeric {
      // Numeric collapse (#123): each entry's number, joined with ", " (natbib
      // numbers mode), bracketed as a group ([1, 2]) unless `\citep`'s external
      // parens already enclose it.
      for (datum, joint) in data.iter().zip(&joints) {
        let label = [&datum.number, &datum.refnum]
          .into_iter()
          .find(|l| !l.is_empty())
          .cloned()
          .unwrap_or_else(|| vec![NodeData::Text(datum.key.clone())]);
        let item = vec![bib_ref(&datum.attr, label)];
        match joint {
          CiteJoint::Covered => {},
          CiteJoint::RangeEnd => append_range_end(&mut refs, item),
          CiteJoint::Separator => {
            if !refs.is_empty() {
              refs.push(NodeData::Text(", ".to_string()));
            }
            refs.extend(item);
          },
        }
      }
      if internal_delims && !refs.is_empty() {
        refs.insert(0, NodeData::Text("[".to_string()));
        refs.push(NodeData::Text("]".to_string()));
      }
      return (refs, true);
    }
    let lower = show.to_lowercase();
    let checkdups =
      lower.contains("author") && (lower.contains("year") || lower.contains("number"));
    let mut data: VecDeque<BibciteDatum> = data.into();
    // (a bare-number show absorbs no same-author entries, `checkdups`, so the joints stay aligned with the entries)
    let mut joints = joints.into_iter();
    let mut forms: Vec<Option<bool>> = Vec::new();
    while let Some(datum) = data.pop_front() {
      let joint = joints.next().unwrap_or(CiteJoint::Separator);
      if joint == CiteJoint::Covered {
        continue;
      }
      let nameless_show = match field_label {
        Some((role, label)) => datum.lacks(role).then(|| label.to_string()),
        None => datum
          .nameless
          .then(|| nameless_numeric_show(&show))
          .flatten(),
      };
      let (stuff, didref, numeric) = bibcite_show_walk(
        nameless_show.as_deref().unwrap_or(&show),
        &datum,
        &mut data,
        &preformatted,
        &phrases,
        &yysep,
        // Entries without names share no author label.
        checkdups && !datum.nameless,
      );
      forms.push(numeric);
      let item = if didref {
        stuff
      } else {
        vec![bib_ref(&datum.attr, stuff)]
      };
      if joint == CiteJoint::RangeEnd {
        append_range_end(&mut refs, item);
        continue;
      }
      if !refs.is_empty() {
        refs.push(NodeData::Text(sep.clone()));
        refs.push(NodeData::Text(" ".to_string()));
      }
      refs.extend(item);
    }
    let numeric = forms.contains(&Some(true)) && !forms.contains(&Some(false));
    (refs, numeric)
  }

  fn fill_in_mathlinks(&mut self, doc: &PostDocument) {
    for sym in &doc.findnodes("descendant::*[@decl_id or @meaning]") {
      let tag = doc.get_qname(sym).unwrap_or_default();
      if tag == "ltx:XMRef" || sym.has_attribute("href") {
        continue;
      }
      let entry_key = sym
        .get_attribute("decl_id")
        .map(|did| format!("DECLARATION:local:{}", did))
        .or_else(|| {
          sym
            .get_attribute("meaning")
            .map(|m| format!("DECLARATION:global:{}", m))
        });
      let parent_id = entry_key
        .as_ref()
        .and_then(|ek| self.db.lookup(ek))
        .and_then(|entry| entry.get_string("parent").map(String::from));
      if let Some(pid) = parent_id {
        if let Some(url) = self.generate_url(doc, &pid) {
          let mut sym_mut = sym.clone();
          sym_mut.set_attribute("href", &url).ok();
        }
      }
    }
  }

  /// Perl CrossRef.pm:64-76: the severities in the fixed order `error, warn, info`, the types of
  /// each sorted. The ids within a type are sorted too, where Perl's hash `keys` order is random,
  /// so the report does not follow the hash table's layout (det354 C1).
  fn report_missing(&self) {
    for severity in ["error", "warn", "info"] {
      let Some(types) = self.missing.get(severity) else {
        continue;
      };
      let mut type_names: Vec<&String> = types.keys().collect();
      type_names.sort_unstable();
      for ref_type in type_names {
        let mut keys: Vec<&str> = types[ref_type].keys().map(String::as_str).collect();
        keys.sort_unstable();
        let msg = format!("Missing {}: {}", ref_type, keys.join(","));
        // Perl CrossRef.pm L72-75: structured Error/Warn/Info with
        // class='expected', object='ids'. Use harness-friendly target.
        match severity {
          "error" => Error!("expected", "ids", "{}", msg),
          "warn" => Warn!("expected", "ids", "{}", msg),
          _ => Info!("expected", "ids", "{}", msg),
        }
      }
    }
  }
}

impl Processor for CrossRef {
  fn get_name(&self) -> &str { &self.name }

  fn to_process(&self, doc: &PostDocument) -> Vec<Node> {
    match doc.get_document_element() {
      Some(el) => vec![el],
      None => vec![],
    }
  }

  fn process(&mut self, mut doc: PostDocument, _nodes: Vec<Node>) -> ProcessResult {
    self.missing.clear();

    // Generate document title and add navigation
    let doc_title = self.generate_document_title(&doc);
    let navtoc = self.navigation_toc.clone();

    let mut nav = if navtoc.is_some() || doc_title.is_some() {
      match doc.findnode("//ltx:navigation") {
        Some(existing) => Some(existing),
        None => {
          if let Some(mut root) = doc.get_document_element() {
            doc.add_nodes(&mut root, &[NodeData::Element {
              tag:        "ltx:navigation".to_string(),
              attributes: None,
              children:   vec![],
            }]);
          }
          doc.findnode("//ltx:navigation")
        },
      }
    } else {
      None
    };
    if let Some(ref format) = navtoc
      && let Some(ref mut nav_node) = nav
    {
      // Perl CrossRef.pm L50: `['ltx:TOC', {format => $navtoc}]` — format
      // ONLY, no `scope`. `fill_in_tocs` then defaults scope to `current`, so
      // this TOC is built relative to THIS page's document element. On a split
      // document that yields a per-page navigation breadcrumb via
      // `gen_toc_context` (each page's own contents enclosed within its
      // ancestors + their siblings), rather than one identical global tree.
      doc.add_nodes(nav_node, &[NodeData::Element {
        tag:        "ltx:TOC".to_string(),
        attributes: Some(HashMap::from_iter([("format".to_string(), format.clone())])),
        children:   vec![],
      }]);
    }
    if let Some(ref title) = doc_title
      && let Some(ref mut nav_node) = nav
    {
      doc.add_nodes(nav_node, &[NodeData::Element {
        tag:        "ltx:title".to_string(),
        attributes: None,
        children:   vec![NodeData::Text(title.clone())],
      }]);
    }

    let authored_in_refs: HashSet<String> = doc
      .findnodes("//ltx:ref//*[@xml:id]")
      .iter()
      .filter_map(get_xml_id)
      .collect();
    self.fill_in_relations(&mut doc);
    self.fill_in_tocs(&mut doc);
    self.fill_in_frags(&doc);
    self.fill_in_glossaryrefs(&mut doc);
    self.fill_in_refs(&mut doc);
    self.settle_cref_conjunctions(&mut doc);
    self.settle_zcref_runs(&mut doc);
    self.fill_in_rdfa_refs(&mut doc);
    self.fill_in_bibrefs(&mut doc);
    self.fill_in_mathlinks(&doc);
    self.copy_resources(&doc);
    strip_ref_display_fragids(&doc, &authored_in_refs);
    self.report_missing();
    Ok(vec![doc])
  }
}

// ======================================================================
// Helpers

fn relative_url(target: &str, base: &str) -> String {
  if target == base {
    return ".".to_string();
  }
  let target_parts: Vec<&str> = target.split('/').collect();
  let base_parts: Vec<&str> = base.split('/').collect();
  let common = target_parts
    .iter()
    .zip(base_parts.iter())
    .take_while(|(a, b)| a == b)
    .count();
  let mut result = String::new();
  for _ in common..base_parts.len().saturating_sub(1) {
    result.push_str("../");
  }
  result.push_str(&target_parts[common..].join("/"));
  if result.is_empty() {
    ".".to_string()
  } else {
    result
  }
}

/// A key-less bibref's phrases in the order its `show` names them (`phrase0` the last, as in [`bibcite_show_walk`]), or
/// nothing when they hold only delimiters ([`carries_a_note`]).
fn keyless_phrases(show: &str, phrases: &[Node], separators: &[String]) -> Vec<NodeData> {
  static PHRASE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)phrase(\d)").unwrap());
  let stuff: Vec<NodeData> = PHRASE
    .captures_iter(show)
    .filter_map(|c| match c[1].parse::<usize>() {
      Ok(0) => phrases.last(),
      Ok(n) => phrases.get(n - 1),
      Err(_) => None,
    })
    .flat_map(child_nodes_data)
    .collect();
  if carries_a_note(&stuff, separators) {
    stuff
  } else {
    Vec::new()
  }
}

/// A bibref's `separator` and `yyseparator`, "," when absent or empty.
fn bibref_separators(bibref: &Node) -> [String; 2] {
  ["separator", "yyseparator"].map(|name| {
    bibref
      .get_attribute(name)
      .filter(|s| !s.is_empty())
      .unwrap_or_else(|| ",".to_string())
  })
}

/// Whether citation material holds more than its delimiters: an element, or a character other than a space, a bracket
/// or `,;` and the bibref's separators, so `\citep[][\S]{}`'s "§", "–" and "?" are notes, `\citep{}`'s "()" is not.
fn carries_a_note(nodes: &[NodeData], separators: &[String]) -> bool {
  if nodes.iter().any(|n| !matches!(n, NodeData::Text(_))) {
    return true;
  }
  let text = separators
    .iter()
    .map(|sep| sep.trim())
    .filter(|sep| !sep.is_empty())
    .fold(text_content(nodes), |text, sep| text.replace(sep, " "));
  text
    .chars()
    .any(|c| !c.is_whitespace() && !"()[]{}<>,;".contains(c))
}

fn text_content(nodes: &[NodeData]) -> String {
  nodes
    .iter()
    .map(|n| match n {
      NodeData::Text(s) => s.clone(),
      NodeData::Element { children, .. } => text_content(children),
      NodeData::XmlNode(n) => n.get_content(),
    })
    .collect::<Vec<_>>()
    .join("")
}

/// The `|`-separated alternatives of a ref's `show`, outside its `{…}` literals ([`CrossRef::generate_ref_aux`]).
fn show_alternatives(show: &str) -> Vec<&str> {
  let mut alternatives = Vec::new();
  let (mut depth, mut start) = (0usize, 0);
  for (at, c) in show.char_indices() {
    match c {
      '{' => depth += 1,
      '}' => depth = depth.saturating_sub(1),
      '|' if depth == 0 => {
        alternatives.push(&show[start..at]);
        start = at + 1;
      },
      _ => {},
    }
  }
  alternatives.push(&show[start..]);
  alternatives
}

/// How a citation's entry joins the one printed before it ([`CrossRef::make_bibcite`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CiteJoint {
  /// After the separator (the first entry: alone).
  Separator,
  /// Inside a compressed range: not printed.
  Covered,
  /// The last of a compressed range: after an en dash.
  RangeEnd,
}

/// The joints of a sorted citation's entries, by their numbers: each run of three or more consecutive numbers prints
/// its first and last joined by an en dash, natbib's `--` (natbib.sty:412-417) and cite.sty's `\citedash`
/// (cite.sty:288-290); a run of two keeps the separator, as both print "[1, 2]".
fn compressed_joints(numbers: &[Option<u64>], steps: &[u64]) -> Vec<CiteJoint> {
  let mut joints = vec![CiteJoint::Separator; numbers.len()];
  let follows = |at: usize, step: u64| matches!((numbers[at], numbers.get(at + 1).copied().flatten()), (Some(a), Some(b)) if b == a + step);
  let mut start = 0;
  while start < numbers.len() {
    let mut end = start;
    // (the run's step, the first its second number takes)
    if let Some(&step) = steps.iter().find(|&&step| follows(start, step)) {
      while end + 1 < numbers.len() && follows(end, step) {
        end += 1;
      }
    }
    if end >= start + 2 {
      joints[start + 1..end].fill(CiteJoint::Covered);
      joints[end] = CiteJoint::RangeEnd;
    }
    start = end + 1;
  }
  joints
}

/// Append the last entry of a compressed range after an en dash: inside the superscript the range's first entry
/// opened, for a superscript citation ("¹⁻³"), else as text.
fn append_range_end(refs: &mut Vec<NodeData>, mut item: Vec<NodeData>) {
  let is_sup = |node: &NodeData| matches!(node, NodeData::Element { tag, .. } if tag == "ltx:sup");
  if item.len() == 1
    && is_sup(&item[0])
    && let Some(NodeData::Element { children, .. }) = refs.last_mut().filter(|last| is_sup(last))
  {
    if let Some(NodeData::Element { children: inner, .. }) = item.pop() {
      children.push(NodeData::Text("\u{2013}".to_string()));
      children.extend(inner);
    }
    return;
  }
  refs.push(NodeData::Text("\u{2013}".to_string()));
  refs.extend(item);
}

/// A field citation's show — one role, `Year`, `Title`, `Authors` or `FullAuthors` — whose bibref carries the
/// citation's brackets as its two phrases (the biblatex binding's `\citeyear`, `\citetitle`, `\citefield` in a style
/// that is not author-year): the role and the label form `Phrase1NumberPhrase2`, which an
/// entry without that field shows ("[3]", the label citation) in place of Perl's bare number (CrossRef.pm:541) or of
/// nothing. `None` for any other bibref.
fn field_label_show(show: &str, phrases: usize) -> Option<(&'static str, &'static str)> {
  let role = match show.trim().to_ascii_lowercase().trim_end_matches('s') {
    "year" => "year",
    "title" => "title",
    "author" => "author",
    "fullauthor" => "fullauthor",
    _ => return None,
  };
  (phrases == 2).then_some((role, "Phrase1NumberPhrase2"))
}

/// The phrases-and-number part of a textual numeric `show` (`Authors Phrase1NumberPhrase2`, `FullAuthors …`): what
/// an entry with no name to print keeps of it ([`CrossRef::make_bibcite`]). `None` for any other form, which turns
/// the citation `refnum` as in Perl (CrossRef.pm:541).
fn nameless_numeric_show(show: &str) -> Option<String> {
  let lower = show.to_ascii_lowercase();
  let after_full = lower.strip_prefix("full").unwrap_or(&lower);
  let rest = after_full
    .strip_prefix("authors")
    .or_else(|| after_full.strip_prefix("author"))
    .map(|rest| show[show.len() - rest.len()..].trim_start())?;
  let rest_lower = rest.to_ascii_lowercase();
  (rest_lower.contains("number") && rest_lower.contains("phrase") && !rest_lower.contains("author"))
    .then(|| rest.to_string())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn relative_url_identical_paths_is_dot() {
    assert_eq!(relative_url("a/b.html", "a/b.html"), ".");
  }

  #[test]
  fn relative_url_same_dir() {
    // Both live under a/, so target becomes simply the sibling filename.
    assert_eq!(relative_url("a/other.html", "a/index.html"), "other.html");
  }

  #[test]
  fn relative_url_sibling_dir() {
    // From a/index.html to b/x.html: up once, then down.
    assert_eq!(relative_url("b/x.html", "a/index.html"), "../b/x.html");
  }

  #[test]
  fn relative_url_deeply_nested_base() {
    // Up past each intermediate dir of the base, then into the new path.
    assert_eq!(
      relative_url("top/sibling.html", "top/deep/nested/page.html"),
      "../../sibling.html"
    );
  }

  #[test]
  fn relative_url_same_prefix_different_file() {
    assert_eq!(
      relative_url("a/b/c/target.html", "a/b/c/source.html"),
      "target.html"
    );
  }

  #[test]
  fn ref_fallbacks_typerefnum_goes_to_refnum() {
    assert_eq!(ref_fallbacks("typerefnum"), &["refnum"]);
    assert_eq!(ref_fallbacks("creflabel"), &["refnum"]);
  }

  #[test]
  fn compressed_joints_join_runs_of_three() {
    use CiteJoint::{Covered as C, RangeEnd as R, Separator as S};
    let joints = |numbers: &[Option<u64>]| compressed_joints(numbers, &[1]);
    assert_eq!(joints(&[Some(1), Some(2), Some(3)]), [S, C, R]);
    assert_eq!(joints(&[Some(1), Some(2)]), [S, S]);
    assert_eq!(
      joints(&[
        Some(1),
        Some(2),
        Some(3),
        Some(5),
        Some(6),
        Some(7),
        Some(8)
      ]),
      [S, C, R, S, C, C, R]
    );
    assert_eq!(joints(&[Some(1), Some(2), None, Some(3)]), [S, S, S, S]);
  }

  #[test]
  fn cite_sty_sort_keys_and_runs() {
    use CiteJoint::{Covered as C, RangeEnd as R, Separator as S};
    // cite.sty:127-222: a number, `[prefix]number[suffix]`, number-separator-number; the rest unsortable
    assert_eq!(cite_sty_sort_key("7"), Some(7 * 256));
    assert_eq!(cite_sty_sort_key("2a"), Some(2 * 256 + 97));
    assert_eq!(cite_sty_sort_key("a2"), Some((97 * 16384 + 2) * 256));
    assert_eq!(cite_sty_sort_key("1.2"), Some((256 + 46) * 4096 + 2));
    assert_eq!(cite_sty_sort_key("Knu84"), None);
    assert_eq!(cite_sty_sort_key("2ab"), None);
    let mut labels = ["7", "2a", "1"];
    labels.sort_by_key(|label| cite_sty_sort_key(label));
    assert_eq!(labels, ["1", "2a", "7"]);
    // cite.sty:266-297: consecutive numbers (256 apart) or consecutive suffixes of one number (1 apart)
    let keys = |labels: &[&str]| {
      labels
        .iter()
        .map(|label| cite_sty_sort_key(label))
        .collect::<Vec<_>>()
    };
    assert_eq!(compressed_joints(&keys(&["1", "2", "3"]), &[256, 1]), [
      S, C, R
    ]);
    assert_eq!(compressed_joints(&keys(&["4a", "4b", "4c"]), &[256, 1]), [
      S, C, R
    ]);
    assert_eq!(compressed_joints(&keys(&["2a", "3", "4"]), &[256, 1]), [
      S, S, S
    ]);
  }

  #[test]
  fn ref_fallbacks_title_chain() {
    assert_eq!(ref_fallbacks("title"), &["toccaption"]);
    assert_eq!(ref_fallbacks("toctitle"), &["title", "toccaption"]);
    assert_eq!(ref_fallbacks("rawtoctitle"), &[
      "toctitle",
      "title",
      "toccaption"
    ]);
    assert_eq!(ref_fallbacks("rawtitle"), &["title", "toccaption"]);
  }

  #[test]
  fn ref_fallbacks_unknown_key_is_empty() {
    let empty: &[&str] = &[];
    assert_eq!(ref_fallbacks("nonexistent"), empty);
    assert_eq!(ref_fallbacks(""), empty);
  }

  #[test]
  fn text_content_flattens_text() {
    let nodes = vec![
      NodeData::Text("hello ".to_string()),
      NodeData::Text("world".to_string()),
    ];
    assert_eq!(text_content(&nodes), "hello world");
  }

  #[test]
  fn text_content_recurses_into_elements() {
    let nodes = vec![NodeData::Element {
      tag:        "span".to_string(),
      attributes: None,
      children:   vec![
        NodeData::Text("inner ".to_string()),
        NodeData::Text("text".to_string()),
      ],
    }];
    assert_eq!(text_content(&nodes), "inner text");
  }

  #[test]
  fn text_content_empty_list_is_empty_string() {
    assert_eq!(text_content(&[]), "");
  }

  #[test]
  fn text_content_mixed_text_and_nested_element() {
    let nodes = vec![
      NodeData::Text("outer ".to_string()),
      NodeData::Element {
        tag:        "em".to_string(),
        attributes: None,
        children:   vec![NodeData::Text("inner".to_string())],
      },
      NodeData::Text(" tail".to_string()),
    ];
    assert_eq!(text_content(&nodes), "outer inner tail");
  }

  // --- URL-style transform (Perl CrossRef::generateURL L656-663) -------------

  #[test]
  fn url_style_file_is_identity() {
    // `file` keeps the full path untouched, whatever it is.
    for url in ["a/b.html", "index.html", "sub/index.html", "index", ""] {
      assert_eq!(apply_url_style(url, UrlStyle::File, "html"), url);
    }
  }

  #[test]
  fn url_style_server_strips_trailing_index() {
    // At start → "./"; after a slash → keep the directory (with slash).
    assert_eq!(
      apply_url_style("index.html", UrlStyle::Server, "html"),
      "./"
    );
    assert_eq!(
      apply_url_style("dir/index.html", UrlStyle::Server, "html"),
      "dir/"
    );
    assert_eq!(
      apply_url_style("a/b/index.html", UrlStyle::Server, "html"),
      "a/b/"
    );
    // A non-index page is untouched.
    assert_eq!(
      apply_url_style("dir/page.html", UrlStyle::Server, "html"),
      "dir/page.html"
    );
    // Boundary: `index.html` NOT preceded by start-or-`/` must NOT be stripped
    // (Perl's `(^|\/)`); the old `ends_with` check wrongly mangled this.
    assert_eq!(
      apply_url_style("myindex.html", UrlStyle::Server, "html"),
      "myindex.html"
    );
  }

  #[test]
  fn url_style_negotiated_strips_extension_and_index() {
    // Extension goes; a plain page keeps its stem.
    assert_eq!(
      apply_url_style("dir/page.html", UrlStyle::Negotiated, "html"),
      "dir/page"
    );
    // Trailing `index` after the extension strip: at start → ""; after "/" → keep dir.
    assert_eq!(
      apply_url_style("index.html", UrlStyle::Negotiated, "html"),
      ""
    );
    assert_eq!(
      apply_url_style("dir/index.html", UrlStyle::Negotiated, "html"),
      "dir/"
    );
    // Boundary: a bare `index` NOT after start-or-`/` stays (Perl's `(^|\/)index$`).
    assert_eq!(
      apply_url_style("myindex.html", UrlStyle::Negotiated, "html"),
      "myindex"
    );
    // Honors a non-html extension.
    assert_eq!(
      apply_url_style("dir/index.xml", UrlStyle::Negotiated, "xml"),
      "dir/"
    );
  }
}
