//! mathdesign's `MDB` encoding, its `mathdesignB` symbol font (mdbch.sty:497, and alike in mdput, mdugm, mdpgd, mdici,
//! mdpus): one layout in every family and series (md-chrmb.pfb and its siblings), msbm's negated relations at slots
//! 0-62 and the clockwise and contour integrals at "80-"89, each in a text and a display size. Perl ships no map
//! (witness 2101.11533). A slot's character is the one amsb_fontmap.rs and the AMS bindings give the name mdbch.sty
//! declares there, else the glyph's own (the integrals, as txfonts_sty.rs names them, `\intclockwise` ∱); the
//! negations Unicode spells with U+0338 — `\nleqslant`, `\ngeqslant`, `\nleqq`, `\ngeqq`, `\nsubseteqq`,
//! `\nsupseteqq` ("0A, "0B, "14, "15, "22, "23, as msbm's) — stay empty, U+FFFD with the font's Warning.
use crate::prelude::*;

/// The `MDB` table.
pub fn mdb_table() -> Rc<[Option<char>]> {
  let mut map = [None; 256];
  #[rustfmt::skip]
  let glyphs = [
    (0x00, '\u{2268}'), // \lvertneqq
    (0x01, '\u{2269}'), // \gvertneqq
    (0x02, '\u{2270}'), // \nleq
    (0x03, '\u{2271}'), // \ngeq
    (0x04, '\u{226E}'), // \nless
    (0x05, '\u{226F}'), // \ngtr
    (0x06, '\u{2280}'), // \nprec
    (0x07, '\u{2281}'), // \nsucc
    (0x08, '\u{2268}'), // \lneqq
    (0x09, '\u{2269}'), // \gneqq
    (0x0C, '\u{2A87}'), // \lneq
    (0x0D, '\u{2A88}'), // \gneq
    (0x0E, '\u{22E0}'), // \npreceq
    (0x0F, '\u{22E1}'), // \nsucceq
    (0x10, '\u{22E8}'), // \precnsim
    (0x11, '\u{22E9}'), // \succnsim
    (0x12, '\u{22E6}'), // \lnsim
    (0x13, '\u{22E7}'), // \gnsim
    (0x16, '\u{2AB5}'), // \precneqq
    (0x17, '\u{2AB6}'), // \succneqq
    (0x18, '\u{2AB9}'), // \precnapprox
    (0x19, '\u{2ABA}'), // \succnapprox
    (0x1A, '\u{2A89}'), // \lnapprox
    (0x1B, '\u{2A8A}'), // \gnapprox
    (0x1C, '\u{2241}'), // \nsim
    (0x1D, '\u{2247}'), // \ncong
    (0x20, '\u{228A}'), // \varsubsetneq
    (0x21, '\u{228B}'), // \varsupsetneq
    (0x24, '\u{2ACB}'), // \subsetneqq
    (0x25, '\u{2ACC}'), // \supsetneqq
    (0x26, '\u{2ACB}'), // \varsubsetneqq
    (0x27, '\u{2ACC}'), // \varsupsetneqq
    (0x28, '\u{228A}'), // \subsetneq
    (0x29, '\u{228B}'), // \supsetneq
    (0x2A, '\u{2288}'), // \nsubseteq
    (0x2B, '\u{2289}'), // \nsupseteq
    (0x2C, '\u{2226}'), // \nparallel
    (0x2D, '\u{2224}'), // \nmid
    (0x2E, '\u{2224}'), // \nshortmid
    (0x2F, '\u{2226}'), // \nshortparallel
    (0x30, '\u{22AC}'), // \nvdash
    (0x31, '\u{22AE}'), // \nVdash
    (0x32, '\u{22AD}'), // \nvDash
    (0x33, '\u{22AF}'), // \nVDash
    (0x34, '\u{22ED}'), // \ntrianglerighteq
    (0x35, '\u{22EC}'), // \ntrianglelefteq
    (0x36, '\u{22EA}'), // \ntriangleleft
    (0x37, '\u{22EB}'), // \ntriangleright
    (0x38, '\u{219A}'), // \nleftarrow
    (0x39, '\u{219B}'), // \nrightarrow
    (0x3A, '\u{21CD}'), // \nLeftarrow
    (0x3B, '\u{21CF}'), // \nRightarrow
    (0x3C, '\u{21CE}'), // \nLeftrightarrow
    (0x3D, '\u{21AE}'), // \nleftrightarrow
    (0x3E, '\u{2204}'), // \nexists
    (0x80, '\u{2231}'), (0x81, '\u{2231}'), // \intclockwise, its display size
    (0x82, '\u{2232}'), (0x83, '\u{2232}'), // \ointclockwise
    (0x84, '\u{2233}'), (0x85, '\u{2233}'), // \ointctrclockwise
    (0x86, '\u{222F}'), (0x87, '\u{222F}'), // \oiint
    (0x88, '\u{2230}'), (0x89, '\u{2230}'), // \oiiint
  ];
  for (slot, glyph) in glyphs {
    map[slot] = Some(glyph);
  }
  Rc::from(map)
}

LoadDefinitions!({
  DeclareFontMap!("MDB", mdb_table());
});
