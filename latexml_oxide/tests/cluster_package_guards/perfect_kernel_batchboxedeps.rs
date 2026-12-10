//! BOXEDEPS: the binding of Siebenmann's boxedeps.tex (`latexml_package::package::boxedeps_tex`). Its forms each read
//! one conversion and are guard rows (`tools/perfect_kernel/repros/package-bindings/boxedeps_*.tex`); here the two that
//! need more: a copy the paper ships beside the document, and the HTML post's warning for a missing figure.

use super::perfect_kernel_batch46::{convert_files, convert_html, error_count, warning_count};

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
  assert!(
    xml.contains(">Kept</"),
    "the copy's \\Scrunched lost its text:\n{xml}"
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
