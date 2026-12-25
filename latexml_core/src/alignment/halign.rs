//! A bare `\halign` as TeX finishes it (tex.web §800-§812 `fin_align`): its columns, each with the `\tabskip` after it, and
//! its rows, each a box of the vertical list around it, which `\lastbox` takes off and `\box` puts back.

use std::{collections::VecDeque, ops::Range, rc::Rc};

use super::{Alignment, normalize, template::Row};
use crate::{
  BoxOps,
  common::{
    dimension::Dimension, error::Result, font::vlist, numeric_ops::NumericOps, store::Stored,
  },
  digested::{Digested, DigestedData},
  pin,
  stomach::is_list_tail_transparent,
  tbox::Tbox,
  tokens::Tokens,
  whatsit::Whatsit,
};

/// The finished columns (tex.web §801-§803), in sp.
#[derive(Clone, Debug, Default)]
pub(super) struct Columns {
  /// The `\tabskip` before the first.
  lead: i64,
  /// Each one's width and the `\tabskip` after it, 0pt and 0pt for one no row reached.
  set:  Vec<(i64, i64)>,
}

impl Columns {
  /// The columns of `rows` as read, each cell measured with the template around it ([`super::cell::Cell::source`]).
  pub(super) fn of(rows: &VecDeque<Row>) -> Result<Self> {
    let mut lead = 0;
    let mut skips: Vec<i64> = Vec::new();
    let mut widths: Vec<Option<i64>> = Vec::new();
    // the spanning cells: first and last column, width
    let mut spans: Vec<(usize, usize, i64)> = Vec::new();
    for row in rows.iter().filter(|row| !row.is_pseudo()) {
      let cells = row.get_columns();
      if let Some(first) = cells.first() {
        lead = first.tabskip.map_or(0, |skip| skip.value_of());
      }
      for cell in cells.iter().skip(skips.len()) {
        skips.push(cell.tabskip_after.map_or(0, |skip| skip.value_of()));
      }
      widths.resize(skips.len(), None);
      for (j, cell) in cells.iter().enumerate() {
        let Some(source) = cell.source.as_ref().filter(|_| cell.colspanned.is_none()) else {
          continue;
        };
        let width = source.clone().get_size(None)?.0.value_of();
        match cell.colspan.unwrap_or(1) {
          0 | 1 => widths[j] = widths[j].max(Some(width)),
          span => spans.push((j, (j + span).min(cells.len()) - 1, width)),
        }
      }
    }
    // §801-§803: what a spanning cell lacks widens its last column, the columns before it being done.
    let mut set: Vec<(i64, i64)> = Vec::with_capacity(widths.len());
    for (q, (width, skip)) in widths.into_iter().zip(skips).enumerate() {
      let spanned = spans
        .iter()
        .filter(|(_, last, _)| *last == q)
        .map(|(first, _, width)| {
          let before = set[*first..].iter().map(|(width, skip)| width + skip);
          width - before.sum::<i64>()
        })
        .max();
      set.push(width.max(spanned).map_or((0, 0), |width| (width, skip)));
    }
    Ok(Columns { lead, set })
  }

  /// The width of a row: its boxes and every `\tabskip`.
  pub(super) fn width(&self) -> i64 {
    self.lead
      + self
        .set
        .iter()
        .map(|(width, skip)| width + skip)
        .sum::<i64>()
  }
}

/// A row of a bare `\halign`, or a `\noalign`'s material, as it stands on the vertical list, the rows the output drops
/// too (tex.web §799, §1133).
#[derive(Clone, Debug)]
pub(super) struct ListRow {
  /// How many items of the alignment's `vertical_list` it is.
  pub(super) items:  usize,
  /// How many tokens of the alignment's reversion it is.
  pub(super) source: usize,
  /// Whether the output shows it.
  pub(super) shown:  bool,
  /// How wide it is: a row as its columns, the material as its widest box (tex.web §668 `vpack`).
  pub(super) width:  i64,
  /// What it holds: a row's cells, or the material's boxes.
  held:              Held,
}

