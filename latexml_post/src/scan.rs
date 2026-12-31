//! Document structure scanning processor.
//!
//! Port of `LaTeXML::Post::Scan`.
//! Scans the document for structural elements (sections, figures, equations, etc.)
//! and records their IDs, labels, titles, and relationships in the ObjectDB.
//! This data is used by later processors (CrossRef, MakeIndex, etc.).

use latexml_core::common::xml::{XML_NS, name_is};
use libxml::{
  readonly::RoNode,
  tree::{Node, NodeType},
};
use rustc_hash::FxHashMap as HashMap;

use crate::{
  document::{LTX_NSURI, PostDocument, is_ltx},
  object_db::{Entry, ObjectDB, Value},
  processor::{ProcessResult, Processor},
};

/// Scan post-processor: collects structural information into ObjectDB.
///
/// Port of `LaTeXML::Post::Scan`.
pub struct Scan {
  name:             String,
  /// Reference to the shared ObjectDB.
  pub db:           ObjectDB,
  /// Root document id for the current scan.
  page_id:          Option<String>,
  /// Perl's `labelids`: fragment ids are taken from the element's first label (`--splitnaming=label*`).
  label_ids:        bool,
  /// Object-count threshold at which the next `Scan: DBStatus:` line is due —
  /// the line logs when the count PASSES a power of two, not per page. A
  /// per-page line (Perl's verbosity-gated `NoteProgressDetailed`) wrote
  /// 115k+ near-identical lines on a book-scale split; exponential backoff
  /// keeps the growth curve visible in ~20 lines (user directive 2026-08-03).
  db_status_due_at: usize,
  /// Whether the most recently scanned page contains a MakeIndex / glossary /
  /// nomenclature placeholder (`make_index::PLACEHOLDERS`). Recorded during
  /// Scan's own DOM walk so the driver avoids two redundant full-page XPath
  /// queries per page on large splits.
  page_needs_index: bool,
  /// Whether the most recently scanned page contains an `ltx:bibliography`.
  page_needs_bib:   bool,
  /// How many `ltx:MathFork`s and `ltx:Math`s the scan stands in. A page shows one half of a fork (which one is the
  /// stylesheet's choice) and gives a formula in the text of a formula no id: what is in them refers from outside them.
  fork_depth:       usize,
  math_depth:       usize,
}

/// Collected properties for a scanned element, ready for DB registration.
struct ScannedProps {
  /// Properties to register.
  props:  Vec<(String, Value)>,
  /// Labels to register separately.
  labels: Vec<String>,
  /// The xml:id of the scanned element.
  id:     Option<String>,
}

impl ScannedProps {
  fn push(&mut self, key: &str, val: Value) { self.props.push((key.to_string(), val)); }
}

impl Scan {
  pub fn new(db: ObjectDB) -> Self {
    Scan {
      name: "Scan".to_string(),
      db,
      page_id: None,
      label_ids: false,
      db_status_due_at: 1,
      page_needs_index: false,
      page_needs_bib: false,
      fork_depth: 0,
      math_depth: 0,
    }
  }

  /// Perl `Scan->new(labelids => …)`, set from `--splitnaming=label*` (`LaTeXML.pm` L462,
  /// `latexmlpost` L422).
  pub fn with_label_ids(mut self, label_ids: bool) -> Self {
    self.label_ids = label_ids;
    self
  }

  /// Placeholder flags observed during the most recent `process()` call:
  /// `(needs_index_or_glossary_or_nomenclature, needs_bibliography)`.
  pub fn last_page_placeholders(&self) -> (bool, bool) {
    (self.page_needs_index, self.page_needs_bib)
  }

  /// Recursively scan a node and its children.
  ///
  /// Port of `Scan::scan`.
  pub fn scan(&mut self, doc: &PostDocument, node: &Node, parent_id: Option<&str>) {
    if let Some(qname) = doc.get_qname(node) {
      self.dispatch(doc, node, &qname, parent_id);
    }
  }

  /// Dispatch to the appropriate handler based on tag name.
  fn dispatch(&mut self, doc: &PostDocument, node: &Node, tag: &str, parent_id: Option<&str>) {
    match tag {
      "ltx:document" | "ltx:part" | "ltx:chapter" | "ltx:section" | "ltx:appendix"
      | "ltx:subsection" | "ltx:subsubsection" | "ltx:paragraph" | "ltx:subparagraph"
      | "ltx:bibliography" | "ltx:index" | "ltx:glossary" | "ltx:theorem" | "ltx:proof" => {
        match tag {
          "ltx:bibliography" => self.page_needs_bib = true,
          "ltx:index" if !self.page_needs_index && !has_ltx_element_child(node, "indexlist") => {
            self.page_needs_index = true;
          },
          "ltx:glossary"
            if !self.page_needs_index && !has_ltx_element_child(node, "glossarylist") =>
          {
            self.page_needs_index = true;
          },
          _ => {},
        }
        self.section_handler(doc, node, tag, parent_id)
      },
      // arXiv-fork (Post/Scan.pm abstract_handler / ack_handler): register
      // abstract + acknowledgements as primary TOC-able entries whose title
      // comes from @name (or a default) since they carry no ltx:title.
      "ltx:abstract" => self.named_handler(doc, node, tag, parent_id, "Abstract"),
      "ltx:acknowledgements" => self.named_handler(doc, node, tag, parent_id, "Acknowledgements"),
      "ltx:table" | "ltx:figure" | "ltx:float" | "ltx:listing" => {
        self.captioned_handler(doc, node, tag, parent_id)
      },
      "ltx:equation" | "ltx:equationgroup" | "ltx:item" | "ltx:listingline" => {
        self.labelled_handler(doc, node, tag, parent_id)
      },
      "ltx:anchor" => self.anchor_handler(doc, node, tag, parent_id),
      // Math subtrees contain thousands of XMTok/XMApp/XMRef/XMWrap/XMDual
      // nodes with xml:ids that serve only local math-tree navigation —
      // they're not targets for cross-reference and do not need to appear
      // in the Scan ObjectDB. Register the outer Math element's id,
      // then skip descent. This drops Scan time on arXiv:0705.0790
      // from 11.4 s → <1 s (the 65K XM* nodes were dominating).
      //
      // Rust-side intentional divergence from Perl Scan.pm, which
      // descends blindly — but Perl doesn't emit xml:id on XM*
      // descendants in the first place, so its default_handler short-
      // circuits naturally. The ar5iv.sty preload in Rust populates
      // xml:id everywhere via _ID_counter__, making this skip necessary
      // for performance parity with Perl.
      "ltx:Math" => {
        let id = get_xml_id(node);
        if let Some(ref id_str) = id {
          let sp = self.collect_common(doc, node, tag, parent_id);
          let key = format!("ID:{}", id_str);
          self.register_scanned(&key, sp);
          self.add_as_child(id_str, parent_id);
        }
        // Pure-math XM* descendants are skipped; text subtrees (`ltx:XMText[*]`, `MTEXTIDDROP`) and bare targets
        // (`\hypertarget`; 2109.03678) are scanned. They refer from the formula, unless a page has no element of that
        // id: inside a fork (the row is the element, KPE #1705) and inside another formula.
        let outermost = self.fork_depth == 0 && self.math_depth == 0;
        let formula = id.as_deref().filter(|_| outermost);
        self.math_depth += 1;
        self.scan_math_inner(doc, node, formula.or(parent_id));
        self.math_depth -= 1;
      },
      "ltx:MathFork" => {
        self.fork_depth += 1;
        self.default_handler(doc, node, tag, parent_id);
        self.fork_depth -= 1;
      },
      "ltx:note" => self.note_handler(doc, node, tag, parent_id),
      "ltx:bibitem" => self.bibitem_handler(doc, node, parent_id),
      "ltx:bibentry" => {},
      "ltx:indexmark" => self.indexmark_handler(doc, node, parent_id),
      "ltx:glossaryentry" | "ltx:glossarydefinition" => {
        self.glossaryentry_handler(doc, node, tag, parent_id)
      },
      "ltx:ref" => self.ref_handler(doc, node, tag, parent_id),
      "ltx:bibref" => self.bibref_handler(doc, node, tag, parent_id),
      "ltx:glossaryref" => self.glossaryref_handler(doc, node, tag, parent_id),
      "ltx:navigation" | "ltx:rawhtml" => {},
      "ltx:rdf" => self.rdf_handler(node, parent_id),
      "ltx:declare" => self.declare_handler(doc, node, tag, parent_id),
      "ltx:description" => {
        if !self.page_needs_index
          && node
            .get_attribute("class")
            .is_some_and(|c| c.split(' ').any(|cls| cls == "ltx_nomenclature"))
          && !has_ltx_element_child(node, "item")
        {
          self.page_needs_index = true;
        }
        self.default_handler(doc, node, tag, parent_id)
      },
      _ => self.default_handler(doc, node, tag, parent_id),
    }
  }

