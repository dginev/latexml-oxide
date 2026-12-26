//! The rows a box inside a float sets its images in (FIGURE_MODEL.md §3.1, row 4): its line ends, and the box as the
//! owner of its own rows, arranged by the function that arranges the float's (`arrange_rows`).

use super::*;
use crate::base_utilities::PANEL_FLOATS;

/// The internal attribute of a piece a line of its box begins at, where no `ltx:break` stands before it
/// (`settle_box_lines`).
pub(crate) const LINE_BEFORE: &str = "_linebefore";

/// The internal attribute of the capture of an aligning environment (`{center}`), in a float too: another one directly in
/// it keeps its own alignment (`aligning_environment`).
pub(crate) const ALIGNING_CAPTURE: &str = "_aligningcapture";

/// The internal attribute of an `ltx:para` in a box of a float that a paragraph end or vertical glue of the source closes
/// (`note_paragraph_end`).
const LINE_AFTER: &str = "_lineafter";

/// Note a line end met while a paragraph `\noindent` opened is still open, which has no separator of its own
/// (`note_panel_separator`).
pub(super) fn note_paragraph_end(context: &Node) -> Result<()> {
  let para = |node: &Node| document::get_node_qname(node) == pin!("ltx:para");
  let open = std::iter::successors(Some(context.clone()), Node::get_parent)
    .take(2)
    .find(para);
  if let Some(mut open) = open
    && open
      .get_parent()
      .is_some_and(|parent| in_a_floats_box(&parent))
  {
    open.set_attribute(LINE_AFTER, "1")?;
  }
  Ok(())
}

/// Put the line end `note_paragraph_end` noted on `para`, about to be taken apart, after it, a separator as any other.
pub(crate) fn separate_paragraph_end(document: &mut Document, para: &Node) -> Result<()> {
  if para.has_attribute(LINE_AFTER)
    && let Some(mut next) = para.get_next_element_sibling()
  {
    insert_break_before(document, &mut next)?.set_attribute(PANEL_SEPARATOR, "par")?;
  }
  Ok(())
}

/// Is `context` the capture of a box in a float (a minipage, a `\parbox`, a `\vbox`, a `{center}` in one), however many
/// boxes deep: a line end there separates lines of the box (`note_panel_separator`), not rows of the float.
pub(super) fn in_a_floats_box(context: &Node) -> bool {
  if !document::is_capture_block(context) {
    return false;
  }
  let mut node = context.clone();
  while let Some(parent) = node.get_parent() {
    let (float, wrapper) = with(document::get_node_qname(&parent), |q| {
      (
        PANEL_FLOATS.contains(&q),
        matches!(
          q,
          "ltx:_CaptureBlock_" | "ltx:text" | "ltx:p" | "ltx:inline-block" | "ltx:block"
        ),
      )
    });
    if float {
      return true;
    }
    if !wrapper {
      return false;
    }
    node = parent;
  }
  false
}

/// Negative space opens the next paragraph (`\null\hspace{-1cm}`) in a paragraph element that so far holds only what
/// stood before it in vertical mode, boxes of no width: it keeps its lines (`OPENS_BACK_ATTRIBUTE`).
pub(super) fn note_opens_back(context: &mut Node) -> Result<()> {
  let no_width = |child: &Node| match child.get_type() {
    Some(NodeType::ElementNode) => match child.get_attribute("width") {
      Some(width) => Dimension::spec_to_f64(&width).is_ok_and(|width| width <= 0.0),
      None => {
        child.get_first_child().is_none() && document::get_node_qname(child) == pin!("ltx:text")
      },
    },
    _ => child.get_content().trim().is_empty(),
  };
  if document::get_node_qname(context) == pin!("ltx:p")
    && context.get_child_nodes().iter().all(no_width)
  {
    context.set_attribute(document::OPENS_BACK_ATTRIBUTE, "1")?;
  }
  Ok(())
}

/// The property of an `\hbox` of a float digested in vertical mode: a line of its own, no paragraph's (tex.web §1076;
/// 1207.2455 Fig. 8).
pub(crate) const PANEL_OWN_HBOX: &str = "panel_hbox_line";

/// `PANEL_OWN_HBOX` for an `\hbox` whose own mode has begun: the mode around it is the one it is set in.
pub(crate) fn hbox_line_property() -> SymHashMap<Stored> {
  let mut props = SymHashMap::default();
  if lookup_bool("lx@in@float")
    && value_history("MODE", 2)
      .get(1)
      .is_some_and(|mode| mode.ends_with("vertical"))
  {
    props.insert(PANEL_OWN_HBOX, Stored::Bool(true));
  }
  props
}

/// `item`, a box register's, as the current list takes it (`\box`; `\copy` a copy of its own): an `\hbox` put on the
/// vertical list of a float is a line of its own, one put in a paragraph is not (tex.web §1076 `box_end`; 2007.09077).
pub(crate) fn as_listed(item: Digested, copy: bool) -> Digested {
  note_box_used(&item);
  if !lookup_bool("lx@in@float") || !is_hbox(&item) || !mode_ends_with("vertical") {
    return item;
  }
  let item = match item.data() {
    DigestedData::Whatsit(hbox) if copy => Digested::from(hbox.borrow().clone()),
    _ => item,
  };
  item.try_set_property(PANEL_OWN_HBOX, true);
  item
}

/// `item` as a box register keeps it (`\setbox`): on no list, so no line.
pub(crate) fn as_stored(item: &Digested) {
  if item.get_property_bool(PANEL_OWN_HBOX) {
    item.try_set_property(PANEL_OWN_HBOX, false);
  }
}

