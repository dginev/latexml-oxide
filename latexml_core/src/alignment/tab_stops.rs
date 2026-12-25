//! The tab stops of latex.ltx's `{tabbing}` (latex.ltx:16429-16540, lttab.dtx): the place each stop has, kept as the
//! lines are read, and the table whose columns stand there. Perl leaves it as "should be recording accumulated widths"
//! (latex_constructs.pool.ltxml, above `tabbingBindings`).

use super::{cell::Cell, template::Align, *};
use crate::{digested::DigestedData, list::List};

/// Two places closer than this are one column, and two texts of a line stand at least twice as far apart (sp).
const SAME_PLACE: i64 = 65536 / 2;
/// A text ends at the next one where no more than this is between them (sp): a stop set after it is where it ends.
const TOUCHING: i64 = 65536 / 10;

/// Where a field of a line starts.
#[derive(Clone, Copy, Debug)]
enum Start {
  At(i64),
  /// After `` \` ``: flush right at the line's end.
  Right,
}

/// A line: the stops its margin passes, then the start of each of its fields, by its cell's column.
#[derive(Clone, Debug, Default)]
struct Line {
  margin: Vec<i64>,
  fields: Vec<(usize, Start)>,
}

/// A `{tabbing}`'s registers, by latex.ltx's names, and the lines it has read.
#[derive(Clone, Debug)]
pub struct TabStops {
  /// `\dimen\@firsttab` to `\dimen\@hightab`.
  stops:     Vec<i64>,
  /// The stops as each open `\pushtabs` found them.
  pushed:    Vec<Vec<i64>>,
  /// `\@curtab`.
  current:   usize,
  /// `\@nxttabmar`, the next line's margin.
  next_mark: usize,
  /// The end of `\@curline`, from the left margin.
  at:        i64,
  line:      Line,
  lines:     HashMap<usize, Line>,
  /// Where `\@curfield` begins in its cell's list, after a `\'`.
  field:     usize,
}

impl Default for TabStops {
  fn default() -> Self {
    let mut tabs = TabStops {
      stops:     vec![0],
      pushed:    Vec::new(),
      current:   0,
      next_mark: 0,
      at:        0,
      line:      Line::default(),
      lines:     HashMap::default(),
      field:     0,
    };
    tabs.start_line();
    tabs
  }
}

impl TabStops {
  /// `\@startline`.
  fn start_line(&mut self) {
    self.next_mark = self.next_mark.min(self.stops.len() - 1);
    self.current = self.next_mark;
    self.at = self.stops[self.current];
    self.line = Line {
      margin: self.stops[..self.current].to_vec(),
      fields: vec![(1, Start::At(self.at))],
    };
    self.field = 0;
  }

  /// `\@settab`: a stop here, a new one or the next one moved.
  fn set(&mut self) {
    self.current += 1;
    if self.current < self.stops.len() {
      self.stops[self.current] = self.at;
    } else {
      self.stops.push(self.at);
    }
  }

  /// `\@rtab`: on to the next stop.
  fn next(&mut self) {
    self.current = (self.current + 1).min(self.stops.len() - 1);
    self.at = self.stops[self.current];
  }

  /// `\poptabs`: whether a `\pushtabs` was open.
  fn pop(&mut self) -> bool {
    let Some(stops) = self.pushed.pop() else {
      return false;
    };
    self.stops = stops;
    self.current = self.current.min(self.stops.len() - 1);
    true
  }

  /// `\@ltab`: a line that has begun nothing yet starts one stop to the left of its margin.
  fn back(&mut self) {
    if self.line.fields.len() == 1
      && self.at == self.stops[self.current]
      && let Some(left) = self.line.margin.pop()
    {
      self.current -= 1;
      self.at = left;
      self.line.fields = vec![(1, Start::At(left))];
    }
  }
}

/// A command of `{tabbing}`, run at the end of the field it closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabOp {
  /// `\=`
  Set,
  /// `\>`
  Next,
  /// `\<`
  Back,
  /// `\'`: the field goes to the left of its column, which the text after it begins again.
  Left,
  /// `` \` ``
  Right,
  /// `\+`
  Indent,
  /// `\-`
  Outdent,
  /// `\\`
  NewLine,
  /// `\kill`
  Kill,
}

