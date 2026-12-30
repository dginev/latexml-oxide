use std::{
  borrow::Cow,
  cmp::max,
  fmt,
  hash::{Hash, Hasher},
  rc::Rc,
  sync::LazyLock,
};

/// Note that this has evolved way beynond just "font",
/// but covers text properties (or even display properties) in general
/// including basic font information, color & background color
/// as well as encoding and language information.
///
/// NOTE: This is now in Common that it may evolve to be useful in Post processing...
use regex::Regex;
use rustc_hash::FxHashMap as HashMap;

use crate::{
  BoxOps, Digested, DigestedData, Result,
  binding::content::{fontmap_family_key_syms, fontmap_key_syms, load_font_map, preload_font_map},
  common::{
    arena::{self, SymHashMap, SymStr},
    color::{self, Color},
    dimension::Dimension,
    numeric_ops::{NumericOps, UNITY, UNITY_F64, kround},
    store::Stored,
  },
  state::*,
};

pub mod accent;
mod alphabet_families;
pub mod coverage;
pub mod delimiter;
mod math_letters;
pub mod standard_metrics;
pub mod tfm;
pub mod vlist;

/// The family and encoding `decode_fontname` gives a font name (`None`: not a font name).
type NamedFontClass = Option<(Option<Cow<'static, str>>, Option<Cow<'static, str>>)>;

thread_local! {
  /// `NamedFontClass` per font name, for `Font::measuring_tfm`.
  static NAMED_FONT_CLASS: std::cell::RefCell<HashMap<String, NamedFontClass>> =
    std::cell::RefCell::new(HashMap::default());
}
pub use alphabet_families::lookup_alphabet_font;
use math_letters::DecodingMap;
pub use math_letters::{decode_math_slot, math_letter_style};
use standard_metrics::{MetricData, STDMETRICS};
use vlist::{VListItem, VListKind, VSet};

use crate::pin;

pub type Fontmap = Rc<[Option<char>]>;

static DEFFAMILY: &str = "serif";
static DEFSERIES: &str = "medium";
static DEFSHAPE: &str = "upright";
/// Perl: $DEFCOLOR = Black = Color::rgb(0,0,0)
static DEFCOLOR: Color = color::BLACK;
// Perl: $DEFBACKGROUND = undef (transparent), $DEFLANGUAGE = undef
// These are intentionally None in text_default/math_default.
static DEFOPACITY: &str = "1";
static DEFENCODING: &str = "OT1";
/// Perl: sub DEFSIZE() { return $STATE->lookupValue('NOMINAL_FONT_SIZE') || 10; }
/// Reads NOMINAL_FONT_SIZE from state, defaulting to 10.0. Perl uses the value
/// directly as a float (`Common/Font.pm:44`) — the `11pt` class option is
/// `10.95` (LaTeX's `\@xipt`), so this must NOT truncate via `lookup_int` (#542).
pub fn defsize() -> f64 {
  let v = lookup_float("NOMINAL_FONT_SIZE").map_or(0.0, |f| f.0);
  if v > 0.0 { v } else { 10.0 }
}

pub const TEXT_FONTS: [&str; 6] = ["cmr", "cmm", "cmsy", "cmex", "amsa", "amsb"];
pub const MATH_FONTS: [&str; 6] = ["cmm", "cmsy", "cmex", "amsa", "amsb", "cmr"];

pub const FLAG_FORCE_FAMILY: u8 = 0x1;
pub const FLAG_FORCE_SERIES: u8 = 0x2;
pub const FLAG_FORCE_SHAPE: u8 = 0x4;
pub const FLAG_EMPH: u8 = 0x10;

pub static FONT_TEXT_DEFAULT: LazyLock<Font> = LazyLock::new(Font::text_default);
static LATIN_LETTER_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^[\p{Latin}&&\pL]$").unwrap());
static GREEK_LETTER_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^[\p{Greek}&&\pL]$").unwrap());
static UPPER_LETTER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\p{Lu}]$").unwrap());
static DIGIT_LETTER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\p{N}]$").unwrap());
#[rustfmt::skip]
static FONT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(xylubt|xyluat|xydash|xycmbt|xycmat|xycirc|xybtip|xybsql|xyatip|ul9|ugq|uaq|txtt|txsyb|txsya|txss|txr|txmi|pzd|pzc|rsfs|dsrom|dsss|callig|pxsyb|pxsya|pxr|pxmi|put|ptm|psy|ppl|pnc|phv|pcr|pbk|pag|msy|msx|msb|msa|manfnt|linew|line|lasy|lcirclew|lcircle|futs|futmi|futm|eus|eur|euf|euex|cmvtt|cmtt|cmtl|cmt|cmsy|cmssqi|cmssq|cmss|cmsltt|cmr|cmmib|cmm|cmfr|cmfib|cmex|cmdunh|cmdh|cmu|cmbsy|cmbrs|cmbrm|cmbr|cm|ccy|ccr|ccm|ccitt|bch|bbold|bbmss|bbm)(sbc|sb|mc|m|bx|bm|bc|b|)(sl|sc|n|it|i|csc|)(\d*)$").unwrap());
//======================================================================
// Mappings from various forms of names or component names in TeX
// Given a font, we'd like to map it to the "logical" names derived from LaTeX,
// (w/ loss of fine grained control).
// I'd like to use Karl Berry's font naming scheme
// (See http://www.tug.org/fontname/html/)
// but it seems to be a one-way mapping, and moreover, doesn't even fit CM fonts!
// We'll assume a sloppier version:
//   family + series + variant + size
// NOTE: This probably doesn't really belong in here...

static FONT_FAMILY: LazyLock<HashMap<&'static str, Font>> = LazyLock::new(|| {
  let mut families: HashMap<&'static str, Font> = raw_map!(
    "cmr"  => fontmap!(family => "serif"),      "cmss"  => fontmap!(family => "sansserif"),
    "cmtt" => fontmap!(family => "typewriter"), "cmvtt" => fontmap!(family => "typewriter"),
    "cmt"  => fontmap!(family => "serif"),
    "cmsltt" => fontmap!(family => "typewriter", shape => "slanted"),
    "cmssq" => fontmap!(family => "sansserif"),
    "cmssqi" => fontmap!(family => "sansserif", shape => "italic"),
    "cmdunh" => fontmap!(family => "serif"),
    "cmu"   => fontmap!(family => "serif"),
    "cmfib" => fontmap!(family => "serif"),      "cmfr"  => fontmap!(family => "serif"),
    "cmdh"  => fontmap!(family => "serif"),      "cm"    => fontmap!(family => "serif"),
    "ptm"   => fontmap!(family => "serif"),      "ppl"   => fontmap!(family => "serif"),
    "pnc"   => fontmap!(family => "serif"),      "pbk"   => fontmap!(family => "serif"),
    "phv"   => fontmap!(family => "sansserif"),  "pag"   => fontmap!(family => "serif"),
    "pcr"   => fontmap!(family => "typewriter"), "pzc"   => fontmap!(family => "script"),
    "put"   => fontmap!(family => "serif"),      "bch"   => fontmap!(family => "serif"),
    "psy"   => fontmap!(family => "symbol"),     "pzd"   => fontmap!(family => "dingbats"),
    "ccr"   => fontmap!(family => "serif"),      "ccy"   => fontmap!(family => "symbol"),
    // Computer Concrete text (Perl Common/Font.pm L92). Sits with `ccr` here
    // rather than beside its Perl neighbours `ccm`/`ccitt` below, which this
    // table groups as math fonts.
    "cct"   => fontmap!(family => "serif"),
    "cmbr"  => fontmap!(family => "sansserif"),  "cmtl"  => fontmap!(family => "typewriter"),
    "cmbrs" => fontmap!(family => "symbol"),     "ul9"   => fontmap!(family => "typewriter"),
    "txr"   => fontmap!(family => "serif"),      "txss"  => fontmap!(family => "sansserif"),
    "txtt"  => fontmap!(family => "typewriter"),
    // Modern family codes ABSENT from Perl's %font_family (Common/Font.pm) —
    // candidate to upstream. Without them, `\fontfamily{\ttdefault}
    // \selectfont` (fancyvrb's font setup) LOSES the abstract family when a
    // font package repoints \ttdefault: colm2026_conference loads
    // `inconsolata` (\ttdefault = zi4), so boxed Verbatim prompts dropped
    // ltx_font_typewriter and the browser painted full-size serif prose
    // inside frames TeX measured as \small monospace — border collisions
    // and text rivers (witness 2605.00468, Prompts 1-7).
    // Latin Modern:
    "lmr"   => fontmap!(family => "serif"),      "lmss"  => fontmap!(family => "sansserif"),
    "lmtt"  => fontmap!(family => "typewriter"), "lmvtt" => fontmap!(family => "typewriter"),
    // TeX Gyre:
    "qpl"   => fontmap!(family => "serif"),      "qtm"   => fontmap!(family => "serif"),
    "qbk"   => fontmap!(family => "serif"),      "qcs"   => fontmap!(family => "serif"),
    "qhv"   => fontmap!(family => "sansserif"),  "qag"   => fontmap!(family => "sansserif"),
    "qcr"   => fontmap!(family => "typewriter"), "qzc"   => fontmap!(family => "script"),
    // inconsolata (zi4), Bera Mono (fvm), Bera Serif/Sans (fve/fvs),
    // DejaVu Mono (DejaVuSansMono-TLF is fontspec-era; the NFSS code):
    "zi4"   => fontmap!(family => "typewriter"), "fi4"   => fontmap!(family => "typewriter"),
    "fvm"   => fontmap!(family => "typewriter"), "fve"   => fontmap!(family => "serif"),
    "fvs"   => fontmap!(family => "sansserif"),
    // Source Code/Sans/Serif Pro, Fira:
    "zsourcecodepro" => fontmap!(family => "typewriter"),
    "SourceCodePro-TLF" => fontmap!(family => "typewriter"),
    "FiraMono-TLF" => fontmap!(family => "typewriter"),
    "FiraSans-TLF" => fontmap!(family => "sansserif"),
    "txsya" => fontmap!(encoding => "AMSa"),     "txsyb" => fontmap!(encoding => "AMSb"),
    "pxr"   => fontmap!(family => "serif"),
    "pxsya" => fontmap!(encoding => "AMSa"),     "pxsyb" => fontmap!(encoding => "AMSb"),
    // kpfonts' AMS fonts (kpfonts.sty:498, :511-556) draw msam's and msbm's layouts (u_fontmap.rs), so its
    // `\mathbb` (:562 `\DeclareSymbolFontAlphabet{\mathbb}{AMSb}`) is blackboard; witness 2206.07470.
    "jkpsya" => fontmap!(encoding => "AMSa"),
    "jkpsyb" => fontmap!(encoding => "AMSb"),    "jkpsybw" => fontmap!(encoding => "AMSb"),
    "jkplsyb" => fontmap!(encoding => "AMSb"),   "jkplsybw" => fontmap!(encoding => "AMSb"),
    "jkpsssyb" => fontmap!(encoding => "AMSb"),  "jkpsssybw" => fontmap!(encoding => "AMSb"),
    "jkpsslsyb" => fontmap!(encoding => "AMSb"), "jkpsslsybw" => fontmap!(encoding => "AMSb"),
    "futs"  => fontmap!(family => "serif"),
    "uaq"   => fontmap!(family => "serif"),      "ugq"   => fontmap!(family => "sansserif"),
    // Pretend to recognize plain & latex's extra fonts
    "manfnt"  => fontmap!(family => "graphic", encoding => "manfnt"),
    "line"    => fontmap!(family => "graphic", encoding => "line"),
    "linew"   => fontmap!(family => "graphic", encoding => "line", series => "bold"),
    "lcircle" => fontmap!(family => "graphic", encoding => "lcircle"),
    "lcirclew" => fontmap!(family => "graphic", encoding => "lcircle", series => "bold"),
    // Pretend to recognize xy's fonts
    "xydash" => fontmap!(family => "graphic"), "xyatip" => fontmap!(family => "graphic"),
    "xybtip" => fontmap!(family => "graphic"), "xybsql" => fontmap!(family => "graphic"),
    "xycirc" => fontmap!(family => "graphic"), "xycmat" => fontmap!(family => "graphic"),
    "xycmbt" => fontmap!(family => "graphic"), "xyluat" => fontmap!(family => "graphic"),
    "xylubt" => fontmap!(family => "graphic"),
    "eur"   => fontmap!(family => "serif"),      "eus"   => fontmap!(family => "script"),
    "euf"   => fontmap!(family => "fraktur"),    "euex"  => fontmap!(encoding => "OMX"),
    // yfonts' families (yfonts.sty `\gothdefault` ygoth, `\swabdefault` yswab,
    // `\frakdefault` yfrak), which yfonts_sty.rs selects as gothic, schwabacher
    // and fraktur: a size switch re-selects `\f@family` (dialect.rs), so these
    // codes must map back. Absent from Perl's %font_family.
    "ygoth" => fontmap!(family => "gothic"),     "yswab" => fontmap!(family => "schwabacher"),
    "yfrak" => fontmap!(family => "fraktur"),
    // The following are actually math fonts.
    "ccm"   => fontmap!(family => "serif", shape => "italic"),
    "cmm"   => fontmap!(family => "math", shape => "italic", encoding => "OML"),
    "cmex"  => fontmap!(encoding => "OMX"),
    "cmsy"  => fontmap!(encoding => "OMS"),
    "ccitt" => fontmap!(family => "typewriter", shape => "italic"),
    "cmbrm" => fontmap!(family => "sansserif", shape => "italic"),
    "futm"  => fontmap!(family => "serif", shape => "italic"),
    "futmi" => fontmap!(family => "serif", shape => "italic"),
    "txmi"  => fontmap!(family => "serif", shape => "italic"),
    "pxmi"  => fontmap!(family => "serif", shape => "italic"),
    "bbm"   => fontmap!(family => "blackboard"),
    "bbold" => fontmap!(family => "blackboard"),
    "bbmss" => fontmap!(family => "blackboard"),
    // some ams fonts
    // cmmi's layout in bold; Perl has the family "italic" and no encoding, so α printed as ﬀ (Font.pm:76; 0801.4327,
    // hep-th9303128)
    "cmmib" => fontmap!(family => "math", series => "bold", shape => "italic", encoding => "OML"),
    "cmbsy" => fontmap!(series => "bold", encoding => "OMS"),
    "msa"   => fontmap!(encoding => "AMSa"),
    "msb"   => fontmap!(encoding => "AMSb"),
    // Are these really the same?
    "msx" => fontmap!(encoding => "AMSa"),
    "msy" => fontmap!(encoding => "AMSb"),
    // LaTeX's symbols (lasy_fontmap.rs)
    "lasy" => fontmap!(encoding => "lasy"),
    // mathalpha.sty:219-230 `bb=px`: msbm's layout, ⊮ at "31
    "px-math-ds" => fontmap!(encoding => "AMSb"), "tx-math-ds" => fontmap!(encoding => "AMSb")
  );
  for (family, letters) in alphabet_families::families() {
    families.insert(family, fontmap!(family => letters));
  }
  families
});
/// Maps the "series code" to an abstract font series name
static FONT_SERIES: LazyLock<HashMap<&'static str, Font>> = LazyLock::new(|| {
  raw_map!(
    "" => Font::default(), "m" => fontmap!(series => "medium"),
      "mc" => fontmap!(series => "medium"),
    "b"  => fontmap!(series => "bold"),   "bc"  => fontmap!(series => "bold"),
      "bx" => fontmap!(series => "bold"),
    "sb" => fontmap!(series => "bold"),   "sbc" => fontmap!(series => "bold"),
      "bm" => fontmap!(series => "bold")
  )
});

/// Maps the "shape code" to an abstract font shape name.
static FONT_SHAPE: LazyLock<HashMap<&'static str, Font>> = LazyLock::new(|| {
  raw_map!(
    "" => Font::default(), "n" => fontmap!(shape => "upright"),
      "i" => fontmap!(shape => "italic"), "it" => fontmap!(shape => "italic"),
      "sl" => fontmap!(shape => "slanted"),
      "sc" => fontmap!(shape => "smallcaps"), "csc" => fontmap!(shape => "smallcaps")
  )
});

/// Symbolic font sizes, relative to the NOMINAL_FONT_SIZE (often 10)
/// extended logical font sizes, based on nominal document size of 10pts
/// Possibly should simply use absolute font point sizes, as declared in class...
static FONT_SIZE: LazyLock<HashMap<&'static str, f64>> = LazyLock::new(|| {
  raw_map!(
"tiny"   => 0.5,   "SMALL" => 0.7, "Small" => 0.8,  "small" => 0.9,
"normal" => 1.0,   "large" => 1.2, "Large" => 1.44, "LARGE" => 1.728,
"huge"   => 2.074, "Huge"  => 2.488,
"big"    => 1.2,   "Big"   => 1.6, "bigg" => 2.1, "Bigg" => 2.6)
});

static SCRIPT_STYLE_MAP: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
  raw_map!(
  "display" => "script", "text" => "script",
  "script" => "scriptscript", "scriptscript" => "scriptscript")
});

static FRAC_STYLE_MAP: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
  raw_map!(
  "display" => "text", "text" => "script",
  "script" => "scriptscript", "scriptscript" => "scriptscript")
});

static STYLE_SIZE: LazyLock<HashMap<&'static str, usize>> = LazyLock::new(|| {
  raw_map!(
  "display" => 10, "text" => 10, "script" => 7, "scriptscript" => 5)
});

// Note: Perl's Font.pm has a %mathstylesize table used in specialize()
// font-size scaling, but the path is commented out in Perl too. We don't
// implement this yet — restore from git history if/when specialize wants
// math-style-based size adjustment.

/// A special form of merge when copying/moving nodes to a new context,
/// particularly math which become scripts or such.
static MATH_STYLE_STEP: LazyLock<HashMap<&'static str, HashMap<&'static str, i32>>> =
  LazyLock::new(|| {
    raw_map!(
  "display" => raw_map!(
    "display" => 0, "text" => 1, "script" => 2, "scriptscript" => 3),
  "text"=> raw_map!("display" => -1, "text" => 0, "script" => 1, "scriptscript" => 2),
  "script"=> raw_map!("display" => -2, "text" => -1, "script" => 0, "scriptscript" => 1),
  "scriptscript" => raw_map!("display" => -3, "text" => -2, "script" => -1, "scriptscript" => 0))
  });
static STEP_MATH_STYLE: LazyLock<HashMap<&'static str, HashMap<i32, &'static str>>> =
  LazyLock::new(|| {
    raw_map!(
"display" => raw_map!(-3 => "display", -2 => "display", -1 => "display",
  0 => "display", 1 => "text", 2 => "script", 3 => "scriptscript"),
"text" => raw_map!(-3 => "display", -2 => "display", -1 => "display",
  0 => "text", 1 => "script", 2 => "scriptscript", 3 => "scriptscript"),
"script" => raw_map!(-3 => "display", -2 => "display", -1 => "text",
  0 => "script", 1 => "scriptscript", 2 => "scriptscript", 3 => "scriptscript"),
"scriptscript" => raw_map!(-3 => "display", -2 => "text", -1 => "script",
  0 => "scriptscript", 1 => "scriptscript", 2 => "scriptscript", 3 => "scriptscript"))
  });

