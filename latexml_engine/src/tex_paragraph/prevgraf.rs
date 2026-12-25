//! `\prevgraf`, the lines of the last paragraph of the vertical list being built (tex.web §211-219 `pg_field`, §890).
use latexml_core::{
  common::font::{Font, is_finished_paragraph},
  state::{bind_value_in_frame, frame_of_binding, is_value_bound, value_in_frame},
};

use crate::prelude::*;

/// What the number is read from: a [`Stored::Number`] assigned, or the paragraph, whose lines are counted when asked.
const PREVGRAF: &str = "lx@prevgraf";
/// tex.web §1200: a display counts as three lines.
const DISPLAY_LINES: i64 = 3;

/// The stack frame of the vertical list being built, which every group inside it shares.
fn list_frame() -> Option<usize> {
  (0..)
    .map_while(|n| frame_of_binding("BOUND_MODE", n))
    .find(|frame| match value_in_frame("BOUND_MODE", *frame) {
      Some(Stored::String(mode)) => with(mode, |mode| mode.ends_with("vertical")),
      _ => false,
    })
}

pub(super) fn set_prevgraf(value: Stored) {
  match list_frame() {
    Some(frame) => bind_value_in_frame(PREVGRAF, frame, value),
    None => assign_value(PREVGRAF, value, Some(Scope::Global)),
  }
}

/// 0 at the start of a box, and in a paragraph (§1091 `new_graf`).
pub(super) fn prevgraf() -> Result<i64> {
  if lookup_mode() == pin!("horizontal") {
    return Ok(0);
  }
  let value = match list_frame() {
    Some(frame) if is_value_bound(PREVGRAF, Some(frame)) => value_in_frame(PREVGRAF, frame),
    Some(_) => None,
    None => lookup_value(PREVGRAF),
  };
  Ok(match value {
    Some(Stored::Number(n)) => n.value_of(),
    Some(Stored::VecDigested(paragraph)) => lines_of(&paragraph)?,
    _ => 0,
  })
}

fn lines_of(paragraph: &[Digested]) -> Result<i64> {
  let mut lines = 0;
  for item in paragraph {
    lines += if is_finished_paragraph(item) {
      Font::paragraph_line_count(item)?
    } else {
      DISPLAY_LINES
    };
  }
  Ok(lines)
}

/// At a `\par` (its material on the list): keeps the paragraph it ends, a display's text before and after it included.
/// One that ends in what LaTeXML lists by itself (a table, a `\parbox`, a footnote) is a line, a null one none (§1096).
pub(super) fn note_paragraph_end(was_in_paragraph: bool, holds_something: bool) {
  let mut paragraph = with_box_list(|list| {
    let mut paragraph: Vec<Digested> = Vec::new();
    // Backwards: the paragraph's text, or a display, which its text and the `\par` LaTeXML sets before it precede.
    for item in list.iter().rev() {
      let after_display = paragraph.last().is_none_or(is_display);
      if is_display(item) || (after_display && is_finished_paragraph(item)) {
        paragraph.push(item.clone());
      } else if paragraph.is_empty() || !after_display || !item.get_property_bool("internal_par") {
        break;
      }
    }
    paragraph.reverse();
    paragraph
  });
  if !paragraph.is_empty() {
    // (how much wider a line may be set, tex.web §851: `\rightskip0pt minus\maxdimen` makes any text one)
    let minus = |skip| lookup_glue(skip).and_then(|glue| glue.minus).unwrap_or(0);
    let shrink = minus("\\leftskip").saturating_add(minus("\\rightskip"));
    if shrink > 0 {
      for item in &mut paragraph {
        item.set_property("shrink", Dimension::new(shrink));
      }
    }
    set_prevgraf(Stored::VecDigested(paragraph));
  } else if was_in_paragraph {
    set_prevgraf(Stored::Number(Number::new(i64::from(holds_something))));
  }
}

fn is_display(item: &Digested) -> bool {
  matches!(item.get_property("mode").as_deref(), Some(Stored::String(mode)) if *mode == pin!("display_math"))
}