fn is_hbox(item: &Digested) -> bool {
  let DigestedData::Whatsit(hbox) = item.data() else {
    return false;
  };
  hbox.try_borrow().is_ok_and(|hbox| {
    let declared = hbox.get_definition().declared_mode();
    declared.is_some_and(|declared| declared.mode == Some(pin!("restricted_horizontal")))
  })
}

/// End the paragraph an `\hbox` set in vertical mode stands beside in a float or a box of one; whether it is in one.
pub(crate) fn end_hbox_line(document: &mut Document) -> Result<bool> {
  let Some(context) = document.get_element() else {
    return Ok(false);
  };
  let in_paragraph = document::get_node_qname(&context) == pin!("ltx:p");
  let holder = if in_paragraph {
    // (a paragraph an element made, `\centerline`'s or a box's, closes with it)
    context
      .get_parent()
      .filter(|_| !context.has_attribute("class") && !context.has_attribute("_noautoclose"))
  } else {
    Some(context)
  };
  let in_float = holder.is_some_and(|holder| {
    with(document::get_node_qname(&holder), |q| {
      PANEL_FLOATS.contains(&q)
    }) || in_a_floats_box(&holder)
  });
  if in_float && in_paragraph {
    document.maybe_close_element("ltx:p")?;
  }
  Ok(in_float)
}

/// A piece of a line: what TeX sets side by side in a paragraph and HTML does too. A paragraph, a list, a display is a
/// line of its own already.
pub(super) fn is_line_piece(node: &Node) -> bool {
  box_panel_width(node).is_some()
    || with(document::get_node_qname(node), |q| {
      PANEL_FLOATS.contains(&q)
        || matches!(
          q,
          "ltx:graphics"
            | "ltx:picture"
            | "ltx:inline-block"
            | "ltx:text"
            | "ltx:rule"
            | "ltx:tabular"
            | "ltx:Math"
        )
    })
}

/// Whether `node` stands on a line of a paragraph that goes on: a thing `is_line_piece` knows, the glue between two, or
/// a line's end that is no paragraph's (`\newline`, `\linebreak`). A `\par`, a centred `\\`, a caption, a display end it.
pub(super) fn in_open_paragraph(node: &Node) -> bool {
  is_line_piece(node)
    || is_panel_glue(node)
    || node.has_attribute(PANEL_NORMALCR)
    || node.get_attribute(PANEL_SEPARATOR).as_deref() == Some("break")
}

/// A separator that is no glue (`note_panel_separator`).
fn ends_a_line(separator: &Node) -> bool {
  separator
    .get_attribute(PANEL_SEPARATOR)
    .is_some_and(|kind| !kind.starts_with("glue"))
}

/// Whether a separator is glue (`note_panel_glue`).
pub(super) fn is_panel_glue(node: &Node) -> bool {
  node
    .get_attribute(PANEL_SEPARATOR)
    .is_some_and(|kind| kind.starts_with("glue"))
}

/// How wide that glue is, scaled points.
pub(super) fn panel_glue(node: &Node) -> f64 {
  node
    .get_attribute(PANEL_GLUE)
    .and_then(|width| width.parse().ok())
    .unwrap_or(0.0)
}

/// Keep the line end before `node`, a piece of a box, on `leaf`, the thing of it that moves into the box's float
/// (`absorb_figure_material`), whose lines `settle_box_lines` then settles.
pub(crate) fn carry_line_end(node: &Node, leaf: &mut Node) -> Result<()> {
  let mut previous = node.get_prev_element_sibling();
  while let Some(separator) = previous.filter(is_panel_separator) {
    if ends_a_line(&separator) {
      leaf.set_attribute(LINE_BEFORE, "1")?;
      break;
    }
    previous = separator.get_prev_element_sibling();
  }
  Ok(())
}

/// Settle the separators `note_panel_separator` recorded in a box as the box closes: a line end between two pieces of
/// its lines is an `ltx:break`, as directly in a float (1207.2455, 2105.08612, 2609.17911, 2111.05508); the rest go.
/// `home` is the element the box becomes, where that is known.
pub(crate) fn settle_box_lines(
  document: &mut Document,
  container: &Node,
  home: Option<SymStr>,
) -> Result<()> {
  let holds_breaks = home.is_some_and(|q| document::can_contain_qsym(q, pin!("ltx:break")));
  let mut previous: Option<Node> = None;
  let mut line_ended = false;
  for mut child in container.get_child_elements() {
    if is_panel_separator(&child) {
      line_ended |= ends_a_line(&child);
      document.remove_node(child);
      continue;
    }
    line_ended |= child.has_attribute(LINE_BEFORE);
    child.remove_attribute(LINE_BEFORE).ok();
    if std::mem::take(&mut line_ended)
      && let Some(previous) = &previous
    {
      if holds_breaks && is_line_piece(previous) && is_line_piece(&child) {
        insert_break_before(document, &mut child)?;
      } else {
        child.set_attribute(LINE_BEFORE, "1")?;
      }
    }
    previous = Some(child);
  }
  Ok(())
}

/// The attribute of an `\hbox` that is a line of its own (`PANEL_OWN_HBOX`).
pub(crate) const OWN_LINE: &str = "_ownline";

/// The line a float's or a box's rows are set against (`arrange_rows`): its width and what a panel with no width of its
/// own fills (scaled points), whether that is the real geometry's or the registers are it (`PanelLayout`), whether its
/// content is one row whatever it adds up to, and whether every `\\` in it is a centred one (`PANEL_FLOATS_CENTRED`).
#[derive(Clone, Copy)]
pub(super) struct RowLine {
  pub(super) width:     f64,
  pub(super) hsize:     f64,
  pub(super) real:      bool,
  pub(super) evaluated: bool,
  pub(super) one_row:   bool,
  pub(super) centred:   bool,
  /// whether its lines may be of any width, by the skips or the class of the float (`can_end`)
  pub(super) ragged:    bool,
  /// `\emergencystretch` in it, scaled points
  pub(super) emergency: i64,
}

