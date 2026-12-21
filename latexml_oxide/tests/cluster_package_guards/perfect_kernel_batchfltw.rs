//! Guards for FLTW: a float's width registers as its package sets them. latex.ltx's `\@xfloat` sets `\hsize` and
//! `\@parboxrestore`'s `\linewidth\hsize` (:17482-17483; float.sty:85 for `[H]`); wrapfig sets `\hsize` to the wrap
//! width and runs `\@parboxrestore` (wrapfig.sty:58-59), `\columnwidth` staying the page's; rotating sets a sideways
//! float's body in `\begin{minipage}\textheight` (rotating.sty:114-118); floatflt sets `\hsize` alone
//! (floatflt.sty:88-90). Perl's beforeFloat sets `\hsize` to `\columnwidth` for all of them (KNOWN_PERL_ERRORS #1399).
//! Each repro prints `\textwidth \columnwidth \linewidth \hsize` as pdflatex does.
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/captions-floats/",
      $path
    ))
  };
}

/// Converts `tex` (0 errors, 0 warnings) and checks each `(tag, xml:id, element)` whole.
fn check(tex: &str, expected: &[(&str, &str, &str)]) {
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for (tag, id, element) in expected {
    assert_element(&xml, tag, &[&format!("xml:id=\"{id}\"")], element);
  }
}

/// No-regression guard the FLTW brief asks for (green on the base): an `\@xfloat` float's line is the column — at top
/// level, in a list (not the item's line), and a `[H]` figure in a `\parbox{0.5\textwidth}` (review revQA14A row T, its
/// `width=\linewidth` graphic 345pt as pdflatex, not the box's 172.5pt).
#[test]
fn an_xfloat_line_is_the_column() {
  check(repro!("a_top_level_float_line_is_the_column.tex"), &[
    (
      "p",
      "fig1.1",
      "<p xml:id=\"fig1.1\">P 345.0pt 345.0pt 345.0pt 345.0pt</p>",
    ),
    (
      "p",
      "tab1.1",
      "<p xml:id=\"tab1.1\">PT 345.0pt 345.0pt 345.0pt 345.0pt</p>",
    ),
    (
      "p",
      "S0.I1.i1.fig1.1",
      "<p xml:id=\"S0.I1.i1.fig1.1\">PI 345.0pt 345.0pt 345.0pt 345.0pt</p>",
    ),
  ]);
  check(
    repro!("an_h_figure_in_a_parbox_sets_the_column_line.tex"),
    &[(
      "graphics",
      "g1",
      "<graphics class=\"ltx_figure_panel\" graphic=\"a.png\" \
       options=\"width=345.0pt,keepaspectratio=true\" panelwidth=\"1\" xml:id=\"g1\"/>",
    )],
  );
}

/// A wrapfigure's and a wraptable's `\columnwidth` stays the page's (review revQA14A row K). Red (MAINDEC07):
/// "K 345.0pt 137.9979pt 137.9979pt 137.9979pt".
#[test]
fn a_wrap_float_keeps_the_page_column_width() {
  check(repro!("a_wrapfigure_keeps_the_page_column_width.tex"), &[
    (
      "p",
      "fig1.1",
      "<p xml:id=\"fig1.1\">K 345.0pt 345.0pt 137.9979pt 137.9979pt</p>",
    ),
    (
      "p",
      "tab1.1",
      "<p xml:id=\"tab1.1\">KT 345.0pt 345.0pt 103.50105pt 103.50105pt</p>",
    ),
  ]);
}

/// A wrap float's panels are its share of its own line, its body read at the registers wrapfig sets (review revFLTW
/// finding 1; 2301.00950 S1.F1): `width=0.5\columnwidth` in a `0.5\textwidth` wrapfigure is the whole line, and a
/// `width=\columnwidth` (overfull in pdflatex) 2.5 lines. Red (FLTW r0): `<figure float="right" inlist="lof"
/// width="50%" …>` with no `panelline`, its graphic no `panelwidth`.
#[test]
fn a_wrap_float_panel_is_set_at_its_own_registers() {
  let figure = |id: &str,
                float: &str,
                line: &str,
                width: &str,
                n: &str,
                graphic: &str,
                share: &str| {
    format!(
      "<figure float=\"{float}\" inlist=\"lof\" panelcolumn=\"34.5\" panelline=\"{line}\" width=\"{width}\" xml:id=\"{id}\">\
       <tags><tag>Figure {n}</tag><tag role=\"refnum\">{n}</tag><tag role=\"typerefnum\">Figure {n}</tag></tags>\
       <graphics graphic=\"a.png\" options=\"width={graphic},keepaspectratio=true\" panelwidth=\"{share}\" \
       xml:id=\"{id}.g1\"/>\
       <toccaption><tag close=\" \">{n}</tag>W{n}</toccaption>\
       <caption><tag close=\": \">Figure {n}</tag>W{n}</caption></figure>"
    )
  };
  check(
    repro!("a_wrapfigure_panel_is_set_at_its_own_registers.tex"),
    &[
      (
        "figure",
        "S0.F1",
        &figure("S0.F1", "right", "0.5", "50%", "1", "172.5pt", "1"),
      ),
      (
        "figure",
        "S0.F2",
        &figure("S0.F2", "left", "0.4", "39%", "2", "345.0pt", "2.5"),
      ),
    ],
  );
}

/// A sideways float is a `\textheight` minipage: all four registers 550pt (review revQA14A row L), in a
/// `sidewaystable*` too, and a `width=0.45\textwidth` graphic is pdflatex's 247.49832pt (review revFLTW finding 7).
/// Red (MAINDEC07): "L 345.0pt 345.0pt 345.0pt 550.0pt", the graphic 155.24895pt.
#[test]
fn a_sideways_float_is_a_textheight_minipage() {
  check(repro!("a_sideways_float_is_a_textheight_minipage.tex"), &[
    (
      "p",
      "fig1.1",
      "<p xml:id=\"fig1.1\">L 550.0pt 550.0pt 550.0pt 550.0pt</p>",
    ),
    (
      "p",
      "tab1.1",
      "<p xml:id=\"tab1.1\">LT 550.0pt 550.0pt 550.0pt 550.0pt</p>",
    ),
    (
      "p",
      "fig2.1",
      "<p xml:id=\"fig2.1\">LS 550.0pt 550.0pt 550.0pt 550.0pt</p>",
    ),
    (
      "p",
      "tab2.1",
      "<p xml:id=\"tab2.1\">LST 550.0pt 550.0pt 550.0pt 550.0pt</p>",
    ),
    (
      "graphics",
      "g1",
      "<graphics graphic=\"a.png\" options=\"width=247.49832pt,keepaspectratio=true\" xml:id=\"g1\"/>",
    ),
  ]);
}

/// A floatingfigure's `\hsize` is its width, its `\linewidth` the page's (review revQA14Ab). Red (MAINDEC07):
/// "F 345.0pt 345.0pt 345.0pt 345.0pt".
#[test]
fn a_floatingfigure_sets_its_hsize_not_its_line() {
  check(
    repro!("a_floatingfigure_sets_its_hsize_not_its_line.tex"),
    &[(
      "p",
      "fig1.1",
      "<p xml:id=\"fig1.1\">F 345.0pt 345.0pt 345.0pt 113.81102pt</p>",
    )],
  );
}
