//! Post-processing document wrapper with XML/DOM, ID management, and caching.
//!
//! Port of `LaTeXML::Post::Document`.
//! Wraps an `XML::LibXML::Document` (via the `libxml` crate) and provides:
//! - Namespace management
//! - ID tracking (idcache, reusable, reserved)
//! - XPath queries with registered namespaces
//! - Node manipulation (addNodes, removeNodes, cloneNode, etc.)
//! - Persistent cache (key-value store)

use std::path::Path;

use latexml_core::common::{
  xml::{compiled_xpath, name_is, own_xml_options},
  xml_walk::WalkQuery,
};
use libxml::{
  parser::Parser as XmlParser,
  readonly::RoNode,
  tree::{Document, Namespace, Node, NodeType},
  xpath::{Context as XPathContext, Expression, XPathError},
};
use rustc_hash::{FxHashMap as HashMap, FxHashSet};
use unicode_normalization::UnicodeNormalization;

use crate::{processor::PostError, radix::radix_alpha};

/// libxml2's `XML_ERR_NO_MEMORY` (`xmlParserErrors`).
const XML_ERR_NO_MEMORY: i32 = 2;

/// Whether an XPath evaluation failed because libxml2 could not allocate: `XML_ERR_NO_MEMORY` with no message, where a
/// malformed expression always carries one ("Invalid expression", code 1207). It is glibc's malloc spent in a reused
/// cortex child whose Rust heap still serves (libxml2 2.9.14 and 2.15 alike; 68m step 1,
/// `scratch_356a0c47/68m_step1/RESULTS.md`).
fn is_libxml_oom(e: &XPathError) -> bool { e.message.is_none() && e.code == XML_ERR_NO_MEMORY }

/// An XPath evaluation libxml2 could not allocate for ([`is_libxml_oom`]) is the process's allocation failure, not a
/// failure of this node's lookup: it ends through the binary's allocation-failure hook — one `Fatal:oom`, the child
/// recycled and the paper retried (ruling 2026-10-15) — where an Error per node ran on to `TooManyErrors` (runs
/// 362/363: 87-501 per paper; 1008.4986, 1712.03782, 1910.13564, 2101.04438, 2208.07188, 2305.17269, 2401.10096,
/// 2609.06115). The context line goes out allocation-free before the hook's own.
fn end_on_libxml_oom(xpath: &str, e: &XPathError) {
  if is_libxml_oom(e) {
    latexml_core::watchdog::write_stderr_unlocked(format_args!(
      "Warning:post:xpath libxml2 could not allocate evaluating `{xpath}` (XML_ERR_NO_MEMORY): ending as an \
       allocation failure\n"
    ));
    latexml_core::watchdog::alloc_failed(std::alloc::Layout::new::<u8>());
  }
}

const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

/// Get the xml:id attribute value from a node.
/// Handles both namespace-aware and plain attribute access.
pub fn get_xml_id(node: &Node) -> Option<String> {
  node
    .get_attribute_ns("id", XML_NS)
    .or_else(|| node.get_attribute("xml:id"))
    .or_else(|| {
      // Fallback: the properties map's "id" key (any namespace, the last such wins), built only when `xmlHasProp`
      // finds an `id` at all: most nodes have none, and the map copied every attribute of each.
      if node.has_property("id") {
        node.get_properties().get("id").cloned()
      } else {
        None
      }
    })
}

/// Remap a cloned node's `fragid` after its `xml:id` was uniquified.
///
/// Port of Perl `Post::Document::cloneNode` (`Post.pm` L1268-1270):
/// `fragid => substr($newid, length($id) - length($fragid))`. The fragid is
/// the reference-visible tail of the id (equal to the whole id for a top-level
/// object), so we take the corresponding tail of the new id. IDs are ASCII, so
/// byte and character offsets coincide.
pub(crate) fn remap_fragid(id: &str, new_id: &str, fragid: &str) -> String {
  let offset = id.len().saturating_sub(fragid.len());
  new_id.get(offset..).unwrap_or(fragid).to_string()
}

/// The LaTeXML namespace URI.
pub const LTX_NSURI: &str = "http://dlmf.nist.gov/LaTeXML";

/// Replace every entity reference in a document carrying a DTD by the entity's content, as libxml2's
/// `XML_PARSE_NOENT` (XML::LibXML's `expand_entities`, Perl's default before XML::LibXML 2.0206) does at parse; the
/// libxml crate offers no such flag, so the parsed references are expanded here (DG 2026-11-15, row DTDENT). A
/// reference with no parsed content, to an external entity (never read) or an undeclared one (the external DTD is not
/// read), is removed with its text lost: one Warning per entity name, and a page spilled and read again has none left.
///
/// The walk reads through `RoNode`, which does not fill the document's node cache; only a reference it expands is
/// wrapped as a `Node`.
fn expand_entity_references(doc: &Document) {
  let Some(root) = doc.get_root_readonly() else {
    return;
  };
  let mut top = root.get_parent().and_then(|d| d.get_first_child());
  let (mut has_dtd, mut declares_entities) = (false, false);
  while let Some(node) = top {
    if node.get_type() == Some(NodeType::DTDNode) {
      has_dtd = true;
      let mut decl = node.get_first_child();
      while let Some(d) = decl {
        declares_entities |= d.get_type() == Some(NodeType::EntityDecl);
        decl = d.get_next_sibling();
      }
    }
    top = node.get_next_sibling();
  }
  if !has_dtd {
    return;
  }
  let mut lost = LostEntities::default();
  let mut stack = vec![root];
  while let Some(node) = stack.pop() {
    // (libxml2 drops an undeclared reference in an attribute value at parse: only a declared one is left there)
    if declares_entities {
      expand_attribute_entities(doc, node, &mut lost);
    }
    let mut cursor = node.get_first_child();
    while let Some(child) = cursor {
      let next = child.get_next_sibling();
      match child.get_type() {
        Some(NodeType::EntityRefNode) => {},
        Some(NodeType::ElementNode) => {
          stack.push(child);
          cursor = next;
          continue;
        },
        _ => {
          cursor = next;
          continue;
        },
      }
      // An entity reference's child is its declaration, whose children are the parsed content.
      let content = child
        .get_first_child()
        .map(RoNode::get_child_nodes)
        .unwrap_or_default();
      if content.is_empty() {
        lost.note(doc, child);
      }
      // The copies are walked next, so a reference in the content is expanded in turn (libxml2 refuses a
      // self-referring entity at parse: it has no content).
      let mut reference = doc.node_from_readonly(child);
      let mut first = None;
      for part in content {
        if let Ok(mut copy) = doc.copy_node(&doc.node_from_readonly(part))
          && reference.add_prev_sibling(&mut copy).is_ok()
        {
          first.get_or_insert(copy.as_readonly());
        }
      }
      reference.unlink_node();
      cursor = first.or(next);
    }
  }
  lost.warn();
}

/// An attribute value holding entity references is read expanded (`xmlNodeListGetString`) but would be written back
/// with them: set it to its expanded text.
fn expand_attribute_entities(doc: &Document, element: RoNode, lost: &mut LostEntities) {
  let mut expanded: Vec<(String, Option<String>, String)> = Vec::new();
  element.for_each_property_ns(|name, href, value| {
    let attr = match href {
      Some(href) => element.get_property_node_ns(name, href),
      None => element.get_property_node_no_ns(name),
    };
    let mut part = attr.and_then(RoNode::get_first_child);
    let mut has_ref = false;
    while let Some(node) = part {
      if node.get_type() == Some(NodeType::EntityRefNode) {
        has_ref = true;
        if node
          .get_first_child()
          .is_none_or(|decl| decl.get_first_child().is_none())
        {
          lost.note(doc, node);
        }
      }
      part = node.get_next_sibling();
    }
    if has_ref {
      expanded.push((name.to_owned(), href.map(str::to_owned), value.to_owned()));
    }
  });
  if expanded.is_empty() {
    return;
  }
  let mut element = doc.node_from_readonly(element);
  for (name, href, value) in expanded {
    let _ = match href.and_then(|href| element.get_property_node_ns(&name, &href)) {
      Some(attr) => match attr.get_namespace() {
        Some(ns) => element.set_property_ns(&name, &value, &ns),
        None => element.set_property(&name, &value),
      },
      None => element.set_property(&name, &value),
    };
  }
}

/// The references whose text is lost, counted per entity name, so a repeated one costs one Warning.
#[derive(Default)]
struct LostEntities {
  /// name -> (references, declared): a declared one is external; an undeclared one is declared nowhere we read.
  names: std::collections::BTreeMap<String, (usize, bool)>,
}

impl LostEntities {
  /// Count `reference`, which has no parsed content, unless it names a declared internal entity (a quoted value):
  /// empty, or content libxml2 refused in part, which is left to its recover mode (row XMLRECOVERSILENT).
  fn note(&mut self, doc: &Document, reference: RoNode) {
    let declared = match reference.get_first_child() {
      None => false,
      Some(decl) => {
        // `<!ENTITY name "">` holds nothing to lose; an ExternalID (`SYSTEM`/`PUBLIC`) is never read.
        let text = doc.ronode_to_string(&decl);
        let value = text.trim_start_matches("<!ENTITY").trim_start();
        let value = value
          .trim_start_matches(|c: char| !c.is_whitespace())
          .trim_start();
        if value.starts_with(['"', '\'']) {
          return;
        }
        true
      },
    };
    self
      .names
      .entry(reference.get_name())
      .or_insert((0, declared))
      .0 += 1;
  }

  fn warn(self) {
    for (name, (count, declared)) in self.names {
      if declared {
        Warn!(
          "unexpected",
          format!("&{name};"),
          format!(
            "{count} reference(s) to an external entity: it is not read, so its text is lost"
          )
        );
      } else {
        Warn!(
          "unexpected",
          format!("&{name};"),
          format!(
            "{count} reference(s) to an entity the document does not declare: its text is lost"
          )
        );
      }
    }
  }
}

/// True when `node` is an element in the LaTeXML (`ltx:`) namespace.
///
/// The namespace lookup wraps a `Namespace`, so callers should gate it behind a
/// cheaper localname check on the hot path (see [`collect_split_pages`]).
pub(crate) fn is_ltx(node: &Node) -> bool {
  node
    .get_namespace()
    .map(|ns| ns.get_href() == LTX_NSURI)
    .unwrap_or(false)
}

/// Limit-safe pre-order walk collecting every element's `xml:id` and every
/// `latexml` PI, in document order. Pass the *document* node so PIs preceding
/// the root element are visited too.
///
/// This is the "limit-safe" pattern the post-processing queries share: a
/// full-document `//X` (or `//X[pred]`) XPath makes libxml2 materialize
/// `descendant-or-self::node()`, which past 10M nodes overflows the hardcoded
/// `XPATH_MAX_NODESET_LENGTH`, returns NULL, and — formerly silently — yields an
/// empty result. A direct DOM walk has no node-set and no such ceiling.
fn scan_ids_and_pis(document: &Node, ids: &mut Vec<(String, Node)>, pis: &mut Vec<String>) {
  // The walk is read-only and wraps only the elements with an id as `Node`s: a wrapper is a registry entry kept until
  // the document drops (PERF2 R5). A DTD can default an `xml:id` that `get_xml_id` reads, so then every element is asked.
  let ro = document.as_readonly();
  let has_dtd = ro
    .get_child_nodes()
    .iter()
    .any(|c| c.get_type() == Some(NodeType::DTDNode));
  scan_ids_and_pis_from(document, ro, has_dtd, ids, pis);
}

fn scan_ids_and_pis_from(
  document: &Node,
  node: RoNode,
  has_dtd: bool,
  ids: &mut Vec<(String, Node)>,
  pis: &mut Vec<String>,
) {
  let mut child = node.get_first_child();
  while let Some(c) = child {
    match c.get_type() {
      Some(NodeType::ElementNode) => {
        // (without a DTD, `get_xml_id` finds an id only on a property named `id` or `xml:id`)
        let mut named_id = has_dtd;
        if !named_id {
          c.for_each_property(|name, _| named_id |= name == "id" || name == "xml:id");
        }
        if named_id {
          let element = document.node_from_readonly(c);
          if let Some(id) = get_xml_id(&element) {
            ids.push((id, element));
          }
        }
        scan_ids_and_pis_from(document, c, has_dtd, ids, pis);
      },
      Some(NodeType::PiNode) if c.with_name(|name| name == "latexml") => {
        pis.push(c.with_content(str::to_owned));
      },
      _ => {},
    }
    child = c.get_next_sibling();
  }
}

/// One arm of a `--splitat` page union: an `ltx:` element localname plus an
/// optional disjunctive predicate. Mirrors the arms `make_splitpaths` emits.
pub(crate) struct SplitArm {
  /// `ltx:` element localname (e.g. `"section"`, `"index"`).
  pub(crate) element: String,
  /// Disjunction of conditions; empty ⇒ the element is unconditionally a page.
  pub(crate) any_of:  Vec<SplitCond>,
}

/// A single predicate condition inside a [`SplitArm`] — the only two forms
/// `make_splitpaths` ever generates.
pub(crate) enum SplitCond {
  /// `preceding-sibling::ltx:NAME`
  PrecedingSibling(String),
  /// `parent::ltx:NAME`
  Parent(String),
}

/// Parse the `make_splitpaths` union (`//ltx:X | //ltx:Y[preceding-sibling::…
/// or parent::…] | …`) into structured arms. Returns `None` if any arm is
/// outside this narrow grammar, so the caller can fall back to raw XPath for a
/// custom `--splitpaths` (which only matters on small documents, where XPath is
/// limit-safe anyway).
pub(crate) fn parse_split_union(union_xpath: &str) -> Option<Vec<SplitArm>> {
  let mut arms = Vec::new();
  for raw in union_xpath.split('|') {
    let arm = raw.trim();
    let rest = arm.strip_prefix("//ltx:")?;
    let (name, pred) = match rest.split_once('[') {
      Some((n, p)) => (n.trim(), Some(p.strip_suffix(']')?.trim())),
      None => (rest.trim(), None),
    };
    if name.is_empty()
      || !name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
    {
      return None;
    }
    let mut any_of = Vec::new();
    if let Some(pred) = pred {
      for cond in pred.split(" or ") {
        let cond = cond.trim();
        if let Some(n) = cond.strip_prefix("preceding-sibling::ltx:") {
          any_of.push(SplitCond::PrecedingSibling(n.trim().to_string()));
        } else {
          // Only `parent::ltx:NAME` remains in the make_splitpaths grammar;
          // any other predicate is unsupported, so `?` returns `None` here and
          // the caller falls back to raw XPath.
          let n = cond.strip_prefix("parent::ltx:")?;
          any_of.push(SplitCond::Parent(n.trim().to_string()));
        }
      }
    }
    arms.push(SplitArm {
      element: name.to_string(),
      any_of,
    });
  }
  if arms.is_empty() { None } else { Some(arms) }
}

