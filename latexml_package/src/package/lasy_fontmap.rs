//! LaTeX's `lasy` symbol font (latexsym.sty:59-69, ulasy.fd): the arrow heads smfart.cls and French layers set their
//! guillemets with, `\lhd` to `\sqsupset`. Perl ships no map, so `((` stood for « (math0406476, 2112.02721; ar5iv #166).
//! Reached by family (`\usefont{U}{lasy}`, `\DeclareMathAlphabet`, `\DeclareSymbolFont`) and by name (`\font\x=lasy10`)
//! through `FONT_FAMILY`, and as `U_lasy_fontmap` by `\DeclareMathSymbol` (u_fontmap.rs).
use crate::prelude::*;

/// The sixteen slots of lasy10.tfm, checked against pdflatex's picture of each.
pub fn lasy_table() -> Rc<[Option<char>]> {
  let mut map = [None; 128];
  #[rustfmt::skip]
  let glyphs = [
    (1, '\u{22B2}'), (2, '\u{22B4}'), (3, '\u{22B3}'), (4, '\u{22B5}'), // \lhd ⊲, \unlhd ⊴, \rhd ⊳, \unrhd ⊵
    (40, '\u{2039}'), (41, '\u{203A}'), (42, '\u{2303}'), (43, '\u{2304}'), // arrow heads ‹ › ⌃ ⌄
    (48, '\u{2127}'), (49, '\u{22C8}'), (50, '\u{25A1}'), (51, '\u{25C7}'), // \mho ℧, \Join ⋈, \Box □, \Diamond ◇
    (58, '\u{223C}'), (59, '\u{219D}'), // a wave ∼, \leadsto ↝
    (60, '\u{228F}'), (61, '\u{2290}'), // \sqsubset ⊏, \sqsupset ⊐
  ];
  for (slot, glyph) in glyphs {
    map[slot] = Some(glyph);
  }
  Rc::from(map)
}

LoadDefinitions!({
  DeclareFontMap!("lasy", lasy_table());
});