/// `\pushtabs` (latex.ltx:16532): the stops as they are now come back at its `\poptabs`.
pub fn push_tabs() { with_tab_stops(|tabs| tabs.pushed.push(tabs.stops.clone())); }

/// `\poptabs`; false where no `\pushtabs` is open.
pub fn pop_tabs() -> bool { with_tab_stops(TabStops::pop).unwrap_or(true) }

fn with_tab_stops<T>(run: impl FnOnce(&mut TabStops) -> T) -> Option<T> {
  let digested = lookup_alignment()?;
  let mut alignment = digested.alignment_cell()?.borrow_mut();
  alignment.tab_stops.as_mut().map(run)
}

/// Runs `op` in the current alignment, where that is a `{tabbing}`.
pub fn run_tab_op(op: TabOp) -> Result<()> {
  let Some(digested) = lookup_alignment() else {
    return Ok(());
  };
  let Some(cell) = digested.alignment_cell() else {
    return Ok(());
  };
  let Some(field) = cell.borrow().tab_stops.as_ref().map(|tabs| tabs.field) else {
    return Ok(());
  };
  let width = with_box_list(|list| list.get(field..).unwrap_or_default().to_vec());
  let width = list_width(width)?;
  let length = with_box_list(<[Digested]>::len);
  let mut alignment = cell.borrow_mut();
  let (row, column) = (alignment.current_row, alignment.current_column);
  if op == TabOp::Kill {
    alignment.set_row_disposition(RowDisposition::Drop);
  }
  let Some(tabs) = alignment.tab_stops.as_mut() else {
    return Ok(());
  };
  let at = tabs.at + width;
  match op {
    TabOp::Set | TabOp::Next => {
      tabs.at = at;
      if op == TabOp::Set {
        tabs.set();
      } else {
        tabs.next();
      }
      tabs.line.fields.push((column + 1, Start::At(tabs.at)));
      tabs.field = 0;
    },
    TabOp::Back => tabs.back(),
    TabOp::Left => tabs.field = length,
    TabOp::Right => {
      tabs.at = at;
      tabs.line.fields.push((column + 1, Start::Right));
      tabs.field = 0;
    },
    TabOp::Indent => tabs.next_mark = (tabs.next_mark + 1).min(tabs.stops.len() - 1),
    TabOp::Outdent => tabs.next_mark = tabs.next_mark.saturating_sub(1),
    TabOp::NewLine | TabOp::Kill => {
      if op == TabOp::NewLine
        && let Some(row) = row
      {
        tabs.lines.insert(row, std::mem::take(&mut tabs.line));
      }
      tabs.start_line();
    },
  }
  Ok(())
}

fn list_width(items: Vec<Digested>) -> Result<i64> {
  let mut list = List::new(items);
  list.mode = Some(crate::TexMode::Text);
  let (width, ..) = Digested::from(list).get_size(None)?;
  Ok(width.value_of())
}

/// A piece of a line on its way into the table.
struct Piece {
  start: i64,
  cell:  Cell,
}