/// What tells whether TeX could end a row's line after its last panel (`RowLine::can_end`).
#[derive(Clone, Copy, Default)]
pub(super) struct LineState {
  pub(super) width:   i64,
  /// glue without limit stands between two of its panels, or before its first where the line keeps it (`Fill::Kept`)
  pub(super) fills:   bool,
  /// the source does not state the width of one of its panels
  pub(super) unknown: bool,
}

impl RowLine {
  /// Whether TeX could end the line that holds `row` before `next`, which does not fit on it: one that falls short by
  /// more than `\emergencystretch` can fill goes on, overfull (tex.web §851-§855; 2105.00361). Where a width is not
  /// known it may end. TeX drops the glue it ends a line at, so `\hfill` before `next` does not help.
  pub(super) fn can_end(&self, row: LineState, next: &Node) -> bool {
    let width = self.width as i64;
    self.ragged
      || next.has_attribute(document::RAGGED_ATTRIBUTE)
      || row.fills
      || row.unknown
      || row.width > width
      || line_breaks::may_fall_short(width - row.width, self.emergency)
  }
}

/// The internal attribute of a minipage's or `\parbox`'s em (scaled points), in the font it begins in.
pub(super) const BOX_EM: &str = "_emsp";

/// The em of `font` in TeX: the bindings' `\normalsize` is 10pt for a class's 11pt and 12pt too, whose font is cmr12
/// (11.75pt; `column_em_points`).
pub(super) fn real_em(font: &Font) -> i64 {
  let em = font.get_em_width() as f64;
  match column_em_points() {
    Some(body) => {
      let design = if body >= 12.0 { 0.979_16 } else { 1.0 };
      (em * design * body / font::defsize()) as i64
    },
    None => em as i64,
  }
}

/// `\emergencystretch` in a float: `\@parboxrestore`'s `\sloppy` sets 3em of the font it begins in (latex.ltx:16287).
pub(super) fn emergency_stretch(float: Option<&Digested>) -> i64 {
  match float
    .and_then(|float| float.get_property("font"))
    .as_deref()
  {
    Some(Stored::Font(font)) => 3 * real_em(font),
    _ => 3 * real_em(&Font::text_default()),
  }
}

/// `emergency_stretch` in a box of a declared width, in which `\@parboxrestore` runs again.
fn box_emergency_stretch(node: &Node, outer: i64) -> i64 {
  node
    .get_attribute(BOX_EM)
    .and_then(|em| em.parse::<i64>().ok())
    .map_or(outer, |em| 3 * em)
}

/// Whether TeX's width of a panel is known: the source states it (`stated`), or its sub-float's
/// (`{subfigure}{0.5\linewidth}` of text).
pub(super) fn width_is_known(document: &Document, node: &Node, stated: bool) -> bool {
  stated || sub_float_states_its_width(document, node)
}

/// `\subfloat` ends in `\ignorespaces` (subfig.sty:424, subcaption.sty:292): the one that follows, whatever spaces
/// stand between them, is on its line (2008.06630 Figs 1, 6, 7).
pub(super) fn note_ignored_spaces() -> Result<()> {
  let subfloat = T_CS!("\\subfloat");
  if peek_nonspace_remove(&subfloat)? {
    unread_one(subfloat);
    with_own_box_list(|list| {
      if let Some(float) = list
        .iter()
        .rev()
        .find(|b| matches!(b.data(), DigestedData::Whatsit(_)))
      {
        float.try_set_property(line_breaks::NO_GLUE_AFTER, true);
      }
    });
  }
  Ok(())
}

/// Whether TeX can end no line between a panel and the one before it, where the engine knows it: from the list the two
/// were digested in (`JOINED_ATTRIBUTE`), or from a sub-float (`NO_GLUE_AFTER`). What is not known may break.
pub(super) fn joined(document: &Document, node: &Node) -> bool {
  let mut previous = node.get_prev_sibling();
  while let Some(sibling) = previous {
    match sibling.get_type() {
      // (the glue a sub-float's `NO_GLUE_AFTER` tells of has an element of its own)
      Some(NodeType::ElementNode)
        if is_panel_glue(&sibling) && !sibling.has_attribute(document::JOINED_ATTRIBUTE) =>
      {
        previous = sibling.get_prev_sibling();
      },
      Some(NodeType::ElementNode) => {
        return sibling.has_attribute(document::JOINED_ATTRIBUTE)
          || with(document::get_node_qname(&sibling), |q| {
            PANEL_FLOATS.contains(&q)
          }) && document
            .get_node_box(&sibling)
            .is_some_and(|b| b.get_property_bool(line_breaks::NO_GLUE_AFTER));
      },
      Some(NodeType::TextNode) if !sibling.get_content().trim().is_empty() => return false,
      _ => previous = sibling.get_prev_sibling(),
    }
  }
  false
}

/// Note on the sub-float before the one that begins here, no paragraph holding the two, what stands between them
/// (`after_float` gave it its `floatwidth`).
pub(super) fn note_what_stands_before() {
  with_own_box_list(|list| {
    if let Some(at) = list.iter().rposition(|b| b.has_property("floatwidth"))
      && line_breaks::note_between(&list[at], &list[at + 1..])
      && !list[at].get_property_bool(line_breaks::MAY_END_AFTER)
    {
      list[at].try_set_property(line_breaks::NO_GLUE_AFTER, true);
    }
  });
}

