//! The `ltx:note` elements a document holds, indexed for `relocate_footnote` so pairing marks and texts does not walk
//! the whole document per note (1710.04616, 2507.19753, 0706.4331, astro-ph0602027).

use std::cmp::Ordering;

use libxml::tree::{Node, NodeType};
use rustc_hash::FxHashMap;

use super::Document;
use crate::{common::model, document::id_index::top_of};

/// Attributes whose mutation can change whether or where an `ltx:note` is indexed.
pub(crate) fn is_note_index_attr(key: &str) -> bool {
  matches!(
    key,
    "role" | "mark" | "_fnvalue" | "_fnseries" | "_namemark" | "_namekeys"
  )
}

/// Strip ASCII space (U+0020) only, matching XPath `translate(@mark, ' ', '')`.
pub fn normalize_note_mark(mark: &str) -> String { mark.replace(' ', "") }

/// Whether `node` is an `ltx:<local_name>` element.
pub fn is_ltx_elem(node: &Node, local_name: &str) -> bool {
  node.get_type() == Some(NodeType::ElementNode)
    && node.get_name() == local_name
    && node
      .as_readonly()
      .with_namespace_href(|href| href == Some(model::LTX_NAMESPACE))
}

/// Whether `node` is an `ltx:note` element.
pub fn is_ltx_note(node: &Node) -> bool { is_ltx_elem(node, "note") }

fn is_freed(node: &Node) -> bool { node.to_hashable() == 0 }

/// Whether `role` names an unpaired note mark or text (`<type>mark` or `<type>text`).
fn is_pairable_role(role: &str) -> bool {
  role.len() > 4 && (role.ends_with("mark") || role.ends_with("text"))
}

/// Compact per-key bucket: a small `Vec` for the common 1–8 note case, promoted to a pointer-keyed
/// map if many unpaired notes share one key so insertion and retirement stay O(1).
enum NoteBucket {
  Small(Vec<Node>),
  Large(FxHashMap<usize, Node>),
}

impl Default for NoteBucket {
  fn default() -> Self { Self::Small(Vec::new()) }
}

impl NoteBucket {
  const PROMOTE_AT: usize = 8;

  fn insert(&mut self, node: &Node, expected_role: &str) {
    match self {
      Self::Small(vec) => {
        if vec.contains(node) {
          return;
        }
        if vec.len() >= Self::PROMOTE_AT {
          vec.retain(|n| !is_freed(n) && n.get_attribute("role").as_deref() == Some(expected_role));
        }
        if vec.len() >= Self::PROMOTE_AT {
          let mut map = FxHashMap::with_capacity_and_hasher(vec.len() + 1, Default::default());
          for n in vec.drain(..) {
            map.insert(n.to_hashable(), n);
          }
          map.insert(node.to_hashable(), node.clone());
          *self = Self::Large(map);
        } else {
          vec.push(node.clone());
        }
      },
      Self::Large(map) => {
        map.insert(node.to_hashable(), node.clone());
      },
    }
  }

  fn remove(&mut self, node: &Node) {
    match self {
      Self::Small(vec) => vec.retain(|n| !is_freed(n) && n != node),
      Self::Large(map) => {
        map.remove(&node.to_hashable());
      },
    }
  }

  fn retain<F: FnMut(&Node) -> bool>(&mut self, mut keep: F) {
    match self {
      Self::Small(vec) => vec.retain(|n| keep(n)),
      Self::Large(map) => map.retain(|_, n| keep(n)),
    }
  }

  fn for_each<F: FnMut(&Node)>(&self, mut f: F) {
    match self {
      Self::Small(vec) => vec.iter().for_each(&mut f),
      Self::Large(map) => map.values().for_each(&mut f),
    }
  }

  fn is_empty(&self) -> bool {
    match self {
      Self::Small(vec) => vec.is_empty(),
      Self::Large(map) => map.is_empty(),
    }
  }
}

fn remove_from_map(
  map: &mut FxHashMap<String, FxHashMap<String, NoteBucket>>,
  role: &str,
  key: &str,
  node: &Node,
) {
  if let Some(inner) = map.get_mut(role)
    && let Some(bucket) = inner.get_mut(key)
  {
    bucket.remove(node);
    if bucket.is_empty() {
      inner.remove(key);
    }
  }
}

