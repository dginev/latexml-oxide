//! Guards for EEPICTPIC: tpic `\special`s (`pn pa fp ip da dt sp ar ia sh wh bk`) draw picture elements where they
//! are shipped out in a picture (latexml_engine `tpic.rs`, OXIDIZED_DESIGN_DIVERGENCES #1313), so eepic's drawings —
//! its `\path`, `\arc`, `\ellipse`, `\spline`, `\dottedline`, fills and `\circle` — are no longer empty pictures; outside
//! a picture a tpic special is an Info, as before. eepic's `\@dashline` is tpic's dashed path, its `\@arc` sets no box
//! and its `\line` is the kernel's (eepic_sty.rs); and a font with no standard metric of its own has its
//! TFM's parameters, so eepic's `\thinlines` (`\fontdimen8\tenln`) is a 0.4pt pen, not 0pt. The geometry is
//! latex + dvips -R2 / dvisvgm's. Witnesses math/0606318, 1611.00763, math0104090, 0811.0075; repros in
//! `tools/perfect_kernel/repros/graphics-tpic/`.

use latexml::util::test::{
  assert_all_elements, assert_element, assert_no_element, element_count, kpse_has,
};

use super::{
  perfect_kernel_batch46::{convert, error_count, warning_count},
  svg_nested_picture::post_html,
};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/graphics-tpic/",
      $name,
      ".tex"
    ))
  };
}

/// The log's `Info:ignored:special` lines: the specials no driver interpretation took.
fn ignored_specials(log: &str) -> usize {
  log
    .lines()
    .filter(|l| l.contains("Info:ignored:special"))
    .count()
}

