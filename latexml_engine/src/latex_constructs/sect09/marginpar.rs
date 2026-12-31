//! `\marginpar`'s box: its measure, and whether it prints anything.

use latexml_core::common::color::Color;

use super::*;

/// latex.ltx:17600-17605 `\@savemarbox`: the note's box is set at `\hsize\marginparwidth` with `\@parboxrestore`; the
/// register is read at the call (2409.04353 sets it in a group). At 0, a class whose size file is not read, the line
/// around is kept: no image of the note may be 0pt wide.
pub(super) fn set_marginpar_measure() -> Result<()> {
  let width = lookup_dimension("\\marginparwidth").unwrap_or_default();
  if width.value_of() > 0 {
    assign_register("\\hsize", width.into(), None, Vec::new())?;
    assign_register("\\linewidth", width.into(), None, Vec::new())?;
  }
  assign_register("\\parindent", Dimension::new(0).into(), None, Vec::new())?;
  Let!("\\\\", "\\@normalcr");
  sect12::restore_accents_in_parbox();
  Ok(())
}

/// A formula whose `\marginpar` was dropped: its close removes the holder the note had opened.
const DROPPED_FROM: &str = "_dropped_marginpar";

/// Removes a `\marginpar`'s note whose box prints nothing and holds nothing to be linked to: tufte's after every
/// `\sidenote` and `\cite` (tufte-common.def:922-944; 1905.05241's 257), 1702.03178's `\marginpar{\tiny{}}`. At its
/// close: a hook of `\lx@marginpar` would hide its template from the readers of `replacement_template`.
pub(super) fn drop_unprinted_marginpar(document: &mut Document, note: &Node) -> Result<()> {
  let made_here = note
    .get_attribute("class")
    .is_some_and(|class| class.starts_with("ltx_marginpar"));
  let paper = document.get_node_font(note).get_background().copied();
  if !made_here
    || !note
      .get_child_nodes()
      .iter()
      .all(|n| prints_nothing(document, paper, n, false))
  {
    return Ok(());
  }
  if note.get_parent().as_ref().is_some_and(is_opened_holder)
    && let Some(mut math) = document.findnode("ancestor::ltx:XMath[1]", Some(note))
  {
    math.set_attribute(DROPPED_FROM, "true")?;
  }
  document.remove_node(note.clone());
  Ok(())
}

/// The `ltx:XMText` (and an `ltx:text` in it) a note called from a formula opened for itself goes with the note: `a`,
/// not `a` times an empty text (2002.06461's `$…\marginnote{}…$`).
pub(super) fn drop_emptied_holders(document: &mut Document, math: &mut Node) -> Result<()> {
  if math.has_attribute(DROPPED_FROM) {
    math.remove_attribute(DROPPED_FROM)?;
    for holder in document.findnodes("descendant::ltx:XMText", Some(math)) {
      if is_opened_holder(&holder) && prints_nothing_but_holders(&holder) {
        document.remove_node(holder);
      }
    }
  }
  Ok(())
}

fn prints_nothing_but_holders(node: &Node) -> bool {
  node
    .get_child_nodes()
    .iter()
    .all(|child| is_opened_holder(child) && prints_nothing_but_holders(child))
}

fn is_opened_holder(node: &Node) -> bool {
  node.get_type() == Some(NodeType::ElementNode)
    && node.has_attribute("_autoopened")
    && with(document::get_node_qname(node), |q| {
      matches!(q, "ltx:XMText" | "ltx:text")
    })
}

/// Whether `node` puts no ink on the note's `paper` and is no target: blank text, breaks, an empty rule, and the block
/// and `ltx:text` wrappers of such; in a `\phantom` (`hidden`) the text too. (Other readings of "no ink": core
/// `prints_nothing`, document.rs, and `text_is_ink_free`, titlepage_layout.rs.)
fn prints_nothing(document: &Document, paper: Option<Color>, node: &Node, hidden: bool) -> bool {
  match node.get_type() {
    Some(NodeType::TextNode) => hidden || node.get_content().trim().is_empty(),
    Some(NodeType::ElementNode) => {
      let class = node.get_attribute("class").unwrap_or_default();
      // (alone: `ltx_phantom ltx_underline` draws its line)
      let phantom = class == "ltx_phantom";
      // (a `\colorbox`'s colour is in the font until the document is finished)
      let paints = document.get_node_font(node).get_background().copied() != paper
        || ["framed", "framecolor", "backgroundcolor", "cssstyle"]
          .iter()
          .any(|attr| node.has_attribute(attr));
      let wrapper = with(document::get_node_qname(node), |q| match q {
        "ltx:text" => phantom || class.is_empty(),
        "ltx:rule" => ["width", "height"].iter().any(|side| {
          node
            .get_attribute(side)
            .is_some_and(|extent| extent == "0.0pt")
        }),
        "ltx:para"
        | "ltx:p"
        | "ltx:break"
        | "ltx:inline-logical-block"
        | "ltx:logical-block"
        | "ltx:inline-block"
        | "ltx:block" => true,
        _ => false,
      });
      wrapper
        && !paints
        && !node.has_attribute("labels")
        && node
          .get_child_nodes()
          .iter()
          .all(|child| prints_nothing(document, paper, child, hidden || phantom))
    },
    _ => true,
  }
}