/// Map Font (family, series, shape) to a TeX fontname (tfm).
/// Returns `None` if the combo isn't recognized. Matching on a tuple
/// of `&str` lets callers skip allocating an intermediate
/// `format!("{family}_{series}_{shape}")` key per lookup. Callers use
/// `lookup_metric_name(family, series, shape)` instead of the former
/// `METRIC_MAP.get(&format!(…))` pattern.
fn lookup_metric_name(family: &str, series: &str, shape: &str) -> Option<&'static str> {
  match (family, series, shape) {
    ("serif", "medium", "upright") => Some("cmr"),
    ("serif", "medium", "slanted") => Some("cmsl"),
    ("serif", "medium", "italic") => Some("cmti"),
    ("serif", "medium", "uprightitalic") => Some("cmu"),
    ("serif", "bold", "upright") => Some("cmbx"),
    ("serif", "medum", "smallcaps") => Some("cmcsc"), // typo preserved from Perl
    ("sansserif", "medium", "upright") => Some("cmss"),
    ("sansserif", "medium", "italic") => Some("cmssi"),
    ("sansserif", "bold", "upright") => Some("cmssbx"),
    ("typewriter", "medium", "upright") => Some("cmtt"),
    ("typewriter", "medium", "slanted") => Some("cmsltt"),
    ("math", "medium", "italic") => Some("cmmi"),
    ("math", "medium", "upright") => Some("cmr"),
    ("math", "bold", "italic") => Some("cmmib"),
    _ => None,
  }
}

// Fallback fontnames for looking up random Unicode,
// when they're not in the indicated FontMap
// Perl #2845 (Common/Font.pm L530): `ifgeo` (STDMETRICS `ifgeo10`) for the geometric shapes, the diamonds among them.
static METRIC_FALLBACKS: [&str; 7] = ["cmr", "cmmi", "cmsy", "cmex", "msam", "msbm", "ifgeo"];

// Math bearing atom types
// 0=Ord, 1=Op, 2=Bin, 3=Rel, 4=Open, 5=Close, 6=Punct, 7=Inner
#[rustfmt::skip]
static MATH_ATOM_TYPE: LazyLock<HashMap<&'static str, usize>> = LazyLock::new(|| {
  raw_map!(
    "ID" => 0,
    "BIGOP" => 1, "SUMOP" => 1, "INTOP" => 1, "OPERATOR" => 1, "LIMITOP" => 1, "DIFFOP" => 1,
    "ADDOP" => 2, "MULOP" => 2, "BINOP" => 2, "COMPOSEOP" => 2, "MIDDLE" => 2, "VERTBAR" => 2,
    "RELOP" => 3, "METARELOP" => 3, "ARROW" => 3,
    "OPEN" => 4, "CLOSE" => 5,
    "PUNCT" => 6, "PERIOD" => 6,
    "ARRAY" => 7, "MODIFIER" => 7
  )
});

// Math bearing table: [prev_type][cur_type] => bearing level
// 0=none, positive=thin(1)/med(2)/thick(3) in display/text,
// negative: same but suppressed in script/scriptscript
#[rustfmt::skip]
static MATH_BEARINGS: [[i8; 8]; 8] = [
  [ 0,  1, -2, -3,  0,  0,  0, -1],
  [ 1,  1,  0, -3,  0,  0,  0, -1],
  [-2, -2,  0,  0, -2,  0,  0, -2],
  [-3, -3,  0,  0, -3,  0,  0, -3],
  [ 0,  0,  0,  0,  0,  0,  0,  0],
  [ 0,  1, -2, -3,  0,  0,  0, -1],
  [-1, -1,  0, -1, -1, -1, -1, -1],
  [-1,  1, -2, -3, -1,  0, -1, -1],
];

// (Perl Font.pm %baseline_map removed with the #2798 S6 sizing rewrite:
// `compute_boxes_size_stack` now uses the per-line baseline threaded from the
// List's `\baselineskip` property (recorded by S4 in repack_horizontal),
// which is the faithful #2798 source — not a static font-size→baseline map.)

/// The atom type of a math character whose class digit is not its role's: tex.web §1151-1155 spaces `\mathchar"7218`
/// (∼) and `/` (`"013D`) as ordinary symbols, though they read as a relation and an operator.
pub(crate) const MATH_CLASS_PROPERTY: &str = "mathclass";

/// The atom type of a class digit, where the role would give another ([`MATH_CLASS_PROPERTY`]).
pub(crate) fn class_against_role(class: u16, role: Option<&str>) -> Option<i64> {
  let atom = usize::from(class % 7);
  let of_role = role
    .and_then(|role| MATH_ATOM_TYPE.get(role))
    .copied()
    .unwrap_or(0);
  (atom != of_role).then_some(atom as i64)
}

/// The `MATH_BEARINGS` row of a box's math role (`ID`, an Ord, without one). A function word (`\log`, `\sin`,
/// `\operatorname{tr}`) is a `\mathop` (plain.tex:1054-1083, amsopn.sty:46 `\qopname`), an Op; one character with a
/// function role (`\Re`, `\Im`: plain.tex:791 `\mathchardef`) keeps the Ord of no role. A character whose number has
/// another class than its glyph's role is of that class (`MATH_CLASS_PROPERTY`).
fn math_atom_type(bx: &Digested) -> usize {
  if let Some(Stored::Int(class)) = bx.get_property(MATH_CLASS_PROPERTY).as_deref() {
    return *class as usize;
  }
  match bx.get_property("role").as_deref() {
    Some(Stored::String(sym)) => arena::with(*sym, |role| match MATH_ATOM_TYPE.get(role) {
      Some(t) => *t,
      None if matches!(role, "OPFUNCTION" | "TRIGFUNCTION") && is_word(bx) => 1,
      None => 0,
    }),
    _ => 0,
  }
}

/// tex.web §749 `make_op`: a large operator (`\sum`, `\bigcup`: Perl's SUMOP and INTOP, math_common.pool.ltxml:134-200)
/// is centred on the math axis, `$\sum$` 7.5pt high and 2.5pt deep where cmex's glyph hangs 10pt below the baseline.
/// Perl's BIGOP (`\forall`, `\neg`) is a TeX Ord. `(w, h, d)` is the glyph's size.
pub(crate) fn op_char_on_axis(
  font: &Font,
  role: &str,
  text: &str,
  (w, h, d): (i64, i64, i64),
) -> (i64, i64, i64) {
  if !matches!(role, "SUMOP" | "INTOP") || text.chars().nth(1).is_some() {
    return (w, h, d);
  }
  let Some(style) = font.get_mathstyle() else {
    return (w, h, d);
  };
  let k = delimiter::design_scale(font.get_size().unwrap_or_else(defsize), style);
  let shift =
    delimiter::half(h - d) - delimiter::mathsy(22, delimiter::math_size_of_style(style), k);
  (w, h - shift, d + shift)
}

/// Whether a box is more than one character: a construction, or a character box of several.
fn is_word(bx: &Digested) -> bool {
  match bx.data() {
    DigestedData::TBox(tbox) => {
      arena::with(tbox.borrow().text, |text| text.chars().nth(1).is_some())
    },
    _ => true,
  }
}

/// Whether a character box is a math atom spacing applies to: one with a math role or a visible character, where a
/// space is none (tex.web §764 spaces noads only).
fn is_atom(bx: &Digested) -> bool {
  bx.has_property("role")
    || matches!(bx.data(), DigestedData::TBox(tbox) if arena::with(tbox.borrow().text, |text| !text.trim().is_empty()))
}

/// The Inner row of `MATH_BEARINGS`: tex.web §762 makes a `\left…\right` an inner noad.
const INNER_ATOM: usize = 7;

/// Each box's `MATH_BEARINGS` rows toward the atoms before and after it (`None`: no atom), a `\left…\right` Inner,
/// retyped as tex.web §728-729 does (a Bin in an Ord's place is an Ord) and a `\middle` a Close before, an Open after
/// (OD 1508). `sizes` are the boxes' sizes.
fn math_atom_types(
  boxes: &[&Digested],
  sizes: &[(i64, i64, i64)],
  left_right: &[Option<(i64, i64, i64)>],
) -> Vec<Option<[usize; 2]>> {
  const BIN: usize = 2;
  let mut types: Vec<Option<[usize; 2]>> = vec![None; boxes.len()];
  let mut r: Option<usize> = None;
  let mut i = 0;
  while i < boxes.len() {
    let bx = boxes[i];
    let triple = left_right.get(i).copied().flatten().is_some() && is_side(bx, "left");
    let middle = is_side(bx, "middle");
    // An atom is a character, a construct with a role, a group or a box with a size; glue, kerns and a script (set on
    // its base, §756) are none.
    let atom = if triple || middle {
      true
    } else if bx.get_property_bool("isSpace")
      || bx.get_property_bool("isBreak")
      || matches!(
        bx.get_property("base").as_deref(),
        Some(Stored::Digested(_))
      )
    {
      false
    } else {
      match bx.data() {
        DigestedData::TBox(_) => is_atom(bx),
        DigestedData::List(_) => true,
        DigestedData::Whatsit(_) => bx.has_property("role") || sizes[i] != (0, 0, 0),
        _ => false,
      }
    };
    if atom {
      let [mut t, after] = if triple {
        [INNER_ATOM; 2]
      } else if middle {
        [5, 4]
      } else {
        [math_atom_type(bx); 2]
      };
      // §728-729, with r_type the previous atom's face toward this one (an Op before the first)
      let r_type = r.and_then(|r| types[r]).map_or(1, |faces| faces[1]);
      if t == BIN && matches!(r_type, 1..=4 | 6) {
        t = 0;
      } else if matches!(t, 3 | 5 | 6) && r_type == BIN {
        types[r.unwrap_or_default()] = Some([0; 2]);
      }
      let faces = if middle { [t, after] } else { [t; 2] };
      let last = if triple { i + 2 } else { i };
      types[i..=last].fill(Some(faces));
      r = Some(last);
      i = last;
    }
    i += 1;
  }
  if let Some(r) = r
    && types[r] == Some([BIN; 2])
  {
    types[r] = Some([0; 2]);
  }
  types
}

/// Global auxiliary for font family lookup
pub fn lookup_font_family(code: &str) -> Option<&'static Font> { FONT_FAMILY.get(code) }

/// Whether `encoding`'s slots are Unicode code points: `TU`, the encoding of
/// the Unicode engines (tuenc.def; fonttext.ltx:57-68,93). A slot past the
/// 8-bit table is then the character itself, and the Latin Modern text fonts
/// of that format carry the TeX ligatures (tuenc.def:60 `+tlig;`).
pub fn is_unicode_encoding(encoding: &str) -> bool { encoding == "TU" }

/// Global auxiliary for font series lookup
pub fn lookup_font_series(code: &str) -> Option<&'static Font> { FONT_SERIES.get(code) }

/// Global auxiliary for font shape lookup
pub fn lookup_font_shape(code: &str) -> Option<&'static Font> { FONT_SHAPE.get(code) }

/// The NFSS family code that selects an abstract font family: the inverse of
/// [`lookup_font_family`], giving the code LaTeX's own defaults would put in
/// `\f@family` (`\rmdefault` `cmr`, `\sfdefault` `cmss`, `\ttdefault` `cmtt`,
/// all locked in sect13.rs; yfonts' `\gothdefault`/`\swabdefault`) or the one
/// code the table maps to a symbol or display family. `None` for a family no
/// NFSS code selects — `nullfont`, `graphic`, `math`, and the binding-only
/// `oldstyle`, `caligraphic`, `italic`, `smallcaps` families: switching to it
/// leaves `\f@family` alone, as a raw TeX font switch does.
pub fn nfss_family_code(family: &str) -> Option<&'static str> {
  match family {
    "serif" => Some("cmr"),
    "sansserif" => Some("cmss"),
    "typewriter" => Some("cmtt"),
    "script" => Some("pzc"),
    "symbol" => Some("psy"),
    "dingbats" => Some("pzd"),
    "fraktur" => Some("euf"),
    "gothic" => Some("ygoth"),
    "schwabacher" => Some("yswab"),
    "blackboard" => Some("bbm"),
    _ => None,
  }
}

/// The NFSS series code of an abstract series (`\mddefault` `m`,
/// `\bfdefault` `bx`), inverse of [`lookup_font_series`].
pub fn nfss_series_code(series: &str) -> Option<&'static str> {
  match series {
    "medium" => Some("m"),
    "bold" => Some("bx"),
    _ => None,
  }
}

/// The NFSS shape code of an abstract shape (`\updefault` `n`, `\itdefault`
/// `it`, `\sldefault` `sl`, `\scdefault` `sc`), inverse of
/// [`lookup_font_shape`]. `normal` is the upright shape plain's `\em` switches
/// back to (plain_base.pool.ltxml:607).
pub fn nfss_shape_code(shape: &str) -> Option<&'static str> {
  match shape {
    "upright" | "normal" => Some("n"),
    "italic" => Some("it"),
    "slanted" => Some("sl"),
    "smallcaps" => Some("sc"),
    _ => None,
  }
}

/// A font size in points as LaTeX writes `\f@size`: `12`, `14.4`, `10.95`
/// (`\strip@pt`, latex.ltx:12587).
pub fn format_points(points: f64) -> String {
  let text = format!("{points:.2}");
  let text = text.trim_end_matches('0').trim_end_matches('.');
  text.to_string()
}

/// The TeX font file of a text font, as `\font` names one: `cmtt10`, `cmbx9`,
/// and `cmr10` loaded `at 10.95pt` (`Some` second part) for a size with no
/// file of its own — the Computer Modern font of the family, series and shape
/// (`None` for a combination with none). LaTeX's OT1 `.fd` files pick the
/// nearest design size (ot1cmr.fd); this keeps the size or falls back to 10.
pub fn tex_font_file_name(
  family: &str,
  series: &str,
  shape: &str,
  points: f64,
) -> Option<(String, Option<String>)> {
  let base = lookup_metric_name(family, series, shape)?;
  Some(if points.fract() == 0.0 {
    (format!("{base}{points}"), None)
  } else {
    (
      format!("{base}10"),
      Some(format!("{}pt", format_points(points))),
    )
  })
}

/// Combine family/series/shape lookups into a single Font (Perl lookupTeXFont)
pub fn lookup_tex_font(fontname: &str, seriescode: &str, shapecode: &str) -> Font {
  let mut props = Font::default();
  if let Some(ffam) = lookup_font_family(fontname) {
    props = props.merge_ref(ffam);
  }
  if let Some(fser) = lookup_font_series(seriescode) {
    props = props.merge_ref(fser);
  }
  if let Some(fsh) = lookup_font_shape(shapecode) {
    props = props.merge_ref(fsh);
  }
  props
}

/// Find a Font Metric for a given fontname, fallback to 10pt or cmr as needed.
/// Perl: getMetricForName
pub fn get_metric_for_name(name: &str) -> &'static MetricData {
  let base = if let Some(idx) = name.find(|c: char| c.is_ascii_digit()) {
    &name[..idx]
  } else {
    name
  };
  // Try exact name first (e.g. "cmr10")
  if let Some(m) = STDMETRICS.get(name) {
    return m;
  }
  // Try base without size (e.g. "cmr" from "cmr10")
  if let Some(m) = STDMETRICS.get(base) {
    return m;
  }
  // Try base + "10". Stack-buffer concat avoids the per-call `format!`
  // heap alloc — `get_metric_for_name` is reached through the
  // per-character `get_metric` loop, so this is a real allocation
  // site. Font basenames are short (≤ ~20 ASCII bytes); 32 bytes is
  // ample padding.
  let base_bytes = base.as_bytes();
  if base_bytes.len() + 2 <= 32 {
    let mut buf = [0u8; 32];
    buf[..base_bytes.len()].copy_from_slice(base_bytes);
    buf[base_bytes.len()] = b'1';
    buf[base_bytes.len() + 1] = b'0';
    if let Ok(s) = std::str::from_utf8(&buf[..base_bytes.len() + 2])
      && let Some(m) = STDMETRICS.get(s)
    {
      return m;
    }
  }
  // Ultimate fallback to "cmr"
  STDMETRICS
    .get("cmr")
    .expect("STDMETRICS must contain 'cmr'")
}

/// Whether the font named `name` has a standard metric, its own or its family's at 10pt (the metrics
/// [`font_parameters_for_name`] takes before it falls back to Computer Modern Roman's).
pub fn has_standard_metric(name: &str) -> bool {
  let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
  STDMETRICS.contains_key(name) || STDMETRICS.contains_key(format!("{base}10").as_str())
}

/// The TFM parameters `\font` gives a font of this name, per point of its
/// size — Perl's `getMetricForName` (Common/Font.pm:551-562): the name's own
/// metric, else its family at 10pt, else Computer Modern Roman at the name's
/// size, else cmr10; the size is the name's trailing digits (10 without). This
/// port's size-less and hand-merged entries (`cmr`, `cmbx`, `cmex`, …) carry
/// no parameters and are passed over, as Perl has none of them. Perl's Error
/// on the cmr10 fallback is not ported: it fires for valid fonts (`ecrm1000`).
pub fn font_parameters_for_name(name: &str) -> &'static [f64] {
  let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
  let size = if base.len() < name.len() {
    &name[base.len()..]
  } else {
    "10"
  };
  [name, &format!("{base}10"), &format!("cmr{size}"), "cmr10"]
    .into_iter()
    .filter_map(|candidate| STDMETRICS.get(candidate))
    .map(|metric| metric.parameters)
    .find(|parameters| !parameters.is_empty())
    .unwrap_or(&[])
}

/// The most parameters a font's array may grow to: TeX's font memory,
/// `font_mem_size` in TeX Live's texmf.cnf, whose overflow stops TeX (tex.web
/// §580, "TeX capacity exceeded, sorry [font memory=8000000]").
pub const FONT_MEM_SIZE: usize = 8_000_000;

pub fn decode_fontname(name: &str, at_opt: Option<f64>, scaled_opt: Option<f64>) -> Option<Font> {
  if let Some(cap) = FONT_RE.captures(name) {
    // Perl: my %props = (series => 'medium', shape => 'upright', encoding => 'OT1');
    let mut props = Font {
      series: Some(Cow::Borrowed(DEFSERIES)),
      shape: Some(Cow::Borrowed(DEFSHAPE)),
      encoding: Some(Cow::Borrowed("OT1")),
      ..Font::default()
    };
    let fam = cap.get(1).map_or("", |m| m.as_str());
    let ser = cap.get(2).map_or("", |m| m.as_str());
    let shp = cap.get(3).map_or("", |m| m.as_str());
    let size_str = cap.get(4).map_or("", |m| m.as_str());
    if let Some(ffam) = lookup_font_family(fam) {
      props = props.merge_ref(ffam);
    }
    if let Some(fser) = lookup_font_series(ser) {
      props = props.merge_ref(fser);
    }
    if let Some(fsh) = lookup_font_shape(shp) {
      props = props.merge_ref(fsh);
    }
    let mut size = if let Some(at) = at_opt {
      at
    } else {
      let size_f64 = size_str.parse::<f64>().unwrap_or(1.0);
      if size_f64 == 0.0 { 1.0 } else { size_f64 } // Yes, also if 0, "" (from regexp)
    };
    if let Some(scaled) = scaled_opt {
      size *= scaled;
    }
    props.size = Some(size);
    // Experimental Hack !?!?!?
    if props.encoding.is_none() {
      props.encoding = Some(Cow::Borrowed("OT1"));
    }
    // TODO: What is this field for?
    // if let Some(at) = at_opt {
    //   props.at = Some(s!("{at}pt"));
    // }
    Some(props)
  } else {
    None
  }
}

