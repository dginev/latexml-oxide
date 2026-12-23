//! The space between two columns of a table in text, as the page shows it: a cell's padding is the column space of 6pt,
//! `ltx_nopad_l` and `ltx_nopad_r` take it away (Perl Alignment.pm:332-347).

use std::collections::VecDeque;

use super::template::Row;
use crate::{BoxOps, common::numeric_ops::NumericOps, digested::Digested};

/// 0.2em at 10pt: a side with less has no padding.
pub(super) const PADDED: i64 = 131_072;
/// 1.5em at 10pt: a space from here on is shown beside the padding.
pub(super) const SHOWN: i64 = 983_040;
/// The same for a space that stands alone, after an `@{…}`: less the 6pt of the padding it does without.
pub(super) const SHOWN_ALONE: i64 = SHOWN - 6 * 65_536;

/// The width of a cell's space on one side, if it has any.
pub(super) fn space_width(spaces: &Option<Digested>) -> Option<i64> {
  let width = spaces.as_ref()?.get_width(None).ok().flatten()?;
  Some(width.value_of())
}

/// For each column the widest space at the end of the one before it, in any row: a `\multicolumn` that leaves the `@{…}`
/// out of one row must not set that row's cell apart from the others.
pub(super) fn space_before_columns(rows: &VecDeque<Row>) -> Vec<i64> {
  let mut spaces = Vec::new();
  for row in rows {
    for (column, cell) in row.get_columns().iter().enumerate() {
      if let Some(space) = space_width(&cell.rspaces).filter(|_| !cell.skipped) {
        let next = column + cell.colspan.unwrap_or(1).max(1);
        if spaces.len() <= next {
          spaces.resize(next + 1, 0);
        }
        spaces[next] = space.max(spaces[next]);
      }
    }
  }
  spaces
}
