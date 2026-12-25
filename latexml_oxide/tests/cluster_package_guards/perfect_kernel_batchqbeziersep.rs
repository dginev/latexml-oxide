//! Guards for QBEZIERSEP: `\qbezier`, `\bezier` and pict2e's `\cbezier` discard what stands between their pairs, as the
//! delimited parameters of latex.ltx:17102 `\def\bezier#1)#2(#3)#4(` and pict2e.sty:794 `\pIIe@@cbezier` do (the
//! `SkipToPair` parameter type); the first pair is read as before. Where no whole pair follows (TeX's scan or
//! `\@bezier`'s would fail, or the scan meets an `\end` no `\begin` in it opened, or the current environment's own
//! `\endX`) the Pair is missing, an `expected:Pair` Error as Perl's, and
//! the text is kept. Witnesses math0210428, math0502385, quant-ph0509019; repros in
//! `tools/perfect_kernel/repros/graphics-tikz/`.

use latexml::util::test::{assert_all_elements, assert_element, element_count};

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
    r##"<picture cssstyle="font-size:10pt;--svg-text-size:10pt" fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.pic1">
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

/// The repro's log has `errors` Errors, each a `\qbezier` pair missing, and no Warning; its XML.
fn convert_missing_pairs(tex: &str, errors: usize) -> String {
  let (log, xml) = convert(tex, true);
  assert_eq!(
    (error_count(&log), warning_count(&log)),
    (errors, 0),
    "{log}"
  );
  let missing = "Error:expected:Pair Missing argument Pair for Constructor[\\qbezier";
  assert_eq!(log.matches(missing).count(), errors, "{log}");
  xml
}

/// The repro's picture `p1.pic1`: the curve with its third point missing (0,0).
const PICTURE_PAIR_MISSING: &str = r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.pic1">
      <bezier points="0,0 27.67,13.84 0,0" stroke="#000000" stroke-width="0.4"/>
    </picture>"##;