/// The repro converts clean, every special interpreted, and its picture `p1.pic1` is `expected`, whole.
#[track_caller]
fn assert_clean_picture(tex: &str, expected: &str) {
  let (log, xml) = convert(tex, true);
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      ignored_specials(&log)
    ),
    (0, 0, 0),
    "{log}"
  );
  assert_element(&xml, "picture", &[r#"xml:id="p1.pic1""#], expected);
}

/// e1: `\path(0,0)(100,100)(100,0)` is one polyline from the picture's origin, eepic's pen 5 milli-inches.
#[test]
fn eepic_path_is_one_polyline() {
  assert_clean_picture(
    repro!("tpic_eepic_path"),
    r##"<picture fill="none" height="100.0pt" stroke="none" unitlength="1.0pt" width="100.0pt" xml:id="p1.pic1"><line fill="none" points="0,0 138.4,138.4 138.4,0" stroke="#000000" stroke-width="0.361"/><g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="7.5pt" transform="translate(13.84,110.7)"><text>A</text></g></picture>"##,
  );
}

/// e2: `\line(1,1)` under eepic is the kernel's `ltx:line`; eepic's `\circle` and `\circle*` (eepic.sty:294, a `\copy`
/// of the `\special{bk}` box before the arc: filled and stroked, as dvips draws it) are drawn in their `\put` groups; the
/// kernel's `\oval` and `\vector` stay as they were.
#[test]
fn eepic_line_and_circles_are_drawn() {
  assert_clean_picture(
    repro!("tpic_eepic_kernel_line_circle"),
    r##"<picture fill="none" height="100.0pt" stroke="none" unitlength="1.0pt" width="100.0pt" xml:id="p1.pic1"><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,0)"><line points="0,0 69.19,69.19" stroke="#000000" stroke-width="0.4"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,69.19)"><circle fill="none" r="13.8" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,69.19)"><circle fill="#000000" r="3.5" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="20.0pt" innerwidth="30.0pt" transform="translate(27.67,27.67)"><rect fill="none" height="27.67" rx="13.84" stroke="#000000" stroke-width="0.4" width="41.51" x="-20.76" y="-13.84"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,0)"><line points="0,0 110.7,0" stroke="#000000" stroke-width="0.4" terminators="-&gt;"/></g></picture>"##,
  );
}

/// The fill a special asks for acts where it is shipped out: `\shade\path` and `\whiten\path` fill the next object
/// only, `\circle*`/`\ellipse*` copy the `\filltype` box each time, a `\filltype` set and never copied fills nothing
/// (the plain `\circle` after it), and the fill does not outlive its object (the first `\path` and the arc).
#[test]
fn eepic_fills_act_where_shipped_out() {
  assert_clean_picture(
    repro!("tpic_eepic_fills"),
    r##"<picture fill="none" height="100.0pt" stroke="none" unitlength="1.0pt" width="100.0pt" xml:id="p1.pic1"><line fill="none" points="0,0 13.8,0" stroke="#000000" stroke-width="0.361"/><line fill="#808080" points="83,83 124.5,83 124.5,124.5 83,83" stroke="#000000" stroke-width="0.361"/><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(27.67,27.67)"><circle fill="#000000" r="6.9" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,69.19)"><ellipse fill="#000000" rx="13.8" ry="6.9" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,110.7)"><line fill="none" points="20.8,0 20.54,-3.25 19.78,-6.43 18.53,-9.44 16.83,-12.23 14.71,-14.71 12.23,-16.83 9.44,-18.53 6.43,-19.78 3.25,-20.54 0,-20.8" stroke="#000000" stroke-width="0.361"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(110.7,27.67)"><ellipse fill="#808080" rx="6.9" ry="4.2" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(110.7,55.35)"><circle fill="none" r="4.2" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><line fill="#ffffff" points="0,124.5 27.7,124.5 13.8,138.4 0,124.5" stroke="#000000" stroke-width="0.361"/></picture>"##,
  );
}

/// `\allinethickness`, `\arc`, `\ellipse`, `\drawline`, `\dashline` (tpic's dashed path, its dot gap aside),
/// `\dottedline` (`dt`: pen-long dots) and `\spline` (`sp`: the quadratic B-spline, sampled).
#[test]
fn eepic_arc_ellipse_dashes_dots_spline() {
  assert_clean_picture(
    repro!("tpic_eepic_extras"),
    r##"<picture fill="none" height="100.0pt" stroke="none" unitlength="1.0pt" width="100.0pt" xml:id="p1.pic1"><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,69.19)"><line fill="none" points="20.8,0 20.52,-3.42 19.67,-6.75 18.29,-9.9 16.41,-12.78 14.09,-15.3 11.38,-17.41 8.36,-19.05 5.11,-20.16 1.72,-20.73 -1.72,-20.73 -5.11,-20.16 -8.36,-19.05 -11.38,-17.41 -14.09,-15.3 -16.41,-12.78 -18.29,-9.9 -19.67,-6.75 -20.52,-3.42 -20.8,0" stroke="#000000" stroke-width="1.951"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,69.19)"><ellipse fill="none" rx="27.7" ry="13.8" stroke="#000000" stroke-width="1.951" x="0" y="0"/></g><line fill="none" points="0,0 41.5,124.5" stroke="#000000" stroke-width="1.951"/><line fill="none" points="0,27.7 138.4,27.7" stroke="#000000" stroke-dasharray="6.9" stroke-width="1.951"/><line fill="none" points="0,69.2 138.4,69.2" stroke="#000000" stroke-dasharray="2.096 2.1" stroke-width="2.096"/><line fill="none" points="0,0 34.6,69.2 43.25,84.34 51.9,95.15 60.55,101.64 69.2,103.8 77.85,101.64 86.5,95.15 95.15,84.34 103.8,69.2 138.4,0" stroke="#000000" stroke-width="1.951"/><line fill="none" points="0,124.5 83,124.5" stroke="#000000" stroke-dasharray="11.1" stroke-width="0.361"/></picture>"##,
  );
}

/// eepic's `\thinlines`/`\thicklines` read `\fontdimen8` of line10 and linew10 (eepic.sty:66-73), which their TFMs
/// give as 0.39998pt and 0.79999pt (pdflatex's); cmr10's seven parameters gave 0pt, a pen of 0 and no line.
#[test]
fn eepic_thinlines_pen_is_line10_rule_width() {
  let (log, xml) = convert(repro!("eepic_thinlines_reads_line10_fontdimen8"), true);
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      ignored_specials(&log)
    ),
    (0, 0, 0),
    "{log}"
  );
  assert!(xml.contains("[0.39998pt] [0.79999pt]"), "{xml}");
  assert_all_elements(&xml, "line", &[], &[
    r##"<line fill="none" points="0,0 55.4,0" stroke="#000000" stroke-width="0.361"/>"##,
    r##"<line fill="none" points="0,13.8 55.4,13.8" stroke="#000000" stroke-width="0.867"/>"##,
    r##"<line fill="none" points="0,27.7 55.4,27.7" stroke="#000000" stroke-width="1.156"/>"##,
  ]);
}

