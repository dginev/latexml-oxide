//! mathdesign's `MDA` encoding, its `mathdesignA` symbol font (mdbch.sty:490, and alike in mdput, mdugm, mdpgd, mdici,
//! mdpus): one layout in every family and series (the vf's glyph names, md-chrma.pfb and its siblings, agree slot for
//! slot), largely msam's and msbm's symbols at slots of its own, the blackboard capitals at A-Z (`\mdmathbb`,
//! mdbch.sty:492). Perl ships no map, so every symbol printed U+FFFD (witness 2101.11533, `\angle` at "DC).
//! A slot's character is the one the AMS bindings give the name mdbch.sty declares there (amsa_fontmap.rs,
//! amsb_fontmap.rs, amssymb), else the glyph's own (`\smallin` ∊, `\rightangle` ∟, `\mathbb{1}` 𝟙, the euro, the
//! corners `\ulcorner`… at "F0/"F1/"F8/"F9); a glyph with no single character stays empty, U+FFFD with the font's
//! Warning: the negated `\smallin`/`\smallowns` (2, 3), the circle at "40, the rotated `\Join`s `\udtimes`, `\utimes`,
//! `\dtimes` ("5D-"5F), and the logo at "64. The strokes "7D/"7E, which
//! mdbch.sty:645-646 sets before an `h` for `\hslash` and `\hbar`, are the combining overlays, joined with it to ℏ
//! (witnesses 2209.12478, 2212.13265, 2412.08690, 2601.05962).
use crate::prelude::*;