#[derive(Clone, Debug)]
enum Held {
  /// Each cell's column and contents, up to the row's end; `None` for a column spanned (§808-§809).
  Cells(Vec<(usize, Option<Digested>)>),
  Material(Vec<Digested>),
}

impl ListRow {
  pub(super) fn of(row: &Row, items: usize, source: usize, width: i64) -> Self {
    let cells = row.get_columns();
    let held = if row.is_pseudo() {
      let material = cells.iter().filter_map(|cell| cell.source.as_ref());
      Held::Material(material.flat_map(Digested::unlist).collect())
    } else {
      let held = cells.iter().enumerate();
      let held = held.filter_map(|(j, cell)| match cell.colspanned {
        Some(_) => Some((j, None)),
        None => cell.source.clone().map(|source| (j, Some(source))),
      });
      Held::Cells(held.collect())
    };
    ListRow {
      items,
      source,
      shown: true,
      width,
      held,
    }
  }
}

/// What a row of an `\halign` holds (tex.web §799, §808-§810): glue, and boxes of the row's height and depth.
pub enum RowItem {
  Skip(Dimension),
  Cell {
    contents: Option<Digested>,
    width:    Dimension,
  },
}

/// The property of an alignment's whatsit that is a row (of a `\valign`, a column) `\lastbox` took: a box, which placed
/// again ends no paragraph (`\halign`'s `before_construct`). It closed the enclosing `ltx:p` and escaped the `\vphantom`
/// it was copied into (easytable's and easybmat's `\@easy@buildbox`: 1705.10408, 2002.06044, 2109.00258, 2106.13444,
/// 1710.10243; KNOWN_PERL_ERRORS #1296).
pub const TAKEN_AS_BOX: &str = "lx@lastbox";
/// The property of the interline glue above a row taken.
const INTERLINE_GLUE: &str = "lx@interline@glue";

impl Alignment {
  /// The rows `range` of the list, an alignment of their own.
  fn piece(&mut self, range: Range<usize>) -> Alignment {
    let rows = std::mem::take(&mut self.rows);
    let list_rows = std::mem::take(&mut self.list_rows);
    let vertical_list = std::mem::take(&mut self.vertical_list);
    let reversion = self.reversion.take();
    let mut piece = self.clone();
    let count = |count: fn(&ListRow) -> usize| {
      let sum = |rows: &[ListRow]| rows.iter().map(count).sum::<usize>();
      let start = sum(&list_rows[..range.start]);
      start..start + sum(&list_rows[range.clone()])
    };
    piece.rows = rows
      .range(count(|row| usize::from(row.shown)))
      .cloned()
      .collect();
    piece.vertical_list = vertical_list[count(|row| row.items)].to_vec();
    piece.reversion = reversion
      .as_ref()
      .map(|source| Tokens::new(source.unlist_ref()[count(|row| row.source)].to_vec()));
    piece.list_rows = list_rows[range].to_vec();
    piece.set_as_piece();
    self.rows = rows;
    self.list_rows = list_rows;
    self.vertical_list = vertical_list;
    self.reversion = reversion;
    piece
  }

  /// The columns `range` of a `\valign`, an alignment of their own.
  fn columns_piece(&self, range: Range<usize>) -> Alignment {
    let mut piece = self.clone();
    for row in &mut piece.rows {
      let cells = row.get_columns_mut();
      cells.truncate(range.end);
      cells.drain(..range.start.min(cells.len()));
    }
    piece.column_widths = self.column_widths[range].to_vec();
    let width = piece.column_widths.iter().map(|width| width.value_of());
    piece.cached_width = Some(Dimension::new(width.sum()));
    piece.set_as_piece();
    piece
  }

  fn set_as_piece(&mut self) {
    self.is_piece = true;
    for size in ["cached_width", "cached_height", "cached_depth"] {
      self.properties.remove(size);
    }
    normalize::attach_rows(self);
  }

  /// Puts the rows of `other`, a piece of the same alignment, below these.
  fn append(&mut self, other: &Alignment) {
    self.rows.extend(other.rows.iter().cloned());
    self.list_rows.extend(other.list_rows.iter().cloned());
    self.vertical_list.extend(other.vertical_list.iter());
    if let (Some(source), Some(more)) = (self.reversion.take(), &other.reversion) {
      let mut source = source.unlist();
      source.extend_from_slice(more.unlist_ref());
      self.reversion = Some(Tokens::new(source));
    }
  }

