//! Support for tabular/array environments
use std::{
  collections::VecDeque,
  fmt::{self, Debug, Display},
};

use rustc_hash::FxHashMap as HashMap;

use super::cell::Cell;
use crate::{
  Digested,
  binding::def::dialect::is_defined,
  common::dimension::Dimension,
  state::Stored,
  token::{Catcode, Token},
  tokens::Tokens,
};

// ??
pub type Row = Template;
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Align {
  #[default]
  Left,
  Center,
  Right,
  Justify,
  /// Perl: align => 'char:X' — decimal-aligned column (dcolumn.sty)
  Char(String),
}
impl Align {
  pub fn char_code(&self) -> char {
    match self {
      Align::Right => 'r',
      Align::Left => 'l',
      Align::Center => 'c',
      Align::Justify => 'p',
      Align::Char(_) => 'c', // fallback for sizing
    }
  }
  pub fn name(&self) -> String {
    match self {
      Align::Right => "right".to_string(),
      Align::Left => "left".to_string(),
      Align::Center => "center".to_string(),
      Align::Justify => "justify".to_string(),
      Align::Char(ch) => format!("char:{ch}"),
    }
  }
}
impl From<char> for Align {
  fn from(c: char) -> Align {
    match c {
      'l' => Align::Left,
      'r' => Align::Right,
      'c' => Align::Center,
      'p' => Align::Justify,
      _ => Align::default(), // fallback
    }
  }
}

/// Two axes of tabular orientation
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Axis {
  Column,
  Row,
}
impl Axis {
  /// The string name of a tabular axis
  pub fn name(&self) -> &'static str {
    match self {
      Axis::Column => "column",
      Axis::Row => "row",
    }
  }
  /// Maybe these may have been better named as "horizontal_group" and "vertical_group" in latexml?
  pub fn marker_name(&self) -> &'static str {
    match self {
      Axis::Column => "row",
      Axis::Row => "column",
    }
  }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum ColumnSpec {
  Integer,   // 'i'
  Empty,     // '_'
  Unknown,   // '?'
  Text,      // 't'
  MultiText, // 'tt' — multiple text elements (e.g. colorbox + text)
  Math,      // 'm'
  /// Math *and* Text, alternating
  MathAltText, // 'mx'
  D,         // 'd'
  Graphics,  // 'g'
}
impl ColumnSpec {
  /// The cell comparator.
  pub fn difference_heuristic(&self, other: &ColumnSpec) -> f64 {
    use ColumnSpec::*;
    match self {
      Empty => match other {
        Empty => 0.0,
        Math => 0.05,
        Integer => 0.05,
        Text => 0.05,
        Unknown => 0.05,
        MathAltText => 0.05,
        _ => 0.75,
      },
      Math => match other {
        Empty => 0.05,
        Math => 0.0,
        Integer => 0.1,
        MathAltText => 0.2,
        _ => 0.75,
      },
      Integer => match other {
        Empty => 0.05,
        Math => 0.1,
        Integer => 0.0,
        MathAltText => 0.2,
        _ => 0.75,
      },
      Text => match other {
        Empty => 0.05,
        Text => 0.0,
        MathAltText => 0.2,
        _ => 0.75, // includes MultiText — Perl fallthrough 0.75
      },
      MultiText => match other {
        Empty => 0.05,
        MultiText => 0.0,
        MathAltText => 0.2,
        _ => 0.75, // Perl: "tt" not in diff table → 0.75 fallthrough
      },
      Unknown => match other {
        Empty => 0.05,
        Unknown => 0.0,
        MathAltText => 0.2,
        _ => 0.75,
      },
      MathAltText => match other {
        Empty => 0.05,
        Math => 0.2,
        Integer => 0.2,
        Text => 0.2,
        Unknown => 0.2,
        MathAltText => 0.0,
        _ => 0.75,
      },
      D => match other {
        D => 0.0,
        _ => 0.75,
      },
      Graphics => match other {
        Graphics => 0.0,
        _ => 0.75,
      },
    }
  }
}
impl Display for ColumnSpec {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      ColumnSpec::Integer => write!(f, "i"),
      ColumnSpec::Empty => write!(f, "_"),
      ColumnSpec::Unknown => write!(f, "?"),
      ColumnSpec::Text => write!(f, "t"),
      ColumnSpec::MultiText => write!(f, "tt"),
      ColumnSpec::Math => write!(f, "m"),
      ColumnSpec::MathAltText => write!(f, "mx"),
      ColumnSpec::D => write!(f, "d"),
      ColumnSpec::Graphics => write!(f, "g"),
    }
  }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum BorderSpec {
  Top,
  Bottom,
  Left,
  Right,
}
impl BorderSpec {
  /// The side a `border` letter names (Alignment.pm's `t`, `b`, `l`, `r`, upper case alike).
  pub fn of_letter(c: char) -> Option<BorderSpec> {
    match c {
      't' | 'T' => Some(BorderSpec::Top),
      'b' | 'B' => Some(BorderSpec::Bottom),
      'l' | 'L' => Some(BorderSpec::Left),
      'r' | 'R' => Some(BorderSpec::Right),
      _ => None,
    }
  }
}

