//! Red/green guards for FONTMAPS: symbol fonts whose glyphs printed U+FFFD get font maps derived from the fonts — the
//! `symbolsC` of txfonts, pxfonts and kpfonts (`txsyc_fontmap.rs`, served by `u_fontmap.rs` for the `U` families),
//! mathdesign's `MDA`/`MDB` (`mda_fontmap.rs`, `mdb_fontmap.rs`) and msam's "39 (`amsa_fontmap.rs`).
use latexml::util::test::{check_requirements, convert_with};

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

fn owned(expected: &[(&str, &str)]) -> Vec<(String, String)> {
  expected
    .iter()
    .map(|(name, glyph)| (name.to_string(), glyph.to_string()))
    .collect()
}

/// kpfonts' symbolsC (`U/jkpsyc`, kpfonts.sty:568-577), every name it declares there, one per formula: each the
/// character of its glyph, the 51 pairs the txfonts binding spells their strings (the family's multichar table,
/// FONTMAPS2), the 22 other glyphs with no single character U+FFFD under the font's one Warning (ar5iv 309, 2206.07470
/// `\cong`, `\neq`, `\notin`, `\colonapprox`).
const KPFONTS_SYMBOLSC: [(&str, &str); 150] = [
  ("mappedfromchar", "\u{2ADE}"),
  ("Mapstochar", "\u{FFFD}"),
  ("Mappedfromchar", "\u{2AE4}"),
  ("mmapstochar", "\u{2AE3}"),
  ("mmappedfromchar", "\u{FFFD}"),
  ("Mmapstochar", "\u{2AE5}"),
  ("Mmappedfromchar", "\u{FFFD}"),
  ("medcirc", "\u{26AA}"),
  ("medbullet", "\u{26AB}"),
  ("varparallel", "\u{2AFD}"),
  ("varparallelinv", "\u{FFFD}"),
  ("nvarparallel", "\u{FFFD}"),
  ("nvarparallelinv", "\u{FFFD}"),
  ("colonapprox", ":\u{2248}"),
  ("colonsim", ":\u{223C}"),
  ("Colonapprox", "::\u{2248}"),
  ("Colonsim", "::\u{223C}"),
  ("doteq", "\u{2250}"),
  ("multimapinv", "\u{27DC}"),
  ("multimapboth", "\u{29DF}"),
  ("multimapdot", "\u{FFFD}"),
  ("multimapdotinv", "\u{FFFD}"),
  ("multimapdotboth", "\u{FFFD}"),
  ("multimapdotbothA", "\u{22B6}"),
  ("multimapdotbothB", "\u{22B7}"),
  ("VDash", "\u{22AB}"),
  ("VvDash", "\u{FFFD}"),
  ("cong", "\u{2245}"),
  ("preceqq", "\u{2AB3}"),
  ("succeqq", "\u{2AB4}"),
  ("nprecsim", "\u{227E}\u{338}"),
  ("nsuccsim", "\u{227F}\u{338}"),
  ("nlesssim", "\u{2274}"),
  ("ngtrsim", "\u{2275}"),
  ("nlessapprox", "\u{2A85}\u{338}"),
  ("ngtrapprox", "\u{2A86}\u{338}"),
  ("npreccurlyeq", "\u{22E0}"),
  ("nsucccurlyeq", "\u{22E1}"),
  ("ngtrless", "\u{2279}"),
  ("nlessgtr", "\u{2278}"),
  ("nbumpeq", "\u{224F}\u{338}"),
  ("nBumpeq", "\u{224E}\u{338}"),
  ("nbacksim", "\u{223D}\u{337}"),
  ("nbacksimeq", "\u{22CD}\u{338}"),
  ("neq", "\u{2260}"),
  ("nasymp", "\u{226D}"),
  ("nequiv", "\u{2262}"),
  ("nsim", "\u{2241}"),
  ("napprox", "\u{2249}"),
  ("nsubset", "\u{2284}"),
  ("nsupset", "\u{2285}"),
  ("nll", "\u{226A}\u{338}"),
  ("ngg", "\u{226B}\u{338}"),
  ("nthickapprox", "\u{2249}"),
  ("napproxeq", "\u{224A}\u{338}"),
  ("nprecapprox", "\u{2AB7}\u{338}"),
  ("nsuccapprox", "\u{2AB8}\u{338}"),
  ("npreceqq", "\u{2AB3}\u{338}"),
  ("nsucceqq", "\u{2AB4}\u{338}"),
  ("nsimeq", "\u{2244}"),
  ("notin", "\u{2209}"),
  ("notni", "\u{220C}"),
  ("nSubset", "\u{22D0}\u{338}"),
  ("nSupset", "\u{22D1}\u{338}"),
  ("nsqsubseteq", "\u{22E2}"),
  ("nsqsupseteq", "\u{22E3}"),
  ("coloneqq", "\u{2254}"),
  ("eqqcolon", "\u{2255}"),
  ("coloneq", ":-"),
  ("eqcolon", "-:"),
  ("Coloneqq", "\u{2A74}"),
  ("Eqqcolon", "=::"),
  ("Coloneq", "::-"),
  ("Eqcolon", "-::"),
  ("strictif", "\u{297D}"),
  ("strictfi", "\u{297C}"),
  ("strictiff", "\u{297C}\u{297D}"),
  ("invamp", "\u{214B}"),
  ("Lbag", "\u{27C5}"),
  ("Rbag", "\u{27C6}"),
  ("circledless", "\u{29C0}"),
  ("circledgtr", "\u{29C1}"),
  ("circledwedge", "\u{2227}\u{20DD}"),
  ("circledvee", "\u{2228}\u{20DD}"),
  ("circledbar", "\u{29B6}"),
  ("circledbslash", "\u{29B8}"),
  ("lJoin", "\u{22C9}"),
  ("rJoin", "\u{22CA}"),
  ("Join", "\u{22C8}"),
  ("openJoin", "\u{FFFD}"),
  ("lrtimes", "\u{22C8}"),
  ("opentimes", "\u{FFFD}"),
  ("Diamond", "\u{25C7}"),
  ("Diamondblack", "\u{25C6}"),
  ("nplus", "\u{FFFD}"),
  ("nsqsubset", "\u{228F}\u{338}"),
  ("nsqsupset", "\u{2290}\u{338}"),
  ("dashleftarrow", "\u{21E0}"),
  ("dashrightarrow", "\u{21E2}"),
  ("dashleftrightarrow", "\u{FFFD}"),
  ("leftsquigarrow", "\u{21DC}"),
  ("ntwoheadrightarrow", "\u{2900}"),
  ("ntwoheadleftarrow", "\u{2B34}"),
  ("boxast", "\u{29C6}"),
  ("boxbslash", "\u{29C5}"),
  ("boxbar", "\u{25EB}"),
  ("boxslash", "\u{29C4}"),
  ("Wr", "\u{FFFD}"),
  ("lambdaslash", "\u{19B}"),
  ("lambdabar", "\u{19B}"),
  ("varclubsuit", "\u{2667}"),
  ("vardiamondsuit", "\u{2666}"),
  ("varheartsuit", "\u{2665}"),
  ("varspadesuit", "\u{2664}"),
  ("Nearrow", "\u{21D7}"),
  ("Searrow", "\u{21D8}"),
  ("Nwarrow", "\u{21D6}"),
  ("Swarrow", "\u{21D9}"),
  ("Top", "\u{2AEA}"),
  ("Bot", "\u{2AEB}"),
  ("Perp", "\u{2AEB}"),
  ("leadstoext", "\u{FFFD}"),
  ("leadsto", "\u{219D}"),
  ("sqcupplus", "\u{FFFD}"),
  ("sqcapplus", "\u{FFFD}"),
  ("boxright", "\u{25A1}\u{2192}"),
  ("boxleft", "\u{2190}\u{25A1}"),
  ("boxdotright", "\u{22A1}\u{2192}"),
  ("boxdotleft", "\u{2190}\u{22A1}"),
  ("Diamondright", "\u{25C7}\u{2192}"),
  ("Diamondleft", "\u{2190}\u{25C7}"),
  ("Diamonddotright", "\u{27D0}\u{2192}"),
  ("Diamonddotleft", "\u{2190}\u{27D0}"),
  ("boxRight", "\u{25A1}\u{21D2}"),
  ("boxLeft", "\u{21D0}\u{25A1}"),
  ("boxdotRight", "\u{22A1}\u{21D2}"),
  ("boxdotLeft", "\u{21D0}\u{22A1}"),
  ("DiamondRight", "\u{25C7}\u{21D2}"),
  ("DiamondLeft", "\u{21D0}\u{25C7}"),
  ("DiamonddotRight", "\u{27D0}\u{21D2}"),
  ("DiamonddotLeft", "\u{21D0}\u{27D0}"),
  ("Diamonddot", "\u{27D0}"),
  ("circleright", "\u{25CB}\u{2192}"),
  ("circleleft", "\u{2190}\u{25CB}"),
  ("circleddotright", "\u{2299}\u{2192}"),
  ("circleddotleft", "\u{2190}\u{2299}"),
  ("multimapbothvert", "\u{FFFD}"),
  ("multimapdotbothvert", "\u{FFFD}"),
  ("multimapdotbothBvert", "\u{FFFD}"),
  ("multimapdotbothAvert", "\u{FFFD}"),
];

