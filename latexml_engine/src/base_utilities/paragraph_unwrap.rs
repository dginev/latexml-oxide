//! Taking an `ltx:para` apart where what holds it admits no paragraph wrapper (a float's box, a caption's figure): the
//! one rule for what it carried, which Perl leaves on the para.

use super::*;
use crate::latex_constructs::{LINE_BEFORE, separate_paragraph_end};

/// Whether a paragraph wrapper is also a box a lone paragraph took in (`insert_block_as`: a minipage, a `\parbox`, a
/// frame): it carries more than its indentation and its alignment.
fn is_a_box(para: &Node) -> bool {
  para
    .get_attributes()
    .iter()
    .any(|(key, value)| match key.as_str() {
      "id" | "xml:id" | "align" => false,
      "class" => value
        .split_whitespace()
        .any(|class| !is_indentation(class) && !is_alignment(class)),
      key => !key.starts_with('_'),
    })
}

fn is_indentation(class: &str) -> bool { matches!(class, "ltx_indent" | "ltx_noindent") }

fn is_alignment(class: &str) -> bool { class == "ltx_centering" || class.starts_with("ltx_align_") }

/// Whether an alignment inside a paragraph is the one in force where its line ends (`\noindent\raggedright`): not a
/// box's, which says nothing of the line the box stands in.
fn aligns_its_line(node: &Node) -> bool {
  node.has_attribute(document::RAGGED_ATTRIBUTE)
    && (node.has_attribute("align")
      || node
        .get_attribute("class")
        .is_some_and(|class| class.split_whitespace().any(is_alignment)))
}

/// The element `para` becomes: an `ltx:block` where it is a box, with all it carries, else nothing of its own.
pub(super) fn unwrapped_tag(para: &Node) -> Option<SymStr> {
  is_a_box(para).then(|| pin_static("ltx:block"))
}

/// Take `para` apart: a box stays one, an `ltx:block`; else the elements it held take its alignment, the innermost
/// one winning, and the first its line end. (Not its indentation: a box or a float has none, latex.ltx:16272-16288
/// `\@parboxrestore`, and no stylesheet reads it there.)
pub(super) fn unwrap_para(document: &mut Document, para: Node) -> Result<()> {
  // (no skip is kept in a box or a float, `in_unspaced_container`)
  crate::tex_paragraph::drop_skip_before(document, &para)?;
  separate_paragraph_end(document, &para)?;
  if let Some(tag) = unwrapped_tag(&para) {
    document.rename_node_qsym(para, tag, true)?;
    return Ok(());
  }
  let align = para.get_attribute("align");
  let classes = para.get_attribute("class").unwrap_or_default();
  for (at, mut child) in para.get_child_elements().into_iter().enumerate() {
    if at == 0 && para.has_attribute(LINE_BEFORE) {
      child.set_attribute(LINE_BEFORE, "1")?;
    }
    if aligns_its_line(&child) {
      child.set_attribute(document::NESTED_LINE_ATTRIBUTE, "1")?;
      continue;
    }
    for class in classes
      .split_whitespace()
      .filter(|class| is_alignment(class))
    {
      document.add_class(&mut child, class)?;
    }
    if let Some(align) = &align {
      align_piece(document, &mut child, align)?;
    }
    for key in [document::RAGGED_ATTRIBUTE, document::NESTED_LINE_ATTRIBUTE] {
      if para.has_attribute(key) {
        child.set_attribute(key, "1")?;
      }
    }
  }
  document.unwrap_nodes(para)
}

/// Align a piece as the paragraph it stood in was. A text paragraph takes the `align`; anything else is placed as a
/// box is (`ltx_centering`), for an `align` on it would set its own text (a residual: no class places a box with text
/// at a side).
fn align_piece(document: &mut Document, piece: &mut Node, align: &str) -> Result<()> {
  let tag = document::get_node_qname(piece);
  if tag == pin_static("ltx:p") {
    if !piece.has_attribute("align") {
      document.set_attribute(piece, "align", align)?;
    }
  } else if align == "center" {
    document.add_class(piece, "ltx_centering")?;
  } else if !document::sym_can_have_attribute(tag, pin_static("align")) {
    document.add_class(piece, &s!("ltx_align_{align}"))?;
  }
  Ok(())
}
