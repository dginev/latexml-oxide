//! A box with a size or a transform of its own inside a formula: `cleanup_xmtext`'s `cssstyle="font-size:N%"`, and the
//! turned or mirrored `ltx:inline-block` it leaves in an `ltx:XMText` (OXIDIZED_DESIGN_DIVERGENCES #1543).

use libxml::tree::Node;
use rustc_hash::FxHashMap as HashMap;

use super::{
  edges::{SPACE_AFTER, SPACE_BEFORE},
  get_xm_hint_spacing,
  presentation::is_row,
};
use crate::document::NodeData;

/// The class of a formula that is all a transformed box holds.
const LONE_FORMULA: &str = "ltx_lone_formula";

/// A `cssstyle`'s `font-size:N%`, as N, and the declarations beside it.
pub(super) fn split_box_size(style: &str) -> (Option<f64>, String) {
  let mut size = None;
  let rest: Vec<&str> = style
    .split(';')
    .filter(|declaration| {
      let percent = declaration
        .trim()
        .strip_prefix("font-size:")
        .and_then(|value| value.trim().strip_suffix('%'))
        .and_then(|value| value.parse::<f64>().ok());
      size = percent.or(size);
      percent.is_none()
    })
    .collect();
  (size, rest.join(";"))
}

/// The box size `node` states, in per cent of its formula's text size.
pub(super) fn box_size(node: &Node) -> Option<f64> {
  split_box_size(&node.get_attribute("cssstyle")?).0
}

fn element(tag: &str, children: Vec<NodeData>) -> NodeData {
  NodeData::Element {
    tag: tag.to_string(),
    attributes: None,
    children,
  }
}

/// A graphic, or a box of a given width: the page draws it at its length in pt, where text, and a picture, grow with the
/// page's font.
fn holds_length(node: &NodeData) -> bool {
  let NodeData::Element { tag, attributes, children } = node else {
    return false;
  };
  let has = |name: &str| {
    attributes
      .as_ref()
      .is_some_and(|attributes| attributes.contains_key(name))
  };
  tag.starts_with("ltx:")
    && tag != "ltx:picture"
    && (tag == "ltx:graphics"
      || has("width") && !has("xscale") && !has("angle")
      || children.iter().any(holds_length))
}

/// Only space, or nothing: no text, and no element but the boxes and paragraphs around it.
fn is_blank(node: &NodeData) -> bool {
  match node {
    NodeData::Text(text) => text.trim().is_empty(),
    NodeData::Element { tag, children, .. } => {
      matches!(tag.as_str(), "ltx:p" | "ltx:text" | "ltx:inline-block")
        && children.iter().all(is_blank)
    },
    _ => false,
  }
}

/// Text, or an element whose text comes later (`ltx:ref`): what is drawn in a font.
pub(super) fn holds_text(node: &NodeData) -> bool {
  match node {
    NodeData::Text(text) => !text.trim().is_empty(),
    NodeData::Element { tag, children, .. } => {
      children.iter().any(holds_text)
        || children.is_empty()
          && !is_blank(node)
          && !matches!(tag.as_str(), "ltx:graphics" | "ltx:rule")
    },
    _ => false,
  }
}

