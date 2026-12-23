use std::borrow::Cow;

use libxml::{
  tree::{Document, Node, NodeType},
  xpath::{Context, Expression},
};
use rustc_hash::FxHashMap as HashMap;

use crate::common::{error::Result, xml_walk::WalkQuery};

pub const XMLNS_NS: &str = "http://www.w3.org/2000/xmlns/";
pub const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

/// Parse a standalone markup string into its own document — the port of Perl
/// `LaTeXML::Common::XML::Parser::parseChunk` (`Common/XML/Parser.pm:36-39`:
/// `parse_string($string)` then `->documentElement`, "expects only a single
/// node"). Parsing lives here, beside the rest of the `Common::XML` helpers, and
/// NOT in `Document` — mirroring Perl, where `Document::appendTree` only ever
/// consumes already-parsed nodes.
///
/// Diverges from Perl in its RETURN, deliberately: Perl hands back the
/// `documentElement` and lets the GC keep its owner alive, which in Rust would
/// dangle — the nodes borrow the document that owns them. So we return the owning
/// [`Document`] and let the caller take `get_root_element()`, keeping the owner
/// alive for exactly as long as the nodes are used.
///
/// The markup must be a single well-formed XML root (`parseChunk`'s contract): a
/// bare fragment of several top-level nodes, or an undeclared HTML entity such as
/// `&nbsp;`, is a parse error. The error is returned as a rendered string for the
/// caller to report; this layer applies no logging policy of its own. See
/// `ill_formed_markup_hint` for why that string names the likely causes instead
/// of quoting libxml's own diagnosis.
///
/// **Recovery is deliberately OFF.** libxml's default is to salvage malformed
/// input, which here silently DESTROYS author content rather than reporting it —
/// measured: `<b>a</b> <i>b</i>` parsed to just `<b>a</b>` (the second element
/// dropped), `<p>a&nbsp;b</p>` to `ab` (the entity deleted), and `<p>a & b</p>`
/// to `a  b`. Swallowing a author's markup is the silent-failure mode this
/// project forbids, so a malformed chunk must fail loudly and insert nothing.
/// This also matches Perl, whose `XML::LibXML->parse_string` defaults to
/// `recover => 0`. Network access is refused too: a chunk is untrusted input and
/// must never make the parser fetch an external DTD.
pub fn parse_chunk(markup: &str) -> std::result::Result<Document, String> {
  let options = libxml::parser::ParserOptions {
    recover: false,
    no_net: true,
    no_def_dtd: true,
    ..libxml::parser::ParserOptions::default()
  };
  let doc = libxml::parser::Parser::default()
    .parse_string_with_options(markup, options)
    .map_err(|e| match e {
      libxml::parser::XmlParseError::DocumentTooLarge => String::from("markup too large to parse"),
      _ => ill_formed_markup_hint(),
    })?;
  match doc
    .get_root_element()
    .and_then(|root| undeclared_prefix(root.as_readonly()))
  {
    Some((prefix, name)) => Err(format!(
      "namespace prefix `{prefix}` is not declared (on `{name}`); declare it with \
       xmlns:{prefix}=\"…\""
    )),
    None => Ok(doc),
  }
}

/// The options that read XML of our own making again: the crate's leniency (recover, noerror, nowarning) and
/// `XML_PARSE_HUGE`. Without it libxml2 stops 256 levels down and, recovering, drops the rest of the document without a
/// word (a sum of 300 terms is one row nested in the next; 1207.0069, streamed). With it newer ones (2.15.2) stop at 2048:
/// post-processing gives up long before (its XSLT Fatal, 2206.11991), and a reader without that asks for the diagnostics.
pub fn own_xml_options() -> libxml::parser::ParserOptions<'static> {
  libxml::parser::ParserOptions {
    huge: true,
    ..Default::default()
  }
}

