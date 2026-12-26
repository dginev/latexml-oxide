//! # Representation of aligned structures
//! An "Alignment" is an array/tabular construct as:
//!  `<tabular><tr><td>...`
//! or, for math mode
//!   `<XMArray><XMRow><XMCell>...`
//! (where initially, each XMCell will contain an XMArg to indicate
//! individual parsing of each cell's content is desired)
//!
//! An Alignment object is a sort of fake Whatsit;
//! It takes some magic to sneak it into the Digestion stream
//! (see TeX.pool \lx@begin@alignment), but it needs to be created
//! BEFORE the contents of the alignment are digested,
//! since we stuff a lot of information into it
//! (row, column boxes, borders, spacing, etc...)
//! But once it has been captured, it should otherwise act
//! like a Whatsit and be responsible for construction (be_absorbed),
//! and sizing estimation (computeSize)
//!
//! Ultimately, this should be better tied into DefConstructor
//! because an Alignment currently doesn't know what CS created it (debugging!);
//! Also, it would better connect the things being constructed, reversion, etc.

// keep in until code is completed.
pub mod cell;
mod column_space;
mod halign;
pub use halign::{RowItem, TAKEN_AS_BOX, join_rows, split_last_row, split_rows};
mod normalize;
pub use normalize::holds_preserved_box;
mod paint;
pub use paint::with_current_alignment;
mod row_glue;
pub use row_glue::{RowGlue, RowsFrame};
mod tab_stops;
pub use tab_stops::{TabOp, TabStops, pop_tabs, push_tabs, run_tab_op};
pub mod template;

use std::sync::LazyLock;

use libxml::tree::{Node, NodeType};

use self::{
  cell::Cell,
  column_space::{PADDED, SHOWN, SHOWN_ALONE, space_before_columns, space_width},
  normalize::*,
  template::{Align, Axis, BorderSpec, ColumnSpec, Row, Template, TemplateConfig},
};
use crate::{
  BoxOps,
  common::{
    arena::SymHashMap, dimension::Dimension, error::*, font::vlist::VListItem,
    numeric_ops::NumericOps, object::Object,
  },
  digested::Digested,
  document::{Document, get_node_qname, is_empty_anchor, shown_text, with_node_qname},
  gullet::{self, ExpansionLevel},
  mouth::{Mouth, MouthOptions},
  state::*,
  stomach::*,
  stored_dimension,
  token::{Catcode, Token},
  tokens::Tokens,
};

/// The alignment property of an alignment that is a display by itself in TeX, `$$\halign…$$`: amsmath's align and
/// gather families (amsmath.sty `\start@align`, `\start@gather`), latex.ltx's `eqnarray` and IEEEtrantools'
/// `IEEEeqnarray` (IEEEtrantools.sty:2013). Not cases.sty's `numcases`, whose `\halign` is inside a `\vbox`
/// (cases.sty:73-75). amsmath's `multline` is a display too but is not marked: its material is kept in the formula
/// (TeX: "Improper \halign inside $$'s"), the safe direction. Set by the bindings (`latexml_engine::tex_tables`).
pub const ALIGNMENT_IS_DISPLAY: &str = "display";

/// The alignment property counting the `\omit`s of the current `\multicolumn` cell still to be read by the cell-head
/// peek: they are the `\multicolumn`'s, which boxes its body itself (`\lx@alignment@multicolumn`), so the peek does not
/// box that cell as text. On the alignment, and cleared at each cell's end: a `\multicolumn` misplaced mid-cell
/// (its first `\omit` read in the cell, "Misplaced \omit") leaves no count for a later cell or alignment.
pub const MULTICOLUMN_OMITS: &str = "multicolumn_omits";

/// The colour of the horizontal rule being drawn, as colortbl's `\CT@arc@` gives it (colortbl.sty:166-192): set by
/// the binding in the rule's group, taken by [`Alignment::add_line`].
pub const RULE_COLOR: &str = "lx@alignment@rule@color";

/// Takes the colour [`RULE_COLOR`] holds for the rule being drawn (`None`: the default ink).
pub fn take_rule_color() -> Option<String> {
  let Some(Stored::String(color)) = lookup_value(RULE_COLOR) else {
    return None;
  };
  assign_value(RULE_COLOR, Stored::None, Some(Scope::Local));
  Some(crate::common::arena::with(color, str::to_string))
}

/// token-locators: source span of an alignment cell (its content's locator).
/// `tabular`/`tr`/`td` are opened before their content's `box_to_absorb` is set,
/// so the absorb explicitly stamps each with its cell/row/table span via
/// `Document::set_current_box_locator`. See docs/performance/SOURCE_PROVENANCE.md §3.1.3.
#[cfg(feature = "token-locators")]
fn cell_loc(cell: &Cell) -> Option<crate::common::locator::Locator> {
  cell
    .boxes
    .as_ref()
    .and_then(|b| b.get_locator())
    .filter(|l| l.from_line != 0)
}

/// Union (first `from` → last `to`) of a row's cell spans.
#[cfg(feature = "token-locators")]
fn row_span(row: &Row) -> Option<crate::common::locator::Locator> {
  row
    .get_columns()
    .iter()
    .filter_map(cell_loc)
    .reduce(|a, b| crate::common::locator::Locator::new_range(a, b).unwrap_or(a))
}
use std::{
  borrow::Cow,
  cell::RefCell,
  collections::VecDeque,
  fmt::{self, Debug, Display},
  rc::Rc,
};

use regex::Regex;
use rustc_hash::FxHashMap as HashMap;

//DebuggableFeature('alignment', "Debug guessing headers of alignments/tables");
pub type OpenContainerFn =
  Rc<dyn Fn(&mut Document, HashMap<String, String>) -> Result<Option<Node>>>;
pub type CloseContainerFn = Rc<dyn Fn(&mut Document) -> Result<Option<Node>>>;
pub type OpenRowFn = Rc<dyn Fn(&mut Document, HashMap<String, Stored>) -> Result<()>>;
pub type CloseRowFn = Rc<dyn Fn(&mut Document) -> Result<Option<Node>>>;
pub type OpenColumnFn = Rc<dyn Fn(&mut Document, HashMap<String, String>) -> Result<Option<Node>>>;
pub type CloseColumnFn = Rc<dyn Fn(&mut Document) -> Result<Option<Node>>>;

static SINGLE_PUNCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*[\.,;]\s*$").unwrap());

pub struct AlignmentConfig {
  pub template:        Option<Template>,
  pub open_container:  OpenContainerFn,
  pub close_container: CloseContainerFn,
  pub open_row:        OpenRowFn,
  pub close_row:       CloseRowFn,
  pub open_column:     OpenColumnFn,
  pub close_column:    CloseColumnFn,
  pub properties:      SymHashMap<Stored>,
  pub xml_attributes:  HashMap<String, String>,
  pub is_math:         bool,
}

/// What becomes of the row being built at its end, asked by a binding from inside the row (longtable's `\kill`, its
/// `\caption`'s row); the alignment carries it so a nested one cannot take it.
#[derive(Clone, Copy, Debug)]
pub enum RowDisposition {
  /// Removed at its end.
  Drop,
  /// Removed at its end and handed to the function; a column ended after the request (`&`) withdraws it, the row
  /// being more than the requesting cell.
  Route(fn(&Row)),
}

/// How the last row of an alignment ended ([`Alignment::ended_row`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct EndedRow {
  /// By a `\cr` or `\crcr` of the document, not the binding's `\\` (`\lx@hidden@cr`).
  pub raw_cr: bool,
  /// Its cells hold nothing but their template, no `\label` either.
  pub blank:  bool,
}

#[derive(Clone)]
pub struct Alignment {
  in_column:         bool,
  in_row:            bool,
  in_tabular_head:   bool,
  is_math:           bool,
  is_normalized:     bool,
  /// The `\halign` primitive's own alignment, whose rows TeX leaves on the list around it (`alignment/halign.rs`)
  pub is_halign:     bool,
  current_column:    usize,
  /// The open cell's `alignmentStartColumn` and `IN_MATH` as its frame holds them, which a cell's end reads there
  /// (TeX_Tables.pool.ltxml:470-471): kept for a cell a Fatal leaves, whose frame is no longer the innermost (OD #251).
  cell_start_column: usize,
  cell_in_math:      bool,
  current_row:       Option<usize>,
  reversion:         Option<Tokens>,
  content_reversion: Option<Tokens>,
  rows:              VecDeque<Row>,
  properties:        SymHashMap<Stored>,
  xml_attributes:    HashMap<String, String>,
  template:          Template,
  open_container:    OpenContainerFn,
  close_container:   CloseContainerFn,
  open_row:          OpenRowFn,
  close_row:         CloseRowFn,
  open_column:       OpenColumnFn,
  close_column:      CloseColumnFn,
  cached_width:      Option<Dimension>,
  cached_height:     Option<Dimension>,
  cached_depth:      Option<Dimension>,
  column_widths:     Vec<Dimension>,
  /// A bare `\halign`'s columns, once normalized.
  columns:           halign::Columns,
  /// Its rows as the vertical list has them, once normalized, and where the source of each row read ends in `reversion`.
  list_rows:         Vec<halign::ListRow>,
  source_ends:       Vec<usize>,
  /// Some of an `\halign`'s rows, apart from the others ([`split_last_row`]).
  is_piece:          bool,
  /// A `\valign`, its lines turned into columns ([`Self::transpose`]).
  is_valign:         bool,
  row_heights:       Vec<Dimension>,
  row_depths:        Vec<Dimension>,
  /// How the rows stand on the vertical list, set where the alignment starts.
  pub row_glue:      RowGlue,
  /// The skips before the first row ([`Self::add_row_skip`]).
  leading_skips:     Vec<Dimension>,
  /// The vertical list its rows and the material between them make, and each row's height and depth on it, the rows
  /// pruned from the output counted (`normalize_measure_rows`).
  vertical_list:     Vec<VListItem>,
  measured_rows:     Vec<(Dimension, Dimension)>,
  // Longtable: stored head/foot rows for reinsertion
  pub head_rows:     Vec<Row>,
  pub foot_rows:     Vec<Row>,
  row_disposition:   Option<RowDisposition>,
  /// Set as a row ends, for its `\lx@alignment@row@after`.
  pub ended_row:     EndedRow,
  /// A `\rowcolor` read between rows, for the next one ([`Self::set_row_color`]).
  next_row_color:    Option<String>,
  /// Some columns stand for their colours alone (`paint.rs`).
  painted_columns:   bool,
  /// A `{tabbing}`'s stops (`tab_stops.rs`).
  pub tab_stops:     Option<TabStops>,
}
impl Alignment {
  /// Create a new Alignment.
  /// `config` can contain:
  ///   - template: an Alignment::Template object
  ///   - openContainer: creates the container element with given attributes
  ///   - closeContainer = sub($doc); closes the container
  ///   - openRow        = sub($doc,%attrib); creates the row element with given attributes
  ///   - closeRow       = closes the row
  ///   - openColumn     = sub($doc,%attrib); creates the column element with given attributes
  ///   - closeColumn    = closes the column
  ///   - properties     = hashmap containing extra attributes for the container element.
  ///   - xml_attributes = hashmap containing attributes for the main XML node
  pub fn new(config: AlignmentConfig) -> Self {
    let template = config.template.unwrap_or_default();
    // Perl Alignment.pm:73-78: a declared width, height or depth is the box's size, not an attribute of the element;
    // zero is none (Box.pm:288-290).
    let mut xml_attributes = config.xml_attributes;
    let mut properties = config.properties;
    for key in ["width", "height", "depth"] {
      if let Some(declared) = xml_attributes.remove(key)
        && let Ok(size) = declared.parse::<Dimension>()
        && size.value_of() != 0
      {
        properties.insert(key, Stored::Dimension(size));
      }
    }
    Alignment {
      template,
      current_row: None,
      reversion: None,
      content_reversion: None,
      cached_width: None,
      cached_height: None,
      cached_depth: None,
      open_container: config.open_container,
      close_container: config.close_container,
      open_row: config.open_row,
      close_row: config.close_row,
      open_column: config.open_column,
      close_column: config.close_column,
      current_column: 0,
      cell_start_column: 0,
      cell_in_math: false,
      is_math: config.is_math,
      in_row: false,
      in_column: false,
      in_tabular_head: false,
      is_normalized: false,
      is_halign: false,
      properties,
      xml_attributes,
      rows: VecDeque::new(),
      column_widths: Vec::new(),
      columns: halign::Columns::default(),
      list_rows: Vec::new(),
      source_ends: Vec::new(),
      is_piece: false,
      is_valign: false,
      row_heights: Vec::new(),
      row_depths: Vec::new(),
      row_glue: RowGlue::default(),
      leading_skips: Vec::new(),
      vertical_list: Vec::new(),
      measured_rows: Vec::new(),
      next_row_color: None,
      painted_columns: false,
      head_rows: Vec::new(),
      foot_rows: Vec::new(),
      row_disposition: None,
      ended_row: EndedRow::default(),
      tab_stops: None,
    }
  }

  pub fn get_template(&self) -> &Template { &self.template }
  pub fn get_template_mut(&mut self) -> &mut Template { &mut self.template }

  pub fn current_row(&self) -> Option<&Row> {
    match self.current_row {
      Some(idx) => self.rows.get(idx),
      None => None,
    }
  }
  pub fn current_row_mut(&mut self) -> Option<&mut Row> {
    match self.current_row {
      Some(idx) => self.rows.get_mut(idx),
      None => None,
    }
  }

