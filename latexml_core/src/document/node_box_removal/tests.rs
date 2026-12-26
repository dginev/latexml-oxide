//! A removal copies nothing and looks at a handful of boxes, however long the list; its result is Perl's filter.

use std::{cell::Cell, rc::Rc};

use super::*;
use crate::{
  Tbox,
  common::{
    arena::{self, SymStr},
    dimension::Dimension,
    font::Font,
  },
};

thread_local! {
  /// Boxes a removal looked at (`looked_at`).
  pub(super) static LOOKED: Cell<usize> = const { Cell::new(0) };
}

fn boxed() -> Digested {
  Tbox {
    font: Rc::new(Font::text_default()),
    ..Tbox::default()
  }
  .into()
}

/// A document whose root holds `boxes`, appended one at a time.
fn document_of(boxes: &[Digested]) -> (Document, Node) {
  let mut document = Document::new();
  let node = Node::new("p", None, &document.document).unwrap();
  document.document.set_root_element(&node);
  for b in boxes {
    document.append_node_box(&node, b);
  }
  (document, node)
}

fn addresses(boxes: &[Digested]) -> Vec<usize> {
  boxes.iter().map(|b| b.as_ptr() as usize).collect()
}

/// The node's list, as addresses.
fn members(document: &Document, node: &Node) -> Vec<usize> {
  addresses(&unlist(&document.node_boxes[&node.to_hashable()]))
}

/// The address of the node's list itself: another one means the list was copied.
#[cfg(not(feature = "token-locators"))]
fn list_address(document: &Document, node: &Node) -> usize {
  document.node_boxes[&node.to_hashable()].as_ptr() as usize
}

/// More open levels than tallies were once kept (each `\color` outside a group opens one): a removal looks at none of
/// their boxes twice. Clearing the tallies during the walk made 1,000 coloured words 6 times slower than no tally.
#[test]
#[cfg(not(feature = "token-locators"))]
fn a_removal_under_many_open_levels_looks_at_each_box_once() {
  const LEVELS: usize = 300;
  const LEN: usize = 70;
  let (mut document, mut node) = document_of(&[]);
  let mut levels = vec![node.clone()];
  for _ in 1..LEVELS {
    let mut text = Node::new("text", None, &document.document).unwrap();
    node.set_attribute("_autoopened", "true").unwrap();
    node.add_child(&mut text).unwrap();
    levels.push(text.clone());
    node = text;
  }
  let stay: Vec<Digested> = (0..LEN).map(|_| boxed()).collect();
  for b in &stay {
    document.append_node_box(&node, b);
  }
  LOOKED.with(|n| n.set(0));
  let gone: Vec<Digested> = (0..50).map(|_| boxed()).collect();
  for b in &gone {
    document.remove_node_box(&node, b);
  }
  let looked = LOOKED.with(Cell::get);
  assert!(looked <= LEVELS * LEN, "{looked} boxes looked at");
  for level in &levels {
    assert_eq!(members(&document, level), addresses(&stay));
  }
}

/// The tallies of paragraphs the document has let go of do not pile up.
#[test]
fn tallies_go_with_their_lists() {
  let boxes: Vec<Digested> = (0..TALLIED_LEN).map(|_| boxed()).collect();
  let (mut document, node) = document_of(&[]);
  for _ in 0..3 * FIRST_SWEEP {
    for b in &boxes {
      document.append_node_box(&node, b);
    }
    document.remove_node_box(&node, &boxed());
    document.node_boxes.remove(&node.to_hashable());
  }
  let kept = document.node_box_tallies.tallies.len();
  assert!(kept <= FIRST_SWEEP, "{kept} tallies kept");
}

/// 1806.01746: n boxes come and go at the end of a list of n. Each removal copied all of it.
#[test]
#[cfg(not(feature = "token-locators"))]
fn a_removal_neither_copies_nor_scans_the_list() {
  const N: usize = 2_000;
  let stay: Vec<Digested> = (0..N).map(|_| boxed()).collect();
  let (mut document, node) = document_of(&stay[..2]);
  let list = list_address(&document, &node);
  LOOKED.with(|n| n.set(0));
  for b in &stay[2..] {
    let goes = boxed();
    document.append_node_box(&node, &goes);
    document.append_node_box(&node, b);
    document.remove_node_box(&node, &goes);
    assert_eq!(list_address(&document, &node), list, "the list was copied");
    // a box the list does not hold
    document.remove_node_box(&node, &boxed());
  }
  assert_eq!(members(&document, &node), addresses(&stay));
  let looked = LOOKED.with(Cell::get);
  // (the short list's whole scans: 2 × 64 × 64)
  assert!(looked < 5 * N + 8_192, "{looked} boxes looked at");
}

/// Perl's `grep { $_ ne $box }` drops every equal box, near the end or not, in a short list and in a long one.
#[test]
fn a_removal_drops_every_equal_box() {
  for n in [3, 300] {
    let twice = boxed();
    let mut boxes: Vec<Digested> = (0..n).map(|_| boxed()).collect();
    boxes.insert(1, twice.clone());
    boxes.push(twice.clone());
    let (mut document, node) = document_of(&boxes);
    assert_eq!(members(&document, &node), addresses(&boxes));
    document.remove_node_box(&node, &twice);
    boxes.retain(|b| !same_box(b, &twice));
    assert_eq!(members(&document, &node), addresses(&boxes));
  }
}

