## Rows

LONG_TAIL:

  - SIUNITFALLBACKUNITS — [binding] a unit whose body is not purely units (siunitx.sty:6596-6613's test fails) is
    typeset with the unit macros still on: `\usepackage[version=4]{mhchem}\usepackage{siunitx}`
    `\DeclareSIUnit\cmw{\centi\metre\,\ce{H2O}}` then `\SI{5}{\cmw}` prints "5 cm H2O" with 0 errors, where pdflatex
    errs twice (`\centi ->\ERROR`, `\metre ->\ERROR`) and Perl on `\centi` (undefined); also
    `\protected\def\sep{\,}\DeclareSIUnit\mm{\metre\sep\metre}` ("m m", pdflatex 2 `!`); same on MAIN1368; content kept,
    the errors missing (2003.10405's `\DeclareSIUnit\cmw{\cm\,\ce{H2O}}` shape). The other side, under siunitx v2: a
    unit whose body is a command defaulting to a unit (`\newcommand\myv[1][\metre]{#1}`) or a robust alias of units
    (`\DeclareRobustCommand\myu{\kilo\metre}`) prints `\ERROR` where siunitx v2 typesets the unit (repros
    `siunitx_v2_optional_argument_unit_default`, `siunitx_v2_robust_unit_alias`, RED; the first was "m" before
    SIUNITDRC); 1