/// Glue without limit between a panel and the one before it.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Fill {
  #[default]
  None,
  /// a line that ends there drops it
  Dropped,
  /// a line that begins there keeps it (`KEPT_FILL`)
  Kept,
  /// none, but a line that begins there keeps an `\hspace*{…}` (`KEPT_SPACE`)
  Space,
}

impl Fill {
  /// Whether it fills the line that holds both panels.
  pub(super) fn within(self) -> bool { matches!(self, Fill::Dropped | Fill::Kept) }

  /// What a line that begins with it starts from, no separator telling of the glue (`arrange_rows`).
  pub(super) fn begins(self) -> LineState {
    LineState {
      fills: self == Fill::Kept,
      unknown: self == Fill::Space,
      ..Default::default()
    }
  }
}

/// The glue without limit between a panel and the one before it that is no separator of its own (`note_panel_glue`).
pub(super) fn filled(document: &Document, node: &Node) -> Fill {
  let mut previous = node.get_prev_element_sibling();
  while let Some(sibling) = previous {
    if let Some(fill) = sibling.get_attribute(document::FILL_ATTRIBUTE) {
      return match fill.as_str() {
        document::KEPT_FILL => Fill::Kept,
        document::KEPT_SPACE => Fill::Space,
        _ => Fill::Dropped,
      };
    }
    if !is_panel_separator(&sibling) {
      let fills = document
        .get_node_box(&sibling)
        .is_some_and(|b| b.get_property_bool(line_breaks::FILL_AFTER));
      return if fills { Fill::Dropped } else { Fill::None };
    }
    previous = sibling.get_prev_element_sibling();
  }
  Fill::None
}

/// The glue (scaled points) between a sub-float and the panel before it that is no separator (`GLUE_AFTER`).
pub(super) fn glue_after_the_one_before(document: &Document, node: &Node) -> f64 {
  node
    .get_prev_element_sibling()
    .and_then(|before| document.get_node_box(&before))
    .and_then(
      |before| match before.get_property(line_breaks::GLUE_AFTER).as_deref() {
        Some(Stored::Dimension(width)) => Some(width.0 as f64),
        _ => None,
      },
    )
    .unwrap_or(0.0)
}

/// A `tabular` whose cells' floats left it, the panels after it, and which held nothing else: no panel, no place in a row
/// (2007.09552, 1610.06373).
fn is_emptied_tabular(node: &Node) -> bool {
  fn empty(node: &Node) -> bool {
    node
      .get_child_nodes()
      .iter()
      .all(|child| match child.get_type() {
        Some(NodeType::ElementNode) => {
          with(document::get_node_qname(child), |q| {
            matches!(
              q,
              "ltx:thead" | "ltx:tbody" | "ltx:tfoot" | "ltx:tr" | "ltx:td" | "ltx:tabular"
            )
          }) && empty(child)
        },
        _ => child.get_content().trim().is_empty(),
      })
  }
  document::get_node_qname(node) == pin!("ltx:tabular")
    && node.get_next_element_sibling().is_some_and(|next| {
      with(document::get_node_qname(&next), |q| {
        PANEL_FLOATS.contains(&q)
      })
    })
    && empty(node)
}

/// The properties of a sub-float in a cell: its `tabular`, and the row of it.
const CELL_TABULAR: &str = "cell_tabular";
const CELL_ROW: &str = "cell_row";

/// Note the row of the `tabular` a sub-float is digested in: no cell can hold it, so it follows the `tabular`.
pub(super) fn note_tabular_row(whatsit: &mut Whatsit) {
  if let Some(tabular) = lookup_alignment()
    && let DigestedData::Alignment(alignment) = tabular.data()
    && let Ok(row) = alignment.try_borrow().map(|a| a.current_row_number())
  {
    // (which one: its address, as the box list keeps it)
    let which = std::ptr::from_ref(alignment.as_ref()).addr() as i64;
    whatsit.set_property(CELL_TABULAR, Stored::Int(which));
    whatsit.set_property(CELL_ROW, Stored::Int(row as i64));
  }
}

/// Set the sub-floats of a `tabular`'s cells in its rows: TeX ends a line between two of its rows and none in one
/// (2203.12360 Fig. 2). Not those of `tabular`s in its cells, whose rows stand side by side (2110.01262 Fig. 5), nor of
/// rows that hold unequally many: today's stylesheets blow a short row's images up to the whole line (2206.10013
/// Fig. 18, 2207.05520 Fig. 7.40; FIGURE_MODEL.md §7, batch 5). An
/// emptied `tabular` is a line of its own.
pub(super) fn settle_tabular_rows(document: &mut Document, node: &Node) -> Result<()> {
  // the sub-floats that follow each `tabular`, each with its `tabular` and row
  let mut cells: Vec<Vec<(Node, i64, i64)>> = Vec::new();
  for child in node.get_child_elements() {
    if document::get_node_qname(&child) == pin!("ltx:tabular") {
      cells.push(Vec::new());
      continue;
    }
    let float = document.get_node_box(&child);
    let noted = |key: &str| match float.as_ref()?.get_property(key).as_deref() {
      Some(Stored::Int(value)) => Some(*value),
      _ => None,
    };
    if let (Some(tabular), Some(row)) = (noted(CELL_TABULAR), noted(CELL_ROW))
      && let Some(floats) = cells.last_mut()
    {
      floats.push((child, tabular, row));
    }
  }
  for mut floats in cells {
    let rows: Vec<usize> = floats
      .chunk_by(|one, next| one.2 == next.2)
      .map(<[_]>::len)
      .collect();
    if floats.windows(2).any(|pair| pair[0].1 != pair[1].1) || rows.iter().any(|n| *n != rows[0]) {
      continue;
    }
    for at in 1..floats.len() {
      if floats[at - 1].2 != floats[at].2 {
        insert_break_before(document, &mut floats[at].0)?;
      } else if let Some(mut previous) = floats[at].0.get_prev_element_sibling() {
        previous.set_attribute(document::JOINED_ATTRIBUTE, "1")?;
      }
    }
  }
  for child in node.get_child_elements() {
    if is_emptied_tabular(&child)
      && let Some(mut next) = child.get_next_element_sibling()
    {
      insert_break_before(document, &mut next)?;
    }
  }
  Ok(())
}

