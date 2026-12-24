//! A line of a float: what its digested list has between two boxes ([`LineWalk`]), a break or none, is stated on the
//! element of the first, since glue, penalties and kerns leave no element.

use super::*;
use crate::line_breaks::{AFTER_A_BOX, Junction, LineWalk, moves_back};

fn has_mode(list: &List, wanted: &str) -> bool {
  matches!(list.get_property("mode").as_deref(), Some(Stored::String(mode))
    if arena::with(*mode, |mode| mode == wanted))
}

/// Does the first box of the paragraph stand before its `list`?
fn follows_a_box(list: &List) -> bool {
  matches!(
    list.get_property(AFTER_A_BOX).as_deref(),
    Some(Stored::Bool(true))
  )
}

/// Is `list` a paragraph's or an `\hbox`'s with two boxes in it, or lists that may hold them, or one box moved back
/// (`\mbox{\hspace{-1cm}…}`)?
pub(super) fn sets_boxes(list: &List) -> bool {
  (list
    .boxes
    .iter()
    .filter(|item| {
      !matches!(
        item.data(),
        DigestedData::TBox(_) | DigestedData::Comment(_)
      )
    })
    .nth(usize::from(!follows_a_box(list)))
    .is_some()
    || list.boxes.first().is_some_and(moves_back))
    && (has_mode(list, "horizontal") || has_mode(list, "restricted_horizontal"))
}

/// The items of `list`, a group's (`{…}`) as its own: TeX's group makes no list.
fn flat_items(list: &List, items: &mut Vec<Digested>) {
  for item in &list.boxes {
    match item.data() {
      DigestedData::List(inner) => flat_items(&inner.borrow(), items),
      _ => items.push(item.clone()),
    }
  }
}

impl Document {
  /// Is the insertion point a float's own list, or in the boxes and paragraphs of one?
  pub(super) fn in_float_line(&self) -> bool {
    let mut node = Some(self.node.clone());
    while let Some(element) = node {
      if element.get_type() == Some(NodeType::ElementNode) {
        let (float, wrapper) = arena::with(get_node_qname(&element), |q| {
          (
            matches!(q, "ltx:figure" | "ltx:table" | "ltx:float"),
            matches!(
              q,
              "ltx:_CaptureBlock_" | "ltx:text" | "ltx:p" | "ltx:inline-block" | "ltx:block"
            ),
          )
        });
        if float || !wrapper {
          return float;
        }
      }
      node = element.get_parent();
    }
    false
  }

  /// Absorb a line of a float, stating between its boxes what TeX has there.
  pub(super) fn absorb_float_line(&mut self, list: &List) -> Result<()> {
    let mut items = Vec::new();
    flat_items(list, &mut items);
    let mut line = LineWalk::new(has_mode(list, "restricted_horizontal"), follows_a_box(list));
    for item in &items {
      let text = matches!(item.data(), DigestedData::TBox(_));
      if let Some(junction) = line.step(item)
        && !text
      {
        self.note_junction(junction)?;
      }
      // (a space opens no paragraph between the float's boxes: `~` before a minipage under babel)
      let space = text && item.get_property_bool("isSpace");
      let before = if text { None } else { self.line_end() };
      if !space
        || self.node.get_type() == Some(NodeType::TextNode)
        || can_contain(&self.node, "#PCDATA")
      {
        self.absorb_boxes(item, None)?;
      }
      // (an empty minipage: what follows it stands on the element before it; 2512.10669 Fig. 10)
      if !text && self.line_end() == before && line.left_nothing() {
        self.note_junction(Junction::default())?;
      } else if line.opens_back()
        && let Some(mut node) = self.line_end()
      {
        node.set_attribute(OPENS_BACK_ATTRIBUTE, "1")?;
      }
    }
    Ok(())
  }

  /// The last element at the insertion point, where no words follow it.
  fn line_end(&self) -> Option<Node> {
    let mut last = if self.node.get_type() == Some(NodeType::TextNode) {
      Some(self.node.clone())
    } else {
      self.node.get_last_child()
    };
    while let Some(node) = last {
      match node.get_type() {
        Some(NodeType::ElementNode) => return Some(node),
        Some(NodeType::TextNode) if !node.get_content().trim().is_empty() => return None,
        _ => last = node.get_prev_sibling(),
      }
    }
    None
  }

  /// State `junction` on the last element of the line.
  fn note_junction(&mut self, junction: Junction) -> Result<()> {
    let Some(mut node) = self.line_end() else {
      return Ok(());
    };
    let fill = match junction {
      Junction { fill: true, kept: true, .. } => Some(KEPT_FILL),
      Junction { fill: true, .. } => Some("1"),
      Junction { kept: true, .. } => Some(KEPT_SPACE),
      _ => None,
    };
    for (name, value) in [
      (JOINED_ATTRIBUTE, junction.joined.then(|| "1".to_string())),
      (
        OVERLAID_ATTRIBUTE,
        (junction.back > 0).then(|| junction.back.to_string()),
      ),
      (FILL_ATTRIBUTE, fill.map(str::to_string)),
    ] {
      match value {
        Some(value) => node.set_attribute(name, &value)?,
        None => node.remove_attribute(name).unwrap_or_default(),
      }
    }
    Ok(())
  }
}
