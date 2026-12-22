//! Taking a removed node's box out of the boxes of the nodes around it: Perl `removeNodeBox`
//! (Core/Document.pm:1704-1723). Perl copies and scans the whole list per removal, O(n²) in a paragraph of n collapsing
//! `<text>`s, nearly always for a box it does not hold (1806.01746: all but 10 of 3.2 million). OXIDIZED_DESIGN_DIVERGENCES #319.

use std::rc::Weak;

use libxml::tree::Node;
use rustc_hash::{FxHashMap, FxHashSet};

use super::{Document, box_mode, is_autoopened_element, node_box_list, same_box, unlist};
use crate::{
  BoxOps, Digested, DigestedData,
  common::{arena::SymHashMap, object::Object, store::Stored},
  list::List,
  pin,
};

/// Below this many boxes a list is scanned whole, without a tally.
const TALLIED_LEN: usize = 64;
/// Tallies of lists that are gone are looked for from this many tallies on, then each time the tallies double.
const FIRST_SWEEP: usize = 256;

/// How often each box is in a node's own list: a box not there costs no scan, and Perl drops every equal one, which can
/// be there twice (`\copy0 x\copy0`), so stopping at the first match needs the count.
struct Tally {
  /// The list, beside the serial in its `node_box` property.
  list:    Weak<DigestedData>,
  /// The list's first `counted` boxes are in `once` and `again`; those pushed since are not yet.
  counted: usize,
  /// Each box there, and how many more times the few that are there again (half the memory of one map of counts).
  once:    FxHashSet<usize>,
  again:   FxHashMap<usize, u32>,
}

#[derive(Default)]
pub(super) struct NodeBoxTallies {
  tallies:  FxHashMap<i64, Tally>,
  serial:   i64,
  sweep_at: usize,
}

impl NodeBoxTallies {
  /// A new tally's serial. The tallies of lists that are gone are dropped, never one of a list still held: a removal
  /// walks every open level, and a tally dropped there is rebuilt at once.
  fn new_serial(&mut self) -> i64 {
    if self.tallies.len() >= self.sweep_at.max(FIRST_SWEEP) {
      self.tallies.retain(|_, t| t.list.strong_count() > 0);
      self.sweep_at = 2 * self.tallies.len();
    }
    self.serial += 1;
    self.serial
  }

  /// How often `thisbox` is in `list`, the node's own flat list held by `own`.
  fn times(&mut self, own: &Digested, list: &mut List, thisbox: &Digested) -> usize {
    let tallied = match list.properties.get_sym(pin!("node_box")) {
      Some(Stored::Int(serial)) => (self.tallies.get(serial))
        .is_some_and(|t| t.list.as_ptr() == own.as_ptr() && t.counted <= list.boxes.len())
        .then_some(*serial),
      _ => None,
    };
    // (a tallied list that shrank keeps its tally)
    let serial = match tallied {
      Some(serial) => serial,
      None if list.boxes.len() < TALLIED_LEN => {
        return (looked_at(&list.boxes).iter())
          .filter(|b| same_box(b, thisbox))
          .count();
      },
      None => {
        let serial = self.new_serial();
        list
          .properties
          .insert_sym(pin!("node_box"), Stored::Int(serial));
        serial
      },
    };
    let tally = self.tallies.entry(serial).or_insert_with(|| Tally {
      list:    own.downgrade(),
      counted: 0,
      once:    FxHashSet::default(),
      again:   FxHashMap::default(),
    });
    for b in looked_at(&list.boxes[tally.counted..]) {
      let b = b.as_ptr() as usize;
      if !tally.once.insert(b) {
        *tally.again.entry(b).or_default() += 1;
      }
    }
    tally.counted = list.boxes.len();
    let gone = thisbox.as_ptr() as usize;
    let times = match tally.once.remove(&gone) {
      true => 1 + tally.again.remove(&gone).unwrap_or(0) as usize,
      false => 0,
    };
    tally.counted -= times;
    times
  }

