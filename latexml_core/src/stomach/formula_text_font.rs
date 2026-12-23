//! The text font of a formula: what its text boxes are set in (tex.web §1076), and the size of those that follow the
//! script they are in instead (amstext.sty:28-39).
use std::rc::Rc;

use crate::{
  common::{font::Font, store::Stored},
  state::*,
};

/// The math font a text box of a formula was opened under, bound in the box's own frame.
const MATH_FONT_AROUND: &str = "mathfont_around";
const FOLLOWED_STYLE: &str = "followed_style";

/// A box that leaves math starts in the formula's text font.
pub(super) fn start_text_of_formula() {
  if let Some(font) = hbox_font_in_math()
    && let Some(around) = lookup_font()
  {
    assign_value(MATH_FONT_AROUND, around, Some(Scope::Local));
    assign_font(font, Some(Scope::Local));
  }
}

/// The font an `\hbox` opened in math gets: the formula's text font (`savedfont`) at its size, in a script too (tex.web
/// §1076; Perl Stomach.pm:531-536 takes the script's size), with the current colour and background; `None` without one.
pub fn hbox_font_in_math() -> Option<Rc<Font>> {
  let curfont = lookup_font()?;
  let Some(Stored::Font(saved_font)) = lookup_value("savedfont") else {
    return None;
  };
  Some(Rc::new(saved_font.merge(Font {
    color: curfont.color,
    bg: curfont.bg,
    ..Font::default()
  })))
}

/// A font selected in a formula is the text font of its boxes, to the end of the group (tex.web §1217, §1076): a size
/// switch (latex.ltx:14103 `\@setfontsize`, whose `\@nomath` only warns and whose `\selectfont` leaves a `\font` identifier
/// for NFSS's font again) or a `\font` identifier. Nothing in text.
pub fn merge_text_font_of_formula(chosen: &Font) {
  if lookup_bool_sym(crate::pin!("IN_MATH"))
    && let Some(Stored::Font(saved_font)) = lookup_value("savedfont")
  {
    let font = if chosen.name.is_some() {
      // (NFSS's font, for the next selection to return to, as `merge_font_ref` keeps it)
      let nfss_font = saved_font
        .nfss_font
        .clone()
        .or_else(|| Some(std::sync::Arc::new((*saved_font).clone())));
      Font {
        nfss_font,
        ..saved_font.merge_ref(chosen)
      }
    } else {
      saved_font.nfss_restored().merge_ref(chosen)
    };
    assign_value("savedfont", Rc::new(font), Some(Scope::Local));
  }
}

/// In a text box that has just left a formula: the size of the script it is in, which amstext's `\text` takes
/// (amstext.sty:28-39), where a plain `\hbox` keeps the text's. A box inside such a box has left no formula.
pub fn follow_script_size() {
  if is_value_bound(MATH_FONT_AROUND, Some(0))
    && let Some(Stored::Font(around)) = lookup_value(MATH_FONT_AROUND)
    && let Some(font) = lookup_font()
  {
    assign_font(
      Rc::new(font.merge(Font {
        size: around.size,
        ..Font::default()
      })),
      Some(Scope::Local),
    );
    if let Some(style) = around.get_mathstyle() {
      assign_value(FOLLOWED_STYLE, style.to_string(), Some(Scope::Local));
    }
  }
}

/// The style [`follow_script_size`] sized the box begun last by, if it did.
pub fn followed_style() -> Option<String> {
  is_value_bound(FOLLOWED_STYLE, Some(0)).then(|| lookup_string(FOLLOWED_STYLE))
}
