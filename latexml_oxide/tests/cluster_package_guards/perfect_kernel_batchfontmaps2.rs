//! Red/green guards for FONTMAPS2: kpfonts' own AMS fonts decode as msam and msbm draw (`u_fontmap.rs`), and a symbol-font
//! alphabet sets its letters in its font (`\DeclareSymbolFontAlphabet`, sect08.rs): mathdesign's and kpfonts' `\mathbb`.
//! symbolsC's pairs (the families' multichar tables, `font_decode_str`) are guarded with the rest of symbolsC in
//! `perfect_kernel_batchfontmaps::symbolsc_families_decode_through_their_maps`. Round 1: kpfonts', txfonts' and
//! pxfonts' `AMSb` slots 118/119 as the fonts draw them, a nested alphabet replacing the encoding, an alphabet's
//! undecodable letter as U+FFFD with the font's Warning, and the declared class over the reference token's role. Round
//! 2: the reference role kept by the reference's TeX class (not the class its role implies), and amsbsy's
//! `\boldsymbol`/`\pmb` resetting the alphabet's encoding.
use latexml::util::test::{check_requirements, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Every math token of `xml`, its attributes and text, in document order.
fn tokens(xml: &str) -> Vec<String> {
  xml
    .split("<XMTok ")
    .skip(1)
    .filter_map(|tok| {
      tok
        .split_once("</XMTok>")
        .map(|(token, _)| token.to_string())
    })
    .collect()
}

/// The `tex` attribute of every `Math` of `xml`, in document order.
fn math_tex(xml: &str) -> Vec<String> {
  xml
    .split("<Math ")
    .skip(1)
    .filter_map(|math| {
      math
        .split_once("tex=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
    })
    .map(|(tex, _)| tex.to_string())
    .collect()
}

/// kpfonts' `AMSa` (`U/jkpsya`) and `AMSb` (`U/jkpsyb`, light `U/jkplsyb`) at raw slots: msam's "39 −, "00 ⊡; msbm's
/// "02 ≰, "1D ≇ and the pair "14 ≦̸ (the family's multichar table) — pdflatex draws the same (2206.07470's `\shortminus`).
#[test]
fn kpfonts_ams_fonts_decode_as_msam_msbm() {
  if !check_requirements(&["kpfonts.sty", "jkpsya.tfm", "jkplsyb.tfm"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/kpfonts_ams_fonts_decode_as_msam_msbm.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let mut expected = Vec::new();
  for (name, role, glyph) in [
    ("shortminus", "BINOP", "\u{2212}"),
    ("myboxdot", "BINOP", "\u{22A1}"),
    ("mynleq", "RELOP", "\u{2270}"),
    ("myncong", "RELOP", "\u{2247}"),
    ("mynleqq", "RELOP", "\u{2266}\u{338}"),
    ("lightnleq", "RELOP", "\u{2270}"),
  ] {
    expected.push(format!("name=\"{name}\" role=\"{role}\">{glyph}"));
    expected.push("font=\"italic\" role=\"UNKNOWN\">a".to_string());
    expected.push("font=\"italic\" role=\"UNKNOWN\">b".to_string());
  }
  assert_eq!(tokens(&xml), expected, "{xml}");
}

/// A symbol-font alphabet sets its argument in the symbol font, whose map decodes the letters: mathdesign's `\mathbb`
/// and `\mdmathbb` (mdbch.sty:492, :518; 2101.11533) and kpfonts' `\mathbb` (kpfonts.sty:562; 2206.07470) are ℝ, in
/// scripts, a fraction and a box too, the empty argument nothing, and a slot the font draws otherwise its glyph (msbm's
/// ⊮ ℸ for `\mathbb{1}` `\mathbb{k}`, as pdflatex prints); the kernel's `\mathcal`/`\mathrm` redeclared stay theirs.
#[test]
fn symbol_font_alphabet_sets_the_fonts_letters() {
  if !check_requirements(&["mathdesign.sty", "kpfonts.sty", "jkpsyb.tfm"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/symbol_font_alphabet_sets_its_letters.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let expected = [
    "role=\"UNKNOWN\">\u{211D}",
    "meaning=\"times\" role=\"MULOP\">\u{2062}",
    "role=\"UNKNOWN\">\u{2115}",
    "font=\"italic\" role=\"UNKNOWN\">x",
    "role=\"UNKNOWN\">\u{2124}",
  ];
  assert_eq!(tokens(&xml), expected, "{xml}");

  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/symbol_font_alphabet_kpfonts.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let expected = [
    "font=\"blackboard\" role=\"UNKNOWN\">R",
    "font=\"blackboard\" fontsize=\"70%\" role=\"UNKNOWN\">N",
    "font=\"blackboard\" fontsize=\"70%\" role=\"UNKNOWN\">Z",
    "font=\"italic\" role=\"UNKNOWN\">x",
    "meaning=\"times\" role=\"MULOP\">\u{2062}",
    "font=\"blackboard\" role=\"UNKNOWN\">A",
    "font=\"blackboard\" role=\"UNKNOWN\">B",
    "role=\"UNKNOWN\">\u{22AE}",
    "role=\"UNKNOWN\">\u{2138}",
    "font=\"blackboard\" fontsize=\"70%\" role=\"UNKNOWN\">Q",
    "fontsize=\"70%\" meaning=\"2\" role=\"NUMBER\">2",
    "font=\"blackboard\" role=\"UNKNOWN\">C",
    "meaning=\"times\" role=\"MULOP\">\u{2062}",
    "font=\"caligraphic\" role=\"UNKNOWN\">A",
    "role=\"UNKNOWN\">d",
  ];
  assert_eq!(tokens(&xml), expected, "{xml}");
}

/// kpfonts' `AMSb` fonts draw ⪷ at 118 and ⪸ at 119, the other way round from msbm (kpfonts.sty:955-956; rendered with
/// every `jkp…syb` family): its `\precapprox`/`\succapprox` and the raw slots (2206.07470). Under txfonts, `AMSb` is
/// txsyb (txfonts.sty:102), which draws them as kpfonts' do, so a raw slot 118 is ⪷ beside the binding's own symbols.
#[test]
fn amsb_precapprox_slots_as_the_fonts_draw_them() {
  if !check_requirements(&["kpfonts.sty", "jkpsyb.tfm", "txfonts.sty", "txsyb.tfm"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/kpfonts_amsb_precapprox_as_drawn.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let mut expected = Vec::new();
  for (prec, succ) in [("precapprox", "succapprox"), ("myprec", "mysucc")] {
    expected.extend([
      "font=\"italic\" role=\"UNKNOWN\">a".to_string(),
      format!("name=\"{prec}\" role=\"RELOP\">\u{2AB7}"),
      "font=\"italic\" role=\"UNKNOWN\">b".to_string(),
      format!("name=\"{succ}\" role=\"RELOP\">\u{2AB8}"),
      "font=\"italic\" role=\"UNKNOWN\">c".to_string(),
    ]);
  }
  assert_eq!(tokens(&xml), expected, "{xml}");

  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/txfonts_amsb_slot_118_as_drawn.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let expected = [
    "font=\"italic\" role=\"UNKNOWN\">a",
    "meaning=\"precedes-or-approximately-equals\" name=\"precapprox\" role=\"RELOP\">\u{2AB7}",
    "font=\"italic\" role=\"UNKNOWN\">b",
    "meaning=\"succeeds-or-approximately-equals\" name=\"succapprox\" role=\"RELOP\">\u{2AB8}",
    "font=\"italic\" role=\"UNKNOWN\">c",
    "name=\"myprec\" role=\"RELOP\">\u{2AB7}",
    "font=\"italic\" role=\"UNKNOWN\">d",
  ];
  assert_eq!(tokens(&xml), expected, "{xml}");
}

/// An alphabet inside a symbol-font alphabet sets its letters in its own font, as TeX's `\fam` does, so it replaces
/// the encoding the outer one put in force: under kpfonts `\mathbb{\mathrm{d}}` is d, `\mathbb{\mathbf{C}}` a bold C,
/// `\operatorname` and `\mathrm{Re}` their letters, `\mathcal` calligraphic (2206.07470), and the same under a
/// `\DeclareMathAlphabet`'d msbm alphabet and mathdesign's `\mathbb` (2101.11533) — not slots of msbm's or MDA's map.
#[test]
fn nested_alphabet_replaces_the_encoding() {
  if !check_requirements(&["kpfonts.sty", "jkpsyb.tfm", "mathdesign.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/nested_alphabet_replaces_the_encoding.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let expected = [
    "meaning=\"times\" role=\"MULOP\">\u{2062}",
    "meaning=\"differential-d\" role=\"DIFFOP\" rpadding=\"3.3pt\">d",
    "font=\"bold\" role=\"UNKNOWN\" rpadding=\"3.3pt\">C",
    "role=\"OPFUNCTION\" rpadding=\"3.3pt\" scriptpos=\"post\">d",
    "meaning=\"times\" role=\"MULOP\">\u{2062}",
    "role=\"UNKNOWN\" rpadding=\"3.3pt\">Re",
    "font=\"caligraphic\" role=\"UNKNOWN\">A",
    "meaning=\"times\" role=\"MULOP\">\u{2062}",
    "font=\"blackboard\" role=\"UNKNOWN\" rpadding=\"3.3pt\">R",
    "meaning=\"differential-d\" role=\"DIFFOP\" rpadding=\"3.3pt\">d",
    "font=\"bold\" role=\"UNKNOWN\">C",
  ];
  assert_eq!(tokens(&xml), expected, "{xml}");

  let tex =
    include_str!("../../../tools/perfect_kernel/repros/fonts-nfss/nested_alphabet_mathdesign.tex");
  let (_log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(
    tokens(&xml)[..4],
    [
      "meaning=\"times\" role=\"MULOP\">\u{2062}",
      "role=\"UNKNOWN\" rpadding=\"3.3pt\">\u{211D}",
      "meaning=\"differential-d\" role=\"DIFFOP\" rpadding=\"3.3pt\">d",
      "font=\"bold\" role=\"UNKNOWN\">C",
    ],
    "{xml}"
  );
}

/// A letter its alphabet's encoding has no character for prints U+FFFD and keeps its source, with one Warning for the
/// encoding however many such letters it prints (OD #27): mathdesign's MDA font has no "64, `\mdmathbb{dd}` (pdflatex draws
/// the font's filled box; 2101.11533).
#[test]
fn alphabet_undecodable_letter_is_ufffd_with_the_fonts_warning() {
  if !check_requirements(&["mathdesign.sty"]) {
    return;
  }
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/fonts-nfss/nested_alphabet_mathdesign.tex");
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains(
      "Warning:missing_font_encoding:MDA Math alphabet encoding MDA has no Unicode glyph at slot \"64: the character \
       d prints U+FFFD, as will any other character this encoding cannot decode"
    ),
    "{log}"
  );
  assert_eq!(
    tokens(&xml)[4..],
    [
      "meaning=\"times\" role=\"MULOP\">\u{2062}",
      "role=\"UNKNOWN\">\u{FFFD}",
      "role=\"UNKNOWN\">\u{FFFD}",
    ],
    "{xml}"
  );
  assert_eq!(math_tex(&xml)[1], "\\mdmathbb{dd}", "{xml}");
}

/// A symbol declared at its reference slot in another class than fontmath.ltx's takes the declared class's role:
/// `\DeclareMathSymbol{\rightarrow}{\mathbin}{symbols}{"21}` is a BINOP, while `\to` declared `\mathrel` there keeps
/// the reference token's ARROW (sect08.rs, the reference's TeX class).
#[test]
fn declared_class_wins_over_the_reference_role() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/declared_class_wins_over_reference.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let expected = [
    "name=\"to\" role=\"ARROW\">\u{2192}",
    "name=\"rightarrow\" role=\"BINOP\">\u{2192}",
    "font=\"italic\" role=\"UNKNOWN\">a",
    "font=\"italic\" role=\"UNKNOWN\">b",
    "font=\"italic\" role=\"UNKNOWN\">c",
  ];
  assert_eq!(tokens(&xml), expected, "{xml}");
}

/// A symbol redeclared at its reference slot in the class fontmath.ltx or amssymb declares it in keeps the binding's
/// role whatever class the role implies: `\lessdot`/`\gtrdot` `\mathbin` (amssymb.sty; kpfonts.sty:945-946) stay
/// RELOP, `\forall` `\mathord` BIGOP, `\colon` `\mathpunct` METARELOP; `\top` (`\mathord`) declared `\mathbin` is a
/// BINOP, though its binding's ADDOP implies that class (`reference_math_slots.rs`'s class).
#[test]
fn reference_role_kept_in_its_tex_class() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/reference_role_kept_in_its_tex_class.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let roles: Vec<(String, String)> = tokens(&xml)
    .iter()
    .filter_map(|tok| {
      let role = tok.split_once("role=\"")?.1.split_once('"')?.0.to_string();
      Some((role, tok.rsplit_once('>')?.1.to_string()))
    })
    .filter(|(_, text)| {
      ["\u{22D6}", "\u{22D7}", "\u{2200}", ":", "\u{22A4}"].contains(&text.as_str())
    })
    .collect();
  let expected = [
    ("RELOP", "\u{22D6}"),
    ("RELOP", "\u{22D7}"),
    ("BIGOP", "\u{2200}"),
    ("METARELOP", ":"),
    ("BINOP", "\u{22A4}"),
  ]
  .map(|(role, text)| (role.to_string(), text.to_string()));
  assert_eq!(roles, expected, "{xml}");

  if !check_requirements(&["kpfonts.sty", "jkpsyb.tfm"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/reference_role_kept_in_its_tex_class_kpfonts.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let expected = [
    "font=\"italic\" role=\"UNKNOWN\">a",
    "name=\"lessdot\" role=\"RELOP\">\u{22D6}",
    "font=\"italic\" role=\"UNKNOWN\">b",
    "name=\"gtrdot\" role=\"RELOP\">\u{22D7}",
    "font=\"italic\" role=\"UNKNOWN\">c",
  ];
  assert_eq!(tokens(&xml), expected, "{xml}");
}

/// The declared class is read by meaning, as latex.ltx:13701-13718 `\mathchar@type` does (`\ifx#1\mathbin 2`): a
/// `\mybin` `\let` to `\mathbin` is class 2, so `\lessdot` keeps its RELOP and `\top` is a BINOP. Distinct from
/// `reference_role_kept_in_its_tex_class`: there the class is spelled as the kernel names it.
#[test]
fn reference_role_class_by_meaning() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/reference_role_class_by_meaning.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  // In the parsed tree's order: ⋖ applied to a and ⊤(b, c).
  let expected = [
    "name=\"lessdot\" role=\"RELOP\">\u{22D6}",
    "font=\"italic\" role=\"UNKNOWN\">a",
    "meaning=\"top\" role=\"BINOP\">\u{22A4}",
    "font=\"italic\" role=\"UNKNOWN\">b",
    "font=\"italic\" role=\"UNKNOWN\">c",
  ];
  assert_eq!(tokens(&xml), expected, "{xml}");
}

/// amsbsy's `\boldsymbol` and `\pmb` set their argument in `\hbox{$…$}`, a new math list that resets `\fam`
/// (amsbsy.sty:28-37, tex.web §1139): inside mathdesign's `\mathbb` their letters are bold letters, not the alphabet's
/// ℝ or its slot "78 ↶ (pdflatex, rendered, bold italic). bm's `\bm`, and `\boldsymbol` once bm.sty:468 lets it be
/// `\bm`, keep `\fam` and so the alphabet's ℝ and ↶.
#[test]
fn boldsymbol_resets_the_alphabet_encoding() {
  if !check_requirements(&["mathdesign.sty", "bm.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/boldsymbol_resets_the_alphabet_encoding.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  // pdflatex's letters are bold italic: the alphabet's upright shape is kept (row BOLDSYMFAM), the encoding is not.
  let expected = [
    "font=\"bold\" role=\"UNKNOWN\">R",
    "font=\"bold\" role=\"UNKNOWN\">R",
    "meaning=\"plus\" role=\"ADDOP\">+",
    "font=\"bold\" role=\"UNKNOWN\">x",
    "font=\"bold\" role=\"UNKNOWN\">R",
  ];
  assert_eq!(tokens(&xml), expected, "{xml}");

  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/boldsymbol_resets_the_alphabet_encoding_bm.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let expected = [
    "font=\"bold\" role=\"UNKNOWN\">\u{211D}",
    "font=\"bold\" role=\"UNKNOWN\">\u{211D}",
    "meaning=\"plus\" role=\"ADDOP\">+",
    "font=\"bold\" role=\"UNKNOWN\">\u{21B6}",
    "font=\"bold\" role=\"UNKNOWN\">\u{211D}",
  ];
  assert_eq!(tokens(&xml), expected, "{xml}");
}