  /// Take `thisbox` out of `orig` in place, leaving what [`node_box_list`] would build of the rest. False when `orig`
  /// is not a list of the node's own, or keeps fewer than two boxes: the caller builds the new box.
  fn take_out(&mut self, orig: &Digested, thisbox: &Digested) -> bool {
    // (a `token-locators` build folds the locator over the whole list)
    if orig.strong_count() != 1 || cfg!(feature = "token-locators") {
      return false;
    }
    let DigestedData::List(cell) = orig.data() else {
      return false;
    };
    let Ok(mut list) = cell.try_borrow_mut() else {
      return false;
    };
    let list = &mut *list;
    if !list.properties.contains_key_sym(&pin!("node_box")) {
      return false;
    }
    let times = self.times(orig, list, thisbox);
    if times == 0 {
      return true;
    }
    if list.boxes.len() - times < 2 {
      return false;
    }
    // The last `times` matches are all of them: look from the end.
    let mut from = list.boxes.len();
    let mut left = times;
    while left > 0 && from > 0 {
      from -= 1;
      if same_box(&looked_at(&list.boxes[from..=from])[0], thisbox) {
        left -= 1;
      }
    }
    if times == 1 {
      list.boxes.remove(from);
    } else {
      let tail = list.boxes.split_off(from);
      list
        .boxes
        .extend(tail.into_iter().filter(|b| !same_box(b, thisbox)));
    }
    // As `List::new` and `node_box_list` give them.
    list.font = (list.boxes.iter().rev()).find_map(|b| b.get_font().ok().flatten());
    list.locator = list.boxes.iter().rev().find_map(|b| b.get_locator());
    let kept: Vec<_> = [pin!("node_box"), pin!("mode")]
      .into_iter()
      .filter_map(|key| Some((key, list.properties.get_sym(key)?.clone())))
      .collect();
    if list.properties.len() > kept.len() {
      list.properties = SymHashMap::default();
      for (key, value) in kept {
        list.properties.insert_sym(key, value);
      }
    }
    true
  }
}

/// `boxes`, counted by the tests as looked at.
#[inline]
fn looked_at(boxes: &[Digested]) -> &[Digested] {
  #[cfg(test)]
  tests::LOOKED.with(|n| n.set(n.get() + boxes.len()));
  boxes
}

/// Whether `thisbox` is in `bx`'s `unlist`, without copying the list.
fn holds(bx: &Digested, thisbox: &Digested) -> bool {
  match bx.data() {
    DigestedData::List(cell) => cell
      .try_borrow()
      .is_ok_and(|list| list.boxes.iter().any(|b| same_box(b, thisbox))),
    _ => false,
  }
}

impl Document {
  /// Perl `removeNodeBox` (Core/Document.pm:1704-1723): `thisbox`, the box of
  /// a node being removed from `node`, leaves the box of `node` and of each
  /// auto-opened ancestor in turn — the whole box if it is `thisbox`, else
  /// every `thisbox` is dropped from its `unlist` (one level: a box nested deeper
  /// is not seen, as Perl notes).
  pub(super) fn remove_node_box(&mut self, node: &Node, thisbox: &Digested) {
    let mut node = node.clone();
    loop {
      let key = node.to_hashable();
      if let Some(orig) = self.node_boxes.get(&key) {
        if same_box(orig, thisbox) {
          self.node_boxes.remove(&key);
        } else if !self.node_box_tallies.take_out(orig, thisbox) && holds(orig, thisbox) {
          let mode = box_mode(orig);
          let rest: Vec<Digested> = unlist(orig)
            .into_iter()
            .filter(|b| !same_box(b, thisbox))
            .collect();
          // Perl `List(@rest, mode => $mode)`: one box of that mode is itself.
          let list = if rest.len() == 1 && mode.is_none_or(|m| box_mode(&rest[0]) == Some(m)) {
            rest.into_iter().next().unwrap()
          } else {
            node_box_list(rest, mode)
          };
          self.node_boxes.insert(key, list);
        }
      }
      match node.get_parent() {
        Some(parent) if is_autoopened_element(&parent) => node = parent,
        _ => break,
      }
    }
  }
}

#[cfg(test)]
mod tests;
