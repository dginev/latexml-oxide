//! TeX's page for package code that sets it: the line registers hold it between [`open_page`] and [`close_page`], and
//! outside of them, in one column, the flow's own values. OXIDIZED_DESIGN_DIVERGENCES #1586, #99, #1329.

use super::*;

/// TeX's page and the flow's registers while it stands: the text width, the text height and the column.
const LAYOUT_PAGE: &str = "lx@page@layout";
/// Set by a class's page declared after a package set one (`declare_panel_page`), cleared by the next page set.
pub(super) const PANEL_PAGE_OVER_LAYOUT: &str = "lx@panel@page@over@layout";
/// The registers as [`open_page`] found and gave them (`OpenPage`), and how many pairs are open.
const OPEN_PAGE: &str = "lx@page@open";
const OPEN_PAGES: &str = "lx@page@open@depth";

const TEXT: usize = 0;
const HEIGHT: usize = 1;
const COLUMN: usize = 2;
const HSIZE: usize = 3;
const LINE: usize = 4;
const REGISTERS: [&str; 5] = [
  "\\textwidth",
  "\\textheight",
  "\\columnwidth",
  "\\hsize",
  "\\linewidth",
];

/// Where `\textwidth` keeps its [`Assigned`].
const ASSIGNED: &str = "lx@textwidth@assigned";

/// What the document made of `\textwidth` since the page was set.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Assigned {
  /// Nothing, or the flow's own value again (a length saved before a change).
  No = 0,
  /// A length of its own, which is TeX's page, the flow's value included (2103.10486's `\textwidth=17cm` twice).
  Exact = 1,
  /// A length computed from the flow's own page (`0.9\textwidth`), or another page's: TeX's is not known.
  Flow = 2,
}

fn assigned() -> Assigned {
  match lookup_int(ASSIGNED) {
    0 => Assigned::No,
    1 => Assigned::Exact,
    _ => Assigned::Flow,
  }
}

fn set_assigned(how: Assigned, scope: Option<Scope>) {
  assign_value(ASSIGNED, Stored::Int(how as i64), scope);
}

fn width_is_unknown() -> bool { assigned() == Assigned::Flow }

/// The text width of the page in force was computed from the flow's own page.
pub(super) fn layout_is_unknown() -> bool { width_is_unknown() && layout_in_force().is_some() }

