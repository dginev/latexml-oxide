//! The cells of the author line itself: LaTeX sets `\@author` in a one-column `tabular`, where `\multicolumn{1}{c}{Univ A}` is
//! right. LaTeXML's own step digests each item apart, outside that table, where its `\omit` has nothing to leave out (2301.10034,
//! 2309.15098, 2411.09009, 2509.23203, 2603.14463, 2609.37287, 2609.33667, 2609.37590, 2410.20315).

use latexml_core::stomach::with_box_list_mut_vec;

use super::{
  content::{Field, arguments_end},
  emit::leading_spaces,
  *,
};

/// Says that the next `\omit` of the item begins a cell ([`begin_cell`]); one for each.
const CELL: &str = "\\lx@fm@cell";
/// `\omit` in a cell, TeX's own, where it is kept meanwhile, and the engine's `\multicolumn`.
const CELL_OMIT: &str = "\\lx@fm@cell@omit";
pub(in crate::base_utilities::frontmatter::observer) const OMIT: &str = "\\omit";
const SAVED_OMIT: &str = "\\lx@fm@saved@omit";
const MULTICOLUMN: &str = "\\lx@alignment@multicolumn";
/// Ends the cell's print: its column's fills go ([`end_cell`]).
pub(super) const CELL_ENDED: &str = "\\lx@fm@cell@end";

/// A cell of the author line: a command at a row's start (`FieldFrames::omits`) whose expansion runs `\omit` first, `\multicolumn`, a `\let` copy or a
/// paper's macro.
pub(super) struct Cell {
  /// the command's index
  pub at:  usize,
  /// past its arguments, where they can be told
  pub end: Option<usize>,
  /// how many `\omit`s it runs
  omits:   usize,
  /// the braces of its last argument, the cell's text
  braces:  Option<(usize, usize)>,
}

impl Cell {
  /// The tokens before the command in an item.
  pub(super) fn begun(&self) -> impl Iterator<Item = Token> {
    std::iter::repeat_n(T_CS!(CELL), self.omits)
  }

  /// Its braces where `index` is between them.
  fn holds(&self, index: usize) -> Option<(usize, usize)> {
    self
      .braces
      .filter(|&(open, close)| open < index && index <= close)
  }
}

/// The start of a part of a cell (its cell's opening again), the run, and whether it ends inside a cell, whose brace is missing.
type CellParts = (Vec<Token>, usize, usize, bool);

impl Field<'_> {
  /// The author line's cells, in order; none in nearly every block.
  pub(super) fn cells(&self) -> Vec<Cell> {
    let mut cells: Vec<Cell> = Vec::new();
    for &pos in &self.frames.omits {
      let Some(at) = (usize::from(pos).checked_sub(self.base)).filter(|&at| at < self.tokens.len())
      else {
        continue;
      };
      if let Some(cell) = cells.iter_mut().find(|cell| cell.at == at) {
        cell.omits += 1;
      } else if !looks_for_an_option(&self.tokens[at]) {
        let end = self.call_end(at);
        cells.push(Cell {
          at,
          end,
          omits: 1,
          braces: end.and_then(|end| self.last_group(at, end)),
        });
      }
    }
    cells
  }

  /// Where the call at `at` ends: `\multicolumn`'s three arguments, or the ones a macro's meaning reads.
  fn call_end(&self, at: usize) -> Option<usize> {
    let tokens = self.tokens;
    if !tokens[at].defined_as(&T_CS!(MULTICOLUMN)) {
      return match arguments_end(tokens, at, false) {
        Some(end) => end,
        None => lookup_definition(&tokens[at])
          .ok()
          .flatten()
          .filter(|meaning| meaning.get_num_args() == 0)
          .map(|_| at + 1),
      };
    }
    let mut end = at + 1;
    for _ in 0..3 {
      end += leading_spaces(tokens.get(end..)?);
      end = match tokens.get(end)?.group_step() {
        1 => skip_group(tokens, end),
        0 => end + 1,
        _ => return None,
      };
    }
    Some(end)
  }

  /// The braces of the group the call `at..end` ends with.
  fn last_group(&self, at: usize, end: usize) -> Option<(usize, usize)> {
    let close = end.checked_sub(1).filter(|&close| close > at)?;
    (self.tokens.get(close)?.group_step() < 0).then_some(())?;
    Some((*self.open_groups(at, close).last()?, close))
  }

  /// `end`, past the cell it ends in the arguments of, before the cell's text: what the column prints after that text, a fill or
  /// `@{--}`, stands at the command (`\multicolumn{1}{c}{Univ A}\thanks{…}`). `None` where a note stands in the text, an item of
  /// its own.
  pub(super) fn past_cell_arguments(
    &self,
    cells: &[Cell],
    start: usize,
    end: usize,
  ) -> Option<usize> {
    let cut = cells.iter().find_map(|cell| {
      let (open, close) = cell.braces?;
      (start <= cell.at && cell.at < end && end <= open).then_some((open, close))
    });
    let Some((open, close)) = cut else {
      return Some(end);
    };
    (split_mark_notes(&self.tokens[open..close]).is_none()).then_some(close + 1)
  }

  /// The run `start..end` where it starts or ends inside one of `cells`: that part of a cell is set in the cell again, its opening
  /// before it or its brace after it, each part balanced by itself. `None` where no cell says why the run is no balanced one.
  pub(super) fn parts_of_cells(
    &self,
    cells: &[Cell],
    start: usize,
    end: usize,
    floor: usize,
  ) -> Option<CellParts> {
    let (mut lead, mut from, mut rest) = (Vec::new(), start, start);
    if let Some((cell, (open, close))) = cells
      .iter()
      .find_map(|cell| Some((cell, cell.holds(start)?)))
      && close < end
    {
      let (inner, end) = self.balanced(start, close, floor)?;
      (inner > open && end == close).then_some(())?;
      lead.extend(cell.begun());
      lead.extend_from_slice(&self.tokens[cell.at..=open]);
      (from, rest) = (inner, close + 1);
    }
    let last = cells
      .iter()
      .filter(|cell| rest <= cell.at)
      .find_map(|cell| Some((cell.at, cell.holds(end)?)));
    let Some((at, (open, _))) = last else {
      (!lead.is_empty()).then_some(())?;
      let (next, end) = self.balanced(rest, end, rest)?;
      return (next == rest).then_some((lead, from, end, false));
    };
    (rest == at || self.balanced(rest, at, rest)? == (rest, at)).then_some(())?;
    let (inner, end) = self.balanced(open + 1, end, open + 1)?;
    (inner == open + 1).then_some((lead, from, end, true))
  }
}

