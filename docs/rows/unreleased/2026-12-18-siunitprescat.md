## Rows

LONG_TAIL:

  - SIUNITV3BEHIND — [binding] siunitx v3: a unit command reached through another command in a unit body that is not
    only units (`\newcommand\myv[1][\metre]{#1}\DeclareSIUnit\ovu{\myv}`, hepunits `[sicmds]`'s `\eVc` → `\@eVoverc`
    → `\eV`) stays the document's `\ERROR`: 1 Error, the unit dropped, as pdflatex ("1 G/c"); the direct case keeps
    the unit, with no Error (OXIDIZED_DESIGN_DIVERGENCES #1325); keeping it here needs the v2 scope; 1
  - SIUNITFREEUNITERR — [binding] siunitx v3: a free unit command in a unit body that is not only units is kept as its
    unit with no Error, where pdflatex errs once per printed unit (`\DeclareSIUnit\cmw{\centi\metre\,\ce{H2O}}`,
    `\SIlist{1;2;3}{\cmw}`: 6; 1802.05913 86, 2003.10405 30, 2007.14701 62). An Error raised for each, as pdflatex,
    needs three traps handled: B1 siunitx's `\__siunitx_unit_if_symbolic` test on the body as written
    (siunitx.sty:6596-6612, :6672-6674), not on its resolution: `\DeclareSIUnit{\%}{\percent}` is symbolic, 0 errors
    (2305.00635: 19 false); B2 the arguments of `\unit`, `\si`, `\SI`, `\qty`, `\qtyrange`, `\SIrange`, `\SIlist`,
    `\qtylist`, `\ang` in a body skipped, where the units are parsed again
    (`\DeclareSIUnit\sqrthertz{\sqrt{\unit{\hertz}}}`, 2510.24199: 2 false); S1 a preamble use of a free `\per`
    (`\sbox0{\per}`) makes it LaTeXML's undefined-recovery `\ERROR`, which `six_symbolic_create` and
    `six_command_create` must count as free (1503.08089, atlaspackage.sty:175); the attempt of SIUNITPRESCAT r1-r2
    matched 1802.05913 (86 = 86), 2003.10405 (30 = 30), 2007.14701 (58 vs 62); 2
  - SIUNITCTRLSYMUNIT — [binding] siunitx: a unit named by a control symbol, `\DeclareSIUnit{\%}{\percent}` then
    `\SI{60}{\%}`, prints `\mathrm{\ERROR}` with 1 Error where pdflatex prints "60 %" with none (`\percent`'s
    presentation `\%` is the unit being resolved, kept as written); `\DeclareSIUnit{\pct}{\percent}` is right;
    2305.00635; same on MAIN1375; 1
  - SIUNITFREESTANDING — [binding] siunitx `free-standing-units`: a unit command used outside a unit argument
    (`\usepackage[free-standing-units]{siunitx}` then `\metre`) prints nothing (the empty `\lx@six@unitobject`
    primitive) where pdflatex prints "m"; and every prefix is made free-standing (`six_enable_unit_macros`), where
    siunitx v3 makes only the units, so `\DeclareSIUnit\cmw{\centi\metre\,\ce{H2O}}` reads "cm" for pdflatex's
    `\centi ->\ERROR` "m"; same on MAIN1375; 1
  - CAPTIONERRDOUBLE — [engine] an Error raised in a sectioning or caption argument is counted twice:
    `\caption{g $a^1^2$ \GenericError{}{boom}{}{}}` gives E=4 for pdflatex's 2, `\section{At $a^1^2$}` 2 for 1
    (`\caption{\SI{7}{\cmw}}` with a free `\centi`, 4 for 2; `\section{At \SI{5}{\cmw}}` 4 for 2); same on MAIN1375; 1
  - SIUNITCANCELFREE — [binding] siunitx v3 makes `\cancel` `\ERROR` at `\begin{document}` when the document loads no
    cancel package (siunitx.sty:6698-6700, :8369-8378); the binding loads cancel itself (2602.18218), so
    `\SI{1}{\per\cancel\metre}` and `\cancel{z}` print cancelled with 0 Errors where pdflatex errs twice; and a free
    unit inside `\cancel{…}` in a v3 unit body errs once here, 4 times in pdflatex with cancel loaded
    (`\DeclareSIUnit\cbar{\cancel{\metre}\,x}`, `\SI{2}{\cbar}`); following siunitx needs knowing whether the
    document loaded cancel after siunitx; 1

## Closes

- SIUNITPRESCAT (a declared unit's presentation kept as Tokens beside its string; guards
  `perfect_kernel_batchsiunitprescat::batchsiunitprescat_unit_body_package_at_command`,
  `perfect_kernel_batchsiunitdrc::batchsiunitdrc_hepunits_unit_optional_argument_command`)
- SIUNITFALLBACKUNITS (a unit body that is not only units typeset by siunitx's rule, OXIDIZED_DESIGN_DIVERGENCES #1325;
  guards `perfect_kernel_batchsiunitprescat::batchsiunitprescat_v3_unit_body_units_after_group`,
  `batchsiunitprescat_v2_unit_command_behind_command`)
