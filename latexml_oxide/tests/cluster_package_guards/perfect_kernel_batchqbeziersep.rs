//! Guards for QBEZIERSEP: `\qbezier`, `\bezier` and pict2e's `\cbezier` discard what stands between their pairs, as the
//! delimited parameters of latex.ltx:17102 `\def\bezier#1)#2(#3)#4(` and pict2e.sty:794 `\pIIe@@cbezier` do (the
//! `DelimitedPair` parameter type); the first pair is read as before, and a missing pair still errs. Witnesses
//! math0210428, math0502385, quant-ph0509019; repros in `tools/perfect_kernel/repros/graphics-tikz/`.

use latexml::util::test::assert_element;

use super::perfect_kernel_batch46::{convert, error_count, warning_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/",
      $name,
      ".tex"
    ))
  };
}

/// The repro's log is clean and its picture `p1.pic1` is `expected`, whole.
fn assert_clean_picture(tex: &str, expected: &str) {
  let (log, xml) = convert(tex, true);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "picture", &[r#"xml:id="p1.pic1""#], expected);
}

/// `\qbezier[20](0,0),(20,10),(40,0)` (math0210428's shape): one curve through the three pairs, no ",(20,10),(40,0)" text.
#[test]
fn qbezier_commas_between_pairs() {
  assert_clean_picture(
    repro!("picture_qbezier_commas_between_pairs"),
    r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.pic1">
      <bezier displayedpoints="20" points="0,0 27.67,13.84 55.35,0" stroke="#000000" stroke-width="0.4"/>
    </picture>"##,
  );
}

/// `, ` between the pairs and spaces inside one, with and without a count (math0502385's shape): both curves.
#[test]
fn qbezier_spaced_commas_between_pairs() {
  assert_clean_picture(
    repro!("picture_qbezier_spaced_commas_between_pairs"),
    r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.pic1">
      <bezier points="0,0 27.67,13.84 55.35,0" stroke="#000000" stroke-width="0.4"/>
      <bezier displayedpoints="12" points="6.92,0 13.84,6.92 23.52,4.15" stroke="#000000" stroke-width="0.4"/>
    </picture>"##,
  );
}

/// `\bezier{30}(0,5),(20,15),(40,5)` (quant-ph0509019's shape): `\lx@pic@bezier` reads its pairs as `\qbezier` does.
#[test]
fn bezier_commas_between_pairs() {
  assert_clean_picture(
    repro!("picture_bezier_commas_between_pairs"),
    r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.pic1">
      <bezier displayedpoints="30" points="0,6.92 27.67,20.76 55.35,6.92" stroke="#000000" stroke-width="0.4"/>
    </picture>"##,
  );
}

/// A comment and its line end, a tie, `\relax`, a braced group holding a pair: each discarded unexpanded, the group
/// whole; after the third pair nothing is: ",(5,5)" stays text, as pdflatex prints it.
#[test]
fn qbezier_junk_between_pairs() {
  assert_clean_picture(
    repro!("picture_qbezier_junk_between_pairs"),
    r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.pic1">
      <bezier points="0,0 27.67,13.84 55.35,0" stroke="#000000" stroke-width="0.4"/>
      <bezier points="0,0 27.67,13.84 55.35,0" stroke="#000000" stroke-width="0.4"/>
      <bezier points="0,0 27.67,13.84 55.35,0" stroke="#000000" stroke-width="0.4"/>
      <bezier points="0,0 27.67,13.84 55.35,0" stroke="#000000" stroke-width="0.4"/>
      <text>,(5,5)
</text>
    </picture>"##,
  );
}

/// No-regression row (the brief's controls): adjacent pairs read as before.
#[test]
fn qbezier_adjacent_pairs_unchanged() {
  assert_clean_picture(
    repro!("picture_qbezier_adjacent_pairs_control"),
    r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.pic1">
      <bezier points="0,0 1.38,1.38 2.77,2.77" stroke="#000000" stroke-width="0.4"/>
      <bezier displayedpoints="5" points="0,0 1.38,1.38 2.77,2.77" stroke="#000000" stroke-width="0.4"/>
      <bezier displayedpoints="30" points="0,0 1.38,1.38 2.77,2.77" stroke="#000000" stroke-width="0.4"/>
    </picture>"##,
  );
}

/// No-regression row: a missing third pair, its scan ended by an extra `}` and by a `\par` as TeX's is, errs once
/// each (pdflatex: 2 and 1 errors); what the scan read goes back, so "C (1,2)" and "B." stay text.
#[test]
fn qbezier_missing_pair_still_errs() {
  let (log, xml) = convert(repro!("picture_qbezier_missing_pair_errs"), true);
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert_eq!(
    log
      .matches(
        "Error:expected:DelimitedPair Missing argument DelimitedPair for Constructor[\\qbezier"
      )
      .count(),
    2,
    "{log}"
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p1.pic1""#],
    r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.pic1">
      <bezier points="0,0 27.67,13.84 0,0" stroke="#000000" stroke-width="0.4"/>
      <bezier points="0,0 27.67,13.84 0,0" stroke="#000000" stroke-width="0.4"/>
    </picture>"##,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p2""#],
    "<para xml:id=\"p2\"><p>C (1,2)\n B.</p></para>",
  );
}

/// pict2e's `\cbezier(p0),(p1),(p2),(p3)` (pict2e.sty:794): four points; `\qbezier` under pict2e keeps the kernel's
/// reading (pict2e redefines only `\@bezier`).
#[test]
fn pict2e_cbezier_commas_between_pairs() {
  assert_clean_picture(
    repro!("pict2e_cbezier_commas_between_pairs"),
    r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.pic1">
      <bezier points="0,0 13.84,27.67 41.51,27.67 55.35,0" stroke="#000000" stroke-width="0.4"/>
      <bezier displayedpoints="20" points="0,0 27.67,13.84 55.35,0" stroke="#000000" stroke-width="0.4"/>
    </picture>"##,
  );
}
