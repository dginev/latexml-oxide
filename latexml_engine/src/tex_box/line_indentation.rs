//! An algorithm's line states how far its step is indented: on a page of any width a long step goes on under its own
//! start, as algorithmic's `\leftmargin` and algorithm2e's `\leftskip` have it in TeX (algorithmicx.sty:198 goes back to
//! the list's margin, which on a narrow page would hide the nesting).
use latexml_core::common::font::FONT_TEXT_DEFAULT;

use super::{drawing_text::add_style, is_indentation_bar};
use crate::{prelude::*, tex_glue::em_space_width};

/// The style that carries it.
const LINE_INDENT: &str = "--ltx-line-indent";

/// State [`LINE_INDENT`] on a closed `ltx:listingline`, in em of the line, for the stylesheet's hanging indent. A line
/// opened again for a comment (algpseudocodex's `\LComment` after a hidden end) closes twice and keeps its first.
pub(super) fn state_line_indentation(document: &mut Document, line: &mut Node) -> Result<()> {
  if line
    .get_attribute("cssstyle")
    .is_some_and(|style| style.contains(LINE_INDENT))
  {
    return Ok(());
  }
  let em = size_around(document, line);
  let mut width = 0.0;
  if reaches_ink(document, line, font_size(document, line, em), &mut width) && width > 0.0 {
    let indent = (width / em * 1000.0).round() / 1000.0;
    add_style(document, line, &s!("{LINE_INDENT}:{indent}em"))?;
  }
  Ok(())
}

/// Adds to `width` (points) the spaces and bars before the first ink of `node`, whose text is `size` points; true at ink.
fn reaches_ink(document: &Document, node: &Node, size: f64, width: &mut f64) -> bool {
  for child in node.get_child_nodes() {
    let ink = match child.get_type() {
      Some(NodeType::TextNode) => child.get_content().chars().any(|c| {
        let space = em_space_width(c);
        *width += space.unwrap_or(0.0) * size;
        space.is_none() && !c.is_ascii_whitespace()
      }),
      Some(NodeType::ElementNode) => {
        let name = document::get_node_qname(&child);
        if name == pin!("ltx:text") && !child.has_attribute("width") {
          reaches_ink(document, &child, font_size(document, &child, size), width)
        } else {
          name != pin!("ltx:tags") && !is_indentation_bar(&child)
        }
      },
      _ => false,
    };
    if ink {
      return true;
    }
  }
  false
}

fn font_size(document: &Document, node: &Node, around: f64) -> f64 {
  document.get_node_font(node).get_size().unwrap_or(around)
}

/// The size the page sets `line` in: that of the nearest element that can state one, else the default text font's.
fn size_around(document: &Document, line: &Node) -> f64 {
  let around = std::iter::successors(line.get_parent(), Node::get_parent)
    .filter(|node| node.get_type() == Some(NodeType::ElementNode))
    .find(|node| {
      with(document::get_node_qname(node), |name| {
        document::can_have_attribute(name, "fontsize")
      })
    });
  let size = around.map_or(FONT_TEXT_DEFAULT.get_size(), |node| {
    document.get_node_font(&node).get_size()
  });
  size.unwrap_or(10.0)
}
