//! svmult.cls's theorem set, numbered as its options say (svmult.cls:1665-1716 of v5.5, the same code from v3 to v5.12
//! and in svmultln.cls and svmono.cls; 2010.04721, 1701.03191, 1907.09236).
use crate::prelude::*;

/// The environments of `\spn@wtheorem`, with their captions.
const NUMBERED_LIKE_THE_OPTIONS: &str = r"\lx@svmult@theorem{case}{Case}\lx@svmult@theorem{conjecture}{Conjecture}%
\lx@svmult@theorem{corollary}{Corollary}\lx@svmult@theorem{definition}{Definition}\lx@svmult@theorem{example}{Example}%
\lx@svmult@theorem{exercise}{Exercise}\lx@svmult@theorem{lemma}{Lemma}\lx@svmult@theorem{note}{Note}%
\lx@svmult@theorem{problem}{Problem}\lx@svmult@theorem{property}{Property}\lx@svmult@theorem{proposition}{Proposition}%
\lx@svmult@theorem{question}{Question}\lx@svmult@theorem{solution}{Solution}\lx@svmult@theorem{remark}{Remark}";

/// `{theorem}` and the others: "1.1" within the section or chapter (`envcountsect`, `envcountchap`), else on their own,
/// restarting with the chapter or section; on `{theorem}`'s counter under `envcountsame`. The class declares the options'
/// switches first ([`declare_theorem_switches`]); svproc.cls:1134-1163 is the same code.
pub fn define_theorem_set() -> Result<()> {
  sv_support_sty::numbering::in_the_class_style(|| {
    RawTeX!(
      r"\def\lx@svmult@reset#1{\if@envcntreset\@addtoreset{#1}{chapter}\if@envcntresetsect\@addtoreset{#1}{section}\fi\fi}
\if@envcntshowhiercnt\edef\lx@tempa{\noexpand\newtheorem{theorem}{Theorem}[\envankh]}\lx@tempa\@addtoreset{theorem}{chapter}%
\else\newtheorem{theorem}{Theorem}\lx@svmult@reset{theorem}\fi
\newtheorem*{claim}{Claim}
\def\lx@svmult@theorem#1#2{\if@envcntsame\newtheorem{#1}[theorem]{#2}\else
  \if@envcntshowhiercnt\edef\lx@tempa{\noexpand\newtheorem{#1}{#2}[\envankh]}\lx@tempa
  \else\newtheorem{#1}{#2}\lx@svmult@reset{#1}\fi\fi}"
    );
    raw_tex(NUMBERED_LIKE_THE_OPTIONS)
  })
}

/// The switches of the `envcount…` options, all off, and `\lx@svmult@bysection`, which turns on the restart by section.
pub fn declare_theorem_switches() -> Result<()> {
  RawTeX!(
    r"\let\if@envcntreset\iffalse\let\if@envcntresetsect\iffalse\let\if@envcntsame\iffalse\let\if@envcntshowhiercnt\iffalse
\def\lx@svmult@bysection{\let\if@envcntreset\iftrue\let\if@envcntresetsect\iftrue}"
  );
  Ok(())
}

/// `\spn@wtheorem{env}{caption}{capfont}{bodyfont}` and its other name `\spdefaulttheorem` (svmult.cls:1683-1702): a
/// paper's own theorem, numbered as the class's.
pub(super) fn define_default_theorem() -> Result<()> {
  RawTeX!(
    r"\def\spn@wtheorem#1#2#3#4{\expandafter\@ifdefinable\csname #1\endcsname{%
  \if@envcntsame\spnewtheorem{#1}[theorem]{#2}{#3}{#4}\else
  \if@envcntshowhiercnt\edef\lx@tempa{[\envankh]}\expandafter\lx@svmult@within\lx@tempa{#1}{#2}{#3}{#4}%
  \else\spnewtheorem{#1}{#2}{#3}{#4}\lx@svmult@reset{#1}\fi\fi}}
\def\lx@svmult@within[#1]#2#3{\spnewtheorem{#2}{#3}[#1]}
\let\spdefaulttheorem\spn@wtheorem"
  );
  Ok(())
}
