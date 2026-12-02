//! Guards for JOVDOC (OXIDIZED_DESIGN_DIVERGENCES #226): `\begin{document}`'s walk lets `\document` to `\@notprerr`
//! as latex.ltx:9537 `\@onlypreamble\document` makes it, so `\ifx\@onlypreamble\document` reads "in the body" as in
//! LaTeX (latex.ltx:17787's `\nocite` test, jovcite.sty:1693, chapterbib.sty:69). What reads `\document` after the walk
//! reads the begin's record instead: `\end{document}` (`\lx@document@direct`) and a sub-file's `\begin{document}`.

use latexml::util::test::{assert_element, convert_files_with, error_count, warning_count};

use super::perfect_kernel_batch46::convert_with_budget;

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/loader/",
      $name,
      ".tex"
    ))
  };
}

const RAW: Option<&str> = Some("[rawstyles,rawclasses]latexml.sty");

/// jovcite's `\nocite` (jovcite.sty:1689-1721, the package 2202.08103 ships) adds itself to the begin-document hook unless `\ifx\@onlypreamble\document`; with
/// `\document` still the constructor in the body that hook ran it again at once, forever (every raw `\citeA` timed
/// out). The same test reads EQUAL in the body and UNEQUAL in the preamble, as pdflatex prints. RED on a85656ddac5:
/// `Fatal:Timeout`, and "Test: UNEQUAL.".
#[test]
fn onlypreamble_is_document_in_the_body() {
  let (log, xml) = convert_with_budget(
    repro!("nocite_body_test_reads_document_as_notprerr_2202_08103"),
    RAW,
    60,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(!log.contains("Fatal:"), "{log}");
  assert_element(
    &xml,
    "document",
    &[],
    r##"<document xmlns="http://dlmf.nist.gov/LaTeXML"><resource src="LaTeXML.css" type="text/css"/><resource src="ltx-article.css" type="text/css"/><para xml:id="p1"><p>See cited key.</p></para></document>"##,
  );
  let (log, xml) = convert_with_budget(repro!("onlypreamble_equals_document_in_body"), RAW, 60);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "document",
    &[],
    r##"<document xmlns="http://dlmf.nist.gov/LaTeXML"><resource src="LaTeXML.css" type="text/css"/><resource src="ltx-article.css" type="text/css"/><para xml:id="p1"><p>Test: EQUAL.</p></para><para xml:id="p2"><p>Pre: UNEQUAL.</p></para></document>"##,
  );
}

/// `\end{document}` runs the preamble's `\enddocument` wrapper when the begin left `\document` alone, whatever the body
/// does to `\document` later: a `\g@addto@macro` (now possible: it is the expandable `\@notprerr`), a `\def`, a `\let`.
/// pdflatex prints "Body. ENDHOOK" for each. RED on 8d1c40c3c24: "Body." for all three, 0 warnings (the `\def`/`\let`
/// rows also on a85656ddac5).
#[test]
fn enddocument_wrapper_runs_after_a_body_change_to_document() {
  let tex = repro!("body_changed_document_keeps_the_enddocument_wrapper");
  for change in [
    r"\def\document{Y}",
    r"\let\document\relax",
    r"\g@addto@macro\document{X}",
  ] {
    let (log, xml) =
      convert_with_budget(&tex.replace(r"\g@addto@macro\document{X}", change), RAW, 60);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{change}: {log}"
    );
    assert_element(
      &xml,
      "document",
      &[],
      r##"<document xmlns="http://dlmf.nist.gov/LaTeXML"><resource src="LaTeXML.css" type="text/css"/><resource src="ltx-article.css" type="text/css"/><para xml:id="p1"><p>Body. ENDHOOK</p></para></document>"##,
    );
  }
}

/// A sub-file's `\begin{document}` is its binding's (subfiles, standalone), as the packages gobble it in TeX: the main
/// document's `\document` — a preamble wrapper, then a body `\g@addto@macro` — does not run there. pdflatex 0 `!`,
/// "PRE Main. Sub NE. After." and "PRE Main. Sub. After.". RED on 8d1c40c3c24 and a85656ddac5: 2 and 3 errors, "After."
/// lost / "X" printed.
#[test]
fn subfile_begin_document_ignores_the_main_documents_document() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/subfile_after_a_body_changed_document/subfile_after_a_body_changed_document.tex"
    ),
    &[(
      "subd.tex",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/subfile_after_a_body_changed_document/subd.tex"
      ),
    )],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    "<para xml:id=\"p1\"><p xml:id=\"p1.1\">PRE \nMain.</p><p xml:id=\"p1.2\">Sub NE.\nAfter.</p></para>",
  );
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/standalone_input_after_a_body_changed_document/standalone_input_after_a_body_changed_document.tex"
    ),
    &[(
      "sad.tex",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/standalone_input_after_a_body_changed_document/sad.tex"
      ),
    )],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    "<para xml:id=\"p1\"><p xml:id=\"p1.1\">PRE \nMain. \n\nSub.\n\n After.</p></para>",
  );
}