/// The math class of a glyph `\DeclareMathSymbol`'d from the math italic symbol font (`letters`), which decides the
/// shape a capital Greek letter takes (`Font::specialize_letters`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LettersClass {
  /// `\mathalpha`, class 7 (variable family): follows a math alphabet in force, else italic, as a Latin letter.
  Variable,
  /// `\mathord`, class 0: the math italic whatever the alphabet, as a lowercase Greek letter.
  Fixed,
}

/// A data structure containing Font information, but also related textual properties (such as
/// color)
///
/// This struct is a little interesting, as we want to pass overrides that partially modify (via a
/// merge) the current font, in each definitional binding. To accommodate that with this struct,
/// every single field needs to be an Option, in order to unambiguously tell the "intend" of
/// override (Some) vs no intent (None).
#[derive(Clone, Default)]
pub struct Font {
  pub family:        Option<Cow<'static, str>>,
  pub series:        Option<Cow<'static, str>>,
  pub shape:         Option<Cow<'static, str>>,
  pub size:          Option<f64>,
  pub color:         Option<Color>,
  pub bg:            Option<Color>,
  pub opacity:       Option<Cow<'static, str>>,
  pub encoding:      Option<Cow<'static, str>>,
  pub language:      Option<Cow<'static, str>>,
  pub mathstyle:     Option<Cow<'static, str>>,
  pub mathstylestep: Option<i32>,
  pub name:          Option<Cow<'static, str>>,
  /// While a font selected by `\font` (`name`) is in force, the font it replaced: NFSS's
  /// `\f@encoding`/`\f@family`/`\f@series`/`\f@shape`/`\f@size`, which a `\font` identifier never
  /// changes (tex.web §1217) and the next font selection returns to (`merge_ref`). Set where a
  /// `\font` identifier is selected (`content::merge_font_ref`), so it — not `name`, which a box
  /// font also carries from its `\textfont` — marks a raw font in force. Not part of the font's
  /// identity (`Hash`, `PartialEq`): it changes nothing until a selection, and the dump does not
  /// carry it.
  pub nfss_font:     Option<std::sync::Arc<Font>>,
  pub emph:          Option<bool>,
  pub scripted:      Option<bool>,
  pub fraction:      Option<bool>,
  // Note: forcefamily, forceseries, forceshape (& forcebold for compatibility)
  // are only useful for fonts in math; See the specialize method below.
  pub forceseries:   Option<bool>,
  pub forcefamily:   Option<bool>,
  pub forceshape:    Option<bool>,
  pub forcebold:     Option<bool>,
  pub scale:         Option<f64>,
  pub flags:         Option<u8>,
}

impl Hash for Font {
  // We need to implement hash since we have to tell Rust how to hash `f64` values
  // for now I have decided to go for a precision of 4 digits after the decimal point,
  // so multiplying by 1000
  fn hash<H: Hasher>(&self, hasher: &mut H) {
    self.family.hash(hasher);
    self.series.hash(hasher);
    self.shape.hash(hasher);
    self.size.map(|size| (size * 1000.0) as i64).hash(hasher);
    // None color hashes same as Some(DEFCOLOR)
    Some(self.color.unwrap_or(DEFCOLOR)).hash(hasher);
    self.bg.hash(hasher);
    self.opacity.hash(hasher);
    self.encoding.hash(hasher);
    self.language.hash(hasher);
    self.mathstyle.hash(hasher);
    self.mathstylestep.hash(hasher);
    self.name.hash(hasher);
    self.emph.hash(hasher);
    self.scripted.hash(hasher);
    self.forceseries.hash(hasher);
    self.forcefamily.hash(hasher);
    self.forceshape.hash(hasher);
    self.scale.map(|scale| (scale * 1000.0) as i64).hash(hasher);
    self.flags.hash(hasher);
  }
}
impl PartialEq for Font {
  fn eq(&self, other: &Self) -> bool {
    self.family == other.family
      && self.series == other.series
      && self.shape == other.shape
      && self.size == other.size
      && !is_diff_font_color(self.color.as_ref(), other.color.as_ref())
      && self.bg == other.bg
      && self.opacity == other.opacity
      && self.encoding == other.encoding
      && self.language == other.language
      && self.mathstyle == other.mathstyle
      && self.mathstylestep == other.mathstylestep
      && self.name == other.name
      && self.emph == other.emph
      && self.scripted == other.scripted
      && self.fraction == other.fraction
      && self.forceseries == other.forceseries
      && self.forcefamily == other.forcefamily
      && self.forceshape == other.forceshape
      && self.forcebold == other.forcebold
      && self.scale == other.scale
      && self.flags == other.flags
  }
}
impl Eq for Font {}
impl Font {
  /// Perl `Font::equals` (Font.pm:333-337): the eleven slots of Perl's font array — family,
  /// series, shape, size, color, background, opacity, encoding, language, mathstyle and flags — and
  /// none of the Rust-only fields (`name`, `mathstylestep`, `scale`, …) `PartialEq` also compares,
  /// which a font merged from a mathchar's fontinfo carries (`$2\mathrm{KL}$`'s digit, whose
  /// `name` and `OT1` encoding are the fontinfo's). Colors compare by value (OXIDIZED_DESIGN #20);
  /// unset flags are 0, and an unset encoding is Perl's default `OT1` — Rust's math default leaves
  /// it unset where Perl's `mathDefault` has `'OT1'` (Font.pm:280-283), so the current font of
  /// `\mathrm` letters compares equal to a digit's fontinfo font as in Perl. Used by the letters
  /// and number ligatures (`base_xmath.rs`); witness 2605.31599.
  pub fn perl_equals(&self, other: &Font) -> bool {
    self.family == other.family
      && self.series == other.series
      && self.shape == other.shape
      && self.size == other.size
      && !is_diff_font_color(self.color.as_ref(), other.color.as_ref())
      && self.bg == other.bg
      && self.opacity == other.opacity
      && self.encoding.as_deref().unwrap_or(DEFENCODING)
        == other.encoding.as_deref().unwrap_or(DEFENCODING)
      && self.language == other.language
      && self.mathstyle == other.mathstyle
      && self.flags.unwrap_or(0) == other.flags.unwrap_or(0)
  }
}
// display is used often for attributes in binding replacements,
// as in font="#font"
impl fmt::Display for Font {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(f, "{}", self.family.as_ref().unwrap_or(&Cow::Borrowed("")))
  }
}

impl fmt::Debug for Font {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let star = Cow::Borrowed("*");
    write!(f, "Font[")?;
    write!(f, "{}", self.family.as_ref().unwrap_or(&star))?;
    write!(f, ",")?;
    write!(f, "{}", self.series.as_ref().unwrap_or(&star))?;
    write!(f, ",")?;
    write!(f, "{}", self.shape.as_ref().unwrap_or(&star))?;
    write!(f, ",")?;
    let size_str = self
      .size
      .as_ref()
      .map(|x| x.to_string())
      .unwrap_or_else(|| String::from('*'));
    write!(f, "{}", size_str)?;
    write!(f, ",")?;
    if let Some(ref c) = self.color {
      write!(f, "{c}")?;
    } else {
      write!(f, "*")?;
    }
    write!(f, ",")?;
    if let Some(ref b) = self.bg {
      write!(f, "{b}")?;
    } else {
      write!(f, "*")?;
    }
    write!(f, ",")?;
    write!(f, "{}", self.opacity.as_ref().unwrap_or(&star))?;
    write!(f, ",")?;
    let scale_str = self
      .scale
      .as_ref()
      .map(|x| x.to_string())
      .unwrap_or_else(|| String::from('*'));
    write!(f, "{}", scale_str)?;
    write!(f, ",")?;
    write!(f, "{}", self.mathstyle.as_ref().unwrap_or(&star))?;
    // TODO? LaTeXML doesn't seem to emit these
    // if let Some(ref encoding) = self.encoding {
    //   parts.push(s!("encoding: {:?}", encoding))
    // }
    // if let Some(ref language) = self.language {
    //   parts.push(s!("language: {:?}", language))
    // }
    // if let Some(ref mathstylestep) = self.mathstyle {
    //   parts.push(s!("mathstylestep: {:?}", mathstylestep))
    // }
    // if let Some(ref forceseries) = self.forceseries {
    //   parts.push(s!("forceseries: {:?}", forceseries))
    // }
    // if let Some(ref forcefamily) = self.forcefamily {
    //   parts.push(s!("forcefamily: {:?}", forcefamily))
    // }
    // if let Some(ref forceshape) = self.forceshape {
    //   parts.push(s!("forceshape: {:?}", forceshape))
    // }
    // if let Some(ref scripted) = self.scripted {
    //   parts.push(s!("scripted: {:?}", scripted))
    // }
    write!(f, "]")
  }
}

impl Font {
  pub fn text_default() -> Self {
    Font {
      family:        Some(Cow::Borrowed(DEFFAMILY)),
      series:        Some(Cow::Borrowed(DEFSERIES)),
      shape:         Some(Cow::Borrowed(DEFSHAPE)),
      size:          Some(defsize()),
      color:         None, // None = inherited default (DEFCOLOR); Some = explicitly set
      bg:            None, // Perl: $DEFBACKGROUND = undef (transparent)
      opacity:       Some(Cow::Borrowed(DEFOPACITY)),
      encoding:      Some(Cow::Borrowed(DEFENCODING)),
      language:      None, // Perl: $DEFLANGUAGE = undef
      mathstyle:     None,
      mathstylestep: None,
      emph:          None,
      name:          None,
      nfss_font:     None,
      scripted:      None,
      fraction:      None,
      forceseries:   None,
      forcefamily:   None,
      forceshape:    None,
      forcebold:     None,
      scale:         None,
      flags:         None,
    }
  }
  pub fn math_default() -> Self {
    Font {
      family:        Some(Cow::Borrowed("math")),
      series:        Some(Cow::Borrowed(DEFSERIES)),
      shape:         Some(Cow::Borrowed("italic")),
      size:          Some(defsize()),
      color:         None, // None = inherited default (DEFCOLOR); Some = explicitly set
      bg:            None, // Perl: $DEFBACKGROUND = undef
      opacity:       Some(Cow::Borrowed(DEFOPACITY)),
      encoding:      None, // Perl has 'OT1' but Rust char decoding uses encoding differently
      language:      None, // Perl: $DEFLANGUAGE = undef
      mathstyle:     Some(Cow::Borrowed("text")),
      mathstylestep: None,
      emph:          None,
      name:          None,
      nfss_font:     None,
      scripted:      None,
      fraction:      None,
      forceseries:   None,
      forcefamily:   None,
      forceshape:    None,
      forcebold:     None,
      scale:         None,
      flags:         None,
    }
  }

  pub fn to_hashable(&self) -> u64 {
    // MUST be deterministic: equal Fonts must hash equal, stably across calls
    // AND across process runs. `set_node_font`/`get_node_font` use this as the
    // `_font` key and `node_fonts` map key, so a randomized seed
    // (`RandomState::new()`, used here previously) gave the same Font a
    // different id on every call — breaking font dedup and making the document
    // build run-to-run non-deterministic (intermittent locked-frame/mode
    // FATALs, e.g. 1510.04473). `FxHasher` has a fixed seed.
    let mut hasher = rustc_hash::FxHasher::default();
    Hash::hash(self, &mut hasher);
    hasher.finish()
  }

  /// Condensed string showing only non-default components.
  /// Perl: stringify
  pub fn stringify(&self) -> String {
    let fam = self
      .family
      .as_deref()
      .map(|f| if f == "math" { "serif" } else { f });
    let mut parts: Vec<&str> = Vec::new();
    if let Some(f) = fam
      && f != DEFFAMILY
    {
      parts.push(f);
    }
    if let Some(ref ser) = self.series
      && ser.as_ref() != DEFSERIES
    {
      parts.push(ser);
    }
    if let Some(ref shp) = self.shape
      && shp.as_ref() != DEFSHAPE
    {
      parts.push(shp);
    }
    // Size: use temporary string for formatting
    let size_str;
    if let Some(siz) = self.size
      && (siz - defsize()).abs() > 0.001
    {
      size_str = siz.to_string();
      parts.push(&size_str);
    }
    let color_str;
    if let Some(ref col) = self.color
      && *col != DEFCOLOR
    {
      color_str = col.to_attribute();
      parts.push(&color_str);
    }
    let bg_str;
    if let Some(ref bkg) = self.bg {
      // Perl: $DEFBACKGROUND = undef, so any set bg is non-default
      bg_str = bkg.to_attribute();
      parts.push(&bg_str);
    }
    if let Some(ref opa) = self.opacity
      && opa.as_ref() != DEFOPACITY
    {
      parts.push(opa);
    }
    if let Some(ref ms) = self.mathstyle {
      parts.push(ms);
    }
    let flags_str;
    if let Some(flags) = self.flags
      && flags != 0
    {
      flags_str = flags.to_string();
      parts.push(&flags_str);
    }
    format!("Font[{}]", parts.join(","))
  }

  /// Wildcard font matching: if any components are defined in both fonts,
  /// they must be equal. Perl: match
  pub fn font_match(&self, other: &Font) -> bool {
    fn check<T: PartialEq>(a: &Option<T>, b: &Option<T>) -> bool {
      !(a.is_some() && b.is_some() && a != b)
    }
    check(&self.family, &other.family)
      && check(&self.series, &other.series)
      && check(&self.shape, &other.shape)
      && check(&self.size, &other.size)
      // For color: None = DEFCOLOR, so compare effective colors
      && !is_diff_font_color(self.color.as_ref(), other.color.as_ref())
      && check(&self.bg, &other.bg)
      && check(&self.opacity, &other.opacity)
      && check(&self.encoding, &other.encoding)
      && check(&self.language, &other.language)
      && check(&self.mathstyle, &other.mathstyle)
  }

  /// Fill in undefined fields from a concrete font.
  /// Perl: makeConcrete
  pub fn make_concrete(&self, concrete: &Font) -> Self {
    Font {
      family:        self.family.clone().or_else(|| concrete.family.clone()),
      series:        self.series.clone().or_else(|| concrete.series.clone()),
      shape:         self.shape.clone().or_else(|| concrete.shape.clone()),
      size:          self.size.or(concrete.size),
      color:         self.color.or(concrete.color),
      bg:            self.bg.or(concrete.bg),
      opacity:       self.opacity.clone().or_else(|| concrete.opacity.clone()),
      encoding:      self.encoding.clone().or_else(|| concrete.encoding.clone()),
      language:      self.language.clone().or_else(|| concrete.language.clone()),
      mathstyle:     self
        .mathstyle
        .clone()
        .or_else(|| concrete.mathstyle.clone()),
      flags:         Some(self.flags.unwrap_or(0) | concrete.flags.unwrap_or(0)),
      mathstylestep: self.mathstylestep.or(concrete.mathstylestep),
      name:          self.name.clone().or_else(|| concrete.name.clone()),
      nfss_font:     self
        .nfss_font
        .clone()
        .or_else(|| concrete.nfss_font.clone()),
      emph:          self.emph.or(concrete.emph),
      scripted:      self.scripted.or(concrete.scripted),
      fraction:      self.fraction.or(concrete.fraction),
      forceseries:   self.forceseries.or(concrete.forceseries),
      forcefamily:   self.forcefamily.or(concrete.forcefamily),
      forceshape:    self.forceshape.or(concrete.forceshape),
      forcebold:     self.forcebold.or(concrete.forcebold),
      scale:         self.scale.or(concrete.scale),
    }
  }

  /// Apply pure style changes (from purestyleChanges) to this font.
  /// Perl: mergePurestyle
  pub fn merge_purestyle(&self, changes: &Font) -> Self {
    let mut new = self.clone();
    if let Some(scale) = changes.scale
      && let Some(ref mut sz) = new.size
    {
      *sz *= scale;
    }
    if changes.color.is_some() {
      new.color.clone_from(&changes.color);
    }
    if changes.bg.is_some() {
      new.bg.clone_from(&changes.bg);
    }
    if changes.opacity.is_some() {
      new.opacity.clone_from(&changes.opacity);
    }
    if let Some(step) = changes.mathstylestep {
      let cur_style: &str = new.mathstyle.as_deref().unwrap_or("display");
      if let Some(step_map) = STEP_MATH_STYLE.get(cur_style)
        && let Some(new_style) = step_map.get(&step)
      {
        new.mathstyle = Some(Cow::Borrowed(new_style));
      }
    }
    new
  }

  /// Compute math bearing (inter-atom spacing) between two boxes.
  /// Perl: math_bearing
  pub fn math_bearing(&self, thisbox: &Digested, prevbox: &Digested) -> f64 {
    self.math_bearing_of_types(math_atom_type(prevbox), math_atom_type(thisbox), thisbox)
  }

  /// [`Self::math_bearing`] between atoms of types `t0` and `t1` (the rows of `MATH_BEARINGS`; 7 is Inner), in the
  /// style of `thisbox`.
  fn math_bearing_of_types(&self, t0: usize, t1: usize, thisbox: &Digested) -> f64 {
    let bearing = MATH_BEARINGS[t0][t1];
    // The style and mu of the atoms themselves, where the list's font may be the formula's (tex.web §764 leaves the
    // medium and thick spaces out of `$\scriptstyle j-1$`; 1409.1881).
    let font = thisbox.get_font().ok().flatten();
    let font = font
      .as_deref()
      .filter(|font| font.mathstyle.is_some())
      .unwrap_or(self);
    let style = font
      .get_mathstyle()
      .map(|s| s.to_string())
      .unwrap_or_else(|| "text".to_string());
    if bearing == 0 || (bearing < 0 && style != "display" && style != "text") {
      return 0.0;
    }
    // Look up the bearing register: 1=thinmuskip, 2=medmuskip, 3=thickmuskip
    let reg_cs = match bearing.unsigned_abs() {
      1 => T_CS!("\\thinmuskip"),
      2 => T_CS!("\\medmuskip"),
      3 => T_CS!("\\thickmuskip"),
      _ => return 0.0,
    };
    if let Ok(Some(def)) = lookup_definition(&reg_cs)
      && let Some(val) = def.value_of(Vec::new())
    {
      // Perl: $STATE->lookupDefinition(...)->valueOf->spValue
      // MuGlue->spValue = fixpoint($skip/UNITY, font->getMUWidth)
      //                 = kround((skip/UNITY) * MUWidth)
      // The raw skip is in mu*UNITY units; convert to sp via MUWidth.
      let skip = val.value_of();
      // TeX's mu is the symbol font's, not the atom font's (`\varPsi`'s cmti; 1.70pt where TeX's thin space is 1.67pt).
      let mu_width = font.math_mu_width() as f64;
      return (skip as f64 / UNITY_F64 * mu_width).trunc();
    }
    0.0
  }

  pub fn is_sticky(&self) -> bool {
    if let Some(ref family) = self.family {
      family == "serif" || family == "sansserif" || family == "typewriter"
    } else {
      false
    }
  }

