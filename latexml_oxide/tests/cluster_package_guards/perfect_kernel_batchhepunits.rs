//! Red/green guards for batch HEPUNITS (row HEPUNITSV1): a paper written for hepunits 1.x keeps its units under TL's
//! hepunits 2.0.0, and `\xspace` adds no space where its box ends. Each guard converts its repros under
//! `tools/perfect_kernel/repros/package-bindings/` against pdflatex with hepunits 1.1.1 beside the document (the copy
//! 1908.02179 and 1202.1391 ship), or TL 2025's 2.0.0 for a paper of the 2.0 era. The one Warning of a hepunits
//! document is siunitx's removed `detect-display-math` (2.0.0 :36), which pdflatex warns of too.
use latexml::util::test::{assert_element, convert_files_with};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::text,
};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $path
    ))
  };
}

/// Converts `tex`, asserting its Error and Warning counts; returns (log, XML).
fn convert(tex: &str, errors: usize, warnings: usize) -> (String, String) {
  let (log, xml) = convert_files_with(tex, &[], Some(PRELOAD));
  assert_eq!(error_count(&log), errors, "{log}");
  assert_eq!(warning_count(&log), warnings, "{log}");
  (log, xml)
}

/// The text of the paragraph `xml:id="p1.1"`.
fn paragraph_text(xml: &str) -> String {
  let start = xml.find(r#"<p xml:id="p1.1">"#).expect("a paragraph p1.1");
  let end = start + xml[start..].find("</p>").expect("closed paragraph") + "</p>".len();
  text(&xml[start..end])
}

/// Every `Math`'s `text=` (the parser's reading), in document order: the guards assert it and the `XMath`, not the
/// `tex=` reconstruction of a unit's nested `\ensuremath` (review N1; row SIUNITSTEXTSTYLEWARN).
fn math_texts(xml: &str) -> Vec<String> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name("Math"))
    .map(|n| n.attribute("text").unwrap_or_default().to_string())
    .collect()
}