/// Compare two nodes in the same document by DOM document order (pre-order traversal).
pub fn compare_document_order(a: &Node, b: &Node) -> Ordering {
  if a == b {
    return Ordering::Equal;
  }
  let mut chain_a = Vec::with_capacity(8);
  let mut cur = Some(a.clone());
  while let Some(n) = cur {
    cur = n.get_parent();
    chain_a.push(n);
  }
  let mut chain_b = Vec::with_capacity(8);
  let mut cur = Some(b.clone());
  while let Some(n) = cur {
    cur = n.get_parent();
    chain_b.push(n);
  }
  let mut ia = chain_a.len();
  let mut ib = chain_b.len();
  while ia > 0 && ib > 0 && chain_a[ia - 1] == chain_b[ib - 1] {
    ia -= 1;
    ib -= 1;
  }
  if ia == 0 {
    return Ordering::Less;
  }
  if ib == 0 {
    return Ordering::Greater;
  }
  let sib_a = &chain_a[ia - 1];
  let sib_b = &chain_b[ib - 1];
  let mut fwd = sib_a.get_next_sibling();
  let mut bwd = sib_a.get_prev_sibling();
  loop {
    if let Some(ref f) = fwd {
      if f == sib_b {
        return Ordering::Less;
      }
      fwd = f.get_next_sibling();
    }
    if let Some(ref p) = bwd {
      if p == sib_b {
        return Ordering::Greater;
      }
      bwd = p.get_prev_sibling();
    }
    if fwd.is_none() && bwd.is_none() {
      return Ordering::Equal;
    }
  }
}

/// Per-document index of `ltx:note` elements for O(1) amortized mark/text lookup.
#[derive(Default)]
pub(crate) struct NoteIndex {
  /// Newly opened or attribute-updated `ltx:note` elements waiting to be filed.
  unfiled:       Vec<Node>,
  /// Unpaired `*mark`/`*text` notes by `role -> normalize_note_mark(@mark)`.
  /// Notes without `@mark` are filed under `""`, matching XPath `translate(@mark,' ','')=''`.
  by_mark:       FxHashMap<String, FxHashMap<String, NoteBucket>>,
  /// Unpaired `*mark`/`*text` notes by `role -> @_fnvalue`.
  by_value:      FxHashMap<String, FxHashMap<String, NoteBucket>>,
  /// Notes filed with `role` `"footnotetext"` or `"endnotetext"`, for the end-of-document pass.
  pending_texts: FxHashMap<usize, Node>,
}

impl NoteIndex {
  pub(crate) fn record(&mut self, node: &Node) {
    if self.unfiled.last() == Some(node) {
      return;
    }
    if self.unfiled.len() == self.unfiled.capacity() && !self.unfiled.is_empty() {
      self.unfiled.retain(|n| !is_freed(n));
      if self.unfiled.len() > self.unfiled.capacity() / 2 {
        self.unfiled.reserve(self.unfiled.capacity());
      }
    }
    self.unfiled.push(node.clone());
  }

  fn file(&mut self) {
    for node in self.unfiled.drain(..) {
      if is_freed(&node) {
        continue;
      }
      let Some(role) = node.get_attribute("role") else {
        continue;
      };
      if !is_pairable_role(&role) {
        continue;
      }
      let mark_key = node
        .get_attribute("mark")
        .map_or_else(String::new, |m| normalize_note_mark(&m));
      self
        .by_mark
        .entry(role.clone())
        .or_default()
        .entry(mark_key)
        .or_default()
        .insert(&node, &role);

      if let Some(val) = node.get_attribute("_fnvalue") {
        self
          .by_value
          .entry(role.clone())
          .or_default()
          .entry(val)
          .or_default()
          .insert(&node, &role);
      }

      if role == "footnotetext" || role == "endnotetext" {
        self.pending_texts.insert(node.to_hashable(), node);
      }
    }
  }

  /// Remove a note from its current buckets once paired or unlinked, keeping buckets O(open notes).
  pub(crate) fn retire(&mut self, node: &Node) {
    // (one that is not the last stays: the next `file` reads its role again)
    if self.unfiled.last() == Some(node) {
      self.unfiled.pop();
    }
    if let Some(role) = node.get_attribute("role")
      && is_pairable_role(&role)
    {
      let mark_key = node
        .get_attribute("mark")
        .map_or_else(String::new, |m| normalize_note_mark(&m));
      remove_from_map(&mut self.by_mark, &role, &mark_key, node);
      if let Some(val) = node.get_attribute("_fnvalue") {
        remove_from_map(&mut self.by_value, &role, &val, node);
      }
    }
    self.pending_texts.remove(&node.to_hashable());
  }
}