/// The last item of the preamble read so far, which decides where the next one puts the column space: latex.ltx's
/// `\@lastchclass` (latex.ltx:16632-16700 `\@mkpream`, `\@tabclassz`, `\@classi`; array.sty:123-131, :385-414).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum LastItem {
  #[default]
  Start,
  Column,
  /// A `|`, `!{…}` or another package's rule
  Rule,
  /// An `@{…}`
  At,
}

/// Puts array.sty's `\d@llarbegin…\d@llarend` group (array.sty:146-152, :189-191, :422, :464-474) around `>{…}`, cell and
/// `<{…}`: within the column type's fills, or in the paragraph box it leaves open, whose paragraph ends first (`\@endpbox`'s
/// `\color@endgroup`). A cell may end it by `\aftergroup\endgroup` (2412.05244), a `>{\lrbox0}l<{\endlrbox}` too (2106.01404).
fn group_cell(col: &mut Cell) {
  let mut before = col.before.take().unwrap_or_default().unlist();
  let mut after = col.after.take().unwrap_or_default().unlist();
  let boxed = after
    .first()
    .is_some_and(|t| t.get_catcode() == Catcode::END);
  let (open, close) = if boxed {
    (before.len(), 0)
  } else {
    let not_fill = |t: &Token| !super::is_fill(t);
    (
      before.iter().position(not_fill).unwrap_or(before.len()),
      after.iter().rposition(not_fill).map_or(0, |last| last + 1),
    )
  };
  before.insert(open, T_CS!("\\begingroup"));
  after.insert(close, T_CS!("\\endgroup"));
  if boxed {
    after.insert(close, T_CS!("\\lx@alignment@cell@endgraf"));
  }
  // array.sty:101, :110 `\relax`: what a macro at the cell's end takes for a missing argument (`\diagbox &`: 2206.09548,
  // 2303.09381, 1711.06680), not the `\endgroup`
  after.insert(close, T_CS!("\\relax"));
  col.before = Some(Tokens::new(before));
  col.after = Some(Tokens::new(after));
}