/// The xfig figure of math/0606318 (fig2dev -L eepic): its arc, its blackened dot, arrow and dotted rule; no tpic
/// special is left ignored.
#[test]
fn xfig_eepic_figure_is_drawn() {
  let (log, xml) = convert(repro!("tpic_eepic_xfig_math0606318"), true);
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      ignored_specials(&log)
    ),
    (0, 0, 0),
    "{log}"
  );
  assert_all_elements(&xml, "line", &[], &[
    r##"<line fill="none" points="12.56,-9.42 10.8,-11.39 8.74,-13.04 6.42,-14.33 3.93,-15.2 1.32,-15.64 -1.32,-15.64 -3.93,-15.2 -6.42,-14.33 -8.74,-13.04 -10.8,-11.39 -12.56,-9.42" stroke="#000000" stroke-width="0.361"/>"##,
    r##"<line fill="none" points="89.1,51.4 202.4,51.4" stroke="#000000" stroke-width="0.361"/>"##,
    r##"<line fill="none" points="192.3,48.8 202.4,51.4 192.3,53.9" stroke="#000000" stroke-width="0.361"/>"##,
    r##"<line fill="none" points="1,100.7 201.4,100.7" stroke="#000000" stroke-dasharray="0.506 3.29" stroke-width="0.506"/>"##,
  ]);
  assert_all_elements(&xml, "circle", &[], &[
    r##"<circle fill="#000000" r="2.5" stroke="#000000" stroke-width="0.361" x="0" y="0"/>"##,
    r##"<circle fill="none" r="2.5" stroke="#000000" stroke-width="0.361" x="0" y="0"/>"##,
  ]);
}