/// The first prefix used but not declared under `element` (an element's or an attribute's), with the name that uses
/// it. libxml2 reports an undeclared prefix only as a namespace error, so a `recover: false` parse still succeeds,
/// with the node named `ltx:emph` in no namespace; Perl's parser dies (`Namespace prefix ltx on emph is not
/// defined`, #1034).
fn undeclared_prefix(element: libxml::readonly::RoNode) -> Option<(String, String)> {
  let unbound = |name: &str| {
    name
      .split_once(':')
      .map(|(p, _)| (p.to_owned(), name.to_owned()))
  };
  if element.get_namespace().is_none()
    && let Some(found) = element.with_name(unbound)
  {
    return Some(found);
  }
  let mut found = None;
  element.for_each_property_ns(|name, ns, _| {
    if found.is_none() && ns.is_none() {
      found = unbound(name);
    }
  });
  found.or_else(|| {
    element
      .get_child_elements()
      .into_iter()
      .find_map(undeclared_prefix)
  })
}

/// What we can honestly say when libxml refuses a chunk.
///
/// libxml2 diagnoses a parse failure precisely (`Premature end of data in tag p,
/// line 1`), but rust-libxml's safe API discards that: `parse_string_with_options`
/// collapses every failure to `XmlParseError::GotNullPointer`, which renders as
/// "Got a Null pointer" — a message that tells a binding author nothing about
/// their markup. Recovering the real text needs `xmlGetLastError`, i.e. raw
/// libxml2 FFI, and this workspace deliberately keeps ALL such FFI in the
/// rust-libxml fork (oxide is a pure consumer) — so surfacing it is a fork
/// change, not something to smuggle in here.
///
/// Until then, name the causes rather than the symptom. Hand-written snippets
/// fail for essentially three reasons, all covered below, so this is strictly
/// more actionable than the pointer message even though it is not per-chunk.
fn ill_formed_markup_hint() -> String {
  String::from(
    "not well-formed XML — check for an unclosed or mismatched tag, a bare `&` \
     (write `&amp;`), or an HTML entity such as `&nbsp;` that XML does not define \
     (write the numeric form, `&#160;`)",
  )
}

/// The element we parse a fragment inside of. Never enters the document — only
/// its children are handed back — so the name just has to not collide.
const FRAGMENT_WRAPPER: &str = "_lxfragment";

/// Parse a markup chunk that may be a document FRAGMENT — several sibling nodes,
/// or bare text — and return its owning document together with the top-level
/// nodes to insert. Returning the two together is deliberate: libxml `Node`s are
/// handles into the document that owns them, so the caller must keep the
/// [`Document`] alive for exactly as long as it uses the nodes.
///
/// **Intentional divergence from Perl** (OXIDIZED_DESIGN #66). Perl's
/// `Common::XML::Parser::parseChunk` is explicitly single-node — its own comment
/// reads *"This expects only a single node, not a document fragment"* — and
/// LaTeXML ships no fragment parser at all, so a Perl binding has to wrap its own
/// markup. Yet `Document::appendTree` already has an `XML_DOCUMENT_FRAG_NODE`
/// branch (ported at `document.rs`): the INSERTION half understands fragments
/// perfectly well, Perl simply never feeds it one. Accepting them here inserts
/// more of the author's content correctly and can never emit fewer errors than
/// Perl, so it is a safe extension rather than a parity break.
///
/// Strategy: parse as-is FIRST, so every single-root chunk — including one led by
/// an XML declaration, which may not be preceded by anything — behaves exactly as
/// [`parse_chunk`] always did; only if that fails do we retry inside a throwaway
/// wrapper. Recovery stays OFF in both attempts, so genuinely malformed markup
/// (`<p>unclosed`, a bare `&`, an undeclared `&nbsp;`) is still rejected rather
/// than silently salvaged.
///
/// Namespaces are the caller's business, as in Perl: nodes that declare none land
/// in no namespace. Markup destined for `<ltx:rawhtml>` must therefore carry its
/// own `xmlns` (or an `xhtml:` prefix), exactly as it must in a Perl binding.
pub fn parse_fragment(markup: &str) -> std::result::Result<ParsedFragment, String> {
  // 1. Single well-formed root — the plain `parseChunk` case, unchanged.
  if let Ok(doc) = parse_chunk(markup)
    && let Some(root) = doc.get_root_element()
  {
    return Ok(ParsedFragment { doc, nodes: vec![root] });
  }
  // 2. Otherwise treat it as a fragment: parse inside a wrapper and hand back the
  //    wrapper's children. The wrapper itself is never inserted.
  let doc = parse_chunk(&format!(
    "<{FRAGMENT_WRAPPER}>{markup}</{FRAGMENT_WRAPPER}>"
  ))?;
  let root = doc
    .get_root_element()
    .ok_or_else(|| String::from("markup parsed to an empty document"))?;
  let nodes = root.get_child_nodes();
  Ok(ParsedFragment { doc, nodes })
}