/// The widths of the panels that follow `node` on its line whatever they add up to.
pub(super) fn joined_width(document: &Document, node: &Node, line: &RowLine) -> f64 {
  let (mut width, mut glue) = (0.0, 0.0);
  let mut next = node.get_next_element_sibling();
  while let Some(sibling) = next {
    if is_panel_glue(&sibling) {
      glue += panel_glue(&sibling);
    } else if is_panel_separator(&sibling)
      || is_panel_break_name(document::get_node_qname(&sibling))
      || !joined(document, &sibling)
    {
      break;
    } else {
      width += std::mem::take(&mut glue) + row_width(document, &sibling, line).0;
    }
    next = sibling.get_next_element_sibling();
  }
  width
}

/// A thing of a line, whether TeX can end no line before it, and the glue without limit that stands there.
#[derive(Clone)]
struct Piece {
  node:   Node,
  joined: bool,
  filled: Fill,
}

/// How much of a line or of a box is a sliver: a strut, a gap (`Rows`), an overlap (`lies_on`).
const SLIVER: f64 = 0.125;

/// Whether `node` is moved back over the thing before it (`\hspace{-3cm}`), by more than a sliver of the smaller.
fn lies_on(document: &Document, before: &Node, node: &Node, line: &RowLine) -> bool {
  let Some(back) = before
    .get_attribute(document::OVERLAID_ATTRIBUTE)
    .and_then(|back| back.parse::<f64>().ok())
  else {
    return false;
  };
  let width = |node: &Node| row_width(document, node, line).0;
  back > SLIVER * width(before).min(width(node))
}

/// The things a paragraph of `owner` sets on its lines, where it holds nothing but graphics, boxes of a declared width,
/// frames of those and unframed boxes round them (`\mbox`, `\hbox`), which add nothing: they are the line's own. False
/// where `owner` cannot hold one of them (a `\raisebox`'s text: hep-ph0509132, 0903.2277), or one lies on another: a
/// picture of labels, a box of no width, one moved back (math0505518 Figs 1.1, 3.12).
fn line_pieces(
  document: &Document,
  owner: SymStr,
  node: &Node,
  line: &RowLine,
  in_box: bool,
  pieces: &mut Vec<Piece>,
) -> bool {
  let first = pieces.len();
  let mut before: Option<Node> = None;
  for child in node.get_child_nodes() {
    match child.get_type() {
      Some(NodeType::TextNode) if !child.get_content().trim().is_empty() => return false,
      Some(NodeType::ElementNode) => {
        let qname = document::get_node_qname(&child);
        if before
          .as_ref()
          .is_some_and(|before| lies_on(document, before, &child, line))
        {
          return false;
        }
        // (a line ends nowhere in an `\hbox`; the first thing of a box is joined as the box is)
        let joined = pieces.len() > first && (in_box || joined(document, &child));
        let at = pieces.len();
        if with(qname, |q| q == "ltx:text") && is_open_box(document, &child, line) {
          let boxed = in_box || child.has_attribute("_noautoclose");
          if !line_pieces(document, owner, &child, line, boxed, pieces) {
            return false;
          }
          if let Some(piece) = pieces.get_mut(at) {
            piece.joined = joined;
            piece.filled = if at > first {
              filled(document, &child)
            } else {
              Fill::None
            };
          }
        } else if qname == pin!("ltx:break") {
          pieces.push(Piece {
            node:   child.clone(),
            joined: false,
            filled: Fill::None,
          });
        } else if !is_transformed(&child)
          && qname != pin!("ltx:picture")
          && states_its_width(&child)
          && document::can_contain_qsym(owner, qname)
          && (qname == pin!("ltx:rule") || row_width(document, &child, line).0 > 0.0)
        {
          // (whether a scaled box folds is settled after the rows; one that does not keeps its transform, whose offsets
          // a cell's `max-width` on the image breaks: 1207.2455)
          let filled = if pieces.len() > first {
            filled(document, &child)
          } else {
            Fill::None
          };
          pieces.push(Piece {
            node: child.clone(),
            joined,
            filled,
          });
        } else {
          return false;
        }
        before = Some(child);
      },
      _ => {},
    }
  }
  true
}

/// A paragraph or a box that only holds its content: no frame, no background (`\colorbox`), no transform, no width but
/// the whole line's.
fn is_open_box(document: &Document, node: &Node, line: &RowLine) -> bool {
  let background = |node: &Node| document.get_node_font(node).get_background().cloned();
  !is_transformed(node)
    && node
      .get_parent()
      .is_some_and(|parent| background(&parent) == background(node))
    && node
      .get_attributes()
      .iter()
      .all(|(name, value)| match name.as_str() {
        "id" | "xml:id" | "font" | "fontsize" | "color" => true,
        "class" => value.split_whitespace().all(|class| {
          matches!(
            class,
            "ltx_centering" | "ltx_align_center" | "ltx_indent" | "ltx_noindent"
          )
        }),
        "align" => matches!(value.as_str(), "center" | "justified"),
        "width" => {
          Dimension::spec_to_f64(value).is_ok_and(|w| (w - line.hsize).abs() <= 0.01 * line.hsize)
        },
        name => name.starts_with('_'),
      })
}