pub(super) fn assign_text_width(value: RegisterValue, scope: Option<Scope>) {
  // (where the format allocated it, `\dimen<n>`)
  if let Some(register) = lookup_register_definition(&T_CS!("\\textwidth")) {
    let sp = value.clone().value_of();
    let read = assigned_from_flow(pin!("\\textwidth"), sp);
    let how = match read.or_else(|| flow_register_page(written(), sp)) {
      None => Assigned::Exact,
      // The flow's value on the page in force is that page. Its digits, typed where nothing changed the width, may as
      // well be the document's own (`\typeout{\the\textwidth}`, then `345pt`).
      Some(page)
        if lookup_int(OPEN_PAGES) == 0
          && (read.is_some() || assigned() != Assigned::No)
          && layout_in_force().is_some_and(|l| (l.flow[TEXT], l.page[TEXT]) == (sp, page)) =>
      {
        Assigned::No
      },
      Some(_) => Assigned::Flow,
    };
    assign_value(&register.address, value, scope);
    set_assigned(how, scope);
  }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct LayoutPage {
  page: [i64; 3],
  flow: [i64; 3],
}

impl LayoutPage {
  /// TeX's text width and column where the flow's `\textwidth` stands (not a box's, not one assigned since).
  pub(super) fn at(&self, textwidth: i64) -> Option<(i64, i64)> {
    (textwidth == self.flow[TEXT]).then_some((self.page[TEXT], self.page[COLUMN]))
  }

  /// TeX's column where both registers are the flow's.
  pub(super) fn column_at(&self, textwidth: i64, columnwidth: i64) -> Option<i64> {
    ([textwidth, columnwidth] == [self.flow[TEXT], self.flow[COLUMN]]).then_some(self.page[COLUMN])
  }

  pub(super) fn is(&self, textwidth: i64, columnwidth: i64) -> bool {
    [textwidth, columnwidth] == [self.page[TEXT], self.page[COLUMN]]
  }

  /// A value the document gave `\textwidth` or `\textheight` itself is TeX's too.
  fn follow_assigned(&mut self, registers: [i64; 2]) {
    for (i, value) in registers.into_iter().enumerate() {
      if value != self.flow[i] || i == TEXT && assigned() != Assigned::No {
        self.page[i] = value;
        self.flow[i] = value;
      }
    }
  }

  /// (after the registers are set: they are the flow's now, not an assignment to follow) Where TeX's page is another or
  /// not known, what is computed from the flow's is not TeX's (`note_flow_register`).
  fn store(&self, unknown: bool, scope: Option<Scope>) {
    for (i, name) in REGISTERS.into_iter().enumerate() {
      let k = i.min(COLUMN);
      let unknown = unknown && k != HEIGHT;
      let flow = unknown || self.flow[k] != self.page[k];
      mark_flow(
        name,
        self.flow[k],
        flow,
        if unknown {
          UNKNOWN_PAGE
        } else {
          self.page[TEXT]
        },
      );
    }
    store_unknown(unknown, scope);
    assign_value(
      LAYOUT_PAGE,
      stored_lengths(self.page.iter().chain(&self.flow)),
      scope,
    );
  }
}

fn store_unknown(unknown: bool, scope: Option<Scope>) {
  let how = if unknown {
    Assigned::Flow
  } else {
    Assigned::No
  };
  set_assigned(how, scope);
}

fn mark_flow(name: &str, value: i64, flow: bool, page: i64) {
  if let Some(register) = lookup_register_definition(&T_CS!(name)) {
    note_flow_register(register.mark_name(), value, flow.then_some(page));
  }
}

/// The mark of the digits written: a package restores in an open page those it saved in one (`\restoregeometry`), not
/// what the document wrote of the flow (`\typeout{\the\textwidth}`).
fn written() -> SymStr {
  if lookup_int(OPEN_PAGES) > 0 {
    pin!("\\lx@page@open")
  } else {
    pin!("\\the")
  }
}

/// `value`, read since the count `reads`, was written out in digits (`\the`), which an assignment may read again.
pub fn note_length_written(value: i64, reads: LengthReads) {
  if length_reads().flow != reads.flow {
    note_flow_register(written(), value, Some(length_reads().page));
  }
}

/// The page a package set last, unless a class declared its page after it.
pub(super) fn layout_in_force() -> Option<LayoutPage> {
  if lookup_bool(PANEL_PAGE_OVER_LAYOUT) {
    return None;
  }
  let [w, h, c, fw, fh, fc] = read_lengths(LAYOUT_PAGE)?;
  Some(LayoutPage {
    page: [w, h, c],
    flow: [fw, fh, fc],
  })
}

fn stored_lengths<'a>(lengths: impl Iterator<Item = &'a i64>) -> Stored {
  Stored::VecDequeStored(
    lengths
      .map(|v| Stored::Dimension(Dimension::new(*v)))
      .collect(),
  )
}

fn read_lengths<const N: usize>(key: &str) -> Option<[i64; N]> {
  let Some(Stored::VecDequeStored(values)) = lookup_value(key) else {
    return None;
  };
  let mut lengths = [0; N];
  for (i, length) in lengths.iter_mut().enumerate() {
    match values.get(i) {
      Some(Stored::Dimension(d)) => *length = d.value_of(),
      _ => return None,
    }
  }
  Some(lengths)
}

fn length(name: &str) -> i64 { lookup_dimension(name).map_or(0, |d| d.value_of()) }

pub(super) fn set_length(name: &str, value: i64, scope: Option<Scope>) -> Result<()> {
  if scope.is_none() && length(name) == value {
    return Ok(());
  }
  assign_register(name, Dimension::new(value).into(), scope, Vec::new())
}

