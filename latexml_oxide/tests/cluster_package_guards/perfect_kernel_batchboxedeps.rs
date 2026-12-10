//! BOXEDEPS: the binding of Siebenmann's boxedeps.tex (`latexml_package::package::boxedeps_tex`). Its forms each read
//! one conversion and are guard rows (`tools/perfect_kernel/repros/package-bindings/boxedeps_*.tex`); here the two that
//! need more: a copy the paper ships beside the document, and the HTML post's warning for a missing figure.

use super::perfect_kernel_batch46::{convert_files, convert_html, error_count, warning_count};

/// The `<para>` element of `xml` with id `id`, whole, its whitespace runs collapsed to one space.
fn para(xml: &str, id: &str) -> String {
  let re = regex::Regex::new(&format!(r#"(?s)<para xml:id="{id}">.*?</para>"#)).unwrap();
  re.find(xml)
    .map(|m| m.as_str().split_whitespace().collect::<Vec<_>>().join(" "))
    .unwrap_or_default()
}

/// The `<graphics …/>` elements of `xml`, whole, in document order.
fn graphics(xml: &str) -> Vec<String> {
  let re = regex::Regex::new(r"<graphics [^>]*/>").unwrap();
  re.find_iter(xml).map(|m| m.as_str().to_string()).collect()
}

/// A copy of boxedeps.tex shipped as the paper's own, its figures placed by the driver `\special` its
/// `\SetepsfEPSFSpecial` picks (boxedeps.tex:879-899), which TeX's dvips reads and LaTeXML does not; `\Scrunched`
/// (:268-272) is a name the binding leaves to it.
const SHIPPED_COPY: &str = r"\catcode`\@=11
\def\SetepsfEPSFSpecial{\gdef\EPSFSpecial##1{\special{PSfile=##1 llx=0 lly=0 urx=200 ury=100 rwi=900}}}
\let\SetOzTeXEPSFSpecial\SetepsfEPSFSpecial \let\SetRokickiEPSFSpecial\SetepsfEPSFSpecial
\def\SetStandardEPSFSpecial{\gdef\EPSFSpecial##1{}}
\def\cBoxedEPSF#1{{\leavevmode\EPSFSpecial{#1}}}
\def\tBoxedEPSF#1{\cBoxedEPSF{#1}} \def\bBoxedEPSF#1{\cBoxedEPSF{#1}}
\let\BoxedEPSF\cBoxedEPSF \let\BoxedArt\BoxedEPSF
\newdimen\ForcedDim@@
\def\ForceWidth#1{\ForcedDim@@#1} \def\ForceHeight#1{\ForcedDim@@=#1} \def\ForceOn{} \def\ForceOff{}
\def\TrimTop#1{} \def\TrimLeft#1{} \def\TrimBottom#1{} \def\TrimRight#1{}
\def\HideDisplacementBoxes{} \def\ShowDisplacementBoxes{}
\def\SetEPSFDirectory#1{} \def\SetDefaultEPSFScale#1{}
\def\Scrunched#1{{\setbox0\hbox{#1}\wd0=0pt \box0}}
\SetStandardEPSFSpecial
\catcode`\@=12
";

/// "A shipped boxedeps.tex loses its figures silently under the epsf/OzTeX drivers" (BOXEDEPS, DG 2026-12-09: the
/// binding wins): the copy is read after the binding as its stand-in's copy, so `\BoxedEPSF` and `\ForceWidth` stay the
/// binding's and the figures are kept, while a name only the copy defines (`\Scrunched`) is the copy's. Witnesses
/// cond-mat0001390 (`\SetOzTeXEPSFSpecial`), hep-ph0401210 (`\SetepsfEPSFSpecial`) with math0408078's copy beside them:
/// 0 graphics before; math0010095 ships its `BoxedEPS.sty` (0 graphics before, 6 after).
#[test]
fn a_shipped_boxedeps_copy_keeps_the_bindings_figures() {
  let tex = r"\documentclass{article}
\input boxedeps
\SetepsfEPSFSpecial
\HideDisplacementBoxes
\begin{document}
\ForceWidth{5cm}\BoxedEPSF{f.eps}

\BoxedEPSF{g.eps scaled 450} \Scrunched{Kept}
\end{document}
";
  let (log, xml) = convert_files(tex, &[("boxedeps.tex", SHIPPED_COPY)]);
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert!(
    log.contains("The paper's boxedeps.tex defines"),
    "the copy is not read after the binding:\n{log}"
  );
  assert_eq!(
    graphics(&xml),
    [
      r#"<graphics graphic="f.eps" options="width=142.3pt,keepaspectratio=true" xml:id="p1.g1"/>"#,
      r#"<graphics graphic="g.eps" options="scale=0.45" xml:id="p2.g1"/>"#,
    ],
    "{xml}"
  );
  assert_eq!(
    para(&xml, "p2"),
    r#"<para xml:id="p2"> <graphics graphic="g.eps" options="scale=0.45" xml:id="p2.g1"/> <p><text width="0.0pt">Kept</text></p> </para>"#,
    "the copy's \\Scrunched lost its text:\n{xml}"
  );
}

/// "`\hSlide`/`\vSlide` are layout only" (BOXEDEPS r0 review S1): with trims they move the window the HTML crops to
/// (boxedeps.tex:645-653 `\SetInkShift@`: the ink moves against the box by a length of the page, so the source's window
/// by that over the scale), and a forced size's scale is the bounding box's (:605-619), read from the file. pdflatex's
/// `\SetInkShift@` for the first figure: XShift 5.02852pt, YShift 4.015pt at scale 499.988 — the box's left edge at
/// the source's x -10bp, its bottom at y -8bp. A file the binding cannot read keeps the trims as written. Witness
/// hep-ex9412002 Fig. 1 (`\TrimBoundingBox{0.5in}\hSlide{0.5in}\ForceHeight{2.5in}`: the cropped window cut the left
/// diagram's W line); hep-ex9410008, hep-ph9810513.
/// A window past the source's edge on the forced axis (BOXEDEPS r1 review S1: post crops at the edge, and the forced
/// size stretched what was left, 1.5 times pdflatex's ink) stops at the edge and takes TeX's scale, pdflatex's
/// `\FigSc@leReal` 499.988 (p1), 524.292 (p3, by a slide), 452.759 (p4, a trim written negative); off the source on the
/// other axis (p5) the forced width stays.
#[test]
fn a_boxedeps_slide_moves_a_forced_figures_trim_window() {
  let tex = r"\documentclass{article}
\input boxedeps
\begin{document}
A \TrimLeft{20bp}\TrimRight{30bp}\TrimTop{10bp}\hSlide{15bp}\vSlide{-4bp}\ForceHeight{45bp}\BoxedEPSF{g.eps} B

C \TrimLeft{20bp}\hSlide{10bp}\ForceWidth{50bp}\BoxedEPSF{nosuch.eps} D

E \ForceWidth{100pt}\TrimLeft{10bp}\hSlide{40pt}\BoxedEPSF{g.eps} F

G \ForceWidth{100pt}\TrimLeft{-20bp}\BoxedEPSF{g.eps} H

I \ForceWidth{100pt}\TrimTop{10bp}\vSlide{-20pt}\BoxedEPSF{g.eps} J
\end{document}
";
  let eps = "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 200 100\nshowpage\n";
  let (log, xml) = convert_files(tex, &[("g.eps", eps)]);
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(
    ["p1", "p2", "p3", "p4", "p5"].map(|id| para(&xml, id)),
    [
      r#"<para xml:id="p1"> <p>A <graphics candidates="g.eps" graphic="g.eps" options="trim=-10.0pt 0.0pt 60.2pt 18.1pt,scale=0.5" xml:id="p1.g1"/> B</p> </para>"#,
      r#"<para xml:id="p2"> <p>C <graphics graphic="nosuch.eps" options="trim=20.1pt 0.0pt 0.0pt 0.0pt,width=50.2pt,keepaspectratio=true" xml:id="p2.g1"/> D</p> </para>"#,
      r#"<para xml:id="p3"> <p>E <graphics candidates="g.eps" graphic="g.eps" options="trim=0.0pt 0.0pt 76.3pt 0.0pt,scale=0.52435" xml:id="p3.g1"/> F</p> </para>"#,
      r#"<para xml:id="p4"> <p>G <graphics candidates="g.eps" graphic="g.eps" options="trim=0.0pt 0.0pt 0.0pt 0.0pt,scale=0.45285" xml:id="p4.g1"/> H</p> </para>"#,
      r#"<para xml:id="p5"> <p>I <graphics candidates="g.eps" graphic="g.eps" options="trim=0.0pt -40.2pt 0.0pt 50.2pt,width=100.0pt,keepaspectratio=true" xml:id="p5.g1"/> J</p> </para>"#,
    ],
    "{xml}"
  );
}

/// A figure the paper does not ship is still a `<graphics>` whose source the HTML post cannot find, and says so — as
/// `\includegraphics`'s own: one Warning naming the file, the image marked missing.
#[test]
fn a_missing_boxedeps_figure_keeps_its_warning() {
  let tex = r"\documentclass{article}
\input boxedeps
\begin{document}
A \BoxedEPSF{nosuch.eps scaled 500} B
\end{document}
";
  let (log, html) = convert_html(tex);
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 1, "{log}");
  assert!(
    log.contains("No graphic source found; skipping (source was 'nosuch.eps')"),
    "{log}"
  );
  assert!(html.contains("ltx_missing_image"), "{html}");
}
