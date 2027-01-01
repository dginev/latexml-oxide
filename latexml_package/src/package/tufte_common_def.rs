//! tufte-common.def: what tufte-book, tufte-handout and the classes built on them share.
//!
//! The file is read raw, a paper's own copy included: its numbers, lists, title page and type are right so. Its notes,
//! float captions and margin floats meet our kernel's locked `\footnote`, `\@footnotetext` and `{figure}`; those parts
//! are joined to the kernel's here, by the class's own workers, which documents redefine (1901.11040, 2006.06514,
//! 1203.4558). Perl has no binding. Issue 1027.
use crate::{
  engine::latex_constructs::declare_title_footnote_counting,
  package::margin_floats::define_margin_floats, prelude::*,
};

#[rustfmt::skip]
LoadDefinitions!({
  // Once: before the document's own tufte-common-local.tex, which the file reads at its end (:2017) and whose
  // definitions win, else after the file.
  DefPrimitive!("\\lx@tufte@join", sub[_args] {
    if !lookup_bool("lx@tufte@joined") {
      assign_value("lx@tufte@joined", true, Some(Scope::Global));
      join_the_kernel()?;
    }
  });
  RawTeX!(r"\ifdefined\AddToHook\AddToHook{file/tufte-common-local.tex/before}{\lx@tufte@join}\fi");
  InputDefinitions!("tufte-common", extension => Some("def".into()), noltxml => true);
  Digest!("\\lx@tufte@join")?;
});

#[rustfmt::skip]
fn join_the_kernel() -> Result<()> {
  // Notes. `\@tufte@sidenote` (:1049-1079) runs as it is: its `\@footnotemark\@footnotetext` is one note (sect03.rs),
  // the comma between two marks in a row the class's (:993), and the citations it collects stand at the note's end,
  // where the class's own `\@tufte@print@citations` would set a margin note beside it.
  RawTeX!(r"\def\@footnotemark{\leavevmode\ifhmode\@tufte@check@multiple@sidenotes\fi\lx@footnotemark}
\def\lx@note@tail{\ifx\@tufte@citations\@empty\else\space
  \let\lx@tufte@marginpar\marginpar\let\marginpar\@firstofone\@tufte@print@citations
  \let\marginpar\lx@tufte@marginpar\gdef\@tufte@citations{}\fi}
\def\lx@tufte@if@natbib{\@ifundefined{if@tufte@loadnatbib}\@firstofone{\csname if@tufte@loadnatbib\endcsname\expandafter\@firstofone\else\expandafter\@gobble\fi}}
\renewcommand\marginnote[2][0pt]{%
  \lx@tufte@if@natbib{\let\cite\@tufte@infootnote@cite}\gdef\@tufte@citations{}%
  \marginpar{\@tufte@marginnote@font\@tufte@marginnote@justification\@tufte@margin@par\noindent#2\lx@note@tail}%
  \lx@tufte@if@natbib{\let\cite\@tufte@normal@cite}}");
  // `\footnote` is the class's too (:1082).
  DefMacro!("\\footnote", r"\optparams{\@tufte@sidenote}{[][0pt]}", protected => true, locked => true);

  // Captions: `\caption[<short>][<offset>]{…}` (:1207-1247) as a float begins, the offset dropped, an empty short
  // title none. `\@tufte@orig@caption` is the class's name for LaTeX's, which documents take back (2406.08929); ours
  // is another, as a float of the class in this one gives that name our `\caption`.
  RawTeX!(r"\long\def\lx@tufte@set@caption[#1][#2]#3{\ifx\lx@tufte@caption#1\lx@tufte@caption
    \lx@tufte@latex@caption{#3}\else\lx@tufte@latex@caption[{#1}]{#3}\fi}
\def\lx@tufte@caption{\@ifstar{\lx@tufte@latex@caption*}{\optparams{\lx@tufte@set@caption}{[][0pt]}}}
\def\lx@tufte@begin@figure{\ifx\caption\lx@tufte@caption\else\let\lx@tufte@latex@caption\caption
  \global\let\@tufte@orig@caption\caption\global\let\@tufte@orig@label\label\let\caption\lx@tufte@caption\fi}
\g@addto@macro\lx@floatbox@reset{\lx@tufte@begin@float}");
  // That `\caption` is LaTeXML's own, for the environments our kernel begins. A float opened by `\@float` keeps the
  // `\caption` in force, as do the floats in it (the `\let` ends with its group): the class's `{@tufte@float}` stores
  // the caption for the float's end (:1247, :1267; 1802.01772).
  DefMacro!("\\lx@tufte@begin@float", sub[_args] {
    Ok(if opened_by_latex_float() {
      Tokens!(T_CS!("\\let"), T_CS!("\\lx@tufte@begin@float"), T_CS!("\\relax"))
    } else {
      Tokens!(T_CS!("\\lx@tufte@begin@figure"))
    })
  });
  define_margin_floats("\\@tufte@caption@font")?;

  // The title: what the class's `\title` and `\author` store beside the title (:577-606), by the replay of the
  // definitions our lock refused; theirs asks `\isempty`, which xifthen defines only inside `\ifthenelse`.
  RawTeX!(r"\long\def\lx@tufte@field#1#2#3{\begingroup\def\thanks##1{}\def\footnote##1{}%
  \expandafter\protected@xdef\csname thankless#1\endcsname{#3}\endgroup
  \ifx\lx@tufte@field#2\lx@tufte@field\expandafter\gdef\csname plain#1\expandafter\endcsname\expandafter{\csname thankless#1\endcsname}%
  \else\expandafter\gdef\csname plain#1\endcsname{#2}\fi}");
  DefMacro!("\\lx@dropped@title[]{}", "\\lx@tufte@field{title}{#1}{#2}");
  DefMacro!("\\lx@dropped@author[]{}", "\\lx@tufte@field{author}{#1}{#2}");
  // The class's title page (:1541-1555) prints both where the frontmatter holds them already: there they are empty
  // (1203.4558, 1511.03457, 1611.00685, 2403.00457, 2004.05631); a copyright page after it still names the author. The
  // class's code stays in the macro, where a document's `\patchcmd` finds it.
  RawTeX!(r"\ifdefined\maketitlepage\edef\maketitlepage{%
  \unexpanded{\begingroup\let\thanklesstitle\@empty\let\thanklessauthor\@empty}%
  \unexpanded\expandafter{\maketitlepage}\endgroup}\fi");
  // The title block sets each `\thanks` as a footnote and does not set the count back (:575, :1560-1590); a title page
  // swallows them (:1541-1555), and the text begins at 1.
  if !if_condition(&T_CS!("\\if@tufte@titlepage"))?.unwrap_or(false) {
    declare_title_footnote_counting(false)?;
  }
  Ok(())
}

/// Is the float that begins one of LaTeX's `\@float` or `\@dblfloat` (latex.ltx:17413-17421, which leave `\caption`
/// alone), by the command or as `\begin{@float}`? Its frame says which environment began it.
fn opened_by_latex_float() -> bool {
  let bare_end = is_value_bound("lx@env@bare@end", Some(0))
    .then(|| lookup_token("lx@env@bare@end"))
    .flatten();
  let begun =
    is_value_bound("current_environment", Some(0)).then(|| lookup_string("current_environment"));
  ["@float", "@dblfloat"]
    .iter()
    .any(|name| bare_end == Some(environment_end(name)) || begun.as_deref() == Some(*name))
}