/// Puts a `{tabbing}`'s lines on one grid, a column for each place where a text or an indent starts: a text spans to
/// the next one of its line, so none widens a column it only passes; the last text of a line may wrap. A first row,
/// neither drawn nor read out, states each column's width on a cell of its own: a browser gives a column that only
/// spanning cells pass what is left of a wider line. Returns the width TeX's lines have.
pub(super) fn lay_out_tab_stops(alignment: &mut Alignment) -> Option<Dimension> {
  let mut tabs = alignment.tab_stops.take()?;
  let last = alignment.rows.len().checked_sub(1)?;
  let ended = tabs.lines.contains_key(&last);
  let open = std::mem::take(&mut tabs.line);
  tabs.lines.entry(last).or_insert(open);
  let mut lines: Vec<(usize, Vec<Piece>, Option<Cell>)> = Vec::new();
  let mut natural = 0;
  for (index, row) in alignment.rows.iter_mut().enumerate() {
    if row.is_pseudo() {
      continue;
    }
    let mut cells = std::mem::take(row.get_columns_mut());
    for cell in &mut cells {
      // (a mark without a size, as an `\index`, is no empty place)
      cell.skippable = cell.boxes.as_ref().is_none_or(Digested::is_skippable);
      if !cell.skippable && cell.align.is_none() {
        cell.align = Some(Align::Left);
      }
    }
    let line = tabs.lines.remove(&index).unwrap_or_default();
    let (pieces, right) = line_pieces(line, cells);
    if let Some(piece) = pieces.last() {
      natural = natural.max(piece.start + cell_width(&piece.cell));
    }
    lines.push((index, pieces, right));
  }
  let mut grid: Vec<i64> = lines
    .iter()
    .flat_map(|(_, pieces, _)| pieces.iter().map(|piece| piece.start))
    .collect();
  grid.push(0);
  grid.sort_unstable();
  let mut places: Vec<i64> = Vec::new();
  for place in grid {
    if places.last().is_none_or(|last| place - last > SAME_PLACE) {
      places.push(place);
    }
  }
  let column_of = |start: i64| {
    places
      .partition_point(|place| *place <= start)
      .saturating_sub(1)
  };
  let texts = places.len();
  let has_right = lines.iter().any(|(_, _, right)| right.is_some());
  let columns = texts + usize::from(has_right);
  for (index, mut pieces, right) in lines {
    if pieces
      .first()
      .is_none_or(|piece| column_of(piece.start) > 0)
    {
      pieces.insert(0, Piece { start: 0, cell: empty_cell() });
    }
    let line_end = if right.is_some() { texts } else { columns };
    let mut ends: Vec<usize> = pieces.iter().map(|piece| column_of(piece.start)).collect();
    ends.push(line_end);
    let mut cells: Vec<Cell> = Vec::with_capacity(columns);
    let count = pieces.len();
    for (i, Piece { mut cell, .. }) in pieces.into_iter().enumerate() {
      if i + 1 == count
        && let Some(class) = &mut cell.class
      {
        class.push_str(" ltx_wrap");
      }
      push_spanning(&mut cells, cell, ends[i + 1].saturating_sub(ends[i]).max(1));
    }
    if let Some(mut cell) = right {
      cell.align = Some(Align::Right);
      push_spanning(&mut cells, cell, 1);
    }
    // (an empty line that `\\` ends takes its place on the page, also as the last one)
    if index == last
      && ended
      && cells.iter().all(|cell| cell.skippable)
      && let Some(cell) = cells.first_mut()
    {
      cell.skippable = false;
      cell.align = Some(Align::Left);
      cell.boxes = Some(List::new(Vec::new()).into());
    }
    if let Some(row) = alignment.rows.get_mut(index) {
      *row.get_columns_mut() = cells;
    }
  }
  if texts > 1 {
    alignment.rows.push_front(widths_row(&places));
  }
  alignment
    .properties
    .insert("preserve_structure", Stored::Bool(true));
  if has_right {
    alignment
      .xml_attributes
      .insert("width".to_string(), "100%".to_string());
  }
  alignment.tab_stops = Some(tabs);
  Some(Dimension::new(natural))
}

/// The row that states the columns' widths: `visibility:collapse` takes it from the page and from what a screen reader
/// reads, not from the columns. The last column takes what its texts need.
fn widths_row(places: &[i64]) -> Row {
  let mut row = Row::default();
  row
    .properties
    .insert("cssstyle".to_string(), Stored::from("visibility:collapse"));
  *row.get_columns_mut() = places
    .windows(2)
    .map(|stops| Cell {
      width: Some(Dimension::new(stops[1] - stops[0])),
      ..empty_cell()
    })
    .collect();
  row
}

