//! Where the glue of a `\vbox` of assigned height puts what the box holds (tex.web §668-§679 `vpack`, §629-§634
//! `vlist_out`).

use latexml_core::common::glue::FillCode;

use crate::prelude::*;

/// The glue of a `\vskip` in a vertical list (`\vss` and its sisters are `\vskip`s, tex.web §1060).
fn glue_of(piece: &Digested) -> Option<Glue> {
  let DigestedData::Whatsit(whatsit) = piece.data() else {
    return None;
  };
  let whatsit = whatsit.try_borrow().ok()?;
  if !(whatsit.get_property_bool("isSkip") && whatsit.get_property_bool("isVerticalSpace")) {
    return None;
  }
  match whatsit.get_arg(1).map(Digested::data) {
    Some(DigestedData::RegisterValue(RegisterValue::Glue(glue))) => Some(*glue),
    _ => None,
  }
}

/// A glue's stretch or shrink and its order (0 finite, 1 `fil`, 2 `fill`, 3 `filll`).
fn part(amount: Option<i64>, fill: Option<FillCode>) -> (usize, i64) {
  let order = match fill {
    None => 0,
    Some(FillCode::Fil) => 1,
    Some(FillCode::Fill) => 2,
    Some(FillCode::Filll) => 3,
  };
  (order, amount.unwrap_or(0))
}

/// How far the glue of `list` moves its drawn pieces when the list, `natural` high (down to its last base line), is
/// set to `target`: the move of the first piece and of the last (both down; up is negative). TeX sets every glue of
/// the highest order present by one ratio, `glue_set` (§673 stretching, §676 shrinking, at most all of a finite
/// shrink); a piece is drawn if it is no space and has a size.
pub(super) fn drawn_shift(
  list: &Digested,
  natural: Dimension,
  target: Dimension,
) -> Result<(Dimension, Dimension)> {
  // (a glue digested on its own is a list of one)
  let pieces: Vec<Digested> = list.unlist().iter().flat_map(Digested::unlist).collect();
  let glues: Vec<Option<Glue>> = pieces.iter().map(glue_of).collect();
  let excess = target.value_of() - natural.value_of();
  let stretching = excess > 0;
  let part_of = |glue: &Glue| {
    if stretching {
      part(glue.plus, glue.pfill)
    } else {
      part(glue.minus, glue.mfill)
    }
  };
  let mut totals = [0i64; 4];
  for glue in glues.iter().flatten() {
    let (order, amount) = part_of(glue);
    totals[order] += amount;
  }
  let order = (0..4).rev().find(|o| totals[*o] != 0);
  let (Some(order), true) = (order, excess != 0) else {
    return Ok(Default::default());
  };
  let mut ratio = excess.abs() as f64 / totals[order] as f64;
  if !stretching && order == 0 && totals[0] < -excess {
    ratio = 1.0; // §677: an overfull box shrinks its glue fully
  }
  let sign = if stretching { 1.0 } else { -1.0 };
  let (mut moved, mut first, mut last) = (0f64, None, 0f64);
  for (piece, glue) in pieces.iter().zip(&glues) {
    if let Some(glue) = glue {
      let (its_order, amount) = part_of(glue);
      if its_order == order {
        moved += sign * ratio * amount as f64;
      }
    } else if !piece.get_property_bool("isSpace") {
      let (_, h, d, ..) = piece.clone().get_size(None)?;
      if h.value_of() + d.value_of() > 0 {
        first.get_or_insert(moved);
        last = moved;
      }
    }
  }
  let sp = |v: f64| Dimension::new(v.round() as i64);
  Ok((sp(first.unwrap_or(0.0)), sp(last)))
}