  pub fn new_row(&mut self) -> Option<&Row> {
    let row = self.template.clone();
    self.current_row = Some(self.rows.len());
    self.rows.push_back(row);
    self.current_column = 0;
    self.rows.back()
  }

  pub fn remove_row(&mut self) -> Option<Row> { self.rows.pop_back() }

  /// Ask for the current row's disposition at its end ([`RowDisposition`]).
  pub fn set_row_disposition(&mut self, disposition: RowDisposition) {
    self.row_disposition = Some(disposition);
  }

  /// A column ended (`&`): a [`RowDisposition::Route`] is withdrawn.
  pub fn column_ended(&mut self) {
    if matches!(self.row_disposition, Some(RowDisposition::Route(_))) {
      self.row_disposition = None;
    }
  }

  /// The row just ended, removed if its disposition says so.
  pub fn dispose_ended_row(&mut self) {
    match self.row_disposition.take() {
      Some(RowDisposition::Drop) => {
        self.remove_row();
      },
      Some(RowDisposition::Route(to)) => {
        if let Some(row) = self.remove_row() {
          to(&row);
        }
      },
      None => {},
    }
  }

  pub fn prepend_rows(&mut self, new_rows: Vec<Row>) {
    for new_row in new_rows.into_iter().rev() {
      self.rows.push_front(new_row)
    }
  }

  pub fn append_rows(&mut self, new_rows: Vec<Row>) {
    for new_row in new_rows.into_iter() {
      self.rows.push_back(new_row)
    }
  }

  pub fn rows(&self) -> &VecDeque<Row> { &self.rows }
  pub fn rows_mut(&mut self) -> &mut VecDeque<Row> { &mut self.rows }

  /// Turns the rows read into the table's columns: `\valign`'s body is read as `\halign`'s is, but each line its `\cr`
  /// ends is a column of the table, its `&`-separated entries stacked from the top (tex.web §768, §785), and a span
  /// covers rows. A column shorter than the longest ends in empty cells; the material a `\noalign` put between
  /// columns opens the first row.
  pub fn transpose(&mut self) {
    self.is_valign = true;
    let columns: Vec<Row> = self.rows.drain(..).collect();
    let height = columns
      .iter()
      .map(|column| column.get_columns().len())
      .max()
      .unwrap_or(0);
    let mut rows: Vec<Row> = (0..height)
      .map(|_| {
        let mut row = self.template.clone();
        row.get_columns_mut().clear();
        row
      })
      .collect();
    for mut column in columns {
      if let Some(first) = rows.first_mut() {
        first.before.append(&mut column.before);
        first.before.append(&mut column.after);
      }
      let mut cells = std::mem::take(column.get_columns_mut()).into_iter();
      for row in &mut rows {
        let mut cell = cells
          .next()
          .unwrap_or_else(|| Cell { empty: true, ..Cell::default() });
        std::mem::swap(&mut cell.colspan, &mut cell.rowspan);
        std::mem::swap(&mut cell.colspanned, &mut cell.rowspanned);
        row.get_columns_mut().push(cell);
      }
    }
    self.rows = rows.into();
  }
  pub fn get_cached_height(&self) -> Option<Dimension> { self.cached_height }
  pub fn get_cached_depth(&self) -> Option<Dimension> { self.cached_depth }
  pub fn get_row_heights(&self) -> &[Dimension] { &self.row_heights }
  pub fn get_row_depths(&self) -> &[Dimension] { &self.row_depths }
  /// Each row's height and depth, the empty rows the output drops too, but no `\noalign`'s material.
  pub fn get_measured_rows(&self) -> &[(Dimension, Dimension)] { &self.measured_rows }
  /// What the alignment, once normalized, puts on a vertical list.
  pub fn vertical_list(&self) -> &[VListItem] { &self.vertical_list }
  pub fn get_cached_width(&self) -> Option<Dimension> { self.cached_width }
  /// The width of its box, once normalized: the declared one, else its content's.
  pub fn box_width(&self) -> Option<Dimension> {
    stored_dimension(self.properties.get("width")).or(self.cached_width)
  }

  /// A `\vskip` between rows that its macro only measures (booktabs' around its rules): after the last row, or before
  /// the first. In an open row it is nothing between rows.
  pub fn add_row_skip(&mut self, skip: Dimension) {
    if self.in_row || self.in_column {
      return;
    }
    match self.rows.back_mut() {
      Some(row) => row.skips_after.push(skip),
      None => self.leading_skips.push(skip),
    }
  }

  /// Marks the open pseudo-row a `\hline`'s; after another one, the two are `skip` apart (latex.ltx:16731 `\@xhline`).
  pub fn note_hline(&mut self, skip: Dimension) {
    let Some(current) = self.current_row else {
      return;
    };
    if let Some(row) = self.rows.get_mut(current) {
      row.hline = true;
    }
    if let Some(above) = current.checked_sub(1).and_then(|i| self.rows.get_mut(i))
      && above.hline
      && above.skips_after.is_empty()
    {
      above.skips_after.push(skip);
    }
  }

  pub fn get_column_widths(&self) -> &[Dimension] { &self.column_widths }
  /// Run normalization (cell sizes, spans, pruning, positioning).
  /// Perl: $alignment->normalizeAlignment
  pub fn normalize(&mut self) -> Result<()> { normalize_alignment(self) }

  pub fn add_line(&mut self, border: &str, cols: Vec<usize>) { self.add_rule(border, cols, false) }

  /// [`Self::add_line`] for a dashed rule (arydshln's `\hdashline`, `\cdashline`): the sides it borders are dashed.
  pub fn add_dashed_line(&mut self, border: &str, cols: Vec<usize>) {
    self.add_rule(border, cols, true)
  }

  fn add_rule(&mut self, border: &str, cols: Vec<usize>, dashed: bool) {
    let color = take_rule_color();
    if let Some(row_idx) = self.current_row {
      let Some(row) = self.rows.get_mut(row_idx) else {
        return;
      };
      self.current_column = 1;
      if !cols.is_empty() {
        // Perl Alignment.pm:128-130 — `$row->column($c)` returns undef
        // for out-of-range column index and autovivifies a discarded
        // temp hash, so the assignment silently no-ops. Match that
        // here: skip indices that don't map to a real column instead
        // of panicking on `.unwrap()`. Witness: 0708.2784 with a
        // `\hline`/`\cline`-style line referencing a column past the
        // tabular's column count.
        for c in cols {
          if let Some(colspec) = row.get_column_mut(c) {
            colspec.add_border(border, color.as_deref(), dashed);
          }
        }
      } else {
        for colspec in row.get_columns_mut() {
          colspec.add_border(border, color.as_deref(), dashed)
        }
      }
    }
  }

  pub fn next_column(&mut self) -> Result<Option<&mut Cell>> {
    if self.current_row.is_none() {
      return Ok(None);
    }
    self.current_column += 1;
    // `current_row` index is Some (guarded above), but it can point past
    // `self.rows` if that row was never materialised — degrade to "no next
    // column" instead of panicking, LOUDLY (the sibling extra-& path errors
    // too; fail-toward-flagging). Witness: 1809.10756.
    let Some(current_row) = self.rows.get_mut(self.current_row.unwrap()) else {
      Error!(
        "unexpected",
        "alignment_row",
        "Alignment row index points past the materialised rows; dropping the cell"
      );
      return Ok(None);
    };
    if current_row.get_column_mut(self.current_column).is_some() {
      Ok(current_row.get_column_mut(self.current_column))
    } else {
      // Perl: Error then add fallback column with align=center
      Error!("unexpected", "&", "Extra alignment tab '&'");
      let fallback = Cell {
        align: Some(Align::Center),
        ..Cell::default()
      };
      current_row.add_column(fallback);
      Ok(current_row.get_column_mut(self.current_column))
    }
  }

  pub fn last_column(&mut self) -> Option<&mut Cell> {
    if let Some(row_idx) = self.current_row {
      if let Some(row) = self.rows.get_mut(row_idx) {
        self.current_column = row.get_columns().len();
        row.get_column_mut(self.current_column)
      } else {
        None
      }
    } else {
      None
    }
  }

  pub fn current_column_number(&self) -> usize { self.current_column }
  /// The open cell's `alignmentStartColumn`, as its `start_column` bound it.
  pub fn cell_start_column(&self) -> usize { self.cell_start_column }
  /// The open cell's `IN_MATH`, as its frame holds it (a formula in the cell is a group nested in it).
  pub fn cell_in_math(&self) -> bool { self.cell_in_math }

  pub fn current_row_number(&self) -> usize {
    self.rows.iter().filter(|row| !row.is_pseudo()).count()
  }

  /// The alignment's `name` XML attribute (e.g. `multline`, `gathered`), set
  /// via the container bindings. Perl reads `$$alignment{properties}{attributes}
  /// {name}`; here it lives in `xml_attributes`. Used by amsmath's `\shove*`.
  pub fn get_name(&self) -> Option<&str> { self.xml_attributes.get("name").map(String::as_str) }

  pub fn current_column(&mut self) -> Option<&mut Cell> {
    self
      .current_row
      .and_then(|cw| self.rows.get_mut(cw)?.get_column_mut(self.current_column))
  }

  pub fn get_column(&mut self, n: usize) -> Option<&mut Cell> {
    // TODO: do we need an immutable variant? For now alias the mutable one
    self.get_column_mut(n)
  }

  pub fn get_column_mut(&mut self, n: usize) -> Option<&mut Cell> {
    self
      .current_row
      .and_then(|cw| self.rows.get_mut(cw)?.get_column_mut(n))
  }

  // Ugh... these take boxes; adding before/after columns takes tokens!
  pub fn add_before_row(&mut self, boxes: Vec<Digested>) {
    if let Some(cw) = self.current_row
      && let Some(current_row) = self.rows.get_mut(cw)
    {
      current_row.before.extend(boxes);
    }
  }

  pub fn add_after_row(&mut self, boxes: Vec<Digested>) {
    if let Some(cw) = self.current_row
      && let Some(current_row) = self.rows.get_mut(cw)
    {
      current_row.after.extend(boxes);
    }
  }

  pub fn omit_column(&mut self) {
    if let Some(column) = self.current_column() {
      column.omitted = true;
    }
  }

  pub fn omit_next_column(&mut self) {
    if let Some(cw) = self.current_row
      && let Some(row) = self.rows.get_mut(cw)
      && let Some(column) = row.get_column_mut(self.current_column + 1)
    {
      column.omitted = true;
    }
  }

  /// An `\omit` of the document's own, no `\multicolumn`'s, heads the next cell: in the first column it drops the
  /// strut the row's template holds there (latex.ltx `\@mkpream`'s `\@arstrut`, amsmath's `\strut@`).
  pub fn omit_row_strut(&mut self) {
    if self.current_column == 0
      && let Some(row) = self.current_row_mut()
    {
      row.no_strut = true;
    }
  }

  /// [`Self::omit_next_column`], the cell's material boxed as text ([`Cell::omit_text_box`]).
  pub fn omit_next_column_as_text(&mut self) {
    if let Some(cw) = self.current_row
      && let Some(row) = self.rows.get_mut(cw)
      && let Some(column) = row.get_column_mut(self.current_column + 1)
    {
      column.omitted = true;
      column.omit_text_box = true;
    }
  }

  /// The `\omit`s of the current `\multicolumn` cell still to be read ([`MULTICOLUMN_OMITS`]).
  pub fn multicolumn_omits(&self) -> i64 {
    match self.get_property(MULTICOLUMN_OMITS).as_deref() {
      Some(Stored::Int(n)) => *n,
      _ => 0,
    }
  }

  /// Whether the current column is an `\omit`ted cell boxed as text ([`Cell::omit_text_box`]).
  pub fn in_omit_text_box(&self) -> bool {
    self
      .current_row
      .and_then(|cw| self.rows.get(cw)?.get_column(self.current_column))
      .is_some_and(|column| column.omit_text_box)
  }

  /// Whether the row's preamble has a column after the current one, a periodic one included (tex.web §792: past
  /// the end of a preamble with no periodic part, a `\span` is changed to `\cr`).
  pub fn has_column_after_current(&self) -> bool {
    self
      .current_row
      .and_then(|cw| self.rows.get(cw)?.get_column(self.current_column + 1))
      .is_some()
  }

  /// A `\span` then an `\omit` (tex.web §791 `fin_col`, `init_col`) after an `\omit`ted cell boxed as text: the next
  /// column joins the cell, omitted, in the same text box ([`Self::next_column`]; the caller checks
  /// [`Self::has_column_after_current`] first).
  pub fn span_into_omitted_text_column(&mut self) -> Result<()> {
    if let Some(column) = self.next_column()? {
      column.omitted = true;
      column.omit_text_box = true;
    }
    Ok(())
  }

  pub fn get_column_before(&mut self) -> Tokens {
    if let Some(column) = self.current_column() {
      if !column.omitted {
        Tokens!(
          T_CS!("\\lx@alignment@column@before"),
          column.before.clone().unwrap_or_default().unlist()
        )
      } else if column.omit_text_box {
        // the cell's own group, explicit braces: the before-column marker that follows resets the ledger; its leading
        // and trailing fills are the cell's (tex_tables.rs `hoist_omit_text_box_fills`)
        Tokens!(T_CS!("\\hbox"), T_BEGIN!())
      } else {
        Tokens!()
      }
    } else {
      Tokens!()
    }
  }

