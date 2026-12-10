## Rows

v0.8.2:

  - TCISHIPIFX — [binding] a paper that ships tcilatex.tex 2.5 (1108.5392, guard :709-718) or 3.0 (1305.1383, guard
    :758-770) reads it after the binding, which has loaded amsmath, so the copy's guard `\endinput`s inside its
    `\ifx…\else` and leaves the conditional open: 1 `Warning:unexpected` ("Conditional \ifx started tcilatex.tex") per
    such paper, where pdflatex with the copy alone warns nothing (with amsmath first it prints the same "\ifx … was
    incomplete"); pre-existing; RED `tools/perfect_kernel/repros/package-bindings/tcilatex_shipped_copy_ifx/`; 1

LONG_TAIL (v0.8.2+):

  - TCIALIGNVERB — [binding] tcilatex.tex 2.5's verbatim stand-ins for `{align}`, `{gather}`, `{multiline}`, `{alignat}`,
    `{xalignat}`, `{arrax}`, `{tabulax}` (:994-1092; "You are using the "align" environment in a style in which it is
    not defined") and its `\tag`/`\@@eqncr`/`\endequation` patches (:1098-1152) are not defined: amsmath's environments
    and `\tag`, which the binding loads, stand instead; 0 papers; 1
  - TCISBCR — [alignment] `\\[dim]` and `\vspace` inside `\Sb … \endSb` (the shared `amstex::define_multilimits`,
    amstex too): `$\sum\Sb i \\[2pt] j \endSb w$` / `$\sum\Sb i \\ \vspace{3pt} j \endSb v$` — TeX's `\Let@` makes
    `\\` a `\cr`, so "[2pt]" is typeset at row 2's start and `\vspace` is a 3pt `\noalign` (0 `!`); ours takes "[2pt]"
    as row spacing (the text lost) and makes `\vspace` an empty row, `Array[[i], [], [j]]`; synthetic only; 1
  - ATOPHMODE — [digestion] a generalized fraction in horizontal mode (`Text {a \atop b} here.`; siblings `\over`,
    `\above`, `\…withdelims`, `\choose`, the `\lx@generalized@over` path) opens math silently and swallows the rest of
    the paragraph into a Math (`tex="a \atop bhere."`), 0 Errors, where pdflatex gives 3 "Missing $ inserted";
    pre-existing; 3
  - AMSBEYONDREST — [binding] the rest of "a binding loads AMS packages its original does not": amsthm, llncs, xy and
    amsmath beyond its original now leave amsgen/amstext/amsbsy/amsopn not loaded
    (`amsmath_sty::require_ams_package_beyond_original`, guard
    `perfect_kernel_batchtcilatexams::tcilatex_after_binding_loaded_ams_package_keeps_section`); not yet: aa_support's
    amssymb and the class bindings' own amsthm loads (spie.cls loads no amsthm; `\@ifpackageloaded{amsthm}` true here),
    sagej's amsbsy, arximspdf's amsopn (originals not read); `\documentclass{spie}\makeatletter
    \@ifpackageloaded{amsthm}{Y}{N}` pdflatex N, ours Y; 1
  - TCIAAOLD — [binding] aa.cls without a paper's copy is assumed the old one (no amsmath, `aa_cls.rs`
    `shipped_class_loads_or("aa", "amsmath", false)`), so tcilatex.tex's AMS section is defined after it; today's aa.cls
    (v9.4 :205 `\RequirePackage[tbtags,fleqn]{amsmath}`) loads amsmath and TeX stops at the guard
    (`perfect_kernel_batchtcilatexams::tcilatex_old_aa_class_keeps_section` pins the old-aa reading); deciding needs
    the aa.cls version a copy-less paper was written for; 1
  - DS209RELAX — [binding] `\documentstyle[amstex]{article}\makeatletter\typeout{\meaning\ds@amstex}`: pdflatex
    `\relax` (2.09 compatibility), ours `undefined`; tcilatex's guard still stops through its `\@ifpackageloaded{amstex}`
    leg (`perfect_kernel_batchtcilatexams::tcilatex_guard_stops_ams_section`), no other reader known; 1

## Notes

- COPYSMALL (LONG_TAIL.md): add witness quant-ph0402145 — its 605-byte tcilatex.tex stub (`\def\stackunder#1#2{#2_{#1}}`,
  a side subscript in its PDF) is not read beside the binding, so with amsmath first its `\stackunder` is undefined
  (1 Error, base the same).
- `\stackunder{a=1,2}{\sum}` (cond-mat0001144) is a `\mathrel` around the operator, as the file defines it, so the
  parser reads `absent sum _ (…)`: the file's markup, a math-parse matter (parked), not the binding's.
- amstex.sty first: our amstex.sty binding defines `\Sb` (amstex_sty.rs, `define_multilimits(false)`), where pdflatex
  with TL 2025's amstex.sty and tcilatex errs "Undefined control sequence" on `\Sb`; not tcilatex's mechanism.
- amsmath after `\input{tcilatex}`: pdflatex errs 16 times ("Command \iint already defined"…, tcilatex's section
  first); ours none, the binding's amsmath being loaded already (Perl's binding loads it too).
