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

/// The listing's attribute `key`, a colour, set where the constructor stands in it.
fn set_colour(document: &mut Document, key: &str, props: &SymHashMap<Stored>) -> Result<()> {
  let Some(colour) = props.get("color") else {
    return Ok(());
  };
  let mut node = document.get_element();
  while let Some(mut listing) = node {
    if document::get_node_qname(&listing) == pin!("ltx:listing") {
      return document.set_attribute(&mut listing, key, &colour.to_string());
    }
    node = listing.get_parent();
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

pub(super) fn define() -> Result<()> {
  DefConstructor!("\\lst@@@set@backgroundcolor",
  sub[document, _args, props] { set_colour(document, "backgroundcolor", props)?; },
  reversion => "",
  properties => {
    let cmd = lst_get_tokens("backgroundcolor");
    if cmd.is_empty() { stored_map!() } else { drawn_colour(cmd) }
  });
  DefConstructor!("\\lst@@@set@rulecolor",
  sub[document, _args, props] { set_colour(document, "framecolor", props)?; },
  reversion => "",
  properties => {
    let cmd = lst_get_tokens("rulecolor");
    // (without a `rulecolor` a frame has the colour of the code)
    let drawn = !cmd.is_empty() || lst_frame_sides(&lst_get_literal("frame")).is_some();
    if drawn && frame_has_rules()? { drawn_colour(cmd) } else { stored_map!() }
  });
  Ok(())
}
