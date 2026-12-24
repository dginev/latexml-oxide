//! `\lastnodetype` (etex.ch `last_node_type_code`): what kind of node ends the current list.

use latexml_core::stomach::at_implicit_indent;

use crate::{
  prelude::*,
  tex_box::{is_box_node, is_rule},
};

/// -1 for an empty list, 0 for a character, else the type of its last node plus 1 (tex.web §135-§160); in a formula, 15
/// for what is neither glue, kern nor penalty.
pub(crate) fn last_node_type() -> i64 {
  match peek_own_box() {
    Some(item) => node_type(&item),
    None if at_implicit_indent() => 1,
    None => -1,
  }
}

fn node_type(item: &Digested) -> i64 {
  let has = |property| item.get_property_bool(property);
  if has("isWhatsit") {
    return if has("isMark") { 5 } else { 9 };
  }
  if has("isPenalty") {
    return 13;
  }
  if has("isKern") {
    return 12;
  }
  if is_box_node(item) && !mode_ends_with("math") {
    // (a `{…}` group is no node: what it holds is on the list)
    if let DigestedData::List(_) = item.data()
      && mode_ends_with("horizontal")
      && let Some(last) = item
        .unlist()
        .iter()
        .rfind(|item| !is_list_tail_transparent(item))
    {
      return node_type(last);
    }
    return if has("is_vbox") { 2 } else { 1 };
  }
  if has("isSkip") || has("isSpace") || has("isVerticalSpace") {
    return 11;
  }
  if mode_ends_with("math") {
    return 15;
  }
  match item.data() {
    DigestedData::TBox(_) => 0,
    DigestedData::Whatsit(whatsit) => {
      let whatsit = whatsit.borrow();
      // (a display ends with glue; the paragraph going on after it is a list of its own, tex.web §1200, §1205)
      if is_rule(&whatsit) {
        3
      } else if !whatsit.is_math() {
        9
      } else if item.get_property_string("mode") != "display_math" {
        10
      } else if mode_ends_with("vertical") {
        11
      } else {
        -1
      }
    },
    _ => 9,
  }
}