/// The mathdesign names of `MDA` and `MDB` (mdbch.sty:490-498), one per formula; msbm's negated pairs at their amssymb
/// slots keep the reference's two characters (ar5iv 49, 2101.11533 `\angle`).
const MATHDESIGN_SYMBOLS: [(&str, &str); 229] = [
  ("smallin", "\u{220A}"),
  ("smallowns", "\u{220D}"),
  ("notsmallin", "\u{FFFD}"),
  ("notsmallowns", "\u{FFFD}"),
  ("rightangle", "\u{221F}"),
  ("diagup", "\u{2571}"),
  ("diagdown", "\u{2572}"),
  ("divideontimes", "\u{22C7}"),
  ("varnothing", "\u{2205}"),
  ("Join", "\u{22C8}"),
  ("udtimes", "\u{FFFD}"),
  ("utimes", "\u{FFFD}"),
  ("dtimes", "\u{FFFD}"),
  ("Finv", "\u{2132}"),
  ("Game", "\u{2141}"),
  ("digammait", "\u{3DD}"),
  ("digamma", "\u{3DD}"),
  ("varkappait", "\u{3F0}"),
  ("varkappa", "\u{3F0}"),
  ("mho", "\u{2127}"),
  ("eth", "\u{F0}"),
  ("eqsim", "\u{2242}"),
  ("beth", "\u{2136}"),
  ("gimel", "\u{2137}"),
  ("daleth", "\u{2138}"),
  ("lessdot", "\u{22D6}"),
  ("gtrdot", "\u{22D7}"),
  ("ltimes", "\u{22C9}"),
  ("rtimes", "\u{22CA}"),
  ("shortmid", "\u{2223}"),
  ("shortparallel", "\u{2225}"),
  ("smallsetminus", "\u{2216}"),
  ("thicksim", "\u{223C}"),
  ("thickapprox", "\u{2248}"),
  ("approxeq", "\u{224A}"),
  ("succapprox", "\u{2AB8}"),
  ("precapprox", "\u{2AB7}"),
  ("curvearrowleft", "\u{21B6}"),
  ("curvearrowright", "\u{21B7}"),
  ("digammaup", "\u{3DD}"),
  ("digamma", "\u{3DD}"),
  ("varkappaup", "\u{3F0}"),
  ("varkappa", "\u{3F0}"),
  ("Bbbk", "\u{1D55C}"),
  ("backepsilon", "\u{3F6}"),
  ("boxdot", "\u{22A1}"),
  ("boxplus", "\u{229E}"),
  ("boxtimes", "\u{22A0}"),
  ("square", "\u{25A1}"),
  ("blacksquare", "\u{25A0}"),
  ("centerdot", "\u{2219}"),
  ("lozenge", "\u{25CA}"),
  ("blacklozenge", "\u{29EB}"),
  ("circlearrowright", "\u{21BB}"),
  ("circlearrowleft", "\u{21BA}"),
  ("rightleftharpoons", "\u{21CC}"),
  ("leftrightharpoons", "\u{21CB}"),
  ("boxminus", "\u{229F}"),
  ("Vdash", "\u{22A9}"),
  ("Vvdash", "\u{22AA}"),
  ("vDash", "\u{22A8}"),
  ("twoheadrightarrow", "\u{21A0}"),
  ("twoheadleftarrow", "\u{219E}"),
  ("leftleftarrows", "\u{21C7}"),
  ("rightrightarrows", "\u{21C9}"),
  ("upuparrows", "\u{21C8}"),
  ("downdownarrows", "\u{21CA}"),
  ("upharpoonright", "\u{21BE}"),
  ("downharpoonright", "\u{21C2}"),
  ("upharpoonleft", "\u{21BF}"),
  ("downharpoonleft", "\u{21C3}"),
  ("rightarrowtail", "\u{21A3}"),
  ("leftarrowtail", "\u{21A2}"),
  ("leftrightarrows", "\u{21C6}"),
  ("rightleftarrows", "\u{21C4}"),
  ("Lsh", "\u{21B0}"),
  ("Rsh", "\u{21B1}"),
  ("rightsquigarrow", "\u{219D}"),
  ("leftrightsquigarrow", "\u{21AD}"),
  ("looparrowleft", "\u{21AB}"),
  ("looparrowright", "\u{21AC}"),
  ("circeq", "\u{2257}"),
  ("succsim", "\u{227F}"),
  ("gtrsim", "\u{2273}"),
  ("gtrapprox", "\u{2A86}"),
  ("multimap", "\u{22B8}"),
  ("therefore", "\u{2234}"),
  ("because", "\u{2235}"),
  ("doteqdot", "\u{2251}"),
  ("triangleq", "\u{225C}"),
  ("precsim", "\u{227E}"),
  ("lesssim", "\u{2272}"),
  ("lessapprox", "\u{2A85}"),
  ("eqslantless", "\u{2A95}"),
  ("eqslantgtr", "\u{2A96}"),
  ("curlyeqprec", "\u{22DE}"),
  ("curlyeqsucc", "\u{22DF}"),
  ("preccurlyeq", "\u{227C}"),
  ("leqq", "\u{2266}"),
  ("leqslant", "\u{2A7D}"),
  ("lessgtr", "\u{2276}"),
  ("backprime", "\u{2035}"),
  ("risingdotseq", "\u{2253}"),
  ("fallingdotseq", "\u{2252}"),
  ("succcurlyeq", "\u{227D}"),
  ("geqq", "\u{2267}"),
  ("geqslant", "\u{2A7E}"),
  ("gtrless", "\u{2277}"),
  ("sqsubset", "\u{228F}"),
  ("sqsupset", "\u{2290}"),
  ("vartriangleright", "\u{22B3}"),
  ("vartriangleleft", "\u{22B2}"),
  ("trianglerighteq", "\u{22B5}"),
  ("trianglelefteq", "\u{22B4}"),
  ("bigstar", "\u{2605}"),
  ("between", "\u{226C}"),
  ("blacktriangledown", "\u{25BC}"),
  ("blacktriangleright", "\u{25B6}"),
  ("blacktriangleleft", "\u{25C0}"),
  ("vartriangle", "\u{25B3}"),
  ("blacktriangle", "\u{25B2}"),
  ("triangledown", "\u{25BD}"),
  ("eqcirc", "\u{2256}"),
  ("lesseqgtr", "\u{22DA}"),
  ("gtreqless", "\u{22DB}"),
  ("lesseqqgtr", "\u{2A8B}"),
  ("gtreqqless", "\u{2A8C}"),
  ("Rrightarrow", "\u{21DB}"),
  ("Lleftarrow", "\u{21DA}"),
  ("veebar", "\u{22BB}"),
  ("barwedge", "\u{22BC}"),
  ("doublebarwedge", "\u{2A5E}"),
  ("angle", "\u{2220}"),
  ("measuredangle", "\u{2221}"),
  ("sphericalangle", "\u{2222}"),
  ("varpropto", "\u{221D}"),
  ("smallsmile", "\u{2323}"),
  ("smallfrown", "\u{2322}"),
  ("Subset", "\u{22D0}"),
  ("Supset", "\u{22D1}"),
  ("Cup", "\u{22D3}"),
  ("Cap", "\u{22D2}"),
  ("curlywedge", "\u{22CF}"),
  ("curlyvee", "\u{22CE}"),
  ("leftthreetimes", "\u{22CB}"),
  ("rightthreetimes", "\u{22CC}"),
  ("subseteqq", "\u{2AC5}"),
  ("supseteqq", "\u{2AC6}"),
  ("bumpeq", "\u{224F}"),
  ("Bumpeq", "\u{224E}"),
  ("lll", "\u{22D8}"),
  ("ggg", "\u{22D9}"),
  ("pitchfork", "\u{22D4}"),
  ("dotplus", "\u{2214}"),
  ("backsim", "\u{223D}"),
  ("backsimeq", "\u{22CD}"),
  ("complement", "\u{2201}"),
  ("intercal", "\u{22BA}"),
  ("circledcirc", "\u{229A}"),
  ("circledast", "\u{229B}"),
  ("circleddash", "\u{229D}"),
  ("lvertneqq", "\u{2268}"),
  ("gvertneqq", "\u{2269}"),
  ("nleq", "\u{2270}"),
  ("ngeq", "\u{2271}"),
  ("nless", "\u{226E}"),
  ("ngtr", "\u{226F}"),
  ("nprec", "\u{2280}"),
  ("nsucc", "\u{2281}"),
  ("lneqq", "\u{2268}"),
  ("gneqq", "\u{2269}"),
  ("nleqslant", "\u{2A7D}\u{338}"),
  ("ngeqslant", "\u{2A7E}\u{338}"),
  ("lneq", "\u{2A87}"),
  ("gneq", "\u{2A88}"),
  ("npreceq", "\u{22E0}"),
  ("nsucceq", "\u{22E1}"),
  ("precnsim", "\u{22E8}"),
  ("succnsim", "\u{22E9}"),
  ("lnsim", "\u{22E6}"),
  ("gnsim", "\u{22E7}"),
  ("nleqq", "\u{2266}\u{338}"),
  ("ngeqq", "\u{2267}\u{338}"),
  ("precneqq", "\u{2AB5}"),
  ("succneqq", "\u{2AB6}"),
  ("precnapprox", "\u{2AB9}"),
  ("succnapprox", "\u{2ABA}"),
  ("lnapprox", "\u{2A89}"),
  ("gnapprox", "\u{2A8A}"),
  ("nsim", "\u{2241}"),
  ("ncong", "\u{2247}"),
  ("varsubsetneq", "\u{228A}"),
  ("varsupsetneq", "\u{228B}"),
  ("nsubseteqq", "\u{2AC5}\u{338}"),
  ("nsupseteqq", "\u{2AC6}\u{338}"),
  ("subsetneqq", "\u{2ACB}"),
  ("supsetneqq", "\u{2ACC}"),
  ("varsubsetneqq", "\u{2ACB}"),
  ("varsupsetneqq", "\u{2ACC}"),
  ("subsetneq", "\u{228A}"),
  ("supsetneq", "\u{228B}"),
  ("nsubseteq", "\u{2288}"),
  ("nsupseteq", "\u{2289}"),
  ("nparallel", "\u{2226}"),
  ("nmid", "\u{2224}"),
  ("nshortmid", "\u{2224}"),
  ("nshortparallel", "\u{2226}"),
  ("nvdash", "\u{22AC}"),
  ("nVdash", "\u{22AE}"),
  ("nvDash", "\u{22AD}"),
  ("nVDash", "\u{22AF}"),
  ("ntrianglerighteq", "\u{22ED}"),
  ("ntrianglelefteq", "\u{22EC}"),
  ("ntriangleleft", "\u{22EA}"),
  ("ntriangleright", "\u{22EB}"),
  ("nleftarrow", "\u{219A}"),
  ("nrightarrow", "\u{219B}"),
  ("nLeftarrow", "\u{21CD}"),
  ("nRightarrow", "\u{21CF}"),
  ("nLeftrightarrow", "\u{21CE}"),
  ("nleftrightarrow", "\u{21AE}"),
  ("nexists", "\u{2204}"),
  ("intclockwise", "\u{2231}"),
  ("ointclockwise", "\u{2232}"),
  ("ointctrclockwise", "\u{2233}"),
  ("oiint", "\u{222F}"),
  ("oiiint", "\u{2230}"),
  ("hslashstroke", "\u{0337}"),
  ("hbarstroke", "\u{0335}"),
];