  /// The row this alignment is alone, as its box holds it.
  pub fn row_items(&self) -> Option<Vec<RowItem>> {
    let [ListRow { held: Held::Cells(cells), .. }] = self.list_rows.as_slice() else {
      return None;
    };
    let mut items = vec![RowItem::Skip(Dimension::new(self.columns.lead))];
    for (column, contents) in cells {
      let (width, skip) = self.columns.set.get(*column).copied().unwrap_or_default();
      items.push(RowItem::Cell {
        contents: contents.clone(),
        width:    Dimension::new(width),
      });
      items.push(RowItem::Skip(Dimension::new(skip)));
    }
    Some(items)
  }
}

/// `item`'s whatsit and alignment, rows read, where it is an `\halign` or `\valign` of the primitive, not yet a box.
fn with_rows<T>(
  item: &Digested,
  f: impl FnOnce(&Whatsit, &mut Alignment) -> Option<T>,
) -> Option<T> {
  let DigestedData::Whatsit(whatsit) = item.data() else {
    return None;
  };
  let whatsit = whatsit.try_borrow().ok()?;
  let Some(Stored::Digested(alignment)) = whatsit.properties.get("alignment") else {
    return None;
  };
  let mut alignment = alignment.alignment_cell()?.try_borrow_mut().ok()?;
  if whatsit.get_property_bool(TAKEN_AS_BOX) || !(alignment.is_halign || alignment.is_valign) {
    return None;
  }
  alignment.normalize().ok()?;
  f(&whatsit, &mut alignment)
}

/// The row at `i` as a box, or the `\noalign` material there.
fn list_row(whatsit: &Whatsit, alignment: &mut Alignment, i: usize) -> Vec<Digested> {
  if let Held::Material(material) = &alignment.list_rows[i].held {
    return material.clone();
  }
  let mut row = alignment.piece(i..i + 1);
  // (a box's baseline is its row's)
  row.row_glue.vattach = "bottom";
  row
    .xml_attributes
    .insert("vattach".to_string(), "bottom".to_string());
  normalize::attach_rows(&mut row);
  vec![taken(whatsit, row, "restricted_horizontal")]
}

/// What the last row of `item` leaves on the list where `item` is an `\halign` or `\valign` of the primitive: the rows
/// before it, the interline glue, and the row, a box (tex.web §799, §812); a `\noalign`'s material below it comes off
/// first, item by item. `None` for anything else, and at a row unless `rows` are asked for.
pub fn split_last_row(item: &Digested, rows: bool) -> Option<Vec<Digested>> {
  with_rows(item, |whatsit, alignment| {
    let mut items = Vec::new();
    if alignment.is_valign {
      let last = alignment
        .column_widths
        .len()
        .checked_sub(1)
        .filter(|_| rows)?;
      if last > 0 {
        items.push(with_alignment(whatsit, alignment.columns_piece(0..last)));
      }
      let column = alignment.columns_piece(last..last + 1);
      items.push(taken(whatsit, column, "internal_vertical"));
      return Some(items);
    }
    let last = alignment.list_rows.len().checked_sub(1)?;
    let is_row = matches!(alignment.list_rows[last].held, Held::Cells(_));
    if is_row && !rows {
      return None;
    }
    if last > 0 {
      let rest = alignment.piece(0..last);
      let above = vlist::prevdepth(&rest.vertical_list);
      let line = alignment.vertical_list.get(rest.vertical_list.len());
      let glue = line.and_then(|line| vlist::interline_glue(above, line, || 0, 0));
      items.push(with_alignment(whatsit, rest));
      items.extend(glue.filter(|_| is_row).map(interline_glue));
    }
    items.extend(list_row(whatsit, alignment, last));
    Some(items)
  })
}

