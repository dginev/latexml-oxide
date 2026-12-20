//! The `symbolsC` layout of txfonts (`U/txsyc`, txfonts.sty:112), pxfonts (`U/pxsyc`) and kpfonts (`U/jkpsyc`,
//! `U/jkplsyc`, kpfonts.sty:568-577): the glyph names at slots 0-152 agree (txsyc.afm, pxsyc.afm, jkpsyc.pfb's built-in
//! encoding) and the three packages declare the same names there, but kpfonts draws 38/39 the other way
//! (`jkpsyc_table`). Served by `u_fontmap.rs` as the `U`-encoding family maps; Perl ships none, and its txfonts/pxfonts
//! bindings define the names directly, so only a raw `\DeclareSymbolFont{…}{U}{pxsyc}` or a raw-loaded kpfonts reached
//! the font, and every symbol printed U+FFFD (witnesses 2206.07470 kpfonts `\cong`, `\neq`; 2105.02156 a raw
//! `\Coloneqq` at 70). A slot holds the character of the glyph the font draws, checked against its glyph name and
//! unicode-math-table.tex; where the drawing and the name disagree, the drawing wins. A glyph with no single character
//! is empty in the table: the colon pairs `\colonapprox`… `\Colonsim` (13-16), `\Eqqcolon`, `\coloneq`, `\eqcolon`,
//! `\Coloneq`, `\Eqcolon` (68-69, 71-73), the negations Unicode spells with U+0338 (30-31, 34-35, 40-43, 51-52, 54-58,
//! 62-63, 97-98), `\strictiff` (76), the circled `\wedge`/`\vee` (84-85) and the box, diamond and circle arrows
//! (128-143, 145-148) decode to their strings ([`TXSYC_MULTICHAR`]); the rest stay U+FFFD with the font's Warning: the
//! arrow-building bars (1, 4, 6, `\leadstoext` 122), the solid and vertical multimaps (20-22, 149-152),
//! `\varparallelinv` and its negations (10-12), `\VvDash` (26), `\openJoin`, `\opentimes` (91, 93), `\nplus` (96),
//! `\dashleftrightarrow` (101), `\Wr` (109), `\sqcupplus`, `\sqcapplus` (124-125).
use crate::prelude::*;