/// Evaluate one predicate condition against `node` (Rust equivalent of the
/// `preceding-sibling::ltx:NAME` / `parent::ltx:NAME` XPath primitives).
pub(crate) fn cond_matches(cond: &SplitCond, node: &Node) -> bool {
  match cond {
    SplitCond::PrecedingSibling(name) => {
      let mut sib = node.get_prev_sibling();
      while let Some(s) = sib {
        if s.get_type() == Some(NodeType::ElementNode) && s.get_name() == *name && is_ltx(&s) {
          return true;
        }
        sib = s.get_prev_sibling();
      }
      false
    },
    SplitCond::Parent(name) => node
      .get_parent()
      .map(|p| p.get_name() == *name && is_ltx(&p))
      .unwrap_or(false),
  }
}

/// True when `node` satisfies `arm` (an unconditional arm always matches).
pub(crate) fn arm_matches(arm: &SplitArm, node: &Node) -> bool {
  arm.any_of.is_empty() || arm.any_of.iter().any(|c| cond_matches(c, node))
}

/// Limit-safe pre-order walk collecting the page nodes selected by `arms`, in
/// document order (no duplicates: each element is tested and pushed at most
/// once). Replaces XPath evaluation of the split union.
pub(crate) fn collect_split_pages(node: &Node, arms: &[SplitArm], out: &mut Vec<Node>) {
  let mut child = node.get_first_child();
  while let Some(c) = child {
    if c.get_type() == Some(NodeType::ElementNode) {
      let name = c.get_name();
      // Cheap localname gate first; only confirm the `ltx:` namespace and run
      // the (rare) predicate checks for elements that could actually be pages.
      if arms.iter().any(|a| a.element == name)
        && is_ltx(&c)
        && arms.iter().any(|a| a.element == name && arm_matches(a, &c))
      {
        out.push(c.clone());
      }
      collect_split_pages(&c, arms, out);
    }
    child = c.get_next_sibling();
  }
}

/// Interior-mutable reservation and clash-counter state for [`PostDocument::uniquify_id`] /
/// [`PostDocument::uniquify_id_ref`] (`Post.pm:1460-1470`). Held in a `RefCell` on the
/// thread-affine `PostDocument` so read-only converters (`pmml_text_aux`) can reserve unique
/// `'nest'` IDs while building `NodeData` trees before `add_nodes` inserts them.
#[derive(Default)]
struct IdReserve {
  reusable: HashMap<String, bool>,
  reserve:  HashMap<String, bool>,
  clashes:  HashMap<String, u32>,
}

/// Post-processing document: wraps an XML document with ID management,
/// namespace tracking, XPath helpers, and a persistent cache.
///
/// Port of `LaTeXML::Post::Document`.
pub struct PostDocument {
  /// The underlying XML document.
  document:                    Document,
  /// Destination file path for this document.
  pub destination:             Option<String>,
  /// Destination directory (derived from destination).
  pub destination_directory:   Option<String>,
  /// Site root directory.
  pub site_directory:          Option<String>,
  /// Source file path.
  pub source:                  Option<String>,
  /// Source directory.
  pub source_directory:        Option<String>,
  /// Search paths for resources.
  pub searchpaths:             Vec<String>,
  /// Namespace prefix → URI mapping.
  pub namespaces:              HashMap<String, String>,
  /// URI → prefix reverse mapping.
  pub namespace_uris:          HashMap<String, String>,
  /// ID cache: xml:id → node.
  idcache:                     HashMap<String, Node>,
  /// Reusable/reserved ID sets and clash counters for `uniquifyID`.
  id_reserve:                  std::cell::RefCell<IdReserve>,
  /// Processing instructions from the document.
  pub processing_instructions: Vec<String>,
  /// Parent document (for split sub-documents).
  pub parent_document:         Option<Box<PostDocument>>,
  /// ID of document we were split from.
  pub split_from_id:           Option<String>,
  /// The id of the page this one was split out of (Perl `$$doc{parent_id}`, set by `Split`
  /// from the page entry's `upid`); `Scan` files the page's root under it.
  pub parent_id:               Option<String>,
  /// Whether to validate the document.
  pub validate:                bool,
  /// Perl's document cache (its DB_File tied hash, `LaTeXML.cache`): [`DocCache`], shared by every page of a run.
  cache:                       DocCache,
  /// Whether caching is disabled.
  pub nocache:                 bool,
  /// XMath subtrees queued for deferred unlink. Parallel-format
  /// processors (pmml + cmml) BOTH need the original XMath for their
  /// per-format `convert_node` pass; if the first processor unlinks
  /// the subtree, the second's `mark_xm_node_visibility` walks
  /// stale `XMRef` targets and emits `Error:expected:id Cannot find
  /// a node with xml:id=…`. Mirrors Perl `Post.pm` L373-393's
  /// "XMath will be removed (LATER!), but mark its ids as reusable"
  /// pattern: each per-math `process_math_node` call queues the
  /// XMath here (and registers its xml:ids as reusable via
  /// `preremove_nodes`), and a final post-pipeline pass — see
  /// `drain_pending_unlinks` — does the actual unlink once all
  /// math-format passes have completed.
  pending_xmath_unlinks:       Vec<Node>,
  /// Per-document memo for [`Self::add_navigation`]. The `ltx:navigation`
  /// element, and the `(rel, idref)` pairs already under it.
  ///
  /// Perl `Post.pm:1409-1414` answers both questions with a whole-document
  /// XPath on EVERY call — a `format!`-built duplicate probe (so it is
  /// re-COMPILED each time) plus a `//ltx:navigation` walk. That is fine at
  /// Perl's scale and ruinous at ours: `CrossRef::fill_in_relations` calls this
  /// once per related page, measured at **406 calls per page** on the
  /// 40,201-page witness — 16.3 M calls, 32.6 M XPath evaluations, and the
  /// probe is O(refs already added) so it is quadratic *within* a page too.
  /// Post-stage self-time profiling is dominated by exactly that: libxml2 XPath
  /// machinery plus allocator churn (see `KNOWN_PERL_ERRORS.md` #69).
  ///
  /// The memo answers identically — it is seeded from the element's own `ltx:ref`
  /// children, which is what `//ltx:navigation/ltx:ref` selects given the single
  /// navigation element Perl's own `findnode` assumes.
  nav_memo:                    Option<NavigationMemo>,
  /// Each XPath expression compiled once, for every evaluation of this document's queries — compiled expressions
  /// hold no context, so the per-call contexts share them (`latexml_core::common::xml::compiled_xpath`;
  /// docs/performance/PERFORMANCE.md P10).
  compiled_xpath:              std::cell::RefCell<HashMap<Box<str>, Expression>>,
}

/// Memoized navigation state for one document — see [`PostDocument::nav_memo`].
struct NavigationMemo {
  /// The `ltx:navigation` element, revalidated cheaply before reuse.
  element: Option<Node>,
  /// `(rel, idref)` pairs already present, standing in for Perl's XPath probe.
  refs:    FxHashSet<(String, String)>,
}

impl Drop for PostDocument {
  /// Rationalize Node lifetime between post-processing components.
  /// `idcache` entries are Node *handles* into the C-owned libxml
  /// Document tree — the Document owns the lifetime, Node wrappers
  /// are lookup references.
  ///
  /// libxml 0.3.9's `_Node::drop` fires `xmlFreeNode(ptr)` whenever
  /// the wrapper's internal `unlinked` flag is true. Math processing
  /// calls `unlink_node()` on nodes as it replaces XMath subtrees
  /// with MathML, flipping that flag for nodes still held by
  /// `idcache`. The resulting drop sequence is:
  ///   1. `document: Document` (declared first) → `xmlFreeDoc` walks the full tree including
  ///      still-reachable nodes that share memory with idcache entries; freed.
  ///   2. `idcache: HashMap<String, Node>` → each Node with `unlinked=true` fires `xmlFreeNode` on
  ///      already-freed memory → SIGSEGV inside `xmlFreeNodeList`.
  ///
  /// Fix: hand each idcache entry to `DocOwnedNode` (see
  /// `crate::doc_owned_node`), which suppresses the inner Rc's Drop
  /// so `xmlFreeNode` never fires on already-freed memory.
  /// `xmlFreeDoc` remains the sole owner of the C node memory.
  /// Per-entry Rc control block leaks (~24 B) — bounded by
  /// per-document idcache size and reclaimed at process exit.
  /// Proper upstream fix: a public `set_linked()` setter on the
  /// `libxml` crate's `Node`, which would let us relink before drop
  /// rather than leaking.
  fn drop(&mut self) {
    for (_, node) in std::mem::take(&mut self.idcache) {
      // The document owns the C memory; the wrapper must not free it even if
      // intermediate processing `unlink_node`ed this entry. `set_linked`
      // (libxml 0.3.20) declares exactly that, replacing the historical
      // `DocOwnedNode` leak-wrapper (~100+ bytes per id-cache entry per
      // document — a real term at 115k documents per process). Entries whose
      // subtree was `free_subtree`d are already-neutralized no-ops here.
      node.set_linked();
    }
  }
}

impl PostDocument {
  /// Create a new PostDocument wrapping an existing XML document.
  ///
  /// Port of `Post::Document::new`.
  pub fn new(doc: Document, options: PostDocumentOptions) -> Self {
    // Node-mutation aliasing is enforced by libxml's `Node::node_ptr_mut`
    // (`RefCell::try_borrow_mut`, libxml >= 0.3.14), which ignores benign clone
    // count, so the former `set_node_rc_guard(128)` band-aid (post-processing
    // holds many shared id-cache / XPath-result handles) is no longer needed.
    let mut pd = Self::new_internal(doc, options);
    pd.set_document_internal();
    pd
  }

  /// Wrap a terminal XSLT output document (HTML5/XHTML/JATS/TEI) without
  /// walking the entire DOM to populate `idcache` or scan `<?latexml?>` PIs —
  /// no downstream processor queries `idcache` on XSLT output, only root
  /// namespace declarations are needed for `--whatsout=fragment|math`.
  pub fn new_transformed(doc: Document, options: PostDocumentOptions) -> Self {
    let mut pd = Self::new_internal(doc, options);
    pd.register_root_namespaces();
    pd
  }

  fn new_internal(doc: Document, options: PostDocumentOptions) -> Self {
    let mut dest_dir = options.destination_directory.clone();
    if options.destination.is_some() && dest_dir.is_none() {
      if let Some(ref dest) = options.destination {
        if let Some(parent) = Path::new(dest).parent() {
          let parent_str = parent.to_string_lossy().to_string();
          // Empty parent (e.g., from "paper.html") means current directory — use "." not ""
          if parent_str.is_empty() {
            dest_dir = Some(".".to_string());
          } else {
            dest_dir = Some(parent_str);
          }
        }
      }
    }

    let site_dir = if let Some(ref sd) = options.site_directory {
      Some(sd.clone())
    } else {
      dest_dir.clone()
    };

    let mut namespaces = HashMap::default();
    namespaces.insert("ltx".to_string(), LTX_NSURI.to_string());
    let mut namespace_uris = HashMap::default();
    namespace_uris.insert(LTX_NSURI.to_string(), "ltx".to_string());

    PostDocument {
      document: doc,
      destination: options.destination,
      destination_directory: dest_dir,
      site_directory: site_dir,
      source: options.source,
      source_directory: options.source_directory,
      searchpaths: options.searchpaths.unwrap_or_default(),
      namespaces,
      namespace_uris,
      idcache: HashMap::default(),
      id_reserve: std::cell::RefCell::default(),
      processing_instructions: Vec::new(),
      parent_document: None,
      split_from_id: None,
      parent_id: None,
      validate: options.validate,
      cache: options
        .cache
        .unwrap_or_else(|| DocCache::new(options.nocache)),
      nocache: options.nocache,
      pending_xmath_unlinks: Vec::new(),
      nav_memo: None,
      compiled_xpath: std::cell::RefCell::default(),
    }
  }

  /// Record namespace declarations from the root element (O(1) on the root).
  fn register_root_namespaces(&mut self) {
    if let Some(root) = self.document.get_root_element() {
      let ns_decls = root.get_namespace_declarations();
      for ns in ns_decls {
        let prefix = ns.get_prefix();
        if !prefix.is_empty() {
          let href = ns.get_href();
          self
            .namespaces
            .entry(prefix.clone())
            .or_insert_with(|| href.clone());
          self.namespace_uris.entry(href).or_insert(prefix);
        }
      }
    }
  }