  /// Scan all element children of a node.
  pub fn scan_children(&mut self, doc: &PostDocument, node: &Node, parent_id: Option<&str>) {
    let children = collect_element_children(node);
    for child in &children {
      self.scan(doc, child, parent_id);
    }
  }

  /// Scan what a formula holds that is not mathematics: an `ltx:XMText` with elements in it (`scan_children`) and an
  /// `ltx:anchor` with an id. The walk over its `XM*` nodes is read-only and linear (no XPath, whose node sets end at
  /// 10M), and stops at an inner `ltx:Math`, which has its own scan.
  fn scan_math_inner(&mut self, doc: &PostDocument, math_node: &Node, parent_id: Option<&str>) {
    let start = math_node.as_readonly();
    if start.is_null() {
      return;
    }
    let mut cur = start.get_first_child();
    while let Some(ro) = cur {
      let mut descend = ro.get_type() == Some(NodeType::ElementNode);
      if descend {
        let kind = ro.with_name(|name| {
          if name == "XMText" && is_ltx_ro(ro) {
            if has_element_child_ro(ro) { 1u8 } else { 2u8 }
          } else if name == "anchor" && is_ltx_ro(ro) && has_xml_id_ro(ro) {
            3u8
          } else if name == "Math" && is_ltx_ro(ro) {
            4u8
          } else {
            0u8
          }
        });
        match kind {
          1 => {
            let xmtext = doc.get_document().node_from_readonly(ro);
            self.scan_children(doc, &xmtext, parent_id);
            descend = false;
          },
          2 | 4 => {
            descend = false;
          },
          3 => {
            let anchor = doc.get_document().node_from_readonly(ro);
            self.anchor_handler(doc, &anchor, "ltx:anchor", parent_id);
            descend = false;
          },
          _ => {},
        }
      }
      if descend && let Some(child) = ro.get_first_child() {
        cur = Some(child);
        continue;
      }
      let mut last = ro;
      cur = loop {
        if let Some(next) = last.get_next_sibling() {
          break Some(next);
        }
        match last.get_parent() {
          Some(parent) if parent != start => last = parent,
          _ => break None,
        }
      };
    }
  }

  /// Compute the page ID for the current document.
  fn page_id(&self, doc: &PostDocument) -> Option<String> {
    self.page_id.clone().or_else(|| {
      doc
        .get_document_element()
        .and_then(|root| get_xml_id(&root))
    })
  }

  /// Compute the fragment ID for a node within its page: Perl `inPageID` (`Scan.pm` L171-194).
  /// With `labelids` a labelled node's id is its first label, relative to the page root's first
  /// label; a label is used as is (no NCName cleaning, no clash check — Perl the same).
  fn in_page_id(&self, doc: &PostDocument, node: &Node) -> Option<String> {
    let mut id = get_xml_id(node);
    let mut base_id = self.page_id(doc).unwrap_or_default();
    // Perl L176-185: label-based ids in the target document.
    if self.label_ids {
      if let Some(label) = first_label(node.get_attribute("labels").as_deref()) {
        id = Some(label);
        if let Some(base_label) = doc
          .get_document_element()
          .and_then(|root| first_label(root.get_attribute("labels").as_deref()))
        {
          base_id = base_label;
        }
      }
    }
    let id = id?;
    if id == base_id {
      None
    } else if !base_id.is_empty() {
      if let Some(rest) = id.strip_prefix(&base_id).and_then(|r| r.strip_prefix('.')) {
        Some(rest.to_string())
      } else {
        Some(id)
      }
    } else {
      Some(id)
    }
  }

  /// Build common properties for a scanned element WITHOUT mutating self.
  /// Labels and tag nodes are collected but not yet registered.
  fn collect_common(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
  ) -> ScannedProps {
    let id = get_xml_id(node);
    let labels_str = node.get_attribute("labels");
    let labels: Vec<String> = labels_str
      .map(|s| s.split_whitespace().map(String::from).collect())
      .unwrap_or_default();

    let mut sp = ScannedProps { props: Vec::new(), labels, id };

    sp.push("type", Value::from(tag));
    if let Some(ref id_str) = sp.id {
      sp.push("id", Value::from(id_str.as_str()));
    }
    if let Some(pid) = parent_id {
      sp.push("parent", Value::from(pid));
    }
    if !sp.labels.is_empty() {
      sp.push("labels", Value::from(sp.labels.clone()));
    }
    if let Some(loc) = doc.site_relative_destination() {
      sp.push("location", Value::from(loc));
    }
    if let Some(pageid) = self.page_id(doc) {
      sp.push("pageid", Value::from(pageid));
    }
    if sp.id.is_some() {
      if let Some(fragid) = self.in_page_id(doc, node) {
        sp.push("fragid", Value::from(fragid));
      }
    }

    // inlist
    if let Some(listnames) = node.get_attribute("inlist") {
      let mut inlist = HashMap::default();
      for name in listnames.split_whitespace() {
        inlist.insert(name.to_string(), Value::Bool(true));
      }
      sp.push("inlist", Value::Hash(inlist));
    }

    // tag nodes (refnum, typerefnum, etc.)
    let mut has_refnum = false;
    // Whether the `refnum` is the tag as shown (Scan.pm:267-268: no role), an itemize item's "•", an `\item[+]`'s
    // "+": the target set no number of its own, so a reference to it still seeks its parent's (OD #1267).
    let mut refnum_shown = false;
    for tagnode in child_tag_nodes(node) {
      let role = tagnode.get_attribute("role");
      let key = match &role {
        Some(role) if role.ends_with("refnum") => role.clone(),
        Some(role) => format!("tag:{}", role),
        // (a theorem's is its name and number: an unnumbered one has no number to refer to, so `\ref` prints its
        // section's, as LaTeX's `\@currentlabel` does; 1304.7952 "Lemma Lemma")
        None if matches!(tag, "ltx:theorem" | "ltx:proof") => "tag:name".to_string(),
        None => "refnum".to_string(),
      };
      if key == "refnum" {
        has_refnum = true;
        refnum_shown = role.is_none();
      }
      // Perl `Scan.pm` L269: the tag is stored as its `cleanNode` copy, which a reference deep-copies. A tag of text
      // alone is stored as that text (the same content, no copy); one with markup as its copy, so that a reference
      // prints a `\tag{$\mathrm{P_1}$}`'s math as math, "(P1)" where the flattened text read "( P 1 )" with the
      // formula's whitespace (2609.28438, 1905.03839, 2510.06152). Guard
      // `perfect_kernel_batch78j::cleveref_document_format_with_math_in_the_tag`.
      let value = if has_markup(&tagnode) {
        self.clean_node(doc, &tagnode)
      } else {
        Value::from(clean_text_content(&tagnode))
      };
      sp.push(&key, value);
    }
    // An itemize's item steps no counter whatever role its tag has (enumitem's `label=$\star$` is its `\the@itemi`, a
    // `refnum`, Perl enumitem.sty.ltxml:94-98), so `\ref` prints the enclosing number: it too keeps the walk (a
    // `\list` with `\usecounter` steps one, which this cannot see: row LISTCTRSYMREF).
    let in_itemize = || {
      matches!(tag, "ltx:item" | "ltx:inline-item")
        && node.get_parent().is_some_and(|list| {
          is_ltx(&list) && (name_is(&list, "itemize") || name_is(&list, "inline-itemize"))
        })
    };
    if has_refnum && (refnum_shown || in_itemize()) {
      sp.push("refnum:shown", Value::Bool(true));
    }

    // pdflatex parity (surpass-Perl): a `\label` placed at `\begin{eqnarray}` (or
    // on a `\nonumber` row) captures the equation counter value at that point.
    // LaTeX steps `equation` once at `\begin`, so `\@currentlabel` is "1" before
    // any `\nonumber` retraction, and `\ref` yields "1" — the number the group's
    // numbered row shows. LaTeXML binds the label to that unnumbered row, which
    // carries no refnum, so `\ref` fell through to the document title (shared bug
    // with Perl; witness arXiv 2308.06222 / html_feedback#94). When a *labelled*
    // equation row inside an `<ltx:equationgroup>` has no refnum of its own,
    // inherit it from the nearest numbered sibling — following-first (the counter
    // points at the next number to be shown), else preceding. Only the ObjectDB
    // entry gains the refnum; the row still shows no number in the document.
    if tag == "ltx:equation" && !sp.labels.is_empty() && !has_refnum {
      if let Some(inherited) = group_sibling_refnum(node) {
        sp.push("refnum", Value::from(inherited));
      }
    }

    sp
  }

