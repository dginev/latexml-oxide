//! The end of a cell in a LaTeX table: `\lx@column@trimright`, which stands for the `\unskip` before the column's own
//! `\hfil` (latex.ltx:16664-16676, array.sty:97-101).

use crate::prelude::*;

/// Removes the space at the end of the cell: its spaces and, in text, the one glue `\unskip` finds as the cell's last
/// item (tex.web §1105). A kern (`\,`), an `\hspace*`, a fill or a box after the glue (`\strut`, `\label`) keeps it; a
/// brace and a cell's colour are no items to TeX. The column space before an empty cell stays (latex.ltx guards it with
/// `\hskip1sp`), and so do the fills and the empty boxes passed on the way (Perl TeX_Tables.pool.ltxml:731-754, which
/// keeps every glue).
pub fn trim_cell_end() -> Result<()> {
  let mut passed = Vec::new();
  let mut may_unskip = !lookup_bool_sym(pin!("IN_MATH"));
  while let Some(item) = pop_box_list() {
    let has = |property| item.get_property_bool(property);
    let fill = has("isFill");
    if fill || has("alignmentSkippable") {
      may_unskip &= !(fill || has("alignmentPreserve") || has("invisible"));
      passed.push(item);
    } else if !item.is_empty()? {
      push_box_list(item);
      break;
    } else if matches!(item.data(), DigestedData::List(_)) {
      extend_box_list(item.unlist());
    } else if has("isSpace") {
      if !(may_unskip && has("isSkip")) {
        push_box_list(item);
        break;
      }
      may_unskip = false;
    } else {
      may_unskip &= has("isEmpty");
      passed.push(item);
    }
  }
  extend_box_list(passed.into_iter().rev());
  Ok(())
}
