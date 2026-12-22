//! The formulas inside a formula's text boxes (`$a\hbox{ if $b$}$`): each is read by its nearest enclosing `parse_rec`,
//! and by the ones around that only while another reading could change it.

use std::cell::Cell;

use latexml_core::{
  common::{error::Result, xml::element_nodes},
  document::{Document, get_node_qname},
  pin,
};
use libxml::tree::Node;
use rustc_hash::FxHashSet;

use super::MathParser;

/// Marks a nested XMath that was read: [`DONE`], [`FAILED`], or how many times while another reading could change it.
/// An attribute, so it rides along when an enclosing parse copies the node.
const NESTED_READ: &str = "_nestedread";
/// Another reading would leave it as it is.
const DONE: &str = "done";
/// As [`DONE`], and it did not parse.
const FAILED: &str = "failed";
/// The most readings a formula gets: a failed part's kludge is read by the second, its wrappers by the next. Some never
/// settle (`)+)(` before an array gains an invisible times at each reading): the bound ends those.
const MOST_READS: u8 = 4;

thread_local! {
  static FORMULA_READS: Cell<usize> = const { Cell::new(0) };
}

/// How many times this thread parsed a formula, nested or not, whatever came of it.
pub fn formula_reads() -> usize { FORMULA_READS.get() }

/// Counts one more parse of a formula ([`formula_reads`]).
pub(super) fn note_formula_read() { FORMULA_READS.set(FORMULA_READS.get() + 1); }

impl MathParser {
  /// Parses the formulas nested in `node`, before `node` itself is, whose parse rebuilds them (Perl
  /// MathParser.pm:314-317). Perl's loop, run by every enclosing `parse_rec`, parses a formula `d` deep 2^d times
  /// (1805.03107, 2505.20009).
  pub(super) fn parse_nested(&mut self, node: &Node, document: &mut Document) -> Result<()> {
    for mut nested in document.findnodes("descendant::ltx:XMath", Some(node)) {
      let read = nested.get_attribute(NESTED_READ);
      let reads: u8 = match read.as_deref() {
        None => 0,
        Some(DONE) => continue,
        Some(FAILED) => {
          self.keep_failure(&nested, node);
          continue;
        },
        // (an enclosing formula earlier in this list, read again, left this node behind for its copy)
        Some(_) if !is_within(&nested, node) => continue,
        Some(reads) => reads.parse().unwrap_or(MOST_READS),
      };
      self.parse(nested.clone(), document)?;
      let reads = reads + 1;
      let mark = if reads < MOST_READS && is_unsettled(&nested) {
        reads.to_string()
      } else if self.failed_xmath_ids.last() == Some(&nested.to_hashable()) {
        String::from(FAILED)
      } else {
        String::from(DONE)
      };
      nested.set_attribute(NESTED_READ, &mark)?;
    }
    Ok(())
  }

  /// `failed_xmath_ids` knows a formula by its node, and a failed one that is not read again may be a copy of the node
  /// read: it is recorded anew, unless a formula between it and `node` parsed, whose reading would have copied it.
  fn keep_failure(&mut self, nested: &Node, node: &Node) {
    let mut above = nested.get_parent();
    while let Some(parent) = above {
      if parent == *node {
        self.failed_xmath_ids.push(nested.to_hashable());
        return;
      }
      if get_node_qname(&parent) == pin!("ltx:XMath")
        && parent.get_attribute(NESTED_READ).as_deref() == Some(DONE)
      {
        return;
      }
      above = parent.get_parent();
    }
  }

  /// Drops the failures recorded since the `from`th whose node was released with its formula's old content: a node
  /// allocated there later was taken for one, and its formula flagged unparsed in some runs only (1410.4917).
  pub(super) fn forget_released_failures(&mut self, from: usize, released: &FxHashSet<usize>) {
    if self.failed_xmath_ids.len() > from {
      let live = self.failed_xmath_ids.split_off(from);
      self
        .failed_xmath_ids
        .extend(live.into_iter().filter(|failed| !released.contains(failed)));
    }
  }
}

/// Whether another reading could change a formula: an XMArg or XMWrap is left in it, whose parse can, or a formula
/// nested in it is to be read again, which its `text=` shows.
fn is_unsettled(formula: &Node) -> bool {
  element_nodes(formula).iter().any(|child| {
    let tag = get_node_qname(child);
    if tag == pin!("ltx:XMath") {
      child
        .get_attribute(NESTED_READ)
        .is_some_and(|read| read != DONE && read != FAILED)
    } else {
      tag == pin!("ltx:XMArg") || tag == pin!("ltx:XMWrap") || is_unsettled(child)
    }
  })
}

/// Whether `node` still hangs below `ancestor`.
fn is_within(node: &Node, ancestor: &Node) -> bool {
  std::iter::successors(node.get_parent(), Node::get_parent).any(|parent| parent == *ancestor)
}