  /// Register a ScannedProps into the DB, including labels.
  fn register_scanned(&mut self, db_key: &str, sp: ScannedProps) {
    // Register labels
    if let Some(ref id) = sp.id {
      for label in &sp.labels {
        self
          .db
          .register(label, vec![("id", Value::from(id.as_str()))]);
      }
    }
    // Register main entry
    let owned_props: Vec<(&str, Value)> = Vec::new();
    let entry = self.db.register(db_key, owned_props);
    for (k, v) in sp.props {
      entry.set_value(&k, v);
    }
  }

  /// Add an ID as a child of a parent entry.
  fn add_as_child(&mut self, id: &str, parent_id: Option<&str>) {
    add_as_child(&mut self.db, id, parent_id);
  }

  // ======================================================================
  // Handlers

  fn default_handler(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
  ) {
    // Mirror Perl Scan.pm default_handler (L272-283): only build ScannedProps
    // when the node actually carries an xml:id. For typical papers with large
    // <Math> subtrees, the XMTok/XMApp/XMRef/XMWrap/XMDual descendants have
    // no id and `collect_common`'s attribute fetches + labels parsing are
    // pure waste. arXiv:0705.0790 has 65K nodes (37K XMTok alone) and only
    // ~1K carry ids — skipping collect_common on the other 64K drops Scan
    // from 11.4 s → sub-second on that paper.
    let id = get_xml_id(node);
    if let Some(ref id_str) = id {
      let sp = self.collect_common(doc, node, tag, parent_id);
      let key = format!("ID:{}", id_str);
      self.register_scanned(&key, sp);
      // Keep the ID entry addressable for refs/URLs, but do not add generic
      // layout/math/text nodes to section children. TOCs only need primary
      // structural children, and adding tens of thousands of table cells here
      // turns Scan into quadratic duplicate checking.
    }
    // (a cell of a fork's branch has an id and the page's cell has none: `fork_depth`)
    let own = id.as_deref().filter(|_| self.fork_depth == 0);
    self.scan_children(doc, node, own.or(parent_id));
  }

  /// Port of Perl `Scan::cleanNode` (`Scan.pm` L206-214) for an object stored
  /// as a node: copy `node` into the ObjectDB, then remove every
  /// `.//ltx:indexmark` from the copy. An `\index` or `\glossary` mark is an
  /// entry for its list, not text of the title that carries it; left in, its
  /// phrase reaches the section's `title=` tooltip ("1 Title isec").
  ///
  /// `adopt_xml`, not a bare handle: the stored node must outlive this page's
  /// DOM (freed per-page under streaming). A failed copy degrades to the
  /// flattened text of `node`, which leaves the marks out too — a poorer TOC
  /// entry, never a dangling one. Guard
  /// `doc_changes_index::index_marks_stay_out_of_stored_titles_and_captions`.
  fn clean_node(&mut self, doc: &PostDocument, node: &Node) -> Value {
    // Most titles carry no mark: ask the source first, so their copies are
    // not walked.
    let has_marks = doc.findnode_at(".//ltx:indexmark", node).is_some();
    match self.db.adopt_xml(node) {
      Some(Value::Xml(copy)) => {
        if has_marks {
          let mut marks = Vec::new();
          collect_indexmarks(&copy, &mut marks);
          for mark in marks {
            mark.free_subtree();
          }
        }
        Value::Xml(copy)
      },
      Some(other) => other,
      None => Value::from(title_text_content(doc, node).as_str()),
    }
  }

  fn section_handler(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
  ) {
    let mut sp = self.collect_common(doc, node, tag, parent_id);
    let id = sp.id.clone();
    if let Some(ref id_str) = id {
      sp.push("primary", Value::Bool(true));
      sp.push("children", Value::List(Vec::new()));
      // Store the title/toctitle NODES (not flattened text), mirroring Perl
      // Scan (`$$entry{title} = $node`). CrossRef later deep-clones them into
      // `<ltx:ref>` content via `prepRefText`, so math/markup in a section
      // title survives into the table of contents (issue #356). The string
      // form used for the page `<title>`/tooltip is derived on demand via
      // `title_text_content` in CrossRef::generate_title.
      // Both are cleaned first (Perl `cleanNode`, `Scan.pm` L290-291; see
      // `clean_node`), so an `\index`/`\glossary` mark in the title stays out
      // of the tooltip.
      if let Some(title_node) = doc.findnode_at("ltx:title", node) {
        let value = self.clean_node(doc, &title_node);
        sp.push("title", value);
      }
      if let Some(toctitle_node) = doc.findnode_at("ltx:toctitle", node) {
        let value = self.clean_node(doc, &toctitle_node);
        sp.push("toctitle", value);
      }
      if let Some(stub) = node.get_attribute("stub") {
        sp.push("stub", Value::from(stub));
      }
      let key = format!("ID:{}", id_str);
      self.register_scanned(&key, sp);
      self.add_as_child(id_str, parent_id);
    }
    let effective_id = id.as_deref().or(parent_id);
    self.scan_children(doc, node, effective_id);
  }

  /// arXiv-fork Scan.pm `abstract_handler`/`ack_handler` (one body, two
  /// defaults): register the element as a primary entry titled from its
  /// `name` attribute (set by the frontmatter machinery, e.g. "Abstract" /
  /// "Acknowledgments") or the given default. Unlike the fork we still
  /// scan children, so labels/ids inside the abstract keep registering
  /// (the fork's handlers skip descent — an apparent oversight there).
  fn named_handler(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
    default_name: &str,
  ) {
    let mut sp = self.collect_common(doc, node, tag, parent_id);
    let id = sp.id.clone();
    if let Some(ref id_str) = id {
      // (a block without a printed heading has its name in `aria:label`)
      let name = node
        .get_attribute("name")
        .or_else(|| node.get_attribute_ns("label", "http://www.w3.org/ns/wai-aria"))
        .unwrap_or_else(|| default_name.to_string());
      sp.push("primary", Value::Bool(true));
      sp.push("children", Value::List(Vec::new()));
      sp.push("title", Value::from(name.as_str()));
      sp.push("toctitle", Value::from(name.as_str()));
      let key = format!("ID:{}", id_str);
      self.register_scanned(&key, sp);
      self.add_as_child(id_str, parent_id);
    }
    let effective_id = id.as_deref().or(parent_id);
    self.scan_children(doc, node, effective_id);
  }

  fn captioned_handler(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
  ) {
    let mut sp = self.collect_common(doc, node, tag, parent_id);
    let id = sp.id.clone();
    if let Some(ref id_str) = id {
      if let Some(role) = node.get_attribute("role") {
        sp.push("role", Value::from(role));
      }
      let caption = doc
        .findnode_at("child::ltx:caption", node)
        .or_else(|| doc.findnode_at("descendant::ltx:caption", node));
      // Perl `Scan.pm` L311-314 stores the `cleanNode` copies: the list-of-figures entry keeps the caption's math,
      // citations and tag (`fill_in_bibrefs` fills a copied bibref), and an index mark stays out.
      if let Some(ref cap) = caption {
        let value = self.clean_node(doc, cap);
        sp.push("caption", value);
      }
      let toccaption = doc
        .findnode_at("child::ltx:toccaption", node)
        .or_else(|| doc.findnode_at("descendant::ltx:toccaption", node));
      if let Some(ref tc) = toccaption {
        let value = self.clean_node(doc, tc);
        sp.push("toccaption", value);
      }
      let key = format!("ID:{}", id_str);
      self.register_scanned(&key, sp);
      self.add_as_child(id_str, parent_id);
    }
    let effective_id = id.as_deref().or(parent_id);
    self.scan_children(doc, node, effective_id);
  }