#[derive(Debug, Clone, Default)]
pub struct TemplateConfig {
  pub repeating:     Option<bool>,
  pub pseudorow:     Option<bool>,
  pub non_repeating: usize,
  pub repeated:      Vec<Cell>,
  pub reversion:     Option<Tokens>,
  pub columns:       Option<Vec<Cell>>,
  pub tokens:        Option<Vec<Token>>,
  pub save_before:   Option<VecDeque<Token>>,
  pub save_between:  Option<VecDeque<Token>>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Template {
  repeating:         bool,
  pseudorow:         bool,
  non_repeating:     usize,
  repeated:          Vec<Cell>,
  reversion:         Option<Tokens>,
  columns:           Vec<Cell>,
  pub tokens:        Vec<Token>,
  padding:           Option<Dimension>,
  /// The skips after the row that [`super::Alignment::add_row_skip`] notes.
  pub skips_after:   Vec<Dimension>,
  /// The row is a `\hline` ([`super::Alignment::note_hline`]).
  pub hline:         bool,
  /// The row's template strut is `\omit`ted ([`super::Alignment::omit_row_strut`]).
  pub no_strut:      bool,
  /// The row's colour (`\rowcolor`), and its colour of a striped table (`\rowcolors`), which gives way to it.
  pub color:         Option<String>,
  pub stripe:        Option<String>,
  /// The row's cells hold nothing: it stands for its colours (`is_painted`).
  pub only_painted:  bool,
  pub before:        VecDeque<Digested>,
  pub after:         VecDeque<Digested>,
  save_before:       VecDeque<Token>,
  save_between:      VecDeque<Token>,
  last_item:         LastItem,
  pub cached_width:  Option<Dimension>,
  pub cached_height: Option<Dimension>,
  pub cached_depth:  Option<Dimension>,
  pub x:             Option<Dimension>,
  pub y:             Option<Dimension>,
  /// Per-row properties (e.g. xml:id, tags) set during digestion
  /// and consumed during construction. Perl: $$row{id}, $$row{tags}.
  /// Uses Stored to preserve typed values (esp. Digested for tags).
  pub properties:    HashMap<String, Stored>,
}

impl Display for Template {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "Alignment[]",) }
}
impl Template {
  pub fn new(config: TemplateConfig) -> Self {
    let repeating = config.repeating.unwrap_or(false) || !config.repeated.is_empty();
    let pseudorow = config.pseudorow.unwrap_or(false);
    let mut columns = config.columns.unwrap_or_default();
    let mut repeated = config.repeated;
    let non_repeating = columns.len();
    let save_before = config.save_before.unwrap_or_default();
    let save_between = config.save_between.unwrap_or_default(); // `between` comes before `before`!
    for column in columns.iter_mut() {
      column.empty = true;
    }
    for v in repeated.iter_mut() {
      v.empty = true;
    }

    Template {
      columns,
      pseudorow,
      repeating,
      repeated,
      non_repeating,
      save_before,
      save_between,
      last_item: LastItem::Start,
      before: VecDeque::new(),
      after: VecDeque::new(),
      padding: None,
      skips_after: Vec::new(),
      hline: false,
      no_strut: false,
      color: None,
      stripe: None,
      only_painted: false,
      cached_width: None,
      cached_height: None,
      cached_depth: None,
      x: None,
      y: None,
      reversion: config.reversion,
      tokens: config.tokens.unwrap_or_default(),
      properties: rustc_hash::FxHashMap::default(),
    }
  }
  pub fn set_reversion(&mut self, tks: Tokens) { self.reversion = Some(tks); }
  pub fn set_repeating(&mut self) { self.repeating = true; }
  /// Repeats `cell` past the template's own columns, as a preamble whose repeating part (tex.web §793: what follows
  /// `&&`) is that one column: a row may hold more cells than the template has columns, and those get `cell`.
  pub fn repeat_past_columns(&mut self, cell: Cell) {
    self.repeating = true;
    self.non_repeating = self.columns.len();
    self.repeated = vec![Cell { empty: true, ..cell }];
  }
  pub fn set_padding(&mut self, d: Dimension) { self.padding = Some(d); }
  pub fn get_padding(&self) -> Option<&Dimension> { self.padding.as_ref() }

  /// Perl Template.pm L76-80: disableIntercolumn. `@{…}` takes the place of the column space on both its sides, before
  /// the first column too, where Perl's does nothing (KNOWN_PERL_ERRORS #1591); a rule after it brings the space back.
  pub fn disable_intercolumn(&mut self) { self.last_item = LastItem::At; }

  /// The column added last (Perl's `current_column`).
  fn current_column_mut(&mut self) -> Option<&mut Cell> {
    if self.repeating {
      self.repeated.last_mut()
    } else {
      self.columns.last_mut()
    }
  }

