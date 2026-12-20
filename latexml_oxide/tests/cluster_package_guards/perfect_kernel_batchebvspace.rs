//! EBVSPACE: `\vspace`, `\pagebreak` and `\nopagebreak` are robust, as latex.ltx's `\DeclareRobustCommand`s (:9214-9215,
//! :9361): one expansion step gives `\protect\X␣` and reads no argument (KNOWN_PERL_ERRORS 1496). Repros in
//! `tools/perfect_kernel/repros/expansion-primitives/`.
use latexml::util::test::{assert_element, error_count, warning_count};

use super::perfect_kernel_batch46::convert;

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/",
      $name,
      ".tex"
    ))
  };
}

/// lineno's `\@tempa\@LN@changevadjust\vspace` (lineno.sty:3167-3169, raw in its renamed copies linenoaa.sty and
/// linenofb.sty: 2605.29149, 2606.13758) expands each command once into a `\def` body: the step read the body's `}` as
/// `\vspace`'s argument (2 Errors) and the self-wrapped `\nopagebreak` primitive recursed (a Fatal). An `\expandafter`
/// step over `\vspace`, `\vspace*`, `\pagebreak` and `\nopagebreak` leaves their arguments in the text for the inner
/// command (pdflatex "Above.Middle.Below."; base printed "1cm[2]Middle." with a page break, and "1ptBelow.").
#[test]
fn vspace_pagebreak_expand_once_to_protect_and_read_no_argument() {
  for (tex, document) in [
    (
      repro!("vspace_pagebreak_lineno_changevadjust_reads_no_argument"),
      r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><resource src="LaTeXML.css" type="text/css"/><resource src="ltx-article.css" type="text/css"/><para xml:id="p1"><p>Above.</p></para><para xml:id="p2"><p>Below.</p></para></document>"#,
    ),
    (
      repro!("vspace_pagebreak_one_expansion_step_is_protect"),
      r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><resource src="LaTeXML.css" type="text/css"/><resource src="ltx-article.css" type="text/css"/><para xml:id="p1"><p>Above.</p></para><para xml:id="p2"><p>Middle.</p></para><para xml:id="p3"><p>Below.</p></para></document>"#,
    ),
  ] {
    let (log, xml) = convert(tex, false);
    assert_eq!(
      (
        error_count(&log),
        log.matches("Fatal:").count(),
        warning_count(&log)
      ),
      (0, 0, 0),
      "{log}"
    );
    assert_element(&xml, "document", &[], document);
  }
}
