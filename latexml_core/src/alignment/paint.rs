//! The backgrounds of a table's rows and cells (colortbl, xcolor's `\rowcolors`), kept on the alignment where the
//! command runs. TeX keeps them in globals that every begun cell reads (colortbl.sty:62-64 `\CT@column@color`,
//! `\CT@row@color`, `\CT@cell@color`), so a cell without content is painted too. Perl paints from the cell's boxes,
//! which it does not absorb there (Alignment.pm L362; KNOWN_PERL_ERRORS #1654).
//! The innermost alignment takes the colour, where Perl's `ancestor-or-self::ltx:tr` is the outermost (issue 1131,
//! KNOWN_PERL_ERRORS #1368).

use super::{normalize::*, *};
use crate::digested::DigestedData;

/// How a table stands without its paint ([`leave_out_paint`]): what it took out, to be put back.
pub(super) struct PaintedRows {
  rows:      VecDeque<Row>,
  list_rows: Vec<halign::ListRow>,
}

/// Changes the innermost alignment, if one is open.
pub fn with_current_alignment(change: impl FnOnce(&mut Alignment)) {
  if let Some(alignment) = lookup_alignment()
    && let DigestedData::Alignment(alignment) = alignment.data()
  {
    change(&mut alignment.borrow_mut());
  }
}

impl Alignment {
  /// `\rowcolor`: the open row's colour, or between rows the next one's, also across a `\hline`: only a row's end
  /// resets TeX's (colortbl.sty:118). A `\cline` is such a row in TeX, where the colour after it is lost.
  pub fn set_row_color(&mut self, color: String) {
    if self.in_row
      && let Some(row) = self.current_row_mut()
    {
      row.color = Some(color);
    } else {
      self.next_row_color = Some(color);
    }
  }

  /// `\rowcolors`: the colour of the row that starts.
  pub fn set_row_stripe(&mut self, color: String) {
    if let Some(row) = self.current_row_mut() {
      row.stripe = Some(color);
    }
  }

  /// `\cellcolor`, `\columncolor`: the open cell's colour.
  pub fn set_cell_color(&mut self, color: String) {
    let column = self.cell_start_column + 1;
    if self.in_column
      && let Some(cell) = self.get_column_mut(column)
    {
      cell.backgroundcolor = Some(color);
    }
  }
}

impl Row {
  /// Does the row show by its paint alone: in a cell no row span covers, a colour of its own or the row's? A stripe
  /// alone shows in a row the author wrote out (`& & \\`), not in the one cell of an empty line.
  pub(super) fn is_painted(&self) -> bool {
    let cells = self.get_columns();
    let mut open = cells
      .iter()
      .filter(|cell| cell.rowspanned.is_none())
      .peekable();
    if self.is_pseudo() || open.peek().is_none() {
      return false;
    }
    let begun = || cells.iter().filter(|cell| cell.boxes.is_some()).count();
    self.color.is_some()
      || open.any(|cell| cell.backgroundcolor.is_some())
      || self.stripe.is_some() && begun() > 1
  }
}

impl Cell {
  /// Has the cell a colour of its own, and a place of its own?
  pub(super) fn is_painted(&self) -> bool {
    self.backgroundcolor.is_some() && self.rowspanned.is_none() && self.colspanned.is_none()
  }
}

/// Paints the row or cell just opened.
pub(super) fn paint(document: &mut Document, color: Option<&String>) -> Result<()> {
  let Some(color) = color else { return Ok(()) };
  let mut node = document.get_node().clone();
  let name = get_node_qname(&node);
  if ["ltx:tr", "ltx:td", "ltx:XMRow", "ltx:XMCell"]
    .iter()
    .any(|painted| crate::common::arena::with(name, |name| name == *painted))
  {
    document.set_attribute(&mut node, "backgroundcolor", color)?;
  }
  Ok(())
}

/// The `ltx:tr`s that stand in the table by their paint alone.
pub(super) fn painted_nodes(alignment: &Alignment) -> Vec<Node> {
  let row_node = |row: &Row| {
    row
      .get_columns()
      .iter()
      .find_map(|cell| cell.cell.as_ref())
      .and_then(Node::get_parent)
  };
  alignment
    .rows
    .iter()
    .filter(|row| row.only_painted)
    .filter_map(row_node)
    .collect()
}

/// Takes the rows and columns out that show by their paint alone, so that the header guess sees the lines and rules of
/// the table's content; `None` where there are none.
pub(super) fn leave_out_paint(alignment: &mut Alignment) -> Result<Option<PaintedRows>> {
  if !alignment.painted_columns && !alignment.rows.iter().any(|row| row.only_painted) {
    return Ok(None);
  }
  let whole = PaintedRows {
    rows:      alignment.rows.clone(),
    list_rows: std::mem::take(&mut alignment.list_rows),
  };
  for row in &mut alignment.rows {
    row.color = None;
    row.stripe = None;
    for cell in row.get_columns_mut() {
      cell.backgroundcolor = None;
    }
  }
  renumber_spans(&mut alignment.rows);
  normalize_prune_rows(alignment)?;
  renumber_spans(&mut alignment.rows);
  normalize_prune_columns(alignment)?;
  Ok(Some(whole))
}

/// Puts back what [`leave_out_paint`] took out.
pub(super) fn put_back_paint(alignment: &mut Alignment, whole: Option<PaintedRows>) {
  if let Some(whole) = whole {
    alignment.rows = whole.rows;
    alignment.list_rows = whole.list_rows;
  }
}

/// The covered cells name the row and column of the cell that spans them by number (`rowspanned`, `colspanned`):
/// counted again, for the pruning may have moved them.
fn renumber_spans(rows: &mut VecDeque<Row>) {
  for i in 0..rows.len() {
    for j in 0..rows[i].get_columns().len() {
      let cell = &rows[i].get_columns()[j];
      let (height, width) = (cell.rowspan.unwrap_or(1), cell.colspan.unwrap_or(1));
      if cell.skipped || (height < 2 && width < 2) {
        continue;
      }
      let mut left = height.max(1);
      for (ii, row) in rows.iter_mut().enumerate().skip(i) {
        if left == 0 {
          break;
        }
        if !row.is_pseudo() {
          left -= 1;
        }
        for (jj, covered) in row
          .get_columns_mut()
          .iter_mut()
          .enumerate()
          .skip(j)
          .take(width.max(1))
        {
          if ii > i && covered.rowspanned.is_some() {
            covered.rowspanned = Some(i);
          }
          if jj > j && covered.colspanned.is_some() {
            covered.colspanned = Some(j);
          }
        }
      }
    }
  }
}