  pub fn get_column_after(&self) -> Tokens {
    // (read-only: the conditional skip's dry run reads it too, `gullet::column_end_tokens`)
    if let Some(column) = self
      .current_row
      .and_then(|cw| self.rows.get(cw)?.get_column(self.current_column))
    {
      if !column.omitted {
        // Possible \lx@column@trimright ??? (if LaTeX style???)
        let mut after = column.after.clone().unwrap_or_default().unlist();
        if !self.has_property(HALIGN_CELLS) && !cell_after_group().is_empty() {
          let end = column.suffix_at.or_else(|| after.iter().position(is_fill));
          after.insert(
            end.unwrap_or(after.len()),
            T_CS!("\\lx@alignment@cell@unsave"),
          );
        }
        after.push(T_CS!("\\lx@alignment@column@after"));
        Tokens::new(after)
      } else if column.omit_text_box {
        Tokens!(T_END!())
      } else {
        Tokens!()
      }
    } else {
      Tokens!()
    }
  }

  pub fn revert(&self) -> Result<Tokens> { Ok(self.reversion.clone().unwrap_or_default()) }

  pub fn set_reversion(&mut self, rev: Tokens) { self.reversion = Some(rev); }
  /// The source of the row just ended ends `end` tokens into the reversion.
  pub fn note_row_source(&mut self, end: usize) { self.source_ends.resize(self.rows.len(), end); }
  pub fn set_content_reversion(&mut self, rev: Tokens) { self.content_reversion = Some(rev); }

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Support for building an alignment's Rows & Columns
  pub fn is_in_row(&self) -> bool { self.in_row }

  /// A math alignment (`array`, amsmath's environments), not a text one (`tabular`).
  pub fn is_math(&self) -> bool { self.is_math }
  pub fn is_in_column(&self) -> bool { self.in_column }
  pub fn set_in_tabular_head(&mut self) { self.in_tabular_head = true; }
  pub fn unset_in_tabular_head(&mut self) { self.in_tabular_head = false; }
  pub fn is_in_tabular_head(&self) -> bool { self.in_tabular_head }

  pub fn get_properties_mut(&mut self) -> &mut SymHashMap<Stored> { &mut self.properties }
  pub fn get_xml_attributes_mut(&mut self) -> &mut HashMap<String, String> {
    &mut self.xml_attributes
  }
}

/// The row and cell steps of an alignment being built (Perl `Alignment.pm` `startRow`/`endRow`/`startColumn`/
/// `endColumn`, L222-263), on the shared alignment. They digest tokens — `\lx@alignment@row@before` (`\rowcolors`'s
/// hook), a cell's `\aftergroup` list — whose commands read the alignment (`\hrule`'s between-rows test, a
/// `\lefteqn`'s `\if@in@firstcolumn`), so the alignment is borrowed around its own bookkeeping only,
/// never across a digestion: math0511271 (amsthm 2.20's `\openbox` from a `\qedhere` in an `align*` row) panicked
/// "RefCell already mutably borrowed". Guards `perfect_kernel_batchamsthmembed::*_after_a_cell`.
pub trait AlignmentSteps {
  fn start_row(&self, pseudorow: bool) -> Result<()>;
  fn end_row(&self) -> Result<()>;
  fn start_column(&self, pseudorow: bool) -> Result<()>;
  fn end_column(&self) -> Result<()>;
  /// The end of the group LaTeX's template puts around a cell (latex.ltx:16664-16676 `{…\@sharp…}`): what the cell
  /// assigned ends, then its `\aftergroup` tokens are read, still in the cell (tex.web §282). Whether it held any:
  /// without them the frame stays as it is.
  fn unsave_cell(&self) -> Result<bool>;
  /// The same where the column ends, for the tokens a group of the template's own left (`$…\qedhere$`, math0511271; babel's
  /// `\selectlanguage` in a cell, babel.def:738-742, guard
  /// `perfect_kernel_batch54::aftergroup_in_a_tabular_cell_fires_inside_the_cell`).
  fn finish_cell_group(&self) -> Result<()>;
}

/// Property of an `\halign`'s own alignment: its cells have no group but the align group, whose `\aftergroup` tokens are
/// read once the cell has ended and head the next one (tex.web §791). LaTeX's templates brace the cell.
pub const HALIGN_CELLS: &str = "halign_cells";

/// The `\aftergroup` tokens waiting for the end of the cell's own frame, where that is the group open.
fn cell_after_group() -> Vec<Token> {
  if !after_group_waits() || !is_value_bound("alignCellGroup", Some(0)) {
    return Vec::new();
  }
  let Some(Stored::VecDequeStored(after)) = lookup_value("afterGroup") else {
    return Vec::new();
  };
  after
    .into_iter()
    .flat_map(|entry| match entry {
      Stored::Tokens(tokens) => tokens.unlist(),
      Stored::Token(token) => vec![token],
      _ => Vec::new(),
    })
    .collect()
}

/// Whether the group open here holds `\aftergroup` tokens.
fn after_group_waits() -> bool {
  with_value_sym(
    crate::pin!("afterGroup"),
    |after| matches!(after, Some(Stored::VecDequeStored(tokens)) if !tokens.is_empty()),
  )
}

/// A template's `\hfil` or `\hfill` by meaning (a `\let\myhfil\hfil` copy too), as Perl's `defined_as(T_hfil)`
/// (TeX_Tables.pool.ltxml:762).
pub fn is_fill(t: &Token) -> bool {
  t.defined_as(&T_CS!("\\hfil")) || t.defined_as(&T_CS!("\\hfill"))
}

/// Opens a cell's frame; `column` is where the cell starts.
fn open_cell_frame(column: usize) {
  bgroup();
  // Note: a VERY round-about way of tracking the column spanning!
  assign_value_sym(crate::pin!("alignmentStartColumn"), column, None);
  assign_frame_value_sym(crate::pin!("alignCellGroup"), true);
}

/// Ends the cell's frame and opens it again, returning the `\aftergroup` tokens it held; without any, nothing.
fn reopen_cell_frame() -> Result<Tokens> {
  let after = cell_after_group();
  if !after.is_empty() {
    assign_value(
      "afterGroup",
      Stored::VecDequeStored(VecDeque::new()),
      Some(Scope::Local),
    );
    let column = lookup_int("alignmentStartColumn") as usize;
    let brace_open = lookup_bool(TEMPLATE_BRACE_OPEN);
    let has_braces = lookup_bool(TEMPLATE_HAS_BRACES);
    assign_value(TEMPLATE_BRACE_OPEN, false, None);
    egroup()?;
    open_cell_frame(column);
    assign_value(TEMPLATE_BRACE_OPEN, brace_open, None);
    assign_value(TEMPLATE_HAS_BRACES, has_braces, None);
  }
  Ok(Tokens::new(after))
}

impl AlignmentSteps for RefCell<Alignment> {
  fn start_row(&self, pseudorow: bool) -> Result<()> {
    let row_num = {
      let mut alignment = self.borrow_mut();
      alignment.new_row();
      if pseudorow {
        alignment.current_row_mut().unwrap().set_pseudo();
      } else {
        let color = alignment.next_row_color.take();
        alignment.current_row_mut().unwrap().color = color;
      }
      alignment.current_row_number()
    };
    bgroup(); // Grouping around ROW!
    if !pseudorow {
      // The row's number for its hooks (`\rowcolors`, blkarray's `\BAenum`).
      assign_value("alignmentRowNumber", row_num as i32, None);
      let row_before = digest(T_CS!("\\lx@alignment@row@before"))?;
      push_box_list(row_before);
    }
    self.borrow_mut().in_row = true;
    assign_value("alignmentStartColumn", 0, None); // ???
    Ok(())
  }

  fn end_row(&self) -> Result<()> {
    let (in_row, in_column) = {
      let alignment = self.borrow();
      (alignment.in_row, alignment.in_column)
    };
    if in_row {
      if in_column {
        self.end_column()?;
      }
      egroup()?; // Grouping around ROW!
      self.borrow_mut().in_row = false;
    }
    Ok(()) //  Digest(T_CS('\lx@alignment@row@after'));
  }

  fn start_column(&self, pseudorow: bool) -> Result<()> {
    let in_row = self.borrow().in_row;
    if !in_row {
      self.start_row(pseudorow)?;
    } else if pseudorow {
      self.borrow_mut().current_row_mut().unwrap().set_pseudo();
    }
    let mut alignment = self.borrow_mut();
    open_cell_frame(alignment.current_column_number()); // Grouping around CELL!
    alignment.cell_start_column = alignment.current_column_number();
    alignment.cell_in_math = lookup_bool("IN_MATH");
    // Propagate `?` so a TooManyErrors Fatal (e.g. from a runaway
    // `&` storm in a malformed alignment, paper 1112.6246) actually
    // aborts rather than getting silently swallowed by `let _ =`.
    let _colspec = alignment.next_column()?;
    // The cell frame is the template's brace pair (latex.ltx:16666 `\@tabclassz`'s `\@preamble{…\@sharp…}`, see
    // `end_column`), so it carries the template-brace mark: a cell's stray `}` closes that `{` and leaves the frame
    // (`stomach::close_template_brace`); the column end then meets the count −1 (tex.web §1127 `align_error`, "Missing {
    // inserted"), and the inserted `{` is closed at the cell's end as the template's `}` would close it. Before, the `}`
    // popped the cell frame and the column bookkeeping bound in it, and a `{a & b}` or `a & b}` row lost its first cell
    // to a spanning second one (`colspan="2"`). Guard
    // `perfect_kernel_batch70b::tabular_stray_close_brace_keeps_its_cells`.
    assign_value_sym(crate::pin!("lx@template@brace@open"), true, None);
    // (an array in a cell of `{aligned}`)
    if lookup_bool_sym(crate::pin!("lx@template@has@braces")) {
      assign_value(TEMPLATE_HAS_BRACES, false, None);
    }
    set_align_group_count(1000000);
    alignment.in_column = true;
    Ok(())
  }

  fn end_column(&self) -> Result<()> {
    if !self.borrow().in_column {
      return Ok(());
    }
    // The template's `}` (see `start_column`): when the cell's own `}` closed the template's `{` and a `{` was
    // inserted after it (tex.web §1127 `align_error`), that `{` is the group open at the cell's end, and this `}`
    // closes it. Then the cell frame is popped as itself, never taken for a template brace again.
    let mut in_cell_frame = is_value_bound("alignCellGroup", Some(0));
    if !in_cell_frame
      && !lookup_bool(TEMPLATE_BRACE_OPEN)
      && off_save_closer().is_some_and(|closer| closer == T_END!())
    {
      egroup()?;
      in_cell_frame = is_value_bound("alignCellGroup", Some(0));
    }
    if in_cell_frame {
      assign_value_sym(crate::pin!("lx@template@brace@open"), false, None);
    }
    egroup()?; // Grouping around CELL!
    self.borrow_mut().in_column = false;
    Ok(())
  }

  fn unsave_cell(&self) -> Result<bool> {
    let after = reopen_cell_frame()?;
    let unsaved = !after.is_empty();
    gullet::unread(after);
    Ok(unsaved)
  }

  fn finish_cell_group(&self) -> Result<()> {
    if after_group_waits() && !self.borrow().has_property(HALIGN_CELLS) {
      let after = reopen_cell_frame()?;
      if !after.is_empty() {
        let digested = digest(after)?;
        push_box_list(digested);
      }
    }
    Ok(())
  }
}

//======================================================================
// Constructing the XML for the alignment.

