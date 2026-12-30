use latexml_core::common::cleaners::class_token;

use crate::{
  engine::latex_constructs::{after_float, before_float, set_float_line},
  prelude::*,
};

// wrapfig.sty — wrapping figures/tables around text
LoadDefinitions!({
  // A wrap float carries the kernel floats' `^^` float-up marker (sect09.rs `{figure}`): one opened in a container that
  // cannot hold it (a `{quote}`, an `{abstract}`) lands after it, as TeX floats it out of a list ("forced to float",
  // wrapfig.sty:51-52, :253-257); in a box (a `\footnote`, a cell) it is set in place (`note_wrap_float_box`). Perl
  // wrapfig.sty.ltxml:22 has no marker and errs. 2604.11706; OD #1254.
  DefEnvironment!("{wrapfigure} [Number] Position [Dimension] {Dimension}",
    "^^<ltx:figure xml:id='#id' inlist='#inlist' float='#float' ?#width(width='#width')>#tags#body</ltx:figure>",
    mode => "internal_vertical",
    after_digest_begin => sub[whatsit] {
      // INTENTIONAL DIVERGENCE from Perl wrapfig.sty.ltxml (which captures the
      // mandatory {Dimension} wrap width as arg 4 but then DISCARDS it): emit it
      // as the figure @width (→ base-styling `width:`) so the float — image AND
      // caption — is capped to the declared wrap width instead of expanding to
      // fit a single-line caption (which leaves a small figure in an enormous
      // box). Mirrors the {minipage} width idiom. See OXIDIZED_DESIGN.
      set_wrap_float(whatsit, 2, 4);
      note_wrap_float_box(whatsit);
    },
    // The begin code opens a TeX group of its own: wrapfig.sty:58 `\vtop\bgroup`.
    tex_group => { TexGroup::Box },
    before_digest => { before_float("figure", None) },
    after_digest => sub[whatsit] { after_float(whatsit); Ok(Vec::new()) },
    before_construct => sub[document, whatsit] { set_wrap_float_in_place(document, whatsit, "ltx:figure")?; }
  );

  DefEnvironment!("{wraptable} [Number] Position [Dimension] {Dimension}",
    "^^<ltx:table xml:id='#id' inlist='#inlist' float='#float' ?#width(width='#width')>#tags#body</ltx:table>",
    mode => "internal_vertical",
    after_digest_begin => sub[whatsit] {
      // Same intentional divergence as {wrapfigure}: cap the float to the
      // declared wrap width (Perl discards it). See OXIDIZED_DESIGN.
      set_wrap_float(whatsit, 2, 4);
      note_wrap_float_box(whatsit);
    },
    // The begin code opens a TeX group of its own: wrapfig.sty:58 `\vtop\bgroup`.
    tex_group => { TexGroup::Box },
    before_digest => { before_float("table", None) },
    after_digest => sub[whatsit] { after_float(whatsit); Ok(Vec::new()) },
    before_construct => sub[document, whatsit] { set_wrap_float_in_place(document, whatsit, "ltx:table")?; }
  );

  // wrapfig.sty:40 `\def\wrapfloat#1{\def\@captype{#1}…}`, the generic form `wrapfigure` and `wraptable` (:42-43) are
  // made of: `\begin{wrapfloat}{<type>}{r}{<width>}` is the wrapped float of that type, an `ltx:figure` or
  // `ltx:table` for those two, else the float package's `ltx:float` (float_sty.rs, `ltx_float_<type>`). Perl's
  // wrapfig.sty.ltxml:21-48 defines only the two (2411.16612's `{wrapfloat}{listing}`: "undefined {wrapfloat}",
  // "\caption outside any known float", three listing references wrong; KNOWN_PERL_ERRORS #1118). Guard
  // `perfect_kernel_batch78s::wrapfloat_of_a_newfloat_type`.
  DefEnvironment!("{wrapfloat}{} [Number] Position [Dimension] {Dimension}",
    // The float-up marker heads each branch, as a leading one does not reach into a conditional (OD #1254).
    "?#isfigure(^^<ltx:figure xml:id='#id' inlist='#inlist' float='#float' ?#width(width='#width')>#tags#body</ltx:figure>)\
     (?#istable(^^<ltx:table xml:id='#id' inlist='#inlist' float='#float' ?#width(width='#width')>#tags#body</ltx:table>)\
     (^^<ltx:float xml:id='#id' inlist='#inlist' float='#float' ?#class(class='#class') ?#width(width='#width')>#tags#body</ltx:float>))",
    mode => "internal_vertical",
    // The begin code opens a TeX group of its own: wrapfig.sty:58 `\vtop\bgroup`.
    tex_group => { TexGroup::Box },
    after_digest_begin => sub[whatsit] {
      let ftype = whatsit.get_arg(1).map(|a| a.to_string().trim().to_string()).unwrap_or_default();
      match ftype.as_str() {
        "figure" => { whatsit.set_property("isfigure", Stored::Bool(true)); },
        "table" => { whatsit.set_property("istable", Stored::Bool(true)); },
        _ => {
          if let Some(class) = class_token("ltx_float_", &ftype) {
            whatsit.set_property("class", Stored::from(class));
          }
        },
      }
      // The type's float begins here, once its argument is read (as wrapstuff_sty.rs `{wrapstuff}`).
      before_float(&ftype, None)?;
      set_wrap_float(whatsit, 3, 5);
      note_wrap_float_box(whatsit);
    },
    after_digest => sub[whatsit] { after_float(whatsit); Ok(Vec::new()) },
    before_construct => sub[document, whatsit] {
      let qname = if whatsit.get_property_bool("isfigure") {
        "ltx:figure"
      } else if whatsit.get_property_bool("istable") {
        "ltx:table"
      } else {
        "ltx:float"
      };
      set_wrap_float_in_place(document, whatsit, qname)?;
    }
  );
  // wrapfig.sty:265-301: loaded after float.sty, wrapfig extends `\float@restyle` (`\restylefloat` of the older
  // float.sty), which `\newfloat` runs, so that each float type declared after it has its `wrap<type>` environment,
  // `\wrapfloat{<type>}` (float_sty.rs `\lx@float@newfloat`).
  if is_defined("\\restylefloat") {
    AssignValue!(WRAPFIG_NEWFLOAT_WRAP => true, Some(Scope::Global));
  }

  // The wrap width states the float's own line: its `panelline` is exact only where that width is a share of the
  // column (`after_float`; OXIDIZED_DESIGN_DIVERGENCES #1190). Witnesses 2109.08655 (`{5.5cm}`), 1201.0130 (`{8.8cm}`),
  // no line.
  declare_panel_width("\\begin{wrapfigure}", 4, &[], &[]);
  declare_panel_width("\\begin{wraptable}", 4, &[], &[]);

  DefMacro!("\\WFclear", "\\par");
  DefRegister!("\\wrapoverhang", Dimension!("0pt"));
});

