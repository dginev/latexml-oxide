//! A `\put`'s content is one line of an `\hbox`: its words, formulas, images and rules stand one after the other.

use libxml::tree::{Node, NodeType};
use rustc_hash::FxHashMap as HashMap;

use super::{
  SVG, add_cssstyle, fmt_coord, is_font_run, is_measured_box, is_picture_box, keep_label_unbroken,
  parse_dim, says_only,
};
use crate::document::{NodeData, PostDocument, element_children_iter};

/// A piece of the line, which moves on what follows it; a drawing stands at the group's origin, as does a text placed by
/// its own `x` or `y`.
pub(super) fn is_line_piece(doc: &PostDocument, node: &Node) -> bool {
  let Some(tag) = doc.get_qname(node) else {
    return false;
  };
  match tag.as_str() {
    "ltx:text" => {
      !is_picture_box(doc, node) && !node.has_attribute("x") && !node.has_attribute("y")
    },
    "ltx:picture" | "ltx:g" | "ltx:path" | "ltx:line" | "ltx:polygon" | "ltx:rect"
    | "ltx:circle" | "ltx:ellipse" | "ltx:bezier" | "ltx:arc" | "ltx:wedge" | "ltx:dots"
    | "ltx:clip" => false,
    name => name.starts_with("ltx:"),
  }
}

/// A length TeX set, `0.4pt`: not `100%` nor a missing one.
fn points(node: &Node, name: &str) -> Option<f64> {
  let value = node.get_attribute(name)?;
  value.strip_suffix("pt")?.parse::<f64>().ok()
}

/// A box TeX set to no width, `\rlap`'s or `\hbox to 0pt`'s: what follows it stands where it does.
pub(super) fn has_no_width(node: &Node) -> bool { points(node, "width") == Some(0.0) }

impl SVG {
  /// Several pieces of which one is not a font run (`$\omega$(GeV)`, hep-ph0003289 Fig. 1): one `foreignObject` of the
  /// group's size holds them in order; Perl (`convertNode` per child) draws each at the group's origin.
  pub(super) fn convert_pieces(&self, doc: &PostDocument, pieces: &[Node]) -> Option<NodeData> {
    if pieces.iter().all(|piece| is_font_run(doc, piece)) {
      return None;
    }
    let mut one_line = false;
    for piece in pieces {
      if is_measured_box(piece) {
        add_cssstyle(piece, "white-space:normal");
      } else if doc.get_qname(piece).as_deref() != Some("ltx:Math") && !holds_words_only(doc, piece)
      {
        one_line |= keep_label_unbroken(doc, piece);
      }
    }
    self.convert_foreign(doc, pieces, one_line)
  }

  /// A `\rule` as the filled rectangle TeX prints, its foot at its raise less its depth (tex.web §624): a gnuplot figure
  /// is hundreds of them (2003.00900, hep-ph0003289). `None`: a frame, or a size that is no length. A rule alone in a
  /// text that says nothing (`{\rule{…}{…}}`) is that rule.
  pub(super) fn convert_rule(&self, doc: &PostDocument, node: &Node) -> Option<NodeData> {
    let rule = if doc.get_qname(node).as_deref() == Some("ltx:rule") {
      node.clone()
    } else {
      sole_child(node).filter(|child| doc.get_qname(child).as_deref() == Some("ltx:rule"))?
    };
    if !says_only(&rule, &[&[
      "id", "fragid", "width", "height", "depth", "yoffset", "color",
    ]])
      || (rule != *node && !says_only(node, &[&["id", "fragid"]]))
    {
      return None;
    }
    let width = points(&rule, "width")?;
    let (height, depth) = (points(&rule, "height"), points(&rule, "depth"));
    if height.is_none() && depth.is_none() {
      return None;
    }
    let depth = depth.unwrap_or(0.0);
    let tall = height.unwrap_or(0.0) + depth;
    let foot = points(&rule, "yoffset").unwrap_or(0.0) - depth;
    let user = |points: f64| fmt_coord(parse_dim(&self.user_length(&format!("{points}pt"))));
    let mut attributes = HashMap::from_iter([
      ("x".to_string(), "0".to_string()),
      ("y".to_string(), user(foot)),
      ("width".to_string(), user(width.max(0.0))),
      ("height".to_string(), user(tall.max(0.0))),
      ("stroke".to_string(), "none".to_string()),
    ]);
    let fill = rule
      .get_attribute("color")
      .unwrap_or_else(|| "black".to_string());
    attributes.insert("fill".to_string(), fill);
    Some(NodeData::Element {
      tag:        "svg:rect".to_string(),
      attributes: Some(attributes),
      children:   vec![],
    })
  }
}

/// The pieces of one line, unbroken between them too (`keep_label_unbroken`); a text that says nothing is its words.
pub(super) fn line_of(doc: &PostDocument, pieces: &[Node]) -> NodeData {
  let unbroken = ("cssstyle".to_string(), "white-space:nowrap".to_string());
  NodeData::Element {
    tag:        "ltx:text".to_string(),
    attributes: Some(HashMap::from_iter([unbroken])),
    children:   pieces
      .iter()
      .map(|piece| {
        if holds_words_only(doc, piece) && says_only(piece, &[]) {
          NodeData::Text(piece.get_content())
        } else {
          NodeData::XmlNode(piece.clone())
        }
      })
      .collect(),
  }
}

fn holds_words_only(doc: &PostDocument, piece: &Node) -> bool {
  doc.get_qname(piece).as_deref() == Some("ltx:text")
    && element_children_iter(piece).next().is_none()
}

/// The element that is all `node` holds.
fn sole_child(node: &Node) -> Option<Node> {
  let mut children = element_children_iter(node);
  let child = children.next()?;
  let alone = children.next().is_none()
    && std::iter::successors(node.get_first_child(), |c| c.get_next_sibling())
      .filter(|c| c.get_type() == Some(NodeType::TextNode))
      .all(|c| c.get_content().trim().is_empty());
  alone.then_some(child)
}
