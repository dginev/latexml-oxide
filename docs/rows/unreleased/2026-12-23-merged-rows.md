# Rows whose batch is merged; low-impact rows to v0.8.2

Batches closed the rows they were made of, not the row that named the batch, so the worklist counted work that is done.
What each batch left is in its own fragment.

## Rows

v0.8.2:

  - MISSINGREFEMPTY — [post] a `\ref` to an undefined label renders empty ("(§ )") where pdflatex prints "??"
    (2505.01658); 1
  - XSTRINGBLX — [binding] era: biblatex before 3.12 loaded xstring by default (biblatex CHANGES.md:526), so 2016-2018-era
    papers call `\StrChar` & co. without loading xstring; TL 2025 pdflatex fails the same way (`\StrChar` undefined), the
    arXiv PDF shows the output. Witness 1811.01740 (ar5iv issue 38, Fig. 4 PLRU tree bits). DG 2026-12-11: an era-gated
    load (our biblatex binding loads xstring for papers of that era), built on the legacy-TeX-Live year mechanism; a row
    until that exists; 1
  - TAGMINIPAGEBOX — [post] a `\tag{…}` holding `minipage[b][0pt][b]` boxes (each an empty labelled `{equation}` under
    `\usetagform{emptyTag}`) prints its numbers raised above the parentheses and comma, "( 2 , 3 )" over two lines, where
    the PDF prints "(2, 3)" on the line. Witness 2206.00364 (ar5iv issue 410, paper.tex:146-155; the references themselves
    resolve since #1195). Also the refs' tooltips read "In 4 Equation 4 4 , 5 Equation 5 5 …" (the tag's inner equations'
    text); 1
  - NESTEDEQNOAMS — [binding] without amsmath, a labelled `{equation}` in a `\parbox` inside a labelled `{equation}` loses
    the outer equation's tag and id (`eq:outer` lands on `<document>`); #1195's save/restore of
    EQUATION_NUMBERING/EQUATIONROW_TAGS runs only under amsmath (sect07.rs:74/91). pdflatex: inner 2, outer ref 1. Repro
    (article, no amsmath): `\begin{equation} a=b \quad \parbox{6em}{\begin{equation}\label{eq:inner}c=d\end{equation}}
    \label{eq:outer} \end{equation} See \ref{eq:inner} and \ref{eq:outer}.`; 1
  - SPECFLOOR — [frontmatter] a speculative `\@maketitle` run (sect05.rs ~:5741-5880) pops a stack frame below its own
    start, its rollback fails (state.rs ~:7065-7080, "could not be undone (its groups changed)") and its held errors are
    committed: memoir `\preauthor{\begin{center}\begin{tabular}[t]{c}}` + `\postauthor{\end{tabular}\end{center}}` around
    `\begin{titlingpage}\maketitle\end{titlingpage}` gives 4 Errors (`\end{center}` "Can't close environment center"),
    `\begingroup\maketitle\endgroup` with the tabular alone 2; pdflatex 0 `!`. Fix shape: a floor for speculative runs in
    `pop_stack_frame`. Catalog repro `sectioning-frontmatter/memoir_preauthor_center_speculative_maketitle_red.tex`;
    witness 1101.1702; 1
  - MORIONDFIELDENV — [frontmatter] an environment closed inside a frontmatter field: moriond.sty:13-26 appends
    `\author`/`\address` to `\@aabuffer`, and `\address{Some University \ec}` (`\def\ec{\end{center}}`) closes a
    document-level `\bc` opened before `\author`; stored as a field, the `\end{center}` runs inside the field's box
    ("Attempt to end mode internal_vertical"), 1 Error; pdflatex 0 `!`. Witness hep-ex0405035 (its own moriond.sty; a
    self-contained mimic of the buffer does not reproduce, so no repro is committed); 1
  - CHICAGOCITE — [bib] chicago.sty and apalike.sty print "[Brill 1992, Brill 1994]", pdflatex "(Brill 1992; Brill 1994)";
    about 25 in 30,000 papers; not diagnosed; 1
  - EMPTYBOXSHELL — [document] a float in `\scalebox` climbs out and leaves an empty box of its height (1705.07115); 1
  - ACMARTMARGIN — [binding] an acmart `sigchi-a` margin image is `width=0.0pt` (TeX 170pt): the binding hands geometry
    the paper size only, and its `marginfigure` takes the column's width. 1905.03640 (2 images). Red file
    `captions-floats/acmart_margin_figure_is_as_wide_as_the_margin_red`; 1

## Closes

- TUFTE1 (merged in #1501)
- SOLEFIG (merged in #1442)
- COLKNOWN (merged in #1451)
- XYCURVE (merged in #1444)
- FATBIND1 (merged in #1455)
- FATBIND2 (merged in #1497)
- FATTEXTMATH (merged in #1466)
- FATLIST (merged in #1493)
- LABELNUM1 (merged in #1458)
- BMDOLLAR (merged in #1468)
- LISTCODE (merged in #1496)
- REGBIND (merged in #1480)
- OLDTLLISTS (#1490: the lists are in `tools/texlive_compat_known.*.txt`)
- OUTERQUOTELOOP (#1434 cured it; checked on `main`)
- TURNMATH (#1464; checked on `main`)
  - MISSINGREFEMPTY (v0.8.1) — moves to v0.8.2: one paper
  - XSTRINGBLX (v0.8.1) — moves to v0.8.2: waits for the era mechanism; one paper
  - TAGMINIPAGEBOX (v0.8.1) — moves to v0.8.2: one paper, the numbers are there
  - NESTEDEQNOAMS (v0.8.1) — moves to v0.8.2: synthetic without amsmath
  - SPECFLOOR (v0.8.1) — moves to v0.8.2: synthetic; four Errors, nothing lost
  - MORIONDFIELDENV (v0.8.1) — moves to v0.8.2: one paper, one Error
  - CHICAGOCITE (v0.8.1) — moves to v0.8.2: brackets and separators only; about 25 in 30,000 papers
  - EMPTYBOXSHELL (v0.8.1) — moves to v0.8.2: one paper, empty space only
  - ACMARTMARGIN (v0.8.1) — moves to v0.8.2: one format option of one class

## Notes

- A batch's fragment closes the row that carries the batch's name, not only its parts: rows are counted by name.