/// Without a 2.0-only option (`sicmds`, `freestanding`), hepunits is 1.1.1 read beside 2.0.0: its options pass on to
/// SIunits (:41-77), SIunits loads (:83) and each unit is SIunits' `\addunit` (:89-172), textstyle by default (:31).
/// Red (MAIN1348): 4 Errors on the units repro (`\ERROR`, `\lumiunits`, `\GeVoverc`, `\GeVovercsq`), 3 on the options
/// repro (`\ERROR`, `\Gray`, `\usk`), 2 on `noprefixcmds` (`\ERROR`, `\inveV`; `\mm`, `\ns`, `\GeV` defined), and the
/// paper's `\newcommand{\GeV}` took the name. Witnesses 1104.2893, 1111.2437, 1808.02634, 1012.5966, 1510.07658.
#[test]
fn hepunits_without_a_version_2_option_reads_1_1_1() {
  let (_, xml) = convert(repro!("hepunits_v1_units.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"Mass = m ⁢ 125 G e V , text 13 T e V and 3 M e V , e V , k e V ; length 5 m m , time 2 n s , rate 4 G Hz . Luminosity 1 c m - 2 s - 1 , also c m - 2 s - 1 ; data 20 f b - 1 , p b , p b - 1 ; momentum 1 G / e V c , G / e V c 2 ."##
  );
  assert_eq!(math_texts(&xml)[0], "m = 125 * [GeV]");
  assert_element(
    &xml,
    "XMath",
    &[r#"xml:id="p1.m1.1""#],
    r#"<XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok font="italic" role="UNKNOWN">m</XMTok><XMApp xml:id="p1.m1.1.1.3"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok meaning="125" role="NUMBER" rpadding="1.7pt">125</XMTok><XMText xml:id="p1.m1.1.1.3.3"><text class="ltx_markedasmath" xml:id="p1.m1.1.1.3.3.1">G</text><text class="ltx_markedasmath" xml:id="p1.m1.1.1.3.3.2">e<text class="ltx_markedasmath" xml:id="p1.m1.1.1.3.3.2.1">V</text></text></XMText></XMApp></XMApp></XMath>"#,
  );
  // 1808.02634's options: `notextstyle` sets units in `\mathrm`, `Gray` defines `\Gray`, SIunits' `\usk` is defined.
  let (_, xml) = convert(repro!("hepunits_v1_siunits_options.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"Energy 1 ⁢ Me V , rate ⁢ cm - 2 s - 1 , dose 2 Gy , c m s ."##
  );
  // `noprefixcmds` leaves the prefixed units undefined (:90, :124, :151), `\eV` and `\inveV` defined.
  let (_, xml) = convert(repro!("hepunits_v1_noprefixcmds.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"Energy 3 e V , inverse e V - 1 . mm undefined; ns undefined; GeV undefined; eV defined."##
  );
  assert_eq!(math_texts(&xml), ["[eV] ^ [-1]", "-"]);
  assert_element(
    &xml,
    "XMath",
    &[r#"xml:id="p1.m2.m1.1""#],
    r#"<XMath xml:id="p1.m2.m1.1"><XMApp xml:id="p1.m2.m1.1.1"><XMTok role="SUPERSCRIPTOP" scriptpos="post1"/><XMText class="ltx_markedasmath" xml:id="p1.m2.m1.1.1.2">e<text class="ltx_markedasmath" xml:id="p1.m2.m1.1.1.2.1">V</text></XMText><XMText xml:id="p1.m2.m1.1.1.3"><Math mode="inline" tex="-" text="-" xml:id="p1.m2.m1.m2"><XMath xml:id="p1.m2.m1.m2.1"><XMTok fontsize="70%" meaning="minus" role="ADDOP">-</XMTok></XMath></Math><text fontsize="70%" xml:id="p1.m2.m1.1.1.3.1">1</text></XMText></XMApp></XMath>"#,
  );
  // The same option given to the class reaches 1.1.1's `\ProcessOptions` and not 2.0.0's, whose `noprefixcmds`
  // branch (:27) `\def`s through its own `\fi`. Red (HEPUNITS 7d00785f019): 2 Warnings, "open … conditionals".
  let (_, xml) = convert(repro!("hepunits_v1_class_option_noprefixcmds.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"a e V b GeV undefined; mm undefined."##
  );
  // `\addunit` is `\newcommand`: the paper's own `\newcommand{\GeV}` is refused (pdflatex's "already defined", the
  // kernel's Info here, latex_constructs.pool.ltxml:2530), its `\providecommand{\TeV}` keeps the package's.
  let (log, xml) = convert(repro!("hepunits_v1_newcommand.tex"), 0, 1);
  assert_eq!(
    log
      .matches(r"Ignoring redefinition (\newcommand) of T_CS[\GeV]")
      .count(),
    1,
    "{log}"
  );
  assert_eq!(
    paragraph_text(&xml),
    r##"Energies ⁢ 5 G e V and ⁢ 7 T e V ."##
  );
  assert_eq!(math_texts(&xml), ["5 * [GeV]", "7 * [TeV]"]);
  assert_element(
    &xml,
    "XMath",
    &[r#"xml:id="p1.m1.1""#],
    r#"<XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok meaning="5" role="NUMBER" rpadding="1.7pt">5</XMTok><XMText xml:id="p1.m1.1.1.3"><text class="ltx_markedasmath" xml:id="p1.m1.1.1.3.1">G</text><text class="ltx_markedasmath" xml:id="p1.m1.1.1.3.2">e<text class="ltx_markedasmath" xml:id="p1.m1.1.1.3.2.1">V</text></text></XMText></XMApp></XMath>"#,
  );
  assert_element(
    &xml,
    "XMath",
    &[r#"xml:id="p1.m2.1""#],
    r#"<XMath xml:id="p1.m2.1"><XMApp xml:id="p1.m2.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok meaning="7" role="NUMBER" rpadding="1.7pt">7</XMTok><XMText xml:id="p1.m2.1.1.3"><text class="ltx_markedasmath" xml:id="p1.m2.1.1.3.1">T</text><text class="ltx_markedasmath" xml:id="p1.m2.1.1.3.2">e<text class="ltx_markedasmath" xml:id="p1.m2.1.1.3.2.1">V</text></text></XMText></XMApp></XMath>"#,
  );
  // SIunits' `\unit{<number>}{<unit>}`. Red (MAIN1348): 1 Error, siunitx's one-argument `\unit` took "125".
  let (_, xml) = convert(repro!("hepunits_v1_unit_two_arguments.tex"), 0, 1);
  assert_eq!(paragraph_text(&xml), r##"Mass 125 G e V and 3.5 m too."##);
}

/// A 2.0-only option, or siunitx loaded first (siunitx.sty:55-68 errs on the SIunits 1.1.1 loads), reads TL's 2.0.0
/// alone: no 1.x-only `\lumiunits`. Without either, siunitx 3's `\unit{\GeV}` stays siunitx's. No-regression rows the row asked for (MAIN1348 passes them; the last failed before
/// the `\unit` dispatch: "G e V a nd more text").
#[test]
fn hepunits_version_2_reading_is_kept() {
  let (_, xml) = convert(repro!("hepunits_v2_options.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"Quantity 5 ⁢ G eV ; lumiunits undefined."##
  );
  let (_, xml) = convert(repro!("hepunits_v2_siunitx_first.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"Quantity 5 ⁢ G eV and fb - 1 ; lumiunits undefined."##
  );
  // siunitx 3's one-argument `\unit`, by its unit or its optional argument, in a paper of the 2.0 era with no option.
  let (_, xml) = convert(repro!("hepunits_v2_unit_one_argument.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"Energy ⁢ G eV and more text, / m s too."##
  );
}

/// The 1.x reading keeps 2.0.0's units declared for siunitx's arguments and siunitx's own number parsing, which
/// SIunits' binding turns off for SIunits' `\unit` (siunits_sty.rs, Perl SIunits.sty.ltxml): `\SI{2.5e-3}{\GeV}`,
/// `\num{12345.678}` and a later `\usepackage{siunitx}`'s `\num{5e4}` (2608.25790) print as TL 2025 pdflatex. Red
/// (HEPUNITS 7d00785f019, review B2): "2.5e-3", "12345.678", "5e4"; MAIN1348 passes (no-regression).
#[test]
fn hepunits_1_x_reading_keeps_siunitx_number_parsing() {
  let (_, xml) = convert(repro!("hepunits_v1_si_argument.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"Quantity 5 ⁢ G eV and fb - 1 ; × 2.5 10 - 3 ⁢ G eV , 12 345.678 ."##
  );
  assert_eq!(math_texts(&xml), [
    "5 * gigaelectronvolt",
    "power@(femtobarn, - 1)",
    "2.5 * power@(10, -3) * gigaelectronvolt",
    "12345.678"
  ]);
  assert_element(
    &xml,
    "XMath",
    &[r#"xml:id="p1.m1.4""#],
    r#"<XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="5" role="NUMBER">5</XMTok><XMApp class="ltx_unit" meaning="gigaelectronvolt" role="ID" xml:id="p1.m1.3"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN">G</XMTok><XMText xml:id="p1.m1.3.3">eV</XMText></XMApp></XMApp></XMath>"#,
  );
  let (_, xml) = convert(repro!("hepunits_v1_siunitx_after.tex"), 0, 1);
  assert_eq!(math_texts(&xml), [
    "5 * power@(10, 4)",
    "2.5 * power@(10, -3) * meter",
    "1 * power@(10, 10)"
  ]);
}

/// The cells of every `tabular`, row by row, each cell's text.
fn cells(xml: &str) -> Vec<Vec<String>> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name("tr"))
    .map(|row| {
      row
        .children()
        .filter(|n| n.has_tag_name("td"))
        .map(|cell| {
          let mut out = String::new();
          for t in cell.descendants().filter(|n| n.is_text()) {
            out.push_str(t.text().unwrap_or_default());
          }
          out.split_whitespace().collect::<Vec<_>>().join(" ")
        })
        .collect()
    })
    .collect()
}

/// The text of the first `caption`.
fn caption_text(xml: &str) -> String {
  let start = xml.find("<caption").expect("a caption");
  let end = start + xml[start..].find("</caption>").expect("closed caption") + "</caption>".len();
  text(&xml[start..end])
}

/// In the era-unknown reading `\unit` reads either era's call: siunitx 3's `\unit[<options>]{<unit>}`, or SIunits'
/// `\unit{<number>}{<unit>}` where a first argument holding a digit token and no script token outside math shifts, not
/// opening with a siunitx unit or prefix, is followed past spaces by a non-empty `{` group (DG 2026-12-17),
/// SIunits.sty:113 itself
/// (`\lx@siunits@quantity`: the number in text under 1.1.1's default `textstyle`, its `\@qsk`, its active period);
/// else the spaces go back. Red (HEPUNITS 7d00785f019, review B1 and B3): a `$…$` number lost with "Attempt to end
/// mode math" (5 Errors; 1505.05783, 1810.00016 main.tex:88, 1005.1784), "[km/s a]nd more", the tabular 6 Errors;
/// MAIN1348 errs on each two-argument call.
#[test]
fn hepunits_unit_reads_either_era() {
  let (_, xml) = convert(repro!("hepunits_v1_unit_math_number.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A 2 G e V and B ( ⊕ 46 / 122 p T ) μ m end. C 1.75 G e V end. Mass = m p ( ± 1209 4 + 12 - 9 ) M e V , done."##
  );
  assert_eq!(math_texts(&xml), [
    "square-root@(2)",
    "46 direct-sum 122 / p _ T",
    "m _ p = [(±12094+12-9) MeV]",
    "1209 plus-or-minus (4 ^ (+ 12)) _ (- 9)",
    "square-root@(2)",
    "square-root@(2)"
  ]);
  assert_eq!(caption_text(&xml), r##"Figure 1 Mass 2 G e V shown."##);
  let (_, xml) = convert(repro!("hepunits_v1_unit_period.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A 9.8 ⁢ m s - 2 and = g 9.8 ⁢ m s - 2 end."##
  );
  let (_, xml) = convert(repro!("hepunits_unit_by_what_follows.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A / km s and more. B ⁢ M eV here. C 3 G e V next. D / ⁢ G eV s end. E 3 G e V spaced. F 7 T e V G ⁢ G eV x H ⁢ G eV , I ⁢ G eV end."##
  );
  let (_, xml) = convert(repro!("hepunits_unit_in_a_tabular.tex"), 0, 1);
  assert_eq!(cells(&xml), [["⁢ G eV", "3 GeV"], ["5 TeV", "/ km s"]]);
  // A first argument opening with a siunitx unit or prefix takes no group, and an empty `{}` goes back (review r1 B3,
  // S1). Red (HEPUNITS 8dd4ce54388): 3 Warnings, "[seeTable1>]", "km [x]", `\gev{}` a text "GeV".
  let (_, xml) = convert(repro!("hepunits_unit_then_a_text_group.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A ⁢ G eV see Table 1. B km x, C ⁢ G eV is, D / km s and E / km s spaced, end."##
  );
  assert_eq!(math_texts(&xml), [
    "gigaelectronvolt",
    "kilometer",
    "gigaelectronvolt",
    "km / s",
    "km / s"
  ]);
  // A first argument with no digit token takes no group, which stays text (review r2 S1, DG 2026-12-17): a literal
  // unit, `\mathrm`, `\,`, a paper's macro; a unit with a digit in its exponent too. Red (HEPUNITS 9f42fc7b64d): 2
  // Warnings, "km/s [for]x¿0" (the formula lost), the cite and `\textbf` in math, "GeV [x]" without the meaning.
  let (_, xml) = convert(repro!("hepunits_unit_literal_then_a_text_group.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A / km s for &gt; x 0 B / km s see Ref. [ ] C / km s bold text D GeV x E GeV x F ⁢ G eV x G ⁢ cm - 2 s - 1 here H m 2 see, end."##
  );
  assert_eq!(math_texts(&xml), [
    "km / s",
    "x > 0",
    "km / s",
    "km / s",
    "GeV",
    "GeV",
    "gigaelectronvolt",
    "cm ^ (- 2) * s ^ (- 1)",
    "m ^ 2"
  ]);
  // A script outside `$…$`, `\(…\)` is a unit's, digit or not (review r3 S1, DG 2026-12-17), by meaning: `\sp`, `\sb`
  // (J-L), a `\let` of `$` a math shift (M; review r4 B1); inside math the quantity stays. Red (HEPUNITS 678a8d2c93f):
  // 6 Errors "Script ^ can only appear in math mode", "km/s^2 [for]x¿0"; (HEPUNITS 43c1301ce7f): 4 Errors, J-M.
  let (_, xml) = convert(repro!("hepunits_unit_script_then_a_text_group.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A / km s 2 for &gt; x 0 B m - 2 as given e.g. here C ⁢ cm - 2 s - 1 see Ref. [ ] D m 2 bold text E / GeV c 2 for &lt; y 1 F m e as here G m 2 and H 10 34 c m I 10 3 G e V J / km s 2 for &gt; z 0 K m 1 for &gt; w 0 L 10 3 G e V M 10 3 G e V , end."##
  );
  assert_eq!(math_texts(&xml), [
    "km / s ^ 2",
    "x > 0",
    "m ^ (- 2)",
    "cm ^ (- 2) * s ^ (- 1)",
    "m ^ 2",
    "GeV / c ^ 2",
    "y < 1",
    "m _ e",
    "m ^ 2",
    "10 ^ 34",
    "10 ^ 3",
    "km / s ^ 2",
    "z > 0",
    "m _ 1",
    "w > 0",
    "10 ^ 3",
    "10 ^ 3"
  ]);
}

/// An option only 1.1.1 declares (`thinqspace`, `notextstyle`: 1808.02634), or the paper's own 1.x copy (1005.1784,
/// 1908.02179, 1202.1391), proves the paper is of 1.x: `\unit` is SIunits' alone, its second argument unbraced or not
/// (`\unit{5}\GeV` "5 GeVend" as pdflatex), the number in math under `notextstyle`. Red (MAIN1348, HEPUNITS
/// 7d00785f019): `\ERROR` for the unbraced unit; the copy's `\unit{$\sqrt{2}$}` lost with "Attempt to end mode math".
#[test]
fn hepunits_1_x_proven_unit_is_siunits_own() {
  let (_, xml) = convert(repro!("hepunits_v1_option_proves_1_x.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A 5 G e V end. B 2 T e V and C 1.75 G e V end."##
  );
  let (_, xml) = convert(repro!("hepunits_v1_notextstyle_unit.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A ⁢ × 1.5 10 3 Ge V and ⁢ 2.5 m s end."##
  );
  assert_eq!(math_texts(&xml), ["1.5 * 10 ^ 3 * Ge * V", "2.5 * m * s"]);
  let (_, xml) = convert(repro!("hepunits_v1_shipped_copy.tex"), 0, 0);
  assert_eq!(
    paragraph_text(&xml),
    r##"A 2 G e V and B 2.5e-3 G e V end."##
  );
  // A shipped copy's own `\unit` stands (review r1 S2). Red (HEPUNITS 8dd4ce54388): SIunits' "5 GeV" quantity.
  let (_, xml) = convert(repro!("hepunits_shipped_copy_own_unit.tex"), 0, 0);
  assert_eq!(paragraph_text(&xml), r##"A 5 [ GeV ] end."##);
  // Not a proof: a class option 1.1.1 also declares (babel's `italian`; 2.0.0 ignores it), review r1 B2. Red (HEPUNITS
  // 8dd4ce54388): "km/s [a]nd more", "GeV [h]ere".
  let (_, xml) = convert(repro!("hepunits_class_option_proves_nothing.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A speed in / km s and more, a mass of ⁢ G eV here."##
  );
}

/// A `\unit` defined before hepunits (units.sty) is kept for the `[` and one-argument calls of the era-unknown reading,
/// as TL 2025's siunitx refuses to replace it (siunitx.sty:9189); a second `{` group is SIunits' quantity
/// (SIunits.sty:113). Loaded after SIunits, that `\unit` is kept for every call, as in both eras, and so is SIunits'
/// own (its binding's `\let\unit\SI`). Red (HEPUNITS 8dd4ce54388, review r1 B1): "unknown KeyVals key '5'", the numbers
/// of `\unit[5]{GeV}` lost.
#[test]
fn hepunits_keeps_a_unit_defined_before() {
  let (_, xml) = convert(repro!("hepunits_unit_defined_before.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A 5 GeV B m C 3 G e V D 3 G e V E T e V x F km/s more. 2 m km/s 4 G e V G e V"##
  );
  assert_eq!(cells(&xml), [["2 m", "km/s"], ["4 GeV", "GeV"]]);
  let (_, xml) = convert(repro!("hepunits_unit_defined_after_siunits.tex"), 0, 1);
  assert_eq!(paragraph_text(&xml), r##"A 5 GeV B m C 3GeV end."##);
  // SIunits loaded first: no reader, the XML is MAIN1348's (review r2 B1, DG 2026-12-17). Red (HEPUNITS 9f42fc7b64d):
  // "pm0 3" (± and the decimal point lost), "5GeV", the units' meanings lost.
  let (_, xml) = convert(repro!("hepunits_siunits_loaded_first.tex"), 0, 1);
  assert_eq!(
    paragraph_text(&xml),
    r##"A ± 0.3 ⁢ G eV B 5 ⁢ G eV C 1.2 m D / ⁢ k m s a nd E."##
  );
  assert_eq!(math_texts(&xml), [
    "(plus-or-minus 0.3) * gigaelectronvolt",
    "5 * gigaelectronvolt",
    "1.2 * meter",
    "((k * m) / s) * a"
  ]);
}

/// `\xspace` with no token after it (the end of a box's argument, where TeX reads the `}`, an exception) adds no
/// space (Perl xspace.sty.ltxml:29-34). Red (MAIN1348): "ab c" in `\text`, math and `\ensuremath` (hepunits 1.1.1's
/// units, 1104.2893: "125 GeV ,").
#[test]
fn xspace_at_the_end_of_a_box_adds_no_space() {
  let (_, xml) = convert(repro!("xspace_at_the_end_of_a_box.tex"), 0, 0);
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">A <text xml:id="p1.1.1">ab</text>c; B <text xml:id="p1.1.2">ab</text>c; C abc; D <Math mode="inline" tex="\text{ab}c" text="[ab] * c" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMText xml:id="p1.m1.1.1.2">ab</XMText><XMTok font="italic" role="UNKNOWN">c</XMTok></XMApp></XMath></Math>; E <text class="ltx_markedasmath" xml:id="p1.1.3">ab</text>, F.</p>"#,
  );
}
