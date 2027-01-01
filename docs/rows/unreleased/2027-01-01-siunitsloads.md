## Rows

v0.8.2:

  - SIUNITSOWNUNITNAME — [binding] with SIunits alone, a document's own command named as a siunitx unit is its own in running text
    but siunitx's unit inside `\unit`: `\newcommand{\Pa}{own}` `\unit{3}{\Pa}` prints "3 Pa" where pdflatex prints "3 own"
    (`six_enable_unit_macros`, siunitx_sty/version2.rs); 0.8.0 the same. Keeping every one of the
    document's would lose the unit markup of a `\newcommand{\um}{\micro\metre}`; synthetic; 0
  - SIUNITSDECIMALPREFIX — [binding] SIunits' decimal prefixes `\yoctod` … `\kilod` … `\yottad` (SIunits.sty:223-242,
    `\power{10}{3}`; its manual's prefix table) are undefined: `\unit{5}{\kilod\metre}` is 1 Error, pdflatex "5 10³ m"; synthetic; 0

## Notes

- A paper written for hepunits 1.x, read over TeX Live's hepunits 2.0.0, has siunitx's packages and columns, because 2.0.0 asks
  for siunitx itself (hepunits.sty:33), as in pdflatex; with a shipped 1.1.1 it has neither, as in pdflatex.

## Closes