fn twocolumn_flag() -> bool { x_equals(&T_CS!("\\if@twocolumn"), &T_CS!("\\iftrue")) }

/// `\lx@page@open`: the registers are TeX's page, for the package code up to `\lx@page@close`.
pub(super) fn open_page() -> Result<()> {
  let depth = lookup_int(OPEN_PAGES);
  assign_value(OPEN_PAGES, Stored::Int(depth + 1), Some(Scope::Local));
  if depth > 0 {
    return Ok(());
  }
  let flow = REGISTERS.map(length);
  let mut page = flow;
  if let Some(mut layout) = layout_in_force() {
    layout.follow_assigned([flow[TEXT], flow[HEIGHT]]);
    page[TEXT] = layout.page[TEXT];
    page[HEIGHT] = layout.page[HEIGHT];
    if flow[COLUMN] == layout.flow[COLUMN] {
      page[COLUMN] = layout.page[COLUMN];
    }
    for i in [HSIZE, LINE] {
      if flow[i] == flow[COLUMN] {
        page[i] = page[COLUMN];
      }
    }
  }
  let columns = [
    length("\\columnsep"),
    i64::from(twocolumn_flag()),
    i64::from(page_is_twocolumn()),
  ];
  assign_value(
    OPEN_PAGE,
    stored_lengths(flow.iter().chain(&page).chain(&columns)),
    Some(Scope::Local),
  );
  let unknown = width_is_unknown();
  for (i, name) in REGISTERS.into_iter().enumerate() {
    mark_flow(name, flow[i], false, UNKNOWN_PAGE);
    mark_flow(name, page[i], unknown && i != HEIGHT, UNKNOWN_PAGE);
    set_length(name, page[i], None)?;
  }
  store_unknown(unknown, None);
  Ok(())
}

/// `\lx@page@close`: what the package made of the registers is TeX's page from here on, and in one column the flow has
/// its own values again. A page the package left alone is not its page (geometry's `pass`).
pub(super) fn close_page() -> Result<()> {
  let depth = lookup_int(OPEN_PAGES);
  assign_value(
    OPEN_PAGES,
    Stored::Int((depth - 1).max(0)),
    Some(Scope::Local),
  );
  if depth != 1 {
    return Ok(());
  }
  let Some(open) = read_lengths::<13>(OPEN_PAGE) else {
    return Ok(());
  };
  let flow: [i64; 5] = std::array::from_fn(|i| open[i]);
  let page: [i64; 5] = std::array::from_fn(|i| open[i + 5]);
  let (columnsep, flag, two_before) = (open[10], open[11] != 0, open[12] != 0);
  let now = REGISTERS.map(length);
  // (the package counts its columns by `\if@twocolumn`: geometry.sty:1118-1128 \Gm@changelayout)
  let turned = twocolumn_flag() != flag;
  let line_set = now[COLUMN] != page[COLUMN];
  if turned || line_set && page_is_twocolumn() != twocolumn_flag() {
    assign_value(PANEL_PAGE_TWOCOLUMN, twocolumn_flag(), None);
  }
  let unknown = width_is_unknown();
  let two = page_is_twocolumn();
  // (once in two columns the flow keeps TeX's page in one, as after `\onecolumn`; and a page set for a class's own code
  // is the class's, as the `\textwidth` it sets itself, before or after: aa.cls 8.3:189, 1904.11494's mn2e.cls)
  let taken = two || two_before && turned || copy_sets_page();
  let changed = now[..3] != page[..3] || turned || length("\\columnsep") != columnsep;
  if !taken {
    for (name, value) in REGISTERS.into_iter().zip(flow) {
      set_length(name, value, None)?;
    }
  }
  if changed || layout_in_force().is_some() {
    let after = if taken { now } else { flow };
    let layout = LayoutPage {
      page: [now[TEXT], now[HEIGHT], now[COLUMN]],
      flow: [after[TEXT], after[HEIGHT], after[COLUMN]],
    };
    layout.store(unknown, None);
    // (before `\begin{document}` the columns are not the class's yet: article.cls:640 `\onecolumn` sets them in TeX)
    if !lookup_bool(COLUMN_REGISTERS_SET) {
      for name in &REGISTERS[COLUMN..] {
        mark_flow(name, length(name), true, UNKNOWN_PAGE);
      }
    }
    assign_value(PANEL_PAGE_OVER_LAYOUT, false, None);
    // (a page set anew begins with `\clearpage`: its column is TeX's at once)
    if (turned || line_set)
      && matches!(lookup_value(COLUMN_TURNED_AT), Some(Stored::Int(at)) if at != i64::MAX)
    {
      assign_value(COLUMN_TURNED_AT, Stored::Int(-1), None);
    }
  }
  Ok(())
}