  /// The column space after the last column, if the preamble's last item is one.
  fn close_column(&mut self) {
    if self.last_item == LastItem::Column
      && let Some(column) = self.current_column_mut()
    {
      let mut after = column.after.take().unwrap_or_default().unlist();
      after.push(T_CS!("\\lx@intercol"));
      column.after = Some(Tokens::new(after));
      column.has_intercol_after = true;
    }
  }

  /// Perl Template.pm L113-118: finish
  pub fn finish(&mut self) { self.close_column(); }

  /// Whether a `>{…}` prefix waits for the next column (`add_column` puts it after that column's own `before`,
  /// followed by `\ignorespaces`).
  pub fn has_pending_prefix(&self) -> bool { !self.save_before.is_empty() }

  // These add material before & after the current column
  pub fn add_before_column(&mut self, mut new: VecDeque<Token>) {
    let current_sb = self.save_before.drain(..);
    new.extend(current_sb);
    self.save_before = new; // NOTE: goes all the way to front!
  }
  // NOTE: \lx@column@trimright should ONLY be added to LaTeX tabular style templates!!!!
  // NOT \halign style templates!
  pub fn add_after_column(&mut self, new: Vec<Token>) {
    if let Some(current_column) = self.columns.last_mut() {
      let current_after = current_column.after.take().unwrap_or_default().unlist();
      let own = current_column.suffix_at.unwrap_or(0);
      current_column.suffix_at = Some(1 + new.len() + own);
      current_column.after = Some(Tokens!(T_CS!("\\lx@column@trimright"), new, current_after));
    }
  }

  // Perl Template.pm L65-74: addBetweenColumn
  pub fn add_between_column(&mut self, tokens: Vec<Token>) {
    self.close_column();
    self.last_item = LastItem::Rule;
    if let Some(column) = self.current_column_mut() {
      let mut after = column.after.take().unwrap_or_default().unlist();
      after.extend(tokens);
      column.after = Some(Tokens::new(after));
    } else {
      self.save_between.extend(tokens);
    }
  }

  // Perl Template.pm L82-110: addColumn
  pub fn add_column(&mut self, mut col: Cell) {
    self.close_column();
    // Perl L88-95: build before from save_between + \lx@intercol + properties before + save_before
    let mut before = Vec::new();
    if !self.save_between.is_empty() {
      before.extend(self.save_between.clone());
    }
    let has_intercol_before = self.last_item != LastItem::At;
    if has_intercol_before {
      before.push(T_CS!("\\lx@intercol"));
    }
    self.last_item = LastItem::Column;

    // array.sty defines `\d@llarbegin` (:279); the kernel's template has a brace pair, the cell's own frame here
    if is_defined("\\d@llarbegin") {
      group_cell(&mut col);
    }
    if let Some(prop_before) = col.before {
      before.extend(prop_before.unlist());
    }
    let prefix_at = before.len();
    if !self.save_before.is_empty() {
      before.extend(self.save_before.clone());
      // array.sty's `\insert@column` (array.sty:97-101): the `>{…}` tokens, then `\ignorespaces`, then the cell, so a
      // `>{\form}` whose `\form` takes an argument takes the `\ignorespaces`, not the cell's first token (2504.02110:
      // `\form{\mbox}{x}` left the `x` and an `&` astray).
      before.push(T_CS!("\\ignorespaces"));
    }
    col.before = if !before.is_empty() {
      Some(Tokens::new(before))
    } else {
      None
    };
    col.prefix_at = Some(prefix_at);
    col.has_intercol_before = has_intercol_before;
    let mut after = vec![T_CS!("\\lx@column@trimright")];
    if let Some(prop_after) = col.after {
      after.extend(prop_after.unlist());
    }
    // the type's own after tokens (its fills, a paragraph column's box end) follow the group (`Cell::suffix_at`)
    col.suffix_at = Some(1);
    col.after = if after.is_empty() {
      None
    } else {
      Some(Tokens::new(after))
    };
    col.empty = true;
    self.save_between = VecDeque::new();
    self.save_before = VecDeque::new();

    if self.repeating {
      self.non_repeating = self.columns.len();
      self.repeated.push(col);
    } else {
      self.columns.push(col);
    }
  }

