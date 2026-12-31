//! colortab.tex (Timothy Van Zandt): colours behind the cells of a table. No Perl binding; line numbers are v1.0's.
//! TeX measures the rows and lays rules under them, by the preamble `\coloralign` keeps or LaTeX's `\@preamble` (:53-108);
//! here a colour row gives each column the background colortbl's `\cellcolor` gives a cell, in the rows it is for.
//! The file is not read raw: all it holds is this user layer. Witnesses math0310457, 2001.03239.
use std::collections::VecDeque;

use latexml_core::common::color::{BLACK, Color};
use latexml_package::prelude::*;

/// The alignment property that holds the colours of its columns now: a font with a background each, or none.
const COLUMNS: &str = "colortab_columns";
/// The alignment property that holds the last row they are for, once it is known.
const LAST_ROW: &str = "colortab_last_row";
/// The value a cell of the colour row leaves its colour in, and the one that keeps the colour `\AC` changes.
const INK: &str = "colortab_ink";
const KEPT: &str = "colortab_kept";
/// No colour a command gives: the ink a cell of the colour row starts with, so that one that sets none is told.
const UNSET: Color = Color::Rgb(-1.0, -1.0, -1.0);

LoadDefinitions!({
  // :28, :41. `\ECC` and the first `\\` or `\cr` are delimiters and no commands (:103, :108).
  RawTeX!(
    r"\ifx\PSTricksLoaded\endinput\else\input pstricks.tex\relax\fi
\let\ColortabLoaded\endinput
\newif\ifcolortab \colortabtrue
\let\coloralign\halign
\def\CC#1\cr#2\ECC{\lx@colortab@row{#1}#2\lx@colortab@end}
\def\LCC#1\\#2\ECC{\lx@colortab@row{#1}#2\lx@colortab@end}
\def\lx@colortab@end{\lx@hidden@noalign{\lx@colortab@last}}
\def\lx@colortab@row#1{\ifcolortab\lx@hidden@noalign{\lx@colortab@columns{#1}}\fi}"
  );
  // :120-121 keep `\@preamble`, which our tables do not have.
  RawTeX!(r"\def\SP{}\def\RP{}");
  // :124-200, longtable: `\LColors` holds until the next; `!{\LC}` before a column places its rule, here the cell's own.
  RawTeX!(
    r"\def\LColors#1\\{\lx@colortab@row{#1}}
\def\LC{}\def\LCi{}\def\LCii{}\def\LCiii{}\def\LCz#1#2{}"
  );
  // :112-118, a PSTricks colour by its name, on until the end of it: the text of the cell, or the lines between rows.
  RawTeX!(
    r"\def\AC#1{\lx@colortab@keep\color{#1}}
\def\NAC#1{\lx@hidden@noalign{\lx@colortab@lines{\color{#1}}}}
\def\ENAC{\lx@hidden@noalign{\lx@colortab@lines{}}}"
  );
  DefPrimitive!("\\lx@colortab@keep", {
    if lookup_value(KEPT).is_none() {
      assign_value(KEPT, Stored::Font(lookup_font().unwrap_or_default()), None);
    }
  });
  DefPrimitive!("\\EAC", {
    if let Some(Stored::Font(font)) = lookup_value(KEPT) {
      let color = font.color.unwrap_or(BLACK);
      merge_font(fontmap!(color => color));
      assign_value(KEPT, Stored::None, None);
    }
  });
  DefPrimitive!("\\lx@colortab@lines{}", sub[(color)] {
    let color = ink(color.unlist())?.map(|color| Stored::String(pin(color.to_attribute())));
    assign_value(alignment::RULE_COLOR, color, Some(Scope::Global));
  });

  DefPrimitive!("\\lx@colortab@columns{}", sub[(row)] {
    let mut columns = VecDeque::new();
    for cell in split_at_tabs(row.unlist()) {
      columns.push_back(match ink(cell)? {
        Some(bg) => Stored::Font(Rc::new(Font { bg: Some(bg), ..Font::default() })),
        None => Stored::None,
      });
    }
    alignment::with_current_alignment(|alignment| {
      let properties = alignment.get_properties_mut();
      properties.insert(COLUMNS, Stored::VecDequeStored(columns));
      properties.remove(LAST_ROW);
    });
  });
  // The rows may end within one, `a & \ECC \\` (math0310457): it keeps its colours to its end.
  DefPrimitive!("\\lx@colortab@last", {
    alignment::with_current_alignment(|alignment| {
      if alignment.is_in_row() {
        let row = alignment.current_row_number() as i64;
        alignment
          .get_properties_mut()
          .insert(LAST_ROW, Stored::Int(row));
      } else {
        alignment.get_properties_mut().remove(COLUMNS);
      }
    });
  });
  DefPrimitive!("\\lx@colortab@unset", {
    merge_font(fontmap!(color => UNSET));
  });
  DefPrimitive!("\\lx@colortab@read", {
    assign_value(
      INK,
      Stored::Font(lookup_font().unwrap_or_default()),
      Some(Scope::Global),
    );
  });

  let (cell_start, paint) = (
    T_CS!("\\lx@alignment@column@before"),
    Tokens!(T_CS!("\\lx@colortab@cell")),
  );
  AddToMacro!(cell_start, paint);
  DefPrimitive!("\\lx@colortab@cell", {
    let mut color = None;
    alignment::with_current_alignment(|alignment| {
      let (row, column) = (
        alignment.current_row_number() as i64,
        alignment.cell_start_column(),
      );
      if let Some(Stored::Int(last)) = alignment.get_properties_mut().get(LAST_ROW)
        && row > *last
      {
        alignment.get_properties_mut().remove(COLUMNS);
      }
      if let Some(Stored::VecDequeStored(columns)) = alignment.get_properties_mut().get(COLUMNS)
        && let Some(Stored::Font(font)) = columns.get(column)
      {
        color = font.get_background().copied();
      }
      if let Some(color) = color {
        alignment.set_cell_color(color.to_attribute());
      }
    });
    if let Some(color) = color {
      merge_font(fontmap!(bg => color));
    }
  });
});

/// The cells of a colour row.
fn split_at_tabs(row: Vec<Token>) -> Vec<Vec<Token>> {
  let mut cells = vec![Vec::new()];
  let mut depth = 0;
  for token in row {
    match token.get_catcode() {
      Catcode::ALIGN if depth == 0 => {
        cells.push(Vec::new());
        continue;
      },
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth -= 1,
      _ => {},
    }
    if let Some(cell) = cells.last_mut() {
      cell.push(token);
    }
  }
  cells
}

/// The colour of the rule TeX sets by `commands`, `{\ignorespaces<commands>{\leaders\hrule…}}` (:87): `\gray` or a
/// `\gray{…}` of one argument. `None` where they set no colour.
fn ink(commands: Vec<Token>) -> Result<Option<Color>> {
  if commands.iter().all(|t| t.get_catcode() == Catcode::SPACE) {
    return Ok(None);
  }
  let mut rule = vec![
    T_CS!("\\hbox"),
    T_BEGIN!(),
    T_CS!("\\lx@colortab@unset"),
    T_CS!("\\ignorespaces"),
  ];
  rule.extend(commands);
  rule.extend([T_BEGIN!(), T_CS!("\\lx@colortab@read"), T_END!(), T_END!()]);
  digest(Tokens::new(rule))?;
  let ink = match lookup_value(INK) {
    Some(Stored::Font(font)) => font.color.filter(|color| *color != UNSET),
    _ => None,
  };
  assign_value(INK, Stored::None, Some(Scope::Global));
  Ok(ink)
}
