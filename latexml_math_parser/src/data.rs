use std::cell::RefCell;

use latexml_core::common::xml::name_is;
use libxml::tree::{Node, NodeType};
use rustc_hash::FxHashMap;

// Thread-local idstore for XMRef resolution during math parsing.
// Set by the parser before parsing, cleared after.
// Perl uses $doc->lookupID($idref) which accesses the document's idstore.
thread_local! {
  static MATH_IDSTORE: RefCell<Option<FxHashMap<String, Node>>> = const { RefCell::new(None) };
}

use latexml_core::document::{
  Document,
  id_index::{IdLookup, find_by_id, top_of},
};

use crate::util::DifferentialMap;

thread_local! {
  /// Set while the converter reads the document's `d`-token evidence: a reference resolves within its formulas only
  /// (`read_differential_evidence`).
  static FORMULA_LOCAL_REFS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
  /// The document's evidence about its `d` tokens (`util::DifferentialMap`), read before any formula is parsed, and
  /// whether the converter gathered it for the whole document (`read_differential_evidence`) or `parse_math` built it
  /// from the formulas it was handed.
  static DIFFERENTIAL_MAP: RefCell<Option<(DifferentialMap, EvidenceScope)>> =
    const { RefCell::new(None) };
}

thread_local! {
  /// The whole-document walks `resolve_xmref` made on this thread.
  static DOCUMENT_WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread searched a whole document for an `XMRef`'s target: each costs the document's size.
pub fn document_walks() -> usize { DOCUMENT_WALKS.with(|walks| walks.get()) }

/// Who gathered the `d`-token evidence, and so who clears it.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum EvidenceScope {
  /// The converter, over the whole document before its rewrites — eagerly, or in `--streaming` as each subtree
  /// spills — so every segment's parse reads the same evidence; cleared by `clear_differential_evidence`.
  Document,
  /// One `parse_math` call, from its own formulas; cleared when the call ends.
  Parse,
}

/// Install the evidence `parse_math` built from its own formulas, unless the converter gathered the document's.
pub(crate) fn begin_parse_differential_map(build: impl FnOnce() -> DifferentialMap) {
  DIFFERENTIAL_MAP.with(|cell| {
    let mut map = cell.borrow_mut();
    if map.is_none() {
      *map = Some((build(), EvidenceScope::Parse));
    }
  });
}

/// Drop the evidence a `parse_math` call built; the document's stays for the next segment.
pub(crate) fn end_parse_differential_map() {
  DIFFERENTIAL_MAP.with(|cell| {
    let mut map = cell.borrow_mut();
    if map
      .as_ref()
      .is_some_and(|(_, scope)| *scope == EvidenceScope::Parse)
    {
      *map = None;
    }
  });
}

/// Add what the formulas under `node` show about the document's `d` tokens to the document's evidence (user rulings
/// 2026-10-01d/e). The converter calls it on the whole document before its rewrites, and in `--streaming` on each
/// subtree as it spills and then on the resident spine, so a segment parsed in pass 2 reads the evidence of the
/// whole document, as the eager parse does.
pub fn read_differential_evidence(document: &Document, node: &Node) {
  let mut xmaths = Vec::new();
  if name_is(node, "XMath") {
    xmaths.push(node.clone());
  } else {
    crate::util::collect_named(node, "XMath", &mut xmaths);
  }
  if xmaths.is_empty() {
    return;
  }
  // A reference resolves within its own formula only, as both modes can (a spilled subtree has left the document,
  // and eager reads the whole document at once): the formula's ids, and no walk of the document for a miss.
  let saved = MATH_IDSTORE.with(|cell| cell.borrow_mut().take());
  FORMULA_LOCAL_REFS.with(|flag| flag.set(true));
  for xmath in &xmaths {
    let mut ids = FxHashMap::default();
    collect_ids(xmath, &mut ids);
    MATH_IDSTORE.with(|cell| *cell.borrow_mut() = Some(ids));
    DIFFERENTIAL_MAP.with(|cell| {
      let mut map = cell.borrow_mut();
      match map.as_mut() {
        Some((map, EvidenceScope::Document)) => map.absorb(std::slice::from_ref(xmath), document),
        _ => {
          *map = Some((
            DifferentialMap::of(std::slice::from_ref(xmath), document),
            EvidenceScope::Document,
          ))
        },
      }
    });
  }
  FORMULA_LOCAL_REFS.with(|flag| flag.set(false));
  MATH_IDSTORE.with(|cell| *cell.borrow_mut() = saved);
}

