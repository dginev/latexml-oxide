//! The space at the edge of a math list. Glue is an item of TeX's list like any other (tex.web §732), so a list may
//! begin or end with it; the XMath keeps it as the padding of the list's first or last item. Perl's walk spends a padding
//! between two items only and forgets one at an edge (MathML.pm:1220-1284, KNOWN_PERL_ERRORS #1684).

use super::presentation::{
  SPACING_EPSILON, child_path, descend_embellishers, fmt_em, get_node_attr, get_node_attr_f64,
  get_node_tag, is_ord_glyph, is_script_tag, list_walk, node_at, node_at_mut, role_to_atom_type,
  set_node_attr,
};
use crate::document::NodeData;

/// The space the walk wants before, or after, a node: `boxes::set_noted_spaces` writes it.
pub(super) const SPACE_BEFORE: &str = "_space_before";
pub(super) const SPACE_AFTER: &str = "_space_after";
/// On the first cell of an amsmath pair, when TeX sets a space before what the second begins with.
pub(super) const NEXT_CELL_SPACED: &str = "_next_cell_spaced";

/// The outermost node that begins (`SPACE_BEFORE`) or ends (`SPACE_AFTER`) with `item`: past the rows it opens or closes
/// and the scripts it is the base of, up to the nodes at depth `list`.
pub(super) fn outermost<'a>(
  root: &NodeData,
  item: &'a [usize],
  side: &str,
  list: usize,
) -> &'a [usize] {
  let mut outer = item;
  while outer.len() > list
    && let Some((&index, around)) = outer.split_last()
    && let NodeData::Element { tag, children, .. } = node_at(root, around)
    && (index == 0 && (is_script_tag(tag) || tag == "m:mrow" && side == SPACE_BEFORE)
      || index + 1 == children.len() && tag == "m:mrow" && side == SPACE_AFTER)
  {
    outer = around;
  }
  outer
}

/// The author's space before the first and after the last item of a list, read before the pairs rewrap an item.
pub(super) fn edge_padding(root: &NodeData, first: &[usize], last: &[usize]) -> [f64; 2] {
  [(first, "_lpadding"), (last, "_rpadding")]
    .map(|(item, padding)| get_node_attr_f64(node_at(root, item), padding))
}

/// Notes the `padding` of a list from its `first` to its `last` item, whose nodes stand at depth `list`. A negative one
/// is dropped, as Core has no such `<mspace>`.
pub(super) fn note_edges(
  root: &mut NodeData,
  [first, last]: [&[usize]; 2],
  list: usize,
  padding: [f64; 2],
) {
  for (item, side, width) in [
    (first, SPACE_BEFORE, padding[0]),
    (last, SPACE_AFTER, padding[1]),
  ] {
    if width > SPACING_EPSILON {
      let outer = outermost(root, item, side, list);
      set_node_attr(node_at_mut(root, outer), side, &fmt_em(width));
    }
  }
}

/// TeX spaces two noads of one list (tex.web §§760, 766), so an operator that is the `first` or the `last` has no space of
/// its own towards the list's end, where a browser draws it `beside` a space or a placeholder.
pub(super) fn close_ends(
  root: &mut NodeData,
  [first, last]: [&[usize]; 2],
  list: usize,
  beside: [bool; 2],
) {
  let alone = first == last;
  // A style change is an item of the list around it, and a formula that is one operator keeps its spaces: they stand for
  // eqnarray's column space beside its `=`. The last sign in a shifted box does too: for the `\mathrel{…}` around the
  // box, which the XMath has lost (`\lower3pt\hbox{$…$}`, 1106.1903); a box without a class keeps 2.8pt too many.
  let ends_a_list = match first[..list].split_last() {
    Some((_, around)) => !matches!(
      get_node_tag(node_at(root, around)),
      "m:mstyle" | "m:mpadded"
    ),
    None => !alone,
  };
  for (item, side, own) in [(first, SPACE_BEFORE, 0), (last, SPACE_AFTER, 1)] {
    if ends_a_list && (beside[own] || alone && beside[1 - own]) {
      close(node_at_mut(root, item), side);
    }
  }
}

/// Takes the dictionary's space from the operator at that edge of `node`.
fn close(node: &mut NodeData, side: &str) {
  let (space, dictionary) = match side {
    SPACE_BEFORE => ("lspace", "_lspace"),
    _ => ("rspace", "_rspace"),
  };
  if get_node_attr_f64(node, dictionary) > SPACING_EPSILON {
    set_node_attr(node, space, "0em");
  } else if let Some(inner) = at_edge(node, side) {
    close(inner, side);
  }
}

/// TeX sets the nucleus of an accent, a bar or a brace in a box of its own (tex.web §§734, 735, 738), so the space at its
/// edges stands under the mark: it is noted on the base of `script`, an operator the walk streams for its outer space. An
/// Ord has none; a Rel or a Bin (`\overset{x}{\;=\;}`, `\mathrel{\dot{\,=\,}}`; 1703.10942, 1312.7692, 1912.07718) keeps it.
pub(super) fn note_nucleus_edges(root: &mut NodeData, script: &[usize]) {
  if !is_accent(node_at(root, script)) {
    return;
  }
  let base = child_path(script, 0);
  let nucleus = node_at_mut(root, &base);
  let padding = ["_lpadding", "_rpadding"].map(|side| {
    let width = take_edge_padding(nucleus, side);
    if width < 0.0 {
      set_node_attr(nucleus, side, &fmt_em(width)); // (left to the pairs)
    }
    width
  });
  note_edges(root, [&base, &base], base.len(), padding);
  let role = get_node_attr(node_at(root, script), "_role").unwrap_or_default();
  if !matches!(role_to_atom_type(&role), "Rel" | "Bin") {
    let beside = padding.map(|width| width > SPACING_EPSILON);
    close_ends(root, [&base, &base], base.len(), beside);
  }
}