/// The line's texts and the empty places before the first of them, in order, each to the right of the one before; its
/// flush right field apart.
fn line_pieces(line: Line, cells: Vec<Cell>) -> (Vec<Piece>, Option<Cell>) {
  let mut pieces: Vec<Piece> = line
    .margin
    .iter()
    .map(|start| Piece {
      start: *start,
      cell:  empty_cell(),
    })
    .collect();
  let mut right = None;
  let mut has_text = false;
  for (i, mut cell) in cells.into_iter().enumerate() {
    if cell.skipped || (has_text && cell.skippable) {
      continue;
    }
    cell.class = Some(NO_PADDING.to_string());
    let mut start = match line.fields.iter().find(|(column, _)| *column == i + 1) {
      Some((_, Start::At(start))) => *start,
      Some((_, Start::Right)) => {
        if !cell.skippable {
          keep_gap(pieces.last_mut(), None);
          right = Some(cell);
        }
        continue;
      },
      None => pieces.last().map_or(0, |piece| piece.start),
    };
    if !cell.skippable {
      let text = start + cell.left_padding.unwrap_or(0) as i64;
      keep_gap(pieces.last_mut(), Some(text));
    }
    while let Some(piece) = pieces.last()
      && start < piece.start + 2 * SAME_PLACE
    {
      if !piece.cell.skippable {
        // (a stop set anew may stand left of its neighbours: TeX prints one text over the other)
        start = piece.start + cell_width(&piece.cell).max(2 * SAME_PLACE);
        break;
      }
      pieces.pop();
    }
    has_text |= !cell.skippable;
    pieces.push(Piece { start, cell });
  }
  while pieces.last().is_some_and(|piece| piece.cell.skippable) {
    pieces.pop();
  }
  (pieces, right)
}

/// No padding at either side: the text touches the next one, as the first of `ex\=ternal` does.
const NO_PADDING: &str = "ltx_nopad_l ltx_nopad_r";

/// Where the text of `piece`, without the space at its end, does not end at the `next` one of its line, the cell keeps
/// the padding a stylesheet gives it: a reader's font is wider than TeX's and takes the gap up. The `\hfil` before a
/// flush right field (no `next`) is always one.
fn keep_gap(piece: Option<&mut Piece>, next: Option<i64>) {
  if let Some(Piece { start, cell }) = piece
    && !cell.skippable
  {
    let end = *start + cell_width(cell) - cell.boxes.as_ref().map_or(0, space_at_end);
    if next.is_none_or(|next| (next - end).abs() > TOUCHING) {
      cell.class = Some("ltx_nopad_l".to_string());
    }
  }
}

/// The width of the space `boxes` end with, inside a group or a font command too (`{\tt for }`): a page shows none at a
/// cell's end.
fn space_at_end(boxes: &Digested) -> i64 {
  match boxes.data() {
    DigestedData::List(list) => {
      let mut width = 0;
      for item in list.borrow().boxes.iter().rev() {
        width += space_at_end(item);
        if !item.is_skippable() && !item.is_empty().unwrap_or(false) {
          break;
        }
      }
      width
    },
    _ if boxes.get_property_bool("isSpace") => {
      let size = boxes.clone().get_size(None);
      size.map_or(0, |(width, ..)| width.value_of())
    },
    DigestedData::Whatsit(whatsit) => {
      let whatsit = whatsit.borrow();
      match whatsit.get_body() {
        Ok(Some(body)) => space_at_end(&body),
        _ => {
          let last = whatsit.get_args().iter().rev().flatten().next();
          last.map_or(0, space_at_end)
        },
      }
    },
    _ => 0,
  }
}

fn empty_cell() -> Cell {
  Cell {
    empty: true,
    skippable: true,
    class: Some(NO_PADDING.to_string()),
    ..Cell::default()
  }
}

fn cell_width(cell: &Cell) -> i64 {
  cell.cached_width.map_or(0, |width| width.value_of()) + cell.left_padding.unwrap_or(0) as i64
}

fn push_spanning(cells: &mut Vec<Cell>, mut cell: Cell, span: usize) {
  let first = cells.len();
  cell.colspan = Some(span);
  cells.push(cell);
  for _ in 1..span {
    cells.push(Cell {
      skipped: true,
      colspanned: Some(first),
      ..empty_cell()
    });
  }
}
