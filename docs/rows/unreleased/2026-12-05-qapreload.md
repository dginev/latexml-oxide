## Rows

- v0.8.2:
  - LTXUTILTAB — ltxutil's `\switch@tabular` path (ltxutil.sty:921-1031, `\@array@ltx`/`\@tabclassz@ltx`, taken when
    array is unloaded): `\documentclass{article}\usepackage{ltxgrid}` + `\begin{tabular}{|c|c|}a&b\\\end{tabular}`
    gives 0 Errors but a `<tabular class="ltx_markedasmath" vattach="bottom">` with `align="right"` cells and the `|`
    rules as `<rule>` inside them; pdflatex centres them (Perl, which does not raw-load ltxgrid, gives `border="l r"`).
    2502.03242's two `|c|…|` tabulars take this path since QAPRELOAD: 176 cells right where the base, with its 183
    Errors, had 160 centred; 2
  - XCPRELOADNAMES — six bindings preload xcolor's `dvipsnames`, which neither Perl nor the class loads
    (quantumarticle.cls:337, aa Perl :57, aas Perl :33 / aastex701.cls:8688, moderncv.cls:84 `[table]` only,
    icml2022, 2024-2026.sty plain); mnras_cls.rs loads xcolor at all where mnras.cls and Perl load none, and
    icml_support does for icml2016-2021, whose styles (icml2018.sty:78, icml2021.sty:78) and Perl load `color`. Drop
    them on their own A/B (2509.13010's `ForestGreen` under mnras is the witness to keep); 2
  - QAONECOL — quantumarticle.cls:344-351 loads ltxgrid in twocolumn mode (its default) and defines `\twocolumn` and
    `\onecolumn` through `\twocolumngrid`/`\onecolumngrid`; the binding (as Perl) does not, so a paper's own
    `\usepackage{ltxgrid}` undefines them (ltxgrid.sty:1356, :1419): 2510.09575 2 `undefined` Errors at `\onecolumn`
    and `\twocolumn`, pdflatex 0. Loading ltxgrid in the binding takes every quantumarticle paper through LTXUTILTAB
    first; 2

## Notes

- LTXGRIDVSPACE: any class + `\usepackage{ltxgrid}` warns "Failed to recognize \@vspace, … no patches applied"
  (ltxgrid.sty:2579); pdflatex does not: our `\@vspace` family is not latex.ltx's.
- MODERNCVNAME: moderncv's `\name{A}{B}` (moderncv.cls:221) is undefined in the binding (Perl the same); 1 Error.

## Closes

- REGTAIL's "2502.03242's `\the@toks`" (root: the quantumarticle binding's `[table]` xcolor preload)
- ENDDOCRES's "2502.03242, 2510.09575, 2603.11285 keep `\vcenter` end-mode Errors" (the same root; 2510.09575 keeps
  QAONECOL's two)
