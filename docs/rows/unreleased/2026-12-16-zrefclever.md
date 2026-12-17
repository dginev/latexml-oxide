## Rows

Residuals found by ZREFCLEVER's probes (pdflatex 0 `!`, two runs); each was `??` on main (MAIN1348).

v0.8.2:

  - ZREFSORT — [binding] zref-clever's `sort`, `comp` and `range` are not modelled (OXIDIZED_DESIGN_DIVERGENCES
    #1309; a list names each run of one type once, in the order given): `\zcref{sec:b,sec:a}` pdflatex "sections 1 and
    2", ours "sections 2 and 1"; `\zcref{sec:a,sec:b,sec:c}` "sections 1 to 3", ours "sections 1, 2 and 3"; 2604.12359
    "Table 3 and Figures 3 to 5", ours "Table 3 and Figures 3, 4 and 5". Needs sort keys (`zc@cntval`, `zc@enclval`) in
    post's `settle_zcref_runs`, with cleveref's own grouping and compression (same OD entry's cleveref "not modelled").
    Repro `cross-references/zref_clever_sort_compress_group.tex` (RED); 2601.16039 (47 multi-label), 2604.09135 (12); 2
  - ZLABELREF — [binding] zref-user's `\zlabel{x}` makes a zref label only, no LaTeXML label, so `\zcref{x}` and
    `\zref{x}` to it stay unresolved (`LABEL:x`). Minimal: `\usepackage{zref-clever}` then `\section{A}\zlabel{z}See
    \zcref{z}.` (pdflatex "See section 1."); census `--cs zlabel` 13 papers; 13
  - ZCRAWSTEP — [kernel] a `\label` after a raw `\refstepcounter` of a counter that makes no element names the
    enclosing section: `\newcounter{problem}`, `\newenvironment{problem}{\par\refstepcounter{problem}}{\par}`, then
    `\section{A}\section{B}\begin{problem}\label{pr:a}X\end{problem} \ref{pr:a}` prints "2" (pdflatex "1"); with
    `\label{sec:b}` on the section and `\zcRefTypeSetup{problem}` names, `\zcref{pr:a}` prints "section 2" (pdflatex
    "problem 1"), the section keeping its own names (OD #1309; review probe z8). Perl not checked; synthetic; 0
  - FNOPTLABEL — [kernel] a `\label` right after `\footnote[<n>]{…}` names the note's number, though
    `\footnote[<n>]` steps no counter (latex.ltx:17652-17657 `\@xfootnote`): `\section{A}X\footnote[7]{S}\label{after}
    \ref{after} \zcref{after}` prints "7 section 7" (pdflatex "1 section 1"); after an earlier
    `\footnote` (review probe z20) it prints "section 1", as pdflatex. Perl not checked; synthetic; 0
  - ZCFNTEXT — [binding] a label in a `\footnotetext` gets no zref-clever names: the text note has no `ltx:tags` when
    the label puts them on (its mark's note has them), so `X\footnotemark\footnotetext{T\label{fn:b}} \zcref{fn:b}`
    prints "2" (pdflatex "footnote 2"; `\@currentcounter` is right there); synthetic; 0
  - ZCLSTLABEL — [binding] a listing's `label=` is set before its counter steps (listings_sty.rs puts the `\label`
    first in the float's body; listings.sty:1641 labels after `\refstepcounter{lstlisting}`), so zref-clever's type is
    the section's: `\begin{lstlisting}[caption={Lst},label={lst}]` then `\zcref{lst}` prints "section 1" (pdflatex
    "listing 1"; `\ref`, `\autoref`, `\cref` are right). Repro `cross-references/zref_clever_kinds_matrix.tex` row
    Rlst (RED); synthetic; 0
  - AUTOREFUNNUM — [binding] `\autoref` to a label after an unnumbered `\paragraph` prints "subsection 1.1" (pdflatex
    "section 1.1"); MAIN1348 too. Repro `zref_clever_kinds_matrix.tex` row Rpar (RED); synthetic; 0
  - CREFAPPENDIX — [binding] `\cref` to an appendix section under hyperref prints "appendix A" (pdflatex "section A");
    MAIN1348 too. Repro `zref_clever_kinds_matrix.tex` row Rapp (RED); synthetic; 0
  - CREFSHARED — [binding] `\cref` to amsthm's `\newtheorem{lemma}[theorem]` prints "lemma 2" (pdflatex "theorem 2":
    cleveref types it by the counter stepped); MAIN1348 too. Repro `zref_clever_kinds_matrix.tex` row Rlem (RED);
    synthetic; 0
  - MPFNNAME — [binding] `\autoref` and `\cref` to a minipage footnote print "footnote a" (pdflatex "section a", "??
    a": neither package names `mpfootnote`); MAIN1348 too; ours reads better, a divergence to record or keep. Repro
    `zref_clever_kinds_matrix.tex` row Rmpfn (RED); synthetic; 0
  - ZCALIASSTEP — [binding] a type registered as an alias but stepped through its base counter is named after itself:
    `\newaliascnt{lemma}{theorem}\newtheorem{lemma}[theorem]{Lemma}` (aliascnt's documented idiom is `[lemma]`) gives
    `\zcref` "lemma 2" where pdflatex prints "theorem 2" (`\autoref` "2" vs "Theorem 2", MAIN1348 too). The
    `\newtheorem{x}[y]` branch (latex_constructs/mod.rs) keeps `counter_alias` set; clearing it needs thm-autoref.sty:40
    (`\protected@edef\thmt@sibling{\thmt@envname}`) ported first, or thmtools siblings lose their names; synthetic; 0
  - ZCGUARDGAPS — [tests] the `zref_clever_kinds_matrix` guard skips its RED cells instead of pinning their current
    value, and split output's settled navigation titles (`--split`) have no guard; 0
  - KEYTHMSTORE — [binding] keytheorems' `store*=<label>` under `[store-sets-label]` makes no LaTeXML label, and its
    restatement prints `??`: 2601.16039 (`\begin{thm}[store*=thm:mainS,…]`; `\zcref{thm:mainS}` now `LABEL:thm:mainS`, 21
    references, 8 `??` restatements); 1

## Closes

- (no row) latexml-oxide issue 1343: zref-clever's `\zcref` printed `??` for every reference (zref's label data exists
  only after an `.aux` round trip); it now names its target's type and number (OXIDIZED_DESIGN_DIVERGENCES #1309;
  guards `perfect_kernel_batchzrefclever`).