  pub fn get_column_mut(&mut self, n: usize) -> Option<&mut Cell> {
    let all_columns = self.columns.len();
    if (n > all_columns) && self.repeating {
      let rep = &self.repeated;
      let m = rep.len();
      if m > 0 {
        for i in all_columns..n {
          let dup = rep[(i - self.non_repeating) % m].clone();
          self.columns.push(dup);
        }
      }
    }
    if n > 0 {
      self.columns.get_mut(n - 1)
    } else {
      None
    }
  }

  /// [`Self::get_column_mut`]'s column `n` (1-based), read-only: a repeated column not made yet is the cell it
  /// would be copied from.
  pub fn get_column(&self, n: usize) -> Option<&Cell> {
    let i = n.checked_sub(1)?;
    self.columns.get(i).or_else(|| {
      let m = self.repeated.len();
      (self.repeating && m > 0)
        .then(|| i.checked_sub(self.non_repeating))
        .flatten()
        .map(|k| &self.repeated[k % m])
    })
  }
  pub fn get_columns(&self) -> &[Cell] { &self.columns }
  pub fn get_columns_mut(&mut self) -> &mut Vec<Cell> { &mut self.columns }
  pub fn get_repeated_mut(&mut self) -> &mut Vec<Cell> { &mut self.repeated }
  pub fn set_pseudo(&mut self) { self.pseudorow = true; }
  pub fn unset_pseudo(&mut self) { self.pseudorow = false; }
  pub fn is_pseudo(&self) -> bool { self.pseudorow }

  /// Whether this equation row carries tags its author set. `\lx@equation@settag` (amsmath's `\tag`, `\TCItag`,
  /// AAS's `\eqnum`, …) first retracts the row's own number — `EQUATIONROW_TAGS` becomes `{id, reset}` — and then
  /// stores the given `tags`; the after-row step (latex_constructs `after_equation`) copies those properties onto the
  /// row. An auto-numbered row has `tags` without `reset`, a `\nonumber` row `reset` without `tags`. A tagged row is
  /// never empty: its tag is its content (OXIDIZED_DESIGN_DIVERGENCES #591, KNOWN_PERL_ERRORS #682).
  pub fn has_explicit_tags(&self) -> bool {
    self.properties.contains_key("tags")
      && matches!(self.properties.get("reset"), Some(Stored::Bool(true)))
  }
}

/// The internal attribute a math alignment's row element carries when its author tagged it
/// ([`Template::has_explicit_tags`]), so the equation-group rearrangements keep that row even when its cells are
/// empty (`… \nonumber \\ && \tag{27}`); stripped with the other `_` attributes at finalization.
pub const TAGGED_ROW_ATTRIBUTE: &str = "_tagged";

/// The property a math alignment's row carries when it prints a number that must survive though its cells are empty:
/// latex.ltx's eqnarray number on a row of its own under an unnumbered row (`x &=& y \cr \end{eqnarray}`, the
/// `\@@eqncr` of the end), which `rearrange_eqnarray` joins to the equation above. Normalization keeps such a row; it
/// is stripped with the other `_` attributes at finalization.
pub const NUMBER_ROW_PROPERTY: &str = "_number_row";

/// The property a math alignment's row carries when the empty last row normalization prunes after it printed a number
/// (a trailing `\\` before `\end{align}`: pdflatex numbers that empty row, and amsmath's `\make@display@tag` makes a
/// waiting `\label` there, amsmath.sty:1240-1252, 1833-1843). Stripped with the other `_` attributes at finalization.
pub const PRUNED_NUMBER_ROW_PROPERTY: &str = "_pruned_number_row_follows";

