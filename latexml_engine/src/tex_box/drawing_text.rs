//! The size and leading of a drawing's label (`svg:foreignObject`): the place states the size of the text in it, so
//! its struts are TeX's, and each paragraph or table its leading, a factor of that size (2403.13327 Fig. 3).
//! OXIDIZED_DESIGN_DIVERGENCES #1588.

use latexml_core::{common::xml::element_nodes, document::LineLeading};

use crate::prelude::*;

/// TeX's leading in ems for its 10pt text, which a label has without a word.
const PLAIN_LEADING: f64 = 1.2;

/// What of a label is no line of its own text: a drawing in it, whose labels have their own places, a formula, and a
/// listing, whose lines the stylesheet sizes (ar5iv.css `.ltx_listingline`), their own size on top (2609.16389).
fn is_apart(node: &Node) -> bool {
  with(document::get_node_qname(node), |q| {
    matches!(
      q,
      "svg:foreignObject" | "ltx:picture" | "ltx:Math" | "ltx:listing"
    )
  })
}

fn has_words(node: &Node) -> bool { !node.get_content().trim().is_empty() }

/// The size of the text in `node`, `around` that of the text around it.
fn size_in(document: &Document, node: &Node, around: f64) -> f64 {
  if with(document::get_node_qname(node), |q| q == "ltx:text") {
    document.get_node_font(node).get_size().unwrap_or(around)
  } else {
    around
  }
}

/// The outermost paragraphs and tables of `node`, whose text is `size` points, that state their leading, each with the
/// size of the text around it. True when `node` has words beside them.
fn outer_lines(
  document: &Document,
  node: &Node,
  size: f64,
  lines: &mut Vec<(Node, LineLeading, f64)>,
) -> bool {
  let mut words_beside = false;
  for child in node.get_child_nodes() {
    let element = child.get_type() == Some(NodeType::ElementNode);
    if !has_words(&child) || !(element || child.get_type() == Some(NodeType::TextNode)) {
      continue;
    }
    if !element || is_apart(&child) {
      words_beside = true;
    } else if let Some(leading) = document.get_line_leading(&child) {
      lines.push((child, leading, size));
    } else {
      words_beside |= outer_lines(document, &child, size_in(document, &child, size), lines);
    }
  }
  words_beside
}

/// Reads the size of each word and formula of `node` into `size`; false once two differ.
fn words_have_one_size(document: &Document, node: &Node, size: &mut Option<f64>) -> bool {
  node.get_child_nodes().iter().all(|child| {
    let sized = match child.get_type() {
      Some(NodeType::TextNode) if !child.get_content().trim().is_empty() => node,
      Some(NodeType::ElementNode) if !is_apart(child) => {
        return words_have_one_size(document, child, size);
      },
      Some(NodeType::ElementNode) if with(document::get_node_qname(child), |q| q == "ltx:Math") => {
        child
      },
      _ => return true,
    };
    let own = document.get_node_font(sized).get_size().unwrap_or(10.0);
    *size.get_or_insert(own) == own
  })
}

/// The text size a label is set at, in points: where its paragraphs and tables end, those of the widest leading, else
/// of its words where they have one size, else of the text around the drawing.
pub(super) fn label_size(document: &Document, node: &Node) -> f64 {
  let mut lines = Vec::new();
  outer_lines(document, node, 0.0, &mut lines);
  let widest = lines.iter().map(|(_, line, _)| line).max_by(|a, b| {
    a.leading
      .total_cmp(&b.leading)
      .then(a.size.total_cmp(&b.size))
  });
  if let Some(line) = widest {
    return line.size;
  }
  let mut size = None;
  if words_have_one_size(document, node, &mut size)
    && let Some(size) = size
  {
    return size;
  }
  document.get_node_font(node).get_size().unwrap_or(10.0)
}

/// The style that states `leading`, a factor (a length would reach the boxes in the lines). The custom property is
/// ar5iv.css's, which sets the `line-height` of every element of a label.
fn leading_style(leading: f64) -> String {
  let n = factor(leading);
  s!("line-height:{n};--ltx-fo-line-height:{n}")
}

/// The leading of `line` in ems of the label's text, `size` points: its own text may be larger (`\normalsize` in a small
/// node), and the strut and the words both fit.
fn leading_at(line: LineLeading, size: f64) -> f64 { line.leading / line.size.max(size) }

