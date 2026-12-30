//! A `\makebox` or `\framebox` at least `\hsize` wide, `\makebox[\textwidth][c]{\subfloat…}` (latex.ltx:16099
//! `\@imakebox`, :16196 `\@iframebox`), leaves no room beside it: the sub-floats in it begin a row, and so does what
//! follows them, but where one `\hbox` holds both (FIGURE_MODEL.md R12; 2307.14887 A2.F14). No element holds the
//! sub-floats of such a box, a text cannot; `PANEL_HBOX_ROW` names the boxes round a sub-float.

use super::*;

/// The state value that marks the group of a box at least as wide as the line.
const LINE_BOX: &str = "lx@panel@line@box";

/// A `\makebox` or `\framebox` ends, in its own group.
pub(super) fn note_line_box(whatsit: &Whatsit) {
  if !lookup_bool("lx@in@float") {
    return;
  }
  // (a multiple of the content's width, `[1.5\width]`, latex.ltx:16085 `\@begin@tempboxa`, is our measure, stated
  // nowhere: read after the box, the tokens give another length)
  let Ok(Some(StatedSize {
    width: Some(tokens),
    given: (Some(given), _),
    ..
  })) = stated_size_of(whatsit)
  else {
    return;
  };
  let Some(registers) = width_registers() else {
    return;
  };
  // (the class's real line, where it is not the registers': `[margin=1in]{geometry}` and a `\makebox[13cm]`)
  let real = match panel_geometry() {
    Some((ours, real)) if ours[3] == registers[3] => real,
    _ => registers,
  };
  let width = |registers| evaluate_stated_length(&tokens, registers, false);
  let wide = match (width(registers), width(real)) {
    (Ok(Some(stated)), Ok(Some(width))) => {
      (stated as f64 - given).abs() <= STATED_LENGTH_TOLERANCE
        && width as f64 + STATED_LENGTH_TOLERANCE >= real[3] as f64
    },
    // (a text is measured once, calc.sty:124-137: the box's own width, the same on every line; 2108.01744, 2501.05340)
    (Err(Unevaluable::Text), _) => given + STATED_LENGTH_TOLERANCE >= real[3] as f64,
    // (with a part of the line, `[\widthof{x}+.93\linewidth]`: the text's part, and the rest on the real line)
    (Err(Unevaluable::TextAnd(ours)), Err(Unevaluable::TextAnd(rest))) => {
      given + (rest - ours) as f64 + STATED_LENGTH_TOLERANCE >= real[3] as f64
    },
    _ => false,
  };
  if wide {
    assign_value(
      &line_box(&current_frame_id().to_string()),
      true,
      Some(Scope::Global),
    );
  }
}

fn line_box(group: &str) -> String { s!("{LINE_BOX}@{group}") }

/// Whether the row ends between two panels: they stand in different boxes as wide as the line, or only one of them in
/// one, and no `\hbox` holds both.
pub(super) fn part(document: &Document, before: &Node, panel: &Node) -> bool {
  let boxes = |node: &Node| hboxes_round(document, node).map_or(String::new(), to_string);
  let (before, panel) = (boxes(before), boxes(panel));
  let marked = |boxes: &str| boxes.split(' ').any(|group| lookup_bool(&line_box(group)));
  before.rsplit(' ').next() != panel.rsplit(' ').next() && (marked(&before) || marked(&panel))
}
