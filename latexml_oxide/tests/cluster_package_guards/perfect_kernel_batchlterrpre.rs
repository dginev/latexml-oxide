//! Guards for LTERRPRE, the two prerequisites of row R LTERRSEV (the severity of longtable's `\LT@err`): IEEEtran's
//! `\if@twocolumn` follows its column options (IEEEtran.cls:5652-5657, `ieeetran_cls.rs`), and REVTeX 4.x's own
//! `\longtable`, which has no one-column check, is in force from `\begin{document}` (revtex4-2.cls:5240-5270,
//! `revtex4_support_sty::switch_longtable`; none for AASTeX 5.x).

use latexml::util::test::{error_count, warning_count};

use super::perfect_kernel_batchz4::run;

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// Each `<p>` element's text, whole, in document order.
fn paragraphs(xml: &str) -> Vec<String> {
  xml
    .match_indices("<p ")
    .map(|(start, _)| {
      let open = start + xml[start..].find('>').expect("p open tag") + 1;
      let close = open + xml[open..].find("</p>").expect("closed p");
      xml[open..close].to_string()
    })
    .collect()
}

/// Each `<tabular>` element of `xml`, whole.
fn tabulars(xml: &str) -> Vec<String> {
  xml
    .match_indices("<tabular ")
    .map(|(start, _)| {
      let end =
        start + xml[start..].find("</tabular>").expect("closed tabular") + "</tabular>".len();
      xml[start..end].to_string()
    })
    .collect()
}

/// IEEEtran's `onecolumn` leaves `\if@twocolumn` false, as pdflatex ("Flag: one."), and `peerreview` delays the flag to
/// `\IEEEpeerreviewmaketitle` (IEEEtran.cls:4923-4924; pdflatex "Before: one. After: two."). Red (base c74e4def011):
/// "Flag: two." in both layouts, the binding pinned the flag true. Repro
/// class-bindings/ieeetran_onecolumn_clears_twocolumn.
/// - Its `\twocolumn[…]` (:4923-4924) sets the flag before the repeated title, so a document's redefined `\twocolumn`
///   adds its block there once, and never under `onecolumn` (:4925-4926; pdflatex "Before: one. TheTitle TEASERFIG
///   After: two." and "Before: one. TheTitle After: one."). Red (LTERRPRE r1 32b02ff8db6): no TEASERFIG, the flag was
///   set after the title; review REV_LTERRPRE finding 1.
#[test]
fn ieeetran_onecolumn_clears_twocolumn() {
  let (log, xml) = run(repro!(
    "class-bindings/ieeetran_onecolumn_clears_twocolumn.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(paragraphs(&xml), ["Flag: one."], "{xml}");
  let (log, xml) = run(
    r"\documentclass[peerreview]{IEEEtran}
\makeatletter
\begin{document}
\title{T}\author{A}\maketitle
Before: \if@twocolumn two\else one\fi.

\IEEEpeerreviewmaketitle

After: \if@twocolumn two\else one\fi.
\end{document}
",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(paragraphs(&xml), ["Before: one.", "After: two."], "{xml}");
  let teaser = r"\documentclass[peerreview]{IEEEtran}
\makeatletter
\let\oldtwocolumn\twocolumn
\renewcommand\twocolumn[1][]{\oldtwocolumn[{#1}{\centering TEASERFIG\par}]}
\begin{document}
\title{TheTitle}\author{A}\maketitle
Before: \if@twocolumn two\else one\fi.

\IEEEpeerreviewmaketitle

After: \if@twocolumn two\else one\fi.
\end{document}
";
  for (options, expected) in [
    (
      "peerreview",
      &["Before: one.", "TEASERFIG", "After: two."][..],
    ),
    ("peerreview,onecolumn", &["Before: one.", "After: one."][..]),
  ] {
    let (log, xml) = run(&teaser.replace("[peerreview]", &format!("[{options}]")));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{options}: {log}"
    );
    assert_eq!(paragraphs(&xml), expected, "{options}: {xml}");
  }
}

/// AASTeX 5.x is built on article (aastex.cls 5.2:136, 0908.0069's copy), with no REVTeX `\switch@longtable`: its
/// `\longtable` stays longtable's, whose column check reads the flag (pdflatex "old.", and the Error "longtable not in
/// 1-column mode"; an Error since LTCHECKFREE, an Info before). Red (LTERRPRE r1 32b02ff8db6): "new.", no Info, the
/// REVTeX binding under it swapped `\longtable`; review REV_LTERRPRE finding 3. The flag is set by hand (`preprint2`
/// sets it too, `perfect_kernel_batchlterraa::aastex5_preprint2_is_two_column`).
#[test]
fn aastex5_longtable_keeps_the_column_check() {
  let (log, xml) = run(
    r"\documentclass[preprint2]{aastex}
\usepackage{longtable}
\makeatletter
\begin{document}
Text before. \ifx\longtable\longtable@new new\else old\fi.
\@twocolumntrue
\begin{longtable}{l}
A\\
\end{longtable}
Text after.
\end{document}
",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_eq!(
    log
      .lines()
      .filter(|line| line.starts_with(
        "Error:latex:(longtable) Package longtable Error: longtable not in 1-column mode "
      ))
      .count(),
    1,
    "{log}"
  );
  assert_eq!(
    paragraphs(&xml),
    ["Text before. old.", "Text after."],
    "{xml}"
  );
}

/// A two-column REVTeX document's longtable logs no longtable message, as pdflatex: REVTeX 4.2 and 4.1 let `\longtable`
/// to their `\longtable@new` at `begindocument/before`, REVTeX 4.0 at its `\AtBeginDocument`; the table converts whole.
/// Red (base c74e4def011): "Package longtable Info: longtable not in 1-column mode" for each class. Repro
/// package-bindings/revtex_twocolumn_longtable_is_quiet.
#[test]
fn revtex_twocolumn_longtable_is_quiet() {
  let tex = repro!("package-bindings/revtex_twocolumn_longtable_is_quiet.tex");
  for class in ["revtex4-2", "revtex4-1", "revtex4"] {
    let (log, xml) = run(&tex.replace("{revtex4-2}", &format!("{{{class}}}")));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{class}: {log}"
    );
    assert!(
      log.lines().all(|line| !line.contains("Package longtable")),
      "{class}: {log}"
    );
    assert_eq!(
      paragraphs(&xml),
      ["Text before.", "Text after."],
      "{class}: {xml}"
    );
    assert_eq!(
      tabulars(&xml),
      [
        "<tabular xml:id=\"S0.T1.2\">\n      <tr xml:id=\"S0.T1.2.1\">\n        <td align=\"left\" \
        xml:id=\"S0.T1.2.1.1\">A</td>\n      </tr>\n    </tabular>"
      ],
      "{class}: {xml}"
    );
  }
}