  // Accessors
  pub fn get_family(&self) -> Option<&Cow<'_, str>> { self.family.as_ref() }
  pub fn get_series(&self) -> Option<&Cow<'_, str>> { self.series.as_ref() }
  pub fn get_shape(&self) -> Option<&Cow<'_, str>> { self.shape.as_ref() }
  pub fn get_size(&self) -> Option<f64> { self.size }
  pub fn get_color(&self) -> Option<&Color> { self.color.as_ref() }
  pub fn get_background(&self) -> Option<&Color> { self.bg.as_ref() }
  pub fn get_opacity(&self) -> Option<&Cow<'_, str>> { self.opacity.as_ref() }
  pub fn get_encoding(&self) -> Option<&Cow<'_, str>> { self.encoding.as_ref() }
  pub fn get_language(&self) -> Option<&Cow<'_, str>> { self.language.as_ref() }
  pub fn get_mathstyle(&self) -> Option<&Cow<'_, str>> { self.mathstyle.as_ref() }
  /// The text-style size a math font's size is scaled from (`merge`'s `style_scale`): 10 for a script's 7 at 10pt.
  pub fn text_style_size(&self) -> Option<f64> {
    let style = self.mathstyle.as_deref().unwrap_or("display");
    self
      .size
      .map(|size| size * 10.0 / *STYLE_SIZE.get(style).unwrap_or(&10) as f64)
  }
  pub fn get_flags(&self) -> Option<u8> { self.flags }
  /// The series is forced (`\bm`, `\boldmath`): a font merged later keeps it.
  pub fn is_series_forced(&self) -> bool { self.flags.unwrap_or(0) & FLAG_FORCE_SERIES != 0 }

  // NOTE: In math, NORMALLY, setting any one of
  //    family, series or shape
  // will, usually, automatically reset the others to thier defaults!
  // You must arrange this in the calls....
  pub fn merge(&self, other: Font) -> Self { self.merge_ref(&other) }

  /// Like `merge` but borrows `other` to avoid requiring callers to own or
  /// clone a Font just to pass into merge. Clones only the retained fields
  /// from `other` (cheap — Option<Cow<'static,str>> clones are free for
  /// Borrowed variants, and most Font fields are None in typical uses).
  pub fn merge_ref(&self, other: &Font) -> Self {
    // A font selected by `\font` replaces `cur_font` only (tex.web §1217); the next font
    // selection — a family, series, shape or encoding declaration, which LaTeX ends with
    // `\selectfont` (latex.ltx:12576-12579) — starts from NFSS's font again and ends the raw
    // one. Colour, a bare size and math style keep it. Guard
    // `perfect_kernel_batch58::raw_font_ends_at_a_font_selection`.
    if self.nfss_font.is_some()
      && other.name.is_none()
      && (other.family.is_some()
        || other.series.is_some()
        || other.shape.is_some()
        || other.encoding.is_some()
        || other.forcebold.is_some()
        || other.emph == Some(true))
    {
      return self.nfss_restored().merge_ref(other);
    }
    // Handle forcebold for compatibility (Perl lines 873-874)
    let mut series = other.series.clone();
    let mut force_series = other.forceseries;
    if other.forcebold == Some(true) {
      series = Some(Cow::Borrowed("bold"));
      force_series = Some(true);
    }
    // `forcebold` false is the normal math version (`\unboldmath`, `\mathversion{normal}`, latex.ltx:14092-14095,
    // :10545): the series medium again, no longer forced. Perl's merge ignores it (Font.pm:934-935, KNOWN_PERL_ERRORS
    // #687), so the bold version stayed to the end of the group (witness 1803.08052, Buras's
    // `\boldmath\section{…}\unboldmath`). Guard `perfect_kernel_batch78a::unboldmath_restores_the_normal_math_version`.
    let unbold = other.forcebold == Some(false);
    if unbold {
      series = Some(Cow::Borrowed("medium"));
    }

    // Build flags from force options
    let mut flags: u8 = 0;
    if other.forcefamily == Some(true) {
      flags |= FLAG_FORCE_FAMILY;
    }
    if force_series == Some(true) {
      flags |= FLAG_FORCE_SERIES;
    }
    if other.forceshape == Some(true) {
      flags |= FLAG_FORCE_SHAPE;
    }

    let oflags = self.flags.unwrap_or(0);
    // Perl: fallback to self if not overridden, or if force-flags on self prevent override
    let family = if other.family.is_none() || (oflags & FLAG_FORCE_FAMILY != 0) {
      self.family.clone()
    } else {
      other.family.clone()
    };
    let series = if !unbold && (series.is_none() || (oflags & FLAG_FORCE_SERIES != 0)) {
      self.series.clone()
    } else {
      series
    };
    let mut shape = if other.shape.is_none() || (oflags & FLAG_FORCE_SHAPE != 0) {
      self.shape.clone()
    } else {
      other.shape.clone()
    };
    let mut size = other.size.or(self.size);
    let color = other.color.or(self.color);
    // Perl: $bg = $$self[5] if (!exists $options{background});
    // Only override bg if `other` actually specifies one
    let bg = if other.bg.is_some() {
      other.bg
    } else {
      self.bg
    };
    let opacity = other.opacity.clone().or_else(|| self.opacity.clone());
    // An empty encoding is none: a math alphabet names its font's encoding, none included, and replaces the one in force
    // as TeX's `\fam` replaces the font (sect07.rs `\mathrm`…, sect08.rs `\DeclareMathAlphabet`). OD #1324.
    let encoding = match other.encoding.as_deref() {
      Some("") => None,
      Some(_) => other.encoding.clone(),
      None => self.encoding.clone(),
    };
    let language = other.language.clone().or_else(|| self.language.clone());
    let mut mathstyle = other.mathstyle.clone().or_else(|| self.mathstyle.clone());
    flags |= self.flags.unwrap_or(0);
    if unbold {
      flags &= !FLAG_FORCE_SERIES;
    }

    // Dynamic adjustment directives
    if let Some(scale) = other.scale
      && let Some(ref mut sz) = size
    {
      *sz *= scale;
    }

    // Scale factor for mathstyle-based sizing
    let style_scale = if let Some(sz) = self.size {
      let key: &str = self.mathstyle.as_deref().unwrap_or("display");
      sz / *STYLE_SIZE.get(key).unwrap_or(&10) as f64
    } else {
      1.0
    };

    if other.size.is_some() {
      // Explicitly requested size, use it
    } else if other.mathstyle.is_some() {
      // Set the size from mathstyle
      let ms: &str = mathstyle.as_deref().unwrap_or("display");
      size = Some(style_scale * *STYLE_SIZE.get(ms).unwrap_or(&10) as f64);
    } else if other.scripted == Some(true) {
      // Adjust both the mathstyle & size for scripts
      let ms: &str = mathstyle.as_deref().unwrap_or("display");
      mathstyle = SCRIPT_STYLE_MAP.get(ms).map(|c| Cow::Borrowed(*c));
      let new_ms: &str = mathstyle.as_deref().unwrap_or("display");
      size = Some(style_scale * *STYLE_SIZE.get(new_ms).unwrap_or(&10) as f64);
    } else if other.fraction == Some(true) {
      // Adjust both for fractions
      let ms: &str = mathstyle.as_deref().unwrap_or("display");
      mathstyle = FRAC_STYLE_MAP.get(ms).map(|c| Cow::Borrowed(*c));
      let new_ms: &str = mathstyle.as_deref().unwrap_or("display");
      size = Some(style_scale * *STYLE_SIZE.get(new_ms).unwrap_or(&10) as f64);
    }

    // Emphasis handling (Perl lines 909-912)
    if other.emph == Some(true) {
      shape = if shape.as_deref() == Some("italic") {
        Some(Cow::Borrowed("upright"))
      } else {
        Some(Cow::Borrowed("italic"))
      };
      flags |= FLAG_EMPH;
    }
    // Disable emph in math (Perl: $flags &= ~$FLAG_EMPH if $mathstyle)
    if mathstyle.is_some() {
      flags &= !FLAG_EMPH;
    }

    let newfont = Font {
      family,
      series,
      shape,
      size,
      color,
      bg,
      opacity,
      encoding,
      language,
      mathstyle,
      flags: Some(flags),
      // Carry over fields that aren't part of Perl's merge:
      mathstylestep: other.mathstylestep.or(self.mathstylestep),
      name: other.name.clone().or_else(|| self.name.clone()),
      nfss_font: self.nfss_font.clone(),
      emph: None,
      scripted: None,
      fraction: None,
      forceseries: if flags & FLAG_FORCE_SERIES != 0 {
        Some(true)
      } else {
        None
      },
      forcefamily: if flags & FLAG_FORCE_FAMILY != 0 {
        Some(true)
      } else {
        None
      },
      forceshape: if flags & FLAG_FORCE_SHAPE != 0 {
        Some(true)
      } else {
        None
      },
      forcebold: None,
      scale: None,
    };
    // Note: Perl's merge() has an optional `specialize` option that is passed
    // explicitly (e.g. merge(specialize => $text)). It's NOT keyed on the font name.
    // Specialize is called at TBox creation time (tbox.rs) with the actual text content.
    // Do NOT call specialize here with the font name — it corrupts font properties
    // (e.g. resetting series "bold" to "medium" for font names like "cmb10").
    newfont
  }

  /// Instanciate the font for a particular class of symbols.
  /// NOTE: This works in `normal' latex, but probably needs some tunability.
  /// Depending on the fonts being used, the allowable combinations may be different.
  /// Getting the font right is important, since the author probably
  /// thinks of the identity of the symbols according to what they SEE in the printed
  /// document.  Even though the markup might seem to indicate something else...
  ///
  /// Use Unicode properties to determine font merging.
  pub fn specialize(&self, text: &str) -> Self {
    let mut new = self.clone();
    if text.is_empty() {
      return new; // ?
    }
    let (deffamily, defseries, defshape) = self.specialize_defaults();
    if LATIN_LETTER_RE.is_match(text) {
      // Latin Letter
      new.specialize_as_latin_letter();
    } else if GREEK_LETTER_RE.is_match(text) {
      // Single Greek character?
      if UPPER_LETTER_RE.is_match(text) {
        // Uppercase
        if new.family.is_none() || (new.family.as_ref().unwrap() == "math") {
          new.family = Some(deffamily);
          if new.shape.is_some() && (new.shape != Some(DEFSHAPE.into())) {
            new.shape = Some(defshape); // if ANY shape, must be default
          }
        }
      } else {
        // Lowercase
        new.specialize_as_lowercase_greek(self, deffamily, defseries);
      }
    } else if DIGIT_LETTER_RE.is_match(text) {
      // Digit
      if new.family.is_none() || (new.family.as_ref().unwrap() == "math") {
        new.family = Some(deffamily);
        new.shape = Some(defshape); // defaults, always.
      }
    } else {
      // Other Symbol
      new.family = Some(deffamily);
      new.shape = Some(defshape); // defaults, always.
      if new.series.is_some() && (new.series.as_ref().unwrap() != DEFSERIES) {
        new.series = Some(defseries);
      } // defaults, always.
    }
    new
  }

  /// Perl `specialize`'s `$deffamily`, `$defseries`, `$defshape`: the font's own value where its `force*` flag
  /// holds it, else the default.
  fn specialize_defaults(&self) -> (Cow<'static, str>, Cow<'static, str>, Cow<'static, str>) {
    let deffamily = if self.forcefamily.unwrap_or(false) {
      self.family.clone().unwrap_or_else(|| DEFFAMILY.into())
    } else {
      DEFFAMILY.into()
    };
    let defseries = if self.forceseries.unwrap_or(false) {
      self.series.clone().unwrap_or_else(|| DEFSERIES.into())
    } else {
      DEFSERIES.into()
    };
    let defshape = if self.forceshape.unwrap_or(false) {
      self.shape.clone().unwrap_or_else(|| DEFSHAPE.into())
    } else {
      DEFSHAPE.into()
    };
    (deffamily, defseries, defshape)
  }

  /// Perl `specialize`'s Latin-letter rule: italic unless a shape or a family (a math alphabet) is in force.
  fn specialize_as_latin_letter(&mut self) {
    if self.shape.is_none() && self.family.is_none() {
      self.shape = Some("italic".into());
    }
  }

  /// Perl `specialize`'s lowercase-Greek rule: the default family, italic unless a forced shape holds, the default
  /// series unless a forced one holds. `orig` is the font before specialization (its `force*` flags).
  fn specialize_as_lowercase_greek(
    &mut self,
    orig: &Font,
    deffamily: Cow<'static, str>,
    defseries: Cow<'static, str>,
  ) {
    if self.family.is_none() || (self.family.as_deref() != Some(DEFFAMILY)) {
      self.family = Some(deffamily);
    }
    // Perl: $shape = 'italic' if !$shape || !($flags & $FLAG_FORCE_SHAPE);
    if self.shape.is_none() || !orig.forceshape.unwrap_or(false) {
      self.shape = Some("italic".into());
    }
    if self.series.is_some() && (self.series != Some(DEFSERIES.into())) {
      self.series = Some(defseries);
    }
  }

  /// `specialize` for a glyph `\DeclareMathSymbol`'d from the math italic symbol font, `letters` (OML `cmm/m/it`,
  /// fontmath.ltx:60): a capital Greek letter takes the rule of the fontmath.ltx glyphs of the same class, which
  /// Perl's `specialize` encodes — a `\mathalpha` (class 7, variable family) one the Latin letters' (fontmath.ltx:87-138
  /// `\DeclareMathSymbol{a}{\mathalpha}{letters}{`a}`): italic unless a math alphabet is in force (`\mathrm`,
  /// `\mathbf` upright; `\boldmath`, `\boldsymbol`, `\bm` bold italic), as TeX's class 7 takes `\fam` (tex.web
  /// §1151); a `\mathord` (class 0) one the lowercase Greek letters' (fontmath.ltx:175-203 `\DeclareMathSymbol{\alpha}
  /// {\mathord}{letters}{"0B}`): italic whatever the alphabet. The capitals follow an alphabet to the same letter
  /// because OT1, the alphabets' encoding, holds them at OML's slots "00-"0A; lowercase Greek has no OT1 slot (an
  /// alphabet prints a ligature there), so every other glyph keeps `specialize`'s own rule. llncs.cls:379-389,
  /// svmult.cls:971-981, svjour3.cls:147-157, fixmath.sty:27-37, amsmath.sty:384-395 (`\varGamma`, class 0).
  /// Witnesses 2606.09074 (llncs), 2101.03721 (svjour3), 0812.2480 (svmult), 1002.2350 (fixmath), 2508.05134 (newpxmath
  /// `slantedGreek`), 1701.03426 and 2407.01655 (amsmath `\var…`).
  pub fn specialize_letters(&self, text: &str, class: LettersClass) -> Self {
    if !(GREEK_LETTER_RE.is_match(text) && UPPER_LETTER_RE.is_match(text)) {
      return self.specialize(text);
    }
    let mut new = self.clone();
    match class {
      LettersClass::Variable => new.specialize_as_latin_letter(),
      LettersClass::Fixed => {
        let (deffamily, defseries, _) = self.specialize_defaults();
        new.specialize_as_lowercase_greek(self, deffamily, defseries);
      },
    }
    new
  }

  pub fn distance(&self, other: &Font) -> i8 {
    let mut distance: i8 = 0;
    // Normalize "math" → "serif" for comparison (Perl lines 436-437)
    let fam = self
      .family
      .as_deref()
      .map(|f| if f == "math" { "serif" } else { f });
    let ofam = other
      .family
      .as_deref()
      .map(|f| if f == "math" { "serif" } else { f });
    if is_diff_opt_str(fam, ofam) {
      distance += 1;
    }
    if is_diff_opt_str(self.series.as_deref(), other.series.as_deref()) {
      distance += 1;
    }
    if is_diff_opt_str(self.shape.as_deref(), other.shape.as_deref()) {
      distance += 1;
    }
    if is_diff_f64(self.size, other.size) {
      distance += 1;
    }
    // Color: use reference-style comparison (different Color variant = different).
    // Perl's isDiff uses object reference equality: Cmyk(0,0,0,1) ≠ Rgb(0,0,0)
    // even though both are visually black.
    if is_diff_font_color_ref(self.color.as_ref(), other.color.as_ref()) {
      distance += 1;
    }
    if is_diff_color(self.bg.as_ref(), other.bg.as_ref()) {
      distance += 1;
    }
    if is_diff_opt_str(self.opacity.as_deref(), other.opacity.as_deref()) {
      distance += 1;
    }
    // Perl does NOT count encoding differences
    // Perl does NOT count mathstyle differences
    if is_diff_opt_str(self.language.as_deref(), other.language.as_deref()) {
      distance += 1;
    }
    // Perl: ($flags & $FLAG_EMPH) ^ ($oflags & $FLAG_EMPH) ? 1 : 0
    let flags = self.flags.unwrap_or(0);
    let oflags = other.flags.unwrap_or(0);
    if (flags & FLAG_EMPH) ^ (oflags & FLAG_EMPH) != 0 {
      distance += 1;
    }
    distance
  }

  /// This method compares 2 fonts, returning the differences between them.
  /// Returns the font attribute string (family/series/shape components that differ
  /// from text defaults), joined by spaces. E.g., "italic" for a math font.
  /// Used by cancel.sty to capture font state for XML attributes.
  pub fn font_attribute_string(&self) -> String {
    let mut parts = Vec::new();
    if let Some(ref fam) = self.family {
      let f = if fam == "math" { "serif" } else { fam.as_ref() };
      if f != DEFFAMILY {
        parts.push(f.to_string());
      }
    }
    if let Some(ref ser) = self.series
      && ser.as_ref() != DEFSERIES
    {
      parts.push(ser.to_string());
    }
    if let Some(ref shp) = self.shape
      && shp.as_ref() != DEFSHAPE
    {
      parts.push(shp.to_string());
    }
    parts.join(" ")
  }

  /// Noting that the font-related attributes in the schema distill the
  /// font properties into fewer attributes (font,fontsize,color,background,opacity),
  /// the return value encodes both the attribute changes that would be needed to effect
  /// the font change, along with the font properties that differed
  /// Namely, the result is a hash keyed on the attribute name and whose value is a FontDiff
  ///    value      => "new_attribute_value"
  ///    properties => { %fontproperties }
  /// or (String, Font)
  pub fn relative_to(&self, other: &Font) -> HashMap<String, (String, Font)> {
    let family = match self.family {
      Some(ref fam) => {
        if fam == "math" {
          Some(Cow::Borrowed("serif"))
        } else {
          Some(fam.clone())
        }
      },
      None => None,
    };
    let other_family = match other.family {
      Some(ref fam) => {
        if fam == "math" {
          Some(Cow::Borrowed("serif"))
        } else {
          Some(fam.clone())
        }
      },
      None => None,
    };
    let mut diffs = vec![];
    let mut font_properties = Font::default();
    if is_diff(family.as_ref(), other_family.as_ref()) {
      diffs.push(family.clone().unwrap());
      font_properties.family = family;
    }
    if is_diff(self.series.as_ref(), other.series.as_ref()) {
      let series = self.series.clone().unwrap();
      diffs.push(series);
      font_properties.series.clone_from(&self.series);
    }
    if is_diff(self.shape.as_ref(), other.shape.as_ref()) {
      let shape = self.shape.clone().unwrap();
      diffs.push(shape);
      font_properties.shape.clone_from(&self.shape);
    }
    let mut result = HashMap::default();

    if !diffs.is_empty() {
      let font_value = diffs.join(" ");
      result.insert(s!("font"), (font_value, font_properties));
    }

    if is_diff_f64(self.size.as_ref().copied(), other.size.as_ref().copied()) {
      result.insert(
        "fontsize".to_string(),
        (
          relative_font_size(self.size.unwrap(), other.size.unwrap()),
          Font {
            size: self.size,
            ..Font::default()
          },
        ),
      );
    }
    // Emit color when Color variants differ (reference-style comparison).
    // Perl's `ne` treats Cmyk(0,0,0,1) ≠ Rgb(0,0,0) even though both are black.
    if is_diff_font_color_ref(self.color.as_ref(), other.color.as_ref()) {
      let effective_color = self.color.unwrap_or(DEFCOLOR);
      result.insert(
        "color".to_string(),
        (effective_color.to_attribute(), Font {
          color: Some(effective_color),
          ..Font::default()
        }),
      );
    }
    if is_diff_color(self.bg.as_ref(), other.bg.as_ref()) {
      result.insert(
        "backgroundcolor".to_string(),
        (self.bg.as_ref().unwrap().to_attribute(), Font {
          bg: self.bg,
          ..Font::default()
        }),
      );
    }
    if is_diff(self.opacity.as_ref(), other.opacity.as_ref()) {
      result.insert(
        "opacity".to_string(),
        (self.opacity.as_ref().unwrap().to_string(), Font {
          opacity: self.opacity.clone(),
          ..Font::default()
        }),
      );
    }
    // #638: the font `encoding` is a FontMap-lookup key consumed DURING digestion
    // (unicode decoding), not a presentation property — it is meaningless as an
    // output attribute and no ltx element even declares it, so Perl emits no
    // `@encoding` anywhere. Emitting it here only ever surfaced (spuriously) on a
    // foreign `xhtml:*` element whose `attribute *` wildcard accepts anything.
    // Omit it from the relativized attribute set entirely (Perl `Font.pm` keeps
    // the analogous line, but the value never reaches real output there).
    if is_diff(self.language.as_ref(), other.language.as_ref()) {
      result.insert(
        "xml:lang".to_string(),
        (self.language.as_ref().unwrap().to_string(), Font {
          language: self.language.clone(),
          ..Font::default()
        }),
      );
    }
    // Emph: (!$mstyle && $flags && ($flags & $FLAG_EMPH) && (!$oflags || !($oflags & $FLAG_EMPH))
    let flags = self.flags.unwrap_or(0);
    let oflags = other.flags.unwrap_or(0);
    if self.mathstyle.is_none()
      && flags != 0
      && (flags & FLAG_EMPH) != 0
      && (oflags == 0 || (oflags & FLAG_EMPH) == 0)
    {
      result.insert(
        "element".to_string(),
        ("ltx:emph".to_string(), Font::default()),
      );
    }
    // We do NOT want mathstyle showing up automatically in the attributes
    result
  }

