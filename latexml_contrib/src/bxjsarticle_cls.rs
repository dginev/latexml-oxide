//! The bxjs classes (bxjsarticle, bxjsbook, bxjsreport, bxjsslide; Perl: no binding) are read raw with `\!` held as
//! `\def\!#1{\noexpand#1}` while they and what they load are read, the kernel's `\!` back after: their pdfTeX date
//! `\bxjs@today` reads a kanji's three UTF-8 octets with `\def\!#1#2#3` (bxjsarticle.cls:2497, bxjsbook.cls:2604,
//! bxjsreport.cls:2627, bxjsslide.cls:2495), and we read the character as one token (2605.05056: 2 Errors). Guards
//! `perfect_kernel_batchbxjsoctets::{bxjs_classes_build_today_as_pdflatex, bxjs_ja_standard_builds_today_as_pdflatex}`
//! (OD #1497).
use latexml_package::{
  prelude::*,
  shipped_class::{RawRead, read_raw},
};

/// `\!` read as one character's `\noexpand`, held while a bxjs class loads (see the module doc).
pub(crate) const BXJS_HELD: &[(&str, &str)] = &[("\\!", r"\def\!#1{\noexpand#1}")];

const BXJSARTICLE: RawRead = RawRead {
  held: BXJS_HELD,
  ..RawRead::new("bxjsarticle", "cls")
};

LoadDefinitions!({
  read_raw(&BXJSARTICLE)?;
});