/// Set by wrapfig loaded after float.sty: `\newfloat` gives its type a `wrap<type>` environment (wrapfig.sty:265-301).
pub(crate) const WRAPFIG_NEWFLOAT_WRAP: &str = "wrapfig_newfloat_wrap";

/// Whether a wrap float begins in a box (`\ifinner`, the frame's `INNER_BOX` sign, tex.web §211: a footnote, a
/// `\parbox`, a cell), where wrapfig.sty:104-107 `\WF@putfigmaybe` sets it in place, not floated; floatflt sets one in a
/// footnote there too. TeX tests the mode at the next paragraph's start, in the same box.
pub(crate) fn note_wrap_float_box(whatsit: &mut Whatsit) {
  if lookup_bool("INNER_BOX") {
    whatsit.set_property("inner", Stored::Bool(true));
  }
}

/// A wrap float begun in a box (`note_wrap_float_box`) is set where it stands (`Document::set_in_place`), so its `^^`
/// marker does not float it out of the box.
pub(crate) fn set_wrap_float_in_place(
  document: &mut Document,
  whatsit: &Whatsit,
  qname: &str,
) -> Result<()> {
  if whatsit.get_property_bool("inner") {
    document.set_in_place(qname)?;
  }
  Ok(())
}

/// The placement (argument `dir_arg`, `r` or `l`) and the wrap width (argument `width_arg`) of a wrapped float.
fn set_wrap_float(whatsit: &mut Whatsit, dir_arg: usize, width_arg: usize) {
  // (the wrap width's tokens, where kept: the float's own line, `declare_panel_width` below)
  note_panel_own_width(whatsit);
  let dir = whatsit
    .get_arg(dir_arg)
    .map(|a| a.to_string())
    .unwrap_or_default();
  // Perl wrapfig.sty.ltxml L29/L43: `eq 'r'` / `eq 'l'` — exact
  // case-sensitive match. Prior Rust also matched `R`/`L` (uppercase);
  // drop per feedback_case_folding_parity.
  let float_val = match dir.trim() {
    "r" => "right",
    "l" => "left",
    _ => "",
  };
  if !float_val.is_empty() {
    whatsit.set_property("float", Stored::String(pin(float_val)));
  }
  set_wrap_width(whatsit, width_arg);
}