/// Is `node` an artifact of HOW a chunk was parsed, rather than part of the
/// chunk? True for exactly the two things that can sit ABOVE a chunk's top-level
/// nodes: the throwaway [`parse_fragment`] wrapper, and the parsed document node.
///
/// Callers that let someone walk a parsed tree upwards need this. Handing back
/// the wrapper would leak an internal name into a script-facing API — and worse,
/// let a script insert `<_lxfragment>` into the page — while the document node
/// would serialize the whole chunk from a `parent()` call. It also removes an
/// arbitrary inconsistency: a single-root chunk's top node sits directly under
/// the document node, a multi-root chunk's under the wrapper, and neither is
/// something the caller wrote.
pub fn is_parse_artifact(node: &Node) -> bool {
  match node.get_type() {
    Some(NodeType::DocumentNode) => true,
    Some(NodeType::ElementNode) => name_is(node, FRAGMENT_WRAPPER),
    _ => false,
  }
}

/// A parsed markup chunk, bundled with the throwaway document that owns it.
///
/// The pairing is the safety property, not a convenience: a libxml `Node` is a
/// raw pointer into its owning document, so a node that outlives its owner is a
/// dangling FFI pointer — a failure mode this project has already taken SIGSEGVs
/// from, and one that bypasses `catch_unwind`. `Document` is refcounted and
/// `Clone`, so holding this handle keeps [`ParsedFragment::nodes`] valid for
/// exactly as long as the handle lives. That is what makes it safe to hand a
/// parsed chunk to an untrusted `.rhai` script, which controls its own lifetimes.
#[derive(Clone)]
pub struct ParsedFragment {
  /// Kept solely to own the nodes below; refcounted, so cloning is cheap.
  doc:   Document,
  nodes: Vec<Node>,
}

/// Hand-written because libxml's `Document`/`Node` are opaque FFI handles whose
/// derived form would print pointers, not markup. Report what a caller actually
/// wants to see: how many top-level nodes, and their names.
impl std::fmt::Debug for ParsedFragment {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("ParsedFragment")
      .field("nodes", &self.nodes.len())
      .field(
        "names",
        &self.nodes.iter().map(Node::get_name).collect::<Vec<_>>(),
      )
      .finish()
  }
}

impl ParsedFragment {
  /// The top-level parsed nodes, ready to hand to `Document::append_tree`.
  pub fn nodes(&self) -> Vec<Node> { self.nodes.clone() }
  /// How many top-level nodes the chunk parsed to (>1 means it was a fragment).
  pub fn len(&self) -> usize { self.nodes.len() }
  pub fn is_empty(&self) -> bool { self.nodes.is_empty() }
  /// The owning document, for callers that need to keep it alive explicitly.
  pub fn document(&self) -> &Document { &self.doc }
}

pub struct XPath {
  context:  Context,
  /// Each expression compiled once: a document asks some 60 distinct expressions 15k–32k times, and libxml2's string
  /// evaluators compile on every call (docs/performance/PERFORMANCE.md P10).
  compiled: HashMap<Box<str>, Expression>,
  /// Each expression parsed once as a read-only walk (`None`: outside the walk's grammar), under the same limit.
  walks:    HashMap<Box<str>, Option<WalkQuery>>,
}

/// How many compiled expressions an [`XPath`] keeps: an expression built from data (an id, a label) past it is
/// evaluated from its string, as before.
const COMPILED_XPATH_LIMIT: usize = 1024;

/// `xpath` compiled, from `compiled` or compiled now; `None` when it does not compile (its string evaluation then
/// reports it as before — compiling it a second time, so libxml2's stderr line prints twice: PERFORMANCE.md P10) or
/// `compiled` is full.
pub fn compiled_xpath<'a>(
  compiled: &'a mut HashMap<Box<str>, Expression>,
  xpath: &str,
) -> Option<&'a Expression> {
  if !compiled.contains_key(xpath) {
    if compiled.len() >= COMPILED_XPATH_LIMIT {
      return None;
    }
    compiled.insert(xpath.into(), Expression::compile(xpath).ok()?);
  }
  compiled.get(xpath)
}