impl Object for Alignment {}
impl BoxOps for Alignment {
  fn get_properties(&self) -> &SymHashMap<Stored> { &self.properties }
  fn with_properties<R, FnR>(&self, caller: FnR) -> R
  where FnR: FnOnce(&SymHashMap<Stored>) -> R {
    caller(&self.properties)
  }
  fn get_property(&self, key: &str) -> Option<Cow<'_, Stored>> {
    self.properties.get(key).map(Cow::Borrowed)
  }
  fn get_properties_mut(&mut self) -> &mut SymHashMap<Stored> { &mut self.properties }

  fn compute_size(
    &self,
    _options: SymHashMap<Stored>,
  ) -> Result<(Dimension, Dimension, Dimension)> {
    Ok((
      Dimension::default(),
      Dimension::default(),
      Dimension::default(),
    ))
  }
  fn get_font(&self) -> Result<Option<Rc<crate::common::font::Font>>> { Ok(None) }
  fn get_string(&self) -> Result<Cow<'_, str>> { Ok(Cow::Borrowed("")) }

  fn compute_size_and_cache(
    &mut self,
    _options: SymHashMap<Stored>,
  ) -> Result<(Dimension, Dimension, Dimension)> {
    normalize_alignment(self)?;
    // Perl Box.pm:284-290: a declared size stands for the computed one.
    let declared = |key: &str, computed: Option<Dimension>| {
      stored_dimension(self.properties.get(key)).unwrap_or(computed.unwrap_or_default())
    };
    let w = self.box_width().unwrap_or_default();
    let h = declared("height", self.cached_height);
    let d = declared("depth", self.cached_depth);
    // Store in properties so get_size()'s has_property("cached_width") check works
    self.properties.insert("cached_width", Stored::Dimension(w));
    self
      .properties
      .insert("cached_height", Stored::Dimension(h));
    self.properties.insert("cached_depth", Stored::Dimension(d));
    Ok((w, h, d))
  }

  fn be_absorbed(&self, _document: &mut Document) -> Result<Vec<Node>> {
    // Alignments must be absorbed via `be_absorbed_mut` because
    // `normalize_alignment` mutates the carrier (rearranging rows,
    // applying border specs, etc). The `Digested::be_absorbed` dispatch
    // for `DigestedData::Alignment` correctly calls `be_absorbed_mut`;
    // this immutable path should never be reached in practice. Surface
    // a meaningful error rather than a bare `todo!()` panic if an
    // unexpected caller lands here.
    fatal!(
      Internal,
      Misdefined,
      "Alignment::be_absorbed called — use be_absorbed_mut instead \
       (alignment rearrangement requires &mut self)"
    );
  }
  fn be_absorbed_mut(&mut self, document: &mut Document) -> Result<Vec<Node>> {
    let ismath = self.is_math;
    let latex_columns = self.row_glue.strut != (0, 0);
    let tab_stops = self.tab_stops.is_some();
    normalize_alignment(self)?;
    // token-locators: the whole table's span (union of all cell spans), stamped
    // on the `tabular` element below. Computed before the mutable `rows` borrow.
    #[cfg(feature = "token-locators")]
    let table_span = self
      .rows
      .iter()
      .filter_map(row_span)
      .reduce(|a, b| crate::common::locator::Locator::new_range(a, b).unwrap_or(a));
    let rows = &mut self.rows;
    if rows.is_empty() {
      return Ok(Vec::new());
    }

    // Guard via the absorb limit to avoid infinite loops (Perl L478-483);
    // the counter and its limit are typed State fields (`State::absorb_count`).
    let absorb_limit = absorb_limit();
    if absorb_limit > 0 {
      let absorb_count = next_absorb_id();
      if absorb_count > absorb_limit {
        fatal!(
          Timeout,
          Convert,
          s!(
            "Whatsit absorb limit of {} exceeded, infinite loop?",
            absorb_limit
          )
        );
      }
    }

    // We _should_ attach boxes to the alignment and rows,
    // but (ATM) we"ve only got sensible boxes for the cells.
    let mut attrs = HashMap::default();
    std::mem::swap(&mut attrs, &mut self.xml_attributes);
    // Perl Alignment.pm L311-316: pass dimension data to openContainer callback
    // Serialized as px-value strings for callbacks that need positioning (tikz matrices).
    if let Some(w) = self.cached_width {
      attrs.insert("cwidth".to_string(), format!("{}", w.px_value(None)));
    }
    if let Some(h) = self.cached_height {
      attrs.insert("cheight".to_string(), format!("{}", h.px_value(None)));
    }
    if let Some(d) = self.cached_depth {
      attrs.insert("cdepth".to_string(), format!("{}", d.px_value(None)));
    }
    // Perl Alignment.pm L321-323: rowheights / rowdepths / columnwidths, as comma-separated px
    // values (openTikzAlignment reads the last row depth).
    for (key, dims) in [
      ("rowheights", &self.row_heights),
      ("rowdepths", &self.row_depths),
      ("columnwidths", &self.column_widths),
    ] {
      if !dims.is_empty() {
        let px: Vec<String> = dims
          .iter()
          .map(|d| format!("{}", d.px_value(None)))
          .collect();
        attrs.insert(key.to_string(), px.join(","));
      }
    }
    let open_container_fn = &self.open_container;
    // token-locators: stamp the `tabular` with the table span before it opens.
    #[cfg(feature = "token-locators")]
    document.set_current_box_locator(table_span);
    // an alignment is a TeX box: the container it opens is marked, its cells' text no body text for a field's print
    // outside it (OXIDIZED_DESIGN #715)
    document.arm_field_box();
    let opened = open_container_fn(document, attrs);
    document.disarm_field_box();
    opened?;

    let space_before = if ismath {
      Vec::new()
    } else {
      space_before_columns(rows)
    };
    for row in rows {
      // token-locators: stamp this `tr` with the row's span before it opens.
      #[cfg(feature = "token-locators")]
      document.set_current_box_locator(row_span(row));
      let vpad_opt = row.get_padding().copied();
      // Perl Alignment.pm L319-324: pass position/size to openRow callback
      let mut open_row_attrs = HashMap::default();
      for (k, v) in &row.properties {
        open_row_attrs.insert(k.clone(), v.clone());
      }
      if row.has_explicit_tags() {
        open_row_attrs.insert(
          template::TAGGED_ROW_ATTRIBUTE.to_string(),
          Stored::from("true"),
        );
      }
      if let Some(x) = row.x {
        open_row_attrs.insert("x".to_string(), Stored::Dimension(x));
      }
      if let Some(y) = row.y {
        open_row_attrs.insert("y".to_string(), Stored::Dimension(y));
      }
      if let Some(w) = row.cached_width {
        open_row_attrs.insert("cwidth".to_string(), Stored::Dimension(w));
      }
      if let Some(h) = row.cached_height {
        open_row_attrs.insert("cheight".to_string(), Stored::Dimension(h));
      }
      if let Some(d) = row.cached_depth {
        open_row_attrs.insert("cdepth".to_string(), Stored::Dimension(d));
      }
      let open_row_fn = &self.open_row;
      open_row_fn(document, open_row_attrs)?;
      paint::paint(document, row.color.as_ref().or(row.stripe.as_ref()))?;
      for before in row.before.iter() {
        document.absorb(before, None)?;
      }
      for (column, cell) in row.get_columns_mut().iter_mut().enumerate() {
        if cell.skipped {
          continue;
        }
        // Normalize the border attribute
        // Perl: join(' ', sort(map { split(/ */, $_) } $$cell{border}));
        //       $border =~ s/(.) \1/$1$1/g;
        let mut border_chars: Vec<char> =
          cell.border.chars().filter(|c| !c.is_whitespace()).collect();
        border_chars.sort_unstable();
        let mut border = String::new();
        for (idx, &c) in border_chars.iter().enumerate() {
          border.push(c);
          // Space between different consecutive chars, no space between same chars
          if idx + 1 < border_chars.len() && border_chars[idx + 1] != c {
            border.push(' ');
          }
        }
        let open_column_fn = &self.open_column;
        let mut cell_attrs = HashMap::default();
        // Perl Alignment.pm L358-359: pass position/size to openColumn callback
        if let Some(x) = cell.x {
          cell_attrs.insert("x".to_string(), format!("{}", x.px_value(None)));
        }
        if let Some(y) = cell.y {
          cell_attrs.insert("y".to_string(), format!("{}", y.px_value(None)));
        }
        if let Some(w) = cell.cached_width {
          cell_attrs.insert("cwidth".to_string(), format!("{}", w.px_value(None)));
        }
        if let Some(h) = cell.cached_height {
          cell_attrs.insert("cheight".to_string(), format!("{}", h.px_value(None)));
        }
        if let Some(d) = cell.cached_depth {
          cell_attrs.insert("cdepth".to_string(), format!("{}", d.px_value(None)));
        }
        // Perl: always passes align attribute (Alignment.pm L350).
        // A paragraph column (p/m/b/tabularx-X/tabulary — all `Align::Justify`)
        // gets `align="left"` on the `<td>` in Perl, regardless of any `>{}`
        // alignment prefix (the prefix's `\centering`/`\raggedleft` goes on the
        // INNER `<inline-block>`/`<p>`, not the cell). Map the Justify marker
        // (kept for `is_pcol` detection in `\lx@alignment@multicolumn`) to the
        // Perl-faithful `"left"` here on the cell attribute only (cluster-B Kind-B).
        if let Some(ref align) = cell.align {
          let td_align = if *align == Align::Justify {
            "left".to_string()
          } else {
            align.name()
          };
          cell_attrs.insert(String::from("align"), td_align);
        }
        if let Some(ref vattach) = cell.vattach {
          cell_attrs.insert(String::from("vattach"), vattach.clone());
        }
        if let Some(w) = cell.width {
          cell_attrs.insert(String::from("width"), w.to_attribute());
        }
        let mut cssstyle: Vec<String> = vpad_opt
          .map(|vpad| s!("padding-bottom: {vpad}"))
          .into_iter()
          .collect();
        cssstyle.extend(cell.border_color_style());
        if !cssstyle.is_empty() {
          cell_attrs.insert(String::from("cssstyle"), cssstyle.join(";"));
        }
        // Perl: colspan/rowspan attributes for spanning cells
        if cell.colspan.unwrap_or(1) != 1 {
          cell_attrs.insert(String::from("colspan"), cell.colspan.unwrap().to_string());
        }
        if cell.rowspan.unwrap_or(1) != 1 {
          cell_attrs.insert(String::from("rowspan"), cell.rowspan.unwrap().to_string());
        }
        if !border.is_empty() {
          cell_attrs.insert(String::from("border"), border);
        }
        if cell.thead_in_column || cell.thead_in_row {
          let mut thead = String::new();
          if cell.thead_in_column {
            thead.push_str(Axis::Column.name());
            if cell.thead_in_row {
              thead.push(' ');
            }
          }
          if cell.thead_in_row {
            thead.push_str(Axis::Row.name());
          }
          if !thead.is_empty() {
            cell_attrs.insert(String::from("thead"), thead);
          }
        }
        // Perl Alignment.pm L332-347: ltx_nopad_l/ltx_nopad_r CSS classes
        // Based on lspaces/rspaces width relative to 0.2em threshold
        let mut classes: Vec<String> = Vec::new();
        let empty = cell.empty;
        // Perl: $$cell{boxes} — truthy when boxes field is defined (even if empty List)
        let has_boxes = cell.boxes.is_some();
        let mut pre_absorb: Option<Digested> = None;
        let mut post_absorb: Option<Digested> = None;
        if tab_stops {
          // (a column begins at its stop, the text after its own leading space)
          pre_absorb = cell.lspaces.take();
        } else if !ismath {
          // Perl: $lpad = ($$cell{lspaces} ? $$cell{lspaces}->getWidth->valueOf : 0)
          // Perl L338-339: lpad/rpad from lspaces/rspaces width.
          // In Perl, lspaces is populated from the left-scan of digested cell boxes.
          // The left-scan encounters template-injected boxes (vrules, intercol spaces,
          // fills) and extracts spacing. When lspaces is undef, Perl returns 0.
          // In Rust, lspaces is not always populated by extraction (extraction stores
          // None for empty lspaces). We use intercol_reachable_in_before to distinguish:
          // - Regular columns (|l|): \vrule then \lx@intercol → reachable → threshold
          // - @{text} columns: text then \lx@intercol → NOT reachable → 0
          //
          // KNOWN LIMITATION: this fallback over-reports padding for some
          // numprint cells (`\lx@intercol\nprt@begin\ignorespaces`-style
          // before): Perl's extracted lspaces would be undef there → lpad=0 →
          // ltx_nopad_l added; our heuristic returns PADDED → no nopad_l.
          // Naively removing the heuristic regresses 21 other tabular tests
          // because Rust's extraction doesn't always populate lspaces for
          // cases where Perl's would (`|l|`, `|c|`, `|r|`, p/m/X, etc.). The
          // proper fix is to make lspaces extraction reliable to match Perl's
          // left-scan; until then, this heuristic is load-bearing.
          // - `c@{\hskip 0.5cm}c`: the space belongs to the column before; past what that one's padding shows, this one
          //   keeps its own (2506.17492, 2507.00171, 2504.05952; Perl has 8px there for the PDF's 19)
          let lpad = space_width(&cell.lspaces).unwrap_or_else(|| {
            if intercol_reachable_in_before(&cell.before)
              || space_before
                .get(column)
                .is_some_and(|space| *space >= SHOWN_ALONE)
            {
              PADDED
            } else {
              0
            }
          });
          let rpad = space_width(&cell.rspaces).unwrap_or_else(|| {
            // Perl: rpad from rspaces. When not extracted, use template.
            // Only the after tokens determine right padding.
            if template_has_intercol(&cell.after) {
              PADDED
            } else {
              0
            }
          });
          // Perl L340-341: ltx_nopad_l, unless math mode (Perl: `unless $ismath`)
          // After an `@{…}` the space is the author's alone, a `\quad` or the `@`'s own `\hspace`: shown at the width that
          // shows it beside a column space of 6pt, where the page's padding would add to it.
          let author_space = latex_columns
            && cell.lspaces.is_some()
            && !intercol_reachable_in_before(&cell.before)
            && lpad >= SHOWN_ALONE;
          if author_space {
            classes.push("ltx_nopad_l".to_string());
            pre_absorb = cell.lspaces.take();
          } else if !ismath && (!empty || has_boxes) && lpad < PADDED {
            classes.push("ltx_nopad_l".to_string());
          } else if lpad < SHOWN {
            // do nothing — use CSS default padding
          } else {
            pre_absorb = cell.lspaces.take();
          }
          // Perl L344-345: ltx_nopad_r, unless math mode (Perl: `unless $ismath`)
          if !ismath && (!empty || has_boxes) && rpad < PADDED {
            classes.push("ltx_nopad_r".to_string());
          } else if rpad < SHOWN {
            // do nothing — use CSS default padding
          } else {
            post_absorb = cell.rspaces.take();
          }
        }
        classes.splice(0..0, cell.border_dashed_classes());
        if let Some(ref cell_class) = cell.class {
          classes.insert(0, cell_class.clone());
        }
        let class_str: String = classes
          .into_iter()
          .filter(|s| !s.is_empty())
          .collect::<Vec<_>>()
          .join(" ");
        if !class_str.is_empty() {
          cell_attrs.insert(String::from("class"), class_str);
        }
        //       # Which properties do we expose to the constructor?
        //       x      => $$cell{x}, y => $$cell{y},
        //       cached_width => $$cell{cached_width}, cached_height => $$cell{cached_height},
        // cached_depth => $$cell{cached_depth})
        // token-locators: stamp this `td` with the cell's content span before it
        // opens (its content's box_to_absorb is set just below, after the open).
        #[cfg(feature = "token-locators")]
        document.set_current_box_locator(cell_loc(cell));
        cell.cell = open_column_fn(document, cell_attrs)?;
        paint::paint(document, cell.backgroundcolor.as_ref())?;
        // Perl L362: absorb cell content only if !skippable (not just !empty)
        if !cell.skippable {
          let box_ref = cell.boxes.as_ref().unwrap();
          // local $LaTeXML::BOX
          document.set_box_to_absorb(Some(box_ref.clone()));
          // Perl wraps cell content in XMArg for math alignments, but NOT for _Capture_ columns
          // (_Capture_ is not in the schema, so Perl's openElement validation prevents XMArg there)
          let cur_qname = get_node_qname(document.get_node());
          let wrap_xmarg =
            ismath && !crate::common::arena::with(cur_qname, |s| s.ends_with("_Capture_"));
          if wrap_xmarg {
            // Hacky! Perl Alignment.pm:372 `rule => 'Anything,'`: the trailing comma lets
            // parse_single set a cell's closing punctuation aside as presentation.
            document.open_element("ltx:XMArg", Some(string_map!("rule" => "Anything,")), None)?;
          }
          // Perl L365: absorb pre-spacing (lspaces > 1.5em)
          if let Some(ref pre) = pre_absorb {
            document.absorb(pre, None)?;
          }
          // In math mode, absorb lspaces as content (creates XMHint for \quad etc.)
          // This is needed for the math parser to convert XMHint → lpadding.
          if ismath
            && pre_absorb.is_none()
            && let Some(ref lsp) = cell.lspaces
          {
            document.absorb(lsp, None)?;
          }
          document.absorb(box_ref, None)?;
          // Perl L367: absorb post-spacing (rspaces > 1.5em)
          if let Some(ref post) = post_absorb {
            document.absorb(post, None)?;
          }
          // (a math cell's own space at its end is content too, `x\;&=y` in an `aligned`; a LaTeX template
          // (`suffix_at`) mixes its own `@{…}` and `\arraycolsep` with it, for which the page's column gap stands)
          if wrap_xmarg
            && cell.suffix_at.is_none()
            && let Some(ref rsp) = cell.rspaces
          {
            document.absorb(rsp, None)?;
          }
          if wrap_xmarg {
            // Hacky!
            document.close_element("ltx:XMArg")?;
          }
          // expire local $LaTeXML::BOX
          document.expire_box_to_absorb();
        } else if let Some(ref boxes) = cell.boxes {
          // Cell is skippable but may contain preserved boxes (e.g. \label wrapped
          // in \lx@hidden@noalign with alignmentPreserve=true). These boxes need
          // to be absorbed so their constructors run (e.g. \label sets labels= on
          // the parent equation element via float_to_label).
          // In Perl, \hfil from the template contributes cell width, making such
          // cells non-skippable. In Rust, \hfil doesn't contribute width.
          for item in boxes.unlist() {
            if item.get_property_bool("alignmentPreserve") {
              document.absorb(&item, None)?;
            }
          }
        }
        let close_column_fn = &self.close_column;
        close_column_fn(document)?;
      }
      for after in row.after.iter() {
        document.absorb(after, None)?;
      }
      let close_row_fn = &self.close_row;
      close_row_fn(document)?;
    }
    let close_container_fn = &self.close_container;
    let node_opt = close_container_fn(document)?;

    // If we're not nested inside another tabular
    // [This should be an afterConstruct somewhere?]
    // If requested to guess headers & we're not nested inside another tabular
    if let Some(mut node) = node_opt {
      if document
        .findnodes("ancestor::ltx:tabular", Some(&node))
        .is_empty()
      {
        let hashead = !document
          .findnodes("descendant::ltx:td[@thead]", Some(&node))
          .is_empty();
        // If requested && no cells are already marked as being thead, apply heuristic
        let guess_headers = self
          .properties
          .get("guess_headers")
          .map(|v| !matches!(v, Stored::Bool(false)))
          .unwrap_or(false);
        let painted = paint::painted_nodes(self);
        if guess_headers && !hashead {
          let whole = paint::leave_out_paint(self)?;
          let guessed = guess_alignment_headers(document, &mut node, self, &painted);
          paint::put_back_paint(self, whole);
          guessed?;
        }
        // Otherwise, if not a math array, group thead & tbody rows
        // TODO: Re-design asking the outer Whatsit about "!body->isMath"
        else if hashead && !ismath {
          // in case already marked w/thead|tbody
          alignment_regroup_rows(document, &node, &painted)?;
        }
      }
      Ok(vec![node])
    } else {
      Ok(Vec::new())
    }
  }
}