/// A paragraph of `owner` that is a line of images in `\mbox`es and `\hbox`es, and the things on it.
struct OpenLine {
  paragraph:     Node,
  pieces:        Vec<Piece>,
  /// whether it begins a line and whether it ends one: an `\hbox` within a paragraph does neither
  begins_a_line: bool,
  ends_a_line:   bool,
}

/// Whether negative space opens a paragraph, or a box that shares it with others: its rows would not count the space
/// (2503.02336 Fig. 13). One box alone has no line to end (0909.5538 Fig. 3 `\centerline{\hspace*{-…}A B}`).
fn opens_back(paragraph: &Node) -> bool {
  let marked = |node: &Node| node.has_attribute(document::OPENS_BACK_ATTRIBUTE);
  let pieces = paragraph.get_child_elements();
  marked(paragraph)
    || pieces.iter().any(marked)
    || pieces.len() > 1
      && pieces
        .iter()
        .any(|piece| piece.get_child_elements().iter().any(marked))
}

fn open_lines(document: &Document, owner: &Node, line: &RowLine) -> Vec<OpenLine> {
  let mut lines = Vec::new();
  let holder = document::get_node_qname(owner);
  for child in owner.get_child_elements() {
    if document::get_node_qname(&child) != pin!("ltx:p") || !is_open_box(document, &child, line) {
      continue;
    }
    let boxed = child.has_attribute("_noautoclose");
    if !boxed && opens_back(&child) {
      continue;
    }
    let own_line = child.has_attribute(OWN_LINE) || child.has_attribute("class");
    let mut pieces = Vec::new();
    if !line_pieces(document, holder, &child, line, boxed, &mut pieces) || pieces.is_empty() {
      continue;
    }
    let begins_a_line = own_line || child.has_attribute(LINE_BEFORE);
    // (one image in a box is a panel as it stands, unless it shares its line with the image before it)
    let shares_a_line = !begins_a_line
      && child
        .get_prev_element_sibling()
        .is_some_and(|previous| is_line_piece(&previous));
    if pieces.len() > 1 || shares_a_line {
      pieces[0].joined = !begins_a_line && joined(document, &child);
      pieces[0].filled = if begins_a_line {
        Fill::None
      } else {
        filled(document, &child)
      };
      lines.push(OpenLine {
        paragraph: child,
        pieces,
        begins_a_line,
        ends_a_line: own_line || !boxed,
      });
    }
  }
  lines
}

/// The things `owner` sets on its lines once `lines` are opened, line by line as the source ends them.
fn stated_lines(document: &Document, owner: &Node, open: &[OpenLine]) -> Vec<Vec<Piece>> {
  let mut lines = vec![Vec::new()];
  let add = |lines: &mut Vec<Vec<Piece>>, piece: Piece| {
    if is_panel_break_name(document::get_node_qname(&piece.node)) {
      if !is_panel_separator(&piece.node) || ends_a_line(&piece.node) {
        lines.push(Vec::new());
      }
    } else if let Some(line) = lines.last_mut() {
      line.push(piece);
    }
  };
  for child in owner.get_child_elements() {
    match open.iter().find(|open| open.paragraph == child) {
      Some(open) => {
        if open.begins_a_line {
          lines.push(Vec::new());
        }
        for piece in &open.pieces {
          add(&mut lines, piece.clone());
        }
        if open.ends_a_line {
          lines.push(Vec::new());
        }
      },
      None if is_emptied_tabular(&child) => {},
      None => {
        let (joined, filled) = (joined(document, &child), filled(document, &child));
        add(&mut lines, Piece { node: child, joined, filled });
      },
    }
  }
  lines.retain(|line| !line.is_empty());
  lines
}

/// Set the things of `lines`, paragraphs of `owner` that are lines of images in `\mbox`es and `\hbox`es (0710.0118,
/// astro-ph0307049, 1903.03129), in `owner` itself, where its rows are arranged: TeX sets the paragraph as nothing else.
fn open_paragraphs(document: &mut Document, lines: Vec<OpenLine>) -> Result<()> {
  for open in lines {
    let mut child = open.paragraph;
    let mut pieces = open.pieces;
    if open.begins_a_line
      && child
        .get_prev_element_sibling()
        .is_some_and(|previous| is_line_piece(&previous))
    {
      insert_break_before(document, &mut child)?;
    }
    if open.ends_a_line
      && let Some(mut next) = child.get_next_element_sibling()
      && !is_panel_break_name(document::get_node_qname(&next))
    {
      insert_break_before(document, &mut next)?;
    }
    let centred = child.get_attribute("align").as_deref() == Some("center")
      || child.get_attribute("class").is_some_and(|class| {
        class
          .split_whitespace()
          .any(|c| matches!(c, "ltx_centering" | "ltx_align_center"))
      });
    // (whether the next is joined to each, as `joined` reads it)
    let joins_next: Vec<bool> = pieces
      .iter()
      .skip(1)
      .map(|next| next.joined)
      .chain([child.has_attribute(document::JOINED_ATTRIBUTE)])
      .collect();
    for (piece, joins_next) in pieces.iter_mut().zip(joins_next) {
      if joins_next {
        piece.node.set_attribute(document::JOINED_ATTRIBUTE, "1")?;
      } else {
        piece.node.remove_attribute(document::JOINED_ATTRIBUTE).ok();
      }
      if document::get_node_qname(&piece.node) != pin!("ltx:break") {
        if centred {
          document.add_class(&mut piece.node, "ltx_centering")?;
        }
        if child.has_attribute(document::RAGGED_ATTRIBUTE) {
          piece.node.set_attribute(document::RAGGED_ATTRIBUTE, "1")?;
        }
      }
    }
    document.replace_node(child, pieces.into_iter().map(|piece| piece.node).collect())?;
  }
  Ok(())
}