/// No-regression row: a missing third pair, its scan ended by an extra `}` and by a `\par` as TeX's is, errs once
/// each (pdflatex: 2 and 1 errors); what the scan read goes back, so "C (1,2)" and "B." stay text.
#[test]
fn qbezier_missing_pair_still_errs() {
  let xml = convert_missing_pairs(repro!("picture_qbezier_missing_pair_errs"), 2);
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

/// A missing third pair in a tabular cell, a pair in the next cell: the scan stops at the `&` (brace count 0), whose
/// template TeX would insert, so the next cell stays (REV_QBEZIERSEP B1, probe a2).
#[test]
fn qbezier_missing_pair_stops_at_a_tabular_column_end() {
  let xml = convert_missing_pairs(repro!("picture_qbezier_missing_pair_tabular_column_end"), 1);
  assert_all_elements(&xml, "tr", &[], &[format!(
    r#"<tr><td align="center">{PICTURE_PAIR_MISSING}</td><td align="center">(5,5) x</td></tr>"#
  )]);
}

/// The same in amsmath's `align`, whose `&` reaches the gullet as a column end too: the second cell and row stay.
#[test]
fn qbezier_missing_pair_stops_at_an_align_tab() {
  let xml = convert_missing_pairs(repro!("picture_qbezier_missing_pair_align_tab"), 1);
  assert_all_elements(
    &xml,
    "bezier",
    &[],
    &[r##"<bezier points="0,0 27.67,13.84 0,0" stroke="#000000" stroke-width="0.4"/>"##; 2],
  );
  // each cell's formula, and the first row's as a whole (its MathFork), once each
  for (tex, n) in [
    (r"\displaystyle(5,5)x", 2),
    (r"\displaystyle y", 1),
    (r"\displaystyle z", 1),
    (r"\displaystyle y z", 1),
  ] {
    let attr = format!(r#"tex="{tex}""#);
    assert_eq!(element_count(&xml, "Math", &[&attr]), n, "{tex}\n{xml}");
  }
}

/// A missing third pair at a plain `\halign` row's `\cr`, and at a `\crcr`: both column ends stop the scan, the next
/// row stays.
#[test]
fn qbezier_missing_pair_stops_at_a_cr_and_a_crcr() {
  let xml = convert_missing_pairs(repro!("picture_qbezier_missing_pair_cr_crcr"), 2);
  let table = |pic: &str| {
    format!(
      r##"<tabular>
      <tr>
        <td align="left" class="ltx_nopad_l ltx_nopad_r"><picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.{pic}">
            <bezier points="0,0 27.67,13.84 0,0" stroke="#000000" stroke-width="0.4"/>
          </picture></td>
        <td/>
      </tr>
      <tr>
        <td align="left" class="ltx_nopad_l ltx_nopad_r">(5,5) x</td>
        <td align="left" class="ltx_nopad_r">y</td>
      </tr>
    </tabular>"##
    )
  };
  assert_all_elements(&xml, "tabular", &[], &[table("pic1"), table("pic2")]);
}

/// The paragraphs of a missing-pair repro: the picture, then `text` kept, then "D.".
fn assert_text_kept_after_picture(xml: &str, text: &str) {
  assert_all_elements(xml, "p", &[], &[
    format!("<p>A {PICTURE_PAIR_MISSING} {text}</p>"),
    "<p>D.</p>".to_string(),
  ]);
}

/// A missing third pair, a later `(see 1,2)`: its first item starts no number, where `\@bezier` errs "Missing number"
/// (TeX swallows "\end{picture} B."), so no pair is taken and the text stays (REV_QBEZIERSEP B2, probe a9).
#[test]
fn qbezier_missing_pair_keeps_a_later_parenthesis_that_is_no_pair() {
  let xml = convert_missing_pairs(repro!("picture_qbezier_missing_pair_later_no_number"), 1);
  assert_text_kept_after_picture(&xml, "B. (see 1,2) C.");
}

/// A missing third pair, a later `(left)` with no `,` before the `\par`, where `\@bezier`'s scan runs away: no pair is
/// taken and the text stays (REV_QBEZIERSEP B2, probe a10).
#[test]
fn qbezier_missing_pair_stops_at_a_paragraph_end_in_the_pair() {
  let xml = convert_missing_pairs(repro!("picture_qbezier_missing_pair_later_runaway"), 1);
  assert_text_kept_after_picture(&xml, "B. Compare Fig.\u{a0}1 (left) with C.");
}

/// A missing third pair, a later numeric `(3,4)`: TeX would take it past `\end{picture}` and err at `\end{document}`;
/// the scan stops at the `\end`, and the text stays.
#[test]
fn qbezier_missing_pair_stops_at_an_environment_end() {
  let xml = convert_missing_pairs(repro!("picture_qbezier_missing_pair_environment_end"), 1);
  assert_text_kept_after_picture(&xml, "B. (3,4) C.");
}

/// A missing third pair in a picture its own `\endpicture` ends, bare (the frame's record) and begun (`\@currenvir`):
/// the scan stops there as at an `\end`, and the text stays (REV_QBEZIERSEP r1 S1, probe c05; OD #1285).
#[test]
fn qbezier_missing_pair_stops_at_its_own_environment_end() {
  let xml = convert_missing_pairs(
    repro!("picture_qbezier_missing_pair_own_environment_end"),
    2,
  );
  let picture = |id: &str| PICTURE_PAIR_MISSING.replace("p1.pic1", id);
  assert_all_elements(&xml, "p", &[], &[
    format!("<p>A {} B. (3,4) C.</p>", picture("p1.pic1")),
    format!("<p>D. {} E. (3,4) F.</p>", picture("p2.pic1")),
    "<p>G.</p>".to_string(),
  ]);
}

/// `\begin{small}x\end{small}` between two pairs, and two nested: discarded whole, as TeX's `#2`/`#4` (REV_QBEZIERSEP
/// r1 S2, probe c03): the scan stops only at an `\end` no `\begin` in it opened.
#[test]
fn qbezier_balanced_environment_between_pairs() {
  assert_clean_picture(
    repro!("picture_qbezier_balanced_environment_between_pairs"),
    r##"<picture fill="none" height="20.0pt" stroke="none" unitlength="1.0pt" width="40.0pt" xml:id="p1.pic1">
      <bezier points="0,0 27.67,13.84 55.35,0" stroke="#000000" stroke-width="0.4"/>
    </picture>"##,
  );
}

/// A missing third pair before a tabular's `\\`: TeX's unexpanded scan crosses it (its `\cr` comes by expansion)
/// and takes the next row's `(5,5)`, 0 errors; so does the scan.
#[test]
fn qbezier_missing_pair_crosses_a_row_end_as_tex_does() {
  let (log, xml) = convert(repro!("picture_qbezier_missing_pair_crosses_row_end"), true);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_all_elements(&xml, "tr", &[], &[
    r##"<tr><td align="center"><picture height="5.96" width="7.3" xml:id="p1.pic1">
          <bezier points="0,0 27.67,13.84 6.92,6.92" stroke="#000000" stroke-width="0.4"/>
          <text>x</text>
        </picture></td>
      <td align="center">y</td></tr>"##,
  ]);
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