// pub type XPathClosure = Rc<Fn(&mut Gullet, Tokens) -> bool>;
impl XPath {
  pub fn new(doc: &Document, _mappings: HashMap<String, String>) -> Self {
    let context = Context::new(doc).unwrap();
    XPath {
      context,
      compiled: HashMap::default(),
      walks: HashMap::default(),
    }
  }

  /// `xpath` at `node` answered by a read-only walk ([`WalkQuery`]): `None` when it is outside the walk's grammar
  /// or `doc` cannot let the walk vouch for XPath's answer, and the caller evaluates it as XPath.
  pub fn walk(&mut self, doc: &Document, xpath: &str, node: Option<&Node>) -> Option<Vec<Node>> {
    if !self.walks.contains_key(xpath) {
      if self.walks.len() >= COMPILED_XPATH_LIMIT {
        return WalkQuery::parse(xpath)?.find(doc, node);
      }
      self.walks.insert(xpath.into(), WalkQuery::parse(xpath));
    }
    self.walks.get(xpath)?.as_ref()?.find(doc, node)
  }

  /// The first node of [`walk`](Self::walk)'s answer (`Some(None)`: none), the walk stopping there.
  pub fn walk_first(
    &mut self,
    doc: &Document,
    xpath: &str,
    node: Option<&Node>,
  ) -> Option<Option<Node>> {
    if !self.walks.contains_key(xpath) {
      if self.walks.len() >= COMPILED_XPATH_LIMIT {
        return WalkQuery::parse(xpath)?.find_first(doc, node);
      }
      self.walks.insert(xpath.into(), WalkQuery::parse(xpath));
    }
    self.walks.get(xpath)?.as_ref()?.find_first(doc, node)
  }

  pub fn register_namespace(&mut self, codeprefix: &str, namespace: &str) -> Result<()> {
    match self.context.register_namespace(codeprefix, namespace) {
      Ok(()) => {},
      Err(_) => {
        let message = s!(
          "Failed to register an XPath namespace: prefix {:?} and href {:?}",
          codeprefix,
          namespace
        );
        Error!("expected", "XPath", message);
      },
    };
    Ok(())
  }

  pub fn findnodes(&mut self, xpath: &str, node: Option<&Node>) -> Vec<Node> {
    let found = match compiled_xpath(&mut self.compiled, xpath) {
      Some(expression) => self
        .context
        .findnodes_compiled(expression, node)
        .map_err(|_| ()),
      None => self.context.findnodes(xpath, node),
    };
    match found {
      Ok(nodes) => nodes,
      Err(e) => {
        // A relative query whose context node has been detached from the tree
        // reaches here with a NULL node pointer — e.g. a stale `ltx:_Capture_`
        // cell wrapper left by eqnarray/MathFork row surgery (base_xmath.rs
        // `equationgroup_join_rows` counting `ltx:Math` per cell). The null is
        // the known detached-wrapper hazard (a handle captured live, then freed
        // while still held; see `Node::node_ptr_mut`). Such a node has no
        // descendants, so the empty result is correct and NOT an error: Perl
        // never logs it (its wrappers stay live). Recover silently. Keep the
        // diagnostic for a genuine failure (malformed expression, growth limit)
        // on a live context node.
        if node.is_some_and(|n| n.is_null()) {
          return Vec::new();
        }
        let message = s!(
          "XPath {xpath:?} failed (context node: {}): {e:?}",
          node.is_some()
        );
        let err = || {
          Error!("xpath", "findnodes", message);
          Ok(())
        };
        err().ok();
        // libxml2 XPath failures (invalid context node, growth limit
        // hit, malformed expression) used to panic and abort the run.
        // Treat as "no matches" instead — the conversion can usually
        // recover and produce most of the document. Drivers:
        // 2105.04174, 2304.07380, 1904.02716 all aborted here.
        Vec::new()
      },
    }
  }