  fn labelled_handler(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
  ) {
    let mut sp = self.collect_common(doc, node, tag, parent_id);
    let id = sp.id.clone();
    if let Some(ref id_str) = id {
      if let Some(role) = node.get_attribute("role") {
        sp.push("role", Value::from(role));
      }
      let key = format!("ID:{}", id_str);
      self.register_scanned(&key, sp);
      self.add_as_child(id_str, parent_id);
    }
    let effective_id = id.as_deref().or(parent_id);
    self.scan_children(doc, node, effective_id);
  }

  fn anchor_handler(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
  ) {
    let mut sp = self.collect_common(doc, node, tag, parent_id);
    let id = sp.id.clone();
    if let Some(ref id_str) = id {
      // Perl `Scan.pm` L353: the title is the `cleanNode` copy of the anchor.
      sp.push("title", Value::from(clean_text_content(node)));
      let key = format!("ID:{}", id_str);
      self.register_scanned(&key, sp);
      self.add_as_child(id_str, parent_id);
    }
    let effective_id = id.as_deref().or(parent_id);
    self.scan_children(doc, node, effective_id);
  }

  fn note_handler(&mut self, doc: &PostDocument, node: &Node, tag: &str, parent_id: Option<&str>) {
    let mut sp = self.collect_common(doc, node, tag, parent_id);
    let id = sp.id.clone();
    if let Some(ref id_str) = id {
      if let Some(role) = node.get_attribute("role") {
        sp.push("role", Value::from(role));
      }
      // Store note text content, not XML node reference (avoids dangling refs).
      // Perl `Scan.pm` L336-337: the `cleanNode` copy, less its `ltx:tags`
      // (`removeChild`, so only a child `ltx:tags` goes).
      let mut note = String::new();
      let mut child = node.get_first_child();
      while let Some(c) = child {
        if !(is_ltx(&c) && name_is(&c, "tags")) {
          note.push_str(&clean_text_content(&c));
        }
        child = c.get_next_sibling();
      }
      sp.push("note", Value::from(note));
      let key = format!("ID:{}", id_str);
      self.register_scanned(&key, sp);
      self.add_as_child(id_str, parent_id);
    }
    let effective_id = id.as_deref().or(parent_id);
    self.scan_children(doc, node, effective_id);
  }

  fn bibitem_handler(&mut self, doc: &PostDocument, node: &Node, parent_id: Option<&str>) {
    let id = match get_xml_id(node) {
      Some(id) => id,
      None => {
        self.scan_children(doc, node, parent_id);
        return;
      },
    };

    let key = node.get_attribute("key");
    let bib = doc.findnode_at("ancestor-or-self::ltx:bibliography", node);
    let lists_str = bib
      .and_then(|b| b.get_attribute("lists"))
      .unwrap_or_else(|| "bibliography".to_string());

    // Register BIBLABEL entries
    if let Some(ref bibkey) = key {
      for list in lists_str.split_whitespace() {
        let label_key = format!("BIBLABEL:{}:{}", list, bibkey);
        self
          .db
          .register(&label_key, vec![("id", Value::from(id.as_str()))]);
      }
    }

    // Build props for bibitem
    let mut props: Vec<(String, Value)> = Vec::new();
    props.push(("id".to_string(), Value::from(id.as_str())));
    props.push(("type".to_string(), Value::from("ltx:bibitem")));
    if let Some(pid) = parent_id {
      props.push(("parent".to_string(), Value::from(pid)));
    }
    if let Some(ref k) = key {
      props.push(("bibkey".to_string(), Value::from(k.as_str())));
    }
    if let Some(loc) = doc.site_relative_destination() {
      props.push(("location".to_string(), Value::from(loc)));
    }
    if let Some(pageid) = self.page_id(doc) {
      props.push(("pageid".to_string(), Value::from(pageid)));
    }
    if let Some(fragid) = self.in_page_id(doc, node) {
      props.push(("fragid".to_string(), Value::from(fragid)));
    }

    props.extend(bibitem_tag_props(doc, node));

    let db_key = format!("ID:{}", id);
    let entry = self.db.register(&db_key, vec![]);
    for (k, v) in props {
      entry.set_value(&k, v);
    }

    self.scan_children(doc, node, Some(&id));
  }

  fn ref_handler(&mut self, doc: &PostDocument, node: &Node, tag: &str, parent_id: Option<&str>) {
    if let Some(label) = node.get_attribute("labelref") {
      let in_toc = !doc
        .findnodes_at(
          "ancestor::ltx:tocentry | ancestor::ltx:bibblock[contains(@class,'ltx_bib_cited')]",
          Some(node),
        )
        .is_empty();
      if !in_toc {
        self.db.register(&label, vec![]);
        let place = referrer_place(node, parent_id, &|twin| {
          twin.get_attribute("labelref").as_deref() == Some(label.as_str())
        });
        if let Some(pid) = place.as_deref() {
          if let Some(entry) = self.db.lookup_mut(&label) {
            entry.note_association(&["referrers", pid]);
          }
        }
      }
    }
    self.default_handler(doc, node, tag, parent_id);
  }

  fn bibref_handler(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
  ) {
    let in_cited = !doc
      .findnodes_at(
        "ancestor::ltx:bibblock[contains(@class,'ltx_bib_cited')]",
        Some(node),
      )
      .is_empty();
    if !in_cited {
      // A citation that prints its entry whole (show `FullEntry`, biblatex's `\fullcite`): MakeBibliography keeps a
      // copy of every entry for it (`FULLENTRY` marks the document set, whatever page cites).
      if node
        .get_attribute("show")
        .is_some_and(|show| show.to_ascii_lowercase().contains("fullentry"))
      {
        self.db.register("FULLENTRY", vec![]);
      }
      if let Some(keys) = node.get_attribute("bibrefs") {
        let inlist = node.get_attribute("inlist").unwrap_or_default();
        let mut lists: Vec<&str> = inlist.split_whitespace().collect();
        lists.push("bibliography");
        for bibkey in keys.split(',').filter(|k| !k.is_empty()) {
          let label_keys: Vec<String> = lists
            .iter()
            .map(|list| format!("BIBLABEL:{}:{}", list, bibkey))
            .collect();
          for label_key in &label_keys {
            self.db.register(label_key, vec![]);
          }
          let place = referrer_place(node, parent_id, &|twin| {
            twin
              .get_attribute("bibrefs")
              .is_some_and(|keys| keys.split(',').any(|key| key == bibkey))
          });
          let Some(pid) = place.as_deref() else {
            continue;
          };
          // `\nocite` (`show="nothing"`, no citing command on its `ltx:cite`) asks for the entry and cites it nowhere:
          // its place is noted one level deeper, which a citation from the same place overrides, and `MakeBibliography`
          // lists no "Cited by" for it.
          let uncited = node.get_attribute("show").as_deref() == Some("nothing")
            && !node
              .get_parent()
              .and_then(|cite| cite.get_attribute("class"))
              .is_some_and(|class| class.contains("ltx_citemacro_"));
          for label_key in &label_keys {
            if let Some(entry) = self.db.lookup_mut(label_key) {
              if uncited {
                entry.note_association(&["referrers", pid, "nothing"]);
              } else {
                entry.note_association(&["referrers", pid]);
              }
            }
          }
        }
      }
    }
    self.default_handler(doc, node, tag, parent_id);
  }

  fn glossaryref_handler(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
  ) {
    if let (Some(k), Some(l)) = (node.get_attribute("key"), node.get_attribute("inlist")) {
      let gkey = format!("GLOSSARY:{}:{}", l, k);
      self.db.register(&gkey, vec![]);
      let place = referrer_place(node, parent_id, &|twin| {
        twin.get_attribute("key").as_deref() == Some(k.as_str())
          && twin.get_attribute("inlist").as_deref() == Some(l.as_str())
      });
      if let Some(pid) = place.as_deref() {
        if let Some(entry) = self.db.lookup_mut(&gkey) {
          entry.note_association(&["referrers", pid]);
        }
      }
    }
    self.default_handler(doc, node, tag, parent_id);
  }