/// The `MDA` table.
pub fn mda_table() -> Rc<[Option<char>]> {
  let mut map = [None; 256];
  // A-Z: the blackboard capitals, as msbm's (amsb_fontmap.rs).
  let amsb = amsb_fontmap::amsb_table();
  map[0x41..=0x5A].copy_from_slice(&amsb[0x41..=0x5A]);
  #[rustfmt::skip]
  let glyphs = [
    (0x00, '\u{220A}'), // \smallin
    (0x01, '\u{220D}'), // \smallowns
    (0x04, '\u{221F}'), // \rightangle
    (0x1E, '\u{2571}'), // \diagup
    (0x1F, '\u{2572}'), // \diagdown
    (0x31, '\u{1D7D9}'), // the blackboard one, \mathbb{1}
    (0x3E, '\u{22C7}'), // \divideontimes
    (0x3F, '\u{2205}'), // \varnothing
    (0x5C, '\u{22C8}'), // \Join
    (0x60, '\u{2132}'), // \Finv
    (0x61, '\u{2141}'), // \Game
    (0x62, '\u{03DD}'), // \digammait
    (0x63, '\u{03F0}'), // \varkappait
    (0x65, '\u{20AC}'), // the euro
    (0x66, '\u{2127}'), // \mho
    (0x67, '\u{00F0}'), // \eth
    (0x68, '\u{2242}'), // \eqsim
    (0x69, '\u{2136}'), // \beth
    (0x6A, '\u{2137}'), // \gimel
    (0x6B, '\u{2138}'), // \daleth
    (0x6C, '\u{22D6}'), // \lessdot
    (0x6D, '\u{22D7}'), // \gtrdot
    (0x6E, '\u{22C9}'), // \ltimes
    (0x6F, '\u{22CA}'), // \rtimes
    (0x70, '\u{2223}'), // \shortmid
    (0x71, '\u{2225}'), // \shortparallel
    (0x72, '\u{2216}'), // \smallsetminus
    (0x73, '\u{223C}'), // \thicksim
    (0x74, '\u{2248}'), // \thickapprox
    (0x75, '\u{224A}'), // \approxeq
    (0x76, '\u{2AB8}'), // \succapprox
    (0x77, '\u{2AB7}'), // \precapprox
    (0x78, '\u{21B6}'), // \curvearrowleft
    (0x79, '\u{21B7}'), // \curvearrowright
    (0x7A, '\u{03DD}'), // \digamma
    (0x7B, '\u{03F0}'), // \varkappa
    (0x7C, '\u{1D55C}'), // \Bbbk
    (0x7D, '\u{0337}'), // the slanted stroke of \hslash
    (0x7E, '\u{0335}'), // the stroke of \hbar
    (0x7F, '\u{03F6}'), // \backepsilon
    (0x80, '\u{22A1}'), // \boxdot
    (0x81, '\u{229E}'), // \boxplus
    (0x82, '\u{22A0}'), // \boxtimes
    (0x83, '\u{25A1}'), // \square
    (0x84, '\u{25A0}'), // \blacksquare
    (0x85, '\u{2219}'), // \centerdot
    (0x86, '\u{25CA}'), // \lozenge
    (0x87, '\u{29EB}'), // \blacklozenge
    (0x88, '\u{21BB}'), // \circlearrowright
    (0x89, '\u{21BA}'), // \circlearrowleft
    (0x8A, '\u{21CC}'), // \rightleftharpoons
    (0x8B, '\u{21CB}'), // \leftrightharpoons
    (0x8C, '\u{229F}'), // \boxminus
    (0x8D, '\u{22A9}'), // \Vdash
    (0x8E, '\u{22AA}'), // \Vvdash
    (0x8F, '\u{22A8}'), // \vDash
    (0x90, '\u{21A0}'), // \twoheadrightarrow
    (0x91, '\u{219E}'), // \twoheadleftarrow
    (0x92, '\u{21C7}'), // \leftleftarrows
    (0x93, '\u{21C9}'), // \rightrightarrows
    (0x94, '\u{21C8}'), // \upuparrows
    (0x95, '\u{21CA}'), // \downdownarrows
    (0x96, '\u{21BE}'), // \upharpoonright
    (0x97, '\u{21C2}'), // \downharpoonright
    (0x98, '\u{21BF}'), // \upharpoonleft
    (0x99, '\u{21C3}'), // \downharpoonleft
    (0x9A, '\u{21A3}'), // \rightarrowtail
    (0x9B, '\u{21A2}'), // \leftarrowtail
    (0x9C, '\u{21C6}'), // \leftrightarrows
    (0x9D, '\u{21C4}'), // \rightleftarrows
    (0x9E, '\u{21B0}'), // \Lsh
    (0x9F, '\u{21B1}'), // \Rsh
    (0xA0, '\u{219D}'), // \rightsquigarrow
    (0xA1, '\u{21AD}'), // \leftrightsquigarrow
    (0xA2, '\u{21AB}'), // \looparrowleft
    (0xA3, '\u{21AC}'), // \looparrowright
    (0xA4, '\u{2257}'), // \circeq
    (0xA5, '\u{227F}'), // \succsim
    (0xA6, '\u{2273}'), // \gtrsim
    (0xA7, '\u{2A86}'), // \gtrapprox
    (0xA8, '\u{22B8}'), // \multimap
    (0xA9, '\u{2234}'), // \therefore
    (0xAA, '\u{2235}'), // \because
    (0xAB, '\u{2251}'), // \doteqdot
    (0xAC, '\u{225C}'), // \triangleq
    (0xAD, '\u{227E}'), // \precsim
    (0xAE, '\u{2272}'), // \lesssim
    (0xAF, '\u{2A85}'), // \lessapprox
    (0xB0, '\u{2A95}'), // \eqslantless
    (0xB1, '\u{2A96}'), // \eqslantgtr
    (0xB2, '\u{22DE}'), // \curlyeqprec
    (0xB3, '\u{22DF}'), // \curlyeqsucc
    (0xB4, '\u{227C}'), // \preccurlyeq
    (0xB5, '\u{2266}'), // \leqq
    (0xB6, '\u{2A7D}'), // \leqslant
    (0xB7, '\u{2276}'), // \lessgtr
    (0xB8, '\u{2035}'), // \backprime
    (0xB9, '\u{2212}'), // \dabar@, as msam's "39
    (0xBA, '\u{2253}'), // \risingdotseq
    (0xBB, '\u{2252}'), // \fallingdotseq
    (0xBC, '\u{227D}'), // \succcurlyeq
    (0xBD, '\u{2267}'), // \geqq
    (0xBE, '\u{2A7E}'), // \geqslant
    (0xBF, '\u{2277}'), // \gtrless
    (0xC0, '\u{228F}'), // \sqsubset
    (0xC1, '\u{2290}'), // \sqsupset
    (0xC2, '\u{22B3}'), // \vartriangleright
    (0xC3, '\u{22B2}'), // \vartriangleleft
    (0xC4, '\u{22B5}'), // \trianglerighteq
    (0xC5, '\u{22B4}'), // \trianglelefteq
    (0xC6, '\u{2605}'), // \bigstar
    (0xC7, '\u{226C}'), // \between
    (0xC8, '\u{25BC}'), // \blacktriangledown
    (0xC9, '\u{25B6}'), // \blacktriangleright
    (0xCA, '\u{25C0}'), // \blacktriangleleft
    (0xCB, '\u{2192}'), // the head of \dashrightarrow
    (0xCC, '\u{2190}'), // the head of \dashleftarrow
    (0xCD, '\u{25B3}'), // \vartriangle
    (0xCE, '\u{25B2}'), // \blacktriangle
    (0xCF, '\u{25BD}'), // \triangledown
    (0xD0, '\u{2256}'), // \eqcirc
    (0xD1, '\u{22DA}'), // \lesseqgtr
    (0xD2, '\u{22DB}'), // \gtreqless
    (0xD3, '\u{2A8B}'), // \lesseqqgtr
    (0xD4, '\u{2A8C}'), // \gtreqqless
    (0xD5, '\u{00A5}'), // the yen
    (0xD6, '\u{21DB}'), // \Rrightarrow
    (0xD7, '\u{21DA}'), // \Lleftarrow
    (0xD8, '\u{2713}'), // \checkmark
    (0xD9, '\u{22BB}'), // \veebar
    (0xDA, '\u{22BC}'), // \barwedge
    (0xDB, '\u{2A5E}'), // \doublebarwedge
    (0xDC, '\u{2220}'), // \angle
    (0xDD, '\u{2221}'), // \measuredangle
    (0xDE, '\u{2222}'), // \sphericalangle
    (0xDF, '\u{221D}'), // \varpropto
    (0xE0, '\u{2323}'), // \smallsmile
    (0xE1, '\u{2322}'), // \smallfrown
    (0xE2, '\u{22D0}'), // \Subset
    (0xE3, '\u{22D1}'), // \Supset
    (0xE4, '\u{22D3}'), // \Cup
    (0xE5, '\u{22D2}'), // \Cap
    (0xE6, '\u{22CF}'), // \curlywedge
    (0xE7, '\u{22CE}'), // \curlyvee
    (0xE8, '\u{22CB}'), // \leftthreetimes
    (0xE9, '\u{22CC}'), // \rightthreetimes
    (0xEA, '\u{2AC5}'), // \subseteqq
    (0xEB, '\u{2AC6}'), // \supseteqq
    (0xEC, '\u{224F}'), // \bumpeq
    (0xED, '\u{224E}'), // \Bumpeq
    (0xEE, '\u{22D8}'), // \lll
    (0xEF, '\u{22D9}'), // \ggg
    (0xF0, '\u{231C}'), // \ulcorner
    (0xF1, '\u{231D}'), // \urcorner
    (0xF2, '\u{00AE}'), // \circledR
    (0xF4, '\u{22D4}'), // \pitchfork
    (0xF5, '\u{2214}'), // \dotplus
    (0xF6, '\u{223D}'), // \backsim
    (0xF7, '\u{22CD}'), // \backsimeq
    (0xF8, '\u{231E}'), // \llcorner
    (0xF9, '\u{231F}'), // \lrcorner
    (0xFA, '\u{2720}'), // \maltese
    (0xFB, '\u{2201}'), // \complement
    (0xFC, '\u{22BA}'), // \intercal
    (0xFD, '\u{229A}'), // \circledcirc
    (0xFE, '\u{229B}'), // \circledast
    (0xFF, '\u{229D}'), // \circleddash
  ];
  for (slot, glyph) in glyphs {
    map[slot] = Some(glyph);
  }
  Rc::from(map)
}

LoadDefinitions!({
  DeclareFontMap!("MDA", mda_table());
  DefMathLigature!("\u{0335}h", "\u{210F}", role => "ID", meaning => "Planck-constant-over-2-pi");
  DefMathLigature!("\u{0337}h", "\u{210F}", role => "ID", meaning => "Planck-constant-over-2-pi");
});