  pub fn findvalues(&mut self, xpath: &str, node: Option<&Node>) -> Vec<String> {
    let found = match compiled_xpath(&mut self.compiled, xpath) {
      Some(expression) => self
        .context
        .findvalues_compiled(expression, node)
        .map_err(|_| ()),
      None => self.context.findvalues(xpath, node),
    };
    match found {
      Ok(vals) => vals,
      Err(e) => {
        // A null (detached) context node has no descendants: empty, not an
        // error (see `findnodes`).
        if node.is_some_and(|n| n.is_null()) {
          return Vec::new();
        }
        let message = s!(
          "XPath {xpath:?} failed (context node: {}): {e:?}",
          node.is_some()
        );
        let err = || {
          Error!("xpath", "findvalues", message);
          Ok(())
        };
        err().ok();
        Vec::new()
      },
    }
  }

  pub fn findvalue(&mut self, xpath: &str, node: Option<&Node>) -> String {
    match compiled_xpath(&mut self.compiled, xpath) {
      Some(expression) => self.context.findvalue_compiled(expression, node).ok(),
      None => self.context.findvalue(xpath, node).ok(),
    }
    .unwrap_or_default()
  }
}

//======================================================================
// XML Utilities
/// gets the following `Element` sibling of `node` (skipping over non-element nodes)
pub fn get_next_element(node_in: &Node) -> Option<Node> {
  let mut node = Cow::Borrowed(node_in);
  while let Some(next) = node.get_next_sibling() {
    if next.get_type() == Some(NodeType::ElementNode) {
      return Some(next);
    } else {
      node = Cow::Owned(next);
    }
  }
  None
}
/// gets the previous `Element` sibling of `node` (skipping over non-element nodes)
pub fn get_prev_element(node_in: &Node) -> Option<Node> {
  let mut node = Cow::Borrowed(node_in);
  while let Some(next) = node.get_prev_sibling() {
    if next.get_type() == Some(NodeType::ElementNode) {
      return Some(next);
    } else {
      node = Cow::Owned(next);
    }
  }
  None
}
/// Walk `node`'s ancestor chain to the top. If the chain ends at a
/// `Document` (or document-fragment) node the subtree is LIVE — part of a
/// document tree — and `None` is returned; otherwise the topmost node is a
/// DETACHED root and is returned. Callers use this to decide whether a
/// source tree they are done with is theirs to free
/// (`Document::discard_subtree`) or still reachable from a live document.
pub fn detached_root(node: &Node) -> Option<Node> {
  let mut cur = node.clone();
  loop {
    match cur.get_parent() {
      None => return Some(cur),
      Some(p)
        if matches!(
          p.get_type(),
          Some(NodeType::DocumentNode) | Some(NodeType::DocumentFragNode)
        ) =>
      {
        return None;
      },
      Some(p) => cur = p,
    }
  }
}

/// obtains all `Element` children of `node`, ignoring all other node types
pub fn element_nodes(node: &Node) -> Vec<Node> {
  node
    .get_child_nodes()
    .into_iter()
    .filter(|n| matches!(n.get_type(), Some(NodeType::ElementNode)))
    .collect()
}

/// The elements of `root`'s subtree, `root` included, that `keep` accepts, in document order: the walk behind a
/// whole-document `descendant-or-self::*[pred]`, which libxml2 2.15 answers through a node set over every element and
/// refuses past 10,000,000 of them ("XPath evaluation failure", #802).
pub fn descendant_or_self_elements(root: &Node, mut keep: impl FnMut(&Node) -> bool) -> Vec<Node> {
  let mut found = Vec::new();
  let mut node = root.clone();
  loop {
    if keep(&node) {
      found.push(node.clone());
    }
    if let Some(child) = node.get_first_element_child() {
      node = child;
      continue;
    }
    // Climb to the next element in document order, never past `root`.
    loop {
      if node == *root {
        return found;
      }
      if let Some(next) = node.get_next_element_sibling() {
        node = next;
        break;
      }
      match node.get_parent() {
        Some(parent) => node = parent,
        None => return found,
      }
    }
  }
}

/// XPath's `ltx:<local>` name test: a LaTeXML-namespace element named `local`. Unlike `get_node_qname`, it rejects a
/// namespace-less element of that name, as the XPath it replaces does.
pub fn is_ltx_element(node: &Node, local: &str) -> bool {
  let node = node.as_readonly();
  node.with_name(|name| name == local)
    && node.with_namespace_href(|href| href == Some(crate::common::model::LTX_NAMESPACE))
}

