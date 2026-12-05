## Rows

- v0.8.2:
  - CREFSORTCOMPRESS — a `\cref` list keeps the document's order and every number: `\cref{fig:c,fig:a,fig:b}` prints
    "figs. 3, 1 and 2" where cleveref (default `sort`, `compress`, cleveref.sty:3794-3797) prints "figs. 1 to 3", and
    `\cref{fig:b,fig:a}` "figs. 2 and 1" for "figs. 1 and 2", and a repeated label is printed twice (`\Cref{eq:a,eq:a}`
    "Equations (1) and (1)" for "Equation (1)"); needs the targets' counter values and prefixes at
    `settle_cref_lists` (sect11.rs); 1
  - LABELCREFMIXED — `\labelcref{fig:a,tab:a}` prints "1 and 1" where cleveref prints "1 ??" and warns "References in
    label reference … have different types" (cleveref.sty:1027-1037); base the same; 1
  - CREFCONJFONT — a list over two types whose conjunctions are not text (`\renewcommand\crefpairgroupconjunction{
    \textbf{with} }` after `\begin{document}`, then `\cref{eq:a,fig:a}`) is not grouped, "eqs. (1) and 1" where
    cleveref prints "eq. (1) with fig. 1" (`settle_cref_lists` reads a conjunction's text from its definition); and in
    a list of one type the reference after a font conjunction lands inside the font's `ltx:text`; base the same; 1
  - CREFMATHLIST — a list over two types in math (`$a\overset{\cref{eq:a,fig:a}}{=}b$`) prints "eqs. (1) and 1" where
    cleveref prints "eq. (1) and fig. 1": `cref_multi` groups no list in math; base the same; 1
  - CREFSAMETYPE — `\crefname{table}{fig.}{figs.}` + `\Crefname{table}{Figure}{Figures}`, then `\cref{fig:a,tab:a}`
    prints "figs. 1 and 1" where cleveref prints "fig. 1 and fig. 1": cleveref compares the types' `\cref` formats
    (`\cref@isrefsametype`, cleveref.sty:527-559), `record_cref_types` (sect11.rs) their names; base the same; 1
  - CREFTHMSHARED — `\newtheorem{lemma}[theorem]{Lemma}`: `\cref{lem:a}` prints "lemma 2" where cleveref prints
    "theorem 2" (the shared counter's type), so `\cref{thm:a,lem:a}` prints "theorem 1 and lemma 2" for "theorems 1
    and 2"; base "theorems 1 and 2" by the first type only; 1
  - CREFAPPENDIXTYPE — `\appendix\section{App}\label{app:a}`: `\cref{app:a}` prints "appendix A" where TL 2025 pdflatex
    prints "section A" (cleveref.sty:176-225's `\refstepcounter` patch no longer takes), so `\cref{sec:a,app:a}`
    prints "section 1 and appendix A" for "sections 1 and A" (base "sections 1 and A", by the first type only); 1
  - CREFRANGEMIXED — `\crefrange{eq:a}{fig:a}` prints "eqs. (1) to 1" where cleveref prints "?? 1–1" and warns that
    the range's references have different types (cleveref.sty:1110-1135); base the same; 1
  - CREFREVERSIONLX — a `\cref` list in math reverts to its internals: `$\cref{eq:a,eq:b}$` has
    `tex="\lx@cref{creftypeplural~creflabel}{eq:a}and\lx@nobreakspace\lx@cref{creflabel}{eq:b}"` for
    `\cref{eq:a,eq:b}`; base the same; 1

## Closes

- CREFMIXEDTYPE (v0.8.1): a `\cref` list over targets of different types names each type, grouped in place as
  cleveref's `\@cref` groups it, and the later type's held Error is replayed (OD #1228; guard rows
  `cross-references/cleveref_mixed_type_list_names_each_type`, `…_groups_by_type`).