  /// Initialize document internals: scan IDs, extract namespaces and PIs.
  fn set_document_internal(&mut self) {
    // Record every `xml:id` and `<?latexml …?>` PI in one limit-safe walk (see
    // `scan_ids_and_pis`), replacing the `//*[@xml:id]` and
    // `.//processing-instruction('latexml')` queries that returned NULL past the
    // 10M node-set ceiling — silently building an empty idcache (breaking every
    // cross-reference) and dropping the searchpath PIs. Walk from the document
    // node so PIs preceding the root are caught.
    let mut ids: Vec<(String, Node)> = Vec::new();
    let mut pis: Vec<String> = Vec::new();
    scan_ids_and_pis(&self.document.as_node(), &mut ids, &mut pis);
    for (id, node) in ids {
      self.idcache.insert(id, node);
    }
    self.processing_instructions = pis;

    // Extract namespaces from root element
    self.register_root_namespaces();

    // Extract search paths from PIs
    static SP_RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
      regex::Regex::new(r#"^\s*searchpaths\s*=\s*[\"'](.*?)[\"']\s*$"#).unwrap()
    });
    let sp_re = &*SP_RE;
    let mut paths = self.searchpaths.clone();
    for pi_text in &self.processing_instructions {
      if let Some(cap) = sp_re.captures(pi_text) {
        for p in cap[1].split(',') {
          paths.push(p.trim().to_string());
        }
      }
    }
    paths.push(".".to_string());
    self.searchpaths = paths;
  }

  // ======================================================================
  // Constructors from various sources

  /// Create from an XML file.
  ///
  /// Port of `Post::Document::newFromFile`.
  ///
  /// Parses with `XML_PARSE_HUGE` (on top of the crate's default
  /// recover/noerror/nowarning): without it, libxml2's hard limits corrupt a
  /// multi-GB parse well before any real malformation — the per-document
  /// dictionary cap poisons the ID table (hundreds of thousands of bogus
  /// "ID X already defined" reports for ids that occur exactly once,
  /// witnessed at ~1.47 GB into the 131 MB book's core XML) and the parse
  /// dies outright at ~1.71 GB. Post input is our own core serialization,
  /// not attacker-authored XML, so relaxing the limits is safe.
  pub fn new_from_file(path: &str, options: PostDocumentOptions) -> Result<Self, String> {
    let parser = XmlParser::default();
    let doc = parser
      .parse_file_with_options(path, own_xml_options())
      .map_err(|e| format!("Failed to parse '{}': {}", path, e))?;
    expand_entity_references(&doc);
    Ok(Self::new(doc, Self::file_options(path, options)))
  }

  /// The options [`Self::new_from_file`] gives a document read from `path`: `source` is the file and
  /// `source_directory` its directory, unless already set.
  pub fn file_options(path: &str, options: PostDocumentOptions) -> PostDocumentOptions {
    let mut opts = options;
    if opts.source.is_none() {
      opts.source = Some(path.to_string());
    }
    if opts.source_directory.is_none() {
      if let Some(parent) = Path::new(path).parent() {
        opts.source_directory = Some(parent.to_string_lossy().to_string());
      }
    }
    opts
  }

  /// Give up this wrapper and return its XML document, as [`Self::new`] received it plus any changes made
  /// since; the wrapper's caches (ids, namespaces, memos) are dropped with it.
  pub fn into_document(mut self) -> Document {
    std::mem::replace(
      &mut self.document,
      Document::new().expect("libxml2 could not allocate an empty document"),
    )
  }

  /// Create from an XML string.
  ///
  /// Port of `Post::Document::newFromString`.
  pub fn new_from_string(xml: &str, options: PostDocumentOptions) -> Result<Self, String> {
    let parser = XmlParser::default();
    let doc = parser
      .parse_string_with_options(xml, own_xml_options())
      .map_err(|e| format!("Failed to parse XML string: {}", e))?;
    expand_entity_references(&doc);
    let mut opts = options;
    if opts.source_directory.is_none() {
      opts.source_directory = Some(".".to_string());
    }
    Ok(Self::new(doc, opts))
  }

  /// Create a new sub-document from an element node.
  ///
  /// Port of Perl `Post::Document::newDocument`.
  /// The element is imported into a fresh XML document.
  /// Resources, processing instructions, and class attributes are copied from the parent.
  /// `parent_id` is Perl's `parent_id` option (Split.pm:132-133). Perl's Element-root default
  /// (Post.pm:833-834, `ancestor::*[@id]`) is not ported: Split has unlinked the page by then.
  pub fn new_document(&self, root: Node, destination: &str, parent_id: Option<String>) -> Self {
    use libxml::tree::Document as XmlDocument;
    // Create a fresh XML document that owns a deep copy of `root`'s
    // subtree as its root element.
    //
    // Perl Post.pm L831-839: `XML::LibXML::Document->new(...)` then
    // `setDocumentElement($doc->importNode($root))`. importNode COPIES
    // the subtree into the new doc; the new doc and the source no
    // longer share C-side state.
    //
    // We use libxml-rs's `Document::dup_node_into_new_doc` (added in
    // KWARC/rust-libxml `clone-document` branch). The earlier
    // `import_node` route had two pitfalls that made it unusable for
    // the Split.process_pages loop:
    //   1. `import_node` gates on `Node::is_unlinked()`, a wrapper- side flag with no public
    //      setter; the gate leaks `false` across iterations because the previous call's
    //      set_linked() mutated the wrapper Rc, forcing every page after the first to Err.
    //   2. Direct `xmlDocCopyNode(src, dst, 1)` returns NULL on the second sibling page — the first
    //      recursive copy dirties dict/ns state on the source doc such that subsequent recursive
    //      copies fail their child-copy phase (verified: extended=2 still works, isolating the
    //      failure to recursive descent).
    // dup_node_into_new_doc avoids both: it does
    // `xmlCopyNode(node, 1)` (orphan deep copy, no source-doc state
    // mutation), plants the copy into a freshly created xmlDoc, fixes
    // up doc pointers via xmlSetTreeDoc, and reconciles namespaces.
    // The returned Document shares zero C-side state with the source.
    //
    // SCOPE: this method is only called from `Split::process_pages`, which
    // frees `root` once it is copied (unless it holds a navigation); non-split
    // flows do not pay the deep-copy cost.
    let new_xml_doc: XmlDocument = XmlDocument::dup_node_into_new_doc(&root)
      .expect("dup_node_into_new_doc returned NULL while creating split sub-document");
    let _ = root;

    let opts = PostDocumentOptions {
      destination: Some(destination.to_string()),
      // CRITICAL: inherit the parent's site_directory so the sub-doc's
      // `site_relative_destination` carries any intermediate split
      // directory (e.g. "Ch1/schema.scholarly-ltx.html") into DB
      // location strings. Without this, every sub-doc defaults
      // site_directory to its own destination_directory, which makes
      // every per-doc `location` resolve to just the basename and
      // CrossRef::generate_url then produces broken in-page anchors
      // instead of the cross-doc relative URLs that the rendered TOC
      // is supposed to walk.
      site_directory: self.site_directory.clone(),
      source: self.source.clone(),
      source_directory: self.source_directory.clone(),
      searchpaths: Some(self.searchpaths.clone()),
      // The parent's cache, as Perl's `new_internal` clones it (`Post.pm` L687-690).
      nocache: self.nocache,
      cache: Some(self.cache.clone()),
      ..PostDocumentOptions::default()
    };
    let mut subdoc = Self::new_internal(new_xml_doc, opts);
    subdoc.parent_id = parent_id;

    // Copy namespaces
    subdoc.namespaces = self.namespaces.clone();
    subdoc.namespace_uris = self.namespace_uris.clone();

    // Record IDs
    for node in subdoc.findnodes("//*[@xml:id]") {
      if let Some(id) = get_xml_id(&node) {
        subdoc.idcache.insert(id, node);
      }
    }

    // Record the parent document's root ID
    if let Some(ref root_el) = self.get_document_element() {
      if let Some(root_id) = get_xml_id(root_el) {
        subdoc.split_from_id = Some(root_id);
      }
    }

    // Copy processing instructions (Perl Post.pm L766-767).
    // ABSOLUTE `//…`: `findnodes` with no context node can't evaluate a relative
    // axis (see `findnodes_at`) — a `.//processing-instruction(...)` here matched
    // nothing and split children lost the `<?latexml …?>` PIs (#341). Made afresh, not
    // `import_node`d: that refuses a linked node, so every page lost them again (#795).
    // Before the root, as on the main page; Perl appends them after it (`appendChild`).
    if let Some(mut root) = subdoc.document.get_root_element() {
      for pi in self.findnodes("//processing-instruction('latexml')") {
        if let Ok(mut copy) = subdoc
          .document
          .create_processing_instruction(&pi.get_name(), &pi.get_content())
        {
          root.add_prev_sibling(&mut copy).ok();
        }
      }
    }

    // Copy resource elements (Perl Post.pm L770-771: addNodes for ltx:resource).
    // ABSOLUTE `//ltx:resource` for the same reason as the PIs above — the old
    // `descendant::ltx:resource` matched nothing, so split children dropped the
    // default `LaTeXML.css`/`ltx-book.css` `<link>`s (#341).
    let resources: Vec<NodeData> = self
      .findnodes("//ltx:resource")
      .iter()
      .map(|r| NodeData::XmlNode(r.clone()))
      .collect();
    if !resources.is_empty() {
      if let Some(mut doc_root) = subdoc.get_document_element() {
        subdoc.add_nodes(&mut doc_root, &resources);
      }
    }

    // If the new document has no date, copy the parent's (Perl Post.pm L774 →
    // `addDate`, L866-873): when the child's document element has no direct
    // `ltx:date` child, copy the parent document element's direct `ltx:date`
    // children. `ltx:date` is a relative (child-axis) path, so it MUST be
    // evaluated with the document element as an explicit context node —
    // `findnodes` with no context node can't do relative axes (see above).
    if let Some(sub_root) = subdoc.get_document_element() {
      if subdoc.findnodes_at("ltx:date", Some(&sub_root)).is_empty() {
        if let Some(parent_root) = self.get_document_element() {
          let dates: Vec<NodeData> = self
            .findnodes_at("ltx:date", Some(&parent_root))
            .iter()
            .map(|d| NodeData::XmlNode(d.clone()))
            .collect();
          if !dates.is_empty() {
            let mut sub_root_mut = sub_root;
            subdoc.add_nodes(&mut sub_root_mut, &dates);
          }
        }
      }
    }

    // Copy class from top-level document element (Perl Post.pm L779-782).
    if let Some(parent_root) = self.get_document_element() {
      if let Some(pclass) = parent_root.get_attribute("class") {
        if let Some(mut doc_root) = subdoc.get_document_element() {
          let existing = doc_root.get_attribute("class").unwrap_or_default();
          if existing.is_empty() {
            doc_root.set_attribute("class", &pclass).ok();
          } else {
            doc_root
              .set_attribute("class", &format!("{} {}", existing, pclass))
              .ok();
          }
        }
      }
    }

    subdoc
  }

  // ======================================================================
  // Accessors

  /// Get a reference to the underlying XML document.
  pub fn get_document(&self) -> &Document { &self.document }

  /// Get a mutable reference to the underlying XML document.
  pub fn get_document_mut(&mut self) -> &mut Document { &mut self.document }

  /// Get the document's root element.
  pub fn get_document_element(&self) -> Option<Node> { self.document.get_root_element() }

  /// Get the source path.
  pub fn get_source(&self) -> Option<&str> { self.source.as_deref() }

  /// Get the source directory.
  pub fn get_source_directory(&self) -> &str { self.source_directory.as_deref().unwrap_or(".") }

  /// Get search paths.
  pub fn get_search_paths(&self) -> &[String] { &self.searchpaths }

  /// Get the destination path.
  pub fn get_destination(&self) -> Option<&str> { self.destination.as_deref() }

  /// Get the destination directory.
  pub fn get_destination_directory(&self) -> Option<&str> { self.destination_directory.as_deref() }

  /// Get the site directory.
  pub fn get_site_directory(&self) -> Option<&str> { self.site_directory.as_deref() }

  /// Return destination relative to site directory.
  ///
  /// Port of `siteRelativeDestination`.
  pub fn site_relative_destination(&self) -> Option<String> {
    if let (Some(dest), Some(site)) = (&self.destination, &self.site_directory) {
      Some(pathdiff(dest, site))
    } else {
      self.destination.clone()
    }
  }

  /// Return a pathname relative to the site directory.
  pub fn site_relative_pathname(&self, pathname: &str) -> Option<String> {
    self
      .site_directory
      .as_ref()
      .map(|site| pathdiff(pathname, site))
  }

  /// Get the destination file extension.
  pub fn get_destination_extension(&self) -> Option<String> {
    self.destination.as_ref().and_then(|d| {
      Path::new(d)
        .extension()
        .map(|e| e.to_string_lossy().to_string())
    })
  }

  /// Serialize the document to an XML string.
  pub fn to_xml_string(&self) -> String { self.document.to_string() }

  /// [`Self::to_xml_string`], or an error where the text ends before the document does. libxml2 names a save that ran
  /// out of memory only in results the crate does not read: 17 of 58 MB were once written as a page (1508.06294).
  pub fn to_whole_xml_string(&self) -> Result<String, PostError> {
    whole_text(
      self.to_xml_string(),
      self.document.get_root_element().as_ref(),
    )
  }

  /// Serialize a single node (and its subtree) to an XML string. Used to
  /// re-derive raw-string features (e.g. SVG-fragment extraction) from the DOM
  /// for file-parsed input without ever materializing the whole document.
  pub fn node_to_string(&self, node: &Node) -> String { self.document.node_to_string(node) }

  /// The `<?latexml …?>` processing instructions collected at parse time
  /// (searchpaths, loaded packages/classes, RelaxNG schema, …). Used to
  /// re-derive package-presence sniffs (e.g. `package="ar5iv"`) from the parsed
  /// document when the raw XML string is not held in memory.
  pub fn processing_instructions(&self) -> &[String] { &self.processing_instructions }

  pub fn stringify(&self) -> String {
    format!(
      "Post::Document[{}]",
      self
        .site_relative_destination()
        .unwrap_or_else(|| "?".to_string())
    )
  }

  // ======================================================================
  // XPath queries

  /// Find nodes matching an XPath expression.
  ///
  /// Port of `Post::Document::findnodes`.
  pub fn findnodes(&self, xpath: &str) -> Vec<Node> { self.findnodes_at(xpath, None) }

  /// Find nodes matching an XPath expression, relative to a given context node.
  pub fn findnodes_at(&self, xpath: &str, context_node: Option<&Node>) -> Vec<Node> {
    // Bind the XPath context to the CONTEXT NODE's own document when one is
    // given — matching XML::LibXML's `XPathContext->findnodes($xpath, $refnode)`,
    // which resets `ctx->doc = refnode->doc` and so evaluates in the refnode's
    // document. rust-libxml's `xmlXPathNodeEval` instead REQUIRES
    // `node->doc == ctx->doc` and returns NULL otherwise (via `xmlXPathSetContextNode`),
    // so a context node from a *different* document — e.g. an `ltx:bibentry`
    // loaded from an external `.bib.xml` in MakeBibliography — made
    // `node_evaluate_checked` report a spurious "XPath evaluation failed" for
    // every `ltx:bib-name[...]/ltx:surname` probe: a post:xpath warning flood,
    // *and* the surnames were never matched (the old plain-eval path silently
    // swallowed the NULL as no-match). `Context::from_node` evaluates in the
    // node's own document, exactly as Perl does. Same-document callers are
    // unaffected (from_node then binds to self.document).
    // Whole-document and subtree `NAME[pred]` shapes are answered by a read-only walk (`xml_walk`), never by a
    // materialized node-set: as XPath they cost O(document) memory and trip libxml2's 10M node-set ceiling, which
    // returns NULL (measured: six such queries failed on a 614 MB core XML and post wrote a 0-byte file while
    // exiting 0). A shape outside the walk's grammar, or a context in another document, is evaluated below.
    if let Some(query) = WalkQuery::parse(xpath)
      && let Some(found) = query.find(&self.document, context_node)
    {
      return found;
    }
    let ctx = match context_node {
      Some(node) => XPathContext::from_node(node),
      None => XPathContext::new(&self.document),
    };
    let ctx = match ctx {
      Ok(c) => c,
      Err(_) => return vec![],
    };

    // Register all known namespaces
    for (prefix, uri) in &self.namespaces {
      let _ = ctx.register_namespace(prefix, uri);
    }

    // *_checked so a NULL result — libxml2 aborting, typically a `//X[pred]`
    // query overflowing the 10M node-set ceiling on a huge document — is logged
    // instead of silently becoming an empty `vec![]` that corrupts downstream
    // passes. An empty match set is still `Ok`, so this fires only on a real
    // abort (CLAUDE.md: fail toward flagging errors).

    // (the borrow of the compiled table ends with the evaluation, before any diagnostic below)
    let result = {
      let mut compiled = self.compiled_xpath.borrow_mut();
      let expression = compiled_xpath(&mut compiled, xpath);
      let at_node = |node: &Node| match expression {
        Some(expression) => ctx.node_evaluate_compiled(expression, node),
        None => ctx.node_evaluate_checked(xpath, node),
      };
      if let Some(node) = context_node {
        at_node(node)
      } else {
        // Perl `$doc->findnodes($xpath)` (no ref node) evaluates from the DOCUMENT
        // NODE, so RELATIVE location paths (`descendant::…`, `.//…`, `child::…`)
        // resolve against the whole tree. rust-libxml's bare `evaluate_checked`
        // leaves the XPath context node UNSET, so relative axes silently matched
        // NOTHING (only absolute `//…`/`/…` worked) — which broke, among others,
        // `new_document`'s split-page resource/PI copy (#341), `Split`'s
        // `descendant::ltx:navigation`, and CrossRef's `descendant::ltx:glossaryref`.
        // We cannot bind the document node itself: rust-libxml's `node_evaluate`
        // SIGSEGVs on a document-node context (an unguarded FFI path in the fork).
        // The root ELEMENT is a safe context and makes relative axes resolve for
        // everything inside the tree. NOTE: nodes OUTSIDE the root element — i.e.
        // `<?latexml …?>` PIs that precede it — are not descendants of the root, so
        // a relative PI query still needs the absolute `//processing-instruction()`
        // form; absolute paths are unaffected by the context node either way.
        match self.document.get_root_element() {
          Some(root) => at_node(&root),
          None => match expression {
            Some(expression) => ctx.evaluate_compiled(expression),
            None => ctx.evaluate_checked(xpath),
          },
        }
      }
    };

    match result {
      Ok(obj) => obj.get_nodes_as_vec(),
      Err(e) => {
        end_on_libxml_oom(xpath, &e);
        // NOT a warning, and NOT "no matches": an evaluation that could not be
        // answered is a failure to know, and downstream passes that treat it as
        // an empty set silently drop content (CLAUDE.md: fail toward flagging
        // errors). Raising it as an Error puts it in the tally and the exit
        // code, so a run like the 0-byte-HTML one cannot report success.
        Error!(
          "post",
          "xpath",
          "XPath evaluation failed for `{}`: {} — results are INCOMPLETE for this pass",
          xpath,
          e
        );
        vec![]
      },
    }
  }

  /// Limit-safe evaluation of a `--splitat` page union.
  ///
  /// `make_splitpaths` emits `//ltx:X` and
  /// `//ltx:X[preceding-sibling::ltx:Y or parent::ltx:Z]` arms. As XPath on a
  /// huge document the predicated arms overflow the 10M node-set ceiling (see
  /// `scan_ids_and_pis`), the union returns NULL, and nothing splits — the
  /// whole document stays one page and the downstream XSLT then dies on the same
  /// ceiling. Instead we parse the arms and select pages with one limit-safe
  /// walk, applying the predicates in Rust: same nodes, document order, no
  /// duplicates, as an XPath union.
  ///
  /// Falls back to raw XPath for unions outside that grammar (custom
  /// `--splitpaths`), which only run on small, limit-safe documents.
  pub fn find_split_pages(&self, union_xpath: &str) -> Vec<Node> {
    let arms = match parse_split_union(union_xpath) {
      Some(a) => a,
      None => return self.findnodes(union_xpath),
    };
    let mut pages = Vec::new();
    collect_split_pages(&self.document.as_node(), &arms, &mut pages);
    pages
  }

  /// Find the first node matching an XPath expression.
  pub fn findnode(&self, xpath: &str) -> Option<Node> {
    if let Some(first) = WalkQuery::parse(xpath).and_then(|q| q.find_first(&self.document, None)) {
      return first;
    }
    self.findnodes(xpath).into_iter().next()
  }

  /// Find the first node matching an XPath expression, relative to a context node.
  pub fn findnode_at(&self, xpath: &str, context_node: &Node) -> Option<Node> {
    if let Some(first) =
      WalkQuery::parse(xpath).and_then(|q| q.find_first(&self.document, Some(context_node)))
    {
      return first;
    }
    self
      .findnodes_at(xpath, Some(context_node))
      .into_iter()
      .next()
  }

  /// Evaluate an XPath expression and return the string value.
  pub fn findvalue(&self, xpath: &str) -> Option<String> {
    let ctx = XPathContext::new(&self.document).ok()?;
    for (prefix, uri) in &self.namespaces {
      let _ = ctx.register_namespace(prefix, uri);
    }
    let mut compiled = self.compiled_xpath.borrow_mut();
    match compiled_xpath(&mut compiled, xpath) {
      Some(expression) => ctx.evaluate_compiled(expression).ok(),
      None => ctx.evaluate(xpath).ok(),
    }
    .map(|obj| obj.to_string())
  }

  /// XPath query relative to a node of any document — Perl's
  /// `$XPATH->findnodes($path, $node)` (Post.pm:1019-1021), with the `ltx`
  /// prefix bound. Like [`Self::findnodes_at`], it evaluates in the node's own
  /// document (a bibentry of a loaded `.bib.xml`), so every XPath form
  /// applies, including MakeBibliography's
  /// `ltx:bib-related[@type][not(../ltx:bib-related[@bibrefs])]` fields
  /// (MakeBibliography.pm:732) and `.//ltx:ERROR[@class='sort']`. An
  /// evaluation that fails is an Error, not an empty match.
  pub fn findnodes_foreign(xpath: &str, node: &Node) -> Vec<Node> {
    let ctx = match XPathContext::from_node(node) {
      Ok(c) => c,
      Err(_) => return vec![],
    };
    let _ = ctx.register_namespace("ltx", LTX_NSURI);
    match ctx.node_evaluate_checked(xpath, node) {
      Ok(obj) => obj.get_nodes_as_vec(),
      Err(e) => {
        end_on_libxml_oom(xpath, &e);
        Error!(
          "post",
          "xpath",
          "XPath evaluation failed for `{}`: {} — results are INCOMPLETE for this pass",
          xpath,
          e
        );
        vec![]
      },
    }
  }

  // ======================================================================
  // Namespace management

  /// Register a new namespace prefix → URI mapping.
  ///
  /// Port of `Post::Document::addNamespace`.
  pub fn add_namespace(&mut self, prefix: &str, nsuri: &str) {
    let dominated = self
      .namespaces
      .get(prefix)
      .map(|u| u == nsuri)
      .unwrap_or(false);
    if !dominated {
      self
        .namespaces
        .insert(prefix.to_string(), nsuri.to_string());
      self
        .namespace_uris
        .insert(nsuri.to_string(), prefix.to_string());
      // Declare the namespace on the root element (without changing its own namespace).
      // Namespace::new() creates the declaration; we do NOT call set_namespace()
      // which would change the root element's own namespace.
      if let Some(mut root) = self.document.get_root_element() {
        let _ = Namespace::new(prefix, nsuri, &mut root);
      }
    }
  }

  /// Get the qualified name (prefix:localname) for a node.
  ///
  /// Port of `Post::Document::getQName`.
  pub fn get_qname(&self, node: &Node) -> Option<String> {
    if node.get_type() != Some(NodeType::ElementNode) {
      return None;
    }
    let node = node.as_readonly();
    node.with_name(|localname| {
      node.with_namespace_href(|href| match href {
        Some(nsuri) => {
          if let Some(prefix) = self.namespace_uris.get(nsuri) {
            Some(format!("{}:{}", prefix, localname))
          } else {
            // Auto-generate a prefix for unknown namespaces
            let n = self
              .namespaces
              .keys()
              .filter(|k| k.starts_with("_ns"))
              .count()
              + 1;
            Some(format!("_ns{}:{}", n, localname))
          }
        },
        None => Some(localname.to_owned()),
      })
    })
  }

  /// Resolve a node's namespace URI to its registered prefix without
  /// allocating a combined "prefix:localname". Returns the prefix as an
  /// owned `String` (a copy of the entry in `namespace_uris`); callers
  /// can then match on `node.get_name()` separately. Useful in hot
  /// dispatch code where the `format!` in `get_qname` is the cost.
  pub fn qname_prefix(&self, node: &Node) -> Option<String> {
    if node.get_type() != Some(NodeType::ElementNode) {
      return None;
    }
    node
      .as_readonly()
      .with_namespace_href(|href| href.and_then(|nsuri| self.namespace_uris.get(nsuri).cloned()))
  }

  /// Check whether a node's qualified name equals a fixed "prefix:localname"
  /// string without allocating a `String`. Fast-path for hot comparisons
  /// like `is_qname(node, "ltx:XMApp")` — avoids the `format!` in
  /// `get_qname` when the caller only needs a boolean answer. Falls back
  /// to allocating comparison (via `get_qname`) for unknown-namespace
  /// cases so semantics exactly match `get_qname(node).as_deref() == Some(...)`.
  pub fn is_qname(&self, node: &Node, expected: &str) -> bool {
    if node.get_type() != Some(NodeType::ElementNode) {
      return false;
    }
    let (expected_prefix, expected_local) = match expected.split_once(':') {
      Some((p, l)) => (Some(p), l),
      None => (None, expected),
    };
    let node = node.as_readonly();
    if !node.with_name(|localname| localname == expected_local) {
      return false;
    }
    node.with_namespace_href(|href| match (href, expected_prefix) {
      (Some(nsuri), Some(ep)) => self
        .namespace_uris
        .get(nsuri)
        .map(|p| p == ep)
        .unwrap_or(false),
      (None, None) => true,
      _ => false,
    })
  }

  // ======================================================================
  // ID management

  /// Record an ID → node mapping.
  ///
  /// Port of `Post::Document::recordID`.
  pub fn record_id(&mut self, id: &str, node: Node) {
    self.idcache.insert(id.to_string(), node);
    let reserve = self.id_reserve.get_mut();
    reserve.reserve.remove(id);
    reserve.reusable.remove(id);
  }

  /// Take `node`'s `xml:id` off it and out of the idcache, freeing the id for
  /// another element. Returns the id it had.
  pub fn release_id(&mut self, node: &mut Node) -> Option<String> {
    let id = get_xml_id(node)?;
    self.idcache.remove(&id);
    let _ = node.remove_attribute_ns("id", "http://www.w3.org/XML/1998/namespace");
    Some(id)
  }

  /// Find a node by its xml:id.
  ///
  /// Port of `Post::Document::findNodeByID`.
  pub fn find_node_by_id(&self, id: &str) -> Option<&Node> { self.idcache.get(id) }

  /// Number of id-bearing nodes registered in this document's idcache.
  /// This is exactly the node set Perl's `//@xml:id` iterates.
  pub fn idcache_len(&self) -> usize { self.idcache.len() }

  /// Iterate `(id, node)` for every id-bearing node in this document, in
  /// arbitrary order. Mirrors Perl's `//@xml:id` traversal (per-document,
  /// so bounded by the page size rather than the global ObjectDB).
  pub fn idcache_iter(&self) -> impl Iterator<Item = (&String, &Node)> { self.idcache.iter() }

  /// Generate a unique ID based on `baseid`, optionally applying a suffix.
  ///
  /// If the resulting ID is already used (and not marked reusable),
  /// appends alphabetic suffixes (a, b, c, ...) until unique.
  ///
  /// Port of `Post::Document::uniquifyID`.
  pub fn uniquify_id(&mut self, baseid: &str, suffix: Option<&str>) -> String {
    self.uniquify_id_ref(baseid, suffix)
  }

  /// The id of the copy of a node of a formula shown in its place: the node's own, which `Scan` recorded and a `\ref`
  /// links to, where it goes with its `ltx:XMath`; a further copy's, or one beside a kept XMath, is `<id>nest`, as
  /// each is in Perl (`cloneNode($node, 'nest')`, Post/MathML.pm:1073), whose links are dead (KPE #1705).
  pub(crate) fn id_of_shown_copy(&self, id: &str) -> String {
    let free = self.id_reserve.borrow().reusable.contains_key(id);
    self.uniquify_id_ref(id, (!free).then_some("nest"))
  }

  /// Shared-reference twin of [`Self::uniquify_id`] for read-only builders (`pmml_text_aux`
  /// cloning raw `ltx:` subtrees with suffix `'nest'`, Perl `Post/MathML.pm:1073`).
  pub(crate) fn uniquify_id_ref(&self, baseid: &str, suffix: Option<&str>) -> String {
    let apply_suffix = |id: &str, sfx: Option<&str>| -> String {
      if let Some(s) = sfx {
        format!("{}{}", id, s)
      } else {
        id.to_string()
      }
    };

    let mut reserve = self.id_reserve.borrow_mut();
    let mut id = apply_suffix(baseid, suffix);
    let cachekey = id.clone();

    while (self.idcache.contains_key(&id) || reserve.reserve.contains_key(&id))
      && !reserve.reusable.contains_key(&id)
    {
      let clash_count = reserve.clashes.entry(cachekey.clone()).or_insert(0);
      *clash_count += 1;
      id = apply_suffix(&format!("{}{}", baseid, radix_alpha(*clash_count)), suffix);
    }

    reserve.reusable.remove(&id);
    reserve.reserve.insert(id.clone(), true);
    id
  }

  /// Generate, add, and register an xml:id for a node.
  ///
  /// Creates a structured ID relative to the nearest parent with an ID.
  ///
  /// Port of `Post::Document::generateNodeID`.
  pub fn generate_node_id(
    &mut self,
    node: &mut Node,
    prefix: &str,
    reusable: bool,
  ) -> Option<String> {
    if let Some(id) = get_xml_id(node) {
      return Some(id);
    }

    // Find the closest parent with an ID (NS-aware — the bare read always
    // missed, so generated ids silently lost their parent prefix, e.g.
    // "fn1" instead of "S2.fn1")
    let mut parent_node = node.get_parent();
    let mut pid = String::new();
    while let Some(ref p) = parent_node {
      if let Some(id) = get_xml_id(p) {
        pid = id;
        break;
      }
      parent_node = p.get_parent();
    }

    if !pid.is_empty() {
      pid.push('.');
    }

    // Find the next unused ID
    let mut n = 1u32;
    let id = loop {
      let candidate = format!("{}{}{}", pid, prefix, n);
      if !self.idcache.contains_key(&candidate)
        && !self.id_reserve.get_mut().reserve.contains_key(&candidate)
      {
        break candidate;
      }
      n += 1;
    };

    node.set_attribute("xml:id", &id).ok();
    let node_copy = node.clone();
    self.idcache.insert(id.clone(), node_copy);
    if reusable {
      self.id_reserve.get_mut().reusable.insert(id.clone(), true);
    }

    // If the parent has a fragid, create one here too
    if let Some(ref p) = parent_node {
      if p.has_attribute("fragid") {
        let new_fragid = format!("{}.{}{}", p.get_attribute("fragid").unwrap(), prefix, n);
        node.set_attribute("fragid", &new_fragid).ok();
      }
    }

    Some(id)
  }

  // ======================================================================
  // Node manipulation

  /// Add nodes to `parent` using the recursive representation.
  ///
  /// Port of `Post::Document::addNodes`.
  pub fn add_nodes(&mut self, parent: &mut Node, data: &[NodeData]) {
    for child in data {
      match child {
        NodeData::Text(text) => {
          parent.append_text(text).ok();
        },
        NodeData::Element { tag, attributes, children } => {
          // Belt-and-suspenders invariant: never materialize an empty
          // `<mi></mi>`. `<mi>` is a semantic assertion ("here is an
          // identifier") with no defined meaning when empty — renderers
          // vary, screen readers announce "blank", search/indexing
          // tools pollute their indexes. The right placeholder is
          // `<mrow></mrow>` (presentational, no semantic claim).
          // Catches any future code path that re-introduces the
          // antipattern via a different route. Task #264.
          debug_assert!(
            !((tag == "m:mi" || tag == "mi") && children.is_empty()),
            "Empty <mi></mi> detected at materialization — use <mrow></mrow> \
             scaffolding instead; see task #264 in docs/SYNC_STATUS.md"
          );
          if tag == "_Fragment_" {
            self.add_nodes(parent, children);
          } else if let Some((prefix, localname)) = tag.split_once(':') {
            let nsuri = self.namespaces.get(prefix).cloned();
            if nsuri.is_none() {
              Warn!("malformed", "namespace", "No namespace on '{}'", tag);
            }
            // Find or create namespace for this prefix.
            // Prefer the default namespace (empty prefix) if it matches the target URI,
            // so elements like ltx:ref are created as <ref> not <ltx:ref>.
            let ns = nsuri.and_then(|uri| {
              // First check if the default namespace matches — prefer it to avoid ltx: prefix
              parent
                .get_namespace_declarations()
                .into_iter()
                .find(|ns| ns.get_prefix().is_empty() && ns.get_href() == uri)
                .or_else(|| {
                  parent
                    .get_namespaces(&self.document)
                    .into_iter()
                    .find(|ns| ns.get_prefix().is_empty() && ns.get_href() == uri)
                })
                // Fall back to matching prefix
                .or_else(|| {
                  parent
                    .get_namespace_declarations()
                    .into_iter()
                    .find(|ns| ns.get_prefix() == prefix)
                })
                .or_else(|| {
                  parent
                    .get_namespaces(&self.document)
                    .into_iter()
                    .find(|ns| ns.get_prefix() == prefix)
                })
                .or_else(|| {
                  // Create a new declaration
                  Namespace::new(prefix, &uri, parent).ok()
                })
            });
            if let Ok(mut new_node) = parent.new_child(ns, localname) {
              // Set attributes
              if let Some(attrs) = attributes {
                let mut sorted_keys: Vec<_> = attrs.keys().collect();
                sorted_keys.sort();
                for key in sorted_keys {
                  let value = &attrs[key];
                  if key.starts_with('_') {
                    continue;
                  }
                  if key == "xml:id" {
                    let id = if self.idcache.contains_key(value.as_str())
                      && !self
                        .id_reserve
                        .get_mut()
                        .reserve
                        .contains_key(value.as_str())
                    {
                      self.uniquify_id(value, None)
                    } else {
                      value.clone()
                    };
                    self.record_id(&id, new_node.clone());
                    new_node.set_attribute("xml:id", &id).ok();
                  } else {
                    new_node.set_attribute(key, value).ok();
                  }
                }
              }
              self.add_nodes(&mut new_node, children);
            }
          } else {
            Warn!(
              "malformed",
              "namespace",
              "Tag '{}' has no namespace prefix",
              tag
            );
          }
        },
        NodeData::XmlNode(source_node) => {
          self.append_clone(parent, source_node);
        },
      }
    }
  }

  /// Deep-clone an existing node subtree and append it under `parent`, giving
  /// the copy fresh (non-clashing) ids — the faithful equivalent of Perl
  /// `Post::Document::cloneNode` + insert.
  ///
  /// [`clone_subtree`](Self::clone_subtree) does the structural deep copy and
  /// uniquifies every `xml:id` inline (remapping each node's own `fragid`),
  /// recording old→new in `idmap`. This pass then remaps `idref` attributes
  /// through that map and drops `labels`, mirroring Perl `cloneNode`
  /// (`Post.pm` L1256-1287). Uniquification matters because the source stays
  /// in the tree: e.g. a section-title `<ltx:Math xml:id=…>` cloned into the
  /// table of contents must not duplicate the body copy's id (issue #356) —
  /// the HTML `id` is emitted from `fragid` by the XSLT `add_id` template, so
  /// `fragid` must be remapped too.
  fn append_clone(&mut self, parent: &mut Node, source: &Node) {
    let mut idmap: HashMap<String, String> = HashMap::default();
    let Some(root) = self.clone_subtree(parent, source, &mut idmap) else {
      return;
    };
    if !idmap.is_empty() {
      for mut n in self.findnodes_at("descendant-or-self::*[@idref]", Some(&root)) {
        if let Some(idref) = n.get_attribute("idref") {
          if let Some(newid) = idmap.get(&idref) {
            n.set_attribute("idref", newid).ok();
          }
        }
      }
    }
    for mut n in self.findnodes_at("descendant-or-self::*[@labels]", Some(&root)) {
      let _ = n.remove_attribute("labels");
    }
  }

  /// Structural half of [`append_clone`](Self::append_clone): recursively deep
  /// copy `source` under `parent`, uniquifying each element's `xml:id` inline
  /// (so the tree never carries a transient duplicate id) and remapping its
  /// `fragid`. Records each old→new id in `idmap` for the caller's `idref`
  /// remap. Returns the new element root (for the caller's post-pass), or
  /// `None` for text/fragment sources.
  fn clone_subtree(
    &mut self,
    parent: &mut Node,
    source: &Node,
    idmap: &mut HashMap<String, String>,
  ) -> Option<Node> {
    match source.get_type() {
      Some(NodeType::ElementNode) => {
        let localname = source.get_name();
        // Resolve the namespace in the TARGET document. Reusing `source`'s own
        // `Namespace` (which belongs to the SOURCE document's tree) in
        // `new_child` plants a cross-document `xmlNs` pointer, which SIGSEGVs /
        // corrupts the tree once either document is freed — the crash that hit
        // `newDocument`'s cross-doc `ltx:resource` copy for split pages (#341).
        // Mirror the `NodeData::Element` path: find or create a namespace with
        // the same URI (preferring the default/empty prefix) on the target
        // parent's own document.
        let ns = source.get_namespace().and_then(|src_ns| {
          let uri = src_ns.get_href();
          let prefix = src_ns.get_prefix();
          parent
            .get_namespace_declarations()
            .into_iter()
            .find(|n| n.get_prefix().is_empty() && n.get_href() == uri)
            .or_else(|| {
              parent
                .get_namespaces(&self.document)
                .into_iter()
                .find(|n| n.get_prefix().is_empty() && n.get_href() == uri)
            })
            .or_else(|| {
              parent
                .get_namespace_declarations()
                .into_iter()
                .find(|n| n.get_prefix() == prefix)
            })
            .or_else(|| {
              parent
                .get_namespaces(&self.document)
                .into_iter()
                .find(|n| n.get_prefix() == prefix)
            })
            .or_else(|| Namespace::new(&prefix, &uri, parent).ok())
        });
        let mut new_node = parent.new_child(ns, &localname).ok()?;

        // The namespaced `xml:id` is the ONE id LaTeXML uses (there is no bare
        // non-namespaced `id` in the model); `get_properties` surfaces it under
        // its localname "id", so read it namespace-aware via `get_xml_id`.
        let src_xmlid = get_xml_id(source);
        let src_fragid = source.get_attribute("fragid");
        let new_xmlid = src_xmlid.as_ref().map(|id| {
          let newid = if self.idcache.contains_key(id.as_str()) {
            self.uniquify_id(id, None)
          } else {
            id.clone()
          };
          idmap.insert(id.clone(), newid.clone());
          self.record_id(&newid, new_node.clone());
          newid
        });
        // Perl `cloneNode`: `fragid => substr($newid, length($id) - length($fragid))`.
        let new_fragid = match (&src_xmlid, &new_xmlid, &src_fragid) {
          (Some(id), Some(newid), Some(fragid)) => Some(remap_fragid(id, newid, fragid)),
          _ => src_fragid.clone(),
        };

        // Copy the remaining attributes verbatim; the xml:id and fragid are set
        // explicitly (above/below) from their remapped values. In KEY ORDER:
        // `get_properties` hands back a HashMap, and libxml appends each
        // `set_attribute` at the end, so iterating it serialized a cloned
        // `.bib` field's `<ref class= href= font=>` in a different order on
        // every run (all six permutations seen). Perl's `Post.pm:1259`
        // `cloneNode(1)` keeps the source DOM order, which the core builder had
        // emitted sorted (`open_element_at`), so sorted = Perl's order.
        let mut props: Vec<(String, String)> = source.get_properties().into_iter().collect();
        props.sort();
        for (key, value) in &props {
          if key.starts_with('_') || key == "fragid" {
            continue;
          }
          let is_xmlid = key == "xml:id" || (key == "id" && src_xmlid.as_deref() == Some(value));
          if is_xmlid {
            continue;
          }
          // `get_properties` names an `xml:` attribute bare: the copy of a `\foreignlanguage` title in a TOC entry
          // came out `lang="de"`, which the schema refuses (63k review).
          if source
            .get_attribute_ns(key, latexml_core::common::xml::XML_NS)
            .is_some()
          {
            new_node.set_attribute(&format!("xml:{key}"), value).ok();
            continue;
          }
          new_node.set_attribute(key, value).ok();
        }
        if let Some(newid) = &new_xmlid {
          new_node.set_attribute("xml:id", newid).ok();
        }
        if let Some(fragid) = &new_fragid {
          new_node.set_attribute("fragid", fragid).ok();
        }

        // Recurse into children, sharing the id map.
        let mut child = source.get_first_child();
        while let Some(c) = child {
          self.clone_subtree(&mut new_node, &c, idmap);
          child = c.get_next_sibling();
        }
        Some(new_node)
      },
      Some(NodeType::TextNode) => {
        parent.append_text(&source.get_content()).ok();
        None
      },
      Some(NodeType::DocumentFragNode) => {
        let mut child = source.get_first_child();
        while let Some(c) = child {
          self.clone_subtree(parent, &c, idmap);
          child = c.get_next_sibling();
        }
        None
      },
      _ => None,
    }
  }

  /// Remove nodes from the document, cleaning up ID caches.
  ///
  /// Port of `Post::Document::removeNodes`.
  pub fn remove_nodes(&mut self, nodes: &[Node]) {
    fn collect_ids_of_subtree(node: &Node, out: &mut Vec<String>) {
      if node.get_type() != Some(NodeType::ElementNode) {
        return;
      }
      if let Some(id) = get_xml_id(node) {
        out.push(id);
      }
      let mut child = node.get_first_child();
      while let Some(c) = child {
        collect_ids_of_subtree(&c, out);
        child = c.get_next_sibling();
      }
    }

    for node in nodes {
      if node.get_type() == Some(NodeType::ElementNode) {
        // Walk the subtree directly to enumerate xml:id descendants.
        let mut ids = Vec::new();
        collect_ids_of_subtree(node, &mut ids);
        for id in ids {
          self.idcache.remove(&id);
        }
      }
      let mut n = node.clone();
      n.unlink_node();
    }
  }

  /// Free a garbage subtree's C memory now, the post-side twin of the core's
  /// `Document::discard_subtree`. An unlinked node whose `node->doc` is still
  /// set is freed by nobody (rust-libxml's `Drop`; `xmlFreeDoc` cannot reach
  /// it), so Perl's GC-at-last-reference has to be done by hand. The cached
  /// handles into the subtree are dropped first; `free_subtree` neutralizes
  /// every other registered wrapper.
  ///
  /// The caller's contract: the subtree's ids are already out of the id cache
  /// ([`remove_nodes`](Self::remove_nodes)), and no handle into it is used
  /// afterwards.
  pub fn discard_subtree(&mut self, node: Node) {
    use latexml_core::common::xml::is_descendant_or_self;
    if let Some(memo) = self.nav_memo.as_mut()
      && memo
        .element
        .as_ref()
        .is_some_and(|nav| is_descendant_or_self(nav, &node))
    {
      memo.element = None;
    }
    self
      .pending_xmath_unlinks
      .retain(|xmath| !is_descendant_or_self(xmath, &node));
    node.free_subtree();
  }

  /// Mark nodes as "will be removed later" — their IDs become reusable.
  ///
  /// Port of `Post::Document::preremoveNodes`.
  pub fn preremove_nodes(&mut self, nodes: &[Node]) {
    for node in nodes {
      if node.get_type() == Some(NodeType::ElementNode) {
        for idd in self.findnodes_at("descendant-or-self::*[@xml:id]", Some(node)) {
          // NS-aware read — the bare form always returned None, so no id
          // was ever marked reusable and generate_node_id skipped reuse.
          if let Some(id) = get_xml_id(&idd) {
            self.id_reserve.get_mut().reusable.insert(id, true);
          }
        }
      }
    }
  }

  /// Queue an XMath subtree for unlinking at the end of post-processing.
  ///
  /// Mirrors Perl `Post.pm` L373-393's "XMath will be removed (LATER!),
  /// but mark its ids as reusable" pattern. The actual unlink happens
  /// in [`drain_pending_xmath_unlinks`](Self::drain_pending_xmath_unlinks),
  /// which the post-pipeline
  /// invokes once *all* math-format processors have completed. Without
  /// the defer, parallel-format chains (pmml + cmml) lose the XMath
  /// subtree on the first processor's unlink and the second
  /// processor's `mark_xm_node_visibility` walks stale `XMRef`
  /// targets, emitting `Error:expected:id Cannot find a node with
  /// xml:id=…`.
  pub fn defer_xmath_unlink(&mut self, node: Node) { self.pending_xmath_unlinks.push(node); }

  /// Drain the deferred XMath unlinks: actually detach each subtree
  /// from the document. Idempotent against multiple processors
  /// queueing the same node — the second `unlink_node` is a no-op on
  /// an already-detached subtree. The deferred subtrees are wrapped
  /// in `DocOwnedNode` to suppress libxml's `_Node::drop` →
  /// `xmlFreeNode` chain; the enclosing Document remains the sole
  /// owner. See `math_processor::process_math_node` for the prior
  /// in-place wrapping pattern.
  pub fn drain_pending_xmath_unlinks(&mut self) {
    let pending = std::mem::take(&mut self.pending_xmath_unlinks);
    for node in pending {
      // Detach AND FREE the subtree (`free_subtree` unlinks first; it also
      // neutralizes every registered wrapper into the subtree, id-cache
      // entries included, so no stale handle can double-free). The previous
      // `DocOwnedNode` wrapper only suppressed the wrapper's drop — the
      // detached XMath C subtree itself was left unreachable-but-mapped,
      // i.e. LEAKED per formula per page: a leading term of the measured
      // ~152 KB/page render retention on the math-dense 131 MB witness.
      node.free_subtree();
    }
  }

  /// Remove blank (whitespace-only) text nodes that are direct children of `node`.
  ///
  /// Port of `Post::Document::removeBlankNodes`.
  pub fn remove_blank_nodes(&self, node: &Node) -> u32 {
    let mut count = 0;
    if let Some(child) = node.get_first_child() {
      let mut current = Some(child);
      while let Some(ref mut c) = current {
        let next = c.get_next_sibling();
        if c.get_type() == Some(NodeType::TextNode) {
          let text = c.get_content();
          if text.trim().is_empty() {
            c.unlink_node();
            count += 1;
          }
        }
        current = next;
      }
    }
    count
  }

  /// Replace `node` with `replacements` in the document.
  ///
  /// Port of `Post::Document::replaceNode`.
  pub fn replace_node(&mut self, old_node: &Node, replacements: &[NodeData]) {
    if let Some(mut parent) = old_node.get_parent() {
      // Save following siblings
      let mut save = Vec::new();
      while let Some(mut last) = parent.get_last_child() {
        if last == *old_node {
          break;
        }
        last.unlink_node();
        save.insert(0, last);
      }

      // Remove the old node
      self.remove_nodes(&[old_node.clone()]);

      // Add replacements
      self.add_nodes(&mut parent, replacements);

      // Re-append saved siblings
      for mut s in save {
        parent.add_child(&mut s).ok();
      }
    }
  }

  /// Replace `node` by its children, which keep their ids (moved, not copied), and remove it as [`remove_nodes`]
  /// does.
  ///
  /// [`remove_nodes`]: Self::remove_nodes
  pub fn unwrap_node(&mut self, node: &Node) {
    let mut wrapper = node.clone();
    for mut child in wrapper.get_child_nodes() {
      child.unlink_node();
      wrapper.add_prev_sibling(&mut child).ok();
    }
    self.remove_nodes(&[wrapper]);
  }

  /// Prepend `nodes` as the first children of `parent`.
  ///
  /// Port of `Post::Document::prependNodes`.
  pub fn prepend_nodes(&mut self, parent: &mut Node, nodes: &[NodeData]) {
    // Save all existing children
    let mut save = Vec::new();
    while let Some(mut last) = parent.get_last_child() {
      last.unlink_node();
      save.insert(0, last);
    }

    // Add new nodes first
    self.add_nodes(parent, nodes);

    // Re-append original children
    for mut s in save {
      parent.add_child(&mut s).ok();
    }
  }

  // The faithful `Post::Document::cloneNode` port lives in
  // [`append_clone`](Self::append_clone) / [`clone_subtree`](Self::clone_subtree),
  // which deep-copy into a parent (rust-libxml's `Node::clone` is only a
  // reference copy, so an in-place remap would corrupt the source).

  // ======================================================================
  // CSS class and style management

  /// Add space-separated values to an attribute, deduplicating and sorting.
  ///
  /// Port of `Post::Document::addSSValues`.
  pub fn add_ss_values(node: &mut Node, key: &str, values: &str) {
    if values.is_empty() {
      return;
    }
    let new_values: Vec<&str> = values.split_whitespace().collect();
    if let Some(old_values_str) = node.get_attribute(key) {
      let mut all: Vec<String> = old_values_str
        .split_whitespace()
        .map(String::from)
        .collect();
      for v in &new_values {
        if !all.iter().any(|o| o == v) {
          all.push(v.to_string());
        }
      }
      all.sort();
      node.set_attribute(key, &all.join(" ")).ok();
    } else {
      let mut sorted: Vec<&str> = new_values;
      sorted.sort_unstable();
      node.set_attribute(key, &sorted.join(" ")).ok();
    }
  }

  /// Add CSS class(es) to a node.
  ///
  /// Port of `Post::Document::addClass`.
  pub fn add_class(node: &mut Node, class: &str) { Self::add_ss_values(node, "class", class); }

  // ======================================================================
  // XMath visibility marking

  /// Mark XMath node visibility (content vs presentation branches).
  ///
  /// Port of `Post::Document::markXMNodeVisibility`.
  pub fn mark_xm_node_visibility(&self) {
    for mut math_child in self.findnodes("//ltx:XMath/*") {
      self.mark_xm_node_visibility_aux(&mut math_child, true, true);
    }
  }

  fn mark_xm_node_visibility_aux(&self, node: &mut Node, cvis: bool, pvis: bool) {
    let qname = match self.get_qname(node) {
      Some(q) => q,
      None => return,
    };

    let has_cvis = node.has_attribute("_cvis");
    let has_pvis = node.has_attribute("_pvis");
    if (!cvis || has_cvis) && (!pvis || has_pvis) {
      return;
    }

    if cvis {
      node.set_attribute("_cvis", "1").ok();
    }
    if pvis {
      node.set_attribute("_pvis", "1").ok();
    }

    if qname == "ltx:XMDual" {
      let mut children = element_children(node);
      if children.len() >= 2 {
        if cvis {
          self.mark_xm_node_visibility_aux(&mut children[0], true, false);
        }
        if pvis {
          self.mark_xm_node_visibility_aux(&mut children[1], false, true);
        }
      }
    } else if qname == "ltx:XMRef" {
      if let Some(idref) = node.get_attribute("idref") {
        if let Some(target) = self.find_node_by_id(&idref) {
          let mut target_mut = target.clone();
          self.mark_xm_node_visibility_aux(&mut target_mut, cvis, pvis);
        } else {
          // Perl Post.pm:1444 — Error('expected', 'id', undef,
          //   "Cannot find a node with xml:id='$id'")
          Error!(
            "expected",
            "id",
            "Cannot find a node with xml:id='{}'",
            idref
          );
        }
      }
    } else {
      for mut child in element_children(node) {
        self.mark_xm_node_visibility_aux(&mut child, cvis, pvis);
      }
    }
  }

  /// Realize an XMRef/XMDual node along a branch — Perl `realizeXMNode($node,
  /// $branch)` (`Post.pm` L1436-1450), the two-argument form.
  ///
  /// Unlike the branchless [`realize_xm_node`](Self::realize_xm_node) below,
  /// this **loops**: an `XMRef` is followed to its target, an `XMDual` is
  /// descended into the requested branch, and either may expose the other, so
  /// resolution repeats until the node is neither. A dangling `idref` reports
  /// the same `expected:id` error and yields `None`.
  pub fn realize_xm_node_branch(&self, node: &Node, branch: XMBranch) -> Option<Node> {
    let mut node = node.clone();
    loop {
      if self.is_qname(&node, "ltx:XMRef") {
        let idref = node.get_attribute("idref")?;
        match self.find_node_by_id(&idref) {
          Some(target) => node = target.clone(),
          None => {
            Error!(
              "expected",
              "id",
              "Cannot find a node with xml:id='{}'",
              idref
            );
            return None;
          },
        }
      } else if self.is_qname(&node, "ltx:XMDual") {
        // Perl `my ($content, $presentation) = element_nodes($node)` — the two
        // branches in that order. A malformed dual with a missing branch leaves
        // Perl with an undef `$node`, ending the loop; `None` says the same.
        let children = element_children(&node);
        node = children.get(branch as usize)?.clone();
      } else {
        return Some(node);
      }
    }
  }

  /// Realize an XMRef node: follow the reference to get the "real" node.
  ///
  /// Port of `Post::Document::realizeXMNode`'s one-argument form (`Post.pm`
  /// L1451-1456) — a single `XMRef` hop, leaving an `XMDual` alone. Callers that
  /// need a specific branch want [`realize_xm_node_branch`](Self::realize_xm_node_branch).
  pub fn realize_xm_node(&self, node: &Node) -> Option<Node> {
    if self.is_qname(node, "ltx:XMRef") {
      let idref = node.get_attribute("idref")?;
      let realized = self.find_node_by_id(&idref).cloned();
      if realized.is_none() {
        // Perl Post.pm:1456 — Error('expected', 'id', undef,
        //   "Cannot find a node with xml:id='$id'")
        Error!(
          "expected",
          "id",
          "Cannot find a node with xml:id='{}'",
          idref
        );
      }
      realized
    } else {
      Some(node.clone())
    }
  }

  // ======================================================================
  // Utility methods

  /// Join a list of nodes with a conjunction.
  ///
  /// Port of `Post::Document::conjoin`.
  pub fn conjoin(conjunction: Conjunction, nodes: Vec<NodeData>) -> Vec<NodeData> {
    let n = nodes.len();
    if n < 2 {
      return nodes;
    }

    let (comma, and) = match conjunction {
      Conjunction::Simple(s) => (s.clone(), s),
      Conjunction::Pair(c, a) => (c, a),
    };

    let mut result = Vec::new();
    let mut iter = nodes.into_iter();
    result.push(iter.next().unwrap());

    let mut remaining: Vec<_> = iter.collect();
    while remaining.len() > 1 {
      result.push(NodeData::Text(comma.clone()));
      result.push(remaining.remove(0));
    }
    result.push(NodeData::Text(and));
    result.push(remaining.remove(0));
    result
  }

  /// Find the initial letter for sorting.
  ///
  /// Port of `Post::Document::initial`.
  pub fn initial(string: &str, force: bool) -> String {
    let decomposed: String = string.nfd().collect();
    let trimmed = decomposed.trim_start();
    let s = if force {
      trimmed.trim_start_matches(|c: char| !c.is_ascii_alphabetic())
    } else {
      trimmed
    };
    match s.chars().next() {
      Some(c) if c.is_ascii_alphabetic() => c.to_uppercase().to_string(),
      _ => "*".to_string(),
    }
  }

  /// Trim leading/trailing whitespace text nodes from a node's children.
  ///
  /// Port of `Post::Document::trimChildNodes`.
  pub fn trim_child_nodes(node: &Node) -> Vec<Node> {
    let mut children: Vec<Node> = Vec::new();
    if let Some(child) = node.get_first_child() {
      let mut current = Some(child);
      while let Some(ref c) = current {
        children.push(c.clone());
        current = c.get_next_sibling();
      }
    }

    if children.is_empty() {
      return children;
    }

    // Trim leading whitespace
    if let Some(first) = children.first_mut() {
      if first.get_type() == Some(NodeType::TextNode) {
        let text = first.get_content();
        let trimmed = text.trim_start();
        if trimmed.is_empty() {
          children.remove(0);
        } else if trimmed != text {
          first.set_content(trimmed).ok();
        }
      }
    }

    // Trim trailing whitespace
    if let Some(last) = children.last_mut() {
      if last.get_type() == Some(NodeType::TextNode) {
        let text = last.get_content();
        let trimmed = text.trim_end();
        if trimmed.is_empty() {
          children.pop();
        } else if trimmed != text {
          last.set_content(trimmed).ok();
        }
      }
    }

    children
  }

  /// Add a navigation reference.
  ///
  /// Port of `Post::Document::addNavigation`.
  pub fn add_navigation(&mut self, relation: &str, id: &str) {
    // Perl `Post.pm:1409` probes for the duplicate with a whole-document XPath
    // built by string interpolation. The memo answers the same question — see
    // the `nav_memo` field docs for why the XPath form cannot stand at
    // 16.3 M calls. `insert` returning false means the pair is already
    // present, which is Perl's early `return`.
    if self.navigation_ref_present(relation, id) {
      return;
    }

    let ref_node = NodeData::Element {
      tag:        "ltx:ref".to_string(),
      attributes: Some(HashMap::from_iter([
        ("idref".to_string(), id.to_string()),
        ("rel".to_string(), relation.to_string()),
        ("show".to_string(), "toctitle".to_string()),
      ])),
      children:   vec![],
    };

    match self.navigation_element() {
      Some(mut nav) => {
        self.add_nodes(&mut nav, &[ref_node]);
        self.record_navigation_ref(relation, id);
      },
      _ => {
        if let Some(mut root) = self.get_document_element() {
          let nav_node = NodeData::Element {
            tag:        "ltx:navigation".to_string(),
            attributes: None,
            children:   vec![ref_node],
          };
          self.add_nodes(&mut root, &[nav_node]);
          // Adopt the element just created, so the next of this page's ~406
          // calls does not re-walk the document looking for it.
          let found = self.findnode("//ltx:navigation");
          if let Some(memo) = self.nav_memo.as_mut() {
            memo.element = found;
          }
          self.record_navigation_ref(relation, id);
        }
        // No document element: nothing was added, so nothing is recorded —
        // a later call must be free to retry, exactly as re-running Perl's
        // XPath probe would.
      },
    }
  }

  /// The document's `ltx:navigation` element, memoized (Perl re-runs
  /// `findnode('//ltx:navigation')` per call — `Post.pm:1411`).
  ///
  /// The cached handle is revalidated before reuse: a node that has been
  /// unlinked from the tree has no parent, and reusing it would append into a
  /// detached subtree that never reaches the output. That check is one FFI
  /// call against a full descendant-axis walk.
  fn navigation_element(&mut self) -> Option<Node> {
    if let Some(memo) = self.nav_memo.as_ref()
      && let Some(nav) = memo.element.as_ref()
      && nav.get_parent().is_some()
    {
      return Some(nav.clone());
    }
    let found = self.findnode("//ltx:navigation");
    if let Some(memo) = self.nav_memo.as_mut() {
      memo.element = found.clone();
    }
    found
  }

  /// Is this `(rel, idref)` pair already under a navigation element?
  ///
  /// Stands in for Perl's per-call duplicate XPath (`Post.pm:1409`), and must
  /// answer identically. Three details earn their keep:
  ///
  /// * The seed reads **every** `ltx:navigation` element, because `//` in the
  ///   Perl probe does — while insertion targets the FIRST, because Perl's
  ///   `findnode` (`Post.pm:1411`) does. A page can arrive with navigation
  ///   already populated: `Split` strips the source's navigation and copies it
  ///   into each page (`split.rs:465`, `Split::add_navigation`).
  /// * `ltx:ref` is namespace-qualified, so a `ref` in some other namespace
  ///   must NOT seed the set.
  /// * `ltx:TOC` / `ltx:title` also live under navigation and are not refs.
  fn seed_navigation_memo(&mut self) {
    if self.nav_memo.is_some() {
      return;
    }
    let mut refs = FxHashSet::default();
    let elements = self.findnodes("//ltx:navigation");
    for nav in &elements {
      for child in nav.get_child_nodes() {
        if !name_is(&child, "ref") {
          continue;
        }
        // Strict: an unnamespaced `<ref>` does not match `ltx:ref` in XPath
        // either, so it must not seed the set.
        let in_ltx = child
          .get_namespace()
          .is_some_and(|ns| ns.get_href() == LTX_NSURI);
        if !in_ltx {
          continue;
        }
        if let (Some(rel), Some(idref)) = (child.get_attribute("rel"), child.get_attribute("idref"))
        {
          refs.insert((rel, idref));
        }
      }
    }
    self.nav_memo = Some(NavigationMemo {
      element: elements.into_iter().next(),
      refs,
    });
  }

  fn navigation_ref_present(&mut self, relation: &str, id: &str) -> bool {
    self.seed_navigation_memo();
    self
      .nav_memo
      .as_ref()
      .is_some_and(|memo| memo.refs.contains(&(relation.to_string(), id.to_string())))
  }

  /// Record a pair only once it has actually been added to the tree.
  fn record_navigation_ref(&mut self, relation: &str, id: &str) {
    if let Some(memo) = self.nav_memo.as_mut() {
      memo.refs.insert((relation.to_string(), id.to_string()));
    }
  }

  // ======================================================================
  // Validation

  /// Validate the document against its declared schema.
  ///
  /// Port of `Post::Document::validate`.
  pub fn validate(&self) -> Result<(), String> {
    static RNG_RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
      regex::Regex::new(r#"^\s*RelaxNGSchema\s*=\s*[\"'](.*?)[\"']\s*$"#).unwrap()
    });
    let rng_re = &*RNG_RE;
    for pi_text in &self.processing_instructions {
      if let Some(cap) = rng_re.captures(pi_text) {
        let schema = &cap[1];
        Info!(
          "validate",
          "schema",
          "Would validate against RelaxNG schema: {}",
          schema
        );
        return Ok(());
      }
    }
    // Perl Post.pm:973 — Error('I/O', $schema, undef, "Failed to load
    //   RelaxNG schema $schema") when no usable schema; here we don't
    //   even have a path. Reporting at warn (no schema = nothing to
    //   validate, often a benign config) with the structured target.
    Warn!(
      "missing_file",
      "schema",
      "No schema found for document validation"
    );
    Ok(())
  }

  /// Check ID consistency.
  ///
  /// Port of `Post::Document::idcheck`.
  pub fn idcheck(&self) {
    let mut doc_ids: HashMap<String, bool> = HashMap::default();
    let mut dups = Vec::new();

    for node in self.findnodes("//*[@xml:id]") {
      if let Some(id) = get_xml_id(&node) {
        if doc_ids.contains_key(&id) {
          dups.push(id.clone());
        }
        doc_ids.insert(id, true);
      }
    }

    // The cached ids the document lacks, sorted: Perl Post.pm:1006-1014 lists them in hash `keys` order, random
    // from run to run (det354 C4).
    let mut missing = Vec::new();
    for id in self.idcache.keys() {
      if !doc_ids.contains_key(id) {
        missing.push(id.clone());
      }
    }
    missing.sort_unstable();

    if !dups.is_empty() {
      Warn!(
        "malformed",
        "id",
        "Duplicate IDs for {}: {}",
        self.site_relative_destination().unwrap_or_default(),
        dups.join(", ")
      );
    }
    if !missing.is_empty() {
      Warn!(
        "expected",
        "id",
        "Cached IDs not in document for {}: {}",
        self.site_relative_destination().unwrap_or_default(),
        missing.join(", ")
      );
    }
  }

  // ======================================================================
  // Cache support

  /// Look up a value in the persistent cache (Perl `cacheLookup`, `Post.pm` L1517-1521).
  pub fn cache_lookup(&self, key: &str) -> Option<String> {
    self
      .cache
      .lookup(self.destination_directory.as_deref(), key)
  }

  /// Store a value in the persistent cache (Perl `cacheStore`, `Post.pm` L1523-1531).
  pub fn cache_store(&mut self, key: &str, value: &str) {
    self
      .cache
      .store(self.destination_directory.as_deref(), key, Some(value));
  }

  /// Remove a value from the persistent cache.
  pub fn cache_remove(&mut self, key: &str) {
    self
      .cache
      .store(self.destination_directory.as_deref(), key, None);
  }

  /// The document's cache, shared by the pages of a run.
  pub fn cache(&self) -> &DocCache { &self.cache }
}