impl Debug for Alignment {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(
      f,
      "Alignment{{template:{:?}, properties:{:?}, rows:{:?} }}",
      self.template, self.properties, self.rows
    )
  }
}

impl Display for Alignment {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{self:?}") }
}
impl PartialEq for Alignment {
  fn eq(&self, other: &Alignment) -> bool {
    // TODO: Is it enough to compare the owned template?
    self.template == other.template
  }
}

//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
// Dealing with templates

// newcolumntype
//  defines \NC@rewrite@<char>
//    As macro
//    or "constructor" (or just sub that creates a column)

/// a reader for the Template parameter type
pub fn read_alignment_template() -> Result<Template> {
  gullet::skip_spaces()?;
  local_build_template(Template::default());
  let mut tokens = vec![T_BEGIN!()];
  // The template is its argument: a balanced group (latex.ltx `\@mkpream`
  // takes `#1`; tex.web's preamble ends at its `}`), or a single token,
  // parsed in a mouth of its own. A column type that takes an argument at
  // the template's end (`{cp}`, `{c@}`) then finds that end, not the document
  // after it (Perl reads the template from the document, Alignment.pm:895-921,
  // KNOWN_PERL_ERRORS #292; pdflatex "Missing p-arg in array arg"). Repro
  // `kernel-alignment/tabular_template_missing_argument.tex`.
  let template = match gullet::read_token()? {
    Some(open) if open.get_catcode() == Catcode::BEGIN => {
      gullet::read_balanced(ExpansionLevel::Off, false, false)?
    },
    Some(single) => Tokens::new(vec![single]),
    None => Tokens::default(),
  };
  // A sourceless mouth, which the locator walk passes over (Perl getLocator
  // skips a mouth with no source, Gullet.pm:150-157), so the template's
  // diagnostics point into the document. The template's braces, read above,
  // still enclose it: TeX scans the preamble as a macro argument inside
  // `\@mkpream`'s `\edef` (latex.ltx:16632), so an `&` in it never ends an
  // enclosing alignment's cell.
  empty_column_rewrite_accumulator()?;
  increment_align_group_count();
  let parsed = gullet::reading_from_mouth(Mouth::create("", MouthOptions::default())?, || {
    gullet::unread(template);
    parse_alignment_template_tokens()
  });
  decrement_align_group_count();
  parsed?;
  tokens.push(T_END!());
  with_current_build_template(|template_opt| {
    let t = template_opt.unwrap();
    t.set_reversion(Tokens::new(tokens));
    // Perl Alignment.pm:923: $BUILD_TEMPLATE->finish
    t.finish();
  });
  Ok(take_build_template().unwrap())
}

/// Empties `\@temptokena`, the accumulator array.sty's column-type search
/// rewrites the preamble into: `\NC@do` empties it before every search
/// (array.sty:361), `\NC@` appends the preamble read before the column type
/// (array.sty:351-352), and a package's own `\NC@rewrite@<c>` reads it back
/// (rccol.sty `\rc@rewrite@@@`: `\edef…{\the\@temptokena>{…}c<{…}}`). This
/// reader has already taken that prefix as columns, so the faithful value is
/// empty — not what a package left there at load time: natbib's `\appdef`
/// (natbib.sty:163-166) leaves its last argument, which `\the\@temptokena`
/// spliced into rccol's `R` column, its `\@bibibid@` swallowing the `>` and the
/// cell code then expanded here until `Fatal:Timeout:PushbackLimit` (1101.1265,
/// 0812.2309, 2609.37147). A local assignment: the environment's group bounds
/// it, as `\@mkpream`'s `\@temptokena{#1}` (array.sty:393) is bounded.
fn empty_column_rewrite_accumulator() -> Result<()> {
  let cs = T_CS!("\\@temptokena");
  if let Some(defn) = lookup_definition(&cs)?
    && defn.is_register()
    && matches!(defn.value_of(Vec::new()), Some(crate::definition::register::RegisterValue::Tokens(ref toks)) if !toks.is_empty())
  {
    defn.set_value(
      crate::definition::register::RegisterValue::Tokens(Tokens::default()),
      None,
      Vec::new(),
    )?;
  }
  Ok(())
}

/// The column-type loop of [`read_alignment_template`], reading the template
/// from the mouth it was given until that mouth is empty.
fn parse_alignment_template_tokens() -> Result<()> {
  while let Some(op) = gullet::read_token()? {
    let cc = op.get_catcode();
    if cc == Catcode::SPACE || cc == Catcode::END {
    } else {
      match lookup_expandable(&T_CS!(s!("\\NC@rewrite@{op}")), None)? {
        Some(defn) => run_column_type(&op, defn.as_ref())?,
        _ => {
          if cc == Catcode::BEGIN {
            let balanced_arg = gullet::read_balanced(ExpansionLevel::Off, false, false)?;
            // array.sty:356-362 rewrites a letter outside braces only, `\@testpach` (:56-81) then takes `{c}` as the
            // primitive column: `\newcolumntype{c}{>{\bfseries}{c}}` does not name itself (2401.06008).
            if let [letter] = balanced_arg.unlist_ref().as_slice()
              && let Some(defn) =
                lookup_expandable(&primitive_column_name(&letter.to_string()), None)?
            {
              run_column_type(letter, defn.as_ref())?;
            } else if !balanced_arg.is_empty() {
              gullet::unread(balanced_arg);
            }
          } else if cc.is_active_or_cs()
            && let Some(defn) = lookup_expandable(&op, Some(false))?
            // Everything `\edef` expands, EXCEPT the three that reorder or
            // scan for a terminator: a `\csname`/`\expandafter`/`\noexpand`
            // reached here is almost always the "safety valve" below having
            // over-read past an unknown column's `{arg}` (Perl Alignment.pm:906
            // shares the over-read); invoking `\csname` then scanned for an
            // `\endcsname` far outside the template (its own mouth now ends
            // the scan there) — nicematrix/nicematrix
            // 109 → 1002 errors + Fatal (`V{3cm}` before the binding
            // registered `V`). Bounded primitives (`\string`, `\number`,
            // `\romannumeral`, `\the`, `\meaning`) are what a class's
            // `\edef\pt@format{\string#1}` (aguplus.cls:314) relies on.
            && !op.with_str(|s| matches!(s, "\\csname" | "\\expandafter" | "\\noexpand"))
          {
            // Macro-valued column specs: real `\@mkpream` FULLY edef-expands
            // the preamble before classification (latex.ltx L16610-16644,
            // `\@xexpast`'s `\edef\reserved@a{#1}` under
            // `\let\protect\@unexpandable@protect`), so
            // `\begin{tabular}{|l|\mycol|}` with `\def\mycol{c|}` is valid
            // LaTeX. `Some(false)` filters protected defs — the exact
            // analogue of the `\@unexpandable@protect` shield. Perl's
            // ReadAlignmentTemplate (Alignment.pm L895-921) reads unexpanded
            // and drops the CS (shared failure; pdflatex clean). Witness:
            // dijkstra-fr `\dijk_last_col_type` (noexpand-protected by
            // design in dijkstra.sty's `\edef\dijk_tab`, L245-258) — 7
            // extra-`&` errors. Iterated re-read = full edef semantics.
            gullet::unread(defn.invoke(true)?);
          } else {
            Warn!("unexpected", op, s!("Unrecognized tabular template {op:?}"));
          }
        },
      }
    }
  }
  Ok(())
}

/// Runs the column type `defn` the template names by `op`.
fn run_column_type(op: &Token, defn: &dyn crate::definition::Definition) -> Result<()> {
  if takes_required_argument(defn) && template_is_exhausted()? {
    // The template ended where the column type wanted its argument:
    // latex.ltx `\@mkpream` ends on class 2/3, "Missing @-exp/p-arg in
    // array arg" (latex.ltx:16643-16644, `\@preamerr` 8997-9003); array
    // "Missing arg: token ignored" (array.sty:331, 414). The column is
    // dropped, as array drops it.
    Error!(
      "expected",
      op,
      s!(
        "Missing argument of the column type '{op}' at the end of the tabular template; token ignored"
      )
    );
    return Ok(());
  }
  let invoked = crate::parameter::dropping_argument_tails(crate::parameter::IN_EVERY_CELL, || {
    defn.invoke(true)
  })?;
  gullet::unread(invoked);
  Ok(())
}

/// Where `\newcolumntype` keeps the primitive column `letter` a document redefines (`parse_alignment_template_tokens`).
pub fn primitive_column_name(letter: &str) -> Token { T_CS!(s!("\\lx@NC@primitive@{letter}")) }