/// A tallied list that shrinks under `TALLIED_LEN` and grows again: its tally misses nothing.
#[test]
fn a_tally_outlives_a_short_list() {
  let mut boxes: Vec<Digested> = (0..TALLIED_LEN).map(|_| boxed()).collect();
  let (mut document, node) = document_of(&boxes);
  // (kept alive: a freed box's address would be given to the next one)
  let mut gone = Vec::new();
  let mut take = |at: usize, boxes: &mut Vec<Digested>, more: usize| {
    gone.push(boxes.remove(at));
    document.remove_node_box(&node, gone.last().unwrap());
    for _ in 0..more {
      boxes.push(boxed());
      document.append_node_box(&node, boxes.last().unwrap());
    }
    assert_eq!(members(&document, &node), addresses(boxes));
  };
  take(9, &mut boxes, 0);
  take(9, &mut boxes, 2);
  take(TALLIED_LEN - 2, &mut boxes, 0);
}

/// Appends and removals in a mixed order, few distinct boxes, some without a font of their own: always the list a
/// rebuild gives, down to one box and none, and while someone else holds the list.
#[test]
fn removals_in_place_give_what_a_rebuild_gives() {
  removals_give_a_rebuild(None);
  removals_give_a_rebuild(Some(pin!("horizontal")));
}

/// `mode`: that of every box, and so of the list.
fn removals_give_a_rebuild(mode: Option<SymStr>) {
  let pool: Vec<Digested> = (0..150)
    .map(|at| {
      let mut b: Digested = match at % 5 {
        0 => crate::whatsit::Whatsit::default().into(),
        _ => boxed(),
      };
      if let Some(mode) = mode {
        b.set_property("mode", Stored::String(mode));
      }
      b
    })
    .collect();
  let (mut document, node) = document_of(&[]);
  let mut model: Vec<Digested> = Vec::new();
  let mut held = None;
  let mut seed = 7_usize;
  for step in 0..6_000 {
    seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345) % (1 << 31);
    let b = &pool[(seed >> 8) % pool.len()];
    // grows to a long list, then shrinks to none, twice; between, it goes back and forth over `TALLIED_LEN`
    let grows = match step % 3_000 {
      0..1_000 => 7,
      1_000..2_000 if model.len() < TALLIED_LEN => 7,
      _ => 1,
    };
    // a size measured before the change: dropped by it, and kept where nothing changed
    if model.len() > 1 {
      let mut sized = document.node_boxes[&node.to_hashable()].clone();
      sized.set_property("cached_width", Dimension(7));
    }
    let before = model.len();
    if (seed >> 20) % 8 < grows {
      if model.last().is_none_or(|last| !same_box(last, b)) {
        model.push(b.clone());
      }
      document.append_node_box(&node, b);
    } else {
      model.retain(|m| !same_box(m, b));
      document.remove_node_box(&node, b);
    }
    let changed = model.len() != before;
    let now = document.node_boxes.get(&node.to_hashable()).cloned();
    match (&now, model.len()) {
      (None, len) => assert_eq!(len, 0, "step {step}"),
      (Some(bx), 1) => assert_eq!(addresses(&unlist(bx)), addresses(&model), "step {step}"),
      (Some(bx), _) => {
        assert_eq!(addresses(&unlist(bx)), addresses(&model), "step {step}");
        let mut rebuilt = node_box_list(model.clone(), mode);
        if !changed {
          rebuilt.set_property("cached_width", Dimension(7));
        }
        let (DigestedData::List(list), DigestedData::List(rebuilt)) = (bx.data(), rebuilt.data())
        else {
          panic!("step {step}: not a list");
        };
        let (list, rebuilt) = (list.borrow(), rebuilt.borrow());
        assert_eq!(
          list.font.as_ref().map(Rc::as_ptr),
          rebuilt.font.as_ref().map(Rc::as_ptr),
          "step {step}"
        );
        assert_eq!(list.locator, rebuilt.locator, "step {step}");
        assert_eq!(properties(&list), properties(&rebuilt), "step {step}");
      },
    }
    // now and then the list is held elsewhere, and must not change there
    if step % 97 == 0 {
      held = now.map(|bx| (addresses(&unlist(&bx)), bx));
    } else if step % 97 == 20
      && let Some((then, bx)) = held.take()
    {
      assert_eq!(
        addresses(&unlist(&bx)),
        then,
        "step {step}: a held list changed"
      );
    }
  }
}

/// The list's properties, `node_box` by its presence.
fn properties(list: &List) -> Vec<(String, String)> {
  let mut all: Vec<_> = (list.properties.iter())
    .map(|(key, value)| match *key == pin!("node_box") {
      true => ("node_box".to_string(), String::new()),
      false => (arena::to_string(*key), format!("{value:?}")),
    })
    .collect();
  all.sort();
  all
}