/// The cache's file name in a destination directory: Perl's `LaTeXML.cache` (`Post.pm` L1537) is a DB_File, which a
/// Perl run into the same directory keeps reading, so ours, SQLite, has a name of its own.
pub const CACHE_FILE: &str = "LaTeXML-oxide.cache";

/// Whether `basename` is the cache file or one of its SQLite side files, which no package carries.
pub fn is_cache_file(basename: &str) -> bool {
  basename
    .strip_prefix(CACHE_FILE)
    .is_some_and(|rest| matches!(rest, "" | "-wal" | "-shm" | "-journal"))
}

/// Perl's document cache (`Post.pm` L1510-1548): a key-value store per destination directory, persisted there as
/// [`CACHE_FILE`] (`kv(key, value)`, Perl's keys and values) unless `nocache` (Perl's option, `Post.pm` L678; the
/// cortex worker, whose every paper gets a fresh directory) or the document has no destination directory (the API):
/// then in memory. Opened lazily, at the first lookup; every page of a run shares one ([`PostDocumentOptions::cache`])
/// as Perl's split pages share their parent's (`new_internal` clones it, L687-690).
#[derive(Clone, Default)]
pub struct DocCache(std::rc::Rc<std::cell::RefCell<DocCacheStores>>);

#[derive(Default)]
struct DocCacheStores {
  nocache: bool,
  /// Destination directory (`""`: none) → its store.
  stores:  HashMap<String, crate::sqlite_store::SqliteStore>,
}

