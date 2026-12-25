use libxml::tree::Node;

use super::template::{Align, BorderSpec, ColumnSpec};
use crate::{
  common::{dimension::Dimension, glue::Glue},
  digested::Digested,
  tokens::Tokens,
};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cell {
  pub empty:               bool,
  pub skippable:           bool,
  pub omitted:             bool,
  /// An `\omit`ted cell of an alignment whose math is its template's (amsmath's, `template_math`): TeX sets it in
  /// restricted horizontal mode (tex.web §789), so its material is boxed as text ([`crate::alignment::Alignment::
  /// get_column_before`]).
  pub omit_text_box:       bool,
  pub skipped:             bool,
  pub thead_in_row:        bool,
  pub thead_in_column:     bool,
  pub before:              Option<Tokens>,
  pub after:               Option<Tokens>,
  pub align:               Option<Align>,
  pub width:               Option<Dimension>,
  pub height:              Option<Dimension>,
  pub depth:               Option<Dimension>,
  pub cached_width:        Option<Dimension>,
  pub cached_height:       Option<Dimension>,
  pub cached_depth:        Option<Dimension>,
  pub colspan:             Option<usize>,
  pub colspanned:          Option<usize>,
  pub rowspan:             Option<usize>,
  /// The rows a negative `\multirow{-n}` spans, this one and the n-1 above it (multirow.sty:172 raises the box over
  /// them): `normalize_upward_spans` moves the content to the top row with that `rowspan` when the cells above are
  /// empty.
  pub rowspan_up:          Option<usize>,
  pub rowspanned:          Option<usize>,
  pub boxes:               Option<Digested>,
  pub cell_type:           Option<char>,
  pub content_class:       Option<ColumnSpec>,
  pub content_length:      Option<usize>,
  pub border_left:         Option<usize>,
  pub border_right:        Option<usize>,
  pub border_top:          Option<usize>,
  pub border_bottom:       Option<usize>,
  pub right_padding:       Option<usize>,
  pub left_padding:        Option<usize>,
  pub vattach:             Option<String>,
  pub cell:                Option<Node>,
  pub x:                   Option<Dimension>,
  pub y:                   Option<Dimension>,
  pub border:              String,
  /// The colour of each side's rule when it was drawn (colortbl's `\arrayrulecolor`, the
  /// `RULE_COLOR`, or a `|` rule box's `border_color`), by [`BorderSpec`]: top, bottom, left, right; `None` the default ink.
  pub border_color:        [Option<String>; 4],
  /// Whether each side's rules are dashed (arydshln's `\hdashline`, `\cdashline`, `:`), by [`BorderSpec`]: a side is
  /// dashed only when every rule on it is.
  pub border_dashed:       [bool; 4],
  /// Perl: $$colspec{tabskip} — intercolumn glue from \halign template
  pub tabskip:             Option<Glue>,
  /// The `\tabskip` after the column, which stands after the last one too (tex.web §779, §795).
  pub tabskip_after:       Option<Glue>,
  /// In a bare `\halign`, all the cell holds, its template's fills, rules and spaces too.
  pub source:              Option<Digested>,
  /// Perl: $$colspec{lspaces} — left-side spacing (incl. tabskip)
  pub lspaces:             Option<Digested>,
  /// Perl: $$colspec{rspaces} — right-side spacing
  pub rspaces:             Option<Digested>,
  /// Perl: $$cell{class} — CSS class for the cell
  pub class:               Option<String>,
  /// Whether this column has \lx@intercol in its before tokens (from template).
  /// Set during template building, used by nopad heuristic to distinguish
  /// regular columns (has intercolumn padding) from @{}-disabled columns.
  pub has_intercol_before: bool,
  /// Whether this column has \lx@intercol in its after tokens (from template).
  /// Set during template building, used by nopad heuristic to distinguish
  /// regular columns (has intercolumn padding) from @{}-disabled columns.
  pub has_intercol_after:  bool,
  /// The cell's own colour (`\cellcolor`, `\columncolor`), set where the command runs (`paint.rs`).
  pub backgroundcolor:     Option<String>,
  /// Where the column's array.sty `>{…}` tokens begin in `before` (`Template::add_column`): right after the column
  /// type's own before tokens (a paragraph column's box opening), ahead of the `>{…}` declarations and `\ignorespaces`.
  pub prefix_at:           Option<usize>,
  /// Where the column's array.sty `<{…}` tokens end in `after` (`Template::add_column`, `add_after_column`), ahead of
  /// the column type's own after tokens (its fills, a paragraph column's box end) and the intercolumn material: the
  /// cell's group ends there (array.sty:146-148 `\d@llarbegin\insert@column\d@llarend\do@row@strut\hfil`).
  pub suffix_at:           Option<usize>,
  /// The cell's content overprints the cells to its right, as an `\rlap` does (`\lefteqn`, latex.ltx:15800): the
  /// empty cells that follow it join its span (`normalize_overprint_spans`). Set by `\lx@alignment@cell@overprint`.
  pub overprint:           bool,
  /// The most columns an overprinting cell spans, its own included (a nicematrix `\Block{i-j}`'s `j`); `None` for no
  /// bound.
  pub overprint_columns:   Option<usize>,
  /// The column takes its width from what the table states (tabu's `X`, tabulary's `L C R J`): a table that states a
  /// width through such a column alone is as wide as its content without one (`\@tabular@bindings`' `column_width`).
  pub takes_stated_width:  bool,
}
impl Cell {
  /// Marks the column padded on its right when its after tokens hold an intercolumn macro (`\lx@intercol`, or a
  /// binding's `…intercol` one), for the nopad heuristic: a column built outside `Template::add_column`'s own marking
  /// (`tabular_bindings`, blkarray's block columns).
  pub fn mark_intercol_after(&mut self) {
    if self.after.as_ref().is_some_and(|after| {
      after
        .unlist_ref()
        .iter()
        .any(|t| t.with_str(|s| s.contains("intercol")))
    }) {
      self.has_intercol_after = true;
    }
  }