/// Prepares the transformed boxes of an `m:mtext` for LaTeXML.css, which centres a box's content on its place: one
/// mirrored, or turned half round, has its content's own size, any other its measured one, in the em of the formula (in
/// pt around a content in pt). The operators at its formula's edges bring no space, as in TeX. `scale` is its script's.
pub(super) fn place_transformed_boxes(node: &mut NodeData, scale: f64) {
  let NodeData::Element { tag, attributes, children } = node else {
    return;
  };
  if tag == "ltx:inline-block"
    && let Some(attributes) = attributes
  {
    let number = |name: &str, default: f64| {
      attributes
        .get(name)
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(default)
    };
    let (angle, x, y) = (
      number("angle", 0.0),
      number("xscale", 1.0),
      number("yscale", 1.0),
    );
    // (one scaled by 1 too: the page draws it as a transformed box, 2101.04534)
    if ["angle", "xscale", "yscale"]
      .iter()
      .any(|name| attributes.contains_key(*name))
    {
      let in_pt = children.iter().any(holds_length);
      let em = |name: &str| {
        attributes
          .get(name)
          .map_or(0.0, |length| get_xm_hint_spacing(length))
      };
      // A space alone has no content to take a size from, or to be drawn at the script's.
      let blank = children.iter().all(is_blank);
      let width = em("width").abs() / if blank { scale } else { 1.0 };
      let (mut height, mut depth) = (em("height"), em("depth"));
      if y < 0.0 && height <= 0.0 && depth <= 0.0 {
        // A box mirrored about its baseline, its lengths negated (graphics.sty `\Gscale@box` exchanges them).
        (height, depth) = (-depth, -height);
      }
      // In its content's place: mirrored, or turned half round about its centre.
      let own_size = !blank
        && (y == 1.0
          && x.abs() == 1.0
          && angle % 180.0 == 0.0
          && (angle % 360.0 == 0.0 || (height, depth) == (em("innerheight"), em("innerdepth")))
          || width == 0.0
          || height + depth <= 0.0);
      for name in [
        "xtranslate",
        "ytranslate",
        "innerwidth",
        "innerheight",
        "innerdepth",
      ] {
        attributes.remove(name);
      }
      for (name, length) in [("width", width), ("height", height), ("depth", depth)] {
        if own_size {
          attributes.remove(name);
        } else if !in_pt {
          attributes.insert(name.to_string(), format!("{length:.3}em"));
        }
      }
      children.iter_mut().for_each(close_formula_edges);
      children.iter_mut().for_each(mark_lone_formula);
    }
  }
  children
    .iter_mut()
    .for_each(|child| place_transformed_boxes(child, scale));
}

fn close_formula_edges(node: &mut NodeData) {
  if let NodeData::Element { tag, children, .. } = node {
    if tag == "m:math" {
      if let Some(first) = children.first_mut() {
        close_edge(first, "lspace");
      }
      if let Some(last) = children.last_mut() {
        close_edge(last, "rspace");
      }
    } else {
      children.iter_mut().for_each(close_formula_edges);
    }
  }
}

/// Marks the formula that is all a paragraph holds, for LaTeXML.css.
fn mark_lone_formula(paragraph: &mut NodeData) {
  let NodeData::Element { tag, children, .. } = paragraph else {
    return;
  };
  if tag != "ltx:p" {
    return;
  }
  let mut inked = children.iter_mut().filter(|child| match child {
    NodeData::Text(text) => !text.trim().is_empty(),
    _ => true,
  });
  // On the `ltx:Math` (not its `m:math`): the stylesheet writes a formula's class from there, after `ltx_Math`.
  if let (Some(NodeData::Element { tag, attributes, .. }), None) = (inked.next(), inked.next())
    && tag == "ltx:Math"
  {
    let class = attributes
      .get_or_insert_with(HashMap::default)
      .entry("class".to_string())
      .or_default();
    if !class.split_whitespace().any(|token| token == LONE_FORMULA) {
      *class = format!("{class} {LONE_FORMULA}").trim_start().to_string();
    }
  }
}

/// No `side` space for the operator at that edge of `node`: itself, a row's first or last, a script's base.
fn close_edge(node: &mut NodeData, side: &str) {
  let NodeData::Element { tag, attributes, children } = node else {
    return;
  };
  let edge = match tag.as_str() {
    "m:mo" => {
      attributes
        .get_or_insert_with(HashMap::default)
        .insert(side.to_string(), "0em".to_string());
      None
    },
    "m:mrow" | "m:mpadded" | "m:mstyle" if side == "rspace" => children.last_mut(),
    "m:mrow" | "m:mpadded" | "m:mstyle" | "m:msub" | "m:msup" | "m:msubsup" | "m:munder"
    | "m:mover" | "m:munderover" => children.first_mut(),
    _ => None,
  };
  if let Some(edge) = edge {
    close_edge(edge, side);
  }
}

/// Sets the spaces the walk noted, each as an `m:mspace` beside its node, never in its row: a sign after an `m:mspace` is
/// infix in the browsers, though Core §3.2.4.2 passes over what is space-like. In a slot the two stand in a row.
pub(super) fn set_noted_spaces(formula: &mut NodeData) {
  let whole = std::mem::replace(formula, NodeData::Text(String::new()));
  let mut slot = element("m:math", vec![whole]);
  set_spaces_in(&mut slot);
  if let NodeData::Element { mut children, .. } = slot
    && let Some(whole) = children.pop()
  {
    debug_assert!(children.is_empty(), "a slot holds one element");
    *formula = whole;
  }
}

