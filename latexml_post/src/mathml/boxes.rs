//! A box with a size or a transform of its own inside a formula: `cleanup_xmtext`'s `cssstyle="font-size:N%"`, and the
//! turned or mirrored `ltx:inline-block` it leaves in an `ltx:XMText` (OXIDIZED_DESIGN_DIVERGENCES #1543).

use libxml::tree::Node;
use rustc_hash::FxHashMap as HashMap;

use super::get_xm_hint_spacing;
use crate::document::{NodeData, PostDocument};

/// Marks the `m:mtext` of a transformed box for the spacing walk.
pub(super) const TRANSFORMED: &str = "_transformed";
/// The class of a formula that is all a transformed box holds.
const LONE_FORMULA: &str = "ltx_lone_formula";
/// The space the walk wants before and after a transformed box, which has no `lspace` or `rspace`.
pub(super) const SPACE_BEFORE: &str = "_space_before";
pub(super) const SPACE_AFTER: &str = "_space_after";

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

/// Draws `result` at `factor` times the size around it. `shrunk`: that size is a script's, which CSS gives an element
/// only while it states none of its own, so a row around it takes it.
pub(super) fn draw_at_size(mut result: NodeData, factor: f64, shrunk: bool) -> NodeData {
  if (factor - 1.0).abs() < 1e-3 {
    return result;
  }
  // An `m:mstyle`'s `scriptlevel` is a size of its own.
  if !matches!(&result, NodeData::Element { tag, .. } if tag.starts_with("m:") && tag != "m:mstyle")
  {
    result = element("m:mrow", vec![result]);
  }
  if let NodeData::Element { attributes, .. } = &mut result {
    let attributes = attributes.get_or_insert_with(HashMap::default);
    let own = attributes
      .get("mathsize")
      .and_then(|size| size.strip_suffix("em"))
      .and_then(|size| size.parse::<f64>().ok())
      .unwrap_or(1.0);
    attributes.insert("mathsize".to_string(), format!("{:.3}em", own * factor));
  }
  if shrunk {
    result = element("m:mrow", vec![result]);
  }
  result
}

/// Does the `ltx:inline-block` turn, mirror or scale its content?
pub(super) fn is_transformed_box(doc: &PostDocument, node: &Node) -> bool {
  doc.is_qname(node, "ltx:inline-block")
    && [("angle", 0.0), ("xscale", 1.0), ("yscale", 1.0)]
      .iter()
      .any(|(name, none)| {
        node
          .get_attribute(name)
          .and_then(|value| value.parse::<f64>().ok())
          .is_some_and(|value| value != *none)
      })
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
  if let (Some(NodeData::Element { tag, children, .. }), None) = (inked.next(), inked.next())
    && tag == "ltx:Math"
  {
    for math in children {
      if let NodeData::Element { tag, attributes, .. } = math
        && tag == "m:math"
      {
        let class = attributes
          .get_or_insert_with(HashMap::default)
          .entry("class".to_string())
          .or_insert_with(|| "ltx_Math".to_string());
        if !class.ends_with(LONE_FORMULA) {
          *class = format!("{class} {LONE_FORMULA}");
        }
      }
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

/// Sets the spaces the walk noted beside transformed boxes, as `m:mspace`s in a row around them.
pub(super) fn set_noted_spaces(node: &mut NodeData) {
  let NodeData::Element { attributes, children, .. } = node else {
    return;
  };
  children.iter_mut().for_each(set_noted_spaces);
  let Some(attributes) = attributes else { return };
  let (before, after) = (
    attributes.remove(SPACE_BEFORE),
    attributes.remove(SPACE_AFTER),
  );
  if before.is_none() && after.is_none() {
    return;
  }
  let space = |width: String| NodeData::Element {
    tag:        "m:mspace".to_string(),
    attributes: Some(HashMap::from_iter([("width".to_string(), width)])),
    children:   vec![],
  };
  let boxed = std::mem::replace(node, NodeData::Text(String::new()));
  *node = element(
    "m:mrow",
    before
      .map(space)
      .into_iter()
      .chain([boxed])
      .chain(after.map(space))
      .collect(),
  );
}