fn differ(a: f64, b: f64) -> bool { (a - b).abs() >= 0.01 }

/// States the leading of the paragraphs and tables of a label set at `size` points where it is not 12pt on 10pt.
pub(super) fn state_leading(document: &mut Document, node: &mut Node, size: f64) -> Result<()> {
  let plain = (size == 10.0).then_some(PLAIN_LEADING);
  let stated = state_shared_leading(document, node, size, plain, false)?;
  // A label that is one table is no line of text: its row sits in the place itself, not in a line box of another height
  // (`[t]` and `[b]`, 2212.04612 Fig. 2).
  if let [table] = element_nodes(node).as_mut_slice()
    && with(document::get_node_qname(table), |q| q == "ltx:tabular")
    && (stated || table.has_attribute("cssstyle"))
    && node.get_content() == table.get_content()
  {
    add_style(document, table, "display:table")?;
  }
  // TeX has no half-leading above a paragraph's first line nor below its last (tex.web §679): what a wide leading
  // (setspace, 2303.12693) puts there is taken back.
  let mut lines = Vec::new();
  outer_lines(document, node, size, &mut lines);
  let last = lines.len();
  for (n, (mut lines, LineLeading { leading, .. }, _)) in lines.into_iter().enumerate() {
    let excess = (leading / size - PLAIN_LEADING) / 2.0;
    if excess >= 0.05 && with(document::get_node_qname(&lines), |q| q == "ltx:p") {
      for (side, there) in [("top", n == 0), ("bottom", n + 1 == last)] {
        if there {
          add_style(
            document,
            &mut lines,
            &s!("margin-{side}:-{}em", factor(excess)),
          )?;
        }
      }
    }
  }
  Ok(())
}

/// May `node` hold words and no paragraph? A child of it that may not is a box in its line.
fn is_inline(node: &Node) -> bool {
  document::can_contain(node, "#PCDATA") && !document::can_contain(node, "ltx:p")
}

/// States a leading on the outermost element whose lines all share it (the label, a list, a paragraph), `outer` ems being
/// stated around it; what stands beside them on those lines has it too (2507.21077), words `in_lines` that of their
/// paragraph or table. True when `node`, whose text is `size` points, states one.
fn state_shared_leading(
  document: &mut Document,
  node: &mut Node,
  size: f64,
  outer: Option<f64>,
  in_lines: bool,
) -> Result<bool> {
  let size_inside = size_in(document, node, size);
  let own = document.get_line_leading(node);
  let mut factors = Vec::new();
  if let Some(own) = own {
    factors.push(leading_at(own, size));
  } else {
    let mut lines = Vec::new();
    let words_beside = outer_lines(document, node, size_inside, &mut lines);
    if !(in_lines && words_beside) {
      factors.extend(
        lines
          .iter()
          .map(|(_, line, around)| leading_at(*line, *around)),
      );
    }
  }
  let shared = factors
    .first()
    .copied()
    .filter(|first| factors.iter().all(|factor| !differ(*first, *factor)))
    .filter(|shared| outer.is_none_or(|outer| differ(outer, *shared)));
  if let Some(shared) = shared {
    add_style(document, node, &leading_style(shared))?;
  }
  let (in_lines, inline) = (in_lines || own.is_some(), is_inline(node));
  for mut child in element_nodes(node) {
    if !is_apart(&child) && has_words(&child) {
      let in_lines = in_lines && !(inline && !is_inline(&child));
      state_shared_leading(
        document,
        &mut child,
        size_inside,
        shared.or(outer),
        in_lines,
      )?;
    }
  }
  Ok(shared.is_some())
}

fn factor(value: f64) -> f64 { (value * 1000.0).round() / 1000.0 }

/// Adds `style` to the element's: the label's is SVG's `style` attribute, written for it before.
pub(super) fn add_style(document: &mut Document, node: &mut Node, style: &str) -> Result<()> {
  if let Some(own) = node.get_attribute("style") {
    return document.set_attribute(node, "style", &s!("{own}{style};"));
  }
  let style = match node.get_attribute("cssstyle") {
    Some(own) if !own.is_empty() => s!("{};{style}", own.trim_end_matches(';')),
    _ => style.to_string(),
  };
  document.set_attribute(node, "cssstyle", &style)
}
