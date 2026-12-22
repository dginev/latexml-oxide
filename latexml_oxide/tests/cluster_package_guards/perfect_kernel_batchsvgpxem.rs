//! Red/green guards for batch SVGPXEM: a top-level pgf or xy-pic `svg:svg` carries its width, height and baseline shift
//! in root em, TeX's size over the points the root font stands for (the class's real `\normalsize`), pinned by
//! `style="font-size:1rem"`; its viewBox stays px (OXIDIZED_DESIGN_DIVERGENCES #1300). In px it drew at 100/72.27 px
//! per pt, 0.865 of its size against ar5iv's 1.6 px per pt of text (ar5iv issues 369-373: 2210.05420, 2202.07329,
//! 2210.04202). Each guard converts its repro under `tools/perfect_kernel/repros/graphics-tikz/` (pdflatex: 0
//! errors) in-process.
use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/",
      $path
    ))
  };
}

/// Each `svg:svg` of the converted `tex` (`warnings` Warnings, 0 Errors) as `width height viewBox style`.
fn svgs_warned(tex: &str, warnings: usize) -> Vec<String> {
  let (log, xml) = convert_with(tex, None);
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), warnings, "{log}");
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.tag_name().name() == "svg")
    .map(|svg| {
      let attr = |k: &str| svg.attribute(k).unwrap_or("-").to_string();
      [
        attr("width"),
        attr("height"),
        attr("viewBox"),
        attr("style"),
      ]
      .join(" ")
    })
    .collect()
}

/// Each `svg:svg` of the converted `tex` (0 Error, 0 Warning).
fn svgs(tex: &str) -> Vec<String> { svgs_warned(tex, 0) }

/// The same 28.85pt x 8.94pt picture (it draws no text, so TeX gives it one size everywhere) in every context whose
/// size the HTML marks or does not: a section title, `{\footnotesize $x\tikz$}`, `{\Large …}`, `\resizebox`, bold,
/// typewriter, `\textsuperscript`, `$\scriptstyle\tikz$`, sub- and superscripts, `\frac`, a footnote, a description
/// label, a `\small` list and quote, a subfigure, minipage and `\fbox` in a `\footnotesize` figure (2605.24139
/// `S4.F3.sf1`), its caption, `center` in a `\small` figure, a `\footnotesize` table's cells (2502.16249 `A2.T4.m16`):
/// 2.885em x 0.893em (its 39.92 x 12.36 viewBox over the root em's px) pinned to the root font, and no `ltx:text` size
/// wrapper around a lone picture. SVGPXEM r3: 2.89em x 0.89em (TeX's size, two decimals). SVGPXEM r2 (em of the
/// font it guessed the HTML applies): 3.61em in the title and the subfigure (drawn 1.40x, 1.25x), 2.02em for
/// `$\scriptstyle\tikz$` (0.70x), 4.12em, 3.21em, 2em, 2.88em elsewhere, and `<text fontsize>` wrappers.
#[test]
fn pgf_svg_is_sized_in_root_em() {
  let tex = repro!("pgf_svg_is_sized_in_root_em.tex");
  assert_eq!(svgs(tex), vec![
    "2.885em 0.893em 0 0 39.92 12.36 font-size:1rem";
    34
  ]);
  let (_, xml) = convert_with(tex, None);
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  let wrappers: Vec<String> = doc
    .descendants()
    .filter(|n| {
      let mut elements = n.children().filter(roxmltree::Node::is_element);
      n.tag_name().name() == "text"
        && n
          .attributes()
          .all(|a| a.name() == "fontsize" || a.name() == "id")
        && n
          .children()
          .all(|c| !c.is_text() || c.text().unwrap_or_default().trim().is_empty())
        && elements
          .next()
          .is_some_and(|c| c.tag_name().name() == "picture")
        && elements.next().is_none()
    })
    .map(|n| n.attribute("fontsize").unwrap_or_default().to_string())
    .collect();
  assert_eq!(wrappers, Vec::<String>::new());
}

