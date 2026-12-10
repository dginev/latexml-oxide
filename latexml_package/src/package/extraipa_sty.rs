//! extraipa.sty (tipa's extIPA diacritics, FUKUI Rei): the raw file, with its diacritics as Unicode combining marks.
//!
//! extraipa.sty sets each mark from a tipx-font slot (`\tipxloweraccent`, U/tipx has no Unicode map), a box of glyphs
//! (`\tipaLoweraccent{\hbox{…}}`) or two tipa accents stacked; read raw, `\spreadlips{s}` lost its mark, `\whistle{s}`
//! printed "s ꜛ" and `\partvoiceless{z}` its TeX code. Here each is the combining mark Unicode has for the extIPA
//! diacritic (the code points of xunicode.sty's TIPA table, :580-768; LaTeXML PR 2896's extraipa.sty.ltxml has the same
//! but for `\dottedtilde`, U+0303 U+0307 there, U+034B "nasal escape" here and in xunicode.sty:628), composed as the
//! kernel's `\accent` (t3enc_def.rs `tipa_accented`); the partial (de)voicing marks are the ring or wedge below between
//! the subscript parentheses U+208D, U+208E (`\partvoiceless{z}` ₍z̥₎). The raw file still loads tipx.sty, whose
//! commands stay. OXIDIZED_DESIGN_DIVERGENCES #781. Witness 1310.2513 (`\sliding{$g_4$}` in a formula).
use crate::{package::t3enc_def::tipa_accented, prelude::*};

/// extraipa.sty:20-61, :92-96: each diacritic, its marks (the lower one first) and its standalone glyph —
/// xunicode.sty's second code point where it is a spacing letter (:634, :644, :646), else the mark on a no-break space.
const EXTRAIPA_ACCENTS: [(&str, &str, &str); 13] = [
  ("\\spreadlips", "\u{034D}", "\u{00A0}\u{034D}"),
  ("\\overbridge", "\u{0346}", "\u{00A0}\u{0346}"),
  ("\\bibridge", "\u{032A}\u{0346}", "\u{00A0}\u{032A}\u{0346}"),
  ("\\subdoublebar", "\u{0333}", "\u{00A0}\u{0333}"),
  ("\\subdoublevert", "\u{0348}", "\u{00A0}\u{0348}"),
  ("\\subcorner", "\u{0349}", "\u{00A0}\u{0349}"),
  ("\\whistle", "\u{034E}", "\u{02F0}"),
  ("\\sliding", "\u{0362}", "\u{00A0}\u{0362}"),
  ("\\crtilde", "\u{034A}", "\u{00A0}\u{034A}"),
  ("\\dottedtilde", "\u{034B}", "\u{00A0}\u{034B}"),
  ("\\doubletilde", "\u{034C}", "\u{00A0}\u{034C}"),
  ("\\sublptr", "\u{0354}", "\u{02F1}"),
  ("\\subrptr", "\u{0355}", "\u{02F2}"),
];

/// extraipa.sty:64-90: the partial (de)voicing marks, the ring (voiceless) or wedge (voice) below with the parentheses
/// tipa draws below the letter — both, the opening one (`ini`) or the closing one (`fin`).
const EXTRAIPA_PARTVOICE: [(&str, &str, bool, bool); 6] = [
  ("\\partvoiceless", "\u{0325}", true, true),
  ("\\inipartvoiceless", "\u{0325}", true, false),
  ("\\finpartvoiceless", "\u{0325}", false, true),
  ("\\partvoice", "\u{032C}", true, true),
  ("\\inipartvoice", "\u{032C}", true, false),
  ("\\finpartvoice", "\u{032C}", false, true),
];

LoadDefinitions!({
  RequirePackage!("tipa");
  InputDefinitions!("extraipa", extension => Some("sty".into()), noltxml => true);
  for (cs, marks, standalone) in EXTRAIPA_ACCENTS {
    DefMacro!(T_CS!(cs), "{}", sub[(letter)] {
      tipa_accented(T_CS!(cs), marks, standalone, &[], letter.unlist(), &[])
    }, protected => true);
  }
  for (cs, mark, open, close) in EXTRAIPA_PARTVOICE {
    // Unicode's combining parentheses below (U+1ABD, U+1AC1, U+1AC2) are missing from most fonts.
    let open: &[Token] = if open { &[T_OTHER!("\u{208D}")] } else { &[] };
    let close: &[Token] = if close { &[T_OTHER!("\u{208E}")] } else { &[] };
    let (open, close, standalone) = (open.to_vec(), close.to_vec(), s!("\u{00A0}{mark}"));
    DefMacro!(T_CS!(cs), "{}", sub[(letter)] {
      tipa_accented(T_CS!(cs), mark, &standalone, &open, letter.unlist(), &close)
    }, protected => true);
  }
});
