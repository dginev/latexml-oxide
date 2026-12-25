//! The size of a formula's small letters under LaTeXML.css, measured in a browser. Opt-in as the other browser guards
//! (`browser_harness`).

/// An index of an index, an index in a footnote and one in a drawing are as small in Firefox as in Chrome: Firefox alone
/// lets none shrink below 10.67px (quant-ph9707053, 2412.05265). An index in display style is as large as its letter
/// (0901.4140).
#[test]
fn a_small_letter_of_a_formula_is_small_in_every_browser() {
  let measured = super::browser_harness::render_and_measure(
    "SMALLFIX4",
    include_str!("../../../tools/perfect_kernel/repros/math-parse/small_letters_of_formulas.tex"),
    "measure_formula_letters.js",
  );
  let Some(stdout) = measured else { return };
  let run: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the sizes");
  for (engine, letters) in run.as_object().expect("a page per engine") {
    // (px on a page set at 16; the note's letters start from 14.4, the drawing's from 13.33)
    for (letter, size) in [
      ("x", 16.0),
      ("a", 11.2),
      ("b", 8.0),
      ("d", 8.0),
      ("e", 8.0),
      ("g", 8.0),
      ("k", 16.0),
      ("j", 8.0),
      ("t", 10.08),
      ("u", 7.2),
      ("w", 9.33),
      // (an index in display style)
      ("B", 16.0),
      ("C", 16.0),
      ("D", 16.0),
      ("E", 16.0),
      ("H", 13.33),
      ("I", 13.33),
      ("K", 13.33),
      ("L", 13.33),
      ("M", 9.33),
    ] {
      assert!(
        letters[letter]
          .as_f64()
          .is_some_and(|px| (px - size).abs() < 0.2),
        "{engine}: '{letter}' is not {size}px: {stdout}"
      );
    }
  }
}
