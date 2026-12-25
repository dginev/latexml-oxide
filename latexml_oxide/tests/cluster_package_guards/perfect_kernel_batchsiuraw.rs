//! SIURAW: siunitx version 3's own package under our semantic layer. Its rows are the `package-bindings/siunitx_*`
//! repros (guard_rows.rs); here the MathML that the readings give.
use latexml::util::test::{check_requirements, kpse_text};
use latexml_package::package::siunitx_sty::{READ_AGAINST, missing_in_the_tree};
use regex::Regex;

use super::perfect_kernel_batchphantom::{cmml_html_of, html_of};

/// Whether the host's siunitx is read itself (version3.rs): one our layer cannot be laid on keeps the binding of version
/// 2, whose formulas of a number or a unit differ.
pub(super) fn siunitx_is_read_itself() -> bool { check_requirements(&["siunitx.sty+layer"]) }

/// `3.6.8` as a value to compare.
fn release(number: &str) -> Vec<u32> {
  number
    .split('.')
    .map(|part| part.parse().unwrap())
    .collect()
}

/// The installed siunitx's release: where TeX prints something else by release, a guard states both.
pub(super) fn siunitx_release() -> Vec<u32> {
  let provides =
    Regex::new(r"\\ProvidesExplPackage\s*\{siunitx\}\s*\{[^}]*\}\s*\{([\d.]+)\}").unwrap();
  let text = kpse_text("siunitx.sty").unwrap();
  release(
    &provides
      .captures(&text)
      .expect("siunitx.sty names its release")[1],
  )
}

/// Every formula of the readings repro, presentation and content MathML: units with their names, numbers, exponents,
/// uncertainties, a quantity, list, range or product as one formula. Red (MAIN1556): `\num{e10}` had an empty factor,
/// `1.234(5)` was a product by 5, `(1.23 ± 0.04) m` had no brackets, a list's `alttext` was "123".
#[test]
fn siunitx_v3_readings_have_their_mathml() {
  if !siunitx_is_read_itself() {
    return;
  }
  let html = cmml_html_of(
    include_str!("../../../tools/perfect_kernel/repros/package-bindings/siunitx_v3_readings.tex"),
    0,
  );
  let math = Regex::new(
    r#"(?s)<math\b[^>]*?alttext="([^"]*)"[^>]*><semantics[^>]*>(.*?)<annotation-xml[^>]*encoding="MathML-Content"[^>]*>(.*?)</annotation-xml>"#,
  )
  .unwrap();
  let ids = Regex::new(r#"\s+(id|xref)="[^"]*""#).unwrap();
  let blank = Regex::new(r"\s+").unwrap();
  let plain = |part: &str| {
    blank
      .replace_all(&ids.replace_all(part, ""), " ")
      .replace("> <", "><")
      .trim()
      .to_string()
  };
  let found: Vec<[String; 3]> = math
    .captures_iter(&html)
    .map(|m| [m[1].to_string(), plain(&m[2]), plain(&m[3])])
    .collect();
  let expected: Vec<[String; 3]> = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_v3_readings.mathml"
  )
  .split("\n\n")
  .skip(1)
  .filter_map(|block| {
    let mut lines = block.trim().lines().map(str::to_string);
    Some([lines.next()?, lines.next()?, lines.next()?])
  })
  .collect();
  assert_eq!(expected.len(), 37);
  assert_eq!(found, expected);
}

/// A list's or a range's separator is a text with its own space, an angle's parts stand close: no gap of ours. Red
/// (MAIN1594): 0.167em after `, ` and `–` (a text of role PUNCT), 0.222em on both sides of an angle's invisible plus.
#[test]
fn siunitx_v3_lists_and_angles_have_no_extra_gap() {
  if !siunitx_is_read_itself() {
    return;
  }
  let html = html_of(include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_v3_gaps_of_lists_and_angles.tex"
  ));
  let formulas: Vec<&str> = Regex::new("(?s)<math.*?</math>")
    .unwrap()
    .find_iter(&html)
    .map(|formula| formula.as_str())
    .collect();
  assert_eq!(formulas.len(), 6, "{html}");
  for formula in &formulas[..3] {
    assert!(!formula.contains("space"), "{formula}");
  }
  // in a formula TeX's 3mu follow the comma, the semicolon and a `\mathpunct`
  for formula in &formulas[3..] {
    assert_eq!(formula.matches("<mspace").count(), 1, "{formula}");
  }
}

/// The one place that speaks of a siunitx newer than the hooks: red when the layer no longer lies on it (every other
/// siunitx guard is then skipped, with the same name), a note when it does.
#[test]
fn the_installed_siunitx_is_known_to_the_layer() {
  if !check_requirements(&["siunitx.sty"]) {
    return;
  }
  let installed = siunitx_release();
  if installed <= release(READ_AGAINST) {
    return;
  }
  let installed: Vec<String> = installed.iter().map(u32::to_string).collect();
  let newer = format!(
    "siunitx {} is newer than {READ_AGAINST}, the release siunitx_sty/version3/ was last read against",
    installed.join(".")
  );
  if let Some(why) = missing_in_the_tree() {
    panic!("{newer}: {why}; documents get version 2's binding until the hooks are read again");
  }
  eprintln!("{newer}; the layer still lies on it");
}