/// The page as the line registers are set (`set_column_registers`, in `scope`): in two columns the flow takes it, and
/// its column is the text width, in two columns halved less `\columnsep`.
pub(super) fn settle_page(two: bool, scope: Option<Scope>) -> Result<Option<LayoutPage>> {
  let Some(mut layout) = layout_in_force() else {
    return Ok(None);
  };
  layout.follow_assigned([length("\\textwidth"), length("\\textheight")]);
  let unknown = width_is_unknown();
  if two {
    set_length("\\textwidth", layout.page[TEXT], scope)?;
    set_length("\\textheight", layout.page[HEIGHT], scope)?;
    layout.flow = layout.page;
  }
  let column = |text: i64| {
    if two {
      (text - length("\\columnsep")) / 2
    } else {
      text
    }
  };
  layout.page[COLUMN] = column(layout.page[TEXT]);
  layout.flow[COLUMN] = column(layout.flow[TEXT]);
  layout.store(unknown, scope);
  Ok(Some(layout))
}

/// `\lx@page@picture`: a picture in one column at the full column is as wide as TeX's (#99), in its group. A narrower
/// line (a minipage's) stays.
pub(super) fn set_picture_page() -> Result<()> {
  let Some(layout) = layout_in_force().filter(|_| !page_is_twocolumn()) else {
    return Ok(());
  };
  if length("\\linewidth") == layout.flow[COLUMN] {
    let [text, height, column] = layout.page;
    for (name, value) in REGISTERS
      .into_iter()
      .zip([text, height, column, column, column])
    {
      set_length(name, value, None)?;
    }
  }
  Ok(())
}

/// Adds `by` to `register`, which holds the summand read since the count `reads` (`\advance`, `\addtolength`, calc's).
/// A page's `\textwidth` or `\textheight` moves in TeX's page and in the flow alike.
pub fn advance_register(
  register: &Register,
  args: Vec<ArgWrap>,
  by: RegisterValue,
  reads: LengthReads,
) -> Result<()> {
  let summand_is_tex = length_reads().flow == reads.flow;
  let old = register.value_of(args.clone()).unwrap_or_default();
  let sum = old.clone().add(by);
  let name = register.mark_name();
  note_length_assigned(name, sum.clone().value_of(), reads);
  // (by its name first: an `\advance` is common, a page's length in one is not)
  let moved = match (&old, &sum) {
    (RegisterValue::Dimension(old), RegisterValue::Dimension(new)) if summand_is_tex => {
      [pin!("\\textwidth"), pin!("\\textheight")]
        .iter()
        .position(|page| *page == name)
        .and_then(|i| Some((i, moved_page(i, old.value_of(), new.value_of())?)))
    },
    _ => None,
  };
  register.set_value(sum, None, args)?;
  if let Some((i, layout)) = moved {
    let unknown = i == HEIGHT && width_is_unknown();
    layout.store(unknown, None);
  }
  Ok(())
}

/// The page as its length `i` goes from the flow's own `old` to `new`; none where that is a value assigned since.
fn moved_page(i: usize, old: i64, new: i64) -> Option<LayoutPage> {
  let mut layout = layout_in_force()?;
  if lookup_int(OPEN_PAGES) > 0 || i == TEXT && assigned() != Assigned::No || layout.flow[i] != old
  {
    return None;
  }
  layout.page[i] += new - old;
  layout.flow[i] = new;
  Some(layout)
}
