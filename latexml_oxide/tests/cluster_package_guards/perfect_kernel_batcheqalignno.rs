//! Red/green guards for batch EQALIGNNO: equations.sty's `{eqalignno}` and `{eqalignno*}` (equations.sty:173-194)
//! are the kernel eqnarray over the package's right and left columns, numbered row by row as its `\@@eqncr` numbers
//! them (KNOWN_PERL_ERRORS #1423). Each guard converts a form of the package's own header (item 3, item 7) and checks
//! the diagnostics by count and every equation's label and number against pdflatex with the arXiv equations.sty.
use latexml::util::test::{assert_element, element_count};

use super::{
  perfect_kernel_batch46::{convert_with, error_count, warning_count},
  perfect_kernel_batch78s::equation_refnums,
};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// Convert `tex`: 0 errors, 0 warnings.
fn convert_clean(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml
}

/// Header item 3: each row an equation, `\label` naming its own number and `\nonumber` leaving it unnumbered; the
/// next equation goes on (pdflatex "(1)", "(2)", "(3)", "See 1, 2, 3."). Red (MAINDEC09c): 3 Errors, undefined
/// `\lx@start@alignment` and `\lx@finish@alignment` and a stray `&`. Witnesses hep-th0509029, hep-ph0511301,
/// hep-th0603010. Repro package-bindings/equations_sty_eqalignno.
#[test]
fn batcheqalignno_rows_are_numbered_equations() {
  let xml = convert_clean(repro!("package-bindings/equations_sty_eqalignno.tex"));
  assert_eq!(
    equation_refnums(&xml),
    "LABEL:foo:1(1)|LABEL:bar:2(2)|:-|LABEL:baz:3(3)",
    "{xml}"
  );
  // the `\nonumber` row: the right column and the left one, joined into one formula
  assert_element(
    &xml,
    "equation",
    &["xml:id=\"S0.Ex1\""],
    EQUATION_E_EQUALS_F,
  );
}

const EQUATION_E_EQUALS_F: &str = r#"<equation xml:id="S0.Ex1"><MathFork><Math tex="\displaystyle e=f" text="e = f" xml:id="S0.Ex1.m3"><XMath xml:id="S0.Ex1.m3.1"><XMApp xml:id="S0.Ex1.m3.1.1"><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok font="italic" role="UNKNOWN">e</XMTok><XMTok font="italic" role="UNKNOWN">f</XMTok></XMApp></XMath></Math><MathBranch><tr xml:id="S0.Ex1.1"><td align="right" xml:id="S0.Ex1.1.1"><Math mode="inline" tex="\displaystyle e" text="e" xml:id="S0.Ex1.m1"><XMath xml:id="S0.Ex1.m1.1"><XMTok font="italic" role="UNKNOWN">e</XMTok></XMath></Math></td><td align="left" xml:id="S0.Ex1.1.2"><Math mode="inline" tex="\displaystyle=f" text="absent = f" xml:id="S0.Ex1.m2"><XMath xml:id="S0.Ex1.m2.1"><XMApp xml:id="S0.Ex1.m2.1.1"><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok meaning="absent"/><XMTok font="italic" role="UNKNOWN">f</XMTok></XMApp></XMath></Math></td></tr></MathBranch></MathFork></equation>"#;

/// Header item 3: `eqalignno*` (`\@defeqnswfalse\eqalignno`, equations.sty:189-190) numbers only the rows holding
/// `\yesnumber`; `\yesnumber[**]` prints `(**)` and steps nothing (pdflatex "(1)", "(**)", the next equation "(2)").
/// Red (MAINDEC09c): 3 Errors. Repro package-bindings/equations_sty_eqalignno_star.
#[test]
fn batcheqalignno_star_numbers_only_yesnumber_rows() {
  let xml = convert_clean(repro!("package-bindings/equations_sty_eqalignno_star.tex"));
  assert_eq!(
    equation_refnums(&xml),
    ":-|LABEL:p:1(1)|:**(**)|:-|LABEL:q:2(2)",
    "{xml}"
  );
}