  fn indexmark_handler(&mut self, doc: &PostDocument, node: &Node, parent_id: Option<&str>) {
    let phrases = doc.findnodes_at("ltx:indexphrase", Some(node));
    let see_also = doc.findnodes_at("ltx:indexsee", Some(node));

    let key_parts: Vec<String> = phrases
      .iter()
      .filter_map(|p| p.get_attribute("key"))
      .collect();

    let inlist = node.get_attribute("inlist").map(|listnames| {
      let mut h = HashMap::default();
      for name in listnames.split_whitespace() {
        h.insert(name.to_string(), Value::Bool(true));
      }
      Value::Hash(h)
    });
    // One entry per list the mark is in, as the `GLOSSARY:<list>:<key>`
    // entries are: `\glossary`'s `glo` marks must neither merge into nor
    // leak out of the `idx` index. Perl (Scan.pm:409-414) registers ONE
    // `INDEX:<keys>` entry per phrase sequence and keeps the first mark's
    // `inlist`, so a second list's mark with the same phrases joined the first.
    let lists: Vec<String> = node
      .get_attribute("inlist")
      .map(|names| names.split_whitespace().map(str::to_string).collect())
      .filter(|names: &Vec<String>| !names.is_empty())
      .unwrap_or_else(|| vec![crate::make_index::DEFAULT_INDEX_LIST.to_string()]);
    for list in &lists {
      let key = crate::make_index::index_db_key(list, &key_parts);
      self.register_indexmark(&key, &phrases, &see_also, inlist.clone(), node, parent_id);
    }
  }

  /// Record one `ltx:indexmark` under its list's `INDEX` key: the phrases
  /// on first sight, then either its see-also phrases or its referrer.
  fn register_indexmark(
    &mut self,
    key: &str,
    phrases: &[Node],
    see_also: &[Node],
    inlist: Option<Value>,
    node: &Node,
    parent_id: Option<&str>,
  ) {
    if !self.db.lookup(key).is_some_and(Entry::is_own) {
      // Perl registers `phrases => [@phrases]` — the ltx:indexphrase
      // NODES — so MakeIndex can key the tree off their `key`
      // attributes and re-render the phrases with their markup
      // (math inside an index phrase survives into the index).
      // Adopted BEFORE `register` borrows the entry: `adopt_xml` needs the
      // DB itself, and the copies must outlive this page's DOM anyway. A
      // failed copy degrades to the phrase's flattened text.
      let adopted: Vec<Value> = phrases
        .iter()
        .map(|n| {
          self
            .db
            .adopt_xml(n)
            .unwrap_or_else(|| Value::from(n.get_content().as_str()))
        })
        .collect();
      let mut props = vec![("phrases", Value::List(adopted))];
      if let Some(il) = inlist {
        props.push(("inlist", il));
      }
      self.db.register(key, props);
    }

    if !see_also.is_empty() {
      // Store the ltx:indexsee NODES (not their flattened text): MakeIndex
      // needs the `name` attribute ("see"/"see also") and the phrase's inline
      // markup to render the cross-reference. Adopted for the same
      // lifetime reason as the phrases above.
      let nodes: Vec<Value> = see_also
        .iter()
        .map(|n| {
          self
            .db
            .adopt_xml(n)
            .unwrap_or_else(|| Value::from(n.get_content().as_str()))
        })
        .collect();
      if let Some(entry) = self.db.lookup_mut(key) {
        entry.push_new("see_also", nodes);
      }
    } else if let Some(pid) = parent_id {
      let style = node
        .get_attribute("style")
        .unwrap_or_else(|| "normal".to_string());
      if let Some(entry) = self.db.lookup_mut(key) {
        entry.note_association(&["referrers", pid, &style]);
      }
    }
  }

  fn glossaryentry_handler(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
  ) {
    let id = if tag == "ltx:glossaryentry" {
      get_xml_id(node)
    } else {
      None
    };
    let lists = node.get_attribute("inlist").unwrap_or_else(|| {
      doc
        .findnode_at(
          "ancestor::ltx:glossarylist[@lists] | ancestor::ltx:glossary[@lists]",
          node,
        )
        .and_then(|p| p.get_attribute("lists"))
        .unwrap_or_else(|| "glossary".to_string())
    });
    let key = node.get_attribute("key").unwrap_or_default();
    let phrases = doc.findnodes_at("ltx:glossaryphrase", Some(node));

    for list in lists.split_whitespace() {
      let gkey = format!("GLOSSARY:{}:{}", list, key);
      // Perl Scan.pm:442 stores each phrase NODE, so MakeIndex and CrossRef
      // re-render it with its markup: a nomenclature symbol is math, and its
      // flattened text content (the XMath token text) is not the symbol.
      // Adopted before `register` borrows the entry (as the index phrases
      // above); a failed copy degrades to the flattened text.
      let values: Vec<(String, Value)> = phrases
        .iter()
        .map(|phrase| {
          let role = phrase
            .get_attribute("role")
            .unwrap_or_else(|| "label".to_string());
          let value = self
            .db
            .adopt_xml(phrase)
            .unwrap_or_else(|| Value::from(phrase.get_content()));
          (format!("phrase:{role}"), value)
        })
        .collect();
      let entry = self.db.register(&gkey, vec![]);
      for (prop_key, value) in values {
        entry.set_value(&prop_key, value);
      }
      if let Some(ref id_str) = id {
        entry.set_value("id", Value::from(id_str.as_str()));
      }
    }

    if let Some(ref id_str) = id {
      let sp = self.collect_common(doc, node, tag, parent_id);
      let db_key = format!("ID:{}", id_str);
      self.register_scanned(&db_key, sp);
    }
    let effective_id = id.as_deref().or(parent_id);
    self.scan_children(doc, node, effective_id);
  }

  fn rdf_handler(&mut self, node: &Node, parent_id: Option<&str>) {
    let mut id = node.get_attribute("about");
    if let Some(ref about) = id {
      if let Some(stripped) = about.strip_prefix('#') {
        id = Some(stripped.to_string());
      }
    }
    let id = id.or_else(|| parent_id.map(String::from));
    let property = node.get_attribute("property");
    let value = node
      .get_attribute("resource")
      .or_else(|| node.get_attribute("content"));

    if let (Some(prop), Some(val), Some(id_str)) = (property, value, id) {
      let db_key = format!("ID:{}", id_str);
      let entry = self.db.register(&db_key, vec![]);
      entry.set_value(&prop, Value::from(val));
    }
  }

  fn declare_handler(
    &mut self,
    doc: &PostDocument,
    node: &Node,
    tag: &str,
    parent_id: Option<&str>,
  ) {
    let decl_type = node.get_attribute("type");
    let sort = node.get_attribute("sortkey");
    let decl_id = get_xml_id(node);
    let definiens = node.get_attribute("definiens");

    // Perl `Scan.pm` L503-504: the term and the description are `cleanNode`
    // copies, so the definiens search below skips a mark's tokens.
    let term = doc.findnode_at("child::ltx:tags/ltx:tag[@role='term']", node);
    let description = doc.findnode_at("child::ltx:text", node);

    if decl_type.as_deref() == Some("definition") {
      let mut def = definiens.clone();
      if def.is_none() {
        if let Some(ref term_node) = term {
          let syms: Vec<Node> = doc
            .findnodes_at("descendant-or-self::ltx:XMTok[@meaning]", Some(term_node))
            .into_iter()
            .filter(|sym| !in_indexmark_below(sym, term_node))
            .collect();
          let mut non_rel = Vec::new();
          let mut rel = Vec::new();
          for sym in &syms {
            let meaning = sym.get_attribute("meaning").unwrap_or_default();
            if meaning.starts_with("delimited-") {
              continue;
            }
            if sym.with_attribute(c"role", |v| v == "RELOP") == Some(true) {
              rel.push(meaning);
            } else {
              non_rel.push(meaning);
            }
          }
          non_rel.extend(rel);
          def = non_rel.into_iter().next();
        }
      }
      if let Some(ref def_name) = def {
        let dkey = format!("DECLARATION:global:{}", def_name);
        let mut sp = self.collect_common(doc, node, tag, parent_id);
        if let Some(ref desc) = description {
          sp.push("description", Value::from(clean_text_content(desc)));
        }
        self.register_scanned(&dkey, sp);
      }
    } else if decl_type.is_none() && parent_id.is_some() {
      if let Some(ref did) = decl_id {
        let has_content =
          description.is_some() || doc.findnode_at("ltx:tags/ltx:tag", node).is_some();
        if has_content {
          let dkey = format!("DECLARATION:local:{}", did);
          let mut sp = self.collect_common(doc, node, tag, parent_id);
          if let Some(ref desc) = description {
            sp.push("description", Value::from(clean_text_content(desc)));
          }
          self.register_scanned(&dkey, sp);
        }
      }
    }

    if let Some(ref sk) = sort {
      let name = definiens.as_deref().or(decl_id.as_deref()).unwrap_or(sk);
      let nkey = format!("NOTATION:{}", name);
      let mut sp = self.collect_common(doc, node, tag, parent_id);
      sp.push("sortkey", Value::from(sk.as_str()));
      if let Some(ref desc) = description {
        sp.push("description", Value::from(clean_text_content(desc)));
      }
      self.register_scanned(&nkey, sp);
    }
  }
}

