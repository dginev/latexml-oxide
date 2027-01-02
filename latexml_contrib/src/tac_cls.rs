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
  // (the edition is the copy's: 2000 in 0709.0837's, 2010 in 1212.5853's, 2020 in 2401.17250's)
  let label =
    crate::shipped_class::shipped_class_label("tac", "Mathematics Subject Classification")?;
  RawTeX!(&s!(
    r"\def\lx@tac@amsclass@name{{{}:}}",
    label
      .as_deref()
      .unwrap_or("Mathematics Subject Classification")
  ));
  DefMacro!(
    "\\amsclass{}",
    "\\@add@frontmatter{ltx:classification}[scheme=AMS,name={\\lx@tac@amsclass@name~}]{#1}"
  );
  Let!("\\subjclass", "\\amsclass");
  // tac.cls custom frontmatter helpers — preserve author content as
  // ltx:note where possible, no-op otherwise.
  DefMacro!(
    "\\keywords{}",
    "\\@add@frontmatter{ltx:classification}[scheme=keywords,name={Key words and phrases:~}]{#1}"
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

  // tac.cls:153-173: a theorem is a `\state` heading on a sectioning counter (subsection; `\thirdleveltheorems`
  // subsubsection; `\firstleveltheorems` section/subsubsection), so it shares that counter here and stays a theorem
  // (2202.12012, ar5iv issue 373; 0708.1921).
  RawTeX!(r"\def\lx@tac@level@state{subsection}\def\lx@tac@level@staterm{subsection}");
  // tac.cls:177-188 `\@@newthm`: the shared and within counters are dropped (2407.21129, 2401.17250) and a redeclaration
  // replaces the first (0708.1921); each theorem is recorded once for the level switches. Guards
  // `perfect_kernel_batch77v::tac_newtheorem_redeclares`, `perfect_kernel_batchtacthmnum::*`.
  Let!("\\lx@tac@newtheorem", "\\newtheorem");
  // tac.cls:148-157: the head is `\state`'s heading, "1.2. Definition." in small capitals, then the note, upright, in
  // brackets unless it is a `\cite`; the body slanted (`\em`), upright for `\staterm`. Whatever `\theoremstyle` a
  // paper asks for changes nothing (:175). Witnesses 2202.12012, 0708.1921, 2407.21129.
  RawTeX!(
    r"\let\lx@tac@theoremstyle\theoremstyle\def\theoremstyle#1{}
\newtheoremstyle{lx@tac@state}{}{}{\itshape}{}{\scshape}{}{ }{\thmnumber{#2.\ }\thmname{#1}.\thmnote{ \@credit[{#3}]}}
\newtheoremstyle{lx@tac@staterm}{}{}{\normalfont}{}{\scshape}{}{ }{\thmnumber{#2.\ }\thmname{#1}.\thmnote{ \@credit[{#3}]}}"
  );
  DefMacro!(
    "\\lx@tac@newthm{}{}[]{}[]",
    "\\expandafter\\let\\csname #2\\endcsname\\relax\\lx@tac@theoremstyle{lx@tac@#1}\\lx@tac@newtheorem{#2}[\\csname \
     lx@tac@level@#1\\endcsname]{#4}\\lx@tac@register{#1}{#2}{#4}"
  );
  RawTeX!(
    r"\def\newtheorem{\@ifstar\lx@tac@newthm@star{\lx@tac@newthm{state}}}
\def\newtheoremrm{\@ifstar\lx@tac@newthm@star{\lx@tac@newthm{staterm}}}
\def\lx@tac@newthm@star#1{\expandafter\let\csname #1\endcsname\relax\lx@tac@theoremstyle{lx@tac@state}\lx@tac@newtheorem*{#1}}
\def\lx@tac@theorems{}
\def\lx@tac@register#1#2#3{\@ifundefined{lx@tac@thm@#2}{\g@addto@macro\lx@tac@theorems{\lx@tac@redeclare{#2}}}{}%
\expandafter\gdef\csname lx@tac@thm@#2\endcsname{{#1}{#3}}}
\def\lx@tac@redeclare#1{\expandafter\expandafter\expandafter\lx@tac@redeclare@\csname lx@tac@thm@#1\endcsname{#1}}
\def\lx@tac@redeclare@#1#2#3{\lx@tac@newthm{#1}{#3}[]{#2}[]}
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