/// Open the lines of boxes a float holds (`open_paragraphs`), unless the rows they make lose their scale
/// (`Rows::keep_their_scale`).
pub(super) fn open_line_boxes(document: &mut Document, owner: &Node, line: &RowLine) -> Result<()> {
  let open = open_lines(document, owner, line);
  if !open.is_empty()
    && Rows::of(document, &stated_lines(document, owner, &open), line).keep_their_scale()
  {
    open_paragraphs(document, open)?;
  }
  Ok(())
}

/// The widths of the things in the rows `arrange_rows` would set some lines in, a strut, a rule or another sliver beside
/// an image not counted.
struct Rows(Vec<Vec<f64>>);

/// How much more one image of a figure may be scaled than another by the row it stands in (`Rows::keep_their_scale`).
const SCALE_TOLERANCE: f64 = 1.08;

impl Rows {
  fn of(document: &Document, lines: &[Vec<Piece>], line: &RowLine) -> Self {
    let mut rows = Vec::new();
    for pieces in lines {
      let sizes: Vec<(f64, bool)> = pieces
        .iter()
        .map(|piece| {
          let (width, stated) = row_width(document, &piece.node, line);
          (width, width_is_known(document, &piece.node, stated))
        })
        .collect();
      let mut row = Vec::new();
      let mut used = 0.0;
      let mut state = LineState::default();
      for (at, (piece, (width, known))) in pieces.iter().zip(&sizes).enumerate() {
        // (what follows it whatever it adds up to)
        let unit: f64 = pieces[at + 1..]
          .iter()
          .zip(&sizes[at + 1..])
          .take_while(|(piece, _)| piece.joined)
          .map(|(_, (width, _))| width)
          .sum();
        state.width = used as i64;
        if at > 0
          && !line.one_row
          && !piece.joined
          && (used + width + unit) as i64 > line.width as i64
          && (!known || line.can_end(state, &piece.node))
        {
          rows.push(std::mem::take(&mut row));
          used = 0.0;
          state = piece.filled.begins();
        } else {
          state.fills |= piece.filled.within();
        }
        state.unknown |= !known;
        used += width;
        let image = |q: &str| matches!(q, "ltx:graphics" | "ltx:picture");
        let qname = document::get_node_qname(&piece.node);
        if with(qname, image)
          || qname != pin!("ltx:rule") && *width > SLIVER * line.width.min(used)
          || sized_things(document, &piece.node).any
        {
          row.push(*width);
        }
      }
      rows.push(row);
    }
    Rows(rows)
  }

  fn widest(&self) -> usize { self.0.iter().map(Vec::len).max().unwrap_or(0) }

  /// Whether images set in these rows keep the sizes they have to each other under the stylesheets of today, which give
  /// each cell of a row an equal share of the line whatever its image's: equal images, as many in each row. The rest
  /// wait for the stylesheets that read `panelwidth` (FIGURE_MODEL.md §7, batch 5).
  fn keep_their_scale(&self) -> bool {
    let cells = || {
      self
        .0
        .iter()
        .flat_map(|row| row.iter().map(|width| width * row.len() as f64))
    };
    let (least, most) = (
      cells().fold(f64::MAX, f64::min),
      cells().fold(0.0, f64::max),
    );
    most <= SCALE_TOLERANCE * least
  }
}

/// Arrange the boxes in a float that own their rows (`owns_rows`), innermost first.
pub(super) fn arrange_boxes(document: &mut Document, owner: &Node, line: &RowLine) -> Result<()> {
  for mut child in owner.get_child_elements() {
    // (a box its caption made a float once it was closed, `absorb_figure_material`: 2405.15860)
    let unarranged = box_panel_width(&child).is_some() && panel_rows(&child).is_empty();
    let holder = with(document::get_node_qname(&child), |q| {
      matches!(q, "ltx:block" | "ltx:inline-block" | "ltx:p" | "ltx:text")
        || unarranged && PANEL_FLOATS.contains(&q)
    });
    // (a scaled box's things are the line's once it folds, `own_folded_row`)
    if !holder || is_transformed(&child) {
      continue;
    }
    let framed = child.has_attribute("framed");
    let inner = match box_panel_width(&child) {
      Some(width) => {
        let delta = if line.real {
          panel_width_delta(document, &child)
        } else {
          0.0
        };
        RowLine {
          width: width + delta,
          hsize: width,
          one_row: false,
          // (a class's centred floats centre their boxes too: revtex4-2.cls:6770 `\appdef\@parboxrestore{\centering}`)
          ragged: line.centred,
          emergency: box_emergency_stretch(&child, line.emergency),
          ..*line
        }
      },
      None => RowLine {
        one_row: line.one_row || framed || child.has_attribute("_noautoclose"),
        ..*line
      },
    };
    let block = !with(document::get_node_qname(&child), |q| {
      matches!(q, "ltx:p" | "ltx:text")
    });
    let open = if block {
      open_lines(document, &child, &inner)
    } else {
      Vec::new()
    };
    let owns = (block || framed) && owns_rows(document, &child, &inner, &open);
    if owns {
      open_paragraphs(document, open)?;
    }
    arrange_boxes(document, &child, &inner)?;
    if owns {
      own_rows(document, &mut child, &inner)?;
    }
  }
  Ok(())
}