/// Whether `defn` reads an argument it cannot do without (any parameter that
/// is neither optional nor valueless).
fn takes_required_argument(defn: &dyn crate::definition::Definition) -> bool {
  defn.get_parameters().is_some_and(|params| {
    params
      .get_parameters()
      .iter()
      .any(|p| !p.optional && !p.novalue)
  })
}

/// Whether the template's mouth has nothing left but spaces (which a template
/// ignores).
fn template_is_exhausted() -> Result<bool> {
  match gullet::read_non_space()? {
    Some(token) => {
      gullet::unread_one(token);
      Ok(false)
    },
    None => Ok(true),
  }
}

pub fn parse_alignment_template(spec: &str) -> Result<Template> {
  let reader_mouth = Mouth::new(&s!("{{{spec}}}"), None)?;
  gullet::reading_from_mouth(reader_mouth, read_alignment_template)
}

pub fn matrix_template() -> Template {
  Template::new(TemplateConfig {
    repeated: vec![Cell {
      before: Some(Tokens!(T_CS!("\\hfil"))),
      after: Some(Tokens!(T_CS!("\\hfil"))),
      ..Cell::default()
    }],
    ..TemplateConfig::default()
  })
}

//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
// Experimental alignment heading heuristications.
//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
// We attempt to recognize patterns of rows/columns that indicate which might be headers.
// We'll characterize the cells by alignment, content and borders.
// Then, assuming that headers will be first and be noticably `different' from data lines,
// and also that the data lines will have similar structure,  we'll attempt to
// recognize groups of header lines and groups data lines, possibly alternating.

/// The mapping of the template tokens a binding's column rule puts between the columns besides `\vrule` (colortbl's
/// paint, arydshln's `\lx@adl@vdashrule`), filled by [`declare_column_rule_token`].
const COLUMN_RULE_TOKENS: &str = "COLUMN_RULE_TOKENS";

/// Declares `cs` a token of a column rule, which the template scans skip as they skip `\vrule`.
pub fn declare_column_rule_token(cs: &str) { assign_mapping(COLUMN_RULE_TOKENS, cs, Some(true)); }

/// Whether a column template token draws (or paints) a column rule the cell-edge scan strips: `\vrule` or a token a
/// binding declared ([`declare_column_rule_token`]).
pub fn is_column_rule_token(name: &str) -> bool {
  name == "\\vrule" || lookup_mapping_sym(crate::pin!("COLUMN_RULE_TOKENS"), name).is_some()
}

/// Check if \lx@intercol in the before tokens is reachable by the left-scan.
/// The left-scan skips: isVerticalRule (\vrule), \relax, isFill (\hfil/\hfill),
/// isSpace, isHorizontalRule, alignmentSkippable, Comment.
/// It STOPS at real content (like text from @{text}).
/// For `\vrule\relax\lx@intercol\hfil`: reachable (vrule is skippable).
/// For `@{1}\lx@intercol\hfil`: NOT reachable ("1" blocks the scan).
fn intercol_reachable_in_before(tokens: &Option<Tokens>) -> bool {
  if let Some(toks) = tokens {
    for tok in toks.unlist_ref() {
      let s = tok.to_string();
      if s == "\\lx@intercol" || s.contains("intercol") {
        return true;
      }
      // These are skippable by the left-scan in Perl's extractAlignmentColumn
      if s == "\\relax"
        || s == "\\hfil"
        || s == "\\hfill"
        || s == "\\hskip"
        || s == "\\lx@column@trimright"
        || is_column_rule_token(&s)
      {
        continue;
      }
      // Any other token blocks the scan
      return false;
    }
  }
  false
}

/// Check if template tokens contain \lx@intercol (intercolumn spacing).
/// This ignores \hfil/\hfill, which are alignment fill.
/// \lx@intercol indicates actual intercolumn padding; \hfil is just centering.
/// For @{}c@{} columns, \lx@intercol is disabled but \hfil remains.
fn template_has_intercol(tokens: &Option<Tokens>) -> bool {
  if let Some(toks) = tokens {
    for tok in toks.unlist_ref() {
      let s = tok.to_string();
      if s == "\\lx@intercol" || s.contains("intercol") {
        return true;
      }
    }
  }
  false
}

fn guess_alignment_headers(
  document: &mut Document,
  table: &mut Node,
  alignment: &mut Alignment,
  painted: &[Node],
) -> Result<()> {
  // Assume that headers don't make sense for nested tables.
  // OR Maybe we should only do this within table environments???
  if !document
    .findnodes("ancestor::ltx:tabular", Some(table))
    .is_empty()
  {
    return Ok(());
  }
  let tag = get_node_qname(table);
  // TODO
  //   Debug(('=' x 50) . "\nGuessing alignment headers for "
  //       . (($x = $document->findnode('ancestor-or-self::*[@xml:id]', $table)) ?
  // $x->getAttribute('xml:id') : $tag))     if $LaTeXML::DEBUG{alignment};

  let ismath = tag == crate::pin!("ltx:XMArray");
  let reversed = false;
  // Attempt to recognize header lines.
  // Build a view of the table by extracting the rows, collecting & characterizing each cell.
  classify_alignment_rows(alignment);

  {
    let mut rows = collect_alignment_rows(alignment);
    if rows.is_empty() {
      return Ok(());
    }
    alignment_characterize_lines(document, Axis::Row, false, rows.as_mut_slice())?;
  }
  // Flip the rows around to produce a column view.
  {
    let mut cols = collect_alignment_columns(alignment);
    if cols.is_empty() {
      return Ok(());
    }
    // This usually does something unpleasant
    alignment_characterize_lines(document, Axis::Column, false, cols.as_mut_slice())?;
  }

  // Did we go overboard?
  let rows = collect_alignment_rows(alignment);
  let mut n_h = 0;
  let mut n_d = 0;
  for r in rows.iter() {
    for c in r {
      match c.cell_type {
        Some('h') => n_h += 1,
        Some('d') => n_d += 1,
        Some(other) => panic!("unexpected cell_type {}", other),
        None => {},
      }
    }
  }
  // dbg!((n_h, n_d));
  //   Debug("$n{h} header, $n{d} data cells") if $LaTeXML::DEBUG{alignment};
  if n_d == 1 {
    // Or any other heuristic?
    n_h = 0;
    for r in rows {
      for c in r {
        c.cell_type = Some('d');
        if let Some(ref mut cell) = c.cell {
          cell.remove_attribute("thead")?;
        }
      }
    }
  }
  // Regroup the rows into thead & tbody elements.
  // But not if it's a math array, or if reversed (since browsers get confused?)
  if !ismath && !reversed {
    alignment_regroup_rows(document, table, painted)?;
  }
  if n_h > 0 {
    // Found some headers?
    document.add_class(table, "ltx_guessed_headers")?;
  }

  //   # Debugging report!
  //   summarize_alignment([@rows], [@cols]) if $LaTeXML::DEBUG{alignment};
  Ok(())
}

//======================================================================
// Regroup the rows into thead, tbody & tfoot
// Any leading rows, all of whose cells have attribute thead should be in thead.
// UNLESS any of them have a rowspan that extends PAST the end of the thead!!!!
// trailing rows marked as thead go into tfoot.
// (a row without content, `painted`, goes with the head row after it)
fn alignment_regroup_rows(document: &mut Document, table: &Node, painted: &[Node]) -> Result<()> {
  let mut rows = document.findnodes("ltx:tr", Some(table));
  // `heads` is bounded by the initial thead-candidate rows; pre-size
  // to `rows.len()` as a conservative upper bound.
  let mut heads = Vec::with_capacity(rows.len());
  let mut maxreach = 0;
  let is_head = |cells: &[Node]| cells.iter().all(|cell| cell.has_attribute("thead"));
  // Scan initial rows as potential thead. A row that shows by its paint alone is no head by itself: it stands in the
  // head when it is marked as one (`\endhead`), when a head follows it, or when a head's span reaches over it.
  while let Some(at) = rows
    .iter()
    .position(|row| !painted.contains(row) || is_head(&document.findnodes("ltx:td", Some(row))))
  {
    let cells = document.findnodes("ltx:td", Some(&rows[at]));
    // Non header cells, done.
    if !is_head(&cells) {
      break;
    }
    heads.extend(rows.drain(..at));
    let line = heads.len();
    heads.push(rows.remove(0));
    for cell in cells {
      // Malformed/non-numeric rowspan silently degrades to 0 — matches Perl's
      // lax numeric coercion and prevents crashes on unusual input XML.
      let this_rowspan = cell
        .get_attribute("rowspan")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        + line;
      if this_rowspan > maxreach {
        maxreach = this_rowspan;
      }
    }
  }
  while maxreach > heads.len() && rows.first().is_some_and(|row| painted.contains(row)) {
    heads.push(rows.remove(0));
  }
  if maxreach > heads.len() {
    // rowspan crossed over thead boundary! Put head rows back at the FRONT of body rows.
    heads.append(&mut rows);
    rows = std::mem::take(&mut heads);
  }
  // scan trailing rows as potential tfoot
  let mut foots = VecDeque::new();
  while !rows.is_empty() {
    let cells = document.findnodes("ltx:td", Some(rows.last().unwrap()));
    // Non header cells, done.
    if !is_head(&cells) {
      break;
    }
    foots.push_front(rows.pop().unwrap())
  }
  if !heads.is_empty() {
    document.wrap_nodes("ltx:thead", heads)?;
  }
  if !rows.is_empty() {
    document.wrap_nodes("ltx:tbody", rows)?;
  }
  if !foots.is_empty() {
    document.wrap_nodes("ltx:tfoot", foots.into_iter().collect())?;
  }
  Ok(())
}