/// The elements under `node` that carry an `xml:id`, by id.
fn collect_ids(node: &Node, ids: &mut FxHashMap<String, Node>) {
  for child in node.get_child_elements() {
    if let Some(id) = child.get_attribute_ns("id", "http://www.w3.org/XML/1998/namespace") {
      ids.insert(id, child.clone());
    }
    collect_ids(&child, ids);
  }
}

/// Forget the document's `d`-token evidence: at the start and the end of each conversion.
pub fn clear_differential_evidence() {
  DIFFERENTIAL_MAP.with(|cell| *cell.borrow_mut() = None);
  // (and a read a panic cut short, which a worker's per-paper `catch_unwind` survives)
  FORMULA_LOCAL_REFS.with(|flag| flag.set(false));
}

/// Read the document's `d`-token evidence, if the parser built one.
pub(crate) fn with_differential_map<R>(f: impl FnOnce(Option<&DifferentialMap>) -> R) -> R {
  DIFFERENTIAL_MAP.with(|cell| f(cell.borrow().as_ref().map(|(map, _)| map)))
}

/// Set the idstore for XMRef resolution. Called before math parsing starts.
pub fn set_math_idstore(idstore: FxHashMap<String, Node>) {
  MATH_IDSTORE.with(|cell| {
    *cell.borrow_mut() = Some(idstore);
  });
}

/// Clear the idstore after math parsing.
pub fn clear_math_idstore() {
  MATH_IDSTORE.with(|cell| {
    *cell.borrow_mut() = None;
  });
}

/// Drop every id under `node` from the snapshot, before that subtree is released.
///
/// The snapshot holds live `Node` handles, so a released subtree must not stay
/// reachable through it — `resolve_xmref` would hand back freed memory. A
/// purged id simply fails to resolve, which is what "the node is gone" means,
/// and `resolve_xmref` looks a genuine miss up in the reference's own tree.
pub fn purge_math_idstore_subtree(node: &Node) {
  fn collect(node: &Node, ids: &mut Vec<String>) {
    // `get_attribute("xml:id")` is the footgun the lint ratchet guards: libxml2
    // stores xml:id as local name `id` in the XML namespace, so the
    // string-keyed form can match NOTHING and the purge would silently collect
    // no ids at all. Same accessor `find_by_xml_id` below already uses.
    if let Some(id) = node.get_attribute_ns("id", "http://www.w3.org/XML/1998/namespace") {
      ids.push(id);
    }
    for child in node.get_child_nodes() {
      collect(&child, ids);
    }
  }
  MATH_IDSTORE.with(|cell| {
    let mut borrow = cell.borrow_mut();
    let Some(store) = borrow.as_mut() else { return };
    let mut ids = Vec::new();
    collect(node, &mut ids);
    for id in ids {
      store.remove(&id);
    }
  });
}

// Thread-local LOSTNODES map: lost_id → kept_id. Perl
// `MathParser::ReplacedBy` (MathParser.pm L1562-1588) records that a node
// was structurally absorbed by another node during semantics rules — e.g.
// the second `+` in `a + b + c` is absorbed into the first when forming
// the n-ary `Apply(+, a, b, c)`. Without this tracking, any pre-existing
// `XMRef[idref=lost_id]` becomes dangling (the canonical
// `Error:expected:id Cannot find a node with xml:id='...'` cluster from
// stage_51, ~63% of CONVERR papers).
//
// At end-of-parse the top-level parser sweeps remaining XMRefs and
// rewrites their idref through this map (with cycle-safe transitive
// lookup matching Perl L287-297).
thread_local! {
  static LOST_NODES: RefCell<FxHashMap<String, String>> =
    RefCell::new(FxHashMap::default());
}

/// Record that `lost_id` was absorbed by `keep_id` during a semantics
/// rule. Mirrors Perl `MathParser::ReplacedBy` body. Idempotent; first
/// recorded mapping wins (a node can only be replaced once at any
/// point in the parse).
pub fn record_replacement(lost_id: &str, keep_id: &str) {
  if lost_id == keep_id || lost_id.is_empty() || keep_id.is_empty() {
    return;
  }
  LOST_NODES.with(|cell| {
    cell
      .borrow_mut()
      .entry(lost_id.to_string())
      .or_insert_with(|| keep_id.to_string());
  });
}