/// The `U` families of the symbolsC layout, each decoding: pdflatex prints ⩴ ≅ ≠ ⟦ ⟐ (ar5iv 117, 2105.02156's raw
/// `\DeclareSymbolFont{pxfontssymbolsC}{U}{pxsyc}{m}{n}`, txfonts' `txsyc`, kpfonts' light `jkplsyc`), and slot 38 as
/// each font draws it, ≸ in txsyc and ≹ in jkplsyc, `\colonapprox` its pair :≈; kpfonts' whole symbolsC, every glyph
/// with a single character or a spelled pair decoded and the rest U+FFFD under one Warning.
#[test]
fn symbolsc_families_decode_through_their_maps() {
  if !check_requirements(&["kpfonts.sty", "pxsyc.tfm", "txsyc.tfm"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/symbolsc_raw_families_decode.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  // `\txcolonapprox` is its pair, from the family's multichar table (FONTMAPS2): nothing left undecoded
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  // `e \Coloneqq x \mid e\,e` parses with the `\mid` first
  let expected = [
    ("mid", "\u{2223}"),
    ("Coloneqq", "\u{2A74}"),
    ("txcong", "\u{2245}"),
    ("kpneq", "\u{2260}"),
    ("txllbracket", "\u{27E6}"),
    ("kpDiamonddot", "\u{27D0}"),
    ("txcolonapprox", ":\u{2248}"),
    ("txngtrless", "\u{2278}"),
    ("kpngtrless", "\u{2279}"),
    ("txboxbslash", "\u{29C5}"),
  ];
  assert_eq!(named_tokens(&xml), owned(&expected), "{xml}");

  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/kpfonts_symbolsc_are_their_glyphs.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains(
      "Warning:missing_font_encoding:U/jkpsyc Symbol font symbolsC (U/jkpsyc) has no Unicode glyph at slot \"01: the \
       math symbol \\Mapstochar (slot \"01) prints U+FFFD"
    ),
    "{log}"
  );
  assert_eq!(named_tokens(&xml), owned(&KPFONTS_SYMBOLSC), "{xml}");
}

/// mathdesign's `MDA`/`MDB` decode through their encodings' maps, every family alike (charter here): each name the
/// character of its glyph; `\notsmallin`, `\notsmallowns`, `\udtimes`, `\utimes`, `\dtimes` U+FFFD under one Warning;
/// the `\hslash`/`\hbar` strokes "7D/"7E the combining overlays.
#[test]
fn mathdesign_symbols_are_their_glyphs() {
  if !check_requirements(&["mathdesign.sty", "mdbch.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/mathdesign_symbols_are_their_glyphs.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains(
      "Warning:missing_font_encoding:MDA/mdbch Symbol font mathdesignA (MDA/mdbch) has no Unicode glyph at slot \"02: \
       the math symbol \\notsmallin (slot \"02) prints U+FFFD"
    ),
    "{log}"
  );
  assert_eq!(named_tokens(&xml), owned(&MATHDESIGN_SYMBOLS), "{xml}");
}

/// msam's "39 (`axisshort`, a short bar on the math axis) is a minus: the `\shortminus` recipe (ar5iv 100, 1911.08251;
/// 235, 236) in a formula, a subscript and a box, and under another name, warning-free (OXIDIZED_DESIGN_DIVERGENCES
/// #1317).
#[test]
fn amsa_short_minus_is_a_minus() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/fonts-nfss/amsa_short_minus_is_a_minus.tex");
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let expected = [
    ("shortminus", "\u{2212}"),
    ("shortminus", "\u{2212}"),
    ("mydabar", "\u{2212}"),
    ("shortminus", "\u{2212}"),
  ];
  assert_eq!(named_tokens(&xml), owned(&expected), "{xml}");
}

/// The txfonts binding's `\boxbslash` and `\boxslash` are the glyphs txfonts.sty:723,725 declares, `squarebackslash` ⧅
/// and `squareslash` ⧄ (Perl swaps them, KNOWN_PERL_ERRORS #1476), and `\ngtrless`/`\nlessgtr` stay ≸/≹, what txsyc
/// draws at 38/39: the binding and the symbolsC map agree.
#[test]
fn txfonts_box_slashes_are_their_drawings() {
  if !check_requirements(&["txfonts.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/txfonts_box_slashes_are_their_drawings.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let expected = [
    ("boxbslash", "\u{29C5}"),
    ("boxslash", "\u{29C4}"),
    ("ngtrless", "\u{2278}"),
    ("nlessgtr", "\u{2279}"),
  ];
  assert_eq!(named_tokens(&xml), owned(&expected), "{xml}");
}