/// Every row of `item`, each a box, and the `\noalign` material between them, where it is an `\halign`: the list
/// `\vsplit` breaks, without its interline glue.
pub fn split_rows(item: Digested) -> Vec<Digested> {
  let rows = with_rows(&item, |whatsit, alignment| {
    let rows = 0..alignment.list_rows.len();
    (!alignment.is_valign).then(|| {
      rows
        .flat_map(|i| list_row(whatsit, alignment, i))
        .collect::<Vec<_>>()
    })
  });
  rows
    .filter(|rows| rows.len() > 1)
    .unwrap_or_else(|| vec![item])
}

fn with_alignment(whatsit: &Whatsit, alignment: Alignment) -> Digested {
  let mut whatsit = whatsit.clone();
  for size in ["cached_width", "cached_height", "cached_depth"] {
    whatsit.properties.remove(size);
  }
  whatsit.set_property("alignment", Stored::Digested(alignment.into()));
  Digested::from(whatsit)
}

fn taken(whatsit: &Whatsit, alignment: Alignment, mode: &'static str) -> Digested {
  let mut taken = with_alignment(whatsit, alignment);
  taken.set_property(TAKEN_AS_BOX, true);
  taken.set_property("mode", Stored::from(mode));
  taken
}

fn interline_glue(glue: i64) -> Digested {
  let zero = || Stored::Dimension(Dimension::default());
  let props = stored_map!("isVerticalSpace" => true, "isSkip" => true, INTERLINE_GLUE => true, "width" => zero(),
    "height" => Stored::Dimension(Dimension::new(glue)), "depth" => zero());
  Digested::from(Tbox::new(pin!(""), None, None, Tokens!(), props))
}

/// The rows of one `\halign` that stand below each other on a vertical list again, taken off it and put back, are one
/// alignment (tex.web §812: its rows are items of the list like any other).
pub fn join_rows(items: Vec<Digested>) -> Vec<Digested> {
  let piece = |item: &Digested| -> Option<Digested> {
    let alignment = match item.data() {
      DigestedData::Whatsit(whatsit) => {
        match whatsit.try_borrow().ok()?.properties.get("alignment") {
          Some(Stored::Digested(alignment)) => alignment.clone(),
          _ => return None,
        }
      },
      _ => return None,
    };
    let is_piece = alignment
      .alignment_cell()
      .and_then(|cell| cell.try_borrow().ok())
      .is_some_and(|alignment| alignment.is_piece && !alignment.is_valign);
    is_piece.then_some(alignment)
  };
  if items.iter().filter_map(piece).nth(1).is_none() {
    return items;
  }
  let mut joined: Vec<Digested> = Vec::with_capacity(items.len());
  // the place in `joined` of the piece above, its rows so far, and whether it is more than that piece
  let mut above: Option<(usize, Alignment, bool)> = None;
  let close = |joined: &mut Vec<Digested>, above: Option<(usize, Alignment, bool)>| {
    if let Some((at, mut alignment, true)) = above {
      alignment.set_as_piece();
      let head = match joined[at].data() {
        DigestedData::Whatsit(whatsit) => {
          let mut head = whatsit.borrow().clone();
          head.properties.remove(TAKEN_AS_BOX);
          head.set_property("mode", Stored::from("internal_vertical"));
          with_alignment(&head, alignment)
        },
        _ => return,
      };
      joined[at] = head;
    }
  };
  for item in items {
    if let Some(alignment) = piece(&item)
      && let Some(alignment) = alignment.alignment_cell()
    {
      let alignment = alignment.borrow();
      match &mut above {
        // (its containers are made for each alignment: the pieces share them)
        Some((at, rows, more)) if Rc::ptr_eq(&rows.open_container, &alignment.open_container) => {
          rows.append(&alignment);
          *more = true;
          let start = *at + 1;
          let between = joined.split_off(start);
          let marks = between.into_iter();
          joined.extend(marks.filter(|item| !item.get_property_bool(INTERLINE_GLUE)));
          continue;
        },
        _ => {
          close(&mut joined, above.take());
          above = Some((joined.len(), alignment.clone(), false));
        },
      }
    } else if !(is_list_tail_transparent(&item) || item.get_property_bool(INTERLINE_GLUE)) {
      close(&mut joined, above.take());
    }
    joined.push(item);
  }
  close(&mut joined, above.take());
  joined
}