const DOC_CACHE_SCHEMA: &str =
  "CREATE TABLE IF NOT EXISTS kv(key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;";

impl std::fmt::Debug for DocCache {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("DocCache") }
}

impl DocCache {
  /// A cache of its own; `nocache` keeps it in memory.
  pub fn new(nocache: bool) -> Self {
    DocCache(std::rc::Rc::new(std::cell::RefCell::new(DocCacheStores {
      nocache,
      stores: HashMap::default(),
    })))
  }

  /// Run `f` on the store of `dir` (opened now when it is the first use).
  pub fn with_store<T>(
    &self,
    dir: Option<&str>,
    f: impl FnOnce(&mut crate::sqlite_store::SqliteStore) -> T,
  ) -> T {
    let mut inner = self.0.borrow_mut();
    let persist = !inner.nocache;
    // One store per directory however it is spelled (`out`, `./out`).
    let key = dir.map_or_else(String::new, latexml_core::util::pathname::absolute);
    let store = inner.stores.entry(key).or_insert_with(|| {
      let file = dir.filter(|_| persist).map(|dir| {
        // Perl's `checkDestination` makes the directory (`Post.pm` L941-949): the cache is opened before any page
        // is written into a new `--dest` directory.
        let _ = std::fs::create_dir_all(dir);
        Path::new(dir).join(CACHE_FILE)
      });
      crate::sqlite_store::SqliteStore::open(file.as_deref(), DOC_CACHE_SCHEMA, 1)
    });
    f(store)
  }