/// The symbolsC table of txfonts and pxfonts (`U/txsyc`, `U/pxsyc`): slots 0-152, the rest of the font empty.
pub fn txsyc_table() -> Rc<[Option<char>]> {
  let mut map = [None; 256];
  #[rustfmt::skip]
  let glyphs = [
    (0, '\u{2ADE}'), // \mappedfromchar
    (2, '\u{2AE4}'), // \Mappedfromchar
    (3, '\u{2AE3}'), // \mmapstochar
    (5, '\u{2AE5}'), // \Mmapstochar
    (7, '\u{26AA}'), // \medcirc
    (8, '\u{26AB}'), // \medbullet
    (9, '\u{2AFD}'), // \varparallel
    (17, '\u{2250}'), // \doteq
    (18, '\u{27DC}'), // \multimapinv
    (19, '\u{29DF}'), // \multimapboth
    (23, '\u{22B6}'), // \multimapdotbothA
    (24, '\u{22B7}'), // \multimapdotbothB
    (25, '\u{22AB}'), // \VDash
    (27, '\u{2245}'), // \cong
    (28, '\u{2AB3}'), // \preceqq
    (29, '\u{2AB4}'), // \succeqq
    (32, '\u{2274}'), // \nlesssim
    (33, '\u{2275}'), // \ngtrsim
    (36, '\u{22E0}'), // \npreccurlyeq
    (37, '\u{22E1}'), // \nsucccurlyeq
    // txsyc and pxsyc draw `notgreaterorless` as ≸ and `notlessorgreater` as ≹, against their names (pdflatex);
    // kpfonts draws them as named (`jkpsyc_table`).
    (38, '\u{2278}'), // \ngtrless
    (39, '\u{2279}'), // \nlessgtr
    (44, '\u{2260}'), // \neq
    (45, '\u{226D}'), // \nasymp
    (46, '\u{2262}'), // \nequiv
    (47, '\u{2241}'), // \nsim
    (48, '\u{2249}'), // \napprox
    (49, '\u{2284}'), // \nsubset
    (50, '\u{2285}'), // \nsupset
    (53, '\u{2249}'), // \nthickapprox
    (59, '\u{2244}'), // \nsimeq, U+2243 U+0338 composed
    (60, '\u{2209}'), // \notin
    (61, '\u{220C}'), // \notni
    (64, '\u{22E2}'), // \nsqsubseteq
    (65, '\u{22E3}'), // \nsqsupseteq
    (66, '\u{2254}'), // \coloneqq
    (67, '\u{2255}'), // \eqqcolon
    (70, '\u{2A74}'), // \Coloneqq
    (74, '\u{297D}'), // \strictif
    (75, '\u{297C}'), // \strictfi
    (77, '\u{214B}'), // \invamp
    (78, '\u{27C5}'), // \lbag
    (79, '\u{27C6}'), // \rbag
    (80, '\u{27C5}'), // \Lbag, the large \lbag
    (81, '\u{27C6}'), // \Rbag
    (82, '\u{29C0}'), // \circledless
    (83, '\u{29C1}'), // \circledgtr
    (86, '\u{29B6}'), // \circledbar
    (87, '\u{29B8}'), // \circledbslash
    (88, '\u{22C9}'), // \lJoin
    (89, '\u{22CA}'), // \rJoin
    (90, '\u{22C8}'), // \Join
    (92, '\u{22C8}'), // \lrtimes
    (94, '\u{25C7}'), // \Diamond
    (95, '\u{25C6}'), // \Diamondblack
    (99, '\u{21E0}'), // \dashleftarrow
    (100, '\u{21E2}'), // \dashrightarrow
    (102, '\u{21DC}'), // \leftsquigarrow
    (103, '\u{2900}'), // \ntwoheadrightarrow
    (104, '\u{2B34}'), // \ntwoheadleftarrow
    (105, '\u{29C6}'), // \boxast
    (106, '\u{29C5}'), // \boxbslash, `squarebackslash` (Perl swaps the pair: KNOWN_PERL_ERRORS #1476)
    (107, '\u{25EB}'), // \boxbar
    (108, '\u{29C4}'), // \boxslash, `squareslash`
    (110, '\u{019B}'), // \lambdaslash
    (111, '\u{019B}'), // \lambdabar
    (112, '\u{2667}'), // \varclubsuit
    (113, '\u{2666}'), // \vardiamondsuit
    (114, '\u{2665}'), // \varheartsuit
    (115, '\u{2664}'), // \varspadesuit
    (116, '\u{21D7}'), // \Nearrow
    (117, '\u{21D8}'), // \Searrow
    (118, '\u{21D6}'), // \Nwarrow
    (119, '\u{21D9}'), // \Swarrow
    (120, '\u{2AEA}'), // \Top
    (121, '\u{2AEB}'), // \Bot, \Perp
    (123, '\u{219D}'), // \leadsto
    (126, '\u{27E6}'), // \llbracket
    (127, '\u{27E7}'), // \rrbracket
    (144, '\u{27D0}'), // \Diamonddot
  ];
  for (slot, glyph) in glyphs {
    map[slot] = Some(glyph);
  }
  Rc::from(map)
}

/// The symbolsC table of kpfonts (`U/jkpsyc`, `U/jkplsyc`): txsyc's, but slots 38/39 drawn as their names say, ≹ and ≸
/// (pdflatex; unicode-math-table.tex:448-449).
pub fn jkpsyc_table() -> Rc<[Option<char>]> {
  let mut map = txsyc_table().to_vec();
  map[38] = Some('\u{2279}'); // \ngtrless
  map[39] = Some('\u{2278}'); // \nlessgtr
  Rc::from(map)
}

