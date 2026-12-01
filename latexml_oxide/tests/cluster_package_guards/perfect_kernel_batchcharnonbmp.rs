//! Guards for batch CHARNONBMP (ruling D-42, OXIDIZED_DESIGN_DIVERGENCES #1191): a character code above 255 prints its
//! code point under every persona; under pdfTeX's, where `scan_char_num` reports "Bad character code" and prints slot 0
//! (tex.web:8629-8635), each one also raises a Warning. The repro's own rows (`unicode-catcodes/
//! char_above_255_keeps_its_character.tex`, run by `guard_rows`) pin `\char`, `\symbol` and the plane-1/2 codes.
use super::perfect_kernel_batch46::{convert_with, error_count, warning_count};

const DOC: &str = "\\documentclass{article}\n";

/// The other ways a code reaches `\char`'s glyph: 255 is a slot (T1 `ß`, no Warning), 256 is the first code kept with a
/// Warning, a `\chardef` warns where it prints (its own name), not where it is defined, and in math the code point is
/// the token. Under the XeTeX persona the code point is native: no Warning, and a `\chardef` is no longer truncated to
/// its low byte (`\chardef\e="20AC` printed slot `"AC`).
#[test]
fn a_char_code_above_255_keeps_its_character() {
  let pdftex = Some("[rawstyles,rawclasses]latexml.sty");
  let xetex = Some("[xetex,rawstyles,rawclasses]latexml.sty");
  let rows = [
    (
      "255",
      "\\usepackage[T1]{fontenc}\n\\begin{document}\nA\\char255 B",
      pdftex,
      0,
      None,
      "<p>AßB</p>",
    ),
    (
      "256",
      "\\begin{document}\nA\\char256 B",
      pdftex,
      1,
      Some("\\char"),
      "<p>AĀB</p>",
    ),
    (
      "chardef",
      "\\begin{document}\n\\chardef\\e=\"20AC A\\e B\\e",
      pdftex,
      2,
      Some("\\e"),
      "<p>A€B€</p>",
    ),
    (
      "math",
      "\\begin{document}\n$x\\char\"20AC$",
      pdftex,
      1,
      Some("\\char"),
      r#"<XMath><XMApp><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok><XMTok role="UNKNOWN">€</XMTok></XMApp></XMath>"#,
    ),
    (
      "xetex",
      "\\begin{document}\n\\chardef\\e=\"20AC A\\char\"20AC B\\e",
      xetex,
      0,
      None,
      "<p>A€B€</p>",
    ),
  ];
  let between_tags = regex::Regex::new(r">\s+<").unwrap();
  for (name, body, preload, want_warnings, object, want) in rows {
    let (log, xml) = convert_with(&format!("{DOC}{body}\n\\end{{document}}\n"), preload);
    let xml = between_tags.replace_all(&xml, "><");
    let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
    let named = object.is_none_or(|cs| {
      warnings
        .iter()
        .all(|w| w.starts_with(&format!("Warning:unexpected:{cs} Character code ")))
    });
    assert!(
      error_count(&log) == 0 && warning_count(&log) == want_warnings && named && xml.contains(want),
      "{name}: want {want_warnings} warnings on {object:?} and {want}\n{warnings:#?}\n{xml}"
    );
  }
}
