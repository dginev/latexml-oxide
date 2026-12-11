//! Stub for tac.cls (Theory and Applications of Categories journal).
//!
//! tac.cls is a paper-bundled class from TAC (theory + applications of
//! categories). It extends article with custom AMS subject-classification
//! commands (`\amsclass`, `\subjclass`) and journal frontmatter.
use latexml_package::prelude::*;

LoadDefinitions!({
  LoadClass!("article");
  // tac.cls loads no amsmath (7 copies in a 1/20 arXiv sample): amsmath's commands for papers that use them unloaded,
  // its "Old form" error once the paper loads it; the paper's copy decides
  // (`amsmath_sty::require_amsmath_beyond_original`, KNOWN_PERL_ERRORS #993).
  amsmath_sty::require_amsmath_beyond_original(
    latexml_package::shipped_class::shipped_copy_loads("cls", "amsmath")?,
    &[],
  )?;
  RequirePackage!("amssymb");
  RequirePackage!("amsthm");
  // Eager xcolor preload removed for Perl parity: it makes a later document
  // xcolor[table] load a no-op, so colortbl/array never load and array m{}/b{}
  // columns break (Unrecognized tabular template -> Extra alignment tab). The
  // document loads xcolor itself; color/definecolor stay via hyperref->color.
  // See ifacconf_cls.rs and SYNC_STATUS (eager-xcolor cluster).
  RequirePackage!("hyperref");

  // tac.cls L339: \amsclass{<codes>} — preamble AMS subject classification.
  // L341: \let\subjclass\amsclass. Witness 2312.12356.
  DefMacro!(
    "\\amsclass{}",
    "\\@add@frontmatter{ltx:classification}[scheme=AMS]{#1}"
  );
  Let!("\\subjclass", "\\amsclass");
  // tac.cls custom frontmatter helpers — preserve author content as
  // ltx:note where possible, no-op otherwise.
  DefMacro!(
    "\\keywords{}",
    "\\@add@frontmatter{ltx:classification}[scheme=keywords]{#1}"
  );
  DefMacro!(
    "\\runninghead{}",
    "\\@add@frontmatter{ltx:note}[role=runninghead]{#1}"
  );
  DefMacro!(
    "\\volyear{}",
    "\\@add@frontmatter{ltx:note}[role=volume-year]{#1}"
  );
  DefMacro!(
    "\\volnum{}",
    "\\@add@frontmatter{ltx:note}[role=volume-number]{#1}"
  );
  // tac.cls L317: \address{...} — author postal address note.
  DefMacro!(
    "\\address{}",
    "\\@add@frontmatter{ltx:note}[role=address]{#1}"
  );
  // tac.cls L322: \eaddress{...} — email/electronic address note.
  DefMacro!(
    "\\eaddress{}",
    "\\@add@frontmatter{ltx:note}[role=email]{#1}"
  );
  // tac.cls L337: \copyrightyear{...} — journal frontmatter copyright year.
  DefMacro!(
    "\\copyrightyear{}",
    "\\@add@frontmatter{ltx:note}[role=copyright-year]{#1}"
  );
  // tac.cls dedicatedto / submitted / received / revised — frontmatter
  // pubdate annotations.
  DefMacro!(
    "\\dedicatedto{}",
    "\\@add@frontmatter{ltx:note}[role=dedication]{#1}"
  );
  DefMacro!(
    "\\submitted{}",
    "\\@add@frontmatter{ltx:note}[role=submitted]{#1}"
  );
  DefMacro!(
    "\\received{}",
    "\\@add@frontmatter{ltx:note}[role=received]{#1}"
  );
  DefMacro!(
    "\\revised{}",
    "\\@add@frontmatter{ltx:note}[role=revised]{#1}"
  );
  DefMacro!("\\Vol{}", "\\@add@frontmatter{ltx:note}[role=volume]{#1}");
  DefMacro!("\\No{}", "\\@add@frontmatter{ltx:note}[role=number]{#1}");
  DefMacro!("\\pages{}", "\\@add@frontmatter{ltx:note}[role=pages]{#1}");

  // tac.cls L315: \def\CR{\\\phantom{\rm Email: }} — line-break helper
  // in author block. Use a no-op \\ since phantom is layout-only.
  DefMacro!("\\CR", "\\\\");

  // tac.cls:153-163 (2202.12012's 2015/03/16 copy; 0708.1921's :382-403): a theorem is the class's `\state` heading, a
  // `\subsection{\sc Name.}` (`\staterm`'s for `\newtheoremrm`, upright), so it steps the subsection counter and is
  // numbered with the subsections; `\thirdleveltheorems` makes both `\subsubsection`s, `\firstleveltheorems`
  // (:166-173) `\state` a `\section` and `\staterm` a `\subsubsection`. Here a theorem shares that sectioning counter
  // (`\newtheorem{X}[subsection]{H}`, `define_new_theorem`'s shared counter), its markup still a theorem: pdflatex
  // "1.1.2. Definition.", ours "Definition 1.1.2" (2202.12012, whose every theorem number and reference differed
  // before; ar5iv issue 373).
  RawTeX!(r"\def\lx@tac@level@state{subsection}\def\lx@tac@level@staterm{subsection}");
  // tac.cls:177-188: `\newtheorem{X}[shared]{H}[within]` is `\@@newthm`, a `\def\X{\state{H.}…}`: the shared counter
  // and the within counter are read and dropped (2407.21129's `[section]`, 2401.17250's `[theorem]`), and a second
  // declaration of X replaces the first where latex.ltx's `\@nthm` refuses it (0708.1921's :409-418; pdflatex "0.2.
  // Proposition." for `\newtheorem{thm}{Theorem}` then `\newtheorem{thm}{Proposition}`): `\X` is freed, then declared
  // by the kernel's on the level's counter, as ntheorem's `\renewtheorem` does. tac.cls has no starred form; ours is
  // amsthm's. Each declaration is recorded (`\lx@tac@thm@X`, once in `\lx@tac@theorems`) for the level switches below.
  // Guards `perfect_kernel_batch77v::tac_newtheorem_redeclares`, `perfect_kernel_batchtacthmnum::*`.
  Let!("\\lx@tac@newtheorem", "\\newtheorem");
  DefMacro!(
    "\\lx@tac@newthm{}{}[]{}[]",
    "\\expandafter\\let\\csname #2\\endcsname\\relax\\lx@tac@newtheorem{#2}[#1]{#4}\\lx@tac@register#1{#2}{#4}"
  );
  RawTeX!(
    r"\def\newtheorem{\@ifstar\lx@tac@newthm@star{\lx@tac@newthm\lx@tac@level@state}}
\def\newtheoremrm{\@ifstar\lx@tac@newthm@star{\lx@tac@newthm\lx@tac@level@staterm}}
\def\lx@tac@newthm@star#1{\expandafter\let\csname #1\endcsname\relax\lx@tac@newtheorem*{#1}}
\def\lx@tac@theorems{}
\def\lx@tac@register#1#2#3{\@ifundefined{lx@tac@thm@#2}{\g@addto@macro\lx@tac@theorems{\lx@tac@redeclare{#2}}}{}%
\expandafter\gdef\csname lx@tac@thm@#2\endcsname{{#1}{#3}}}
\def\lx@tac@redeclare#1{\expandafter\expandafter\expandafter\lx@tac@redeclare@\csname lx@tac@thm@#1\endcsname{#1}}
\def\lx@tac@redeclare@#1#2#3{\lx@tac@newthm#1{#3}[]{#2}[]}
\def\lx@tac@levels#1#2{\def\lx@tac@level@state{#1}\def\lx@tac@level@staterm{#2}\lx@tac@theorems}"
  );
  // tac.cls:192-204 (every copy: 0708.1921's :460-472, 0709.0837's :434-446, 2401.05974's): the class set, none sharing
  // a counter.
  // `remarks`/`examples` are used undeclared (0907.2460, 1003.5552, 1202.1004, 1203.4318, 1309.4821) or declared again
  // (2407.21129's `\newtheoremrm{examples}{Examples}[section]`, which replaces the class's as above).
  RawTeX!(
    r"\newtheorem{theorem}{Theorem}\newtheorem{proposition}{Proposition}\newtheorem{corollary}{Corollary}
\newtheorem{lemma}{Lemma}\newtheorem{definition}{Definition}\newtheorem{scholium}{Scholium}
\newtheorem{assumption}{Assumption}
\newtheoremrm{remark}{Remark}\newtheoremrm{example}{Example}\newtheoremrm{remarks}{Remarks}
\newtheoremrm{examples}{Examples}\newtheoremrm{notation}{Notation}"
  );

  // What every tac.cls copy papers ship defines (83 of 83: 2015/03/16 and 2023/03/06 versions; line numbers from
  // 2401.05974's 2023 copy, then 0708.1921's 2015 copy) and Perl has no binding for:
  // - `\mathrmdef[cs]{Word}`, `\mathbfdef`, `\mathopdef`, `\mathsfdef`, `\mathcaldef`, … (:651-678; 0708.1921 :690-713),
  //   which define `\cs` (named `\Word` without the option) as the word in that face: 45 papers (0709.0837,
  //   0711.0674, 0907.2460, 1003.5552), `\mathbfdef` 36. The 2023 version follows each with `\xspace` (it loads
  //   xspace, :31); the paper's own copy decides, the newer version without one.
  // - `\refs`…`\endrefs` / `{refs}` (:572-578; 0709.0837 :703-709) and `{references}`, `{references*}` (:545-564),
  //   the class's reference lists of `\bibitem`s under "References": the bibliography (23 papers: 0812.1674,
  //   0902.2554, math0610772; 1202.6034, 2012.03797).
  // - `\dedication{…}` (:311-312), printed under the title (12 papers: 0812.1674, 1002.1372); `\cauthor{…}` (:485), the
  //   copyright line's author; `\endproofbox` (:236-238), the end-of-proof square; `\proofof[…]` (0708.1921 :428).
  // - The class's own statement headings `\state`/`\staterm` (:148-157) and `\thirdleveltheorems` (:159-163), which
  //   moves them down a sectioning level (13 papers: 1106.1983, 1112.0560), `\firstleveltheorems` (:166-173) up one;
  //   each declares the theorems declared so far again on its level's counter (2202.12012). `\firstleveltheorems`'s
  //   run-in `\section` restyle is presentation and is not modelled.
  let xspace = crate::shipped_class::shipped_class_text("tac")?
    .is_none_or(|text| crate::shipped_class::class_text_loads(&text, "xspace"));
  if xspace {
    RequirePackage!("xspace");
    RawTeX!(
      r"\def\@mathopdef[#1]#2{\expandafter\def\csname#1\endcsname{\mathop{\rm{}#2}\nolimits\xspace}}
\def\@mathoplsdef[#1]#2{\expandafter\def\csname#1\endcsname{\mathop{{}#2}\xspace}}
\def\@mathbfdef[#1]#2{\expandafter\def\csname#1\endcsname{{\rm\bf#2}\xspace}}
\def\@mathrmdef[#1]#2{\expandafter\def\csname#1\endcsname{{\ensuremath{\rm#2}}\xspace}}
\def\@mathsfdef[#1]#2{\expandafter\def\csname#1\endcsname{{\ensuremath{\sf#2}}\xspace}}
\def\@mathfkdef[#1]#2{\expandafter\def\csname#1\endcsname{\ensuremath{\mathfrak{#2}}\xspace}}
\def\@mathcaldef[#1]#2{\expandafter\def\csname#1\endcsname{{\ensuremath{\mathcal{#2}}}\xspace}}"
    );
  } else {
    RawTeX!(
      r"\def\@mathopdef[#1]#2{\expandafter\def\csname#1\endcsname{\mathop{\rm#2}\nolimits}}
\def\@mathoplsdef[#1]#2{\expandafter\def\csname#1\endcsname{\mathop{\rm#2}}}
\def\@mathbfdef[#1]#2{\expandafter\def\csname#1\endcsname{{\rm\bf#2}}}
\def\@mathrmdef[#1]#2{\expandafter\def\csname#1\endcsname{{\rm#2}}}
\def\@mathsfdef[#1]#2{\expandafter\def\csname#1\endcsname{{\ensuremath{\sf#2}}}}
\def\@mathfkdef[#1]#2{\expandafter\def\csname#1\endcsname{\mathfrak{#2}}}
\def\@mathcaldef[#1]#2{\expandafter\def\csname#1\endcsname{{\ensuremath{\mathcal{#2}}}}}"
    );
  }
  RawTeX!(
    r"\def\mathopdef{\@dblarg\@mathopdef}\def\mathoplsdef{\@dblarg\@mathoplsdef}\def\mathbfdef{\@dblarg\@mathbfdef}
\def\mathrmdef{\@dblarg\@mathrmdef}\def\mathsfdef{\@dblarg\@mathsfdef}\def\mathfkdef{\@dblarg\@mathfkdef}
\def\mathcaldef{\@dblarg\@mathcaldef}
\def\refs{\begin{thebibliography}{}}\def\endrefs{\end{thebibliography}}
\let\references\refs\let\endreferences\endrefs
\expandafter\let\csname references*\endcsname\refs\expandafter\let\csname endreferences*\endcsname\endrefs
\def\cauthor#1{\def\@cauthor{#1}}
\newbox\@endproofbox\setbox\@endproofbox\hbox{\vrule width5pt height 5pt depth 0pt}\def\endproofbox{\copy\@endproofbox}
\def\proofof[#1]{\subsubsection*{{\textsc{Proof of #1}}}}
\def\@credit[#1]{\expandafter\@@credit\@firstofone#1\@@nil}
\def\@@credit{\@ifnextchar\cite{\@@@credit}{\@@@@credit}}
\def\@@@credit#1\@@nil{{\rm#1}}\def\@@@@credit#1\@@nil{{\rm[#1]}}
\def\state#1{\subsection{\sc#1}\begingroup\em\@ifnextchar[{\@credit}{}}
\def\staterm#1{\subsection{\sc#1}\begingroup\@ifnextchar[{\@credit}{}}
\def\endstate{\endgroup\par\addvspace{\medskipamount}}
\def\thirdleveltheorems{\def\state##1{\subsubsection{\sc##1}\begingroup\em\@ifnextchar[{\@credit}{}}%
\def\staterm##1{\subsubsection{\sc##1}\begingroup\@ifnextchar[{\@credit}{}}\lx@tac@levels{subsubsection}{subsubsection}}
\def\firstleveltheorems{\def\state##1{\section{\sc##1}\begingroup\em\@ifnextchar[{\@credit}{}}%
\def\staterm##1{\subsubsection{\sc##1}\begingroup\@ifnextchar[{\@credit}{}}\lx@tac@levels{section}{subsubsection}}"
  );
  // tac.cls:311-312, :493-495: the dedication in large italics, no label (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921) (2509.18410).
  DefMacro!(
    "\\dedication{}",
    "\\lx@add@pubnote[role=dedication,name={}]{#1}"
  );
});
