use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  for option in &["ragged", "marginal", "flushmargin", "norule", "splitrule", "split"] {
    DeclareOption!(option, None);
  }
  // footmisc.sty:66-153, 189-190, 460: every switch the package declares, its default and the options that set it (values
  // only: nothing of ours reads them). LyX's preamble tests `\ifFN@multiplefootnote` around an unclosed `\renewcommand*`:
  // undefined, the whole paper was lost (witnesses 2601.03876, 2610.15926). Perl defines none (KNOWN_PERL_ERRORS KPE-NEXT).
  RawTeX!(r"\newif\ifFN@para \newif\ifFN@sidefn \newif\ifFN@perpage \newif\ifFN@fixskip
\newif\ifFN@abovefloats \FN@abovefloatstrue \newif\ifFN@hangfoot \newif\ifFN@stablefootnote
\newif\ifFN@multiplefootnote \newif\ifFN@setspace \newif\if@tempswb");
  DeclareOption!("para", r#"\ifFN@sidefn\PackageError{footmisc}{Option "\CurrentOption" incompatible with option "side"}{I shall ignore "\CurrentOption"}\else\FN@paratrue\fi"#);
  DeclareOption!("side", r#"\ifFN@para\PackageError{footmisc}{Option "\CurrentOption" incompatible with option "para"}{I shall ignore "\CurrentOption"}\else\FN@sidefntrue\fi"#);
  DeclareOption!("bottom",       r"\FN@abovefloatsfalse\FN@fixskiptrue");
  DeclareOption!("bottomfloats", r"\FN@abovefloatstrue\FN@fixskiptrue");
  DeclareOption!("abovefloats",  r"\FN@abovefloatstrue\FN@fixskiptrue");
  DeclareOption!("belowfloats",  r"\FN@abovefloatsfalse\FN@fixskiptrue");
  DeclareOption!("hang",         r"\FN@hangfoottrue");
  DeclareOption!("stable",       r"\FN@stablefootnotetrue");
  DeclareOption!("multiple",     r"\FN@multiplefootnotetrue");
  // footmisc.sty:65-70: `symbol` marks footnotes with `\fnsymbol{footnote}`, `symbol*` with `\@fnsymbol\c@footnote`
  // in the `lamport*-robust` set, which prints the number past its sixteen symbols (:522-531 `\FN@orange`). The
  // package's own set is `lamport*` (:578-598 `\setfnsymbol{lamport*}`): sixteen symbols, then the counter error. Perl
  // declares both options as no-ops (footmisc.sty.ltxml:19-22), marks 1, 2, 3 where pdflatex prints "∗ † ‡"
  // (KNOWN_PERL_ERRORS #1057). Witness 1907.00006 (`[perpage,symbol*]`). Guard
  // `perfect_kernel_batch78k::footmisc_symbol_marks_footnotes_with_symbols`. Residuals (KPE #1057):
  // `\DefineFNsymbols`/`\setfnsymbol` below are no-ops. Witness
  // 0807.1434 (its `\setfnsymbol{numbers}` and `perpage`: "∗†", "††" where the PDF numbers each page's notes).
  // footmisc.sty:328-330 `\MakePerPage{footnote}`, as our perpage.sty has it
  DeclareOption!("perpage", r"\@addtoreset{footnote}{page}\FN@perpagetrue");
  DeclareOption!("symbol", r"\renewcommand\thefootnote{\fnsymbol{footnote}}");
  DeclareOption!("symbol*", r"\renewcommand\thefootnote{\@fnsymbol\c@footnote}\FN@robusttrue");
  RawTeX!(r"\newif\ifFN@robust \FN@robustfalse");
  ProcessOptions!();
  // footmisc.sty:126-127, 189-192, 385-386, 399-412: the hang lengths, and the marks of the `multiple` option, which we set unjoined.
  RawTeX!(r"\@ifpackageloaded{setspace}{\FN@setspacetrue}{}
\newcommand*\hangfootparskip{0.5\baselineskip}\newcommand*\hangfootparindent{0em}
\ifFN@multiplefootnote\providecommand*{\multiplefootnotemarker}{3sp}\providecommand*{\multfootsep}{,}\fi
\let\FN@mf@prepare\relax \let\FN@mf@check\relax");
  RawTeX!(r"\def\FN@lamport@star#1{\ifcase#1\or \TextOrMath\textasteriskcentered *\or \TextOrMath\textdagger\dagger
\or \TextOrMath\textdaggerdbl\ddagger\or \TextOrMath\textsection\mathsection\or \TextOrMath\textparagraph\mathparagraph
\or \TextOrMath\textbardbl\|\or \TextOrMath{\textasteriskcentered\textasteriskcentered}{**}%
\or \TextOrMath{\textdagger\textdagger}{\dagger\dagger}\or \TextOrMath{\textdaggerdbl\textdaggerdbl}{\ddagger\ddagger}%
\or \TextOrMath{\textsection\textsection}{\mathsection\mathsection}%
\or \TextOrMath{\textparagraph\textparagraph}{\mathparagraph\mathparagraph}%
\or \TextOrMath{\textasteriskcentered\textasteriskcentered\textasteriskcentered}{***}%
\or \TextOrMath{\textdagger\textdagger\textdagger}{\dagger\dagger\dagger}%
\or \TextOrMath{\textdaggerdbl\textdaggerdbl\textdaggerdbl}{\ddagger\ddagger\ddagger}%
\or \TextOrMath{\textsection\textsection\textsection}{\mathsection\mathsection\mathsection}%
\or \TextOrMath{\textparagraph\textparagraph\textparagraph}{\mathparagraph\mathparagraph\mathparagraph}%
\else\ifFN@robust\@arabic#1\else\@ctrerr\fi\fi}
\let\@fnsymbol\FN@lamport@star");

  // could define & use these, but...
  DefMacro!("\\DefineFNsymbols OptionalMatch:* {}{}", None);
  DefMacro!("\\setfnsymbol{}",                        None);
  // footmisc.sty:496-512 `\DefineFNsymbolsTM*{<name>}{<text/math pairs>}`, the text-or-math form of
  // `\DefineFNsymbols` (a named footnote-symbol set for `\setfnsymbol`), read as that one is
  // (run 340: 127 first errors, witnesses 1904.04281, 1904.11899, 1107.5789).
  DefMacro!("\\DefineFNsymbolsTM OptionalMatch:* {}{}", None);

  DefMacro!("\\mpfootnotemark",    "\\footnotemark");
  DefMacro!("\\mpfootnoterule",    "\\footnoterule");
  DefMacro!("\\pagefootnoterule",  "\\footnoterule");
  DefMacro!("\\splitfootnoterule", "\\footnoterule");
  DefMacro!("\\footnotelayout",    "\\@empty");
  DefMacro!("\\footnotehint",      None);

  DefRegister!("\\footnotemargin"       => Dimension!("1.8em"));
  DefRegister!("\\footnotebaselineskip" => Glue!("12pt"));
});