/// The operations eepic never writes: `da`, `dt`, `sp` dashed and dotted, `ip` (fill only, nothing without a shade),
/// `sh` with a level, `wh`, `ia`, a partial arc filled (closed by its chord), an arc whose end is below its start, a
/// zero pen; `tx` stays an Info.
#[test]
fn raw_tpic_operations() {
  let (log, xml) = convert(repro!("tpic_raw_specials_ops"), true);
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      ignored_specials(&log)
    ),
    (0, 0, 1),
    "{log}"
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p1.pic1""#],
    r##"<picture fill="none" height="100.0pt" stroke="none" unitlength="1.0pt" width="200.0pt" xml:id="p1.pic1"><line fill="none" points="0,0 100,0" stroke="#000000" stroke-dasharray="10" stroke-width="0.723"/><line fill="none" points="0,-10 100,-10" stroke="#000000" stroke-dasharray="0.723 4.28" stroke-width="0.723"/><line fill="none" points="0,-20 25,-30 31.25,-32.19 37.5,-33.75 43.75,-34.69 50,-35 56.25,-34.69 62.5,-33.75 68.75,-32.19 75,-30 100,-20" stroke="#000000" stroke-width="0.723"/><line fill="none" points="0,-30 25,-40 31.25,-42.19 37.5,-43.75 43.75,-44.69 50,-45 56.25,-44.69 62.5,-43.75 68.75,-42.19 75,-40 100,-30" stroke="#000000" stroke-dasharray="0.723 4.28" stroke-width="0.723"/><line fill="#b3b3b3" points="30,-60 50,-60 50,-80 30,-60" stroke="none"/><line fill="#ffffff" points="60,-60 80,-60 80,-80 60,-60" stroke="#000000" stroke-width="0.723"/><line fill="#808080" points="170,-50 169.73,-51.65 168.92,-53.25 167.59,-54.76 165.78,-56.14 163.55,-57.36 160.94,-58.37 158.03,-59.16 154.91,-59.69 151.65,-59.97 148.35,-59.97 145.09,-59.69 141.97,-59.16 139.06,-58.37 136.45,-57.36 134.22,-56.14 132.41,-54.76 131.08,-53.25 130.27,-51.65 130,-50 170,-50" stroke="#000000" stroke-width="0.723"/><circle fill="#000000" r="10" stroke="none" x="200" y="-80"/><line fill="none" points="243.46,-42.43 244.86,-41.42 246.41,-40.67 248.07,-40.19 249.79,-40 251.51,-40.11 253.19,-40.52 254.77,-41.21 256.21,-42.16 257.47,-43.35 258.5,-44.73 259.28,-46.27 259.78,-47.92 259.99,-49.63 259.91,-51.36 259.53,-53.04 258.86,-54.63 257.93,-56.09 256.77,-57.36 255.4,-58.41" stroke="#000000" stroke-width="0.723"/></picture>"##,
  );
}

/// The driver state is a picture's own: a path and a shade left in one picture are not drawn in the next; a special in
/// a box never shipped out (`\setbox0\hbox{\special{bk}}`) does nothing, one in a box used twice acts twice; a special
/// outside any picture is an Info each (3), and the text after it stays in its paragraph.
#[test]
fn tpic_state_per_picture_and_per_copy() {
  let (log, xml) = convert(repro!("tpic_raw_state_per_picture_and_copies"), true);
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      ignored_specials(&log)
    ),
    (0, 0, 3),
    "{log}"
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p1.pic1""#],
    r#"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="20.0pt" xml:id="p1.pic1"/>"#,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p2.pic1""#],
    r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="20.0pt" xml:id="p2.pic1"><line fill="none" points="0,0 0,-20" stroke="#000000" stroke-width="1.004"/><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(13.84,0)"><picture height="0" width="0" xml:id="p2.pic1.pic1"><line fill="none" points="0,0 10,0 0,-10" stroke="#000000" stroke-width="1.004"/></picture></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,13.84)"><picture height="0" width="0" xml:id="p2.pic1.pic2"><line fill="none" points="0,0 10,0 0,-10" stroke="#000000" stroke-width="1.004"/></picture></g></picture>"##,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p3""#],
    r#"<para xml:id="p3"><p>Outside a picture.</p></para>"#,
  );
  // Pictures 1 and 2 and the two `\usebox\tri` copies in picture 2.
  assert_eq!(element_count(&xml, "picture", &[]), 4, "{xml}");
}

