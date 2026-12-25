//! How an alignment's rows stand on the vertical list: the values TeX has in force where its `\halign` starts.
use crate::common::font::vlist::{self, InterlineSkips, VListItem, VListKind};

/// The interline glue, struts and attachment of an alignment's rows. The default is rows that touch, with no strut.
#[derive(Clone, Copy, Debug, Default)]
pub struct RowGlue {
  /// The text size in force where the alignment began, which its strut is of.
  pub font_size:          Option<f64>,
  pub interline:          InterlineSkips,
  /// The height and depth of the strut in each row's template (`\@arstrutbox`, amsmath's `\strut@`), 0 without one.
  pub strut:              (i64, i64),
  /// A `\\[<dim>]` above 0pt deepens the strut (latex.ltx:16600 `\@xargarraycr`); elsewhere it is a `\vskip`.
  pub skip_deepens_strut: bool,
  pub frame:              Option<RowsFrame>,
  /// The rows of an `\halign` in vertical mode join the list around it (tex.web §812 `fin_align`).
  pub joins_list:         bool,
  /// The math axis of the font around the alignment.
  pub axis:               Option<i64>,
  /// The attachment where the `vattach` attribute names none: `top` or `bottom`, else about the axis.
  pub vattach:            &'static str,
}

/// The strut rows plain's `\matrix` and `\bordermatrix` set above and below their rows, each taken back by a
/// `\kern-\baselineskip` (latex.ltx:15634-15660).
#[derive(Clone, Copy, Debug)]
pub struct RowsFrame {
  /// `\mathstrut`'s height and depth, or `\strut`'s.
  pub strut:      (i64, i64),
  /// `\bordermatrix`'s kern under its first row, which stands above the centred rest.
  pub border_gap: Option<i64>,
}

impl RowGlue {
  /// A line of a `\noalign`'s material, with the alignment's interline values where it has none.
  pub(super) fn with_skips(&self, line: VListItem) -> VListItem {
    match line.kind {
      VListKind::Line(own) => VListItem {
        kind: VListKind::Line(InterlineSkips {
          baselineskip:  own.baselineskip,
          lineskip:      own.lineskip.or(self.interline.lineskip),
          lineskiplimit: own.lineskiplimit.or(self.interline.lineskiplimit),
        }),
        ..line
      },
      _ => line,
    }
  }

  pub(super) fn open_frame(&self, list: &mut Vec<VListItem>) {
    if let Some(frame) = self.frame {
      list.push(VListItem::line_with(
        self.interline,
        0,
        frame.strut.0,
        frame.strut.1,
      ));
      list.push(VListItem::skip(-self.interline.baselineskip));
    }
  }

  pub(super) fn after_first_row(&self, list: &mut Vec<VListItem>) {
    if let Some(gap) = self.frame.and_then(|frame| frame.border_gap) {
      list.push(VListItem::skip(gap));
    }
  }

  pub(super) fn close_frame(&self, list: &mut Vec<VListItem>) { self.open_frame(list); }

  /// The height and depth of the box the rows are set in.
  pub(super) fn attach(
    &self,
    vattach: &str,
    axis: i64,
    list: &[VListItem],
    total: i64,
  ) -> (i64, i64) {
    match self.frame {
      // latex.ltx:15651-15660: the rows under the first are centred, the strut row's height and the gap above them.
      Some(RowsFrame { strut, border_gap: Some(gap) }) => {
        let above = strut.0 + strut.1 + gap;
        let (h, d) = vlist::attach("middle", axis, list, total - above);
        (h + above, d)
      },
      _ if matches!(vattach, "top" | "bottom") => vlist::attach(vattach, axis, list, total),
      _ => vlist::attach("middle", axis, list, total),
    }
  }
}