/// The id of a page's root, `Document` where it has none (Scan.pm:73-92).
pub fn name_root(root: &Node) -> String {
  get_xml_id(root).unwrap_or_else(|| {
    let mut root_mut = root.clone();
    root_mut.set_attribute("xml:id", "Document").ok();
    "Document".to_string()
  })
}

/// Add an ID as a child of a parent entry, the nearest that has children (Perl `addAsChild`).
pub(crate) fn add_as_child(db: &mut ObjectDB, id: &str, parent_id: Option<&str>) {
  let mut current_parent = parent_id.map(String::from);
  while let Some(ref pid) = current_parent {
    let key = format!("ID:{}", pid);
    let has_children = db
      .lookup(&key)
      .map(|e| e.has_value("children"))
      .unwrap_or(false);
    if has_children {
      if let Some(entry_mut) = db.lookup_mut(&key) {
        entry_mut.push_new("children", vec![Value::from(id)]);
      }
      return;
    }
    let parent = db
      .lookup(&key)
      .and_then(|e| e.get_string("parent").map(String::from));
    current_parent = parent;
  }
}

/// The first of a `labels` attribute's labels, its `LABEL:` prefix dropped (Perl `Scan.pm` L178-179).
fn first_label(labels: Option<&str>) -> Option<String> {
  let first = labels?.split_whitespace().next()?;
  Some(first.strip_prefix("LABEL:").unwrap_or(first).to_string())
}

impl Processor for Scan {
  fn get_name(&self) -> &str { &self.name }

  fn process(&mut self, doc: PostDocument, _nodes: Vec<Node>) -> ProcessResult {
    self.page_needs_index = false;
    self.page_needs_bib = false;

    let root = match doc.get_document_element() {
      Some(r) => r,
      None => return Ok(vec![doc]),
    };

    let id = name_root(&root);
    crate::external_documents::note(&doc, &mut self.db);

    if self.db.lookup("SITE_ROOT").is_none() {
      self
        .db
        .register("SITE_ROOT", vec![("id", Value::from(id.as_str()))]);
    }

    self.page_id = Some(id.clone());
    // Perl Scan.pm:99: a split page is filed under the page Split took it from; the guesses
    // below are only for a document without one (an id renumbered by `\@addtoreset{chapter}{part}`
    // defeats the id-prefix guess: `Ch1.S1` under Part II's `Ch1a`; witness: issue 777's book, 9,262
    // of 115,519 pages).
    self.scan(&doc, &root, doc.parent_id.as_deref());
    self.page_id = None;

    let loc = doc.site_relative_destination().unwrap_or_default();
    let doc_key = format!("DOCUMENT:{}", loc);
    self
      .db
      .register(&doc_key, vec![("id", Value::from(id.as_str()))]);

    // Perl Post::Scan L108-133: a doc that is not the site root and whose entry still has no
    // parent (one Split did not produce: Split's pages got theirs from `parent_id` above)
    // infers one, the nearest id-prefix ancestor already scanned, else the site root. Perl's
    // other guess, an `index.xml` in a containing directory (Scan.pm:117-124), matters only
    // for multi-document sites and is not ported.
    let site_id = self
      .db
      .lookup("SITE_ROOT")
      .and_then(|e| e.get_string("id").map(String::from))
      .unwrap_or_default();
    let id_key = format!("ID:{}", id);
    let needs_parent = self
      .db
      .lookup(&id_key)
      .map(|e| !e.has_value("parent"))
      .unwrap_or(false);
    if !site_id.is_empty() && id != site_id && needs_parent {
      // 1) Strip ".suffix" iteratively to find an ancestor id already in DB.
      let mut parent_id: Option<String> = None;
      let mut upid = id.clone();
      while let Some(dot) = upid.rfind('.') {
        upid.truncate(dot);
        if !upid.is_empty() && self.db.lookup(&format!("ID:{}", upid)).is_some() {
          parent_id = Some(upid.clone());
          break;
        }
      }
      // 2) Fallback to the site root.
      if parent_id.is_none() {
        parent_id = Some(site_id);
      }
      if let Some(pid) = parent_id {
        if pid != id {
          if let Some(entry_mut) = self.db.lookup_mut(&id_key) {
            entry_mut.set_values(vec![("parent", Value::from(pid.as_str()))]);
          }
          self.add_as_child(&id, Some(&pid));
        }
      }
    }

    // Exponential backoff: log only when the object count passes the next
    // power of two (see the `db_status_due_at` field docs).
    if self.db.len() >= self.db_status_due_at {
      Info!("scan", "db_status", "Scan: DBStatus: {}", self.db.status());
      self.db_status_due_at = (self.db.len() + 1).next_power_of_two();
    }
    Ok(vec![doc])
  }
}

// ======================================================================
// Helpers

/// Read a `<ltx:bibitem>`'s `<ltx:tags>/<ltx:tag role="…">` children into the
/// ObjectDB props CrossRef's fill phase (`make_bibcite`) reads: `authors`,
/// `fullauthors`, `year`, `number`, `refnum`, `title`, plus `keytag` (role
/// `key`) and `typetag` (role `bibtype`). Port of Perl `Scan::bibitem_handler`
/// (Scan.pm L475-483). Shared by `Scan::bibitem_handler` (the initial scan of
/// authored `\bibitem`s) and `MakeBibliography`'s rescan of the bibitems it
/// generates from `.bib`/`.bbl` — the same values, from whichever pass first
/// produced the formatted entry, so an author-year inline citation resolves to
/// the SAME author-year label the References list shows.
pub fn bibitem_tag_props(doc: &PostDocument, node: &Node) -> Vec<(String, Value)> {
  let mut props = Vec::new();
  for role in &[
    "authors",
    "fullauthors",
    "year",
    "number",
    "refnum",
    "title",
    "key",
    "bibtype",
  ] {
    let xpath = format!("ltx:tags/ltx:tag[@role='{}']", role);
    if let Some(tagnode) = doc.findnode_at(&xpath, node) {
      let prop_name = match *role {
        "key" => "keytag",
        "bibtype" => "typetag",
        _ => *role,
      };
      props.push((prop_name.to_string(), Value::from(tagnode.get_content())));
    }
  }
  props
}

fn collect_element_children(node: &Node) -> Vec<Node> {
  let mut result = Vec::new();
  if let Some(child) = node.get_first_child() {
    let mut current = Some(child);
    while let Some(ref c) = current {
      if c.get_type() == Some(NodeType::ElementNode) {
        result.push(c.clone());
      }
      current = c.get_next_sibling();
    }
  }
  result
}

/// The plain `refnum` text of an equation row (its `<ltx:tag role="refnum">`),
/// if it carries one. Used to let a labelled but unnumbered eqnarray row inherit
/// its group's number (html_feedback#94).
fn equation_refnum_text(node: &Node) -> Option<String> {
  for t in child_tag_nodes(node) {
    if t.with_attribute(c"role", |v| v == "refnum") == Some(true) {
      // Cleaned, as the row's own refnum is (`collect_common`).
      let txt = clean_text_content(&t);
      if !txt.trim().is_empty() {
        return Some(txt);
      }
    }
  }
  None
}

/// For a labelled `<ltx:equation>` with no refnum of its own, find the number it
/// should reference: the nearest numbered sibling equation in the same
/// `<ltx:equationgroup>`, scanning following siblings first (the equation
/// counter, captured at `\label` time, points at the next number to be shown),
/// then preceding. Returns None when the parent is not an equationgroup or no
/// sibling is numbered. See `collect_common` (html_feedback#94).
fn group_sibling_refnum(node: &Node) -> Option<String> {
  let parent = node.get_parent()?;
  if !name_is(&parent, "equationgroup") {
    return None;
  }
  let is_equation =
    |n: &Node| n.get_type() == Some(NodeType::ElementNode) && name_is(n, "equation");
  let mut fwd = node.get_next_sibling();
  while let Some(sib) = fwd {
    if is_equation(&sib) {
      if let Some(r) = equation_refnum_text(&sib) {
        return Some(r);
      }
    }
    fwd = sib.get_next_sibling();
  }
  let mut back = node.get_prev_sibling();
  while let Some(sib) = back {
    if is_equation(&sib) {
      if let Some(r) = equation_refnum_text(&sib) {
        return Some(r);
      }
    }
    back = sib.get_prev_sibling();
  }
  None
}

