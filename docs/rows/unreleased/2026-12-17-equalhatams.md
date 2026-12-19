## Rows

EQUALHATAMS's residuals, found by its probe matrix; synthetic, each the same on main 57ad6411d9d unless said.

LONG_TAIL:

  - AMSACCENTALIASLET — [binding] amsmath's `\Hat`…`\Vec` are `\let` copies of `\hat`…`\vec` (amsmath_sty.rs `Let!`, as
    Perl's amsmath.sty.ltxml:1312) where amsmath.sty:892-901 has `\def\Hat{\hat}`: `\ifx\Hat\hat` is true (pdflatex
    "differ") and `\meaning\Hat` is `macro:->\protect \Hat  ` (pdflatex `macro:->\hat `; main the binding's macro body).
    Minimal: `\usepackage{amsmath}` then `\ifx\Hat\hat same\else differ\fi`; 0
  - ACCENTSMISUSESILENT — [binding] accents.sty misuse converts with no diagnostic where pdflatex errs, under amsmath:
    `$\underaccent{\Tilde}{y}$` (pdflatex 101 `!`), `$\accentset{\hat}{w}$` (21 `!`), and `$\underaccent{\vv}{x}$` with
    `\DeclareRobustCommand\vv[1]{\mathbf{#1}}` (19 `!`; main the absent under-accent of x, EQUALHATAMS `\vv{x}`:
    `\lx@if@isaccent` reads a robust command's argument count, OXIDIZED_DESIGN_DIVERGENCES #1310); 0
  - EDEFHATMESSAGE — [diagnostics] `\usepackage{amsmath}` then `\edef\x{\hat}$\x{F}$`: 4 Errors as pdflatex's 4 `!`,
    but "Argument of \hat  has an extra }" (main `\hat`) where TeX names `\mathaccentV` (the binding's `\hat␣#1` reads
    the accentee, OXIDIZED_DESIGN_DIVERGENCES #721, #1310); 0

## Closes

  - EQUALHATAMS (amsmath_sty.rs `define_macro_accent`: amsmath.sty:777's undefine of `\hat␣` and :758's `\MakeRobust`
    for amsmath's 11 accents; accents_sty.rs `\lx@if@isaccent` through `robust_wrapper_target`; 2509.20986 62 Errors →
    0; OXIDIZED_DESIGN_DIVERGENCES #1310; guards `perfect_kernel_batchequalhatams::{amsmath_accent_robust_survives_equal,
    accents_underaccent_takes_robust_ams_accent}`; the row deleted from `2026-12-16-loadfix4.md`)