/// A tpic special outside any picture is not drawn: each logs `Info:ignored:special`, as the base and Perl do, and the
/// text stays where it was — in its paragraph, in an `\fbox`, in a footnote (not split into a new `<p>`), in a tabular
/// cell — with no element (a zero-size picture there is not painted, row ZEROPICPAINT). In a `\put` box after `AB`,
/// inside a picture, it is drawn where it stands and `CD` stays in the box. The review's out1.tex and q3.tex.
#[test]
fn tpic_outside_a_picture_is_not_drawn() {
  let (log, xml) = convert(repro!("tpic_raw_outside_picture_text_stays"), true);
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      ignored_specials(&log)
    ),
    (0, 0, 10),
    "{log}"
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r##"<para xml:id="p1"><p>Before after the drawing,
<text cssstyle="padding:3.0pt" framecolor="#000000" framed="rectangle">BC</text> framed.</p></para>"##,
  );
  assert_element(
    &xml,
    "note",
    &[r#"xml:id="footnote1""#],
    r##"<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>Note the rest of the note.</note>"##,
  );
  assert_element(
    &xml,
    "td",
    &[],
    r##"<td align="center" border="b l r t">x cell text</td>"##,
  );
  assert_element(
    &xml,
    "g",
    &[],
    r##"<g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="29.4pt" transform="translate(0,0)"><text>AB<picture height="0" width="0" xml:id="p4.pic1.pic1"><line fill="none" points="0,0 30,0" stroke="#000000" stroke-width="1.004"/></picture>CD</text></g>"##,
  );
  assert_eq!(element_count(&xml, "picture", &[]), 2, "{xml}");
}

/// A drawing on a vertical list — before the first `\item` of an itemize and a description, between paragraphs, on its
/// own line before a paragraph's text, at the start of a minipage and after its `\par` — opens nothing (no item, no
/// para, no block-level picture: an empty list row or a strut line in the HTML) and is an Info, as a vertical-list
/// whatsit takes no room; the items and paragraph ids are as without it. Outside a picture every special is an Info
/// (21); in a `\put`'s minipage, inside a picture, each drawing is (2), and no paragraph opens for it. The review's
/// it.tex and v1.tex.
#[test]
fn tpic_on_a_vertical_list_opens_nothing() {
  let (log, xml) = convert(repro!("tpic_raw_vertical_list_not_drawn"), true);
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      ignored_specials(&log)
    ),
    (0, 0, 23),
    "{log}"
  );
  let paras = [
    r#"<para xml:id="p1"><itemize xml:id="S0.I1"><item xml:id="S0.I1.i1"><tags><tag>•</tag><tag role="typerefnum">1st item</tag></tags><para xml:id="S0.I1.i1.p1"><p>one</p></para></item></itemize><description xml:id="S0.I2"><item xml:id="S0.I2.ix1"><tags><tag><text font="bold">a</text></tag><tag role="typerefnum">item a</tag></tags><para xml:id="S0.I2.ix1.p1"><p>two</p></para></item></description></para>"#,
    r#"<para xml:id="p2"><p>Between paragraphs.</p></para>"#,
    r#"<para xml:id="p3"><p>Special line, then text.</p></para>"#,
    r#"<para xml:id="p4"><p><inline-block class="ltx_minipage" vattach="middle" width="113.8pt"><p>mini text</p><p>more mini</p></inline-block></p></para>"#,
    r#"<para xml:id="p5"><p>Last paragraph ends.</p></para>"#,
  ];
  for (i, para) in paras.iter().enumerate() {
    assert_element(&xml, "para", &[&format!(r#"xml:id="p{}""#, i + 1)], para);
  }
  assert_element(
    &xml,
    "g",
    &[],
    r#"<g innerdepth="7.8pt" innerheight="12.8pt" innerwidth="85.4pt" transform="translate(0,0)"><inline-block class="ltx_minipage" vattach="middle" width="85.4pt"><p>in put</p><p>after par</p></inline-block></g>"#,
  );
  assert_eq!(element_count(&xml, "para", &[]), 8, "{xml}");
}

/// The pen a `pn` sets stays until the next, as dvips keeps its `setlinewidth` (dvisvgm resets it after each object):
/// `pn 40` then three lines, all at 40 milli-inches. A word that is no finite number (`pa nan 100`, `pa 1000 inf`) ends
/// the scan, the rest 0, as dvisvgm 3.6 reads it: the points (0,0) (0,0) (1000,0), no NaN.
#[test]
fn tpic_pen_persists_and_a_non_finite_number_is_zero() {
  let (log, xml) = convert(repro!("tpic_raw_pen_persists"), true);
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      ignored_specials(&log)
    ),
    (0, 0, 0),
    "{log}"
  );
  assert_all_elements(&xml, "line", &[], &[
    r##"<line fill="none" points="0,0 100,0" stroke="#000000" stroke-width="2.891"/>"##,
    r##"<line fill="none" points="0,-30 100,-30" stroke="#000000" stroke-width="2.891"/>"##,
    r##"<line fill="none" points="0,0 0,0 100,0" stroke="#000000" stroke-width="2.891"/>"##,
  ]);
}