fn child_tag_nodes(node: &Node) -> Vec<Node> {
  let mut result = Vec::new();
  let mut child = node.get_first_child();
  while let Some(c) = child {
    if c.get_type() == Some(NodeType::ElementNode) && name_is(&c, "tags") {
      let mut tag_child = c.get_first_child();
      while let Some(t) = tag_child {
        if t.get_type() == Some(NodeType::ElementNode) && name_is(&t, "tag") {
          result.push(t.clone());
        }
        tag_child = t.get_next_sibling();
      }
    }
    child = c.get_next_sibling();
  }
  result
}

/// The number of the author's step an anchor stands for: no text of the anchor or of a title around it.
fn is_anchor_number(node: &Node) -> bool {
  is_ltx(node)
    && name_is(node, "tags")
    && node
      .get_parent()
      .is_some_and(|parent| name_is(&parent, "anchor"))
}

fn is_ltx_ro(node: RoNode) -> bool { node.with_namespace_href(|href| href == Some(LTX_NSURI)) }

fn has_element_child_ro(node: RoNode) -> bool {
  let mut child = node.get_first_child();
  while let Some(c) = child {
    if c.get_type() == Some(NodeType::ElementNode) {
      return true;
    }
    child = c.get_next_sibling();
  }
  false
}

fn has_xml_id_ro(node: RoNode) -> bool {
  node.has_attribute_ns("id", XML_NS) || node.has_attribute_no_ns("xml:id")
}

/// Is `node` an `ltx:indexmark` — what Perl `Scan::cleanNode` removes?
fn is_indexmark(node: &Node) -> bool {
  node.get_type() == Some(NodeType::ElementNode) && name_is(node, "indexmark") && is_ltx(node)
}

/// Every `ltx:indexmark` below `node`, outermost first; a mark nested in a
/// mark goes with it.
fn collect_indexmarks(node: &Node, marks: &mut Vec<Node>) {
  let mut child = node.get_first_child();
  while let Some(c) = child {
    if is_indexmark(&c) {
      marks.push(c.clone());
    } else {
      collect_indexmarks(&c, marks);
    }
    child = c.get_next_sibling();
  }
}

/// Does `node` lie inside an `ltx:indexmark` below `top` — would Perl's
/// `cleanNode` copy of `top` have lost it?
fn in_indexmark_below(node: &Node, top: &Node) -> bool {
  let mut current = (node != top).then(|| node.get_parent()).flatten();
  while let Some(n) = current {
    if n == *top {
      return false;
    }
    if is_indexmark(&n) {
      return true;
    }
    current = n.get_parent();
  }
  false
}

/// The text content of Perl `Scan::cleanNode`'s copy of `node` (`Scan.pm`
/// L206-214): `node`'s text with every `ltx:indexmark` subtree left out. The
/// entries this port stores as strings (tags, notes, anchor titles) take it
/// where Perl stores the cleaned node. Text, CDATA and entity-reference nodes
/// count, as in libxml2's `xmlNodeGetContent`; nothing is copied. Guard
/// `doc_changes_index::index_marks_stay_out_of_stored_titles_and_captions`.
fn clean_text_content(node: &Node) -> String {
  let mut text = String::new();
  push_clean_text(node, &mut text);
  text
}

/// Whether `node` holds markup: an element child with text, other than an `ltx:indexmark` (which a stored copy leaves
/// out). An empty one (a name's `<ltx:text/>` from a group that typeset nothing) adds nothing to the text.
fn has_markup(node: &Node) -> bool {
  std::iter::successors(node.get_first_child(), |child| child.get_next_sibling()).any(|child| {
    child.get_type() == Some(NodeType::ElementNode)
      && !is_indexmark(&child)
      && !clean_text_content(&child).trim().is_empty()
  })
}

fn push_clean_text(node: &Node, text: &mut String) {
  match node.get_type() {
    Some(NodeType::TextNode) | Some(NodeType::CDataSectionNode) | Some(NodeType::EntityRefNode) => {
      text.push_str(&node.get_content());
    },
    Some(NodeType::ElementNode) if !is_indexmark(node) && !is_anchor_number(node) => {
      let mut child = node.get_first_child();
      while let Some(c) = child {
        push_clean_text(&c, text);
        child = c.get_next_sibling();
      }
    },
    _ => {},
  }
}

/// True iff `node` has a direct `ltx:<local>` element child (mirrors XPath
/// `ltx:indexlist` / `ltx:glossarylist` / `ltx:item` child predicates).
fn has_ltx_element_child(node: &Node, local: &str) -> bool {
  let mut child = node.get_first_child();
  while let Some(c) = child {
    if c.get_type() == Some(NodeType::ElementNode) && is_ltx(&c) && name_is(&c, local) {
      return true;
    }
    child = c.get_next_sibling();
  }
  false
}

/// The place a reference notes as its referrer: `parent_id`, except in a toc copy (`ltx:toccaption`,
/// `ltx:toctitle`), which latex.ltx writes to the contents file and the page does not render. There a reference its
/// rendered twin (`same`, in the owner's `ltx:caption` / `ltx:title`) repeats notes none; one only in the copy
/// notes the copy's owner. Perl notes both copies (KNOWN_PERL_ERRORS 1734; 2609.36371, 2605.26503, 1608.06578).
fn referrer_place(
  node: &Node,
  parent_id: Option<&str>,
  same: &dyn Fn(&Node) -> bool,
) -> Option<String> {
  let mut copy = node.get_parent();
  let rendered = loop {
    match copy {
      Some(ref c) if is_ltx(c) && name_is(c, "toccaption") => break "caption",
      Some(ref c) if is_ltx(c) && name_is(c, "toctitle") => break "title",
      Some(ref c) => copy = c.get_parent(),
      None => return parent_id.map(str::to_string),
    }
  };
  let owner = copy.and_then(|copy| copy.get_parent())?;
  let tag = node.get_name();
  for twin_host in collect_element_children(&owner) {
    if is_ltx(&twin_host)
      && name_is(&twin_host, rendered)
      && holds_reference(&twin_host, &tag, same)
    {
      return None;
    }
  }
  let mut place = Some(owner);
  while let Some(p) = place {
    if let Some(id) = get_xml_id(&p) {
      return Some(id);
    }
    place = p
      .get_parent()
      .filter(|p| p.get_type() == Some(NodeType::ElementNode));
  }
  None
}

/// True iff an `ltx:<local>` element below `node` satisfies `same`.
fn holds_reference(node: &Node, local: &str, same: &dyn Fn(&Node) -> bool) -> bool {
  collect_element_children(node).iter().any(|child| {
    (is_ltx(child) && name_is(child, local) && same(child)) || holds_reference(child, local, same)
  })
}

/// Get xml:id from a node, trying both attribute forms.
fn get_xml_id(node: &Node) -> Option<String> {
  node
    .get_attribute("xml:id")
    .or_else(|| node.get_attribute_ns("id", "http://www.w3.org/XML/1998/namespace"))
}

/// Extract text content from a node tree, honoring `open`/`close` attributes on `ltx:tag`.
///
/// Perl uses cloneNode(1) + full DOM rendering, so `<tag close=" ">A</tag>GPT-4o`
/// renders as "A GPT-4o". Our get_content() would give "AGPT-4o".
/// This function inserts the `open`/`close` attribute values around tag elements.
///
/// This is the derived STRING form of a title (page `<title>`, `title=`
/// tooltip). The rich node form is kept in the ObjectDB (`Value::Xml`) so
/// CrossRef can deep-clone it into `<ltx:ref>` content. Mirrors Perl
/// `CrossRef::getTextContent_rec` (`CrossRef.pm` L861-879): `ltx:tag` open/close
/// handling, plus the `ltx:Math → unicodemath` branch — a title's math renders
/// as presentation-order infix Unicode (`sin𝑥=𝑥`), NOT the raw content-tree
/// token text, which is operator-first and whitespace-laden (issue #761).
///
/// Whitespace collapse is applied by the caller ([`value_text`] =
/// `getTextContent`), matching Perl's split of the two functions.
///
/// [`value_text`]: crate::crossref
pub(crate) fn title_text_content(doc: &PostDocument, node: &Node) -> String {
  let mut result = String::new();
  let mut child = node.get_first_child();
  while let Some(c) = child {
    result.push_str(&title_node_text(doc, &c));
    child = c.get_next_sibling();
  }
  result
}