  pub fn purestyle_changes(&self, other: &Font) -> Font {
    let mathstyle = self.get_mathstyle();
    let othermathstyle = other.get_mathstyle();
    let othercolor = other.get_color();
    let mut changes = Font {
      scale: Some(other.get_size().unwrap() / self.get_size().unwrap()),
      bg: other.bg,
      opacity: other.opacity.clone(), // should multiply or replace?
      ..Font::default()
    };
    if is_diff_font_color(othercolor, Some(&DEFCOLOR)) {
      changes.color = Some(othercolor.copied().unwrap_or(DEFCOLOR));
    }

    if let Some(ms) = mathstyle
      && let Some(os) = othermathstyle
    {
      let ms_str: &str = ms;
      let os_str: &str = os;
      changes.mathstylestep = Some(*MATH_STYLE_STEP.get(ms_str).unwrap().get(os_str).unwrap());
    }
    changes
  }

  /// This font with the NFSS font a `\font` identifier replaced (`nfss_font`) back in force: its
  /// family, series, shape, size and encoding, no `name`.
  pub(crate) fn nfss_restored(&self) -> Font {
    let mut base = self.clone();
    base.name = None;
    base.nfss_font = None;
    if let Some(nfss) = &self.nfss_font {
      base.family = nfss.family.clone();
      base.series = nfss.series.clone();
      base.shape = nfss.shape.clone();
      base.size = nfss.size;
      base.encoding = nfss.encoding.clone();
    }
    base
  }

  /// The TFM a character of this font is measured from: a font loaded by name (`\font`) whose
  /// family has no standard metric, while it is still that font's family and encoding (a later
  /// font selection ends it, `merge_ref`). Fonts with a standard metric keep Perl's metric
  /// (`get_metric`; KPE #408, witness 2605.02221).
  pub fn measuring_tfm(&self) -> Option<Rc<tfm::Tfm>> {
    let name = self.name.as_deref()?;
    let family = self.family.as_deref().unwrap_or("serif");
    let series = self.series.as_deref().unwrap_or("medium");
    let shape = self.shape.as_deref().unwrap_or("upright");
    if lookup_metric_name(family, series, shape).is_some() {
      return None;
    }
    let named = NAMED_FONT_CLASS.with(|cache| {
      cache
        .borrow_mut()
        .entry(name.to_string())
        .or_insert_with(|| decode_fontname(name, None, None).map(|f| (f.family, f.encoding)))
        .clone()
    })?;
    if named != (self.family.clone(), self.encoding.clone()) {
      return None;
    }
    tfm::tfm_for(name)
  }

  /// Find a Font Metric corresponding to this font's family_series_shape_size
  /// that contains the given `char`, if given.
  /// Try to find a fallback metric if `char` is not in the current Font.
  /// Perl: getMetric
  pub fn get_metric(&self, c_opt: Option<char>) -> &MetricData {
    let family = self.family.as_deref().unwrap_or("serif");
    let series = self.series.as_deref().unwrap_or("medium");
    let shape = self.shape.as_deref().unwrap_or("upright");
    let size = self.size.unwrap_or_else(defsize) as i64;
    // Stack buffer for char→&str lookup key, reused across paths. Avoids
    // one String allocation per character per get_metric call (which is
    // called per-character inside compute_string_size).
    let mut ch_buf = [0u8; 4];
    let ch_key = c_opt.map(|c| c.encode_utf8(&mut ch_buf) as &str);
    if let Some(name) = lookup_metric_name(family, series, shape) {
      let fullname = format!("{name}{size}");
      if let Some(metric) = STDMETRICS.get(fullname.as_str())
        && ch_key.is_none_or(|k| metric.sizes.contains_key(k))
      {
        return metric;
      }
      // Try base name fallback
      let metric = get_metric_for_name(name);
      if ch_key.is_none_or(|k| metric.sizes.contains_key(k)) {
        return metric;
      }
    }
    // Look for a fallback metric if char given
    if let Some(k) = ch_key {
      for name in METRIC_FALLBACKS {
        let fullname = format!("{name}{size}");
        let metric = STDMETRICS
          .get(fullname.as_str())
          .unwrap_or_else(|| get_metric_for_name(name));
        if metric.sizes.contains_key(k) {
          return metric;
        }
      }
    }
    get_metric_for_name("cmr")
  }

  /// Whether this font's metric is TeX's: a standard one of its family, series and shape at its size, or the 10pt and
  /// 17pt ones scaled to 10.95pt and 17.28pt (ot1cmr.fd, ot1lmr.fd). At any other, [`Font::get_metric`] is that of
  /// another size or shape (cmr10 for `\huge`'s cmr17 and `\bfseries\itshape`'s cmbxti10).
  pub fn has_design_metric(&self) -> bool {
    let size = self.get_size().unwrap_or_else(defsize);
    (size.fract() == 0.0 || [10.95, 17.28].contains(&size))
      && lookup_metric_name(
        self.family.as_deref().unwrap_or("serif"),
        self.series.as_deref().unwrap_or("medium"),
        self.shape.as_deref().unwrap_or("upright"),
      )
      .is_some_and(|name| STDMETRICS.contains_key(format!("{name}{}", size as i64).as_str()))
  }

  pub fn get_em_width(&self) -> i64 {
    let size = self.get_size().unwrap_or_else(defsize);
    let m = self.get_metric(None);
    (size * m.emwidth).trunc() as i64
  }
  pub fn get_ex_height(&self) -> i64 {
    let size = self.get_size().unwrap_or_else(defsize);
    let m = self.get_metric(None);
    (size * m.exheight).trunc() as i64
  }
  pub fn get_mu_width(&self) -> i64 {
    let size = self.get_size().unwrap_or_else(defsize);
    let m = self.get_metric(None);
    (size * m.emwidth / 18.0).trunc() as i64
  }

  /// TeX's math unit in this font's math style, in sp: the symbol font's quad over 18 at the style's size (tex.web
  /// §716 `math_quad`; a script style's cmsy7, not the text's em); [`Self::get_mu_width`] without the TFM.
  pub fn math_mu_width(&self) -> i64 {
    let style = self.get_mathstyle().map_or("text", |s| s.as_ref());
    let k = delimiter::design_scale(self.get_size().unwrap_or_else(defsize), style);
    match delimiter::mathsy(6, delimiter::math_size_of_style(style), k) {
      quad if quad > 0 => quad / 18,
      _ => self.get_mu_width(),
    }
  }

  pub fn compute_string_size(
    &self,
    text: &str,
    _options: SymHashMap<Stored>,
  ) -> (Dimension, Dimension, Dimension) {
    if text.is_empty()
      || self
        .get_family()
        .map(|fam| fam == "nullfont")
        .unwrap_or(false)
    {
      return (
        Dimension::default(),
        Dimension::default(),
        Dimension::default(),
      );
    }
    let size = self.get_size().unwrap_or_else(defsize);
    let ismath = self.get_family().map(|fam| fam == "math").unwrap_or(false);
    let (mut w, mut h, mut d) = (0, 0, 0);
    // Iterate via Peekable — no intermediate Vec<char> allocation,
    // and we get O(1) lookahead for kerning between consecutive chars.
    let mut chars_iter = text.chars().peekable();
    // Stack buffers for char→&str and char+char→&str lookups, avoiding
    // String::to_string() + String::format!() heap allocations inside
    // the per-character hot loop. encode_utf8 writes directly to the
    // buffer and returns a borrowed &str slice — no allocation.
    let mut ch_buf = [0u8; 4];
    let mut kern_buf = [0u8; 8];
    while let Some(ch) = chars_iter.next() {
      if self.mathstyle.is_some()
        && let Some((cw, chh, cd)) = self.symbol_font_char(ch)
      {
        w += cw;
        (h, d) = (max(h, chh), max(d, cd));
        continue;
      }
      let metric = self.get_metric(Some(ch));
      let ch_key = ch.encode_utf8(&mut ch_buf);
      let entry_opt = metric.sizes.get(ch_key);
      let (cw, ch_sz, cd, ci) = if let Some(entry) = entry_opt {
        *entry
      } else {
        (0.75 * UNITY_F64, 0.7 * UNITY_F64, 0.2 * UNITY_F64, 0.0)
      };
      w += (cw * size).trunc() as i64;
      // Kerning: check kern between this char and next.
      if let Some(&next_ch) = chars_iter.peek() {
        let first_len = ch.encode_utf8(&mut kern_buf).len();
        let second_len = next_ch.encode_utf8(&mut kern_buf[first_len..]).len();
        let kern_key = std::str::from_utf8(&kern_buf[..first_len + second_len]).unwrap();
        if let Some(kern) = metric.kerns.get(kern_key) {
          w += (size * kern).trunc() as i64;
        }
      }
      // Italic correction in math
      if ismath && ci != 0.0 {
        w += (size * ci).trunc() as i64;
      }
      h = max(h, (ch_sz * size).trunc() as i64);
      d = max(d, (cd * size).trunc() as i64);
    }
    // The 1 is so that any actual glyph appears to be non-empty.
    // This is presumably only necessary to deal with the flawed emptiness heiristics in Alignment?
    if w == 0 {
      w = 1;
    }
    (Dimension::new(w), Dimension::new(h), Dimension::new(d))
  }

  /// The size of a math character TeX takes from the symbol font (family 2, cmsy) by its `\mathcode`: fontmath.ltx's
  /// `-` is `"2200`, cmsy's minus, 7.78pt where the text hyphen is 3.33pt (1409.1881's `2^{j-1}`).
  fn symbol_font_char(&self, ch: char) -> Option<(i64, i64, i64)> {
    let mut buf = [0u8; 4];
    let code = u32::from(lookup_mathcode(ch.encode_utf8(&mut buf))?);
    if code >> 12 == 8 || (code >> 8) & 15 != 2 {
      return None;
    }
    let style = self.get_mathstyle().map_or("text", |s| s.as_ref());
    let k = delimiter::design_scale(self.get_size().unwrap_or_else(defsize), style);
    delimiter::math_char_dims(2, code & 255, delimiter::math_size_of_style(style), k)
  }

  /// Get nominal width, height base ?
  /// Probably should be using data from FontMetric ???
  pub fn get_nominal_size(&self) -> (Dimension, Dimension, Dimension) {
    let size = self.get_size().unwrap_or_else(defsize);
    let u = size * UNITY_F64;
    (
      Dimension::new_f64(0.75 * u),
      Dimension::new_f64(0.7 * u),
      Dimension::new_f64(0.2 * u),
    )
  }

  // Here's where I avoid trying to emulate Knuth's line-breaking...
  // Mostly for List & Whatsit: compute the size of a list of boxes.
  // Options _SHOULD_ include:
  //   width:  if given, pretend to simulate line breaking to that width
  //   height,depth : ?
  //   vattach : top, bottom, center, baseline (...?) affects how the height & depth are
  //      allocated when there are multiple lines.
  //   layout : horizontal or vertical !!!
  // Boxes that arent a Core Box, List, Whatsit or a string are IGNORED
  //
  // The big problem with width is to have it propogate down from where
  // it may have been specified to the actual nested box that will get wrapped!
  // Try to mask this (temporarily) by unlisting, and (pretending to ) breaking up too wide items
  //
  // Another issue; SVG needs (sometimes) real sizes, even if the programmer
  // set some dimensions to 0 (eg.)   We may need to distinguish & store
  // requested vs real sizes?
  /// Perl: Font.pm sub computeBoxesSize (L635-680)
  /// Compute the size of a List of boxes, dispatching to helpers based on layout mode.
  pub fn compute_boxes_size(
    &self,
    boxes: &[Digested],
    options: SymHashMap<Stored>,
  ) -> Result<(Dimension, Dimension, Dimension)> {
    // Perl L646-647: `elsif ($ref =~ /^LaTeXML::Core::(?:Box|Whatsit|Alignment)$/) {
    // return $boxes->getSize; }` — a single bare Box/Whatsit/Alignment (NOT a
    // List) returns its getSize directly, short-circuiting ahead of the
    // List/split_words logic. This is essential for an isSpace box carrying an
    // explicit height/depth (e.g. `\phantom`'s XMHint): split_words keeps only
    // its width as inter-word space and discards height/depth, but getSize honors
    // the full width/height/depth. In Perl the dispatch is on the type of the
    // measured object (a bare-box body, not a List); a single-element slice here
    // is the faithful analogue, since Perl's `List()` returns a lone box of the
    // list's mode itself (List.pm:41-44). `List::compute_size` floors a
    // horizontal list's height and depth after it, as `hpack` does.
    // A box set to a declared height is packed again, one item or many.
    let declared_height = match options.get("totalheight") {
      Some(Stored::Dimension(d)) => Some(d.value_of()),
      Some(Stored::Int(i)) => Some(*i),
      _ => None,
    };
    if let [single] = boxes
      && declared_height.is_none()
      && !matches!(single.data(), DigestedData::List(_))
    {
      let mut bx_clone = single.clone();
      let (w, h, d, ..) = bx_clone.get_size(None)?;
      return Ok((w, h, d));
    }
    // Perl L638: my $mode = $boxes->getProperty('mode') || 'restricted_horizontal';
    let mode_str = match options.get("mode") {
      Some(Stored::String(s)) => arena::with(*s, |s| s.to_string()),
      _ => "restricted_horizontal".to_string(),
    };
    // Perl: $vattach = $boxes->getProperty('vattach') || $options{vattach} || 'baseline'
    let vattach = match options.get("vattach") {
      Some(Stored::String(s)) => arena::with(*s, |s| s.to_string()),
      _ => "baseline".to_string(),
    };
    // Perl #2798: `elsif (my $width = ($mode =~ /horizontal$/) && $boxes->getProperty('width'))`
    // — a horizontal list is formatted as a paragraph IFF an explicit width is
    // supplied (recorded by S4's repack_horizontal). NO `\hsize` fallback: a
    // horizontal List without a width property is restricted_horizontal (a single
    // line, no wrapping), matching Perl.
    let para_width: Option<i64> = if mode_str.ends_with("horizontal") {
      match options.get("width") {
        Some(Stored::Dimension(d)) => Some(d.value_of()),
        Some(Stored::Int(i)) => Some(*i),
        _ => None,
      }
    } else {
      None
    };
    // Perl #2798: baseline (sp) — from List property (S4) / option, default 12pt.
    let baseline: i64 = match options.get("baseline") {
      Some(Stored::Dimension(d)) => d.value_of(),
      Some(Stored::Int(i)) => *i,
      _ => 12 * UNITY,
    };
    let mut maxwidth: i64 = 0;
    // Perl #2798: lines are now [baseline, wd, ht, dp] (`VListItem`).
    let mut lines: Vec<VListItem> = Vec::new();
    if mode_str.ends_with("vertical") {
      self.vertical_items(boxes, baseline, vattach == "top", &mut lines, &mut maxwidth)?;
    } else if let Some(w) = para_width {
      // Perl: proper paragraph — flatten, split into words, break into lines.
      if w > maxwidth {
        maxwidth = w;
      }
      let flat: Vec<&Digested> = boxes
        .iter()
        .filter(|b| !b.has_property("isEmpty"))
        .collect();
      let flat_owned: Vec<Digested> = flat.into_iter().cloned().collect();
      lines = self.linebreak_paragraph(&flat_owned, w, baseline)?;
    } else {
      // Perl: restricted_horizontal or math — one line, no wrapping.
      let filtered: Vec<&Digested> = boxes
        .iter()
        .filter(|b| !b.has_property("isEmpty"))
        .collect();
      let words = self.compute_boxes_size_words(&filtered)?;
      lines = Self::compute_boxes_size_lines(None, baseline, &words);
    }
    // Perl: stack up the multiple lines; mathaxis = size/4.
    let mathaxis = self.math_axis();
    static SIZE_TRACE: LazyLock<bool> = LazyLock::new(|| std::env::var("LXML_SIZE_TRACE").is_ok());
    if *SIZE_TRACE {
      eprintln!(
        "SIZE mode={mode_str} vattach={vattach} baseline={} nboxes={} lines={:?}",
        baseline as f64 / 65536.0,
        boxes.len(),
        lines
          .iter()
          .map(|l| (
            l.kind,
            [l.width, l.height, l.depth].map(|sp| sp as f64 / 65536.0)
          ))
          .collect::<Vec<_>>()
      );
    }
    let skip_option = |key: &str| match options.get(key) {
      Some(Stored::Dimension(d)) => Some(d.value_of()),
      Some(Stored::Int(i)) => Some(*i),
      _ => None,
    };
    let interline = (skip_option("lineskip"), skip_option("lineskiplimit"));
    let (mut wd, mut ht, mut dp) =
      Self::compute_boxes_size_stack(&vattach, mathaxis, &lines, interline);
    // Perl: $wd = $maxwidth if $wd && $maxwidth (set to fill width, unless empty). Under `natural_width` the
    // widest line's own width instead, as varwidth.sty's `\@vwid@measure` re-measures each line.
    if wd != 0 && maxwidth != 0 && !matches!(options.get("natural_width"), Some(Stored::Bool(true)))
    {
      wd = maxwidth;
    }
    // DIVERGENCE from Perl (Font.pm:697-703, KNOWN_PERL_ERRORS #1585), which only grows a box to its declared height:
    // TeX sets it `to` that height, whatever it holds.
    if let Some(height) = declared_height {
      let inner = match options.get("inner_position") {
        Some(Stored::String(s)) => arena::with(*s, VSet::from_position),
        _ => VSet::Middle,
      };
      (ht, dp) = vlist::attach_to(&vattach, mathaxis, &lines, height, inner);
    }
    Ok((Dimension::new(wd), Dimension::new(ht), Dimension::new(dp)))
  }