/// `node.get_name() == name`, read without an owned `String` (MEM1 L12).
pub fn name_is(node: &Node, name: &str) -> bool { node.as_readonly().with_name(|n| n == name) }

/// obtains all content children of `node` (`Element` and `Text`), ignoring all other node types
pub fn content_nodes(node: &Node) -> Vec<Node> {
  node
    .get_child_nodes()
    .into_iter()
    .filter(|n| {
      matches!(
        n.get_type(),
        Some(NodeType::ElementNode) | Some(NodeType::TextNode)
      )
    })
    .collect()
}

pub fn closest_element(node: &Node) -> Option<Node> {
  if node.get_type() == Some(NodeType::ElementNode) {
    return Some(node.clone());
  }
  // Walk UP. The cursor must advance: re-reading `node.get_parent()` every
  // iteration spun forever on any non-element whose parent is also a
  // non-element — a text node directly under the document being the reachable
  // case (`xmlGetParent` of a top-level node is the DocumentNode, and only
  // the document's own parent is NULL, which is what terminates this loop).
  let mut current = node.clone();
  while let Some(parent) = current.get_parent() {
    if parent.get_type() == Some(NodeType::ElementNode) {
      return Some(parent);
    }
    current = parent;
  }
  None
}

/// Is `child` the same as `parent`, or a descendent of `parent`?
pub fn is_descendant_or_self(child: &Node, parent: &Node) -> bool {
  let mut p = Some(child);
  let mut parent_opt;
  while let Some(p_node) = p {
    // if p.is_same_node(parent) {
    if p_node == parent {
      return true;
    }
    match p_node.get_parent() {
      Some(parent_node) => {
        parent_opt = Some(parent_node);
        p = parent_opt.as_ref();
      },
      _ => {
        break;
      },
    }
  }
  false
}

#[cfg(test)]
mod tests {
  use libxml::tree::Document;

  use super::*;

  #[test]
  fn namespace_constants() {
    assert_eq!(XML_NS, "http://www.w3.org/XML/1998/namespace");
    assert_eq!(XMLNS_NS, "http://www.w3.org/2000/xmlns/");
  }

  /// `closest_element` must TERMINATE when no element ancestor exists.
  /// The walk used to re-read `node.get_parent()` without advancing a cursor,
  /// so a non-element whose parent is also a non-element spun forever; a text
  /// node parented by the DocumentNode is the reachable shape. If this
  /// regresses the test hangs rather than fails — that is the symptom.
  #[test]
  fn closest_element_terminates_without_an_element_ancestor() {
    let doc = Document::new().unwrap();
    let mut doc_node = doc.as_node();
    let mut stray = Node::new_text("stray", &doc).unwrap();
    doc_node.add_child(&mut stray).unwrap();

    assert_eq!(stray.get_type(), Some(NodeType::TextNode));
    assert_ne!(
      doc_node.get_type(),
      Some(NodeType::ElementNode),
      "the parent must be a non-element for this to exercise the walk"
    );
    assert!(
      closest_element(&stray).is_none(),
      "no element ancestor exists, so the walk must end at the document"
    );
  }

  fn build_tree() -> (Document, Node) {
    let mut doc = Document::new().unwrap();
    let mut root = Node::new("root", None, &doc).unwrap();
    doc.set_root_element(&root);
    // Mix of element + text siblings:
    //   root: <a/> "text1" <b/> "text2" <c/>
    let mut a = Node::new("a", None, &doc).unwrap();
    let mut t1 = Node::new_text("text1", &doc).unwrap();
    let mut b = Node::new("b", None, &doc).unwrap();
    let mut t2 = Node::new_text("text2", &doc).unwrap();
    let mut c = Node::new("c", None, &doc).unwrap();
    root.add_child(&mut a).unwrap();
    root.add_child(&mut t1).unwrap();
    root.add_child(&mut b).unwrap();
    root.add_child(&mut t2).unwrap();
    root.add_child(&mut c).unwrap();
    (doc, root)
  }

  #[test]
  fn element_nodes_skips_text() {
    let (_doc, root) = build_tree();
    let children = element_nodes(&root);
    assert_eq!(children.len(), 3);
    assert_eq!(children[0].get_name(), "a");
    assert_eq!(children[1].get_name(), "b");
    assert_eq!(children[2].get_name(), "c");
  }