// Emit the wrapfig/wraptable mandatory {Dimension} (the declared wrap
// width) as the float's `width` property so it renders as a CSS `width:`,
// capping the float (image + caption) to that width. Perl's wrapfig binding
// discards this arg; applying it is an intentional ar5iv-rendering divergence.
//
// Emit it as a PERCENTAGE of \textwidth, not the resolved absolute pt. A
// wrapfigure width is a layout reservation -- the fraction of the line the float
// occupies (authors write it proportionally, e.g. 0.48\linewidth). In print the
// column is fixed so absolute == relative; in responsive HTML the main column is
// far wider than the print \textwidth, so an absolute pt renders far narrower
// than the intended fraction (0.48\linewidth -> ~165pt -> ~26% of an 832px
// column instead of ~48%). A percentage preserves the proportion and scales.
// This also makes wrapfig consistent with the floatfig/floatflt sibling
// packages, which already emit `100 * dimen / \textwidth . '%'` (Perl toPercent).
fn set_wrap_width(whatsit: &mut Whatsit, width_arg: usize) {
  let Some(width_arg) = whatsit.get_arg(width_arg) else {
    return;
  };
  let v = width_arg.value_of();
  if v == 0 {
    return;
  }
  // Cap the float's INNER line width to the declared wrap width, so a body
  // `\includegraphics[width=\linewidth]` / `\rule{\linewidth}` / nested box is
  // sized to the float and not to the full page. Real LaTeX wrapfig does this
  // (`\hsize<width>` then `\@parboxrestore`'s `\linewidth\hsize`); Perl's
  // binding discards the width arg entirely, so its wrapfig image renders at the
  // full page width and overflows the narrow float, colliding with the wrapped
  // text (SHARED-FAILURE). Witness arXiv 2603.23669 Fig. 3: a 0.296\textwidth
  // wrapfigure whose 512px tikz image overran the 29% float. `\textwidth` is
  // left alone (the @width percentage below is relative to the OUTER textwidth,
  // and wrapfig itself never rescales \textwidth). Runs in after_digest_begin,
  // before the body digests, so the reduced \linewidth reaches the image.
  // OXIDIZED_DESIGN #29 (extends the width-emission divergence). `\columnwidth` stays the page's, as in wrapfig.
  let _ = set_float_line(Dimension::new(v));
  set_float_width_percent(whatsit, v);
}

/// A wrapped float's `width` property: `v` (sp) as a percentage of `\textwidth`, as Perl's floatflt `toPercent`.
pub(crate) fn set_float_width_percent(whatsit: &mut Whatsit, v: i64) {
  let Some(tw) = lookup_dimension("\\textwidth") else {
    return;
  };
  let tw_sp = tw.value_of();
  if tw_sp == 0 {
    return;
  }
  let pct = (100 * v) / tw_sp;
  whatsit.set_property("width", Stored::from(s!("{pct}%")));
}