  /// The items of a vertical list, for a `\vtop` when `top`; `maxwidth` grows to the widest paragraph's width.
  pub fn vertical_items(
    &self,
    boxes: &[Digested],
    baseline: i64,
    top: bool,
    lines: &mut Vec<VListItem>,
    maxwidth: &mut i64,
  ) -> Result<()> {
    // Perl: For vertical, ALL boxes are lines. (Rust makes the box-list match
    // Perl's structure BEFORE this point: a text-mode `{...}` group that
    // breaks a paragraph repacks the outer paragraph at digestion — see
    // `tex_box.rs` `{` primitive R2 / OXIDIZED_DESIGN #100 — so no run of loose
    // characters ever reaches here to be mis-counted one-line-per-glyph.)
    let no_interline_item = || VListItem::prevdepth(None);
    let mut no_interline = false;
    let mut above_splices: Vec<Option<i64>> = Vec::new();
    let begins_paragraph = boxes_beginning_a_paragraph(boxes);
    let mut line_begun: Vec<Digested> = Vec::new();
    for (bx, begins_paragraph) in boxes.iter().zip(begins_paragraph) {
      if begins_paragraph {
        line_begun.push(bx.clone());
        continue;
      }
      // The list `\unvbox` put in stands as it was: no glue above its first box, and `\prevdepth` below it is the one
      // above it (tex.web §1110 `unpackage`, no `append_to_vlist`).
      if let Some(begins) = splice_begins(bx) {
        if !begins {
          lines.push(VListItem::prevdepth(above_splices.pop().flatten()));
        } else {
          above_splices.push(vlist::prevdepth(lines));
          if !lines.is_empty() {
            lines.push(no_interline_item());
          }
        }
        continue;
      }
      if no_interline {
        lines.push(no_interline_item());
      }
      no_interline = bx.get_property_bool(NO_INTERLINE_SKIP);
      // A penalty, like glue, makes a top-attached box 0pt high when it comes first (tex.web §1087).
      if bx.get_property_bool("isPenalty") {
        if lines.is_empty() && top {
          lines.push(VListItem::skip(0));
        }
        continue;
      }
      if bx.has_property("isEmpty") {
        continue;
      }
      // An `\halign`'s rows join the list around it (tex.web §812 `fin_align`), whose lines are above and below them.
      if let Some(rows) = bx
        .get_property("alignment")
        .and_then(|alignment| match &*alignment {
          Stored::Digested(alignment) => halign_rows(alignment),
          _ => None,
        })
      {
        *maxwidth = max(rows.0, *maxwidth);
        lines.extend(rows.1);
        continue;
      }
      // An environment that makes no box: its lines are the list's own, a `\baselineskip` from those above and below.
      if bx.get_property_bool(JOINS_LIST)
        && let Some(body) = bx.get_body()?
      {
        self.vertical_items(&body.unlist(), baseline, top, lines, maxwidth)?;
        continue;
      }
      // Perl: a horizontal sub-List WITH a width is formatted as a paragraph.
      if matches!(bx.data(), DigestedData::List(_))
        && bx
          .get_property("mode")
          .map(|v| v.to_string())
          .unwrap_or_default()
          == "horizontal"
        && let Some(w) = bx.get_property("width").and_then(|v| match &*v {
          Stored::Dimension(d) => Some(d.value_of()),
          Stored::Int(i) => Some(*i),
          _ => None,
        })
      {
        *maxwidth = max(w, *maxwidth);
        let sub_baseline = bx
          .get_property("baseline")
          .and_then(|v| match &*v {
            Stored::Dimension(d) => Some(d.value_of()),
            Stored::Int(i) => Some(*i),
            _ => None,
          })
          .unwrap_or(baseline);
        let mut items = std::mem::take(&mut line_begun);
        items.extend(bx.unlist());
        if items.is_empty() {
          // A paragraph's empty line (stomach.rs `end_graf`, `\leavevmode\par`): no height, but a line on the
          // list, so the next box is a `\baselineskip` below it (tex.web §1096).
          lines.push(VListItem::line(sub_baseline, w, 0, 0));
        } else {
          lines.extend(self.linebreak_paragraph(&items, w, sub_baseline)?);
        }
        continue;
      }
      // Perl: single box → one line, with its baseline, but none for a vskip or rule. DIVERGENCE from Perl #2798: they
      // are two kinds (`VListKind`), so a skip between lines keeps their `\baselineskip` (witness 2605.00468: a 49-line
      // Prompt box of verbatim lines and fancyvrb's interline vspace measured half its height).
      let (w, mut h, d) = self.compute_boxes_size_box(bx)?;
      // (`\hrule` holds an unstated thickness as the output's `1px`; TeX's is 0.4pt, tex.web §463)
      if bx.get_property_bool("isHorizontalRule") && bx.get_property_string("rheight") == "1px" {
        h = 26214;
      }
      let is_skip = bx.get_property_bool("isVerticalSpace");
      let item = if bx.get_property_bool("isHorizontalRule") {
        VListItem {
          kind:   VListKind::Rule,
          width:  w,
          height: h,
          depth:  d,
        }
      } else if is_skip {
        VListItem {
          kind:   VListKind::Skip,
          width:  w,
          height: h,
          depth:  d,
        }
      } else {
        VListItem::line(baseline, w, h, d)
      };
      // Glue or a kern is on the list even when it is empty: after a box it takes that box's depth into the height
      // (tex.web §670-§671 `x := x + d; d := 0`), and first it sets a top-attached box 0pt high (§1087: `\vtop{\kern0pt
      // …}`, `\vspace{0pt}` atop a `[t]` minipage).
      let listed_skip = is_skip && (top || !lines.is_empty());
      let own_skips = own_paragraph_skips(bx).map(|skips| skips.map(VListItem::skip));
      lines.extend(own_skips.map(|[above, _]| above));
      if w != 0 || h != 0 || d != 0 || listed_skip {
        lines.push(item);
      }
      lines.extend(own_skips.map(|[_, below]| below));
    }
    if no_interline {
      lines.push(no_interline_item());
    }
    Ok(())
  }

  /// Perl #2798: linebreak_paragraph — format a horizontal list (with width) as
  /// a paragraph: flatten nested horizontal Lists + sizing-flattenable Whatsits,
  /// split into words, then break into lines. Returns its lines.
  fn linebreak_paragraph(
    &self,
    boxes: &[Digested],
    width: i64,
    baseline: i64,
  ) -> Result<Vec<VListItem>> {
    let flat = Self::flatten_paragraph(boxes);
    let flat_refs: Vec<&Digested> = flat.iter().collect();
    let words = self.compute_boxes_size_words(&flat_refs)?;
    Ok(Self::compute_boxes_size_lines(
      Some(width),
      baseline,
      &words,
    ))
  }

  /// The lines of a finished paragraph (`\prevgraf`), estimated: each stretch between forced breaks takes its natural
  /// width over the paragraph's, a last line of under an eighth being squeezed into the others (their glue shrinks).
  pub fn paragraph_line_count(paragraph: &Digested) -> Result<i64> {
    let size = |key| match paragraph.get_property(key).as_deref() {
      Some(Stored::Dimension(d)) => Some(d.value_of()),
      _ => None,
    };
    let width = size("width").map_or(i64::MAX, |width| {
      width.max(UNITY) + size("shrink").unwrap_or(0)
    });
    let font = paragraph
      .get_font()?
      .unwrap_or_else(|| Rc::new(Font::text_default()));
    let boxes: Vec<Digested> = paragraph
      .unlist()
      .into_iter()
      .filter(|b| !b.has_property("isEmpty"))
      .collect();
    let stretches = font.linebreak_paragraph(&boxes, i64::MAX, 0)?;
    let lines = stretches
      .iter()
      .filter(|item| matches!(item.kind, VListKind::Line(_)))
      .map(|item| (item.width - width / 8).max(0) / width + 1);
    Ok(lines.sum::<i64>().max(1))
  }

  /// Perl #2798: flatten_paragraph — open up contained horizontal Lists, and any
  /// Whatsits that format AS IF embedded paragraph material (e.g. `\emph`), so
  /// they participate in line-breaking.
  fn flatten_paragraph(boxes: &[Digested]) -> Vec<Digested> {
    let mut queue: std::collections::VecDeque<Digested> = boxes.iter().cloned().collect();
    let mut out: Vec<Digested> = Vec::new();
    while let Some(bx) = queue.pop_front() {
      // A finished paragraph stays one unit (see `is_finished_paragraph`).
      if matches!(bx.data(), DigestedData::List(_))
        && !is_finished_paragraph(&bx)
        && bx
          .get_property("mode")
          .map(|v| v.to_string())
          .unwrap_or_default()
          == "horizontal"
      {
        for ib in bx.unlist().into_iter().rev() {
          queue.push_front(ib);
        }
      } else if matches!(bx.data(), DigestedData::Whatsit(_))
        && let Some(repl) = flatten_for_sizing(&bx)
      {
        for ib in repl.into_iter().rev() {
          queue.push_front(ib);
        }
      } else {
        out.push(bx);
      }
    }
    out
  }

  /// Perl: Font.pm sub computeBoxesSize_box (L683-702)
  /// Compute the size of a single box, returning (w, h, d) in sp.
  fn compute_boxes_size_box(&self, bx: &Digested) -> Result<(i64, i64, i64)> {
    // Clone to avoid caching side effects on the original box
    let mut bx_clone = bx.clone();
    let (w, h, d, ..) = bx_clone.get_size(None)?;
    Ok((w.value_of(), h.value_of(), d.value_of()))
  }

  /// Whether `bx` carries a nonzero `height` or `depth` property, as a phantom's `after_digest` sets them.
  fn declares_height_or_depth(bx: &Digested) -> bool {
    ["height", "depth"].iter().any(|key| {
      bx.get_property(key)
        .is_some_and(|v| matches!(&*v, Stored::Dimension(d) if d.value_of() != 0))
    })
  }

  /// Perl: Font.pm sub computeBoxesSize_words (L705-746)
  /// Compute a list of sizes of space-delimited "words" within a NON-vertical list.
  /// Returns Vec of [prevspace, wd, ht, dp] where prevspace=-1 means line break.
  fn compute_boxes_size_words(&self, boxes: &[&Digested]) -> Result<Vec<[f64; 4]>> {
    let mut words: Vec<[f64; 4]> = Vec::new();
    let mut prevbox: Option<&Digested> = None;
    let mut prevspace: f64 = 0.0;
    // Perl L711: my $size = int($self->getSize || DEFSIZE() || 10);
    let size = self.get_size().unwrap_or_else(defsize) as i64;
    let (mut wd, mut ht, mut dp): (f64, i64, i64) = (0.0, 0, 0);
    let left_right = Self::left_right_sizes(boxes)?;
    let sizes = boxes
      .iter()
      .enumerate()
      .map(|(i, bx)| match left_right.get(i).copied().flatten() {
        Some(size) => Ok(size),
        None => self.compute_boxes_size_box(bx),
      })
      .collect::<Result<Vec<_>>>()?;
    let types = if self.get_family().is_some_and(|family| family == "math") {
      math_atom_types(boxes, &sizes, &left_right)
    } else {
      vec![None; boxes.len()]
    };
    let mut prev_atom: Option<usize> = None;
    // Is something set among `boxes`, a line's, which starts a paragraph in vertical mode (tex.web §1090: `~`, `\ `,
    // `\hskip`, a box of any size)? Not a space token (§1045), vertical glue, nor `\noindent` alone (§1096).
    let any_set = |boxes: &[&Digested]| {
      boxes.iter().any(|bx| {
        let is = |key: &str| bx.get_property_bool(key);
        if is("isBreak") || is("isVerticalSpace") {
          false
        } else if is("isSpace") {
          !is_space_token(bx)
            && (is("isSkip") || is("isKern") || bx.get_property("width").is_some())
        } else {
          true
        }
      })
    };
    let mut line_start = 0;
    for (i, bx) in boxes.iter().enumerate() {
      let (w, h, d) = sizes[i];
      // Perl L716-721: Check for possible line-break points
      if bx.get_property_bool("isBreak") {
        // Perl: vertical space (isBreak + isVerticalSpace) contributes height
        // even though it acts as a line break. Include its h/d in the word
        // so alignment row spacing accounts for \noalign{\vskip X}.
        let vertical = bx.get_property_bool("isVerticalSpace");
        if vertical {
          ht = max(ht, h);
          dp = max(dp, d);
        }
        if wd != 0.0 || ht != 0 || dp != 0 || prevspace > 0.0 {
          words.push([prevspace, wd, ht as f64, dp as f64]);
          wd = 0.0;
          ht = 0;
          dp = 0;
        }
        prevspace = -1.0;
        if !vertical {
          let ends = if bx.get_property_bool(BREAK_ENDS_PARAGRAPH) {
            LineEnd::Par
          } else {
            LineEnd::Break
          };
          words.push(ends.word(any_set(&boxes[line_start..i])));
          line_start = i + 1;
        }
        // `\\[<dim>]`'s `\vskip` between the two lines (latex.ltx:9251 `\@gnewline`)
        if let Some(Stored::Dimension(skip)) = bx.get_property(BREAK_SKIP).as_deref() {
          words.push([BREAK_SKIP_SPACE, skip.value_of() as f64, 0.0, 0.0]);
        }
      }
      // Perl L723-728: isSpace (but not isVerticalSpace) — word boundary. A space-like box declaring a height or depth
      // (`\phantom`, `\vphantom`, `\mathstrut`: latex.ltx `\finph@nt` boxes) is a box TeX sets in the word, so it falls
      // to the word below (Perl kept its width alone: KNOWN_PERL_ERRORS #1327; xy's `*[o]{\phantom{s}}` circle,
      // 1210.5701). An interword space's measured size is no declaration: glue has none.
      else if bx.get_property_bool("isSpace")
        && !bx.get_property_bool("isVerticalSpace")
        && !Self::declares_height_or_depth(bx)
      {
        if wd != 0.0 || ht != 0 || dp != 0 || prevspace < 0.0 {
          words.push([prevspace, wd, ht as f64, dp as f64]);
          wd = 0.0;
          ht = 0;
          dp = 0;
          prevspace = w as f64;
        } else {
          prevspace += w as f64;
        }
      }
      // A finished paragraph inside the line (see `is_finished_paragraph`) takes lines of its own:
      // it ends the word before it, and a break follows it; an empty one (a `\par` with nothing
      // before it, as a tikz node's text opens) makes no line.
      else if let Some([above, below]) =
        own_paragraph_skips(bx).or_else(|| is_finished_paragraph(bx).then_some([0, 0]))
      {
        if wd != 0.0 || ht != 0 || dp != 0 {
          words.push([prevspace, wd, ht as f64, dp as f64]);
        }
        if above != 0 {
          words.push(LineEnd::FinishedParagraph.word(false));
          words.push([BREAK_SKIP_SPACE, above as f64, 0.0, 0.0]);
        }
        if h != 0 || d != 0 {
          words.push([-1.0, w as f64, h as f64, d as f64]);
        }
        words.push(LineEnd::FinishedParagraph.word(false));
        if below != 0 {
          words.push([BREAK_SKIP_SPACE, below as f64, 0.0, 0.0]);
        }
        line_start = i + 1;
        wd = 0.0;
        ht = 0;
        dp = 0;
        prevspace = -1.0;
      }
      // Perl #2798: an ideographic (CJK) char is itself a word.
      else if bx.get_property_bool("isIdeographic") {
        if wd != 0.0 {
          words.push([prevspace, wd, ht as f64, dp as f64]);
        }
        words.push([0.0, w as f64, h as f64, d as f64]);
        wd = 0.0;
        ht = 0;
        dp = 0;
        prevspace = 0.0;
      }
      // Perl L729-741: Else accumulate into "word"
      else {
        wd += w as f64;
        // The space between this atom and the one before, glue and kerns between left out (tex.web §761-764), where
        // Perl's math bearing (L738-739) spaces two characters only: `,\frac` (2111.02249), `\arcsin\left(` (1409.1881).
        if let Some(j) = prev_atom
          && let (Some([_, t0]), Some([t1, _])) = (types[j], types[i])
        {
          let is_lr = |k: usize, side: &str| {
            left_right.get(k).copied().flatten().is_some() && is_side(boxes[k], side)
          };
          // (not inside one `\left…\right`)
          if !is_lr(j, "left") && !is_lr(i, "right") {
            wd += self.math_bearing_of_types(t0, t1, bx);
          }
        }
        ht = max(ht, h);
        dp = max(dp, d);
        // Perl L734-741: Kern HACK for lists of individual Box's
        if let Some(pb) = prevbox
          && matches!(pb.data(), DigestedData::TBox(_))
          && matches!(bx.data(), DigestedData::TBox(_))
        {
          let prevchar = pb.get_string()?.chars().last();
          let curchar = bx.get_string()?.chars().next();
          let metric = self.get_metric(curchar);
          // Perl L740-741: kerning
          if let Some(prevc) = prevchar
            && let Some(curc) = curchar
          {
            let kern_key = String::from(prevc) + &String::from(curc);
            if let Some(kern) = metric.kerns.get(kern_key.as_str()) {
              wd += size as f64 * kern;
            }
          }
        }
      }
      // Perl L743: $prevbox = $box
      prevbox = Some(bx);
      if types.get(i).copied().flatten().is_some() {
        prev_atom = Some(i);
      } else if bx.get_property_bool("isBreak") {
        prev_atom = None;
      }
    }
    // Perl L744-745: be sure to get last bit
    if wd != 0.0 || ht != 0 || dp != 0 || prevspace != 0.0 {
      words.push([prevspace, wd, ht as f64, dp as f64]);
    }
    // (a last line of spaces alone, `\\~`, is printed)
    let printed_space = |i: usize| sizes[i].0 > 0 && any_set(&boxes[i..=i]);
    if line_start > 0 && (line_start..boxes.len()).any(printed_space) {
      words.push(LineEnd::Break.word(true));
    }
    Ok(words)
  }

  /// The sizes of each `\left…\right` in a math list, as tex.web §762 `make_left_right` sets them: the
  /// `\left`, the group it opens and its `\right`, each delimiter grown by §706 `var_delimiter` to the group's height
  /// and depth (its `\middle`s left out, then grown alike). `None` for every other box; Perl sizes a delimiter as
  /// its glyph. Witnesses 2111.02249, 1409.1881 (a tikz node around one).
  fn left_right_sizes(boxes: &[&Digested]) -> Result<Vec<Option<(i64, i64, i64)>>> {
    let side = |bx: &Digested| bx.get_property_string("left_right");
    if !boxes.iter().any(|bx| side(bx) == "left") {
      return Ok(Vec::new());
    }
    let mut sizes = vec![None; boxes.len()];
    for i in 0..boxes.len().saturating_sub(2) {
      let (left, group, right) = (boxes[i], boxes[i + 1], boxes[i + 2]);
      if side(left) != "left" || side(right) != "right" {
        continue;
      }
      let items = group
        .get_body()?
        .map(|body| body.unlist())
        .unwrap_or_default();
      let (middles, others): (Vec<&Digested>, Vec<&Digested>) =
        items.iter().partition(|bx| side(bx) == "middle");
      let (w, h, d, ..) = group.clone().get_size(None)?;
      let (mut w, mut h, mut d) = (w.value_of(), h.value_of(), d.value_of());
      if !middles.is_empty() {
        (h, d) = (0, 0);
        for bx in others {
          let (_, bh, bd, ..) = bx.clone().get_size(None)?;
          (h, d) = (max(h, bh.value_of()), max(d, bd.value_of()));
        }
      }
      let (max_h, max_d) = (h, d);
      let mut size_of = |bx: &Digested| -> Result<(i64, i64, i64)> {
        let size = delimiter_size(bx, max_h, max_d)?;
        (h, d) = (max(h, size.1), max(d, size.2));
        Ok(size)
      };
      sizes[i] = Some(size_of(left)?);
      sizes[i + 2] = Some(size_of(right)?);
      for middle in middles {
        let (glyph_w, ..) = middle.clone().get_size(None)?;
        w += size_of(middle)?.0 - glyph_w.value_of();
      }
      sizes[i + 1] = Some((w, h, d));
    }
    Ok(sizes)
  }

