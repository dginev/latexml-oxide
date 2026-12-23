//! EPSFSIZEHOOK: `\epsfbox` calls the document's `\epsfsize` hook with the natural size, as epsf.tex `\epsfsetsize`
//! (:512-522) and epsfig.sty `\epsf@box` (:69-98) do (KNOWN_PERL_ERRORS #1117). The repros
//! (`tools/perfect_kernel/repros/package-bindings/epsf*.tex` the guards name) read `epsfsize_hook.eps`
//! (`%%BoundingBox: 0 0 100 50`) or `epsfsize_hook_hires.eps` beside them, so the guards are tests rather than rows.

use latexml::util::test::convert_bytes_files_then;

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchfix995::png,
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $path
    ))
  };
}

/// `tex` converted with the figures of the repros and a 144 x 72 px `r.png` beside it: (log, XML).
fn convert_beside_figures(tex: &str) -> (String, String) {
  let raster = png(144, 72);
  let (log, xml, ()) = convert_bytes_files_then(
    tex.as_bytes(),
    &[
      ("epsfsize_hook.eps", repro!("epsfsize_hook.eps").as_bytes()),
      (
        "epsfsize_hook_hires.eps",
        repro!("epsfsize_hook_hires.eps").as_bytes(),
      ),
      ("r.png", &raster),
    ],
    Some("ar5iv.sty"),
    |_, _| (),
  );
  (log, xml)
}

/// Every match of `pattern` in `xml`, its trailing blanks trimmed.
fn all(pattern: &str, xml: &str) -> Vec<String> {
  let re = regex::Regex::new(pattern).unwrap();
  re.find_iter(xml)
    .map(|m| m.as_str().trim_end().to_string())
    .collect()
}

/// The repro converted: (log, every `<graphics>` element, every `<p>` element).
fn convert(tex: &str) -> (String, Vec<String>, Vec<String>) {
  let (log, xml) = convert_beside_figures(tex);
  let graphics = all(r"<graphics [^>]*/>", &xml);
  (log, graphics, all(r"<p [^>]*>[^<]*</p>", &xml))
}

/// `tex` converted: (log, the start tag of every element of `names` and the text up to the next tag, in order).
fn convert_elements(tex: &str, names: &str) -> (String, Vec<String>) {
  let (log, xml) = convert_beside_figures(tex);
  (log, all(&format!(r"<(?:{names})(?: [^>]*)?>[^<]*"), &xml))
}

