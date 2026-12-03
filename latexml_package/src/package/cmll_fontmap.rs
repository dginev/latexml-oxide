//! cmll's linear-logic symbol font (`\DeclareSymbolFont{llsymbols}{U}{cmllr}{m}{n}`, cmll.sty; `U/cmllss` and `U/eull`
//! under its `ss` and `euler` options draw the same 19 slots), served by `u_fontmap.rs` as the `U`-encoding family maps
//! `U_cmllr`, `U_cmllss`, `U_eull`. Perl ships none: every cmll symbol was U+FFFD with the font's Warning (issue 1136;
//! witnesses 2402.09138, 2401.14126). Each slot's character is the glyph cmllr10, cmllss10 and eullr10 draw
//! (llsymbols.mf, llcommon.mf; rendered): slots 8-11 are the text- and display-size `\bigwith` and `\biginvamp`, `&`
//! and ⅋ enlarged (charlist 8: 9, 10: 11). A glyph with no Unicode character stays U+FFFD with the font's Warning:
//! `\simbot`/`\simperp` (14, a stem on a tilde) and the negated multimaps `\nmultimap`, `\nmultimapinv`,
//! `\nmultimapboth` (16-18, a stroke through the stem).
use crate::prelude::*;

/// The cmllr table: slots 0-18, the rest of the font empty.
pub fn cmll_table() -> Rc<[Option<char>]> {
  let mut map = [None; 128];
  #[rustfmt::skip]
  let glyphs = [
    (0, '\u{214B}'), // \invamp, \parr ⅋
    (1, '\u{2193}'), // \shpos ↓
    (2, '\u{2191}'), // \shneg ↑
    (3, '\u{2195}'), // \shift ↕
    (4, '\u{2050}'), // \coh ⁐ (a frown over a smile; unicode-math's \closure)
    (5, '\u{2322}'), // \scoh ⌢
    (6, '\u{224D}'), // \incoh ≍ (a smile over a frown, \asymp's glyph)
    (7, '\u{2323}'), // \sincoh ⌣
    (8, '&'), (9, '&'), // \bigwith, its display size
    (10, '\u{214B}'), (11, '\u{214B}'), // \biginvamp, \bigparr, its display size ⅋
    (12, '\u{29DF}'), // \multimapboth ⧟
    (13, '\u{2AEB}'), // \Bot, \Perp ⫫
    (15, '\u{27DC}'), // \multimapinv ⟜
  ];
  for (slot, glyph) in glyphs {
    map[slot] = Some(glyph);
  }
  Rc::from(map)
}