/// The property a math alignment's row carries when the empty last row normalization prunes after it printed none
/// (`\intertext{w} \nonumber \end{align}`): ntheorem's `[amsmath,thmmarks]` tags that row (ntheorem.sty:371-387
/// `\SetOnlyEndMark`), so a waiting `\label` is made there. Stripped with the other `_` attributes at finalization.
pub const PRUNED_LAST_ROW_PROPERTY: &str = "_pruned_last_row_follows";

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn align_default_is_left() {
    assert_eq!(Align::default(), Align::Left);
  }

  #[test]
  fn align_char_code() {
    assert_eq!(Align::Left.char_code(), 'l');
    assert_eq!(Align::Right.char_code(), 'r');
    assert_eq!(Align::Center.char_code(), 'c');
    assert_eq!(Align::Justify.char_code(), 'p');
    // Char variant falls back to 'c' for sizing.
    assert_eq!(Align::Char(".".to_string()).char_code(), 'c');
  }

  #[test]
  fn align_name() {
    assert_eq!(Align::Left.name(), "left");
    assert_eq!(Align::Right.name(), "right");
    assert_eq!(Align::Center.name(), "center");
    assert_eq!(Align::Justify.name(), "justify");
    assert_eq!(Align::Char(".".to_string()).name(), "char:.");
  }

  #[test]
  fn align_from_char_basic() {
    assert_eq!(Align::from('l'), Align::Left);
    assert_eq!(Align::from('r'), Align::Right);
    assert_eq!(Align::from('c'), Align::Center);
    assert_eq!(Align::from('p'), Align::Justify);
  }

  #[test]
  fn align_from_char_unknown_is_default() {
    // Unknown char falls back to Default (Left).
    assert_eq!(Align::from('x'), Align::Left);
    assert_eq!(Align::from('?'), Align::Left);
  }

  #[test]
  fn axis_name() {
    assert_eq!(Axis::Column.name(), "column");
    assert_eq!(Axis::Row.name(), "row");
  }

  #[test]
  fn axis_marker_name_is_inverse() {
    // marker_name is intentionally "the other axis" — column's
    // marker is a row, row's marker is a column (possibly a naming
    // artifact from the Perl side).
    assert_eq!(Axis::Column.marker_name(), "row");
    assert_eq!(Axis::Row.marker_name(), "column");
  }

  #[test]
  fn column_spec_display_chars() {
    assert_eq!(format!("{}", ColumnSpec::Integer), "i");
    assert_eq!(format!("{}", ColumnSpec::Empty), "_");
    assert_eq!(format!("{}", ColumnSpec::Unknown), "?");
    assert_eq!(format!("{}", ColumnSpec::Text), "t");
    assert_eq!(format!("{}", ColumnSpec::MultiText), "tt");
    assert_eq!(format!("{}", ColumnSpec::Math), "m");
    assert_eq!(format!("{}", ColumnSpec::MathAltText), "mx");
    assert_eq!(format!("{}", ColumnSpec::D), "d");
    assert_eq!(format!("{}", ColumnSpec::Graphics), "g");
  }

  #[test]
  fn column_spec_difference_heuristic_self_is_zero() {
    // Like-to-like distances are 0 for each non-generic variant.
    assert_eq!(
      ColumnSpec::Empty.difference_heuristic(&ColumnSpec::Empty),
      0.0
    );
    assert_eq!(
      ColumnSpec::Math.difference_heuristic(&ColumnSpec::Math),
      0.0
    );
    assert_eq!(
      ColumnSpec::Integer.difference_heuristic(&ColumnSpec::Integer),
      0.0
    );
    assert_eq!(
      ColumnSpec::Text.difference_heuristic(&ColumnSpec::Text),
      0.0
    );
    assert_eq!(ColumnSpec::D.difference_heuristic(&ColumnSpec::D), 0.0);
    assert_eq!(
      ColumnSpec::Graphics.difference_heuristic(&ColumnSpec::Graphics),
      0.0
    );
  }

  #[test]
  fn column_spec_difference_heuristic_incompatible_is_large() {
    // Graphics vs anything else → 0.75 (Perl's "strong difference").
    assert_eq!(
      ColumnSpec::Graphics.difference_heuristic(&ColumnSpec::Math),
      0.75
    );
    assert_eq!(ColumnSpec::D.difference_heuristic(&ColumnSpec::Text), 0.75);
  }
}