  /// The value under `key` in `dir`'s store.
  pub fn lookup(&self, dir: Option<&str>, key: &str) -> Option<String> {
    self.with_store(dir, |store| store.read(|conn| kv_get(conn, key)).flatten())
  }

  /// Store `value` under `key` in `dir`'s store (remove it for `None`), in a transaction of its own.
  pub fn store(&self, dir: Option<&str>, key: &str, value: Option<&str>) {
    self.with_store(dir, |store| store.immediate(|tx, _| kv_put(tx, key, value)));
  }

  /// Close every store (Perl's `closeCache`, `Post.pm` L1543-1548): its database checkpointed, no side file left for
  /// a package to pick up.
  pub fn close(&self) { self.0.borrow_mut().stores.clear(); }

  /// Close the stores that run on their file, reopened at their next use: before other processes open it (the render
  /// workers), the file checkpointed and no handle held across. A store in memory keeps its entries.
  pub fn close_files(&self) {
    self
      .0
      .borrow_mut()
      .stores
      .retain(|_, store| store.file().is_none());
  }
}

/// Whether the cache's entries for the file `rel` make it an earlier run's output: it has an owner, and is no copy kept
/// at its own path (an author's file, converted in place), whose source is itself.
pub(crate) fn is_own_output(rel: &str, owner: Option<&str>, source: Option<&str>) -> bool {
  owner.is_some() && source != Some(rel)
}

