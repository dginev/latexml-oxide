//! The elements a document holds by `xml:id`, for a lookup with no `Document` at hand (the math parser's `XMRef`s),
//! where a search of the whole tree per reference is quadratic (2106.10165, 2605.06431).
//!
//! `Document::idstore` cannot answer it: an id is unrecorded while its node still stands in the tree, and a miss would
//! not mean "none". This index holds every element that stood in the tree with an id when it was made or that a
//! `record_id*` has named since (nothing else gives an element an id), and [`find_by_id`] keeps those that stand there
//! now. Most documents never ask, so an element is filed under its id only when one does.

use std::cell::RefCell;

use libxml::{
  readonly::RoNode,
  tree::{Node, NodeType},
};
use rustc_hash::FxHashMap;

use super::Document;
use crate::common::xml::XML_NS;

struct IdIndex {
  /// The document node the elements stand under.
  top:     Node,
  /// The elements named since the last lookup, yet to be filed.
  unfiled: Vec<Node>,
  by_id:   FxHashMap<String, Vec<Node>>,
}

thread_local! {
  static ID_INDEX: RefCell<Option<IdIndex>> = const { RefCell::new(None) };
}

/// Keeps the index alive; its drop, a panic's unwinding included, forgets it before its document can go.
#[must_use]
pub struct IdIndexGuard(());

impl Drop for IdIndexGuard {
  fn drop(&mut self) { ID_INDEX.with(|cell| *cell.borrow_mut() = None); }
}

/// What the index says of an id.
#[derive(Debug, PartialEq)]
pub enum IdLookup {
  /// One element holds it.
  Found(Node),
  /// None does.
  Absent,
  /// Several do, or the tree is not the indexed one: search it.
  Unknown,
}

impl Document {
  /// Index this document's elements by `xml:id`, until the guard drops.
  pub fn index_ids(&self) -> IdIndexGuard {
    let index = self.document.get_root_element().map(|root| {
      let mut unfiled = Vec::new();
      let mut next = Some(root.as_readonly());
      while let Some(node) = next {
        if node.has_attribute_ns("id", XML_NS) {
          unfiled.push(self.document.node_from_readonly(node));
        }
        next = next_element(node);
      }
      IdIndex {
        top: top_of(&root),
        unfiled,
        by_id: FxHashMap::default(),
      }
    });
    ID_INDEX.with(|cell| *cell.borrow_mut() = index);
    IdIndexGuard(())
  }
}

/// The element after `node` in document order.
fn next_element(node: RoNode) -> Option<RoNode> {
  if let Some(child) = node.get_first_element_child() {
    return Some(child);
  }
  let mut above = Some(node);
  while let Some(node) = above {
    if let Some(sibling) = node.get_next_element_sibling() {
      return Some(sibling);
    }
    above = node.get_parent();
  }
  None
}

/// `node` is being given an `xml:id`.
pub(super) fn note_named(node: &Node) {
  ID_INDEX.with(|cell| {
    if let Some(IdIndex { unfiled, .. }) = cell.borrow_mut().as_mut() {
      // A parse frees most of what it names: the list grows only when the living fill half of it.
      if unfiled.len() == unfiled.capacity() {
        unfiled.retain(|named| !is_freed(named));
        if unfiled.len() > unfiled.capacity() / 2 {
          unfiled.reserve(unfiled.capacity());
        }
      }
      unfiled.push(node.clone());
    }
  });
}

impl IdIndex {
  /// File each unfiled element under the id it holds now. One that loses it stays filed: `find_by_id` rereads the id.
  fn file(&mut self) {
    for node in self.unfiled.drain(..) {
      if let Some(id) = node.get_attribute_ns("id", XML_NS) {
        let nodes = self.by_id.entry(id).or_default();
        nodes.retain(|held| !is_freed(held) && *held != node);
        nodes.push(node);
      }
    }
  }
}

/// The element holding `id` in the tree whose topmost node is `top` ([`top_of`]).
pub fn find_by_id(top: &Node, id: &str) -> IdLookup {
  ID_INDEX.with(|cell| {
    let mut borrow = cell.borrow_mut();
    let Some(index) = borrow
      .as_mut()
      .filter(|index| index.top == *top && top.get_type() == Some(NodeType::DocumentNode))
    else {
      return IdLookup::Unknown;
    };
    index.file();
    let mut standing = index.by_id.get(id).into_iter().flatten().filter(|node| {
      !is_freed(node)
        && node.get_attribute_ns("id", XML_NS).as_deref() == Some(id)
        && top_of(node) == *top
    });
    match (standing.next(), standing.next()) {
      (None, _) => IdLookup::Absent,
      (Some(node), None) => IdLookup::Found(node.clone()),
      _ => IdLookup::Unknown,
    }
  })
}

/// The topmost node above `node`: the document's own for a node in its tree, a detached tree's root otherwise.
pub fn top_of(node: &Node) -> Node {
  let mut top = node.clone();
  while let Some(parent) = top.get_parent() {
    top = parent;
  }
  top
}

/// Freeing a node nulls every wrapper of it (libxml 0.3.28 `Node::free_subtree`), so a freed one is never handed back.
fn is_freed(node: &Node) -> bool { node.to_hashable() == 0 }