  #[test]
  fn content_nodes_includes_text() {
    let (_doc, root) = build_tree();
    let children = content_nodes(&root);
    assert_eq!(children.len(), 5, "3 elements + 2 text nodes");
  }

  #[test]
  fn get_next_element_skips_text() {
    let (_doc, root) = build_tree();
    let a = element_nodes(&root)[0].clone();
    let next = get_next_element(&a).expect("a has a next element");
    assert_eq!(
      next.get_name(),
      "b",
      "<a> next element must be <b>, skipping the text node"
    );
  }

  #[test]
  fn get_next_element_none_at_end() {
    let (_doc, root) = build_tree();
    let c = element_nodes(&root)[2].clone();
    assert!(get_next_element(&c).is_none(), "last element has no next");
  }

  #[test]
  fn get_prev_element_skips_text() {
    let (_doc, root) = build_tree();
    let b = element_nodes(&root)[1].clone();
    let prev = get_prev_element(&b).expect("b has a prev element");
    assert_eq!(
      prev.get_name(),
      "a",
      "<b> prev element must be <a>, skipping text"
    );
  }

  #[test]
  fn get_prev_element_none_at_start() {
    let (_doc, root) = build_tree();
    let a = element_nodes(&root)[0].clone();
    assert!(get_prev_element(&a).is_none(), "first element has no prev");
  }

  #[test]
  fn is_descendant_or_self_true_for_self() {
    let (_doc, root) = build_tree();
    assert!(is_descendant_or_self(&root, &root));
  }

  #[test]
  fn is_descendant_or_self_true_for_child() {
    let (_doc, root) = build_tree();
    let a = element_nodes(&root)[0].clone();
    assert!(is_descendant_or_self(&a, &root));
  }

  #[test]
  fn is_descendant_or_self_false_for_sibling() {
    let (_doc, root) = build_tree();
    let kids = element_nodes(&root);
    assert!(
      !is_descendant_or_self(&kids[0], &kids[1]),
      "a is not a descendant of b"
    );
  }

  /// A relative XPath query whose context node is a detached (null-pointer)
  /// wrapper — as eqnarray/MathFork row surgery leaves stale `ltx:_Capture_`
  /// cells (base_xmath.rs `equationgroup_join_rows`; the A&A `aa.cls` cluster,
  /// witness 2605.02723) — must recover as an empty result WITHOUT logging an
  /// `Error`: a null node has no descendants, so the empty result is correct
  /// and Perl never reports it. Without the null-context arm this errors and
  /// bumps `REPORT.error`.
  #[test]
  fn findnodes_on_a_null_context_node_recovers_without_an_error() {
    use crate::common::error::snapshot_report_counts;
    let doc = Document::new().unwrap();
    let mut xpath = XPath::new(&doc, HashMap::default());
    let null_node = Node::null();
    assert!(
      null_node.is_null(),
      "precondition: the context node is null"
    );

    let before = snapshot_report_counts().error;
    let found = xpath.findnodes("ltx:Math", Some(&null_node));
    let after = snapshot_report_counts().error;

    assert!(found.is_empty(), "a null-context query yields no nodes");
    assert_eq!(
      after, before,
      "the null context node must be recovered silently, not logged as an Error"
    );
  }
}

#[cfg(test)]
mod parse_chunk_tests {
  //! Pins `parse_chunk`'s contract — the limits a binding author inherits from
  //! Perl `parseChunk`, and the degrade-don't-crash promise `Document::insert_xml`
  //! relies on.
  use super::*;