/// The `record_replacement` target of a node lost with no replacement: the end-of-parse rewrite
/// unlinks a reference to it.
pub const LOST_WITHOUT_REPLACEMENT: &str = "__LOSTNODE__";

/// Where a lost node's references go.
#[derive(Debug, PartialEq, Eq)]
pub enum LostNode {
  /// Lost with no replacement: the reference is dropped.
  Dropped,
  /// Absorbed into the node with this id.
  ReplacedBy(String),
}

/// Chase `start` through a LOSTNODES map, as Perl's transitive `$repid` loop does
/// (MathParser.pm:287-297): `None` when `start` was not lost, or on a replacement cycle.
pub fn chase_lost_node(lost: &FxHashMap<String, String>, start: &str) -> Option<LostNode> {
  let mut id = start;
  let mut hops = 0usize;
  while let Some(next) = lost.get(id) {
    if next == LOST_WITHOUT_REPLACEMENT {
      return Some(LostNode::Dropped);
    }
    if next == start || hops > lost.len() {
      return None; // cycle or pathological depth — bail
    }
    id = next.as_str();
    hops += 1;
  }
  (id != start).then(|| LostNode::ReplacedBy(id.to_string()))
}

/// [`chase_lost_node`] over the pending map, while the parse still runs (before the end-of-parse
/// rewrite): Perl resolves each formula's lost nodes before it judges the formula unparsed.
pub fn pending_lost_node(start: &str) -> Option<LostNode> {
  LOST_NODES.with(|cell| chase_lost_node(&cell.borrow(), start))
}

/// Take ownership of the LOSTNODES map and clear the thread-local
/// (caller is responsible for performing the rewrite walk and then
/// dropping the map).
pub fn take_lost_nodes() -> FxHashMap<String, String> {
  LOST_NODES.with(|cell| std::mem::take(&mut *cell.borrow_mut()))
}

/// Reset LOSTNODES (called at the start of each new math parse to ensure
/// per-document isolation when the same thread processes multiple docs).
pub fn clear_lost_nodes() { LOST_NODES.with(|cell| cell.borrow_mut().clear()); }

/// Resolve an XMRef node to its target using the idstore (matching Perl's lookupID).
/// A miss is looked up in the reference's own tree: through the document's id index (`id_index`), or by a walk.
pub(crate) fn resolve_xmref(node: &Node) -> Option<Node> {
  if name_is(node, "XMRef")
    && let Some(idref) = node.get_attribute("idref")
  {
    // Use idstore first (fast and reliable, matching Perl's $doc->lookupID)
    let store_result = MATH_IDSTORE.with(|cell| {
      cell
        .borrow()
        .as_ref()
        .and_then(|store| store.get(&idref).cloned())
    });
    if store_result.is_some() || FORMULA_LOCAL_REFS.with(|flag| flag.get()) {
      return store_result;
    }
    // An id the snapshot misses (a copy the parse put in place, or none): the one its own tree holds.
    let top = top_of(node);
    return match find_by_id(&top, &idref) {
      IdLookup::Unknown => {
        if top.get_type() == Some(NodeType::DocumentNode) {
          DOCUMENT_WALKS.with(|walks| walks.set(walks.get() + 1));
        }
        find_by_xml_id(&top, &idref)
      },
      answer => {
        let found = match answer {
          IdLookup::Found(target) => Some(target),
          _ => None,
        };
        debug_assert_eq!(
          found,
          find_by_xml_id(&top, &idref),
          "the id index and the walk differ on {idref}"
        );
        found
      },
    };
  }
  None
}

/// An XMRef's target from the math idstore only — no DOM walk for a miss: a reference that points outside the
/// formula resolves to nothing (`util::is_numeric_constant`, which asks it of every reference in an atom; a walk per
/// reference doubled 2605.06431's math parsing time).
pub(crate) fn resolve_xmref_in_store(node: &Node) -> Option<Node> {
  if !name_is(node, "XMRef") {
    return None;
  }
  let idref = node.get_attribute("idref")?;
  MATH_IDSTORE.with(|cell| {
    cell
      .borrow()
      .as_ref()
      .and_then(|store| store.get(&idref).cloned())
  })
}