//======================================================================
/// Setup a View of the alignment, with characterized cells, for analysis -- modifying it in place.
fn classify_alignment_rows(alignment: &mut Alignment) {
  let mut ncols = 0;
  for arow in &mut alignment.rows {
    let n = arow.get_columns().len();
    if n > ncols {
      ncols = n;
    }
  }
  // eprintln!("classify_alignment_rows: {} rows, max {} cols", alignment.rows.len(), ncols);
  let (mut h, mut v) = (false, false);
  for arow in alignment.rows.iter_mut() {
    let cols = arow.get_columns_mut();
    let this_row_len = cols.len();
    // eprintln!("  row {_ri}: {this_row_len} cols");
    for col in cols.iter_mut() {
      col.cell_type = Some('d');
      col.content_class = Some(
        // Assume mixed content for any justified cell???
        if col.align == Some(Align::Justify) {
          ColumnSpec::MathAltText
        } else if col.cell.is_some() {
          classify_alignment_cell(col.cell.as_ref().unwrap())
        } else {
          ColumnSpec::Unknown
        },
      );
      // eprintln!("    cell: cell={}, class={:?}, border='{}'", col.cell.is_some(),
      // col.content_class, col.border);
      col.content_length = Some(if col.content_class == Some(ColumnSpec::Graphics) {
        1000
      } else if col.cell.is_some() {
        shown_text(col.cell.as_ref().unwrap()).chars().count()
      } else {
        0
      });
      let (mut border_top, mut border_bottom, mut border_left, mut border_right) = (0, 0, 0, 0);
      for c in col.border.chars() {
        match c {
          'l' | 'L' => border_left += 1,
          'r' | 'R' => border_right += 1,
          't' | 'T' => border_top += 1,
          'b' | 'B' => border_bottom += 1,
          _ => {}, // spaces etc.
        }
      }
      // Note: once h and v are set as true on any row, they remain globally true.
      if (border_top > 0) || (border_bottom > 0) {
        h = true;
      }
      if (border_right > 0) || (border_left > 0) {
        v = true;
      }
      col.border_top = Some(border_top);
      col.border_bottom = Some(border_bottom);
      col.border_left = Some(border_left);
      col.border_right = Some(border_right);
    }
    // pad the columns out.
    let to_pad = ncols - this_row_len;
    if to_pad > 0 {
      for _ in 0..to_pad {
        let col = Cell {
          align: Some(Align::Center),
          cell_type: Some('d'),
          content_class: Some(ColumnSpec::Empty),
          content_length: Some(0),
          ..Cell::default()
        };
        cols.push(col);
      }
    }
  }
  // Copy the characterizations to spanned cells, and move the outer borders of
  // span-origin cells onto their last spanned column/row.
  // Perl: collect_alignment_rows (Alignment.pm L1070-1093). This MUST run
  // in-place and sequentially: Perl mutates the shared row array as it scans,
  // so when it reaches a colspan-covered cell it reads the right border that
  // the spanning cell just wrote (and writes it back), keeping the bar on the
  // span boundary. An earlier Rust port DEFERRED these assignments (collected
  // them, applied after the loop) to sidestep cross-row borrow conflicts —
  // which broke that read-after-write chain: a `\multicolumn` lost the vertical
  // bar on its spanned-over neighbor, and the following cell lost the matching
  // left border. That inflated the row-difference score in alignment_compare
  // and defeated guess_alignment_headers on the common "header row over a
  // \multicolumn data row" table. Index-based single-cell access keeps each
  // &mut borrow scoped to one statement, so we can update in place faithfully.
  // Out-of-bounds spans (malformed rowspan/colspan past the table edge) are
  // skipped rather than auto-vivified as Perl would.
  let nrows_pre = alignment.rows.len();
  for r in 0..nrows_pre {
    let row_len = alignment.rows[r].get_columns().len();
    for c in 0..row_len {
      let (rs, cs, ca, cc, cl, rb, bb) = {
        let cell = &mut alignment.rows[r].get_columns_mut()[c];
        let rs = cell.rowspan.unwrap_or(1);
        let cs = cell.colspan.unwrap_or(1);
        let ca = cell.align.clone();
        let cc = cell.content_class;
        let cl = cell.content_length;
        let rb = cell.border_right;
        cell.border_right = Some(0);
        let bb = cell.border_bottom;
        cell.border_bottom = Some(0);
        (rs, cs, ca, cc, cl, rb, bb)
      };
      // colspan: copy characterizations to spanned-over cells in this row
      for sc in 1..cs {
        if let Some(cell) = alignment.rows[r].get_columns_mut().get_mut(c + sc) {
          cell.align = ca.clone();
          cell.content_class = cc;
          cell.content_length = cl;
        }
      }
      // rowspan: copy characterizations to cells covered in the rows below
      for sr in 1..rs {
        if r + sr >= nrows_pre {
          break;
        }
        for sc in 0..cs {
          if let Some(cell) = alignment.rows[r + sr].get_columns_mut().get_mut(c + sc) {
            cell.align = ca.clone();
            cell.content_class = cc;
            cell.content_length = cl;
          }
        }
      }
      // move the outer right border onto the last spanned column (every spanned row)
      for sr in 0..rs {
        if r + sr >= nrows_pre {
          break;
        }
        if let Some(cell) = alignment.rows[r + sr].get_columns_mut().get_mut(c + cs - 1) {
          cell.border_right = rb;
        }
      }
      // move the outer bottom border onto the last spanned row (every spanned column)
      if r + rs - 1 < nrows_pre {
        for sc in 0..cs {
          if let Some(cell) = alignment.rows[r + rs - 1].get_columns_mut().get_mut(c + sc) {
            cell.border_bottom = bb;
          }
        }
      }
    }
  }
  // Now, do some border massaging...
  // Empty-alignment guard: if ncols==0 (no columns in any row), there are no
  // borders to massage. Skip the whole block to avoid out-of-bounds panics on
  // `cols[0]` (witness: astro-ph0006087, garmire.tex deluxetable input).
  if ncols == 0 {
    return;
  }
  for row in alignment.rows.iter_mut() {
    let cols = row.get_columns_mut();
    cols[0].border_left = Some(if v { 1 } else { 0 });
    if ncols > 1 {
      if cols[1].border_left.unwrap_or(0) > 0 {
        cols[0].border_right = cols[1].border_left;
      }
      if cols[ncols - 2].border_right.unwrap_or(0) > 0 {
        cols[ncols - 1].border_left = cols[ncols - 2].border_right;
      }
    }
    cols[ncols - 1].border_right = Some(if v { 1 } else { 0 });
  }
  let nrows = alignment.rows.len();
  for c in 0..ncols {
    alignment.rows[0].get_columns_mut()[c].border_top = Some(if h { 1 } else { 0 });
    if nrows > 1 {
      if let Some(bt) = alignment.rows[1].get_columns_mut()[c].border_top
        && bt > 0
      {
        // only set if border is inked
        alignment.rows[0].get_columns_mut()[c].border_bottom = Some(bt);
      }
      if let Some(bb) = alignment.rows[nrows - 2].get_columns_mut()[c].border_bottom
        && bb > 0
      {
        // only set if border is inked
        alignment.rows[nrows - 1].get_columns_mut()[c].border_top = Some(bb);
      }
    }
    alignment.rows[nrows - 1].get_columns_mut()[c].border_bottom = Some(if h { 1 } else { 0 });
  }
  // Perl Alignment.pm L1106-1112: propagate inked interior borders between
  // adjacent interior cells (top←above.bottom, bottom←below.top,
  // left←left.right, right←right.left). Edge rows/cols are excluded (loop
  // bounds 1..n-1), matching Perl; their outer borders were handled above.
  for r in 1..nrows - 1 {
    for c in 1..ncols - 1 {
      if let Some(bb) = alignment.rows[r - 1].get_columns_mut()[c].border_bottom
        && bb > 0
      {
        // only set if border is inked
        alignment.rows[r].get_columns_mut()[c].border_top = Some(bb);
      }
      if let Some(bt) = alignment.rows[r + 1].get_columns_mut()[c].border_top
        && bt > 0
      {
        // only set if border is inked
        alignment.rows[r].get_columns_mut()[c].border_bottom = Some(bt);
      }
      if let Some(br) = alignment.rows[r].get_columns_mut()[c - 1].border_right
        && br > 0
      {
        // only set if border is inked
        alignment.rows[r].get_columns_mut()[c].border_left = Some(br);
      }
      if let Some(bl) = alignment.rows[r].get_columns_mut()[c + 1].border_left
        && bl > 0
      {
        // only set if border is inked
        alignment.rows[r].get_columns_mut()[c].border_right = Some(bl);
      }
    }
  }
  // debug info
  // eprintln!("Cell characterizations:");
  // for (row_index,row) in alignment.rows.iter().enumerate() {
  //   for (col_index, cell) in row.get_columns().iter().enumerate() {
  //     eprintln!("[{row_index},{col_index}]=>{}{}{} {} {} => {}{}{}{}",
  //       cell.cell_type.as_ref().unwrap_or(&'?'),
  //       cell.align.as_ref().map(|a| a.char_code()).unwrap_or(' '),
  //       cell.content_class.map(|a| a.to_string()).unwrap_or_else(|| String::from("?")),
  //       cell.content_length.unwrap_or(0),
  //       cell.border,
  //       if cell.border_top.unwrap_or(0) > 0 { "t" } else { "" },
  //       if cell.border_right.unwrap_or(0) > 0  { "r" } else { "" },
  //       if cell.border_bottom.unwrap_or(0) > 0 { "b" } else { "" },
  //       if cell.border_left.unwrap_or(0) > 0 { "l" } else {""}
  //     );
  //   }
  // }
}

fn collect_alignment_rows(alignment: &mut Alignment) -> Vec<Vec<&mut Cell>> {
  alignment
    .rows
    .iter_mut()
    .map(|x| x.get_columns_mut().iter_mut().collect())
    .collect()
}

fn collect_alignment_columns(alignment: &mut Alignment) -> Vec<Vec<&mut Cell>> {
  let mut row_cells: Vec<_> = alignment
    .rows
    .iter_mut()
    .map(|r| r.get_columns_mut().iter_mut())
    .collect();
  let n_cols = row_cells[0].len();
  let n_rows = row_cells.len();
  let mut columns = Vec::with_capacity(n_cols);
  for _ in 0..n_cols {
    let mut column = Vec::with_capacity(n_rows);
    for row_iter in row_cells.iter_mut() {
      column.push(row_iter.next().unwrap());
    }
    columns.push(column);
  }
  columns
}

/// Return one of: i(nteger), t(ext), m(ath), ? (unknown) or '_' (empty) (or some combination)
///  or 'mx' for alternating text & math.
fn classify_alignment_cell(xcell: &Node) -> ColumnSpec {
  let content = shown_text(xcell);
  let mut inferred_classes: Vec<ColumnSpec> = Vec::new();
  // Perl L1123: /^[\s\d]+$/ — Perl \d is ASCII-only (0-9).
  // Also include mathematical double-struck digits (U+1D7D8-U+1D7E1, 𝟘-𝟡) since these
  // are font-decoded equivalents of ASCII 0-9 in blackboard bold fonts. In Perl, these
  // appear as ASCII digits with font attributes; in Rust they're Unicode codepoints.
  // Exclude circled/enclosed numerals (❶❷❸ U+2776-, ①②③ U+2460-) which are symbols.
  if !content.is_empty()
    && content
      .chars()
      .all(|c| c.is_whitespace() || c.is_ascii_digit() || ('\u{1D7D8}'..='\u{1D7E1}').contains(&c))
  {
    inferred_classes.push(ColumnSpec::Integer);
  } else {
    let mut nodes = xcell.get_child_nodes();
    while !nodes.is_empty() {
      let ch = nodes.remove(0);
      match ch.get_type() {
        Some(NodeType::TextNode) => {
          let text = ch.get_content();
          if !(text.chars().all(|c| c.is_whitespace())
            || (inferred_classes.first() == Some(&ColumnSpec::Math)
              && SINGLE_PUNCT.is_match(&text)))
          {
            inferred_classes.push(ColumnSpec::Text);
          }
        },
        Some(NodeType::ElementNode) if !is_empty_anchor(&ch) => {
          with_node_qname(&ch, |chtag| match chtag {
            "ltx:text" => {
              // Perl L1136-1137: $class .= 't' unless $class eq 't'
              // Only skip if the LAST class was also Text (not just first).
              // This preserves "tt" for cells with two text elements.
              if inferred_classes.last() != Some(&ColumnSpec::Text) {
                inferred_classes.push(ColumnSpec::Text);
              }
            },
            "ltx:graphics" => {
              if inferred_classes.first() != Some(&ColumnSpec::Graphics) {
                inferred_classes.push(ColumnSpec::Graphics);
              }
            },
            "ltx:Math" => {
              if inferred_classes.first() != Some(&ColumnSpec::Math) {
                inferred_classes.push(ColumnSpec::Math);
              }
            },
            "ltx:XMText" => {
              if inferred_classes.first() != Some(&ColumnSpec::Text) {
                inferred_classes.push(ColumnSpec::Text);
              }
            },
            "ltx:XMArg" | "ltx:inline-block" | "ltx:p" => {
              // Transparent containers: look through to classify children.
              // Perl's beAbsorbed creates <text> directly in td; Rust wraps in
              // <inline-block><p> from {turn}/{rotate}. Treat these as transparent
              // so the classification matches Perl's view of the cell content.
              let mut children = ch.get_child_nodes();
              children.append(&mut nodes);
              nodes = children;
            },
            other if other.starts_with("ltx:XM") => {
              if inferred_classes.first() != Some(&ColumnSpec::Math) {
                inferred_classes.push(ColumnSpec::Math);
              }
            },
            _ => {
              if inferred_classes.is_empty() {
                inferred_classes.push(ColumnSpec::Unknown);
              }
            },
          })
        },
        _ => {},
      }
    }
  }

  // check if we have alternating math-and-text or text-and-math (only if 2+ classes)
  if inferred_classes.len() > 1 {
    let mut alt_peekable = inferred_classes.iter().peekable();
    let mut is_alternating = true;
    while let Some(c) = alt_peekable.next() {
      match c {
        ColumnSpec::Math | ColumnSpec::Integer => {
          if let Some(peek) = alt_peekable.peek()
            && !matches!(peek, ColumnSpec::Text)
          {
            is_alternating = false;
            break;
          }
        },
        ColumnSpec::Text => {
          if let Some(peek) = alt_peekable.peek()
            && !matches!(peek, ColumnSpec::Math | ColumnSpec::Integer)
          {
            is_alternating = false;
            break;
          }
        },
        _ => {
          is_alternating = false;
          break;
        },
      }
    }
    if is_alternating {
      inferred_classes = vec![ColumnSpec::MathAltText];
    }
  }
  // Default to empty and return
  if inferred_classes.is_empty() {
    ColumnSpec::Empty
  } else if inferred_classes.len() == 1 {
    inferred_classes[0]
  } else {
    // Perl L1151: multi-class detection.
    // "tt" (all Text) → MultiText, mixed math+text → MathAltText
    let all_text = inferred_classes
      .iter()
      .all(|c| matches!(c, ColumnSpec::Text));
    if all_text {
      ColumnSpec::MultiText
    } else {
      ColumnSpec::Unknown
    }
  }
}

//======================================================================
// Scan pairs of rows/columns attempting to recognize differences that
// might indicate which are headers and which are data.
// Warning: This section is full of "magic numbers"
// guessed by sampling various test cases.

const MIN_ALIGNMENT_DATA_LINES: usize = 1; //  (or 2?) [CONSTANT]
const MAX_ALIGNMENT_HEADER_LINES: usize = 4; // [CONSTANT]

// We expect to find header lines at the beginning, noticably different from the eventual data
// lines. Both header lines and data lines can consist of several neighboring lines.
// Check that header lines are `similar' to each other.  So, the strategy is to look
// for a `hump' in the line differences and consider blocks containing these lines to be potential
// headers.

