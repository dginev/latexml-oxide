## Rows

v0.8.2:

  - ALPHABETBEFOREAMP — [binding] `\Bbb &` at the start of an array cell in LaTeX 2e (pdflatex 101 `!`) is no Error now, as
    `\mathbb &` and `a\Bbb &` already were: an alphabet with no argument before `&`, `\\` or `$` is silent. The structure is
    right. Minimal: `\usepackage{amssymb}` then `$\begin{array}{cc}\Bbb&b\end{array}$`; no paper seen; 1
  - REVTEX209BBB — [binding] `\documentstyle[aps,amssymb]{revtex}`, `$\Bbb{R}$ and $x{\Bbb} C$`: 6 Errors and the `C` is lost, 0 in
    0.8.0. `revsymb_sty.rs` has a `\Bbb{}` of its own, which does not read as amsfonts' (`ObsoleteAlphabet`). TeX Live has no
    `revtex.cls`: read RevTeX 3.1's own `\Bbb` first (arXiv's old trees have it). No paper of 468 searched; 1
  - ACCENTINTEXTTWICE — [diagnostics] `A \hat x Z` under amsmath gives amsmath's Error (:829) and our older Warning for one fault;
    in a `\section` title the Error comes twice. The Warning should give way where the Error was raised; 1

LONG_TAIL:

  - CLASSHOOKORDER — [engine] our `\documentclass` puts `\warn@unusedclassoptions` into `begindocument` under the class's
    name (sect01.rs; Perl LaTeX.pool.ltxml:58), a label real LaTeX does not add there, so a package named like its class runs
    its `\AtBeginDocument` code before packages loaded ahead of it (`\ShowHook{begindocument}`; 2512.12866, `my_paper`).
    Minimal: `\AddToHook{begindocument}[article]{…}` after `\usepackage{pdfx}`; 1

## Notes

- Where a math alphabet is a switch (2.09, oldlfont), TeX also sets the letters AFTER a later `\Bbb R` in msbm (`\Bbb R^n T`:
  all three); ours sets the one letter, as 0.8.0. A full switch would follow the PDF against the author's meaning.
- amsmath's `\hat␣` is `\mathaccentV{hat}05E`, without a parameter, and `\mathaccentV` with an accent's own slot is LaTeXML's
  accent (OD 1310). An accent written out (`\mathaccentV{hat}05E{D}` in a revtex bibnote) has `tex="\hat{D}"` now.
- An accent in text (`A \hat x`) gives amsmath's Error "\hat allowed only in math mode" beside our Warning, as pdflatex
  errs; its accent stays.

## Closes

- MATHACCENT — H (an alphabet of LaTeX 2.09 alone after its first use), I (amsmath's accents have no parameter), J (an accent
  last in an accent): the nine papers have 0.8.0's Errors again. Guards: the rows of `fonts-nfss/alphabet_alone_*` and
  `ams-internals/{accent_last_in_an_accent_has_an_empty_nucleus,accents_command_copied_under_another_name,mathaccentv_*}`.
- EDEFHATMESSAGE — `\edef\x{\hat}` names `\mathaccentV`, as TeX does (OD 1310). The rows of
  `ams-internals/accent_in_a_plain_edef_errs_CONTROL` hold the count, TeX's 4; the name was read in the log.