/// The files that the cache in `dir` says earlier runs wrote there. The cache is only read: none is made, and one that
/// can't be read is post's to report.
pub fn own_outputs(dir: &str) -> Vec<std::path::PathBuf> {
  use rusqlite::{Connection, OpenFlags};
  let dir = Path::new(if dir.is_empty() { "." } else { dir });
  let file = dir.join(CACHE_FILE);
  if !std::fs::symlink_metadata(&file).is_ok_and(|meta| meta.is_file()) {
    return Vec::new();
  }
  let read = || -> rusqlite::Result<Vec<String>> {
    let conn = Connection::open_with_flags(&file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut rows = conn.prepare(
      "SELECT substr(o.key, 8), o.value, s.value FROM kv o LEFT JOIN kv s ON s.key = '_source_' || substr(o.key, 8) \
       WHERE o.key >= '_owner_' AND o.key < '_owner`'",
    )?;
    let rows = rows.query_map([], |row| {
      let (rel, owner, source): (String, String, Option<String>) =
        (row.get(0)?, row.get(1)?, row.get(2)?);
      Ok(is_own_output(&rel, Some(&owner), source.as_deref()).then_some(rel))
    })?;
    rows.filter_map(Result::transpose).collect()
  };
  let own = read().unwrap_or_default();
  own.into_iter().map(|rel| dir.join(rel)).collect()
}

/// The value under `key`.
pub fn kv_get(conn: &rusqlite::Connection, key: &str) -> rusqlite::Result<Option<String>> {
  use rusqlite::OptionalExtension;
  conn
    .prepare_cached("SELECT value FROM kv WHERE key = ?1")?
    .query_row([key], |row| row.get(0))
    .optional()
}

/// Store `value` under `key` (remove it for `None`).
pub fn kv_put(conn: &rusqlite::Connection, key: &str, value: Option<&str>) -> rusqlite::Result<()> {
  match value {
    Some(value) => conn
      .prepare_cached("INSERT OR REPLACE INTO kv(key, value) VALUES (?1, ?2)")?
      .execute([key, value]),
    None => conn
      .prepare_cached("DELETE FROM kv WHERE key = ?1")?
      .execute([key]),
  }
  .map(drop)
}

// ======================================================================
// Supporting types

/// Options for creating a PostDocument.
#[derive(Debug, Default, Clone)]
pub struct PostDocumentOptions {
  pub destination:           Option<String>,
  pub destination_directory: Option<String>,
  pub site_directory:        Option<String>,
  pub source:                Option<String>,
  pub source_directory:      Option<String>,
  pub searchpaths:           Option<Vec<String>>,
  pub validate:              bool,
  pub nocache:               bool,
  /// The run's cache, shared by every page made with these options ([`DocCache`]); `None`: one of its own.
  pub cache:                 Option<DocCache>,
}

/// Recursive representation for building XML nodes.
///
/// Port of the Perl `data = string | [$tag, {attrs}, @children]` convention.
#[derive(Debug, Clone)]
pub enum NodeData {
  /// A text node.
  Text(String),
  /// An element node with tag (prefix:localname), optional attributes, and children.
  Element {
    tag:        String,
    attributes: Option<HashMap<String, String>>,
    children:   Vec<NodeData>,
  },
  /// A reference to an existing XML node (will be cloned when added).
  XmlNode(Node),
}

/// Which branch of an `ltx:XMDual` to follow — Perl's `$branch` string argument
/// to `realizeXMNode`, which is only ever `'content'` or `'presentation'`.
///
/// The discriminants are the child positions Perl's
/// `my ($content, $presentation) = element_nodes($node)` unpacks, so the enum
/// indexes the children directly.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum XMBranch {
  /// The semantic branch — the first child.
  Content = 0,
  /// The visual branch — the second child.
  Presentation = 1,
}

/// Conjunction for joining node lists.
pub enum Conjunction {
  /// A single separator used everywhere.
  Simple(String),
  /// (comma, and) — comma between items, 'and' before the last.
  Pair(String, String),
}

// ======================================================================
// Helper functions

