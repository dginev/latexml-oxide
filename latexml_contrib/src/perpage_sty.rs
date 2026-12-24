//! perpage.sty — counters reset on each page. The package learns the pages from its `.aux`; we have neither, so the reset
//! is the one LaTeX's `page` counter makes, which the footnotes meet where their marks run out (`step_page_note`).
use latexml_package::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  InputDefinitions!("perpage", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // (`pabs@page` is no counter but code the package has `\stepcounter{page}` run, perpage.sty:48-51, for the `.aux`)
  RawTeX!(r"\def\MakePerPage{\@ifnextchar[\lx@makeperpage{\lx@makeperpage[]}}%
\def\lx@makeperpage[#1]#2{\@addtoreset{#2}{page}}%
\let\MakeSortedPerPage\MakePerPage
\@removefromreset{pabs@page}{page}");
});
