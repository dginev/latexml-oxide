//! The size and leading of a drawing label's lines (tex.web §679: a paragraph's lines stand the `\baselineskip` in force
//! at its end apart), noted on the elements the label's paragraphs and alignments make: its `svg:foreignObject` reads
//! them when it closes (latexml_engine `tex_box::drawing_text`).

use libxml::tree::{Node, NodeType};

use super::{Document, get_node_qname};
use crate::{
  common::{arena, error::*, numeric_ops::NumericOps, store::Stored},
  digested::DigestedData,
  list::List,
  pin, stored_dimension,
};

/// A finished paragraph's property: the text size at its end, beside its `baseline`.
pub const LINE_SIZE: &str = "line_size";

/// The construction-time attribute an `ltx:p` or `ltx:tabular` of a label carries ([`LineLeading`]).
const LINE_LEADING_ATTRIBUTE: &str = "_line_leading";

/// The text size and the leading of a run of lines, in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineLeading {
  pub size:    f64,
  pub leading: f64,
}

impl LineLeading {
  fn new(size: f64, leading_sp: i64) -> Option<Self> {
    // (lines closer than their size give way to `\lineskip`, tex.web §679: `\fontsize{8}{0}`, 1912.07712)
    (size > 0.0).then(|| LineLeading {
      size,
      leading: (leading_sp as f64 / 65536.0).max(size),
    })
  }
}

impl Document {
  /// The leading `list` states when it is a paragraph of a drawing's label.
  pub(super) fn label_line_leading(&self, list: &List) -> Option<LineLeading> {
    let baseline = stored_dimension(list.properties.get("baseline"))?;
    let Some(Stored::Float(size)) = list.properties.get(LINE_SIZE) else {
      return None;
    };
    self
      .in_drawing_label()
      .then(|| LineLeading::new(size.0, baseline.value_of()))?
  }

  /// Is the insertion point in a drawing? (A box's body is absorbed before the `svg:foreignObject` around it opens.)
  fn in_drawing_label(&self) -> bool {
    let mut node = Some(self.node.clone());
    while let Some(element) = node.filter(|n| n.get_type() != Some(NodeType::DocumentNode)) {
      if element.get_type() == Some(NodeType::ElementNode)
        && arena::with(get_node_qname(&element), |q| q.starts_with("svg:"))
      {
        return true;
      }
      node = element.get_parent();
    }
    false
  }

  /// Notes the leading of the paragraph being absorbed on the `ltx:p` it opens.
  pub(super) fn note_line_leading(&self, node: &mut Node) -> Result<()> {
    if let Some(LineLeading { size, leading }) = self.line_leading
      && get_node_qname(node) == pin!("ltx:p")
    {
      node.set_attribute(LINE_LEADING_ATTRIBUTE, &s!("{size} {leading}"))?;
    }
    Ok(())
  }

  /// The size and leading of the lines of `node`: of an `ltx:p` its paragraph's, of an `ltx:tabular` its row's strut or
  /// `\baselineskip` (`RowGlue`).
  pub fn get_line_leading(&self, node: &Node) -> Option<LineLeading> {
    if let Some(noted) = node.get_attribute(LINE_LEADING_ATTRIBUTE) {
      let (size, leading) = noted.split_once(' ')?;
      return Some(LineLeading {
        size:    size.parse().ok()?,
        leading: leading.parse().ok()?,
      });
    }
    if get_node_qname(node) != pin!("ltx:tabular") {
      return None;
    }
    let digested = self.get_node_box(node)?;
    let DigestedData::Alignment(alignment) = digested.data() else {
      return None;
    };
    let glue = &alignment.try_borrow().ok()?.row_glue;
    let (height, depth) = glue.strut;
    let leading = if height + depth > 0 {
      height + depth
    } else {
      glue.interline.baselineskip
    };
    (leading > 0).then(|| LineLeading::new(glue.font_size?, leading))?
  }
}