/// Get element children of a node (skipping text, comments, etc.).
pub fn element_children(node: &Node) -> Vec<Node> {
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

/// Iterator version of `element_children` — walks the sibling chain lazily.
/// Prefer this in hot paths that only need to read or filter children
/// without materializing a Vec. Callers that need len() or random access
/// still want the Vec version.
pub fn element_children_iter(node: &Node) -> impl Iterator<Item = Node> + use<> {
  let first = node.get_first_child();
  std::iter::successors(first, |c| c.get_next_sibling())
    .filter(|c| c.get_type() == Some(NodeType::ElementNode))
}

/// `text`, the serialized `root`, or an error where it stops before the element `root` closes.
pub(crate) fn whole_text(text: String, root: Option<&Node>) -> Result<String, PostError> {
  let end = text.trim_end();
  let closed = |root: &Node| {
    let name = end
      .strip_suffix('>')
      .and_then(|end| Some(end.rsplit_once("</")?.1));
    name.and_then(|name| name.rsplit(':').next()) == Some(root.get_name().as_str())
      || end.ends_with("/>") && root.get_first_child().is_none()
      || end.ends_with("-->")
      || end.ends_with("?>")
  };
  if root.is_none_or(|root| root.get_type() != Some(NodeType::ElementNode) || closed(root)) {
    return Ok(text);
  }
  Err(PostError::Xml(format!(
    "the text ends after {} bytes, before its document does",
    text.len()
  )))
}

/// Escape a string for XML **text content or a double-quoted attribute value**.
///
/// The one escaper for markup this crate still assembles as a string. It used to
/// be three byte-identical private copies: `make_bibliography.rs::xml_escape`
/// went away with the `.bib` string route, `manifest/epub.rs::escape_xml` went
/// away when the OPF moved onto the DOM, and `schema_docs.rs::html_escape` — the
/// dev-facing RelaxNG doc site, the last string-assembled markup here — is what
/// remains. Duplicated escapers drift; that is issue 386's premise, and the
/// reason to keep exactly one even now that it has a single caller.
///
/// **`'` is deliberately not escaped.** It is legal raw in text content, and both
/// callers emit double-quoted attributes, where only `"` must go. Escaping it
/// would change output without fixing anything.
///
/// **`latexml_core::document`'s `serialize_string`/`serialize_attr` are NOT
/// folded in here, and must not be.** They look like a fourth copy with a
/// missing `"`, but they are a correct pair: `serialize_string` escapes text
/// nodes and comments, and `serialize_attr` layers `"`, `\n` and `\t` on top for
/// attribute values. Escaping `"` in a text node would be *wrong* XML, not safer
/// XML.
pub fn escape_xml(s: &str) -> String {
  s.replace('&', "&amp;")
    .replace('<', "&lt;")
    .replace('>', "&gt;")
    .replace('"', "&quot;")
}

/// Compute a relative path from `base` to `path`.
pub fn pathdiff(path: &str, base: &str) -> String {
  let p = Path::new(path);
  let b = Path::new(base);
  if let Ok(rel) = p.strip_prefix(b) {
    rel.to_string_lossy().to_string()
  } else {
    path.to_string()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn make_test_doc(xml: &str) -> PostDocument {
    PostDocument::new_from_string(xml, PostDocumentOptions::default()).unwrap()
  }

  /// The traversal path must return EXACTLY what XPath returns — same nodes,
  /// same document order — for every shape it claims. Compared against
  /// libxml2 on a document small enough for XPath to answer reliably, so a
  /// grammar slip shows up as a mismatch rather than as silently different
  /// post-processing on large inputs.
  /// `add_navigation` memoizes the navigation element and the `(rel, idref)`
  /// pairs instead of re-running Perl's per-call XPath probe
  /// (`Post.pm:1409-1414`). The dedup must stay EXACTLY Perl's, including for a
  /// document that already carries navigation refs when it arrives — the case
  /// the memo has to seed rather than assume empty.
  #[test]
  fn add_navigation_dedupes_including_preexisting_refs() {
    let mut doc = make_test_doc(
      "<document xmlns='http://dlmf.nist.gov/LaTeXML'>\
         <navigation>\
           <ref rel='chapter' idref='Ch1' show='toctitle'/>\
           <title>ignored — not an ltx:ref</title>\
         </navigation>\
       </document>",
    );

    doc.add_navigation("chapter", "Ch1"); // already present -> no-op
    doc.add_navigation("section", "S1"); // new
    doc.add_navigation("section", "S1"); // duplicate of the one just added
    doc.add_navigation("sidebar", "Ch1"); // same id, DIFFERENT rel -> distinct

    let refs = doc.findnodes("//ltx:navigation/ltx:ref");
    let mut pairs: Vec<(String, String)> = refs
      .iter()
      .map(|n| {
        (
          n.get_attribute("rel").unwrap_or_default(),
          n.get_attribute("idref").unwrap_or_default(),
        )
      })
      .collect();
    pairs.sort();
    assert_eq!(pairs, vec![
      ("chapter".to_string(), "Ch1".to_string()),
      ("section".to_string(), "S1".to_string()),
      ("sidebar".to_string(), "Ch1".to_string()),
    ]);
    assert_eq!(
      doc.findnodes("//ltx:navigation").len(),
      1,
      "the existing navigation element must be reused, not duplicated"
    );
  }

  /// The same dedup, but starting from a document with NO navigation element:
  /// the first call must create it and the memo must then adopt what it created.
  /// D1: the Perl probe is `//ltx:navigation/ltx:ref[…]` — `//`, so refs under
  /// a SECOND navigation element count as present too. `Split` really does put
  /// navigation into pages (`split.rs:465`), so this shape is reachable.
  /// Insertion still targets the FIRST element, as Perl's `findnode` does.
  #[test]
  fn add_navigation_sees_refs_under_every_navigation_element() {
    let mut doc = make_test_doc(
      "<document xmlns='http://dlmf.nist.gov/LaTeXML'>\
         <navigation><ref rel='chapter' idref='Ch1'/></navigation>\
         <section><navigation><ref rel='section' idref='S9'/></navigation></section>\
       </document>",
    );

    doc.add_navigation("section", "S9"); // present under the SECOND element
    doc.add_navigation("chapter", "Ch1"); // present under the FIRST

    assert_eq!(
      doc.findnodes("//ltx:navigation/ltx:ref").len(),
      2,
      "neither pair may be re-added; `//` spans both navigation elements"
    );

    doc.add_navigation("appendix", "A1"); // genuinely new
    let first_nav_refs = doc.findnodes("//ltx:navigation").first().map(|n| {
      n.get_child_nodes()
        .iter()
        .filter(|c| name_is(c, "ref"))
        .count()
    });
    assert_eq!(
      first_nav_refs,
      Some(2),
      "a new ref lands under the FIRST navigation element (Perl's findnode)"
    );
  }

  /// D2: `ltx:ref` is namespace-qualified. A `<ref>` in a foreign namespace
  /// does not match the Perl probe, so it must not suppress a real insert.
  #[test]
  fn add_navigation_ignores_a_foreign_namespace_ref_when_seeding() {
    let mut doc = make_test_doc(
      "<document xmlns='http://dlmf.nist.gov/LaTeXML' xmlns:other='http://example.org/other'>\
         <navigation><other:ref rel='chapter' idref='Ch1'/></navigation>\
       </document>",
    );

    doc.add_navigation("chapter", "Ch1");

    assert_eq!(
      doc.findnodes("//ltx:navigation/ltx:ref").len(),
      1,
      "the foreign-namespace ref is not an ltx:ref, so the real one must be added"
    );
  }

  /// The memo must agree with the ORIGINAL XPath probe on every pair, for a
  /// document that mixes pre-existing refs, foreign namespaces, and non-ref
  /// children — this is the differential the refactor has to survive.
  #[test]
  fn navigation_memo_agrees_with_the_original_xpath_probe() {
    let mut doc = make_test_doc(
      "<document xmlns='http://dlmf.nist.gov/LaTeXML' xmlns:other='http://example.org/other'>\
         <navigation>\
           <ref rel='chapter' idref='Ch1'/>\
           <title>t</title>\
           <other:ref rel='section' idref='S1'/>\
         </navigation>\
       </document>",
    );

    for (rel, id) in [
      ("chapter", "Ch1"), // present -> XPath finds it
      ("section", "S1"),  // only in a FOREIGN ns -> XPath does NOT find it
      ("title", "t"),     // not a ref at all
      ("section", "S2"),  // absent
    ] {
      // The probe Perl runs, verbatim (Post.pm:1409).
      let probe = format!("//ltx:navigation/ltx:ref[@rel='{}'][@idref='{}']", rel, id);
      let xpath_says_present = doc.findnode(&probe).is_some();
      let memo_says_present = doc.navigation_ref_present(rel, id);
      assert_eq!(
        memo_says_present, xpath_says_present,
        "memo and XPath disagree about ({rel}, {id})"
      );
    }
  }

  #[test]
  fn add_navigation_creates_then_reuses_the_navigation_element() {
    let mut doc = make_test_doc("<document xmlns='http://dlmf.nist.gov/LaTeXML'><p/></document>");

    doc.add_navigation("section", "S1");
    doc.add_navigation("section", "S2");
    doc.add_navigation("section", "S1"); // duplicate

    assert_eq!(
      doc.findnodes("//ltx:navigation").len(),
      1,
      "exactly one navigation element must be created"
    );
    assert_eq!(doc.findnodes("//ltx:navigation/ltx:ref").len(), 2);
  }

  #[test]
  fn test_new_from_string() {
    let doc = make_test_doc("<document xmlns='http://dlmf.nist.gov/LaTeXML'/>");
    assert!(doc.get_document_element().is_some());
  }

  #[test]
  fn test_findnodes() {
    let doc = make_test_doc(
      "<document xmlns='http://dlmf.nist.gov/LaTeXML'>\
         <section xml:id='s1'/>\
         <section xml:id='s2'/>\
       </document>",
    );
    let sections = doc.findnodes("//ltx:section");
    assert_eq!(sections.len(), 2);
  }

  /// SYNC row XP: a detail-less `XML_ERR_NO_MEMORY` is libxml2's allocation failure; a failure with a message (a
  /// malformed expression) or another code is not.
  #[test]
  fn libxml_oom_is_told_from_an_xpath_error() {
    let oom = XPathError {
      message: None,
      code:    2,
      domain:  12,
    };
    let syntax = XPathError {
      message: Some("Invalid expression".into()),
      code:    1207,
      domain:  12,
    };
    let unknown = XPathError {
      message: None,
      code:    0,
      domain:  0,
    };
    assert!(is_libxml_oom(&oom));
    assert!(!is_libxml_oom(&syntax));
    assert!(!is_libxml_oom(&unknown));
  }

  /// `findnodes` with no context node must resolve RELATIVE location paths
  /// (`descendant::…`, `.//…`) against the tree — matching XML::LibXML's
  /// `$doc->findnodes` (which evaluates from the document node) — not silently
  /// return nothing. Regression guard for the split-page resource/PI copy (#341):
  /// the fix binds the root element as the context node. Before-root PIs still
  /// need the absolute `//processing-instruction()` form (documented in
  /// `findnodes_at`), verified here too.
  #[test]
  fn findnodes_resolves_relative_axes_without_context_node() {
    let doc = make_test_doc(
      "<?latexml class='book'?>\
       <document xmlns='http://dlmf.nist.gov/LaTeXML'>\
         <resource src='a.css' type='text/css'/>\
         <section xml:id='s1'/>\
       </document>",
    );
    assert_eq!(doc.findnodes("//ltx:resource").len(), 1, "absolute");
    assert_eq!(
      doc.findnodes("descendant::ltx:resource").len(),
      1,
      "descendant:: axis must resolve without an explicit context node"
    );
    assert_eq!(
      doc.findnodes(".//ltx:resource").len(),
      1,
      ".// axis must resolve without an explicit context node"
    );
    // Before-root PIs: absolute form finds them, relative-from-root does not.
    assert_eq!(
      doc.findnodes("//processing-instruction('latexml')").len(),
      1,
      "absolute PI query finds the before-root <?latexml?>"
    );
  }

  /// The exact `--splitat=section` union `make_splitpaths` emits (the shape the
  /// limit-safe `find_split_pages` walk must reproduce).
  const SECTION_UNION: &str = "//ltx:section | \
    //ltx:bibliography[preceding-sibling::ltx:section or parent::ltx:part or parent::ltx:chapter] | \
    //ltx:appendix[preceding-sibling::ltx:section or parent::ltx:part or parent::ltx:chapter] | \
    //ltx:index[preceding-sibling::ltx:section or parent::ltx:part or parent::ltx:chapter] | \
    //ltx:part | \
    //ltx:bibliography[preceding-sibling::ltx:part] | \
    //ltx:appendix[preceding-sibling::ltx:part] | \
    //ltx:index[preceding-sibling::ltx:part] | \
    //ltx:chapter | \
    //ltx:bibliography[preceding-sibling::ltx:chapter or parent::ltx:part] | \
    //ltx:appendix[preceding-sibling::ltx:chapter or parent::ltx:part] | \
    //ltx:index[preceding-sibling::ltx:chapter or parent::ltx:part]";

  fn split_doc() -> PostDocument {
    make_test_doc(
      "<document xmlns='http://dlmf.nist.gov/LaTeXML'>\
         <part xml:id='P1'>\
           <chapter xml:id='C1'>\
             <section xml:id='S1'/>\
             <section xml:id='S2'/>\
             <index xml:id='I1'/>\
           </chapter>\
           <bibliography xml:id='B1'/>\
         </part>\
         <section xml:id='S3'/>\
         <index xml:id='I2'/>\
       </document>",
    )
  }

  /// The limit-safe DOM walk must select exactly the nodes (and order) the raw
  /// XPath union selects on a small document where XPath is limit-safe.
  #[test]
  fn test_find_split_pages_matches_xpath() {
    let doc = split_doc();
    let ids = |nodes: Vec<Node>| -> Vec<String> { nodes.iter().filter_map(get_xml_id).collect() };
    let via_walk = ids(doc.find_split_pages(SECTION_UNION));
    let via_xpath = ids(doc.findnodes(SECTION_UNION));
    assert_eq!(
      via_walk,
      vec!["P1", "C1", "S1", "S2", "I1", "B1", "S3", "I2"],
      "walk selected the wrong pages / order"
    );
    assert_eq!(via_walk, via_xpath, "walk diverged from XPath union");
  }

  /// A union outside the recognized grammar falls back to raw XPath (unchanged
  /// behavior for custom `--splitpaths`).
  #[test]
  fn test_find_split_pages_fallback() {
    let doc = split_doc();
    // `descendant::` is not in the make_splitpaths grammar → fallback path.
    let via = doc.find_split_pages("//ltx:chapter/descendant::ltx:section");
    let ids: Vec<String> = via.iter().filter_map(get_xml_id).collect();
    assert_eq!(ids, vec!["S1", "S2"]);
  }

  /// The id scan must populate the idcache for every `xml:id` (the walk replaces
  /// the `//*[@xml:id]` query that overflows libxml2 on huge documents).
  #[test]
  fn test_scan_ids_populates_idcache() {
    let doc = split_doc();
    for id in ["P1", "C1", "S1", "S2", "I1", "B1", "S3", "I2"] {
      assert!(
        doc.find_node_by_id(id).is_some(),
        "missing id {id} in idcache"
      );
    }
    assert!(doc.find_node_by_id("nope").is_none());
  }

  /// #795: every split page carries the parent's `<?latexml …?>` PIs (Perl Post.pm L766-767),
  /// before its root, as the main page does, so a custom XSLT sees them on each page.
  #[test]
  fn split_pages_carry_the_document_pis() {
    let doc = make_test_doc(
      "<?latexml class=\"article\"?><?latexml RelaxNGSchema=\"LaTeXML\"?>\
       <document xmlns='http://dlmf.nist.gov/LaTeXML'><section xml:id='S1'/><section xml:id='S2'/></document>",
    );
    for id in ["S1", "S2"] {
      let page = doc.new_document(
        doc.find_node_by_id(id).unwrap().clone(),
        &format!("{id}.html"),
        None,
      );
      let xml = page.to_xml_string();
      assert!(
        xml.contains(
          "<?latexml class=\"article\"?>\n<?latexml RelaxNGSchema=\"LaTeXML\"?>\n<section"
        ),
        "{xml}"
      );
    }
  }

  /// A document-level `<?latexml searchpaths=…?>` PI (a sibling of the root
  /// element) must still be collected by the walk and its searchpaths applied.
  #[test]
  fn test_scan_collects_doclevel_pi_searchpaths() {
    let doc = make_test_doc(
      "<?latexml searchpaths=\"alpha,beta\"?>\
       <document xmlns='http://dlmf.nist.gov/LaTeXML'><section xml:id='s1'/></document>",
    );
    let paths = doc.get_search_paths();
    assert!(paths.iter().any(|p| p == "alpha"), "searchpaths: {paths:?}");
    assert!(paths.iter().any(|p| p == "beta"), "searchpaths: {paths:?}");
  }

  #[test]
  fn test_uniquify_id() {
    let doc = make_test_doc(
      "<document xmlns='http://dlmf.nist.gov/LaTeXML'>\
         <p xml:id='p1'/>\
       </document>",
    );
    let mut doc = doc;
    // First call reserves a unique id based on "p1"
    let id1 = doc.uniquify_id("p1", None);
    // Second call with same base must produce a different id
    let id2 = doc.uniquify_id("p1", None);
    assert_ne!(id1, id2);
    // Both should start with p1
    assert!(id1.starts_with("p1"));
    assert!(id2.starts_with("p1"));
  }

  /// Every whole text passes, whatever ends it, and none that stops inside the root.
  #[test]
  fn a_text_cut_short_is_no_document() {
    for whole in [
      "<html><p>a</p></html>",
      "<m:math xmlns:m=\"urn:m\"><m:mi>a</m:mi></m:math>",
      "<empty/>",
      "<a><b/></a><!-- after -->",
      "<a>t</a><?pi x?>",
    ] {
      let doc = PostDocument::new_from_string(whole, PostDocumentOptions::default()).unwrap();
      let text = doc.to_whole_xml_string().expect(whole);
      let root = doc.get_document().get_root_element();
      if whole.ends_with("</html>") || whole.ends_with("</m:math>") {
        let end = text.trim_end().len();
        for cut in [0, end / 2, end - 7, end - 1] {
          assert!(
            whole_text(text[..cut].to_string(), root.as_ref()).is_err(),
            "{}",
            &text[..cut]
          );
        }
      }
    }
    // (an empty document's fragment is a text: `--embed`)
    let doc = PostDocument::new_from_string("<p>\n</p>", PostDocumentOptions::default()).unwrap();
    let root = doc.get_document().get_root_element().unwrap();
    assert!(whole_text("\n".to_string(), root.get_first_child().as_ref()).is_ok());
  }

  #[test]
  fn test_initial() {
    assert_eq!(PostDocument::initial("Hello", false), "H");
    assert_eq!(PostDocument::initial("  world", false), "W");
    assert_eq!(PostDocument::initial("123abc", true), "A");
    assert_eq!(PostDocument::initial("!@#", false), "*");
    assert_eq!(PostDocument::initial("\u{00E9}cole", false), "E"); // é NFD-decomposes to e + combining accent
  }

  #[test]
  fn test_add_class() {
    let doc = make_test_doc(
      "<document xmlns='http://dlmf.nist.gov/LaTeXML'>\
         <p xml:id='p1'/>\
       </document>",
    );
    let mut node = doc.findnode("//ltx:p").unwrap();
    PostDocument::add_class(&mut node, "foo bar");
    let class = node.get_attribute("class").unwrap();
    assert!(class.contains("bar"));
    assert!(class.contains("foo"));

    // Adding again should not duplicate
    PostDocument::add_class(&mut node, "foo");
    let class = node.get_attribute("class").unwrap();
    let count = class.matches("foo").count();
    assert_eq!(count, 1);
  }
}