/// Header item 3, rows with no `&`: the first column alone, `\@@eqncr` filling the rest; each row is its own whole
/// formula (pdflatex "a = b (1) c = d (2)"). Red (MAINDEC09c): 2 Errors. Repro
/// package-bindings/equations_sty_eqalignno_one_column.
#[test]
fn batcheqalignno_rows_without_an_ampersand() {
  let xml = convert_clean(repro!(
    "package-bindings/equations_sty_eqalignno_one_column.tex"
  ));
  assert_eq!(equation_refnums(&xml), "LABEL:x:1(1)|LABEL:y:2(2)", "{xml}");
  assert_element(&xml, "equation", &["xml:id=\"S0.E2\""], EQUATION_C_EQUALS_D);
}

const EQUATION_C_EQUALS_D: &str = r#"<equation labels="LABEL:y" xml:id="S0.E2"><tags><tag>(2)</tag><tag role="refnum">2</tag></tags><MathFork><Math tex="\displaystyle c=d" text="c = d" xml:id="S0.E2.m2"><XMath xml:id="S0.E2.m2.1"><XMApp xml:id="S0.E2.m2.1.1"><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok font="italic" role="UNKNOWN">c</XMTok><XMTok font="italic" role="UNKNOWN">d</XMTok></XMApp></XMath></Math><MathBranch><td align="right" xml:id="S0.E2.1"><Math mode="inline" tex="\displaystyle c=d" text="c = d" xml:id="S0.E2.m1"><XMath xml:id="S0.E2.m1.1"><XMApp xml:id="S0.E2.m1.1.1"><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok font="italic" role="UNKNOWN">c</XMTok><XMTok font="italic" role="UNKNOWN">d</XMTok></XMApp></XMath></Math></td></MathBranch></MathFork></equation>"#;

/// Header item 7: `{subequations}` around an `{eqalignno}` numbers its rows 1a, 1b, 1c under the group's 1, and the
/// next equation 2 (pdflatex "See 1, 1a, 1b, 1c, 2."). Red (MAINDEC09c): 3 Errors. Repro
/// package-bindings/equations_sty_eqalignno_subequations.
#[test]
fn batcheqalignno_in_subequations() {
  let xml = convert_clean(repro!(
    "package-bindings/equations_sty_eqalignno_subequations.tex"
  ));
  assert_eq!(
    equation_refnums(&xml),
    "LABEL:a:1a(1a)|LABEL:b:1b(1b)|LABEL:c:1c(1c)|LABEL:d:2(2)",
    "{xml}"
  );
  assert_element(
    &xml,
    "tags",
    &[],
    "<tags><tag>(1)</tag><tag role=\"refnum\">1</tag></tags>",
  );
  assert_eq!(
    element_count(&xml, "equationgroup", &[
      "labels=\"LABEL:grp\"",
      "xml:id=\"S0.E1\""
    ]),
    1,
    "{xml}"
  );
}

/// A third `&` reaches the number column (`\llap{\@lign##}`, equations.sty:180): one Error, as the eqnarray's (pdflatex
/// "Extra alignment tab has been changed to \cr", then runs away), and the cell's text kept in the row. Red
/// (MAINDEC09c): 3 Errors.
#[test]
fn batcheqalignno_third_column_is_the_number_column() {
  let (log, xml) = convert_with(
    "\\documentstyle[equations]{article}\n\\begin{document}\nText. \\begin{eqalignno} a &= b & c \\\\ d &= e \
     \\end{eqalignno} After.\n\\end{document}\n",
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(
    log.contains("Error:unexpected:eqnarray Too many columns in eqnarray environment"),
    "{log}"
  );
  assert_eq!(equation_refnums(&xml), ":1(1)|:2(2)", "{xml}");
  assert_eq!(
    element_count(&xml, "Math", &["tex=\"\\displaystyle a=b c\""]),
    1,
    "{xml}"
  );
}