/// Find an element by xml:id attribute in the subtree (depth-first search).
fn find_by_xml_id(root: &Node, id: &str) -> Option<Node> {
  for child in root.get_child_nodes() {
    if child.get_type() == Some(NodeType::ElementNode) {
      if child.get_attribute("xml:id").as_deref() == Some(id) {
        return Some(child);
      }
      if child
        .get_attribute_ns("id", "http://www.w3.org/XML/1998/namespace")
        .as_deref()
        == Some(id)
      {
        return Some(child);
      }
      if let Some(found) = find_by_xml_id(&child, id) {
        return Some(found);
      }
    }
  }
  None
}

pub fn get_grammatical_role(node: &Node) -> String {
  // Resolve XMRef to target node
  if let Some(target) = resolve_xmref(node) {
    return get_grammatical_role(&target);
  }
  match p_get_attribute(node, "role") {
    Some(role) => role,
    None => {
      let tag = node.get_name();
      if tag == "XMTok" {
        "UNKNOWN".to_string()
      } else if tag == "XMDual" {
        // Perl `getGrammaticalRole` (MathParser.pm:851-854): the content branch's role, else the
        // presentation's, else ATOM — never UNKNOWN, which would offer a pre-built atom #18's
        // application: `\binom{n}{2}(x+1)` read `(binomial@(n, 2))@(x + 1)`, Perl
        // `binomial@(n, 2) * (x + 1)` (57be; golden tests/parse/function_application.tex, "never a
        // pre-built atom"; matrices, `cases`, physics brackets alike). An empty role counts as
        // missing on either branch: Perl's `||` skips an empty content role, and an empty
        // presentation role would name no grammar terminal.
        let children: Vec<_> = node.get_child_elements();
        let role_of = |child: Option<&Node>| {
          child
            .and_then(|c| c.get_attribute("role"))
            .filter(|role| !role.is_empty())
        };
        role_of(children.first())
          .or_else(|| role_of(children.get(1)))
          .unwrap_or_else(|| "ATOM".to_string())
      } else {
        "ATOM".to_string()
      }
    },
  }
}

pub fn get_token_meaning(node: &Node) -> String {
  // Resolve XMRef to target node
  if let Some(target) = resolve_xmref(node) {
    return get_token_meaning(&target);
  }
  match p_get_attribute(node, "meaning") {
    Some(meaning) => meaning,
    None => match p_get_attribute(node, "name") {
      Some(name) => name,
      None => {
        let content = node.get_content();
        if !content.is_empty() {
          content
        } else {
          p_get_attribute(node, "role").unwrap_or_default()
        }
      },
    },
  }
}

fn p_get_attribute(item: &Node, key: &str) -> Option<String> {
  if item.get_type() == Some(NodeType::ElementNode) {
    item.get_attribute(key)
  } else {
    None
  }
}

#[cfg(test)]
mod tests {
  use libxml::{parser::Parser as XmlParser, tree::Document};

  use super::*;

  fn parse(xml: &str) -> Document { XmlParser::default().parse_string(xml).expect("parse xml") }

  fn root(doc: &Document) -> Node { doc.get_root_element().expect("root element") }