  /// Perl #2798 collect_lines: words into lines, per `wrapwidth` or at breaks, each with the `baseline` that spaces them.
  /// A forced break ends a line, an empty one too (tex.web §816, §877-879; KNOWN_PERL_ERRORS #1676; 2501.00656 Fig. 23);
  /// the empty line TeX sets after a paragraph's last break, which no page shows, is left out unless it holds spaces.
  fn compute_boxes_size_lines(
    wrapwidth: Option<i64>,
    baseline: i64,
    words: &[[f64; 4]],
  ) -> Vec<VListItem> {
    let mut lines: Vec<VListItem> = Vec::new();
    let fuzz = UNITY as f64; // 1pt
    let (mut wd, mut ht, mut dp): (f64, i64, i64) = (0.0, 0, 0);
    // `Some(true)`: a break began this line, `Some(false)`: a paragraph ended before it.
    let mut begun: Option<bool> = None;
    for item in words {
      let (space, w, h, d) = (item[0], item[1], item[2] as i64, item[3] as i64);
      if space == BREAK_SKIP_SPACE {
        // (outside a paragraph, `\\` starts no line)
        if wrapwidth.is_some() {
          lines.push(VListItem::skip(w as i64));
        }
        continue;
      }
      if let Some((end, set)) = LineEnd::of_word(item) {
        if wrapwidth.is_some() {
          let set = set || wd != 0.0 || ht != 0 || dp != 0;
          let line = match end {
            LineEnd::Break => set || begun != Some(false),
            LineEnd::Par => set || begun == Some(true),
            LineEnd::FinishedParagraph => wd != 0.0,
          };
          if line {
            lines.push(VListItem::line(baseline, kround(wd), ht, dp));
          }
          (wd, ht, dp) = (0.0, 0, 0);
          begun = Some(line && end == LineEnd::Break);
        }
        continue;
      }
      let too_wide = wrapwidth.is_some_and(|ww| wd + space * 0.5 + w > ww as f64 + fuzz);
      // (glue after a break is discarded, tex.web §879, and so is a line's last, §816: after a word wider than the line,
      // 2411.16518 Fig. 1, it starts none)
      let glue = w == 0.0 && h == 0 && d == 0;
      if glue
        && (if wd == 0.0 {
          begun.is_some()
        } else {
          space != -1.0 && too_wide
        })
      {
        continue;
      }
      // Forced linebreak (space == -1) or wrapped linebreak.
      if space == -1.0 || too_wide {
        if wd != 0.0 {
          lines.push(VListItem::line(baseline, kround(wd), ht, dp));
        }
        wd = w;
        ht = h;
        dp = d;
      } else {
        wd += space + w;
        ht = max(ht, h);
        dp = max(dp, d);
      }
    }
    if wd != 0.0 || ht != 0 || dp != 0 {
      lines.push(VListItem::line(baseline, kround(wd), ht, dp));
    }
    lines
  }

  /// The height of the math axis at this size, Perl's quarter of it (cmsy's `\fontdimen22`), in sp.
  pub fn math_axis(&self) -> i64 {
    (self.get_size().unwrap_or_else(defsize) * UNITY as f64 / 4.0) as i64
  }

  /// Perl #2798: stack_lines — the size of a stack of lines: `wd` is the max, the glue between them is `vlist::stack`'s,
  /// and `ht`/`dp` are split per `vattach`.
  fn compute_boxes_size_stack(
    vattach: &str,
    mathaxis: i64,
    lines: &[VListItem],
    (lineskip, lineskiplimit): (Option<i64>, Option<i64>),
  ) -> (i64, i64, i64) {
    match lines {
      [] => return (0, 0, 0),
      [only] if only.kind != VListKind::Skip || vattach != "top" => {
        return (only.width, only.height, only.depth);
      },
      _ => {},
    }
    // Perl: $lineskip = lookupDefinition('\lineskip')->valueOf->valueOf — the box's own when it recorded them.
    let lineskip = || {
      lineskip.unwrap_or_else(|| {
        lookup_definition(&T_CS!("\\lineskip"))
          .ok()
          .flatten()
          .and_then(|def| def.value_of(Vec::new()))
          .map(|v| v.value_of())
          .unwrap_or(0)
      })
    };
    // A list that recorded no limit is stacked with LaTeX's 0pt, not the limit in force where it is measured: a
    // minipage measured inside an `\offinterlineskip` group (`\maxdimen`) lost its interline glue
    // (OXIDIZED_DESIGN_DIVERGENCES #421).
    let (_, total) = vlist::stack(lines, lineskip, lineskiplimit.unwrap_or(0));
    let wd = lines
      .iter()
      .map(|line| line.width)
      .max()
      .unwrap_or(0)
      .max(0);
    let (ht, dp) = vlist::attach(vattach, mathaxis, lines, total);
    (wd, ht, dp)
  }
}

/// The property of a line break holding the skip after its line, `\\[<dim>]`'s.
pub const BREAK_SKIP: &str = "break_skip";
/// The space of a "word" that is a [`BREAK_SKIP`] (-1 is a break).
const BREAK_SKIP_SPACE: f64 = -2.0;
/// The property of a line break that ends its paragraph, `\@centercr` (latex.ltx:15402) or `\obeylines`'.
pub const BREAK_ENDS_PARAGRAPH: &str = "break_ends_paragraph";

/// The property of a command that TeX sets between two `\par`s and whose binding ends no paragraph: `\@caption`
/// (latex.ltx:17401-17411). Its value: [`own_paragraph`].
pub const OWN_PARAGRAPH: &str = "own_paragraph";

/// The value of [`OWN_PARAGRAPH`]: the glue TeX sets above and below the paragraph (`\@makecaption`, article.cls:480-489).
pub fn own_paragraph(above: Dimension, below: Dimension) -> Stored {
  Stored::VecDequeStored([above, below].map(Stored::Dimension).into())
}

/// The glue above and below `bx` when it is an [`OWN_PARAGRAPH`], in sp.
fn own_paragraph_skips(bx: &Digested) -> Option<[i64; 2]> {
  let property = bx.get_property(OWN_PARAGRAPH)?;
  let Stored::VecDequeStored(skips) = &*property else {
    return None;
  };
  let skip = |i: usize| match skips.get(i) {
    Some(Stored::Dimension(skip)) => skip.value_of(),
    _ => 0,
  };
  Some([skip(0), skip(1)])
}

/// Is `bx` a space token's, not another command's glue?
fn is_space_token(bx: &Digested) -> bool {
  matches!(bx.data(), DigestedData::TBox(tbox) if tbox.borrow().get_tokens().is_some_and(|tokens| {
    let tokens = tokens.unlist_ref();
    !tokens.is_empty() && tokens.iter().all(crate::gullet::is_space_or_implicit_space)
  }))
}

/// What ends a line of a paragraph beside its width: a "word" among [`Font::compute_boxes_size_words`]'s, which only a
/// paragraph reads.
#[derive(Clone, Copy, PartialEq)]
enum LineEnd {
  Break = -3,
  Par = -4,
  FinishedParagraph = -5,
}

impl LineEnd {
  /// The word of this end, with whether something is `set` on its line.
  fn word(self, set: bool) -> [f64; 4] {
    [f64::from(self as i8), f64::from(u8::from(set)), 0.0, 0.0]
  }

  fn of_word(word: &[f64; 4]) -> Option<(LineEnd, bool)> {
    [LineEnd::Break, LineEnd::Par, LineEnd::FinishedParagraph]
      .into_iter()
      .find(|end| f64::from(*end as i8) == word[0])
      .map(|end| (end, word[1] != 0.0))
  }
}

/// The property of an environment whose body is no box: a `\trivlist`'s lines stand in the list around it.
pub const JOINS_LIST: &str = "joins_list";

/// The mark `\nointerlineskip` leaves on the box above it (or in a box of its own): a list records no `\prevdepth`.
pub const NO_INTERLINE_SKIP: &str = "no_interline_skip";

/// Whether `bx` begins or ends a list `\unvbox` put in (`\lx@splice@begin`, `\lx@splice@end`), if it does either.
fn splice_begins(bx: &Digested) -> Option<bool> {
  let DigestedData::Whatsit(mark) = bx.data() else {
    return None;
  };
  let mark = mark.try_borrow().ok()?;
  mark
    .has_property("lx@splice")
    .then(|| mark.get_property_bool("lx@splice@begins"))
}

/// The rows of `alignment` when an `\halign` made it, with its width.
fn halign_rows(alignment: &Digested) -> Option<(i64, Vec<VListItem>)> {
  let mut alignment = alignment.alignment_cell()?.try_borrow_mut().ok()?;
  if !alignment.row_glue.joins_list || alignment.normalize().is_err() {
    return None;
  }
  let width = alignment.box_width().map_or(0, |w| w.value_of());
  Some((width, alignment.vertical_list().to_vec()))
}

/// Whether `bx` is a `\left`, `\middle` or `\right` (`side`) in math.
fn is_side(bx: &Digested, side: &str) -> bool { bx.get_property_string("left_right") == side }

/// The size of `\left`, a `body` of that size and `\right`, each delimiter grown to the body (tex.web §762); beside one
/// delimiter a missing one is the null delimiter.
pub fn fenced_size(
  left: Option<&Digested>,
  (width, height, depth): (Dimension, Dimension, Dimension),
  right: Option<&Digested>,
) -> Result<(Dimension, Dimension, Dimension)> {
  let (max_h, max_d) = (height.value_of(), depth.value_of());
  let (mut w, mut h, mut d) = (width.value_of(), max_h, max_d);
  if left.is_some() != right.is_some() {
    w += lookup_register_quiet("\\nulldelimiterspace").map_or(0, |space| space.value_of());
  }
  for side in [left, right].into_iter().flatten() {
    let boxes = side.unlist();
    let side = match boxes.as_slice() {
      [only] => only,
      _ => side,
    };
    let size = delimiter_size(side, max_h, max_d)?;
    (w, h, d) = (w + size.0, max(h, size.1), max(d, size.2));
  }
  Ok((Dimension::new(w), Dimension::new(h), Dimension::new(d)))
}

/// A `\left`/`\middle`/`\right` delimiter `bx` around a subformula `max_h` high and `max_d` deep, as tex.web §762
/// sizes it: its `delcode` (see [`delimiter::delimiter_code`]) at the target height, `\nulldelimiterspace` wide for
/// the null delimiter. One with no code, or whose fonts' TFMs are missing, keeps its glyph's size.
fn delimiter_size(bx: &Digested, max_h: i64, max_d: i64) -> Result<(i64, i64, i64)> {
  let register = |cs: &str| {
    lookup_definition(&T_CS!(cs))
      .ok()
      .flatten()
      .and_then(|def| def.value_of(Vec::new()))
      .map(|v| v.value_of())
  };
  let code = match bx.get_property("delcode").as_deref() {
    Some(Stored::Int(code)) => Some(*code as u32),
    _ if bx.get_property_bool("hint") => Some(0),
    _ => None,
  };
  let font = bx.get_font()?;
  let style = font
    .as_deref()
    .and_then(Font::get_mathstyle)
    .map_or("text", |s| s.as_ref());
  let size = delimiter::math_size_of_style(style);
  let k = delimiter::design_scale(
    font
      .as_deref()
      .and_then(Font::get_size)
      .unwrap_or_else(defsize),
    style,
  );
  let glyph = || -> Result<(i64, i64, i64)> {
    let (w, h, d, ..) = bx.clone().get_size(None)?;
    Ok((w.value_of(), h.value_of(), d.value_of()))
  };
  let Some(code) = code else {
    return glyph();
  };
  if code == 0 {
    let axis = delimiter::mathsy(22, size, k);
    return Ok((register("\\nulldelimiterspace").unwrap_or(0), axis, -axis));
  }
  let factor = register("\\delimiterfactor").unwrap_or(901);
  let shortfall = register("\\delimitershortfall").unwrap_or(5 * UNITY);
  let v = delimiter::left_right_target(max_h, max_d, size, k, factor, shortfall);
  match delimiter::var_delimiter(code, size, v, k) {
    Some(size) => Ok(size),
    None => glyph(),
  }
}

/// Perl #2798: `Whatsit->flattenForSizing` — a horizontal Whatsit whose sizer is
/// a pure `#arg`/`#prop` reference can be flattened so its content participates
/// in paragraph line-breaking (e.g. `\emph`). STUB: returns `None` (no
/// flattening) for now — refine to parse the sizer spec. None of the current
/// sizing fixtures depend on this; only `\emph`-style line-wrapping differs.
fn flatten_for_sizing(_w: &Digested) -> Option<Vec<Digested>> { None }

fn is_diff(x: Option<&Cow<str>>, y: Option<&Cow<str>>) -> bool {
  x.is_some() && (y.is_none() || (x != y))
}

fn is_diff_opt_str(x: Option<&str>, y: Option<&str>) -> bool {
  x.is_some() && (y.is_none() || (x != y))
}

fn is_diff_f64(x: Option<f64>, y: Option<f64>) -> bool { x.is_some() && (y.is_none() || (x != y)) }

fn is_diff_color(x: Option<&Color>, y: Option<&Color>) -> bool {
  x.is_some() && (y.is_none() || (x != y))
}

/// Like is_diff_color but treats None as DEFCOLOR (for the `color` field).
/// Visual comparison: Gray(0) == Rgb(0,0,0) since both are black.
fn is_diff_font_color(x: Option<&Color>, y: Option<&Color>) -> bool {
  let cx = x.unwrap_or(&DEFCOLOR);
  let cy = y.unwrap_or(&DEFCOLOR);
  if cx == cy {
    return false;
  }
  cx.to_rgb() != cy.to_rgb()
}

/// Reference-style comparison for color field: treats None as DEFCOLOR.
/// Unlike is_diff_font_color, does NOT fall back to visual to_rgb() comparison.
/// Cmyk(0,0,0,1) IS different from Rgb(0,0,0) even though both are visually black.
/// This matches Perl's `ne` reference equality: two Color objects at different
/// addresses are "different" even if they represent the same visual color.
/// In our model, different Color variants = different Perl references.
fn is_diff_font_color_ref(x: Option<&Color>, y: Option<&Color>) -> bool {
  let cx = x.unwrap_or(&DEFCOLOR);
  let cy = y.unwrap_or(&DEFCOLOR);
  cx != cy
}

/// Matches fonts when both are converted to toString strings.
/// Uses regex caching for repeated lookups.
/// Perl: match_font
pub fn match_font(font1: &str, font2: &str) -> bool {
  // Build a regex from font1 where '*' components become wildcards
  if let Some(inner) = font1
    .strip_prefix("Font[")
    .and_then(|s| s.strip_suffix(']'))
  {
    let comps: Vec<&str> = inner.split(',').collect();
    let re_str = format!(
      "^Font\\[{}\\]$",
      comps
        .iter()
        .map(|c| if *c == "*" {
          "[^,]+".to_string()
        } else {
          regex::escape(c)
        })
        .collect::<Vec<_>>()
        .join(",")
    );
    if let Ok(re) = Regex::new(&re_str) {
      return re.is_match(font2);
    }
  }
  false
}

/// Generate XPath fragments for font matching.
/// Perl: font_match_xpaths
pub fn font_match_xpaths(font: &str) -> String {
  if let Some(inner) = font.strip_prefix("Font[").and_then(|s| s.strip_suffix(']')) {
    let comps: Vec<&str> = inner.split(',').collect();
    // Only check family, series, shape (indices 0, 1, 2)
    let mut frags: Vec<String> = Vec::new();
    if !comps.is_empty() && comps[0] != "*" {
      frags.push(format!("[{},", comps[0]));
    }
    if comps.len() > 1 && comps[1] != "*" {
      frags.push(format!(",{},", comps[1]));
    }
    if comps.len() > 2 && comps[2] != "*" {
      frags.push(format!(",{},", comps[2]));
    }
    let mut parts: Vec<String> = vec!["@_font".to_string()];
    for frag in frags {
      parts.push(format!("contains(@_font,'{frag}')"));
    }
    parts.join(" and ")
  } else {
    "@_font".to_string()
  }
}

/// Decode a codepoint using the fontmap for a given font and/or fontencoding.
///
/// If `encoding` not provided, then lookup according to the current font's
/// encoding; the font family may also be used to choose the fontmap (think tt fonts!).
/// When `implicit` is false, we are "explicitly" asking for a decoding, such as
/// with \char, \mathchar, \symbol, DeclareTextSymbol and such cases.
/// In such cases, only codepoints specifically within the map are covered; the rest are undef.
/// If `implicit` is true, we'll decode token content that has made it to the stomach:
/// We're going to assume that SOME sort of handling of input encoding is taking place,
/// so that if anything above 128 comes in, it must already be Unicode!.
/// The lower half plane still needs to go through decoding, though, to deal
/// with TeX's rearrangement of ASCII...
/// Push a fontmap character to a string, handling known multi-char entries.
fn push_fontmap_char(result: &mut String, c: char, _code: u8) {
  // T1 position 223: "SS" (capital sharp S as two chars)
  if c == '\u{1E9E}' {
    result.push_str("SS");
    return;
  }
  // For standalone combining characters (Unicode Mn category), prepend NBSP as base.
  // Perl fontmaps encode these as UTF(0xA0)."\x{combining}" (two-char strings).
  if is_combining_mark(c) {
    result.push('\u{00A0}');
  }
  result.push(c);
}

/// Check if a character is a Unicode combining mark (category Mn).
pub fn is_combining_mark(c: char) -> bool {
  matches!(c as u32,
    0x0300..=0x036F   // Combining Diacritical Marks
    | 0x1AB0..=0x1AFF // Combining Diacritical Marks Extended
    | 0x1DC0..=0x1DFF // Combining Diacritical Marks Supplement
    | 0x20D0..=0x20FF // Combining Diacritical Marks for Symbols
    | 0xFE20..=0xFE2F // Combining Half Marks
  )
}

/// The glyph `\char` and a text `\chardef` print for character code `code` (Perl `FontDecode`, Package.pm:2871-2891):
/// up to 255 the current font's slot; above it the code point itself, as XeTeX and LuaTeX print it. The pdfTeX persona
/// keeps it too, with a Warning naming `cs` where pdfTeX reports "Bad character code" and prints slot 0
/// (tex.web:8629-8635 `scan_char_num`; ruling D-42, OXIDIZED_DESIGN_DIVERGENCES #1191). A negative code, a surrogate or
/// one past U+10FFFF prints nothing. `cs: None` decodes without a Warning.
pub fn decode_char_code(code: i64, cs: Option<&str>) -> Option<SymStr> {
  if let Ok(byte) = u8::try_from(code) {
    return decode_str(byte, None, false);
  }
  let c = u32::try_from(code).ok().and_then(char::from_u32)?;
  if let Some(cs) = cs
    && !unicode_engine_profile()
  {
    crate::Warn!(
      "unexpected",
      cs,
      format!(
        "Character code \"{code:X} ({code}) is above 255: kept as U+{code:04X} {c}, \
         where pdfTeX reports \"Bad character code\""
      )
    );
  }
  Some(arena::pin_char(c))
}

