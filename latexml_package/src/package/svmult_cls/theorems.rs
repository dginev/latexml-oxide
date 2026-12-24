//! svmult.cls's theorem set, numbered as its options say (svmult.cls:1665-1716 of v5.5, the same code from v3 to v5.12
//! and in svmultln.cls and svmono.cls; 2010.04721, 1701.03191, 1907.09236).
use crate::prelude::*;

/// `{theorem}` and the others: "1.1" within the section or chapter (`envcountsect`, `envcountchap`), else on their own,
/// restarting with the chapter or section; on `{theorem}`'s counter under `envcountsame`. The class declares the options'
/// switches first ([`declare_theorem_switches`]); svproc.cls:1134-1177 is the same code with another set
/// ([`define_theorem_set`](sv_support_sty::theorems::define_theorem_set)). `\spn@wtheorem{env}{caption}{capfont}{bodyfont}`
/// and its other name `\spdefaulttheorem` (:1683-1702) are a paper's to use too.
pub fn define_theorem_set(class: &str, without_copy: &str) -> Result<()> {
  sv_support_sty::theorems::define_class_theorems()?;
  RawTeX!(
    r"\def\lx@svmult@reset#1{\if@envcntreset\@addtoreset{#1}{chapter}\if@envcntresetsect\@addtoreset{#1}{section}\fi\fi}
\def\lx@svmult@within[#1]#2#3{\lx@spnewtheorem{#2}{#3}[#1]}
\if@envcntshowhiercnt\edef\lx@tempa{[\envankh]}\expandafter\lx@svmult@within\lx@tempa{theorem}{Theorem}{\bfseries}{\itshape}%
  \@addtoreset{theorem}{chapter}%
\else\lx@spnewtheorem{theorem}{Theorem}{\bfseries}{\itshape}\lx@svmult@reset{theorem}\fi
\def\spn@wtheorem#1#2#3#4{\expandafter\@ifdefinable\csname #1\endcsname{%
  \if@envcntsame\lx@spnewtheorem{#1}[theorem]{#2}{#3}{#4}\else
  \if@envcntshowhiercnt\edef\lx@tempa{[\envankh]}\expandafter\lx@svmult@within\lx@tempa{#1}{#2}{#3}{#4}%
  \else\lx@spnewtheorem{#1}{#2}{#3}{#4}\lx@svmult@reset{#1}\fi\fi}}"
  );
  sv_support_sty::theorems::define_theorem_set(class, without_copy)
}

/// The switches of the `envcount…` options, all off, and `\lx@svmult@bysection`, which turns on the restart by section.
pub fn declare_theorem_switches() -> Result<()> {
  RawTeX!(
    r"\let\if@envcntreset\iffalse\let\if@envcntresetsect\iffalse\let\if@envcntsame\iffalse\let\if@envcntshowhiercnt\iffalse
\def\lx@svmult@bysection{\let\if@envcntreset\iftrue\let\if@envcntresetsect\iftrue}"
  );
  Ok(())
}
