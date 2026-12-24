//! EPSBOX: the binding of epsbox.sty 1.5, the ASCII JTeX figure macros (`latexml_contrib::epsbox_sty`). The forms read
//! with their figure files beside them, a copy the paper ships, the loads through a 2.09 style and the HTML post's
//! warning for a missing figure are guards here; the `\documentstyle` option route is a guard row of its repro
//! (`tools/perfect_kernel/repros/package-bindings/epsbox_*.tex`).

use latexml::util::test::convert_bytes_files_then;

use super::perfect_kernel_batch46::{
  convert_files_with, convert_html_with, error_count, warning_count,
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $path
    ))
  };
}

/// The `<graphics …/>` elements of `xml`, whole, in document order.
fn graphics(xml: &str) -> Vec<String> {
  let re = regex::Regex::new(r"<graphics [^>]*/>").unwrap();
  re.find_iter(xml).map(|m| m.as_str().to_string()).collect()
}

/// Every form of epsbox's user layer is one `<graphics>` at the size epsbox gives it (pdflatex with 1007.4418's
/// epsbox.sty, the repro's header): `\epsfile{file=…}` with `width`, `height`, `scale`, `hscale`/`vscale` alike and
/// unlike (the bounding box then fixes both sides, epsbox.sty:229-244), `aspect` beside one size (:205-227) and
/// ignored beside both (:320); `\psbox{…}`, `\psbox[…]{…}` (:343-345); `\postscriptbox{w}{h}{…}` and `(w,h){…}` in
/// `\unitlength`s (:263-268); `\psdraft` and `\psfull` change nothing; a name without its extension finds the `.eps`.
/// Red (MAINDEC10a): 24 errors (`\epsfile`, `\psbox`, `\postscriptbox`, `\psdraft`, `\psfull` undefined), 0 graphics.
/// Witnesses cond-mat0409673, cond-mat9906231, cond-mat9807340, astro-ph0001273, 0710.5209.
#[test]
fn epsbox_forms_are_graphics() {
  let wide = repro!("epsbox_wide.eps").as_bytes();
  let square = repro!("epsbox_square.eps").as_bytes();
  let (log, xml, ()) = convert_bytes_files_then(
    repro!("epsbox_forms_are_graphics.tex").as_bytes(),
    &[("epsbox_wide.eps", wide), ("epsbox_square.eps", square)],
    Some("ar5iv.sty"),
    |_, _| (),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let element = |n: usize, file: &str, sizing: &str| {
    format!(r#"<graphics candidates="{file}" {sizing} xml:id="p1.g{n}"/>"#)
  };
  let wide = |n: usize, options: &str| {
    element(
      n,
      "epsbox_wide.eps",
      &format!(r#"graphic="epsbox_wide.eps" options="{options}""#),
    )
  };
  let square = |n: usize, options: &str| {
    element(
      n,
      "epsbox_square.eps",
      &format!(r#"graphic="epsbox_square.eps" options="{options}""#),
    )
  };
  assert_eq!(
    graphics(&xml),
    [
      // A natural, B width, C height, D scale, E hscale and vscale
      element(
        1,
        "epsbox_wide.eps",
        r#"cssstyle="width:20.075em; height:10.037em" graphic="epsbox_wide.eps""#
      ),
      wide(2, "width=85.35826pt,keepaspectratio=true"),
      wide(3, "height=28.45274pt,keepaspectratio=true"),
      wide(4, "scale=0.45"),
      wide(5, "width=100.375pt,height=25.09375pt"),
      // F `\psbox{…}`, G `\psbox[width=…]{…}`, H `\postscriptbox{w}{h}{…}`, I `\postscriptbox(w,h){…}`
      element(
        6,
        "epsbox_square.eps",
        r#"cssstyle="width:10.037em; height:10.037em" graphic="epsbox_square.eps""#
      ),
      square(7, "width=56.9055pt,keepaspectratio=true"),
      square(8, "width=85.35826pt,height=42.67912pt"),
      square(9, "width=85.35782pt,height=42.67891pt"),
      // J under `\psdraft`; L, M `aspect` beside one size; N both sizes scaled; O hscale unlike vscale with a width
      wide(10, "width=85.35826pt,keepaspectratio=true"),
      wide(11, "width=85.35826pt,height=85.35826pt"),
      wide(12, "width=85.35823pt,height=28.45274pt"),
      wide(13, "width=42.67912pt,height=14.22636pt"),
      wide(14, "width=42.67912pt,height=85.35825pt"),
      // Q no extension, S `\psbox[scale=…]`, T `aspect` beside both sizes, Y hscale alone, Z width and scale
      element(
        15,
        "epsbox_wide.eps",
        r#"cssstyle="width:20.075em; height:10.037em" graphic="epsbox_wide""#
      ),
      wide(16, "scale=0.5"),
      wide(17, "width=85.35826pt,height=56.9055pt"),
      wide(18, "width=100.375pt,height=100.375pt"),
      wide(19, "width=42.67912pt,keepaspectratio=true"),
    ],
    "{xml}"
  );
}

/// A figure file the paper lacks is a `<graphics>` still, and the HTML post warns that it found no source, as for
/// `\includegraphics`; epsbox itself frames "EPS File missing.eps not found" without a TeX error (epsbox.sty:174-178,
/// 326-335). Red (MAINDEC10a): 1 error (`\epsfile` undefined).
#[test]
fn epsbox_missing_figure_keeps_the_post_warning() {
  let (log, html) = convert_html_with(
    repro!("epsbox_missing_figure_keeps_the_post_warning.tex"),
    "--preload=ar5iv.sty",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains("No graphic source found; skipping (source was 'missing.eps')"),
    "{log}"
  );
  assert!(
    html.contains(
      r#"<img src="" id="p1.g1" class="ltx_graphics ltx_missing ltx_missing_image" alt="[Uncaptioned image]">"#
    ),
    "{html}"
  );
}

/// A copy of epsbox.sty shipped as the paper's own, of the original's shape: its figures are a jdvi2kps
/// `\special{postscriptbox…}` (epsbox.sty:292) and `\psdraft` frames the name in LaTeX 2.09's `\viiipt` (:283).
const SHIPPED_COPY: &str = r"\endlinechar=-1
\newdimen\eps@xdim \newdimen\eps@ydim
\newif\if@psdraft
\def\@postscriptbox#1#2#3{\eps@xdim=#1\eps@ydim=#2\leavevmode
  \if@psdraft\hbox{\viiipt\tt #3}\else
  \vbox to \eps@ydim{\vss\hbox to \eps@xdim{\special{postscriptbox{#1}{#2}{#3}}\hss}}\fi}
\def\postscriptbox#1#2#3{\@postscriptbox{#1}{#2}{#3}}
\def\epsfile#1{\@postscriptbox{1in}{1in}{#1}}
\def\@psbox[#1]#2{\epsfile{file=#2,#1}}
\def\psbox{\@ifnextchar[{\@psbox}{\@psbox[scale=1]}}
\let\psdraft=\@psdrafttrue
\let\psfull=\@psdraftfalse
\psfull
\endlinechar=13\relax
";

/// "A shipped epsbox.sty loses every figure" (FIDELITY_CHARTER §5: the binding wins): the copy is read after the
/// binding as its stand-in's copy, so `\epsfile`, `\psbox`, `\postscriptbox` and `\psdraft` stay the binding's.
/// Witness 1007.4418 (ships and loads epsbox.sty; cond-mat0202248 ships one but loads a Japanese epsf.sty: row EPSFJP;
/// hep-th9609014 ships it as `jepsbox.sty`, never read). Red (MAINDEC10a): 1 error (`\viiipt`), 0 graphics.
#[test]
fn epsbox_shipped_copy_keeps_the_bindings_figures() {
  let (log, xml) = convert_files_with(
    repro!("epsbox_shipped_copy_keeps_the_bindings_figures.tex"),
    &[("epsbox.sty", SHIPPED_COPY)],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(
    log.contains("The paper's epsbox.sty defines 5 names, 5 of the binding's 5: read as the file"),
    "the copy is not read after the binding:\n{log}"
  );
  assert_eq!(
    graphics(&xml),
    [
      r#"<graphics graphic="f.eps" options="width=85.35826pt,keepaspectratio=true" xml:id="p1.g1"/>"#,
      r#"<graphics graphic="g.eps" options="height=28.45274pt,keepaspectratio=true" xml:id="p1.g2"/>"#,
      r#"<graphics graphic="g.eps" options="width=85.35826pt,height=42.67912pt" xml:id="p1.g3"/>"#,
    ],
    "{xml}"
  );
}

/// The binding loads through a 2.09 journal style the paper ships, as its `\documentstyle` class
/// (`[preprint,epsbox]{jpsj}`: the option goes to `\compat@loadpackages`, cond-mat9807340), and through a style that
/// `\input`s it (`\input epsbox.sty`: cs0105008's iceccs.sty; a bound file's wrapper, as cond-mat9903003's psfig.sty,
/// is row EPSFJP). Red (MAINDEC10a): 1 error each (`\epsfile` undefined), 0 graphics.
#[test]
fn epsbox_loads_through_a_shipped_style() {
  let jpsj = r"\documentstyle[preprint,epsbox]{jpsj}
\begin{document}
\epsfile{file=f.eps,width=10cm}
\end{document}
";
  let (log, xml) = convert_files_with(
    jpsj,
    &[("jpsj.sty", "\\def\\ds@preprint{}\n\\@options\n")],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    graphics(&xml),
    [
      r#"<graphics graphic="f.eps" options="width=284.52756pt,keepaspectratio=true" xml:id="p1.g1"/>"#
    ],
    "{xml}"
  );
  let iceccs = r"\documentstyle[iceccs]{article}
\begin{document}
\epsfile{file=f.eps,scale=1}
\end{document}
";
  let (log, xml) = convert_files_with(
    iceccs,
    &[("iceccs.sty", "\\input epsbox.sty\n")],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    graphics(&xml),
    [r#"<graphics graphic="f.eps" xml:id="p1.g1"/>"#],
    "{xml}"
  );
}