  /// Adds the `border` letters (`t`/`b`/`l`/`r`, upper case alike), each side now drawn in `color`: a rule drawn
  /// later is on top, as in TeX. A side stays dashed only while every rule added to it is `dashed`.
  pub fn add_border(&mut self, sides: &str, color: Option<&str>, dashed: bool) {
    for letter in sides.chars() {
      if let Some(side) = BorderSpec::of_letter(letter) {
        let first = self.border_at_side(side).next().is_none();
        self.border_dashed[side as usize] = dashed && (first || self.border_dashed[side as usize]);
        self.border_color[side as usize] = color.map(str::to_string);
      }
      self.border.push(letter);
    }
  }

  /// The `border` letters on `side`.
  fn border_at_side(&self, side: BorderSpec) -> impl Iterator<Item = char> + '_ {
    self
      .border
      .chars()
      .filter(move |&c| BorderSpec::of_letter(c) == Some(side))
  }

  pub fn border_color_at(&self, side: BorderSpec) -> Option<&str> {
    self.border_color[side as usize].as_deref()
  }

  pub fn border_dashed_at(&self, side: BorderSpec) -> bool { self.border_dashed[side as usize] }

  /// The classes of the dashed sides the cell's `border` keeps (`ltx_border_r_dashed`), in the `border` attribute's
  /// order.
  pub fn border_dashed_classes(&self) -> Vec<String> {
    [
      (BorderSpec::Bottom, 'b'),
      (BorderSpec::Left, 'l'),
      (BorderSpec::Right, 'r'),
      (BorderSpec::Top, 't'),
    ]
    .into_iter()
    .filter(|&(side, _)| self.border_dashed_at(side) && self.border_at_side(side).next().is_some())
    .map(|(_, letter)| format!("ltx_border_{letter}_dashed"))
    .collect()
  }

  /// The `cssstyle` of the coloured sides the cell's `border` keeps (`border-top-color:#FF0000`).
  pub fn border_color_style(&self) -> Option<String> {
    let mut style = Vec::new();
    for (side, name) in [
      (BorderSpec::Top, "top"),
      (BorderSpec::Bottom, "bottom"),
      (BorderSpec::Left, "left"),
      (BorderSpec::Right, "right"),
    ] {
      if let Some(color) = self.border_color_at(side)
        && self.border_at_side(side).next().is_some()
      {
        style.push(format!("border-{name}-color:{color}"));
      }
    }
    (!style.is_empty()).then(|| style.join(";"))
  }

  pub fn border_at(&self, side: BorderSpec) -> Option<usize> {
    match side {
      BorderSpec::Left => self.border_left,
      BorderSpec::Right => self.border_right,
      BorderSpec::Top => self.border_top,
      BorderSpec::Bottom => self.border_bottom,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cell_default_flags_all_false() {
    let c = Cell::default();
    assert!(!c.empty);
    assert!(!c.skippable);
    assert!(!c.omitted);
    assert!(!c.skipped);
    assert!(!c.thead_in_row);
    assert!(!c.thead_in_column);
    assert!(!c.has_intercol_before);
    assert!(!c.has_intercol_after);
    assert!(!c.overprint);
  }

  #[test]
  fn cell_default_options_all_none() {
    let c = Cell::default();
    assert!(c.before.is_none());
    assert!(c.after.is_none());
    assert!(c.align.is_none());
    assert!(c.width.is_none());
    assert!(c.height.is_none());
    assert!(c.depth.is_none());
    assert!(c.cached_width.is_none());
    assert!(c.cached_height.is_none());
    assert!(c.cached_depth.is_none());
    assert!(c.colspan.is_none());
    assert!(c.colspanned.is_none());
    assert!(c.rowspan.is_none());
    assert!(c.rowspanned.is_none());
    assert!(c.boxes.is_none());
    assert!(c.cell_type.is_none());
    assert!(c.border_left.is_none());
    assert!(c.border_right.is_none());
    assert!(c.border_top.is_none());
    assert!(c.border_bottom.is_none());
    assert!(c.backgroundcolor.is_none());
  }

  #[test]
  fn cell_default_border_is_empty_string() {
    let c = Cell::default();
    assert_eq!(c.border, "");
  }

  #[test]
  fn cell_border_at_reads_correct_side() {
    let c = Cell {
      border_left: Some(1),
      border_right: Some(2),
      border_top: Some(3),
      border_bottom: Some(4),
      ..Default::default()
    };
    assert_eq!(c.border_at(BorderSpec::Left), Some(1));
    assert_eq!(c.border_at(BorderSpec::Right), Some(2));
    assert_eq!(c.border_at(BorderSpec::Top), Some(3));
    assert_eq!(c.border_at(BorderSpec::Bottom), Some(4));
  }

  #[test]
  fn cell_border_at_none_by_default() {
    let c = Cell::default();
    assert_eq!(c.border_at(BorderSpec::Left), None);
    assert_eq!(c.border_at(BorderSpec::Right), None);
    assert_eq!(c.border_at(BorderSpec::Top), None);
    assert_eq!(c.border_at(BorderSpec::Bottom), None);
  }

  #[test]
  fn cell_partial_eq_defaults() {
    // Default cells are equal.
    let a = Cell::default();
    let b = Cell::default();
    assert_eq!(a, b);
  }

  #[test]
  fn cell_partial_eq_distinguishes_flags() {
    let mut a = Cell::default();
    let b = Cell::default();
    a.empty = true;
    assert_ne!(a, b);
  }
}