/// A `\tikz[baseline=(Y.base)]` with depth: the shift is TeX's depth in the same root em (pdflatex dp 20.40479pt =
/// -28.23px = 2.04em), the unit of the svg's height (4.367em x 3.057em; SVGPXEM r3 4.37em x 3.06em). MAIN1325: `vertical-align:-28.23px` in a px svg; Perl the same px in an em
/// svg (1.76em). SVGPXEM r2: `vertical-align:-2.04em`, no root pin.
#[test]
fn pgf_baseline_shift_is_in_em() {
  assert_eq!(svgs(repro!("pgf_baseline_shift_is_in_em.tex")), [
    "4.367em 3.057em 0 0 60.42 42.3 font-size:1rem;vertical-align:-2.04em"
  ]);
}

/// The xy-pic twin: `\xymatrix` in a formula (Perl 0.8.8 5.16em x 1.28em), the shift in root em; in `{\Large $…$}`
/// its labels make it 58.4pt, 80.87px, 5.845em (SVGPXEM r3: 5.16em, 5.84em). MAIN1325: `71.38 17.76 … vertical-align:-7.610350076103501px`. SVGPXEM r2: no
/// root pin, the `\Large` one 5.85em.
#[test]
fn xy_svg_is_sized_in_root_em() {
  assert_eq!(svgs(repro!("xy_svg_is_sized_in_root_em.tex")), [
    "5.159em 1.284em 9.34 7.61 71.38 17.76 font-size:1rem;vertical-align:-0.55em",
    "5.845em 1.584em 11.62 7.61 80.87 21.92 font-size:1rem;vertical-align:-0.55em",
  ]);
}

/// A `\normalsize` the preamble amends (`\g@addto@macro`, which keeps the binding's size switch in front): the
/// binding's 10pt stands for the class's declared size, with its range check (SVGPXEM r3: 2.89em at 12pt).
const AMENDED: &str = r"[12pt]{article}\makeatletter\g@addto@macro\normalsize{\setlength\abovedisplayskip{4pt}}\makeatother";

/// A `\@setfontsize\normalsize` in the preamble sets the real size, 10pt over a `[12pt]` binding class.
const SET_AT_10PT: &str = r"[12pt]{article}\makeatletter\renewcommand\normalsize{\@setfontsize\normalsize\@xpt\@xiipt}\makeatother";

/// The points a root em stands for are the class's real `\normalsize` (the binding's is 10pt, Perl
/// article.cls.ltxml:21-28): the 28.85274pt picture (pdflatex `\wd`, 39.92px) is 2.885em in `{article}`, 2.635em at 11pt
/// (10.95pt), 3.206em in a 9pt amsart; a raw class's own `\normalsize` is the real size (scrartcl 12pt: 2.404em; memoir
/// 11pt, whose load warns once, as on main). Main's px where the binding's size is unknown or outside 8.65-11.56pt
/// (KNOWN_PERL_ERRORS #1454): a 12pt binding class, mnras `[12pt]` (real 9pt, mnras.cls:146-161), REVTeX, acmart's
/// formats, a missing class (OmniBus, one Warning). SVGPXEM r2: 2.4em for `[12pt]{article}`, `[12pt]{amsart}`,
/// `[12pt]{mnras}`. An amended `\normalsize` (SVGPXEM r3: 2.89em for every row): px at 12pt, 2.635em at 11pt, and
/// a preamble `\@setfontsize\normalsize` at 10pt over `[12pt]` 2.885em.
#[test]
fn pgf_svg_root_em_is_the_class_normal_size() {
  let tex = repro!("pgf_svg_root_em_is_the_class_normal_size.tex");
  let width = |(class, warnings): (&str, usize)| {
    let svg = svgs_warned(&tex.replace("[12pt]{amsart}", class), warnings).join(";");
    let mut fields = svg.split(' ');
    let width = fields.next().unwrap_or_default().to_string();
    format!("{width} {}", fields.nth(5).unwrap_or_default())
  };
  let classes: [(&str, usize); 14] = [
    ("{article}", 0),
    ("[11pt]{article}", 0),
    ("[9pt]{amsart}", 0),
    ("[12pt]{article}", 0),
    ("[12pt]{amsart}", 0),
    ("[12pt]{scrartcl}", 0),
    ("[11pt]{memoir}", 1),
    ("[12pt]{mnras}", 0),
    ("{revtex4-2}", 0),
    ("[sigconf]{acmart}", 0),
    ("[11pt]{nosuchclass}", 1),
    (AMENDED, 0),
    (&AMENDED.replace("[12pt]", "[11pt]"), 0),
    (SET_AT_10PT, 0),
  ];
  assert_eq!(classes.map(width), [
    "2.885em font-size:1rem",
    "2.635em font-size:1rem",
    "3.206em font-size:1rem",
    "39.92 -",
    "39.92 -",
    "2.404em font-size:1rem",
    "2.635em font-size:1rem",
    "39.92 -",
    "39.92 -",
    "39.92 -",
    "39.92 -",
    "39.92 -",
    "2.635em font-size:1rem",
    "2.885em font-size:1rem",
  ]);
}

