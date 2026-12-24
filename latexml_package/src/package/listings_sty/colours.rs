//! The colours of a listing's frame and background: the keys store the commands (`\lst@bkgcolor`, `\lst@rulecolor`), run once
//! when the listing is drawn, after `basicstyle` (listings.sty:1384-1386), which may define their colours or be the `.` of a
//! mix. Perl runs them where the key is set (listings.sty.ltxml:945-953). Repros `listings-algorithms/*listing*colour*`.
use latexml_core::common::color::Color;

use super::{lst_frame_sides, lst_get_literal, lst_get_tokens, lst_skip};
use crate::prelude::*;

/// The colour current after `cmd`, which is run in a group; `None` where it names an undefined command (callouts:
/// `\lstset{backgroundcolor=\color{cyan!10}}` before tikz loads xcolor).
fn colour_after(cmd: Tokens) -> Option<Color> {
  if holds_undefined(&cmd) {
    return None;
  }
  bgroup();
  let _ = digest(cmd);
  let colour = lookup_font().and_then(|font| font.color);
  egroup().ok();
  colour
}

fn holds_undefined(cmd: &Tokens) -> bool {
  (cmd.unlist_ref().iter())
    .any(|t| t.get_catcode() == Catcode::CS && lookup_definition(t).ok().flatten().is_none())
}

/// Whether the frame's rules show: `framerule=0pt` leaves its space and background (lipics-v2018.cls:556; 1807.08242).
pub(super) fn frame_has_rules() -> Result<bool> {
  Ok(lst_get_tokens("framerule").is_empty() || lst_skip("framerule")?.value_of() != 0)
}

/// The attribute `key`, a colour, of the listing (or its line, `holder`) the constructor stands in.
fn set_colour(
  document: &mut Document,
  holder: SymStr,
  key: &str,
  props: &SymHashMap<Stored>,
) -> Result<()> {
  let Some(colour) = props.get("color") else {
    return Ok(());
  };
  let mut node = document.get_element();
  while let Some(mut element) = node {
    if document::get_node_qname(&element) == holder {
      return document.set_attribute(&mut element, key, &colour.to_string());
    }
    node = element.get_parent();
  }
  Ok(())
}

/// The colour `cmd` draws with, for [`set_colour`]; an inline listing has none (Perl #2824).
fn drawn_colour(cmd: Tokens) -> SymHashMap<Stored> {
  let inline = lookup_value("LISTINGS_INLINE").is_some();
  match (!inline).then(|| colour_after(cmd)).flatten() {
    Some(colour) => stored_map!("color" => Stored::String(pin(colour.to_attribute()))),
    None => stored_map!(),
  }
}

/// lstlinebgrd's background of the line that starts (lstlinebgrd.sty:57-68): `linebackgroundcolor`'s code, run after
/// `basicstyle` and `\color{-.}`, the complement of the code's colour, which stays where the code sets none; `\value{lstnumber}`
/// is the line's. White is stated only over a listing's own background. Witness 2203.13474.
fn line_background() -> Option<Stored> {
  let code = lst_get_tokens("linebackgroundcolor");
  if code.is_empty() || lookup_value("LISTINGS_INLINE").is_some() {
    return None;
  }
  let mut painted = lst_get_tokens("basicstyle").unlist();
  painted.extend(TokenizeInternal!(r"\color{-.}").unlist());
  painted.extend(code.unlist());
  let colour = colour_after(Tokens::new(painted))?.to_attribute();
  let unseen = colour == "#FFFFFF" && lst_get_tokens("backgroundcolor").is_empty();
  (!unseen).then(|| Stored::String(pin(colour)))
}

pub(super) fn define() -> Result<()> {
  DefConstructor!("\\lst@@@set@backgroundcolor",
  sub[document, _args, props] { set_colour(document, pin!("ltx:listing"), "backgroundcolor", props)?; },
  reversion => "",
  properties => {
    let cmd = lst_get_tokens("backgroundcolor");
    if cmd.is_empty() { stored_map!() } else { drawn_colour(cmd) }
  });
  DefConstructor!("\\lst@@@set@rulecolor",
  sub[document, _args, props] { set_colour(document, pin!("ltx:listing"), "framecolor", props)?; },
  reversion => "",
  properties => {
    let cmd = lst_get_tokens("rulecolor");
    // (without a `rulecolor` a frame has the colour of the code)
    let drawn = !cmd.is_empty() || lst_frame_sides(&lst_get_literal("frame")).is_some();
    if drawn && frame_has_rules()? { drawn_colour(cmd) } else { stored_map!() }
  });
  // lstlinebgrd.sty:57: from `\lst@PlaceNumber`, so on the lines whose number is placed (`stepnumber`,
  // `numberblanklines`).
  DefConstructor!("\\lst@linebgrd",
  sub[document, _args, props] { set_colour(document, pin!("ltx:listingline"), "backgroundcolor", props)?; },
  reversion => "",
  properties => {
    match line_background() {
      Some(colour) => stored_map!("color" => colour),
      None => stored_map!(),
    }
  });
  Ok(())
}
