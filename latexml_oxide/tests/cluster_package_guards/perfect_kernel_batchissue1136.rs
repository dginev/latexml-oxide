//! Red/green guard for user issue 1136: cmll's symbols are their glyphs.
use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The `(name, character)` of every named math token of `xml`, in document order.
fn named_tokens(xml: &str) -> Vec<(String, String)> {
  xml
    .split("<XMTok ")
    .skip(1)
    .filter_map(|tok| {
      let (attrs, rest) = tok.split_once('>')?;
      let name = attrs.split_once("name=\"")?.1.split_once('"')?.0;
      let text = rest.split_once("</XMTok")?.0;
      Some((name.to_string(), text.replace("&amp;", "&")))
    })
    .collect()
}

/// Issue 1136: cmll's `U/cmllr` symbols decode through its own map (`cmll_fontmap.rs`), each the character of the glyph
/// cmllr10 draws; `\simbot`, `\simperp` and the negated multimaps, which have none, stay U+FFFD under the font's one
/// Warning, now naming the slot. The `ss` option's `U/cmllss` (bold too) shares the map, warning-free.
#[test]
fn cmll_symbols_are_their_glyphs() {
  // cmll.sty is the host TeX tree's (texlive-fonts-extra), absent from a minimal TeX Live: skip visibly there.
  if !latexml::util::test::check_requirements(&["cmll.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/cmll_symbols_are_their_glyphs.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains(
      "Warning:missing_font_encoding:U/cmllr Symbol font llsymbols (U/cmllr) has no Unicode glyph at slot \"0E: the \
       math symbol \\simbot (slot \"0E) prints U+FFFD"
    ),
    "{log}"
  );
  let expected = [
    ("with", "&"),
    ("oc", "!"),
    ("wn", "?"),
    // `A \invamp B \parr C` parses as one n-ary ⅋
    ("invamp", "\u{214B}"),
    ("shpos", "\u{2193}"),
    ("shneg", "\u{2191}"),
    ("shift", "\u{2195}"),
    ("coh", "\u{2050}"),
    ("scoh", "\u{2322}"),
    ("incoh", "\u{224D}"),
    ("sincoh", "\u{2323}"),
    ("bigwith", "&"),
    ("biginvamp", "\u{214B}"),
    ("multimapboth", "\u{29DF}"),
    ("Bot", "\u{2AEB}"),
    ("Perp", "\u{2AEB}"),
    ("simbot", "\u{FFFD}"),
    ("simperp", "\u{FFFD}"),
    ("multimapinv", "\u{27DC}"),
    ("nmultimap", "\u{FFFD}"),
    ("nmultimapinv", "\u{FFFD}"),
    ("nmultimapboth", "\u{FFFD}"),
  ]
  .map(|(name, glyph)| (name.to_string(), glyph.to_string()));
  assert_eq!(named_tokens(&xml), expected, "{xml}");

  let ss = "\\documentclass{article}\\usepackage[ss]{cmll}\\begin{document}$A \\invamp B \\coh C$ \
            {\\boldmath$\\multimapinv$}\\end{document}";
  let (log, xml) = convert_with(ss, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  // the relation `\coh` heads the parsed formula
  let expected = [
    ("coh", "\u{2050}"),
    ("invamp", "\u{214B}"),
    ("multimapinv", "\u{27DC}"),
  ]
  .map(|(name, glyph)| (name.to_string(), glyph.to_string()));
  assert_eq!(named_tokens(&xml), expected, "{xml}");
}