/// A picture in another picture's foreignObject (a tikz node's label, a tikz-cd arrow label) is drawn in the outer
/// picture's user space, which the outer svg scales: it keeps main's px bytes, size and shift (2609.10941 `S4.Ex86`:
/// in em it drew 1.38x its slot). The outer ones in root em. MAIN1325: the outer svgs `49.15 21.59` and `80.7 29.46 …
/// vertical-align:-5.06px`, the inner as here. PICDEPTH: 33.91px is TeX's 24.51pt, the inner picture raised by 3.22pt.
#[test]
fn pgf_picture_in_a_picture_keeps_its_px() {
  assert_eq!(svgs(repro!("pgf_picture_in_a_picture_keeps_its_px.tex")), [
    "3.552em 1.56em 0 0 49.15 21.59 font-size:1rem",
    "39.92 12.36 0 0 39.92 12.36 -",
    "5.832em 2.451em 0 0 80.7 33.91 font-size:1rem;vertical-align:-0.366em",
    "39.92 14.71 0 0 39.92 14.71 vertical-align:4.45px",
  ]);
}

/// A picture TeX sizes below a px (a line: the path's box has no height; an overlay: none at all) gets main's px
/// viewBox of at least 1, and the em of THAT px, so the browser draws it as main does at the root em's scale: a thin
/// line keeps its length (2401.16970's dashes), an overlay its ink (2102.08207's QED marks). SVGPXEM r3: em of TeX's
/// size, 2.89em x 0.04em over a 39.92 x 1 viewBox (the line drawn at 0.55 of its length), 0em x 0em (not drawn).
#[test]
fn pgf_thin_or_flat_svg_em_is_its_viewbox() {
  assert_eq!(
    svgs(repro!("pgf_thin_or_flat_svg_em_is_its_viewbox.tex")),
    [
      "2.885em 0.072em 0 0 39.92 1 font-size:1rem",
      "2.885em 0.072em 0 0 39.92 1 font-size:1rem",
      "1.473em 0.072em 0 0 20.38 1 font-size:1rem",
      "0.072em 0.072em 0 0 1 1 font-size:1rem",
      "5.691em 0.072em 0 0 78.74 1 font-size:1rem",
    ]
  );
}

/// The xy-pic twin: an empty range keeps main's 1.00 x 1.00 viewBox and its em. SVGPXEM r3: 0em x 0em.
#[test]
fn xy_empty_range_svg_em_is_its_viewbox() {
  assert_eq!(svgs(repro!("xy_empty_range_svg_em_is_its_viewbox.tex")), [
    "0.6em 0.6em 4.15 5.88 8.30 8.30 font-size:1rem;vertical-align:-0.425em",
    "5.159em 1.284em 9.34 7.61 71.38 17.76 font-size:1rem;vertical-align:-0.55em",
    "0.072em 0.072em -0.00 -0.00 1.00 1.00 font-size:1rem",
  ]);
}
