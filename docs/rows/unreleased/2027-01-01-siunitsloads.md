## Rows

v0.8.2:

  - SIUNITSOWNUNITNAME — [binding] with SIunits alone, a document's own command named as a siunitx unit is its own in running text
    but siunitx's unit inside `\unit`: `\newcommand{\Pa}{own}` `\unit{3}{\Pa}` prints "3 Pa" where pdflatex prints "3 own"
    (`six_enable_unit_macros`, siunitx_sty/version2.rs); 0.8.0 the same. Keeping every one of the
    document's would lose the unit markup of a `\newcommand{\um}{\micro\metre}`; to cure with SIUNITSUNITMODE; no paper; 0
  - SIUNITSDECIMALPREFIX — [binding] SIunits' decimal prefixes `\yoctod` … `\kilod` … `\yottad` (SIunits.sty:223-242,
    `\power{10}{3}`; its manual's prefix table) are undefined: `\unit{5}{\kilod\metre}` is 1 Error, pdflatex "5 10³ m"; synthetic; 0
  - SIUNITSUNITMODE — [binding] `\unit` in running text expands a document's or package's command in its argument outside math,
    where SIunits.sty:113 sets it inside `\ensuremath`: `\newcommand\foo[1]{\ifmmode M\else T\fi(#1)}`
    `\unit{5}{\foo{\metre}}` prints "5 T(m)", pdflatex "5 M(m)"; with the cancel package `\unit{5}{\cancel{\metre}}` warns
    "\mathrm should only appear in math mode"; no paper; 0
  - BINDINGETOOLBOX — [binding] changes, collcell, datetime, getfiledate, hyperxmp, hvfloat, updatemarks and xltabular do
    not define etoolbox's `\ifstrempty` and `\AtEndPreamble`, which pdflatex has after them; no paper; 0
  - SIXV2OPTIONORDER — [binding] the options of `\usepackage[per-mode=symbol]{siunitx}[=v2]` are read at `\begin{document}`
    (`\lx@six@initialize`), so they override a later preamble `\sisetup`; 0.8.0 the same. SIunits' order is cured; no paper; 0
  - SIXAFTERSIUNITSNUM — [binding] with SIunits, then siunitx, `\num{1.5e3}` reads `1.5 * e * 3` and `\ang{1;2;3}` is
    unparsed, where pdflatex prints "1.5 × 10³" and "1°2′3″" (after its Error): SIunits' `parse-numbers = false` outlives
    siunitx's request; 0.8.0 the same; no paper; 0
  - SIXSECONDREQUEST — [binding] hepunits, then `\usepackage[per-mode=symbol]{siunitx}`: the options of the second request are not
    read, `\SI{5}{\metre\per\second}` is "5 m s⁻¹", pdflatex (0 `!`) "5 m/s"; 0.8.0 the same; siunitx 3 asked for twice is right; no
    paper; 0

## Notes

- A paper written for hepunits 1.x, read over TeX Live's hepunits 2.0.0, has siunitx's packages and columns, because 2.0.0 asks
  for siunitx itself (hepunits.sty:33), as in pdflatex; with a shipped 1.1.1 it has neither, as in pdflatex.

## Closes