  #[test]
  fn role_from_attribute_wins() {
    let doc = parse(r#"<XMTok role="ADDOP" meaning="plus">+</XMTok>"#);
    assert_eq!(get_grammatical_role(&root(&doc)), "ADDOP");
  }

  #[test]
  fn role_xmtok_without_role_is_unknown() {
    let doc = parse(r#"<XMTok>x</XMTok>"#);
    assert_eq!(get_grammatical_role(&root(&doc)), "UNKNOWN");
  }

  #[test]
  fn role_non_xmtok_without_role_is_atom() {
    let doc = parse(r#"<XMApp><XMTok>f</XMTok></XMApp>"#);
    assert_eq!(get_grammatical_role(&root(&doc)), "ATOM");
  }

  #[test]
  fn role_xmdual_prefers_content_branch() {
    let doc = parse(
      r#"<XMDual><XMTok role="CONTENTROLE">c</XMTok><XMTok role="PRESROLE">p</XMTok></XMDual>"#,
    );
    assert_eq!(get_grammatical_role(&root(&doc)), "CONTENTROLE");
  }

  #[test]
  fn role_xmdual_falls_back_to_presentation_branch() {
    let doc = parse(r#"<XMDual><XMTok>c</XMTok><XMTok role="PRESROLE">p</XMTok></XMDual>"#);
    assert_eq!(get_grammatical_role(&root(&doc)), "PRESROLE");
  }

  #[test]
  fn role_xmdual_is_atom_when_both_branches_lack_a_role() {
    let doc = parse(r#"<XMDual><XMTok>c</XMTok><XMTok>p</XMTok></XMDual>"#);
    assert_eq!(get_grammatical_role(&root(&doc)), "ATOM");
  }

  #[test]
  fn role_xmdual_skips_an_empty_content_role() {
    let doc = parse(r#"<XMDual><XMTok role="">c</XMTok><XMTok role="P">p</XMTok></XMDual>"#);
    assert_eq!(get_grammatical_role(&root(&doc)), "P");
  }

  #[test]
  fn meaning_from_meaning_attribute() {
    let doc = parse(r#"<XMTok meaning="plus" name="+">+</XMTok>"#);
    assert_eq!(get_token_meaning(&root(&doc)), "plus");
  }

  #[test]
  fn meaning_falls_back_to_name() {
    let doc = parse(r#"<XMTok name="+">+</XMTok>"#);
    assert_eq!(get_token_meaning(&root(&doc)), "+");
  }

  #[test]
  fn meaning_falls_back_to_content() {
    let doc = parse(r#"<XMTok>x</XMTok>"#);
    assert_eq!(get_token_meaning(&root(&doc)), "x");
  }

  #[test]
  fn meaning_falls_back_to_role_when_no_content() {
    let doc = parse(r#"<XMTok role="ADDOP"/>"#);
    assert_eq!(get_token_meaning(&root(&doc)), "ADDOP");
  }

  #[test]
  fn meaning_empty_when_nothing_present() {
    let doc = parse(r#"<XMTok/>"#);
    assert_eq!(get_token_meaning(&root(&doc)), "");
  }

  #[test]
  fn idstore_set_and_clear_is_balanced() {
    // Setting then clearing leaves no state.
    let store: FxHashMap<String, Node> = FxHashMap::default();
    set_math_idstore(store);
    clear_math_idstore();
    MATH_IDSTORE.with(|cell| assert!(cell.borrow().is_none()));
  }

  #[test]
  fn idstore_clear_is_idempotent() {
    clear_math_idstore();
    clear_math_idstore();
    MATH_IDSTORE.with(|cell| assert!(cell.borrow().is_none()));
  }

  /// A document whose ids the parser's snapshot all misses, as it does the copies a parse puts in place.
  fn unsnapshotted(xml: &str) -> latexml_core::document::Document {
    set_math_idstore(FxHashMap::default());
    latexml_core::document::Document::from_xml_document(parse(xml), FxHashMap::default())
      .expect("a document")
  }

  fn elements(document: &latexml_core::document::Document, name: &str) -> Vec<Node> {
    let root = document.get_document().get_root_element().expect("root");
    let mut found = Vec::new();
    crate::util::collect_named(&root, name, &mut found);
    found
  }

  /// What each `XMRef` resolves to, and the whole-document walks it took.
  fn resolved(refs: &[Node]) -> (Vec<Option<Node>>, usize) {
    let before = document_walks();
    let targets = refs.iter().map(resolve_xmref).collect();
    (targets, document_walks() - before)
  }

  #[test]
  fn a_missed_ref_and_a_dangling_one_take_no_walk_of_the_document() {
    let document = unsnapshotted(
      r#"<XMath><XMRef idref="a"/><XMRef idref="none"/><XMTok xml:id="a">x</XMTok></XMath>"#,
    );
    let refs = elements(&document, "XMRef");
    let expected = vec![Some(elements(&document, "XMTok").remove(0)), None];
    // Without the index each walks: the reading the index must equal.
    assert_eq!(resolved(&refs), (expected.clone(), 2));
    let ids = document.index_ids();
    assert_eq!(resolved(&refs), (expected.clone(), 0));
    drop(ids);
    assert_eq!(resolved(&refs), (expected, 2));
  }

  #[test]
  fn a_ref_in_a_detached_tree_searches_that_tree_alone() {
    let document = unsnapshotted(
      r#"<XMath><XMTok xml:id="a">x</XMTok><XMApp><XMRef idref="a"/><XMRef idref="b"/><XMRef idref="c"/><XMTok xml:id="b">y</XMTok><XMTok>z</XMTok></XMApp></XMath>"#,
    );
    let _ids = document.index_ids();
    let (refs, mut tokens) = (elements(&document, "XMRef"), elements(&document, "XMTok"));
    let (a, b) = (Some(tokens[0].clone()), Some(tokens[1].clone()));
    assert_eq!(resolved(&refs), (vec![a, b.clone(), None], 0));
    elements(&document, "XMApp").remove(0).unlink();
    // An id the document never recorded, as a tree under construction holds them.
    tokens[2].set_attribute("xml:id", "c").unwrap();
    assert_eq!(resolved(&refs), (vec![None, b, Some(tokens[2].clone())], 0));
  }

  #[test]
  fn an_id_held_twice_resolves_to_the_first_in_document_order() {
    let mut document = unsnapshotted(
      r#"<XMath><XMRef idref="a"/><XMTok>x</XMTok><XMTok xml:id="a">y</XMTok></XMath>"#,
    );
    let _ids = document.index_ids();
    let (refs, mut tokens) = (elements(&document, "XMRef"), elements(&document, "XMTok"));
    // A copy given the id while the node that lost the record still stands: the later record, the earlier element.
    document.unrecord_id("a");
    document
      .set_attribute(&mut tokens[0], "xml:id", "a")
      .unwrap();
    assert_eq!(resolved(&refs), (vec![Some(tokens[0].clone())], 1));
  }

  #[test]
  fn a_replaced_node_resolves_to_its_copy_and_a_discarded_one_to_nothing() {
    let mut document = unsnapshotted(
      r#"<XMath xmlns="http://dlmf.nist.gov/LaTeXML"><XMRef idref="a"/><XMArg xml:id="a"><XMTok xml:id="b">y</XMTok></XMArg><XMRef idref="b"/></XMath>"#,
    );
    let _ids = document.index_ids();
    let refs = elements(&document, "XMRef");
    let old = elements(&document, "XMArg").remove(0);
    document
      .replace_tree_detach(old.clone(), old.clone())
      .unwrap()
      .expect("the copy in its place");
    let (copy, inner) = (
      elements(&document, "XMArg").remove(0),
      elements(&document, "XMTok").remove(0),
    );
    assert_ne!(copy, old);
    let copies = (vec![Some(copy.clone()), Some(inner)], 0);
    assert_eq!(resolved(&refs), copies);
    // Releasing the original takes its own entries, not the copies' of the same ids.
    document.discard_subtree(old);
    assert_eq!(resolved(&refs), copies);
    document.discard_subtree(copy);
    assert_eq!(resolved(&refs), (vec![None, None], 0));
  }

  #[test]
  fn an_index_answers_for_its_own_document_only() {
    let first = unsnapshotted(r#"<XMath><XMRef idref="a"/><XMTok xml:id="a">x</XMTok></XMath>"#);
    let second = unsnapshotted(r#"<XMath><XMRef idref="a"/><XMTok xml:id="a">y</XMTok></XMath>"#);
    let _ids = first.index_ids();
    for (document, walks) in [(&first, 0), (&second, 1)] {
      let token = elements(document, "XMTok").remove(0);
      assert_eq!(
        resolved(&elements(document, "XMRef")),
        (vec![Some(token)], walks)
      );
    }
  }

  #[test]
  fn stale_handles_from_a_dead_document_are_swept_without_panic() {
    // A pooled-worker thread's PRIOR conversion aborted math parsing (resource
    // fatal or caught panic), leaving deferred-discard and idstore handles
    // whose document is gone. Pre-sweep, the next paper's first drain walked
    // them and panicked in libxml's ptr_as_option on the dead docref — the
    // three fleet-only panic:caught fatals of the 2026-08-02 rc4 sweep
    // (2605.08935, 2606.01083, 2606.22705). The sweep must neutralize
    // wrapper-only: no traversal, no FFI free against the reclaimed C tree.
    let doc = parse(r#"<XMApp><XMTok role="ADDOP"/></XMApp>"#);
    let r = root(&doc);
    let child = r.get_first_element_child().expect("child exists");
    let mut store: FxHashMap<String, Node> = FxHashMap::default();
    store.insert("t1".to_string(), child.clone());
    set_math_idstore(store);
    defer_discard(child);
    drop(r);
    drop(doc);
    let swept = sweep_stale_math_state();
    assert_eq!(swept, 2, "one pending discard + one idstore entry");
    PENDING_DISCARDS.with(|cell| assert!(cell.borrow().is_empty()));
    MATH_IDSTORE.with(|cell| assert!(cell.borrow().is_none()));
    // Idempotent on a clean thread.
    assert_eq!(sweep_stale_math_state(), 0);
  }
}

thread_local! {
  /// Subtrees discarded during math parsing, retained until the parse finishes.
  static PENDING_DISCARDS: RefCell<Vec<Node>> = const { RefCell::new(Vec::new()) };
}

/// Detach `node` now, free it AFTER math parsing.
///
/// Freeing mid-parse is a use-after-free: the parse holds live `Node` handles
/// in several places at once — the formula list `parse_math` collects up front,
/// the `MATH_IDSTORE` snapshot, `LOSTNODES`, XMDual bookkeeping — and a freed
/// node's memory is promptly recycled. The observed crash read a node name
/// whose bytes had already become `_pvis`, an attribute name from a later
/// allocation (witness 2605.00812, 344 formulae, dies on the 305th; 14 such
/// fatals in the 2026-07-30 sandbox-arxiv-2605 rerun).
///
/// Chasing those references one at a time does not converge — purging the
/// idstore snapshot alone still segfaulted. Deferring closes every window at
/// once, and it is bounded: under streaming, math parsing runs per FRAGMENT,
/// so the queue is fragment-sized, not document-sized.
///
/// The node is UNLINKED immediately, so the tree — and therefore the output —
/// is exactly as if it had been freed here.
pub fn defer_discard(mut node: Node) {
  node.unlink();
  PENDING_DISCARDS.with(|cell| cell.borrow_mut().push(node));
}

/// Hand back everything queued by [`defer_discard`], for the caller to free once
/// no parse state references it.
pub fn take_pending_discards() -> Vec<Node> {
  PENDING_DISCARDS.with(|cell| std::mem::take(&mut *cell.borrow_mut()))
}

/// Put back a subtree that cannot be released yet — it still contains a formula
/// the parse has not reached.
pub fn requeue_pending_discard(node: Node) {
  PENDING_DISCARDS.with(|cell| cell.borrow_mut().push(node));
}

/// Sweep residue a PRIOR conversion left in this thread's math-parser state.
///
/// The pooled `cortex_worker` reuses threads across papers with no thread-state
/// reset, and an aborted math parse — a propagated resource fatal, or a panic
/// caught by the worker's per-task isolation — can exit without draining
/// [`PENDING_DISCARDS`] or the `MATH_IDSTORE` snapshot. Those `Node` handles
/// then outlive their document: the next paper's first traversal panics in
/// libxml's `ptr_as_option` on the dead docref (witnesses 2605.08935,
/// 2606.01083, 2606.22705 — the three fleet-only `panic:caught` fatals of the
/// 2026-08-02 rc4 sweep), and even dropping a stale `Unlinked` wrapper reads
/// the freed C node. `set_linked()` is wrapper-only bookkeeping (public since
/// libxml 0.3.20 for exactly this teardown shape), so marking each handle
/// linked first makes the drop a no-op at the FFI layer — the dead document
/// already reclaimed the C memory.
///
/// Returns the number of stale handles swept, for the caller's `Info` line —
/// the paper being converted is innocent, so this must never raise an error
/// against it.
pub fn sweep_stale_math_state() -> usize {
  let mut swept = 0;
  PENDING_DISCARDS.with(|cell| {
    let stale = std::mem::take(&mut *cell.borrow_mut());
    swept += stale.len();
    for node in &stale {
      node.set_linked();
    }
  });
  MATH_IDSTORE.with(|cell| {
    if let Some(stale) = cell.borrow_mut().take() {
      swept += stale.len();
      for node in stale.values() {
        node.set_linked();
      }
    }
  });
  swept
}