/// epsf.tex: the hook runs at the current level on the file's `%%BoundingBox` (`#1` = 100bp, 6578100sp) and on a
/// `[bb]` (0.5 of 200bp), so a global count it sets and a local `\def` both stay (pdftex the same, 100.37pt). Red
/// (MAIN1425): 1 Error, "OLDMAG=0 X=1000", "FLAG=before", no second width. Witness math-ph0303049 (101 Errors, Fatal).
#[test]
fn epsfbox_calls_the_epsfsize_hook() {
  let (log, graphics, paragraphs) = convert(repro!("epsfbox_calls_the_epsfsize_hook.tex"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(graphics, [
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=42.7pt" xml:id="g1"/>"#,
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=100.4pt" xml:id="g2"/>"#,
  ]);
  assert_eq!(paragraphs, [
    r#"<p xml:id="id1.1">OLDMAG=1587 X=0</p>"#,
    r#"<p xml:id="id2.1">FLAG=inside</p>"#
  ]);
}

/// epsfig.sty: the hook runs in `\epsf@box`'s group on `\Gin@nat@width`, so its global count stays and its local
/// `\def` ends with the graphic (latex: "FLAG=before OLDMAG=1587", the graphic 50.19pt). Red (MAIN1425): "FLAG=before
/// OLDMAG=0", no width. Witness physics0209046 (`\def\epsfsize#1#2{0.5#1}\epsffile{…}` at full width).
#[test]
fn epsfig_epsfbox_calls_the_epsfsize_hook_in_its_group() {
  let (log, graphics, paragraphs) = convert(repro!(
    "epsfig_epsfbox_calls_the_epsfsize_hook_in_its_group.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(graphics, [
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=50.2pt" xml:id="p1.g1"/>"#
  ]);
  assert_eq!(paragraphs, [
    r#"<p xml:id="p1.1">FLAG=before OLDMAG=1587</p>"#
  ]);
}

/// A graphic the hook sized states the share of its measured box, under epsfig and epsf alike (latex over 345pt: 0.145,
/// 0.291, 0.436, 0.330; red, round 0: 0.226, the file name's; then none until GFXSIZER); `0pt\epsfysize=2cm` leaves the natural size (red, round 1: 56.9pt high), `…2cm ` does not
/// (latex: 100.375 x 50.1875pt, 113.8102 x 56.9055pt). Witness physics0209046.
#[test]
fn epsfbox_sized_by_the_hook_states_its_measured_share() {
  let tex = repro!("epsfbox_sized_by_the_hook_states_its_measured_share.tex");
  let epsf = tex.replace(r"\usepackage{epsfig}", r"\usepackage{epsf}");
  assert_ne!(tex, epsf);
  for tex in [tex, &epsf] {
    let (log, elements) = convert_elements(tex, "figure|graphics");
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_eq!(elements, [
      r#"<figure inlist="lof" panelcolumn="34.5" panelline="1" xml:id="S0.F1">"#,
      r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=50.2pt" panelwidth="0.146" xml:id="S0.F1.g1"/>"#,
      r#"<figure inlist="lof" panelcolumn="34.5" panelline="1" xml:id="S0.F2">"#,
      r#"<graphics candidates="epsfsize_hook.eps" class="ltx_centering" graphic="epsfsize_hook.eps" panelwidth="0.291" xml:id="S0.F2.g1"/>"#,
      r#"<figure class="ltx_panels_gallery" inlist="lof" panelcols="2" panelcolumn="34.5" panelfill="0.874" panelline="1" xml:id="S0.F3">"#,
      r#"<figure align="center" class="ltx_figure_panel" panelwidth="0.437" xml:id="S0.F3.sf1">"#,
      r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=150.6pt" panelwidth="0.437" xml:id="S0.F3.sf1.g1"/>"#,
      r#"<figure align="center" class="ltx_figure_panel" panelwidth="0.437" xml:id="S0.F3.sf2">"#,
      r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=150.6pt" panelwidth="0.437" xml:id="S0.F3.sf2.g1"/>"#,
      r#"<figure inlist="lof" panelcolumn="34.5" panelline="1" xml:id="S0.F4">"#,
      r#"<graphics candidates="epsfsize_hook.eps" class="ltx_centering" graphic="epsfsize_hook.eps" options="height=56.9pt" panelwidth="0.33" xml:id="S0.F4.g1"/>"#,
    ]);
  }
}

/// `\input epsfig.sty` in plain TeX, which has no `\leftmarginv` (tex itself cannot load the file): 0 Errors, and the
/// hook gets the natural size, the file's and the `[bb]`'s. Red (round 0): 12 Errors, widths 0.5pt, "0/0".
#[test]
fn epsfig_in_plain_tex_calls_the_epsfsize_hook() {
  let (log, elements) = convert_elements(
    repro!("epsfig_in_plain_tex_calls_the_epsfsize_hook.tex"),
    "p|graphics",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(elements, [
    r#"<p xml:id="id1.1">A"#,
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=50.2pt" xml:id="g1"/> 100.375pt/50.1875pt"#,
    r#"<p xml:id="id2.1">B"#,
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=100.4pt" xml:id="g2"/> 200.75pt/100.375pt"#,
    r#"<p xml:id="id3.1">C"#,
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" xml:id="g3"/>"#,
  ]);
}

/// The hook's text stands before the graphic; a file with a `%%HiResBoundingBox` alone has epsf.tex's default box, 468bp
/// wide; `{10cm}` leaves the natural size, `{10cm }` does not (tex: 100.37384pt, 284.52756pt), `{0.3#1\epsfysize=2cm}` is
/// 30.11246 x 15.05623pt. Red (round 0): "A B", "100.8757pt", 284.5pt twice; (round 1) F `height=56.9pt`.
#[test]
fn epsfbox_hook_text_and_default_box() {
  let (log, elements) = convert_elements(
    repro!("epsfbox_hook_text_and_default_box.tex"),
    "p|graphics",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(elements, [
    r#"<p xml:id="id1.1">A  Residue"#,
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=50.2pt" xml:id="g1"/> B"#,
    r#"<p xml:id="id2.1">C"#,
    r#"<graphics candidates="epsfsize_hook_hires.eps" graphic="epsfsize_hook_hires.eps" options="width=234.9pt" xml:id="g2"/> 469.74957pt"#,
    r#"<p xml:id="id3.1">D"#,
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" xml:id="g3"/>"#,
    r#"<p xml:id="id4.1">E"#,
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=284.5pt" xml:id="g4"/>"#,
    r#"<p xml:id="id5.1">F"#,
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=30.1pt" xml:id="g5"/>"#,
  ]);
}

/// epsfig's hook runs on a raster too, on its box at its density (pdflatex: "144.53963pt/72.2698pt" for the 144 x 72 px
/// file, its bp rounding ours to 0.0004pt). Red (round 0): never called, `\sz` undefined.
#[test]
fn epsfig_calls_the_hook_on_a_raster() {
  let tex = r"\documentclass{article}
\usepackage{epsfig}
\begin{document}
\def\epsfsize#1#2{0.5#1\relax\xdef\sz{\the#1/\the#2}}
A \epsfbox{r.png} \sz
\end{document}
";
  let (log, elements) = convert_elements(tex, "p|graphics");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(elements, [
    r#"<p xml:id="p1.1">A"#,
    r#"<graphics candidates="r.png" graphic="r.png" options="width=72.3pt" xml:id="p1.g1"/> 144.54pt/72.27pt"#,
  ]);
}
