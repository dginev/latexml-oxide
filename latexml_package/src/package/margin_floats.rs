//! `{marginfigure}` and `{margintable}` of a class that sets them in the margin (tufte-common.def:1110-1141, sidenotes.sty):
//! a figure and a table of their own, not a box inside a closed margin note.
use crate::{engine::latex_constructs::*, prelude::*};

/// The begin of a margin float: a box `\marginparwidth` wide (`\begin{minipage}{\marginparwidth}`), after
/// `before_xfloat`, which sets the text column's width and the body font; `font` is the class's for its text.
fn begin_margin_float(float_type: &str, font: &str) -> Result<()> {
  before_xfloat(float_type, false)?;
  declare_margin_float();
  match lookup_dimension("\\marginparwidth") {
    Some(width) if width.value_of() > 0 => set_minipage_width(width)?,
    _ => {},
  }
  digest(T_CS!(font))?;
  Ok(())
}

/// Defines both, their text set in `font`. The optional argument shifts the float down the margin and is no placement.
#[rustfmt::skip]
pub fn define_margin_floats(font: &'static str) -> Result<()> {
  DefEnvironment!("{marginfigure} OptionalUndigested",
    "^^<ltx:figure xml:id='#id' inlist='#inlist' class='ltx_marginfigure'>#tags#body</ltx:figure>",
    properties => { stored_map!("layout" => "vertical") },
    tex_group => { TexGroup::Box },
    before_digest => { begin_margin_float("figure", font)?; },
    after_digest => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical");
  DefEnvironment!("{margintable} OptionalUndigested",
    "^^<ltx:table xml:id='#id' inlist='#inlist' class='ltx_margintable'>#tags#body</ltx:table>",
    properties => { stored_map!("layout" => "vertical") },
    tex_group => { TexGroup::Box },
    before_digest => { begin_margin_float("table", font)?; },
    after_digest => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical");
  Ok(())
}
