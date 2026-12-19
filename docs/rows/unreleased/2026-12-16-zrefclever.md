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
  - ZCPRE04 — [binding] zref-clever before 0.4.0 (0.1.0-alpha-0.3.6; TeX Live 2021, 2022, 2023 as first
    released) has no `labelhook`, so the binding steps aside (OD #1309, DG 2026-12-17): `\zcref` of a `\label` prints
    "??" as pdflatex does, but of a `\zlabel` "??" where pdflatex prints "section 1" (`\section{A}\zlabel{sec:a} See
    \zcref{sec:a}.` with 0.3.6's `.sty` beside it; the same as MAIN1348, and row ZLABELREF on 0.4+); synthetic; 0
  - KEYTHMSTORE — [binding] keytheorems' `store*=<label>` under `[store-sets-label]` makes no LaTeXML label, and its
    restatement prints `??`: 2601.16039 (`\begin{thm}[store*=thm:mainS,…]`; `\zcref{thm:mainS}` now `LABEL:thm:mainS`, 21
    references, 8 `??` restatements); 1
  - FILEHOOK2X — [kernel] a binding whose inner raw load handles the options runs `file/<pkg>.sty/after` hook code
    twice; pdflatex runs it once: `\AddToHook{file/imakeidx.sty/after}{\typeout{H}}\usepackage{imakeidx}` prints H twice
    (MAIN1353 and ZREFCLEVER r3; refstyle the same; zref-clever on ZREFCLEVER, the first run before the binding's
    definitions). `content.rs` `input_definitions_impl` fires `use_load_hooks(…, "file/after")` (:1610) for the inner
    load and for the outer one. Options: fire the file hooks for the outer load only, after the binding (the binding is
    the package's emulation); or drop `handleoptions` from inner loads whose outer load handles them. The zref-clever
    guards read their versions' files beside the document and stand either way; synthetic; 0
  - L3NEWDUP — [kernel] a second `\tl_new:N` of a tl never set gives no Error: `\ExplSyntaxOn \tl_new:N \l__x_tl
    \tl_new:N \l__x_tl \ExplSyntaxOff` E=0, pdflatex "! LaTeX Error: Control sequence \l__x_tl already defined." (after
    a `\tl_set:Nn` ours errs too). Suspected: the `\__kernel_chk_if_free_cs:N` override
    (latex_constructs_rust_only.rs:1391-1403) asks `\lx@if@pooldefined`, and a fresh tl is `\cs_gset_eq:NN #1
    \c_empty_tl`, a copy of a dump-owned definition, and then likely every declarator that copies a kernel constant
    (`\c_empty_seq`, `\c_false_bool`, …). Unconfirmed; synthetic; 0
  - ZCDATEMISMATCH — [binding] the zref-clever dispatch trusts the `\ProvidesExplPackage` date (DG 2026-12-17, no
    probing; OD #1309): a copy whose date names a different range than its code takes that range's label code, so
    a real 0.4.3 dated 2025-01-01, a 0.5.x back-dated into 0.4's range (2024-01-01), or a development snapshot dated
    ahead of its code gives
    `Error:undefined:\l__lxzcref_variant_tl` once per label where pdflatex prints its names. Repro
    `cross-references/zref_clever_date_mismatch/` (our stand-in, RED); synthetic; 0
  - ZCEMPTYDATE — [binding] a zref-clever copy with an empty date (`\ProvidesExplPackage{zref-clever}{}{0.5.1}{…}`) is
    invalid input: pdflatex gives 3 `!` from LaTeX's own date check, ours 1 Error from the dispatch's
    `\@ifpackagelater` ("Expected a relational token … Got "v"") and keeps the names (MAIN1359 0 Errors). Defer: invalid
    input; synthetic; 0
  - ZCOPTIONCLASH — [kernel] a second load of a package with new options gives no "Option clash" Error:
    `\usepackage{zref-clever}` then `\RequirePackage[nameinlink]{zref-clever}` E=0, pdflatex "! LaTeX Error: Option
    clash for package zref-clever." Likely every package (latex.ltx `\@onefilewithoptions`' `\@if@ptions` check);
    synthetic; 0

## Closes

- (no row) latexml-oxide issue 1343: zref-clever's `\zcref` printed `??` for every reference (zref's label data exists
  only after an `.aux` round trip); it now names its target's type and number (OXIDIZED_DESIGN_DIVERGENCES #1309;
  guards `perfect_kernel_batchzrefclever`).