/// Has the operator a space in its nucleus (`\overset{x}{\;=\;}`)?
pub(super) fn has_noted_space(node: &NodeData) -> bool {
  [SPACE_BEFORE, SPACE_AFTER]
    .iter()
    .any(|note| get_node_attr(node, note).is_some())
}

/// A noad whose nucleus is a list of its own: under a mark, but for a lone operator, or an `\operatorname`'s.
pub(super) fn is_noad_of_a_list(node: &NodeData) -> bool {
  let NodeData::Element { tag, children, .. } = node else {
    return false;
  };
  let role = || get_node_attr(node, "_role").unwrap_or_default();
  is_accent(node) && get_node_tag(node_at(node, &descend_embellishers(node, Vec::new()))) != "m:mo"
    || tag == "m:mrow"
      && !children.is_empty()
      && role() != "OPERATOR"
      && role_to_atom_type(&role()) == "Op"
}

/// Walks such a nucleus as the list it is (tex.web §720: `clean_box` runs `mlist_to_hlist` on it), and the scripts beside
/// it. A negative space at its edge is left to the pairs of the noad itself.
pub(super) fn walk_nucleus(root: &mut NodeData, noad: &[usize]) {
  let NodeData::Element { children, .. } = node_at(root, noad) else {
    return;
  };
  let slots: Vec<Vec<usize>> = (0..children.len()).map(|i| child_path(noad, i)).collect();
  if get_node_tag(node_at(root, noad)) == "m:mrow" {
    return list_walk(root, slots);
  }
  for side in ["_lpadding", "_rpadding"] {
    let nucleus = node_at_mut(root, &slots[0]);
    let width = take_edge_padding(nucleus, side);
    if width > 0.0 {
      set_node_attr(nucleus, side, &fmt_em(width));
    } else if width < 0.0 {
      let own = get_node_attr_f64(node_at(root, noad), side);
      set_node_attr(node_at_mut(root, noad), side, &fmt_em(own + width));
    }
  }
  for slot in slots {
    list_walk(root, vec![slot]);
  }
}

/// amsmath begins the second cell of a pair with an empty Ord, `{{}##}` (amsmath.sty:1486, 2425), so a sign, an Op or a
/// `\left` there has a space before it (2107.01775, 2103.06092, 1612.04382). A browser sets none: it is noted on the cell
/// `before`, whose last operator keeps its own space for it.
pub(super) fn note_space_of_next_cell(before: &mut NodeData, first: &NodeData) {
  let mut node = first;
  while let NodeData::Element { tag, children, .. } = node
    && (tag == "m:mrow" || tag == "m:mstyle" || is_script_tag(tag) && !is_accent(node))
    && let Some(inner) = children.first()
  {
    node = inner;
  }
  let has = |key| get_node_attr(node, key).is_some();
  // (a prefix sign states no role: issue 535)
  let role = get_node_attr(node, "_role").unwrap_or_else(|| match get_node_tag(node) {
    "m:mo" => "OPERATOR".to_string(),
    _ => String::new(),
  });
  let spaced = match role_to_atom_type(&role) {
    // (a `∑` draws its own)
    "Op" | "Bin" => !is_ord_glyph(node) && get_node_attr_f64(node, "_lspace") <= SPACING_EPSILON,
    // (`\left`'s fence states no stretch, where `(` and `\bigl(` do; tex.web §1191: an Inner)
    "Open" => !has("stretchy") && !has("minsize"),
    _ => false,
  };
  if spaced {
    set_node_attr(before, NEXT_CELL_SPACED, "true");
  }
}

/// Does the space of `item`, the last of a list at `depth`, stand for the one `note_space_of_next_cell` noted?
pub(super) fn stands_for_next_cell(root: &NodeData, item: &[usize], depth: usize) -> bool {
  let cell = depth
    .checked_sub(1)
    .map(|cell| node_at(root, &item[..cell]));
  cell.is_some_and(|cell| get_node_attr(cell, NEXT_CELL_SPACED).is_some())
}

fn is_accent(node: &NodeData) -> bool {
  matches!(node, NodeData::Element { attributes: Some(attributes), .. }
    if attributes.contains_key("accent") || attributes.contains_key("accentunder"))
}

/// The node at that edge inside `node`: a row's first or last item, a script's base.
fn at_edge<'a>(node: &'a mut NodeData, side: &str) -> Option<&'a mut NodeData> {
  let NodeData::Element { tag, children, .. } = node else {
    return None;
  };
  if tag == "m:mrow" && side == SPACE_AFTER {
    children.last_mut()
  } else if tag == "m:mrow" || is_script_tag(tag) {
    children.first_mut()
  } else {
    None
  }
}

/// Takes the padding on one side of `node`: its own and that of the nodes at its edge there, but for a nucleus's.
pub(super) fn take_edge_padding(node: &mut NodeData, padding: &str) -> f64 {
  let own = get_node_attr_f64(node, padding);
  if own != 0.0
    && let NodeData::Element {
      attributes: Some(attributes), ..
    } = node
  {
    attributes.remove(padding);
  }
  if is_accent(node) || is_noad_of_a_list(node) {
    return own;
  }
  let side = match padding {
    "_lpadding" => SPACE_BEFORE,
    _ => SPACE_AFTER,
  };
  own + at_edge(node, side).map_or(0.0, |inner| take_edge_padding(inner, padding))
}