/// Whether the macro `t` has an optional argument: LaTeX looks for its `[` with `\futurelet` (latex.ltx `\@ifnextchar`), which
/// TeX does not expand, so the cell has begun and its `\omit` is misplaced.
fn looks_for_an_option(t: &Token) -> bool {
  let definition = lookup_definition(t).ok().flatten();
  definition.is_some_and(|definition| {
    definition.get_parameters().is_some_and(|parameters| {
      (parameters.get_parameters().iter()).any(|p| p.name == pin!("Optional"))
    })
  })
}

/// What the cells of the item being digested need, in its own group: the `\omit`s still expected, and where the cell's boxes start.
const EXPECTED: &str = "lx_fm_cell_omits";
const BEGINS_AT: &str = "lx_fm_cell_boxes";

/// The commands an item's cells are written with.
pub(in crate::base_utilities::frontmatter::observer) fn load() -> Result<()> {
  for (name, run) in [
    (CELL, begin_cell as fn()),
    (CELL_OMIT, omit_in_cell),
    (CELL_ENDED, end_cell),
  ] {
    let body = PrimitiveBody::Closure(Rc::new(move |_args: Vec<ArgWrap>| {
      run();
      Ok(Vec::new())
    }));
    def_primitive(T_CS!(name), None, Some(body), PrimitiveOptions::default())?;
  }
  Ok(())
}

/// `\omit` is the cell's once, where no alignment is read.
fn begin_cell() {
  if lookup_alignment().is_some() {
    return;
  }
  let expected = lookup_int(EXPECTED);
  if expected == 0 {
    let_i(&T_CS!(SAVED_OMIT), &T_CS!(OMIT), None);
    let_i(&T_CS!(OMIT), &T_CS!(CELL_OMIT), None);
  }
  assign_value(EXPECTED, Stored::Int(expected + 1), None);
  let boxes = with_box_list_mut_vec(|list| list.len());
  assign_value(BEGINS_AT, Stored::Int(boxes as i64), None);
}

/// The `\omit` of a cell ([`begin_cell`]): nothing to leave out; the last one expected gives `\omit` its meaning back.
fn omit_in_cell() {
  let expected = lookup_int(EXPECTED);
  assign_value(EXPECTED, Stored::Int((expected - 1).max(0)), None);
  if expected <= 1 {
    let_i(&T_CS!(OMIT), &T_CS!(SAVED_OMIT), None);
  }
}

/// The column's fills around the cell's text place it in the column, which an item has none of: they go.
fn end_cell() {
  let Ok(from) = usize::try_from(lookup_int(BEGINS_AT)) else {
    return;
  };
  if lookup_alignment().is_some() {
    return;
  }
  with_box_list_mut_vec(|list| {
    let fill = |item: &Digested| item.get_property_bool("isFill");
    while list.len() > from && list.last().is_some_and(fill) {
      list.pop();
    }
    while list.get(from).is_some_and(fill) {
      list.remove(from);
    }
  });
}