/// The symbolsC glyphs (txsyc, pxsyc, jkpsyc alike) that are a pair, or a base with a combining overlay: the txfonts
/// binding's own spellings of the names txfonts.sty:595-772 and kpfonts.sty:970-1097 declare at these slots, each
/// checked against a pdflatex render of the slot beside the spelling (`\coloneq` ":-" is the font's colon and minus).
/// Served as the families' `_fontmap_multichar` tables (u_fontmap.rs), which `\DeclareMathSymbol` consults
/// (`font_decode_str`). The other 22 empty slots have no spelling there and stay U+FFFD: the arrow-building bars, the
/// `\varparallelinv` family, the solid and vertical multimaps, `\VvDash`, `\openJoin`, `\opentimes`, `\nplus`,
/// `\dashleftrightarrow`, `\Wr`, `\leadstoext`, `\sqcupplus`, `\sqcapplus`. Witness 2206.07470 (kpfonts).
#[rustfmt::skip]
pub const TXSYC_MULTICHAR: [(u8, &str); 51] = [
    (13, ":\u{2248}"), // \colonapprox
    (14, ":\u{223C}"), // \colonsim
    (15, "::\u{2248}"), // \Colonapprox
    (16, "::\u{223C}"), // \Colonsim
    (30, "\u{227E}\u{0338}"), // \nprecsim
    (31, "\u{227F}\u{0338}"), // \nsuccsim
    (34, "\u{2A85}\u{0338}"), // \nlessapprox
    (35, "\u{2A86}\u{0338}"), // \ngtrapprox
    (40, "\u{224F}\u{0338}"), // \nbumpeq
    (41, "\u{224E}\u{0338}"), // \nBumpeq
    (42, "\u{223D}\u{0337}"), // \nbacksim
    (43, "\u{22CD}\u{0338}"), // \nbacksimeq
    (51, "\u{226A}\u{0338}"), // \nll
    (52, "\u{226B}\u{0338}"), // \ngg
    (54, "\u{224A}\u{0338}"), // \napproxeq
    (55, "\u{2AB7}\u{0338}"), // \nprecapprox
    (56, "\u{2AB8}\u{0338}"), // \nsuccapprox
    (57, "\u{2AB3}\u{0338}"), // \npreceqq
    (58, "\u{2AB4}\u{0338}"), // \nsucceqq
    (62, "\u{22D0}\u{0338}"), // \nSubset
    (63, "\u{22D1}\u{0338}"), // \nSupset
    (68, ":-"), // \coloneq
    (69, "-:"), // \eqcolon
    (71, "=::"), // \Eqqcolon
    (72, "::-"), // \Coloneq
    (73, "-::"), // \Eqcolon
    (76, "\u{297C}\u{297D}"), // \strictiff
    (84, "\u{2227}\u{20DD}"), // \circledwedge
    (85, "\u{2228}\u{20DD}"), // \circledvee
    (97, "\u{228F}\u{0338}"), // \nsqsubset
    (98, "\u{2290}\u{0338}"), // \nsqsupset
    (128, "\u{25A1}\u{2192}"), // \boxright
    (129, "\u{2190}\u{25A1}"), // \boxleft
    (130, "\u{22A1}\u{2192}"), // \boxdotright
    (131, "\u{2190}\u{22A1}"), // \boxdotleft
    (132, "\u{25C7}\u{2192}"), // \Diamondright
    (133, "\u{2190}\u{25C7}"), // \Diamondleft
    (134, "\u{27D0}\u{2192}"), // \Diamonddotright
    (135, "\u{2190}\u{27D0}"), // \Diamonddotleft
    (136, "\u{25A1}\u{21D2}"), // \boxRight
    (137, "\u{21D0}\u{25A1}"), // \boxLeft
    (138, "\u{22A1}\u{21D2}"), // \boxdotRight
    (139, "\u{21D0}\u{22A1}"), // \boxdotLeft
    (140, "\u{25C7}\u{21D2}"), // \DiamondRight
    (141, "\u{21D0}\u{25C7}"), // \DiamondLeft
    (142, "\u{27D0}\u{21D2}"), // \DiamonddotRight
    (143, "\u{21D0}\u{27D0}"), // \DiamonddotLeft
    (145, "\u{25CB}\u{2192}"), // \circleright
    (146, "\u{2190}\u{25CB}"), // \circleleft
    (147, "\u{2299}\u{2192}"), // \circleddotright
    (148, "\u{2190}\u{2299}"), // \circleddotleft
];