/// A TFM with fewer than seven parameters has zeros up to the seventh (tex.web §575): venturisadf's t1-yv1r (none) is
/// seven zeros, not cmr10's, and dice3d (two) its slant and space, then zeros, as pdflatex prints them.
#[test]
fn a_tfm_with_fewer_than_seven_parameters_pads_zeros() {
  if !(kpse_has("t1-yv1r.tfm") && kpse_has("dice3d.tfm")) {
    eprintln!(
      "SKIP a_tfm_with_fewer_than_seven_parameters_pads_zeros: t1-yv1r.tfm (venturisadf) or dice3d.tfm is absent"
    );
    return;
  }
  let (log, xml) = convert(repro!("tfm_fewer_than_seven_parameters"), true);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_all_elements(&xml, "p", &[], &[
    "<p>Zero: [0.0pt][0.0pt][0.0pt][0.0pt][0.0pt][0.0pt][0.0pt]</p>",
    "<p>Two: [0.0pt][9.0pt][0.0pt][0.0pt][0.0pt][0.0pt][0.0pt]</p>",
  ]);
}

/// No-regression guard (the brief's e0): a picture without eepic is what it was, and a special whose first word is no
/// tpic operation (`em:`, `pattern`, `pager`, `ps:`, `color`, `tx`) is still an Info.
#[test]
fn no_tpic_picture_unchanged() {
  assert_clean_picture(
    repro!("picture_without_eepic_unchanged"),
    r##"<picture fill="none" height="100.0pt" stroke="none" unitlength="1.0pt" width="100.0pt" xml:id="p1.pic1"><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,0)"><line points="0,0 69.19,69.19" stroke="#000000" stroke-width="0.4"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,69.19)"><circle fill="none" r="13.84" stroke="#000000" stroke-width="0.4" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="7.5pt" innerwidth="5.0pt" transform="translate(69.19,69.19)"><circle fill="#000000" r="3.46" stroke="none" stroke-width="0.4" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="20.0pt" innerwidth="30.0pt" transform="translate(27.67,27.67)"><rect fill="none" height="27.67" rx="13.84" stroke="#000000" stroke-width="0.4" width="41.51" x="-20.76" y="-13.84"/></g></picture>"##,
  );
  let (log, xml) = convert(repro!("tpic_non_tpic_specials_untouched"), true);
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      ignored_specials(&log)
    ),
    (0, 0, 7),
    "{log}"
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p1.pic1""#],
    r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="20.0pt" xml:id="p1.pic1"><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,0)"><line points="0,0 13.84,13.84" stroke="#000000" stroke-width="0.4"/></g></picture>"##,
  );
}