/// Does a box in a float, `open` its lines to be opened, own its rows (FIGURE_MODEL.md rule 2, I1; 2107.09731,
/// 1112.6053): is every piece of it an image or a box whose share of its line is known, none on another, two or more of
/// them on one line, at one scale? A box of one, of a stack, or with words, a tabular or a list among them does not.
fn owns_rows(document: &Document, node: &Node, line: &RowLine, open: &[OpenLine]) -> bool {
  let words = node.get_child_nodes().iter().any(|child| {
    child.get_type() == Some(NodeType::TextNode) && !child.get_content().trim().is_empty()
  });
  if words || !line.evaluated {
    return false;
  }
  let lines = stated_lines(document, node, open);
  let pieces = || {
    lines
      .iter()
      .flatten()
      .map(|piece| &piece.node)
      .filter(|node| {
        !with(document::get_node_qname(node), |q| {
          q == "ltx:note" || q == "ltx:indexmark"
        })
      })
  };
  // (a paragraph not opened is a line with more than its things: 1812.05002)
  let on_a_line = |piece: &Node| {
    let (width, stated) = row_width(document, piece, line);
    stated
      && states_its_width(piece)
      && (width > 0.0 || document::get_node_qname(piece) == pin!("ltx:rule"))
      && (box_panel_width(piece).is_some() || document::get_node_qname(piece) != pin!("ltx:p"))
  };
  let overlaid = || {
    lines.iter().any(|line_of| {
      line_of
        .windows(2)
        .any(|pair| lies_on(document, &pair[0].node, &pair[1].node, line))
    })
  };
  if !pieces().all(on_a_line) || overlaid() {
    return false;
  }
  let rows = Rows::of(document, &lines, line);
  // (boxes of a declared width stand side by side at it, and the images of a frame stay in line)
  let sized_by_cells =
    !node.has_attribute("framed") && !pieces().all(|piece| box_panel_width(piece).is_some());
  rows.widest() > 1 && (!sized_by_cells || rows.keep_their_scale())
}

/// Arrange the rows of a box that owns them (`owns_rows`) as a float's are.
fn own_rows(document: &mut Document, node: &mut Node, line: &RowLine) -> Result<()> {
  let widths = arrange_rows(document, node, line)?;
  let layout = PanelLayout {
    widths,
    line: line.width,
    column: None,
    evaluated: line.evaluated,
    real: line.real,
    relative: false,
    page_column: None,
    absolute: false,
    margin: false,
    own_line: false,
  };
  annotate_panel_rows(document, node, &layout)?;
  Ok(())
}

/// The mark of a line end `arrange_rows` computed.
pub(super) const COMPUTED_BREAK: &str = "_computedbreak";

/// Take the rows from `node`, a box of a float whose line is not exact: a stylesheet would set its images at an equal
/// share of it, not at their widths (1606.03774 Fig. 6). The lines the source ends stay, and the rows of boxes that
/// declare their widths, which stand at them (2107.09731).
pub(super) fn disown_rows(document: &mut Document, node: &mut Node) -> Result<()> {
  if !node.has_attribute("panelcols")
    || with(document::get_node_qname(node), |q| {
      PANEL_FLOATS.contains(&q)
    })
    || panel_rows(node)
      .iter()
      .flatten()
      .all(|panel| box_panel_width(panel).is_some())
  {
    return Ok(());
  }
  node.remove_attribute("panelcols")?;
  for class in ["ltx_panels_matrix", "ltx_panels_gallery"] {
    document.remove_class(node, class);
  }
  for mut child in node.get_child_elements() {
    if child.has_attribute(COMPUTED_BREAK) {
      document.remove_node(child);
    } else {
      document.remove_class(&mut child, "ltx_figure_panel");
    }
  }
  Ok(())
}

/// The line box of the things of a box that owns its rows, in the line box `outer` it is set in: its declared width, or
/// that line (an unsized `\vbox`, a frame).
pub(super) fn box_line(document: &Document, node: &Node, outer: LineBox) -> Option<LineBox> {
  let Some(width) = box_panel_width(node) else {
    return Some(outer);
  };
  let delta = if outer.real {
    panel_width_delta(document, node)
  } else {
    0.0
  };
  Some(LineBox { line: width + delta, ..outer })
}

/// A scaled box of several graphics that folded into their sizes (`fold_scaled_box`) is one row, however wide.
pub(super) fn own_folded_row(
  document: &mut Document,
  node: &mut Node,
  line_box: LineBox,
) -> Result<()> {
  let line = RowLine {
    width:     line_box.line,
    hsize:     line_box.line,
    real:      line_box.real,
    evaluated: true,
    one_row:   true,
    centred:   false,
    ragged:    false,
    emergency: 0,
  };
  open_line_boxes(document, node, &line)?;
  let rows = Rows::of(document, &stated_lines(document, node, &[]), &line);
  let mut things = node.get_child_elements();
  if rows.widest() < 2 || !rows.keep_their_scale() || !things.iter().all(states_its_width) {
    return Ok(());
  }
  for thing in &mut things {
    document.add_class(thing, "ltx_figure_panel")?;
  }
  document.add_class(node, "ltx_panels_gallery")?;
  document.set_attribute(node, "panelcols", &things.len().to_string())?;
  complete_row_owner(document, node, line_box)
}