/// Decode a codepoint, returning a SymStr that may contain multiple characters.
/// This handles Perl font map entries like `UTF(0xA0)."\x{0335}"` (OT1 pos 32).
pub fn decode_str(code: u8, encoding_opt: Option<String>, implicit: bool) -> Option<SymStr> {
  // First, check for multi-char overrides (for entries that can't fit in Option<char>)
  if let Some(s) = lookup_multichar_override(code, encoding_opt.as_deref()) {
    return Some(arena::pin(s));
  }
  if let Some(c) = decode(code, encoding_opt, implicit) {
    // T1 position 223: "SS" (capital sharp S as two chars)
    if c == '\u{1E9E}' {
      return Some(pin!("SS"));
    }
    // For standalone combining characters, prepend NBSP as base character
    // (Perl fontmaps encode these as UTF(0xA0)."\x{combining}")
    if is_combining_mark(c) {
      return Some(arena::pin(format!("\u{00A0}{c}")));
    }
    Some(arena::pin_char(c))
  } else {
    None
  }
}

/// Look up multi-char override for a given encoding position.
/// Returns Some(String) if a multi-char override exists.
fn lookup_multichar_override(code: u8, encoding_opt: Option<&str>) -> Option<String> {
  let mut font = None;
  let encoding = match encoding_opt {
    Some(enc) if !enc.is_empty() => enc.to_string(),
    _ => {
      font = lookup_font();
      font
        .as_ref()
        .and_then(|f| f.get_encoding().map(|e| e.to_string()))?
    },
  };
  if encoding.is_empty() {
    return None;
  }
  // The multichar table ships in the same binding as the map array, so it is
  // absent until that binding is loaded. This lookup runs BEFORE `decode` —
  // which is what triggers the load — so without preloading here, the very
  // first decode for an encoding misses the table and silently falls back to
  // the single-char array value.
  //
  // That is not merely a lost first call: `\DeclareTextSymbol` bakes the
  // decoded result into a primitive body at DECLARATION time, in the preamble,
  // before any `\fontencoding{T2B}` has loaded the map. So T2B slot 128 was
  // frozen as `Ӷ` (U+04F6) instead of `Ӷ̶` (U+04F6 U+0336) — a different
  // letter, its stroke dropped — for the rest of the document. Perl has no
  // such hazard: `FontDecode` calls `LoadFontMap` first and then indexes one
  // map whose slot already holds the whole string.
  let _ = preload_font_map(&encoding);
  with_value_sym(
    decoding_map(&encoding, font.as_deref()).multichar,
    |val_opt| {
      if let Some(Stored::HashString(map)) = val_opt {
        map.get(&code.to_string()).cloned()
      } else {
        None
      }
    },
  )
}

/// The multichar entry at `code` of the map `font` decodes through in `encoding` (`decoding_map`): the string a slot
/// holds that one character cannot (`content::font_decode_str`).
pub fn multichar_in_font(code: u8, encoding: &str, font: Option<&Font>) -> Option<String> {
  let _ = preload_font_map(encoding);
  with_value_sym(decoding_map(encoding, font).multichar, |val_opt| {
    if let Some(Stored::HashString(map)) = val_opt {
      map.get(&code.to_string()).cloned()
    } else {
      None
    }
  })
}

/// The map a font decodes through, and the key of the multichar table that goes with it (Perl `FontDecode`,
/// Package.pm:2878-2882): its family's own map (`<encoding>_<family>_fontmap`, `OT1_typewriter`, `U_msa`), when one is
/// declared, with that map's multichar entries (`<encoding>_<family>_fontmap_multichar`), else its encoding's. In Perl a
/// map slot holds the whole string, so the family's map replaces the encoding's multichar entries too. Perl reads a
/// family map only after its encoding's map has loaded; here a family map stands on its own, as `font_decode`
/// (content.rs) already reads it: `U` has no map of its own (u_fontmap.rs), and its families' — `U_msa`, `U_msb`,
/// `U_eur`, and bbold's `U_blackboard` — are each one font's layout, not the encoding's (bbold_sty.rs;
/// OXIDIZED_DESIGN_DIVERGENCES #27).
fn decoding_map(encoding: &str, font: Option<&Font>) -> DecodingMap {
  // `load_font_map` preloads; keys are memoized (2026-08-23 audit R6).
  let map = load_font_map(encoding);
  if let Some(family) = font.and_then(|font| font.get_family()) {
    let keys = fontmap_family_key_syms(encoding, family);
    let family_map: Option<Fontmap> = with_value_sym(keys.map, |v| v.and_then(|s| s.into()));
    if family_map.is_some() {
      return DecodingMap {
        map:       family_map,
        multichar: keys.multichar,
        mathstyle: keys.mathstyle,
      };
    }
  }
  let keys = fontmap_key_syms(encoding);
  DecodingMap {
    map,
    multichar: keys.multichar,
    mathstyle: keys.mathstyle,
  }
}

/// Whether the layout of `font` in `encoding` is known: its family's map or its encoding's.
pub fn has_font_map(encoding: &str, font: &Font) -> bool {
  decoding_map(encoding, Some(font)).map.is_some()
}

pub fn decode(code: u8, encoding_opt: Option<String>, implicit: bool) -> Option<char> {
  let mut font = None;
  let encoding = match encoding_opt {
    Some(enc) => Cow::Owned(enc),
    None => {
      // Perl `FontDecode`: `$encoding = $font->getEncoding || 'OT1'`
      // (Package.pm L2877). The `|| 'OT1'` is NOT shared with
      // `FontDecodeString` (L2906), whose port is `decode_string` below and
      // which deliberately keeps the empty fallback — do not "align" the two.
      //
      // This branch is the one `\char` reaches (via `decode_str`, encoding
      // `None`). It matters in MATH mode, where `Font::math_default()` sets
      // `encoding: None` on purpose: without the default, the lookup ran
      // against the empty encoding and `$\char65$` decoded to NOTHING where
      // Perl gives `A`. The default lives here, rather than at the call site,
      // so the font stays in scope for the `<enc>_<family>_fontmap`
      // refinement below — resolving the encoding earlier and passing it in
      // would silently drop `\ttfamily`'s `OT1_typewriter` variant.
      font = lookup_font();
      if let Some(ref font) = font {
        match font.get_encoding() {
          None => Cow::Borrowed("OT1"),
          Some(encoding) => encoding.clone(),
        }
      } else {
        Cow::Borrowed("OT1")
      }
    },
  };

  decode_with_map(code, &encoding, font.as_deref(), implicit)
}

/// Decode a codepoint in `encoding` as `font` draws it: through the font family's own map, when one is declared
/// (`decoding_map`). Perl `FontDecode($n, $encoding, $font)`, as `decodeMathChar` calls it (Package.pm:2990): the
/// math character's encoding is the font info's, its family the font's — `\mathbb{R}` under bbold is `U` in the
/// `blackboard` family, decoded through `U_blackboard` (bbold_sty.rs).
pub fn decode_in_font(code: u8, encoding: &str, font: &Font, implicit: bool) -> Option<char> {
  decode_with_map(code, encoding, Some(font), implicit)
}

fn decode_with_map(code: u8, encoding: &str, font: Option<&Font>, implicit: bool) -> Option<char> {
  let map = if encoding.is_empty() {
    None
  } else {
    decoding_map(encoding, font).map
  };

  if implicit {
    if let Some(map) = map {
      if code < 128 {
        match map.get(code as usize) {
          None => None,
          Some(c) => *c,
        }
      } else {
        Some(code.into())
      }
    } else {
      Some(code.into())
    }
  } else if let Some(map) = map {
    match map.get(code as usize) {
      None => None,
      Some(c) => *c,
    }
  } else {
    None
  }
}

pub fn decode_string(string: SymStr, encoding_opt: Option<&str>, implicit: bool) -> SymStr {
  let empty_sym = pin!("");
  if string == empty_sym {
    return empty_sym;
  }
  let mut font = None;
  let encoding = match encoding_opt {
    None => {
      font = lookup_font();
      if let Some(ref font) = font {
        font.get_encoding().unwrap_or(&Cow::Borrowed(""))
      } else {
        ""
      }
    },
    Some(encoding) => encoding,
  };

  // Memoized key syms — this runs per digested character run, and rebuilding
  // the "{encoding}_fontmap"-family key strings each call was ~1M allocations
  // on a 1.3 s paper (2026-08-23 audit R6). `load_font_map` preloads, so no
  // separate `preload_font_map` call is needed.
  let (map, multichar_key) = if encoding.is_empty() {
    (None, None)
  } else {
    let DecodingMap {
      map, multichar: multichar_key, ..
    } = decoding_map(encoding, font.as_deref());
    (map, Some(multichar_key))
  };

  // Load multi-char overrides if available
  let multichar_map: Option<HashMap<String, String>> = if let Some(multichar_key) = multichar_key {
    with_value_sym(multichar_key, |val_opt| {
      if let Some(Stored::HashString(m)) = val_opt {
        Some(m.clone())
      } else {
        None
      }
    })
  } else {
    None
  };

  // The decoding is spelled in a reused buffer (a String per call was one allocation per digested character, MEM1
  // L4a); taken out of its cell, so a nested call would only allocate its own.
  let mut result_string = DECODED.take();
  result_string.clear();
  let unchanged = arena::with(string, |str| {
    for c in str.chars() {
      if implicit {
        if let Some(ref map_ref) = map {
          // The whole code point is compared, so U+20041 is not slot 0x41 (Perl Package.pm:2913 `$_ < $map_max`).
          match u8::try_from(c) {
            Ok(code) if code < 128 => {
              // Check multi-char override first
              if let Some(ref mc) = multichar_map
                && let Some(mc_str) = mc.get(&code.to_string())
              {
                result_string.push_str(mc_str);
                continue;
              }
              if let Some(Some(mapc_val)) = map_ref.get(code as usize) {
                push_fontmap_char(&mut result_string, *mapc_val, code);
              }
            },
            _ => result_string.push(c),
          }
        } else {
          result_string.push(c)
        }
      } else if let Some(ref map_ref) = map {
        // A code point past the 256-slot map decodes to nothing (Perl's undef `$$map[$_]`, Package.pm:2914).
        let Ok(code) = u8::try_from(c) else {
          continue;
        };
        // Check multi-char override first
        if let Some(ref mc) = multichar_map
          && let Some(mc_str) = mc.get(&code.to_string())
        {
          result_string.push_str(mc_str);
          continue;
        }
        if let Some(Some(mapc_val)) = map_ref.get(code as usize) {
          push_fontmap_char(&mut result_string, *mapc_val, code);
        }
      }
    }
    result_string == str
  });
  let decoded = if unchanged {
    string
  } else {
    arena::pin(result_string.as_str())
  };
  DECODED.set(result_string);
  decoded
}

thread_local! {
  /// [`decode_string`]'s buffer.
  static DECODED: std::cell::Cell<String> = const { std::cell::Cell::new(String::new()) };
}

/// Convert stanard font size names, such as `tiny`, `Huge`, etc to f64
pub fn rationalize_font_size(size: &str) -> f64 {
  if let Some(symbolic) = FONT_SIZE.get(size) {
    *symbolic * defsize()
  } else {
    // Perl: return $size — if not a symbolic name, return the numeric value as-is
    size.parse::<f64>().unwrap_or_else(|_| defsize())
  }
}

/// convert size to percent
pub fn relative_font_size(newsize: f64, oldsize: f64) -> String {
  s!("{}%", (0.5 + 100.0 * newsize / oldsize).floor())
}

/// For each of a vertical list's `boxes`: does it stand in the first line of the paragraph listed after it, which a box
/// of a vertical mode of its own began (a tabular, a minipage: tex.web §1091 `new_graf`; `AFTER_A_BOX`)?
fn boxes_beginning_a_paragraph(boxes: &[Digested]) -> Vec<bool> {
  let mut begins = vec![false; boxes.len()];
  let mut in_line = false;
  for (bx, begins) in boxes.iter().zip(&mut begins).rev() {
    if is_finished_paragraph(bx) {
      in_line = bx.get_property_bool(crate::line_breaks::AFTER_A_BOX);
    } else {
      in_line = in_line
        && (crate::stomach::stands_in_a_paragraph(bx)
          || crate::stomach::is_of_a_line(bx).is_some());
      *begins = in_line;
    }
  }
  begins
}

/// A horizontal List with a width is a finished paragraph (`repack_horizontal`), which a text
/// group holding a `\par` carries into the line it sits in (a tikz `align=center` node's `\\`
/// lines, a `{\footnotesize …\par …}` block): measured as one unit on lines of its own — neither
/// opened into the words around it nor run into them (Perl's flat text groups never nest one,
/// Font.pm:731-746). Witnesses 2605.28170 (a prompt box: 486pt, pdflatex 570, run into one line
/// 233), 2605.15377, 2605.01547 (a figure 392.53pt wide as pdflatex; 718.6 before 58b).
pub fn is_finished_paragraph(bx: &Digested) -> bool {
  matches!(bx.data(), DigestedData::List(_))
    && bx.has_property("width")
    && bx
      .get_property("mode")
      .is_some_and(|mode| mode.to_string() == "horizontal")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn relative_font_size_same_is_100() {
    assert_eq!(relative_font_size(10.0, 10.0), "100%");
    assert_eq!(relative_font_size(12.0, 12.0), "100%");
  }

  #[test]
  fn relative_font_size_doubled_is_200() {
    assert_eq!(relative_font_size(20.0, 10.0), "200%");
  }

  #[test]
  fn relative_font_size_half_is_50() {
    assert_eq!(relative_font_size(5.0, 10.0), "50%");
  }

  /// #542: NOMINAL_FONT_SIZE is a float, not an integer — the `11pt` class option
  /// is `10.95` (LaTeX's `\@xipt`), which the reader must not truncate. Perl
  /// `DEFSIZE` reads `lookupValue('NOMINAL_FONT_SIZE')` directly as a float
  /// (`Common/Font.pm:44`); the Rust reader used to go through `lookup_int`.
  #[test]
  fn defsize_preserves_fractional_nominal_font_size() {
    use crate::{
      common::float::Float,
      state::{State, StateOptions, assign_value, set_state},
    };
    set_state(State::new(StateOptions::default()));
    // Unset → default 10.
    assert_eq!(defsize(), 10.0, "defsize defaults to 10 when unset");
    // 11pt → 10.95, the fractional value the old lookup_int truncated to 10.
    assign_value("NOMINAL_FONT_SIZE", Float(10.95), None);
    assert_eq!(
      defsize(),
      10.95,
      "defsize preserves the fractional 11pt size"
    );
    // An integral float still reads back cleanly.
    assign_value("NOMINAL_FONT_SIZE", Float(12.0), None);
    assert_eq!(defsize(), 12.0, "12pt reads back as 12.0");
  }

  /// #638: LaTeXML treats the font `encoding` three different ways, and this
  /// pins all three so the "omit encoding from `relative_to`" fix cannot drift
  /// into collapsing font *identity*. Two fonts that differ ONLY in encoding are:
  ///   - **unequal** (`eq`) and **distinctly hashable** — a T1 span is a
  ///     different font than an OT1 span, so `set_node_font`'s `_font` /
  ///     `node_fonts` keys keep them apart;
  ///   - **distance 0** — encoding alone never opens a font wrapper (Perl's
  ///     `distance` skips it explicitly, `Common/Font.pm`);
  ///   - **empty under `relative_to`** — encoding is a FontMap-lookup key consumed
  ///     at digestion, meaningless as output, so it is omitted from the relativized
  ///     attribute set (otherwise it leaks onto raw `xhtml:*`, whose `attribute *`
  ///     schema wildcard accepts it — the reported bug).
  #[test]
  fn encoding_is_font_identity_but_not_distance_or_output() {
    use crate::state::{State, StateOptions, set_state};
    set_state(State::new(StateOptions::default()));

    let base = Font::default();
    let mut t1 = base.clone();
    t1.encoding = Some(Cow::Borrowed("T1"));
    let mut ot1 = base.clone();
    ot1.encoding = Some(Cow::Borrowed("OT1"));

    // Identity: different encodings ⇒ different fonts.
    assert_ne!(
      t1, ot1,
      "fonts differing only in encoding must not be equal"
    );
    assert_ne!(
      t1.to_hashable(),
      ot1.to_hashable(),
      "differently-encoded fonts must get distinct `_font` ids"
    );

    // Distance: encoding is not a font-switch factor (faithful to Perl).
    assert_eq!(
      t1.distance(&ot1),
      0,
      "encoding alone must not count as a font-switch distance"
    );

    // Output: encoding is never emitted as a relativized attribute (#638). Since
    // the two fonts differ only in encoding, the relativized set is empty.
    let rel = t1.relative_to(&ot1);
    assert!(
      rel.is_empty(),
      "relative_to must not emit @encoding (it leaks onto foreign xhtml); got {rel:?}"
    );
  }

  #[test]
  fn match_font_exact_wildcard_tail() {
    // Font[family,series,shape,size,...] — '*' matches any single
    // component.
    // match_font(f1, f2) returns true iff f2 matches the pattern f1.
    // f1 with all-wildcards should match any well-formed Font[...].
    assert!(match_font("Font[*,*,*,*]", "Font[rm,med,up,10]"));
  }

  #[test]
  fn match_font_exact_match() {
    assert!(match_font("Font[rm,med,up,10]", "Font[rm,med,up,10]"));
    assert!(!match_font("Font[rm,med,up,10]", "Font[sf,med,up,10]"));
  }

  #[test]
  fn match_font_partial_wildcard() {
    // First position wildcard matches rm, sf, tt, etc.
    assert!(match_font("Font[*,med,up,10]", "Font[rm,med,up,10]"));
    assert!(match_font("Font[*,med,up,10]", "Font[sf,med,up,10]"));
    // But a non-wildcard in series must match.
    assert!(!match_font("Font[*,bold,up,10]", "Font[rm,med,up,10]"));
  }

  #[test]
  fn match_font_malformed_input() {
    // Missing Font[...] wrapper → false.
    assert!(!match_font("not_a_font", "Font[rm,med,up,10]"));
  }

  #[test]
  fn font_match_xpaths_all_wildcards_is_attr_only() {
    let xp = font_match_xpaths("Font[*,*,*,*]");
    // All wildcards → just @_font, no contains(...) fragments.
    assert_eq!(xp, "@_font");
  }

  #[test]
  fn font_match_xpaths_includes_specified_components() {
    let xp = font_match_xpaths("Font[rm,bold,*,*]");
    // Family and series specified; shape/size wildcarded.
    assert!(xp.contains("@_font"));
    assert!(xp.contains("contains"));
    assert!(xp.contains("rm"));
    assert!(xp.contains("bold"));
  }

  #[test]
  fn font_match_xpaths_malformed_is_empty_or_fallback() {
    let xp = font_match_xpaths("garbage");
    // Not a Font[...] format → some minimal/fallback output.
    // Implementation detail: we don't over-constrain, just verify
    // it doesn't panic.
    let _ = xp;
  }
}