  #[test]
  fn a_single_well_formed_root_parses() {
    let doc = parse_chunk(r#"<p xmlns="http://www.w3.org/1999/xhtml">hi <b>bold</b></p>"#)
      .expect("single-root xhtml should parse");
    let root = doc.get_root_element().expect("parsed chunk has a root");
    assert_eq!(root.get_name(), "p");
    assert_eq!(root.get_attribute("class"), None);
  }

  #[test]
  fn a_multi_root_fragment_is_rejected() {
    // Faithful to Perl `parseChunk` ("expects only a single node"): a bare
    // fragment of several top-level nodes is NOT well-formed XML. A binding that
    // wants to insert one must wrap it in a single container element itself.
    assert!(parse_chunk("<b>a</b> <i>b</i>").is_err());
    assert!(parse_chunk("bare text").is_err());
    assert!(parse_chunk("").is_err());
  }

  #[test]
  fn an_undefined_html_entity_is_rejected_not_crashed() {
    // XML predefines only lt/gt/amp/quot/apos. `&nbsp;` &c. are HTML entities and
    // are undefined without a DTD, so an (X)HTML snippet carrying one fails to
    // parse. It must surface as a clean Err for the caller to report — never a
    // panic — which is what lets `insert_xml` degrade the one binding.
    assert!(parse_chunk("<p>a&nbsp;b</p>").is_err());
    // The numeric form is fine, and is the portable way to write it.
    assert!(parse_chunk("<p>a&#160;b</p>").is_ok());
  }
}

#[cfg(test)]
mod parse_fragment_tests {
  //! `parse_fragment` accepts what `parse_chunk` cannot (OXIDIZED_DESIGN #66)
  //! WITHOUT loosening the reject-don't-salvage rule that protects author markup.
  use super::*;

  #[test]
  fn a_single_root_still_yields_exactly_one_node() {
    let f = parse_fragment(r#"<p xmlns="http://www.w3.org/1999/xhtml">hi</p>"#).unwrap();
    assert_eq!(f.len(), 1);
    assert_eq!(f.nodes()[0].get_name(), "p");
  }

  #[test]
  fn sibling_roots_are_kept_whole() {
    // The case Perl's parseChunk rejects, and the one libxml's recovery mode
    // silently truncated to `<b>a</b>` before recovery was turned off.
    let f = parse_fragment("<b>a</b><i>b</i>").unwrap();
    assert_eq!(f.len(), 2, "both siblings must survive");
    assert_eq!(f.nodes()[0].get_name(), "b");
    assert_eq!(f.nodes()[1].get_name(), "i");
  }

  #[test]
  fn bare_text_is_a_legitimate_fragment() {
    let f = parse_fragment("just text").unwrap();
    assert_eq!(f.len(), 1);
    assert_eq!(f.nodes()[0].get_content(), "just text");
  }

  #[test]
  fn malformed_markup_is_still_rejected_not_salvaged() {
    // Fragment support must not become a back door to the recovery behaviour:
    // each of these silently mangled the author's content under `recover: true`.
    assert!(parse_fragment("<p>unclosed").is_err(), "unclosed element");
    assert!(parse_fragment("<p>a & b</p>").is_err(), "bare ampersand");
    assert!(
      parse_fragment("<p>a&nbsp;b</p>").is_err(),
      "undeclared entity"
    );
  }

  #[test]
  fn empty_markup_parses_to_no_nodes_rather_than_failing() {
    // Empty input is not malformed — it simply contains nothing, so parsing
    // SUCCEEDS with an empty node list. Whether "nothing" is acceptable is the
    // caller's policy, not the parser's: `Document::insert_xml` treats it as a
    // clean `Error:` rather than silently inserting nothing.
    let f = parse_fragment("").expect("empty markup is not a parse failure");
    assert!(f.is_empty());
    assert_eq!(f.len(), 0);
  }

  #[test]
  fn a_rejection_says_what_to_look_for_not_got_a_null_pointer() {
    // The message a `.rhai` binding author sees is the whole point of failing
    // loudly. rust-libxml collapses every parse failure to `GotNullPointer`
    // ("Got a Null pointer"), which names nothing they can act on; each of the
    // three realistic causes must instead be findable in what we report.
    for markup in ["<p>unclosed", "<p>a & b</p>", "<p>a&nbsp;b</p>"] {
      let err = parse_fragment(markup).expect_err("markup should be rejected");
      assert!(
        !err.to_lowercase().contains("null pointer"),
        "leaked the useless libxml error for {markup:?}: {err}"
      );
      assert!(
        err.contains("unclosed") && err.contains("&amp;") && err.contains("&#160;"),
        "rejection must point at the likely causes for {markup:?}: {err}"
      );
    }
  }

  #[test]
  fn the_wrapper_never_enters_the_result() {
    let f = parse_fragment("<b>a</b><i>b</i>").unwrap();
    assert!(
      !f.nodes().iter().any(|n| name_is(n, FRAGMENT_WRAPPER)),
      "the throwaway wrapper must not be handed back"
    );
  }
}
