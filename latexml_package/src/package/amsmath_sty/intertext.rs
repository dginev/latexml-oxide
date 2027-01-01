//! Text between the rows of a display: amsmath's `\intertext`, mathtools' `\shortintertext` and a `\noalign`.
//! amsmath.sty:1187-1198 sets `\noalign{\vbox{\noindent\ignorespaces#1\par}}`, a box of paragraphs that starts inside
//! one; tex.web §785 and §1133 make a row of a `\noalign`'s vertical material. An `ltx:equationgroup` takes `ltx:p`
//! alone between its equations, so paragraphs stand there as they are, and anything else in a box in one `ltx:p`.
//! Perl builds one `ltx:p`, which its first paragraph end closes, and keeps the first child of the row
//! (amsmath.sty.ltxml:102-103, :412-416, :472-476; KNOWN_PERL_ERRORS 1763). Witnesses 1510.04871, 1402.0606.
use libxml::tree::NodeType;

use crate::prelude::*;

const CLASS: &str = "ltx_intertext";

/// On an `ltx:equation` made of a `\noalign`'s material: no row, so no number (`\eqnarray@row@before` did not run).
const BETWEEN_ROWS_ATTRIBUTE: &str = "_between_rows";

/// Marks a row's attributes when it is a `\noalign`'s.
pub(super) fn mark_between_rows(attributes: &mut HashMap<String, String>) {
  if !attributes.contains_key("xml:id") && !attributes.contains_key("id") {
    attributes.insert(String::from(BETWEEN_ROWS_ATTRIBUTE), String::from("true"));
  }
}

fn is_blank(node: &Node) -> bool {
  node.get_type() == Some(NodeType::TextNode) && node.get_content().trim().is_empty()
}

fn is_a(node: &Node, name: &str) -> bool {
  node.get_type() == Some(NodeType::ElementNode) && document::get_node_qname(node) == pin(name)
}

/// Whether nothing is in `node`, words or elements.
pub(super) fn is_empty(node: &Node) -> bool { node.get_child_nodes().iter().all(is_blank) }

/// The content of `container` as the paragraphs of a display's row: its `ltx:p`s, or one around a box of all of it.
fn as_paragraphs(document: &mut Document, container: &Node) -> Result<Vec<Node>> {
  let (para, p) = ("ltx:para", "ltx:p");
  for wrapper in container.get_child_elements() {
    if is_a(&wrapper, para) {
      document.unwrap_nodes(wrapper)?;
    }
  }
  // words and inline elements outside a paragraph are one
  let mut inline: Vec<Node> = Vec::new();
  let mut runs: Vec<Vec<Node>> = Vec::new();
  for node in container.get_child_nodes() {
    if node.get_type() == Some(NodeType::TextNode) || document::can_contain_qname(p, &qname(&node))
    {
      inline.push(node);
    } else {
      runs.push(std::mem::take(&mut inline));
    }
  }
  runs.push(inline);
  for run in runs {
    if !run.iter().all(is_blank) {
      document.wrap_nodes(p, run)?;
    }
  }
  let blocks = container.get_child_elements();
  if blocks.iter().all(|block| is_a(block, p)) {
    return Ok(blocks);
  }
  let holds = |tag: &&str| {
    blocks
      .iter()
      .all(|block| document::can_contain_qname(tag, &qname(block)))
  };
  let name = ["ltx:inline-block", "ltx:inline-logical-block"]
    .into_iter()
    .find(holds)
    .unwrap_or("ltx:inline-sectional-block");
  let Some(block) = document.wrap_nodes(name, blocks)? else {
    return Ok(Vec::new());
  };
  Ok(document.wrap_nodes(p, vec![block])?.into_iter().collect())
}

fn qname(node: &Node) -> String { to_string(document::get_node_qname(node)) }

/// `\intertext`'s text: `ltx:p`s of class `ltx_intertext`; in a formula's array (`{split}`) one text, or one box.
pub(super) fn construct_intertext(document: &mut Document, text: &Digested) -> Result<()> {
  let in_formula = document.get_element().is_some_and(|node| {
    let name = qname(&node);
    name.starts_with("ltx:XM") && name != "ltx:XMText"
  });
  if in_formula {
    document.open_element("ltx:XMText", None, None)?;
  }
  let capture = document.open_element("ltx:_CaptureBlock_", None, None)?;
  let first = document.open_element("ltx:p", None, None)?;
  document.absorb(text, None)?;
  document.close_to_node(&capture, true)?;
  // `\noindent` began no paragraph that the text went on with (a leading skip or list)
  if is_empty(&first) && capture.get_child_elements().len() > 1 {
    document.remove_node(first);
  }
  document.close_node(&capture)?;
  let mut paragraphs = as_paragraphs(document, &capture)?;
  if in_formula {
    if paragraphs.len() > 1 {
      let block = document.wrap_nodes("ltx:inline-block", paragraphs)?;
      paragraphs = block.into_iter().collect();
    } else if let Some(paragraph) = paragraphs.pop() {
      paragraphs.push(document.rename_node(paragraph, "ltx:text", true)?);
    }
  }
  for paragraph in &mut paragraphs {
    document.add_class(paragraph, CLASS)?;
  }
  document.unwrap_nodes(capture)?;
  if in_formula {
    document.close_element("ltx:XMText")?;
  }
  Ok(())
}

/// Whether the row `equation` is text between rows, which then stands before it as paragraphs, the row gone: an
/// `\intertext`, and a `\noalign` whose material the display does not show otherwise (`all`: any).
pub(crate) fn hoist_text_row(
  document: &mut Document,
  equation: &mut Node,
  all: bool,
) -> Result<bool> {
  let between_rows = equation.get_attribute(BETWEEN_ROWS_ATTRIBUTE).is_some();
  if between_rows {
    equation.remove_attribute(BETWEEN_ROWS_ATTRIBUTE)?;
  }
  let cells = document.findnodes("ltx:_Capture_", Some(equation));
  let [cell] = cells.as_slice() else {
    return Ok(false);
  };
  let blocks = cell.get_child_elements();
  let intertext = !blocks.is_empty()
    && blocks.iter().all(|block| {
      is_a(block, "ltx:p")
        && block
          .get_attribute("class")
          .is_some_and(|class| class.split_whitespace().any(|name| name == CLASS))
    });
  let text = between_rows && !is_empty(cell) && (all || blocks.is_empty());
  if !intertext && !text {
    return Ok(false);
  }
  // (a note set between paragraphs floated out of the cell, and the words after it: they are of the row)
  document.unwrap_nodes(cell.clone())?;
  let paragraphs = as_paragraphs(document, equation)?;
  for mut paragraph in paragraphs {
    paragraph.unlink_node();
    equation.add_prev_sibling(&mut paragraph)?;
  }
  equation.unlink_node();
  Ok(true)
}