/// The drawing reaches the HTML: each polyline an SVG path, each circle and ellipse an SVG circle and ellipse in its
/// `\put`'s group, and no zero-size `foreignObject`.
#[test]
fn tpic_drawing_reaches_the_svg() {
  let (log, xml) = convert(repro!("tpic_eepic_fills"), true);
  assert_eq!(error_count(&log), 0, "{log}");
  let html = post_html(&xml);
  assert_eq!(element_count(&html, "foreignObject", &[]), 0, "{html}");
  assert_all_elements(&html, "circle", &[], &[
    r##"<circle cx="0" cy="0" fill="#000000" r="6.9" stroke="#000000" stroke-width="0.361" style="--ltx-stroke-color:#000000;--ltx-fill-color:#000000;" x="0" y="0"></circle>"##,
    r##"<circle cx="0" cy="0" fill="none" r="4.2" stroke="#000000" stroke-width="0.361" style="--ltx-stroke-color:#000000;" x="0" y="0"></circle>"##,
  ]);
  assert_all_elements(&html, "ellipse", &[], &[
    r##"<ellipse cx="0" cy="0" fill="#000000" rx="13.8" ry="6.9" stroke="#000000" stroke-width="0.361" style="--ltx-stroke-color:#000000;--ltx-fill-color:#000000;" x="0" y="0"></ellipse>"##,
    r##"<ellipse cx="0" cy="0" fill="#808080" rx="6.9" ry="4.2" stroke="#000000" stroke-width="0.361" style="--ltx-stroke-color:#000000;--ltx-fill-color:#808080;" x="0" y="0"></ellipse>"##,
  ]);
  assert_all_elements(&html, "path", &[], &[
    r##"<path d="M 0,0 13.8,0" fill="none" stroke="#000000" stroke-width="0.361" style="--ltx-stroke-color:#000000;"></path>"##,
    r##"<path d="M 83,83 124.5,83 124.5,124.5 83,83" fill="#808080" stroke="#000000" stroke-width="0.361" style="--ltx-stroke-color:#000000;--ltx-fill-color:#808080;"></path>"##,
    r##"<path d="M 20.8,0 20.54,-3.25 19.78,-6.43 18.53,-9.44 16.83,-12.23 14.71,-14.71 12.23,-16.83 9.44,-18.53 6.43,-19.78 3.25,-20.54 0,-20.8" fill="none" stroke="#000000" stroke-width="0.361" style="--ltx-stroke-color:#000000;"></path>"##,
    r##"<path d="M 0,124.5 27.7,124.5 13.8,138.4 0,124.5" fill="#ffffff" stroke="#000000" stroke-width="0.361" style="--ltx-stroke-color:#000000;--ltx-fill-color:#ffffff;"></path>"##,
  ]);
}

/// The kernel's sibling: `\put(50,50){\hbox{\circle{20}}}`, a `\savebox` used in a `\put`, and an `\hbox` set to zero
/// width around a `\line` draw in place, as groups (no `foreignObject`).
#[test]
fn boxed_kernel_pictures_reach_the_svg() {
  let (log, xml) = convert(repro!("picture_hbox_of_kernel_drawing_in_put"), true);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let html = post_html(&xml);
  assert_eq!(element_count(&html, "foreignObject", &[]), 0, "{html}");
  assert_all_elements(&html, "circle", &[], &[
    r##"<circle cx="0" cy="0" fill="none" r="13.84" stroke="#000000" stroke-width="0.4" style="--ltx-stroke-color:#000000;" x="0" y="0"></circle>"##,
    r##"<circle cx="0" cy="0" fill="none" r="6.92" stroke="#000000" stroke-width="0.4" style="--ltx-stroke-color:#000000;" x="0" y="0"></circle>"##,
  ]);
  assert_all_elements(&html, "path", &[], &[
    r##"<path d="M 0,0 27.67,27.67" stroke="#000000" stroke-width="0.4" style="--ltx-stroke-color:#000000;"></path>"##,
  ]);
}