impl Document {
  /// Record a newly opened or attribute-changed `ltx:note` for [`Self::notes_by_mark`] and [`Self::notes_by_value`].
  pub fn record_note(&mut self, node: &Node) { self.notes.record(node); }

  /// Drop a paired or unlinked `ltx:note` from its open buckets.
  pub fn retire_note(&mut self, node: &Node) { self.notes.retire(node); }

  /// In-document `ltx:note` elements with `role`, normalized `@mark == key`, and neither `@_namemark` nor
  /// `@_namekeys`, sorted into document order.
  pub fn notes_by_mark(&mut self, role: &str, key: &str, checked: &mut usize) -> Vec<Node> {
    self.notes.file();
    let doc_top = self.document.as_node();
    let Some(inner) = self.notes.by_mark.get_mut(role) else {
      return Vec::new();
    };
    let Some(bucket) = inner.get_mut(key) else {
      return Vec::new();
    };
    bucket.retain(|n| {
      !is_freed(n)
        && n.get_attribute("role").as_deref() == Some(role)
        && n
          .get_attribute("mark")
          .map_or_else(String::new, |m| normalize_note_mark(&m))
          == key
    });
    let mut out = Vec::new();
    bucket.for_each(|n| {
      *checked += 1;
      if top_of(n) == doc_top
        && n.get_attribute("_namemark").is_none()
        && n.get_attribute("_namekeys").is_none()
      {
        out.push(n.clone());
      }
    });
    if bucket.is_empty() {
      inner.remove(key);
    }
    if out.len() > 1 {
      out.sort_by(compare_document_order);
    }
    out
  }

  /// In-document `ltx:note` elements with `role` and `@_fnvalue == value`, sorted into document order.
  pub fn notes_by_value(&mut self, role: &str, value: &str, checked: &mut usize) -> Vec<Node> {
    self.notes.file();
    let doc_top = self.document.as_node();
    let Some(inner) = self.notes.by_value.get_mut(role) else {
      return Vec::new();
    };
    let Some(bucket) = inner.get_mut(value) else {
      return Vec::new();
    };
    bucket.retain(|n| {
      !is_freed(n)
        && n.get_attribute("role").as_deref() == Some(role)
        && n.get_attribute("_fnvalue").as_deref() == Some(value)
    });
    let mut out = Vec::new();
    bucket.for_each(|n| {
      *checked += 1;
      if top_of(n) == doc_top {
        out.push(n.clone());
      }
    });
    if bucket.is_empty() {
      inner.remove(value);
    }
    if out.len() > 1 {
      out.sort_by(compare_document_order);
    }
    out
  }

  /// In-document `ltx:note` elements still carrying `role` `"footnotetext"` or `"endnotetext"`, in document order.
  pub fn pending_footnote_texts(&mut self) -> Vec<Node> {
    self.notes.file();
    let doc_top = self.document.as_node();
    self.notes.pending_texts.retain(|_, n| {
      !is_freed(n)
        && matches!(
          n.get_attribute("role").as_deref(),
          Some("footnotetext" | "endnotetext")
        )
    });
    let mut out: Vec<Node> = self
      .notes
      .pending_texts
      .values()
      .filter(|n| top_of(n) == doc_top)
      .cloned()
      .collect();
    if out.len() > 1 {
      out.sort_by(compare_document_order);
    }
    out
  }
}

#[cfg(test)]
mod tests {
  use libxml::tree::Document as XmlDoc;

  use super::*;

  #[test]
  fn document_order_handles_ancestors_siblings_and_subtrees() {
    let mut doc = XmlDoc::new().unwrap();
    let mut root = Node::new("doc", None, &doc).unwrap();
    doc.set_root_element(&root);
    let mut a = Node::new("a", None, &doc).unwrap();
    let mut a1 = Node::new("a1", None, &doc).unwrap();
    let mut a2 = Node::new("a2", None, &doc).unwrap();
    let mut b = Node::new("b", None, &doc).unwrap();
    let mut b1 = Node::new("b1", None, &doc).unwrap();
    a.add_child(&mut a1).unwrap();
    a.add_child(&mut a2).unwrap();
    b.add_child(&mut b1).unwrap();
    root.add_child(&mut a).unwrap();
    root.add_child(&mut b).unwrap();

    let mut nodes = vec![b1.clone(), a2.clone(), b.clone(), a1.clone(), a.clone()];
    nodes.sort_by(compare_document_order);
    assert_eq!(nodes, vec![a, a1, a2, b, b1]);
  }
}
