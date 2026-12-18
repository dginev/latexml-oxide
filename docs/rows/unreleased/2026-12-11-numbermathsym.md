## Rows

Residuals found by NUMBERMATHSYM's probes and review; each is the same on main cbb4cba440f unless the row says otherwise.

v0.8.1:

  - AMSSYMBOLNUMBERS — [expansion] a symbol of a non-kernel symbol font (AMSa, AMSb) has no number: `\DeclareSymbolFont`
    stubs `\sym<font>` as `\z@` (sect08.rs), so `\usepackage{amssymb}` `\number\square` is 0 + Warning (pdflatex 1027),
    `\DeclareMathSymbol{\fooc}{\mathrel}{AMSa}{"3E}` 0 (pdflatex 13374), and the `\edef` idiom loops:
    `\usepackage{amssymb}\edef\square{\mathchar\number\square\noexpand\!}` `$\square x$` ends in
    Fatal:Timeout:Recursion (pdflatex 0 errors, □x). A kernel name redeclared from AMSa keeps the displaced kernel
    number, so `$a\mathchar\number\leq b$` prints the kernel's ≤ (pdflatex 13366, ⩽; main cbb4cba440f Γ⩽ with 2
    Warnings; OXIDIZED_DESIGN_DIVERGENCES #1292): RED repro `expansion-primitives/mathsym_redeclared_from_other_font_red`.
    The same stub sends a package's `\mathchar"0\hexnumber@\sym<font>NN` to family 0: mathdesign's
    `\usepackage[charter]{mathdesign}` `$\hbar$` `$\hslash$` print ˜h and ˝h (OT1 "7E/"7D beside `h`; pdflatex ℏ, the
    MDA stroke overprinted on `h`, mdbch.sty:645-646), and its dash arrows lose their heads ("CB/"CC, `$a\dashrightarrow
    b$` gives two U+FFFD `\dabar@` bars and no head; pdflatex a ⇢ b); witness 2101.11533. Fix: give each declared symbol
    font a family number as `\new@mathgroup` does, decoded through its font; 3
  - INTOPNUMBER — [expansion] `\int` and `\oint` are primitives here, where LaTeX makes them robust macros
    (`\protect\int `; plain TeX `\intop\nolimits`, fontmath.ltx:261 for `\oint`): `\number\int` is 0 + Warning (pdflatex
    0 + "Missing number"), and `\edef\int{\mathchar\number\int}` `$\int x$` loops into Fatal:Timeout:Recursion, since
    `\int` stays in its own body (pdflatex 1 error, Γ∫x); `\oint` the same
    (`\edef\oint{\mathchar\number\oint}$\oint x$`). `\braceld`, `\bracelu`, `\bracerd`, `\braceru`, `\mathdollar`,
    `\mathparagraph`, `\mathsection` (DefPrimitives, sect13.rs) the same: `\number\braceld` 0 (pdflatex 890); 3

v0.8.2:

  - VARBIGTRIANGLE — [binding] `$\varbigtriangleup$` prints a "4" NUMBER (`meaning="4"`) and
    `$\varbigtriangledown$` a "5" (fontmath.ltx:268 `{symbols}{"34}`, decoded through reference_math_slots.rs:518
    `r("OMS", 0x34)`; pdflatex △ and ▽). Wrong visible content, no corpus witness found; 1

  - MATHGIVENIDENTITY — [expansion] a kernel math symbol is a math primitive with a number, not a `\mathchardef`:
    `\meaning\partial` is not `\mathchar"140`, and `\mathchardef\x="140 \ifx\partial\x Y\else N\fi` prints N
    (pdflatex Y). amsmath.sty:318-322 tests `\meaning\coprod` against `\mathchar"` to decide whether to redefine the
    big operators (our amsmath binding reads `is_expandable` instead, amsmath_sty.rs). Synthetic; 5

LONG_TAIL:

  - AMSDOTSBNUMBER — [binding] after amsmath the 12 big operators and `\colon` keep the kernel number with no Error, an
    approved divergence (DG 2026-12-11; OXIDIZED_DESIGN_DIVERGENCES #1292): TeX makes them `\DOTSB\X@\slimits@` and
    robust macros (amsmath.sty:318-347, :409). `\usepackage{amsmath}` `S:\number\sum. P:\number\prod.
    C:\number\colon. B:\number\bigoplus.`: pdflatex 0 each with "Missing number", ours 4944, 4945, 24634, 4940;
    `$\mathchar\number\sum_{i} a_i$ and $\mathchar\number\bigcup_i A_i$`: pdflatex Γ∑ and Γ⋃, ours ∑ and ⋃;
    `\edef\sum{\mathchar\number\sum\noexpand\limits}$\sum_{i} a_i$`: pdflatex 1 error, Γ∑, ours ∑ with 0 errors
    (main: Fatal). Guard `perfect_kernel_batchnumbermathsym::amsmath_operators_keep_their_numbers` pins ours. Fix:
    amsmath's faithful macros, with the `\edef` idiom kept from re-looping (OD #1100); 3
  - MATHCHARDECODE — [math] `$\mathchar<n>$` decodes 12 kernel values to a different token from the named symbol, now
    reached through the `\edef` idiom: `\mid`, `\setminus`, `\perp`, `\bigsqcup`, `\triangleleft`/`\triangleright`,
    `\amalg`/`\triangle` (role), `\intop` (scriptpos); `$\mathchar267$` is an α with neither the `name="alpha"` nor the
    `role="UNKNOWN"` of `$\alpha$`. Markup only, synthetic; 3
  - DECLSLOTRANGE — [expansion] `\DeclareMathSymbol`'s number masks an out-of-range family or slot (sect08.rs
    `(family & 0xF)`, `(code & 0xFF)`), where TeX reads latex.ltx:13528's hex concatenation:
    `\DeclareMathSymbol{\x}{\mathrel}{symbols}{"1FF}` `N:\number\x. $a\x b$` gives pdflatex "N:815. a/b" (0
    errors), ours "N:13055." and U+FFFD with a missing_font_encoding Warning (main cbb4cba440f "N:0" + U+FFFD with 2
    Warnings); synthetic; 1

## Closes

  - NUMBERMATHSYM (new: a math symbol is the `\mathchardef` integer it displaces; OXIDIZED_DESIGN_DIVERGENCES #1292,
    KNOWN_PERL_ERRORS #1440; guards `perfect_kernel_batchnumbermathsym`)
