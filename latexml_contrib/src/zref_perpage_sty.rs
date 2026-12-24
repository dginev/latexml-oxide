//! zref-perpage.sty — `\zmakeperpage`, perpage.sty's `\MakePerPage` over zref's `.aux` labels: the reset is `page`'s, as
//! `perpage_sty.rs` has it; the start value `[2]` is not read (row PERPAGESTART).
use latexml_package::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  InputDefinitions!("zref-perpage", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  RawTeX!(r"\def\zmakeperpage{\@ifnextchar[\lx@zmakeperpage{\lx@zmakeperpage[]}}%
\def\lx@zmakeperpage[#1]#2{\@addtoreset{#2}{page}}%
\def\zunmakeperpage#1{\@removefromreset{#1}{page}}");
});
