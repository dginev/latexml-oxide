//! tocloft.sty — the lists of contents, figures and tables, laid out. Interpreted raw, for its `\cft…` parameters and
//! commands that classes and documents set, with the kernel's own lists put back where tocloft puts its
//! `\tableofcontents`, `\listoffigures` and `\listoftables`: those run `\@starttoc`, which reads a `.toc` LaTeXML never
//! writes, so only their heading was left and the `<TOC>` was lost (Perl has no binding and the same loss under
//! `rawstyles`; SciPost.cls loads it: 1811.09408, 2105.01655, 2203.11601).
//!
//! tocloft replaces the three lists in begin-document hooks unless `titles` (tocloft.sty:118-140, 536-538, 638-640).
//! The kernel's lists, saved as `\lx@tableofcontents`, `\lx@listoffigures`, `\lx@listoftables` (sect04.rs), are put
//! back under the same condition (with `titles` the class's lists stay) by a begin-document hook registered right after
//! tocloft's, so a hook a class or document adds later still wins, as in TeX. `\newlistof` lists stay tocloft's (no
//! kernel list to put back). Guards `perfect_kernel_batch61::tocloft_keeps_the_kernel_lists`,
//! `tocloft_restores_where_tocloft_replaces`, `tocloft_reads_tocbibind_conditionals`; repro
//! `singletons/tocloft_toc_entries`. (OD #446)
use latexml_package::prelude::*;

LoadDefinitions!({
  InputDefinitions!("tocloft", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // Under tocloft's own condition (`titles` keeps the class's lists) and at its own time: tocloft replaces all three in
  // begin-document hooks (tocloft.sty:118-140, 536-538, 638-640), and this one, registered after them, runs right after
  // them and before any hook a class or document adds later, as in TeX.
  // Only when tocloft went that far: it stops early (`\@cftquit`, tocloft.sty:43-52) under a class with neither
  // `\chapter` nor `\section`, registering none of its hooks; `\cftparskip` comes after that point.
  Digest!(
    r"\@ifundefined{cftparskip}{}{\if@cftnctoc\else\AtBeginDocument{\let\tableofcontents\lx@tableofcontents
    \let\listoffigures\lx@listoffigures\let\listoftables\lx@listoftables}\fi}"
  )?;
});