/// eepic's `\arc`, `\circle` and `\ellipse` without eepic.sty:288's zero-width `\hbox` (eepic_sty.rs): in a display
/// picture of a `\newtheorem` body (`font="italic"`, no `ltx:p` to carry it), each is drawn directly in its `\put`'s
/// group, where the box made a zero-size picture the HTML does not paint (0811.0075's Diagram Dov-Is-1).
#[test]
fn eepic_arcs_in_a_theorem_draw_in_their_put() {
  let (log, xml) = convert(repro!("tpic_eepic_arcs_in_theorem_put"), true);
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      ignored_specials(&log)
    ),
    (0, 0, 0),
    "{log}"
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="Thmtheorem1.p2.pic1""#],
    r##"<picture fill="none" height="60.0pt" stroke="none" unitlength="1.0pt" width="100.0pt" xml:id="Thmtheorem1.p2.pic1"><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(27.67,13.84)"><line fill="none" points="-11.1,0 -10.95,1.83 -10.5,3.6 -9.76,5.28 -8.76,6.82 -7.52,8.17 -6.07,9.29 -4.46,10.17 -2.72,10.76 -0.92,11.06 0.92,11.06 2.73,10.76 4.46,10.17 6.07,9.29 7.52,8.17 8.76,6.82 9.76,5.28 10.5,3.6 10.95,1.83 11.1,0" stroke="#000000" stroke-width="0.361"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,41.51)"><circle fill="none" r="6.9" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(96.86,41.51)"><circle fill="#000000" r="4.2" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,69.19)"><ellipse fill="none" rx="20.8" ry="6.9" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,0)"><line points="0,0 55.35,27.67" stroke="#000000" stroke-width="0.4"/></g></picture>"##,
  );
  let html = post_html(&xml);
  assert_no_element(&html, "svg", &[r#"width="0.00""#]);
  assert_no_element(&html, "svg", &[r#"height="0.00""#]);
  assert_eq!(element_count(&html, "foreignObject", &[]), 0, "{html}");
}

/// Under eepic, `\line` is the kernel's constructor (eepic_sty.rs restores it around the raw load): a square's sides,
/// its diagonals and a circle are six `ltx:line`s and one `ltx:circle` that meet where dvips draws them, where
/// eepic.sty:311 made the sides rules (`\@hline`/`\@vline`, about 7 px high and 3.7 % short in the HTML) and the
/// diagonals boxed tpic lines.
#[test]
fn eepic_line_is_the_kernel_line() {
  assert_clean_picture(
    repro!("tpic_eepic_box_of_lines"),
    r##"<picture fill="none" height="100.0pt" stroke="none" unitlength="1.0pt" width="100.0pt" xml:id="p1.pic1"><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,0)"><line points="0,0 138.37,0" stroke="#000000" stroke-width="0.4"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,138.37)"><line points="0,0 138.37,0" stroke="#000000" stroke-width="0.4"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,0)"><line points="0,0 0,138.37" stroke="#000000" stroke-width="0.4"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(138.37,0)"><line points="0,0 0,138.37" stroke="#000000" stroke-width="0.4"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,0)"><line points="0,0 138.37,138.37" stroke="#000000" stroke-width="0.4"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(0,138.37)"><line points="0,0 138.37,-138.37" stroke="#000000" stroke-width="0.4"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,69.19)"><circle fill="none" r="27.7" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g></picture>"##,
  );
}

/// `\circle*` copies eepic's `\@filltype` box before its now unboxed arc: after `\filltype{white}`, `{shade}` and
/// `{black}` the circles are filled #ffffff, #808080 and #000000 and stroked, as dvips draws them.
#[test]
fn eepic_filltype_fills_the_unboxed_circle() {
  assert_clean_picture(
    repro!("tpic_eepic_filltype_white"),
    r##"<picture fill="none" height="40.0pt" stroke="none" unitlength="1.0pt" width="100.0pt" xml:id="p1.pic1"><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(27.67,27.67)"><circle fill="#ffffff" r="6.9" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(69.19,27.67)"><circle fill="#808080" r="6.9" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g><g innerdepth="0.0pt" innerheight="0.0pt" transform="translate(110.7,27.67)"><circle fill="#000000" r="6.9" stroke="#000000" stroke-width="0.361" x="0" y="0"/></g></picture>"##,
  );
}
