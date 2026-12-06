//! tocloft.sty — the lists of contents, figures and tables, laid out. Interpreted raw, for its `\cft…` parameters and
//! commands that classes and documents set, with the kernel's own lists put back where tocloft puts its
//! `\tableofcontents`, `\listoffigures` and `\listoftables`: those head an untitled `\@starttoc` list (sect08.rs) with a
//! styled paragraph, where the kernel's are one titled `<TOC>` (Perl has no binding, and its `\@starttoc` lists nothing
//! under `rawstyles`; SciPost.cls loads it: 1811.09408, 2105.01655, 2203.11601).
//!
//! tocloft replaces the three lists in begin-document hooks unless `titles` (tocloft.sty:118-140, 536-538, 638-640).
//! The kernel's lists, saved as `\lx@tableofcontents`, `\lx@listoffigures`, `\lx@listoftables` (sect04.rs), are put
//! back under the same condition (with `titles` the class's lists stay) by a begin-document hook registered right after
//! tocloft's, so a hook a class or document adds later still wins, as in TeX. `\newlistof` lists stay tocloft's (no
//! kernel list to put back): its heading, and no list, `\addcontentsline` alone filling it (sect08.rs
//! `\lx@starttoc@listof`, row STARTTOCENTRY). Guards `perfect_kernel_batch61::tocloft_keeps_the_kernel_lists`,
//! `tocloft_restores_where_tocloft_replaces`, `tocloft_reads_tocbibind_conditionals`; repro
//! `singletons/tocloft_toc_entries`. (OD #446)
use latexml_package::prelude::*;

LoadDefinitions!({
  // tocloft.sty:1126-1156 puts its pre- and post-list hooks (`\cft<ext>prehook`) around `\@starttoc` only while that is
  // latex.ltx's, else warns and bails out; the kernel's also puts the list in place (sect08.rs), so tocloft is shown
  // latex.ltx's while it loads, and its hooks then go around the kernel's. A `\@starttoc` patched before (parskip.sty)
  // is left to tocloft's own test.
  Digest!(
    r"\let\lx@cft@swapped\relax
\ifx\@starttoc\lx@kernel@starttoc
  \def\lx@cft@latex@starttoc#1{\begingroup\makeatletter\@input{\jobname.#1}\if@filesw\expandafter\newwrite
    \csname tf@#1\endcsname\immediate\openout\csname tf@#1\endcsname\jobname.#1\relax\fi\@nobreakfalse\endgroup}%
  \let\@starttoc\lx@cft@latex@starttoc\let\lx@cft@swapped\@empty
\fi"
  )?;
  InputDefinitions!("tocloft", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // (tocloft quit early, `\@cftquit`: the kernel's back.) tocloft.sty:1137-1148's body, the kernel's list in it, so
  // parskip.sty:73's later `\patchcmd` finds its `\begingroup \makeatletter`.
  Digest!(
    r"\ifx\lx@cft@swapped\@empty
  \ifx\@starttoc\lx@cft@latex@starttoc\let\@starttoc\lx@kernel@starttoc
  \else\def\@starttoc#1{\csname cft#1prehook\endcsname\begingroup\makeatletter\lx@starttoc@list{#1}\@input{\jobname.#1}%
    \if@filesw\expandafter\newwrite\csname tf@#1\endcsname\immediate\openout\csname tf@#1\endcsname\jobname.#1\relax\fi%
    \@nobreakfalse\endgroup\csname cft#1posthook\endcsname}\fi
\fi"
  )?;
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
