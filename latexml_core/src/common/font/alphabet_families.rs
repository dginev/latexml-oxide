//! The NFSS families of the math alphabets that font packages and papers declare, by the letters they draw. Perl's
//! `%font_family` (Common/Font.pm:55-104) has none of them, so `\DeclareMathAlphabet{\mathbb}{U}{BOONDOX-ds}{m}{n}`
//! printed an upright R (2109.03678). mathalpha.sty:119-1097 declares most; papers name `rsfs`, `rsfso`, `calligra`,
//! `dsrom` and `dutchcal` themselves (0708.1113, 1605.04742, 2601.21065), or by `\font\tenscr=rsfs10` (1411.5748). A
//! family of an encoding with a glyph map needs no name here (`{OMS}{zplm}`: `\DeclareMathAlphabet`,
//! latex_constructs/sect08.rs).

use super::{Font, lookup_tex_font};

/// Blackboard letters.
const BLACKBOARD: &[&str] = &[
  "BOONDOX-ds",
  "DSSerif",
  "bboldx",
  "dsrom",
  "dsss",
  "esstixbb",
  "fplmbb",
  "hlcm",
  "libusbb",
  "mathpibb",
  "mmambb",
  "mtbb",
  "mthrb",
  "ncmbbk",
  "ncmbbr",
  "stix2bb",
  "stixbb",
  "stixonebb",
  "stixtwobb",
  "tx-math-of",
];

/// Calligraphic capitals.
const CALIGRAPHIC: &[&str] = &[
  "BOONDOX-cal",
  "BOONDOX-calo",
  "TXuprcal",
  "bickhamcal",
  "boondoxuprcal",
  "dutchcal",
  "esstixcal",
  "jkpsyd",
  "mathpical",
  "mmamcal",
  "mt2ms",
  "stix2cal",
  "stixcal",
  "stixfancy",
  "stixplain",
  "stixtwofancy",
  "stixtwoplain",
  "txcal",
  "urwchancal",
];

/// Script letters.
const SCRIPT: &[&str] = &[
  "BOONDOX-scr",
  "BOONDOX-scro",
  "bickhamscr",
  "boondoxuprs",
  "boondoxuprscr",
  "callig",
  "calligra",
  "dutchscr",
  "esstixscr",
  "mathpiscr",
  "mmamscr",
  "mt2msc",
  "rsfs",
  "rsfso",
  "stix2scr",
  "stixfancys",
  "stixplains",
  "stixscr",
  "stixtwofancys",
  "stixtwoplains",
  "txscr",
  "txuprscr",
  "urwchanscr",
];

/// Fraktur letters.
const FRAKTUR: &[&str] = &[
  "BOONDOX-frak",
  "esstixfrak",
  "hlcf",
  "mathpifrak",
  "mmamfrak",
  "mt2mf",
  "stix2frak",
  "stixfrak",
  "txfrak",
  "xmdeuf",
];

/// Each alphabet family with the abstract family of its letters.
pub(super) fn families() -> impl Iterator<Item = (&'static str, &'static str)> {
  [
    (BLACKBOARD, "blackboard"),
    (CALIGRAPHIC, "caligraphic"),
    (SCRIPT, "script"),
    (FRAKTUR, "fraktur"),
  ]
  .into_iter()
  .flat_map(|(families, letters)| families.iter().map(move |family| (*family, letters)))
}

/// The font a math alphabet is declared with. A code can name another font in another encoding: `futm` is Utopia's math
/// italic, `{U}{futm}` Fourier's blackboard (mathalpha.sty:194, ufutm.fd).
pub fn lookup_alphabet_font(encoding: &str, family: &str, series: &str, shape: &str) -> Font {
  let family = if (encoding, family) == ("U", "futm") {
    "bbm"
  } else {
    family
  };
  lookup_tex_font(family, series, shape)
}