fn set_spaces_in(node: &mut NodeData) {
  let NodeData::Element { tag, children, .. } = node else {
    return;
  };
  children.iter_mut().for_each(set_spaces_in);
  let in_row = is_row(tag);
  if in_row && tag != "m:mrow" && children.len() > 1 {
    // The items of a cell or a radicand become one row, for the space to stand beside.
    let edges = [
      children
        .first_mut()
        .and_then(|first| take_note(first, SPACE_BEFORE)),
      children
        .last_mut()
        .and_then(|last| take_note(last, SPACE_AFTER)),
    ];
    if edges.iter().any(Option::is_some) {
      let notes = [SPACE_BEFORE, SPACE_AFTER].into_iter().zip(edges);
      let row = NodeData::Element {
        tag:        "m:mrow".to_string(),
        attributes: Some(
          notes
            .filter_map(|(note, width)| Some((note.to_string(), width?)))
            .collect(),
        ),
        children:   std::mem::take(children),
      };
      children.push(row);
    }
  }
  for index in (0..children.len()).rev() {
    let [before, after] =
      [SPACE_BEFORE, SPACE_AFTER].map(|note| take_note(&mut children[index], note).map(space));
    if before.is_none() && after.is_none() {
      continue;
    }
    let item = std::mem::replace(&mut children[index], NodeData::Text(String::new()));
    let beside = [before, Some(item), after].into_iter().flatten();
    if in_row {
      children.splice(index..=index, beside);
    } else {
      children[index] = element("m:mrow", beside.collect());
    }
  }
}

fn take_note(node: &mut NodeData, note: &str) -> Option<String> {
  match node {
    NodeData::Element { attributes, .. } => attributes.as_mut()?.remove(note),
    _ => None,
  }
}

fn space(width: String) -> NodeData {
  NodeData::Element {
    tag:        "m:mspace".to_string(),
    attributes: Some(HashMap::from_iter([("width".to_string(), width)])),
    children:   vec![],
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The lone formula's mark goes on the `ltx:Math` (the stylesheet writes the page's class from it, after
  /// `ltx_Math`), after a class it has, once; a paragraph of more than the formula gets none.
  #[test]
  fn lone_formula_mark_is_on_the_ltx_math() {
    let math = |class: Option<&str>| NodeData::Element {
      tag:        "ltx:Math".to_string(),
      attributes: class.map(|class| HashMap::from_iter([("class".to_string(), class.to_string())])),
      children:   vec![NodeData::Element {
        tag:        "m:math".to_string(),
        attributes: None,
        children:   Vec::new(),
      }],
    };
    let marked = |children: Vec<NodeData>| {
      let mut paragraph = NodeData::Element {
        tag: "ltx:p".to_string(),
        attributes: None,
        children,
      };
      mark_lone_formula(&mut paragraph);
      let NodeData::Element { children, .. } = paragraph else {
        unreachable!()
      };
      children
        .iter()
        .filter_map(|child| match child {
          NodeData::Element { tag, attributes, children } if tag == "ltx:Math" => {
            let class = |attributes: &Option<HashMap<String, String>>| {
              attributes
                .as_ref()
                .and_then(|attributes| attributes.get("class").cloned())
            };
            let NodeData::Element { attributes: inner, .. } = &children[0] else {
              unreachable!()
            };
            Some((class(attributes), class(inner)))
          },
          _ => None,
        })
        .collect::<Vec<_>>()
    };
    let lone = |class: &str| vec![(Some(class.to_string()), None)];
    assert_eq!(marked(vec![math(None)]), lone("ltx_lone_formula"));
    assert_eq!(
      marked(vec![
        NodeData::Text(" ".to_string()),
        math(Some("ltx_centering"))
      ]),
      lone("ltx_centering ltx_lone_formula")
    );
    assert_eq!(
      marked(vec![math(Some("ltx_lone_formula"))]),
      lone("ltx_lone_formula")
    );
    assert_eq!(marked(vec![math(None), NodeData::Text("x".to_string())]), [
      (None, None)
    ]);
  }
}
