## Rows

Residuals of TACTHMNUM's probes (tac.cls of 2202.12012 beside each, pdflatex 0 `!` unless said); each is the same on
main (MAIN1317) unless the row says otherwise. Synthetic or cosmetic, under ~200 articles (8 of 35,942 census papers
use tac), so LONG_TAIL.

LONG_TAIL:

  - TACTAGORDER — [binding] tac.cls prints a theorem's number first, "1.1.2. Definition." (tac.cls:153 `\state` is
    `\subsection{\sc Name.}`); ours "Definition 1.1.2" (an `ltx:theorem` with the kernel's tag); cosmetic; 1
  - TACCREFUNTYPED — [binding] `\cref{t}`/`\autoref{t}` on an untyped `\label{t}` in a tac theorem print the
    sectioning counter's name, pdflatex (hyperref + cleveref) "section 1.1", "subsection 1.1"; ours "theorem 1.1",
    "Theorem 1.1" (the label's type is the theorem's). `\label[definition]{d}` agrees ("Definition 1.1.2", 2202.12012);
    1
  - TACSTATERMFONT — [binding] tac.cls's `\newtheoremrm` set (remark, example, remarks, examples, notation) is
    upright (`\staterm`, tac.cls:155, no `\em`); ours italic, as amsthm's plain style; 1
  - TACLEVELGROUP — [binding] a level switch inside a group (`{\thirdleveltheorems \begin{lemma}A\end{lemma}}
    \begin{theorem}B\end{theorem}` after `\section{One}`): pdflatex "1.0.1. Lemma.", "1.1. Theorem." (the switch's
    `\def\state` ends with the group); ours "Lemma 1.0.1", "Theorem 1.0.2" (the theorems are re-declared globally,
    the level macro is local); synthetic, no census paper; 1
  - TACFIRSTLEVELSECTION — [binding] `\firstleveltheorems` also restyles `\section` as a run-in small-caps heading
    (tac.cls:166-169), and since a theorem is then a `\section`, pdflatex's table of contents lists the theorems
    (tac.cls:33 `tocdepth` 1: "2 Theorem."); ours keeps the section's markup and lists none (presentation); 1
  - TACAMSTHMAFTER — [binding] tac's `\newtheorem` stays in force after a paper loads amsthm (our amsthm binding defines
    none; ntheorem_sty.rs:164 wraps the one in force): `\documentclass{tac}\usepackage{amsthm}\newtheorem{claim}{Claim}`
    then a theorem and a claim in `\section{One}`: pdflatex (2 `!`, the input clashes) "Claim 1" on amsthm's counter and
    the next subsection 1.2; ours "Claim 1.2" and subsection 1.3. Fix: hand `\newtheorem` back to the kernel's when
    amsthm/ntheorem/theorem.sty loads, keeping only the class's own theorems on `\state`. Repro
    `scratch_revTACTHMNUM/probe/p05_amsthm.tex`; no census paper loads them with tac; synthetic; 1
  - TACNEWTHEOREMSTAR — [diagnostics] tac.cls has no `\newtheorem*`: `\newtheorem*{mainthm}{Main Theorem}` gives
    pdflatex 3 `!` ("Missing \begin{document}", "Environment mainthm undefined"); ours declares amsthm's unnumbered
    theorem with 0 Errors; synthetic; 1

## Closes

- TACTHMNUM (ar5iv issue 373, 2202.12012: tac_cls.rs numbers every theorem on the class's `\state`/`\staterm` sectioning
  counter, tac.cls:153-204 — subsection by default, `\thirdleveltheorems` subsubsection, `\firstleveltheorems`
  section/subsubsection — drops `\newtheorem`'s shared and within counters, declares the class set without a shared
  counter and re-declares the theorems declared so far at each switch; all theorem headings of 2202.12012 (89),
  2407.21129 (109), 0708.1921 (26), 2401.05974 (46), 2509.18410 (83), 0709.0837 (24), 1504.03886 (6), 1710.02028 (26),
  1805.00469 (26), 2201.01967 (23) and 2401.17250 (50) match their PDFs, 0 before; guards
  `perfect_kernel_batchtacthmnum::{tac_theorems_number_as_sections, tac_firstleveltheorems_split_the_levels}`)