fn alignment_characterize_lines(
  document: &mut Document,
  axis: Axis,
  reversed: bool,
  lines: &mut [Vec<&mut Cell>],
) -> Result<()> {
  let n = lines.len();
  if n < 2 {
    return Ok(());
  }
  // eprintln!("Characterizing {n} {}", if axis == Axis::Row {"rows"} else {"columns"});

  // Establish a scale of differences for the table.
  let (mut max_diff, mut min_diff, _avg_diff) = (0.0, 99999999.0, 0.0);
  for l in 0..n - 1 {
    let d = alignment_compare(axis, true, reversed, l, l + 1, lines);
    // eprintln!("  compare({l},{}) = {d}", l + 1);
    // avg_diff += d;
    if d > max_diff {
      max_diff = d;
    }
    if d < min_diff {
      min_diff = d;
    }
  }
  // avg_diff = avg_diff / (n - 1) as f64;
  if max_diff < 0.05 {
    // virtually no differences.
    return Ok(());
  }
  if (n > 2) && ((max_diff - min_diff) < max_diff * 0.5) {
    // differences too similar to establish pattern
    return Ok(());
  }
  let tab_threshold = min_diff + 0.3 * (max_diff - min_diff);

  // eprintln!("Differences {min_diff} -- {max_diff} => threshold = {tab_threshold}");
  // Find the first hump in differences. These are candidates for header lines.
  // eprintln!("Scanning for headers");
  let (minh, mut maxh) = (1, 1);
  let mut diff;
  loop {
    diff = alignment_compare(axis, true, reversed, maxh - 1, maxh, lines);
    if diff >= tab_threshold {
      break;
    }
    maxh += 1;
  }
  if maxh > MAX_ALIGNMENT_HEADER_LINES {
    // too many before even finding diffs? give up!
    return Ok(());
  }
  while alignment_compare(axis, true, reversed, maxh, maxh + 1, lines) > tab_threshold {
    maxh += 1;
  }
  if maxh > MAX_ALIGNMENT_HEADER_LINES {
    maxh = MAX_ALIGNMENT_HEADER_LINES;
  }
  // eprintln!("Found from {minh}--{maxh} potential headers");

  let nn = lines[0].len() - 1;
  // The sets of lines 1--$minh, .. 1--$maxh are potential headers.
  for nh in (minh..=maxh).rev() {
    // Check whether the set 1..$nh is plausable.
    let heads = alignment_test_headers(nh, tab_threshold, axis, lines);
    if !heads.is_empty() {
      // Now, change all cells marked as header from td => th.
      for h in heads {
        for (i, cell) in lines[h].iter_mut().enumerate() {
          cell.cell_type = Some('h');
          if let Some(ref mut xcell) = cell.cell {
            // But NOT empty cells on outer edges.
            // Perl: !$$cell{l} is falsy for both undef AND 0.
            if (cell.content_class == Some(ColumnSpec::Empty))
              && ((i == 0
                && (if axis == Axis::Row {
                  cell.border_left.unwrap_or(0) == 0
                } else {
                  cell.border_top.unwrap_or(0) == 0
                }))
                || (i == nn
                  && (if axis == Axis::Row {
                    cell.border_right.unwrap_or(0) == 0
                  } else {
                    cell.border_bottom.unwrap_or(0) == 0
                  })))
            {
            } else {
              document.add_ss_values(xcell, "thead", axis.marker_name())?;
            }
          }
        }
      }
      return Ok(());
    }
  }
  Ok(())
}

/// Test whether `nhead` lines makes a good fit for the headers
fn alignment_test_headers(
  nhead: usize,
  tab_threshold: f64,
  axis: Axis,
  lines: &[Vec<&mut Cell>],
) -> Vec<usize> {
  // eprintln!("Testing {nhead} headers with threshold {tab_threshold} for axis {:?}", axis);
  let mut heads: Vec<usize> = (0..nhead).collect(); // The indices of heading lines.
  let mut head_length = alignment_max_content_length(0, 0, nhead - 1, lines);
  let mut next_line = nhead; // Start from the end of the proposed headings.

  // Watch out for the assumed header being really data that is a repeated pattern.
  let nrep = lines.len() / nhead;
  if nhead > 1 {
    //   Debug("Check for apparent header repeated $nrep times") if $LaTeXML::DEBUG{alignment};
    let mut matched = true;
    for r in 1..nrep {
      matched =
        matched && alignment_match_head(0, r * nhead, nhead, tab_threshold, axis, lines) > 0;
    }
    //   Debug("Repeated headers: " . ($matched ? "Matched=> Fail" : "Nomatch => Succeed"))
    //     if $LaTeXML::DEBUG{alignment};
    // eprintln!("  repeated pattern check: matched={matched}");
    if matched {
      return Vec::new();
    }
  }

  // And find a following grouping of data lines.
  let ndata = alignment_skip_data(next_line, tab_threshold, axis, lines);
  // eprintln!("  ndata={ndata} from next_line={next_line}");
  if ndata < nhead {
    // ???? Well, maybe if _really_ convincing???
    return Vec::new();
  }
  if (ndata < nhead) && (ndata < 2) {
    return Vec::new();
  }
  // Check that the content of the headers isn't dramatically larger than the content in the data
  let mut data_length = alignment_max_content_length(0, next_line, next_line + ndata - 1, lines);
  next_line += ndata;

  let mut nd;
  // If there are more lines, they should match either the previous data block, or the head/data
  // pattern.
  while next_line < lines.len() {
    // First try to match a repeat of the 1st data block;
    // This would be the case when groups of data have borders around them.
    // Could want to match a variable number of datalines, but they should be similar!!!??!?!?
    nd = if ndata > 1 {
      alignment_match_data(nhead, next_line, ndata, tab_threshold, axis, lines)
    } else {
      0
    };
    // eprintln!("  while: next_line={next_line}, nd={nd}");
    if nd > 0 {
      data_length = alignment_max_content_length(data_length, next_line, next_line + nd - 1, lines);
      next_line += nd;
    }
    // Else, try to match the first header block; less common.
    else if alignment_match_head(0, next_line, nhead, tab_threshold, axis, lines) > 0 {
      // eprintln!("  matched head at next_line={next_line}");
      for idx in next_line..next_line + nhead {
        heads.push(idx);
      }
      head_length =
        alignment_max_content_length(head_length, next_line, next_line + nhead - 1, lines);
      next_line += nhead;
      nd = alignment_match_data(nhead, next_line, ndata, tab_threshold, axis, lines);
      if nd == 0 {
        return Vec::new();
      }
      data_length = alignment_max_content_length(data_length, next_line, next_line + nd - 1, lines);
      next_line += nd;
    } else {
      // eprintln!("  no match at next_line={next_line} => fail");
      return Vec::new();
    }
  }
  // Header content seems too large relative to data?
  // eprintln!("  header content = {head_length}; data content = {data_length}");
  if (head_length > 10) && (head_length > 4 * data_length) {
    //   Debug("header content too much longer than data content")
    //     if $LaTeXML::DEBUG{alignment};
    return Vec::new();
  }
  // Or if a header cell has "large" content?
  if head_length >= 1000 {
    // Or if a header cell has "large" content?
    //   Debug("header content too large")
    //     if $LaTeXML::DEBUG{alignment};
    return Vec::new();
  }

  // eprintln!("  Succeeded with {nhead} headers: {heads:?}");
  heads
}

fn alignment_match_head(
  p1: usize,
  p2: usize,
  nhead: usize,
  tab_threshold: f64,
  axis: Axis,
  tablines: &[Vec<&mut Cell>],
) -> usize {
  let nh = alignment_match_lines(p1, p2, nhead, tab_threshold, axis, tablines);
  let ok = nhead == nh;
  // Debug("Matched $nh header lines => " . ($ok ? "Succeed" : "Failed")) if
  // $LaTeXML::DEBUG{alignment};
  if ok { nhead } else { 0 }
}

fn alignment_match_data(
  p1: usize,
  p2: usize,
  n: usize,
  tab_threshold: f64,
  axis: Axis,
  tablines: &[Vec<&mut Cell>],
) -> usize {
  let nd = alignment_match_lines(p1, p2, n, tab_threshold, axis, tablines);
  let ok = (nd as f64 * 1.0) / n as f64 > 0.66;
  //   Debug("Matched $nd data lines => " . ($ok ? "Succeed" : "Failed"))
  //     if $LaTeXML::DEBUG{alignment};
  if ok { nd } else { 0 }
}

// Match the $n lines starting at $i2 to those starting at $i1.
fn alignment_match_lines(
  p1: usize,
  p2: usize,
  n: usize,
  tab_threshold: f64,
  axis: Axis,
  tablines: &[Vec<&mut Cell>],
) -> usize {
  let max_n = tablines.len();
  for i in 0..n {
    if (p1 + i >= max_n)
      || (p2 + i >= max_n)
      || alignment_compare(axis, false, false, p1 + i, p2 + i, tablines) >= tab_threshold
    {
      return i;
    }
  }
  n
}

/// Skip through a block of lines starting at $i that appear to be data, returning the number of
/// lines. We'll assume the 1st line is data, compare it to following lines,
/// but also accept `continuation' data lines.
///
/// Note: Perl's continuation-line logic (L1336-1339) is effectively dead code:
/// `scalar($::TABLINES[0])` evaluates to an array ref's memory address (huge number),
/// making `0.4 * huge` very large, so `count_empty <= huge` is always true.
/// The condition `($n < 2) || true` = true, so the `last if` simplifies to just
/// `last if diff >= threshold`. We match this behavior.
fn alignment_skip_data(
  i: usize,
  tab_threshold: f64,
  axis: Axis,
  tablines: &[Vec<&mut Cell>],
) -> usize {
  let tab_lines_length = tablines.len();
  if i >= tab_lines_length {
    return 0;
  }
  let _header_width = if !tablines.is_empty() {
    tablines[0].len()
  } else {
    1
  };
  let mut n = 1;
  while i + n < tab_lines_length {
    if alignment_compare(axis, true, false, i + n - 1, i + n, tablines) >= tab_threshold {
      // TODO: Perl Alignment.pm L1337-1339 has continuation line check here.
      // Applying it changes behavior for fonts/bbold tables (false positive headers).
      // Need to investigate further.
      break;
    }
    n += 1;
  }
  if n >= MIN_ALIGNMENT_DATA_LINES { n } else { 0 }
}

/// Return the maximum "content length" for lines from $from to $to.
fn alignment_max_content_length(
  mut length: usize,
  from: usize,
  to: usize,
  tablines: &[Vec<&mut Cell>],
) -> usize {
  for item in tablines.iter().take(to + 1).skip(from) {
    let mut l = 0;
    for cell in item.iter() {
      l += cell.content_length.unwrap_or(0);
    }
    if l > length {
      length = l;
    }
  }
  length
}

//======================================================================

/// Compare two lines along `Axis` (0=row,1=column), returning a measure of the difference.
/// The borders are compared differently if
///  `for_adjacency`: we adjacent lines that might belong to the same block,
///  otherwise    : comparing two lines that ought to have identical patterns (eg. in a repeated
/// block)
fn alignment_compare(
  axis: Axis,
  for_adjacency: bool,
  reversed: bool,
  p1: usize,
  p2: usize,
  lines: &[Vec<&mut Cell>],
) -> f64 {
  let max_guard = lines.len();
  if p1 >= max_guard || p2 >= max_guard {
    return 0.0;
  }
  let line1 = &lines[p1];
  let line2 = &lines[p2];
  if line1.is_empty() && line2.is_empty() {
    return 0.0;
  } else if line1.is_empty() || line2.is_empty() {
    return 99999.0;
  }
  let ncells = line1.len();
  let mut diff = 0.0;

  for (cell1, cell2) in line1.iter().zip(line2.iter()) {
    // Annoying test avoids warnings if cells inconsistent; likely due to incorrect row/col spans
    if cell1.content_class.is_none()
      || cell2.content_class.is_none()
      || cell1.border_left.is_none()
      || cell2.border_left.is_none()
      || cell1.border_right.is_none()
      || cell2.border_right.is_none()
      || cell1.border_bottom.is_none()
      || cell2.border_bottom.is_none()
      || cell1.border_top.is_none()
      || cell2.border_top.is_none()
    {
      continue;
    }
    if cell1.align != cell2.align
      && cell1.content_class != Some(ColumnSpec::Empty)
      && cell2.content_class != Some(ColumnSpec::Empty)
    {
      diff += 0.75;
    }
    let d = cell1
      .content_class
      .as_ref()
      .unwrap()
      .difference_heuristic(cell2.content_class.as_ref().unwrap());
    if d > 0.0 {
      diff += d;
    }
    // compare certain edges
    if for_adjacency {
      // Compare edges for adjacent rows of potentially different purpose
      let mut inner_diffs = 0.0;
      if axis == Axis::Row {
        if cell1.border_right != cell2.border_right {
          inner_diffs += 1.0;
        }
        if cell1.border_left != cell2.border_left {
          inner_diffs += 1.0;
        }
      } else {
        if cell1.border_top != cell2.border_top {
          inner_diffs += 1.0;
        }
        if cell1.border_bottom != cell2.border_bottom {
          inner_diffs += 1.0;
        }
      };
      diff += 0.3 * inner_diffs;
      // Penalty for apparent divider between.
      let pedge = if axis == Axis::Row {
        if reversed {
          BorderSpec::Top
        } else {
          BorderSpec::Bottom
        }
      } else if reversed {
        BorderSpec::Left
      } else {
        BorderSpec::Right
      };
      let border1_pedge = cell1.border_at(pedge);
      let border2_pedge = cell2.border_at(pedge);
      if let Some(b1p) = border1_pedge
        && b1p > 0
        && (border1_pedge != border2_pedge)
      {
        diff += (b1p as i64 - border2_pedge.unwrap_or(0) as i64).abs() as f64;
      }
    } else {
      // Compare edges for rows from diff places for potential similarity
      let mut inner_diffs = 0.0;
      if cell1.border_right != cell2.border_right {
        inner_diffs += 1.0;
      }
      if cell1.border_left != cell2.border_left {
        inner_diffs += 1.0;
      }
      if cell1.border_top != cell2.border_top {
        inner_diffs += 1.0;
      }
      if cell1.border_bottom != cell2.border_bottom {
        inner_diffs += 1.0;
      }
      diff += 0.3 * inner_diffs;
    }
  }
  diff /= ncells as f64;
  // eprintln!("alignment_compare: {p1} - {p2} => {diff};");
  // Debug("$p1-$p2 => $diff; ") if $LaTeXML::DEBUG{alignment};
  diff
}
