//! SIURAW: siunitx version 3's own package under our semantic layer. Its rows are the `package-bindings/siunitx_*`
//! repros (guard_rows.rs); here the MathML that the readings give.
use latexml::util::test::Requirements;
use regex::Regex;

use super::perfect_kernel_batchphantom::cmml_html_of;

/// Whether the host's siunitx is read itself (version3.rs): an older one keeps the binding of version 2, whose formulas
/// of a number or a unit differ.
pub(super) fn siunitx_is_read_itself() -> bool {
  Requirements::packages(&["siunitx.sty"])
    .texlive_min(2024)
    .met()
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