/// The text one node of a title contributes to [`title_text_content`].
pub(crate) fn title_node_text(doc: &PostDocument, c: &Node) -> String {
  match c.get_type() {
    Some(NodeType::TextNode) => c.get_content(),
    // A mark adds no text: stored titles are `cleanNode` copies already,
    // and `Scan::clean_node`'s fallback reads the live title.
    Some(NodeType::ElementNode) if is_indexmark(c) => String::new(),
    // Nor does a note, which Perl runs onto the title (`My TitleGrant one.`): KNOWN_PERL_ERRORS #1530.
    Some(NodeType::ElementNode) if name_is(c, "note") && is_ltx(c) => String::new(),
    Some(NodeType::ElementNode) => {
      let name = c.get_name();
      if name == "tag" {
        // Honor open/close attributes on <ltx:tag> (Perl `CrossRef.pm` L866-870).
        // Perl reads the tag's `textContent`, a formula's bare tokens with its
        // fonts and scripts dropped (`latexmlc`: `\tag{$\mathrm{P_1}$}` "P1",
        // `^\mathcal{S}` "S"); we read it as the rest of the title, its math as
        // UnicodeMath ("P₁", "^𝒮"). OXIDIZED_DESIGN_DIVERGENCES #1094.
        let mut result = c.get_attribute("open").unwrap_or_default();
        result.push_str(&title_text_content(doc, c));
        if let Some(close) = c.get_attribute("close") {
          result.push_str(&close);
        }
        result
      } else if name == "Math" {
        // Perl `CrossRef.pm` L872-873: `return unicodemath($doc, $node)` — the
        // presentation branch of the math, in reading order. Without this a
        // math title flattened to its XMApp/XMDual content tree (operator
        // first: `= sin x x`) with every inter-token newline preserved.
        crate::unicode_math::unicodemath(doc, c)
      } else {
        title_text_content(doc, c)
      }
    },
    _ => String::new(),
  }
}

// NOTE: Perl uses cloneNode(1) for deep DOM copies. Every node stored in the
// ObjectDB is ADOPTED first (`ObjectDB::adopt_xml` — a deep copy into a
// DB-owned document), so stored values live exactly as long as the DB and
// never dangle into a page document that streaming has freed. Consumers still
// deep-copy on materialization (`PostDocument::add_xml_node`, with cross-doc
// namespace reconciliation + xml:id uniquification). Section titles are kept
// as nodes (see `section_handler`); the derived string form is
// `title_text_content`. Index `phrases`/`see_also` values are also stored as
// (adopted) `Value::Xml`.

#[cfg(test)]
mod tests {
  use super::*;
  use crate::document::PostDocumentOptions;

  #[test]
  fn scan_tracks_page_placeholders_identically_to_xpath() {
    let cases = [
      (
        "plain",
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D1"><section xml:id="S1"><p>Hello</p></section></document>"#,
        (false, false),
      ),
      (
        "empty_index",
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D2"><index xml:id="I1"/></document>"#,
        (true, false),
      ),
      (
        "filled_index",
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D3"><index xml:id="I2"><indexlist/></index></document>"#,
        (false, false),
      ),
      (
        "empty_glossary",
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D4"><glossary xml:id="G1"/></document>"#,
        (true, false),
      ),
      (
        "filled_glossary",
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D5"><glossary xml:id="G2"><glossarylist/></glossary></document>"#,
        (false, false),
      ),
      (
        "empty_nomenclature",
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D6"><description class="ltx_nomenclature"/></document>"#,
        (true, false),
      ),
      (
        "filled_nomenclature",
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D7"><description class="foo ltx_nomenclature"><item/></description></document>"#,
        (false, false),
      ),
      (
        "bibliography",
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D8"><bibliography xml:id="B1" files="refs"/></document>"#,
        (false, true),
      ),
      (
        "both",
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D9"><index xml:id="I3"/><bibliography xml:id="B2" files="refs"/></document>"#,
        (true, true),
      ),
    ];
    let mut scanner = Scan::new(ObjectDB::new());
    for (name, xml, expected) in cases {
      let doc = PostDocument::new_from_string(xml, PostDocumentOptions::default()).expect(name);
      let nodes = scanner.to_process(&doc);
      let out = scanner.process(doc, nodes).expect(name);
      let xpath = (
        !out[0].findnodes(crate::make_index::PLACEHOLDERS).is_empty(),
        !out[0].findnodes("//ltx:bibliography").is_empty(),
      );
      assert_eq!(scanner.last_page_placeholders(), expected, "case {name}");
      assert_eq!(
        scanner.last_page_placeholders(),
        xpath,
        "xpath parity {name}"
      );
    }
  }

  /// A labelled equation inside `ltx:XMText` inside `ltx:Math` (e.g. `\parbox` in `$...$`)
  /// must be scanned so `LABEL:*` resolves in CrossRef (`MTEXTIDDROP`).
  #[test]
  fn scan_registers_labelled_equation_inside_xmtext_in_math() {
    let xml = r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D1">
      <para xml:id="p1"><p>
        <Math xml:id="p1.m1"><XMath><XMText xml:id="p1.m1.1">
          <equation xml:id="S0.E1" labels="LABEL:eq:inner">
            <tags><tag>(1)</tag><tag role="refnum">1</tag></tags>
            <Math xml:id="S0.E1.m1"><XMath><XMTok>c</XMTok></XMath></Math>
          </equation>
        </XMText></XMath></Math>
      </p></para>
    </document>"#;
    let doc = PostDocument::new_from_string(xml, PostDocumentOptions::default()).expect("doc");
    let mut scanner = Scan::new(ObjectDB::new());
    let nodes = scanner.to_process(&doc);
    let _ = scanner.process(doc, nodes).expect("scan");
    let label_entry = scanner
      .db
      .lookup("LABEL:eq:inner")
      .expect("LABEL:eq:inner must be registered");
    assert_eq!(label_entry.get_string("id"), Some("S0.E1"));
    let id_entry = scanner
      .db
      .lookup("ID:S0.E1")
      .expect("ID:S0.E1 must be registered");
    assert_eq!(id_entry.get_string("refnum"), Some("1"));
  }

  /// Nested `ltx:XMText[*]`, nested `ltx:Math` inside `ltx:XMText`, and bare `ltx:anchor` inside
  /// `ltx:Math` must each be scanned once without double-visiting or missing inner targets.
  #[test]
  fn scan_nested_xmtext_and_math_visits_each_target_once() {
    let xml = r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="D1">
      <para xml:id="p1"><p>
        <Math xml:id="p1.m1"><XMath>
          <anchor xml:id="bare_a">A</anchor>
          <XMText xml:id="p1.m1.t1">
            <XMText xml:id="p1.m1.t2">
              <equation xml:id="S0.E1" labels="LABEL:eq:nested">
                <tags><tag>(1)</tag><tag role="refnum">1</tag></tags>
                <Math xml:id="S0.E1.m1"><XMath>
                  <XMText><anchor xml:id="deep_a">B</anchor></XMText>
                </XMath></Math>
              </equation>
            </XMText>
          </XMText>
        </XMath></Math>
      </p></para>
    </document>"#;
    let doc = PostDocument::new_from_string(xml, PostDocumentOptions::default()).expect("doc");
    let mut scanner = Scan::new(ObjectDB::new());
    let nodes = scanner.to_process(&doc);
    let _ = scanner.process(doc, nodes).expect("scan");
    assert_eq!(
      scanner
        .db
        .lookup("LABEL:eq:nested")
        .and_then(|e| e.get_string("id")),
      Some("S0.E1")
    );
    assert_eq!(
      scanner
        .db
        .lookup("ID:bare_a")
        .and_then(|e| e.get_string("parent")),
      Some("p1.m1")
    );
    assert_eq!(
      scanner
        .db
        .lookup("ID:deep_a")
        .and_then(|e| e.get_string("parent")),
      // (not the formula `S0.E1.m1`: it stands in the text of another formula, `math_depth`)
      Some("S0.E1")
    );
    // `p1.m1.t2` was entered via `scan_children` once, not re-scanned from `p1.m1`'s inner walk;
    // verify `D1`'s child list has no duplicate `S0.E1`.
    let d1_children = scanner
      .db
      .lookup("ID:D1")
      .map(Entry::get_children)
      .unwrap_or_default();
    let e1_count = d1_children.iter().filter(|id| *id == "S0.E1").count();
    assert_eq!(e1_count, 1, "S0.E1 should be registered as child once");
  }
}
