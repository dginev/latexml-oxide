//! Red/green guards for batch SBX419B: a UTF-8 character written as caret bytes (`^^e2^^80^^93`, bibtex's en dash) is
//! one character under utf8 input, as utf8.def's octet readers gather it (utf8.def:93-108; mouth.rs
//! `caret_utf8_sequence`); under latin1 every `^^xx` stays its byte. Witnesses 2605.14761, 2605.21009. Repros under
//! `tools/perfect_kernel/repros/unicode-catcodes/`, each pdflatex-checked. (The batch's math-phantom guard is
//! `06_cluster_math::cluster_discarded_phantom_forgets_its_ids`.)
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/unicode-catcodes/",
      $path
    ))
  };
}

fn assert_p(xml: &str, id: &str, body: &str) {
  assert_element(
    xml,
    "p",
    &[&format!("xml:id=\"{id}\"")],
    &format!("<p xml:id=\"{id}\">{body}</p>"),
  );
}

/// Under `[utf8]{inputenc}` and under LaTeX's default utf8 input alike, a caret lead byte and its caret continuation
/// bytes are one character; a lone continuation byte still errs, as pdflatex's `Invalid UTF-8 byte "80`. Red
/// (INT081PM): 5 Errors (U+0080 and U+0093 per dash), "13â18", "cafÃ©"; without inputenc 0 Errors and the C1 controls
/// printed.
#[test]
fn caret_utf8_bytes_are_one_character() {
  let (log, xml) = convert_with(
    repro!("caret_utf8_bytes_are_one_character.tex"),
    Some("ar5iv.sty"),
  );
  let lone = log
    .lines()
    .filter(|l| l.starts_with("Error:") && l.contains("(U+0080)"))
    .count();
  assert_eq!(
    (error_count(&log), lone, warning_count(&log)),
    (1, 1, 0),
    "{log}"
  );
  assert_p(&xml, "p1.1", "A pp. 13\u{2013}18, 1868\u{2013}1922.");
  assert_p(&xml, "p2.1", "B caf\u{e9} and \u{fc}.");
  assert_p(&xml, "p3.1", "C ab.");
  let (log, xml) = convert_with(
    repro!("caret_utf8_bytes_without_inputenc.tex"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_p(&xml, "p1.1", "A pp. 13\u{2013}18.");
  assert_p(&xml, "p2.1", "B caf\u{e9}.");
}

/// Under `[latin1]{inputenc}` each `^^xx` is its byte, as in pdflatex: `^^e2` is "â", `^^c3^^a9` "Ã©", and `^^80`,
/// `^^93` are undefined in latin1 (2 Errors).
#[test]
fn caret_utf8_bytes_latin1_stay_bytes() {
  let (log, xml) = convert_with(
    repro!("caret_utf8_bytes_latin1_stay_bytes.tex"),
    Some("ar5iv.sty"),
  );
  let undefined = log
    .lines()
    .filter(|l| l.starts_with("Error:") && l.contains("Keyboard character used is undefined"))
    .count();
  assert_eq!(
    (error_count(&log), undefined, warning_count(&log)),
    (2, 2, 0),
    "{log}"
  );
  assert_p(&xml, "p1.1", "A pp. 13\u{e2}18.");
  assert_p(&xml, "p2.1", "B caf\u{c3}\u{a9}.");
}
