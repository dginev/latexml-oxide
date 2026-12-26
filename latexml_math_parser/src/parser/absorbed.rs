//! The space at the sides of an operator that an n-ary application absorbs: one token stands for every `+` of
//! `a\;+\;b\;+\;c` (Perl MathParser.pm:1510, "$op1 GOES AWAY", its padding with it: KNOWN_PERL_ERRORS #1684).

use latexml_core::document::Document;
use libxml::tree::Node;

use crate::{semantics::same_operator, util::get_xmhint_spacing};

/// Gives that space to the operands before and after the operator. `nodes` are the formula's items once the parse tree
/// has taken those it uses, so the others have no parent.
pub(super) fn hand_on_space(nodes: &[Node], document: &Document) {
  for (i, absorbed) in nodes.iter().enumerate().filter(|(_, node)| !is_used(node)) {
    // (an item may be made anew, `d` as a differential, or be a pre-script whose content alone is used)
    let before = nodes[..i].iter().rev().find(|node| is_used(node));
    let after = nodes[i + 1..].iter().find(|node| is_used(node));
    for (side, item, facing) in [
      ("lpadding", before, "rpadding"),
      ("rpadding", after, "lpadding"),
    ] {
      let (Some(space), Some(item)) = (absorbed.get_attribute(side), item) else {
        continue;
      };
      if let Some(mut operand) = operand_of(item, absorbed, document) {
        let own = operand.get_attribute(facing).unwrap_or_default();
        let width = get_xmhint_spacing(&space) + get_xmhint_spacing(&own);
        let _ = operand.set_attribute(facing, &format!("{width:.1}pt"));
      }
    }
  }
}

/// The operand that holds `item` in the n-ary application (`infix_apply_nary`) whose operator `absorbed` repeats.
fn operand_of(item: &Node, absorbed: &Node, document: &Document) -> Option<Node> {
  let mut operand = item.clone();
  while let Some(application) = operand.get_parent() {
    if is_nary_of(&application, absorbed, document) {
      return Some(operand);
    }
    operand = application;
  }
  None
}

fn is_nary_of(application: &Node, absorbed: &Node, document: &Document) -> bool {
  let Some(kept) = application.get_first_element_child() else {
    return false;
  };
  // (three operands or more)
  let is_nary = std::iter::successors(Some(kept.clone()), Node::get_next_element_sibling)
    .nth(3)
    .is_some();
  is_nary
    && ["role", "meaning"]
      .iter()
      .all(|key| kept.get_attribute(key) == absorbed.get_attribute(key))
    && same_operator(&kept, absorbed, document)
}

fn is_used(node: &Node) -> bool { node.get_parent().is_some() }
