## Rows

LONG_TAIL:

  - UMATHCHARDEFLOSS — [kernel] `\Umathchardef` defines an empty macro (latex_constructs_rust_only.rs
    `define_unicode_math_primitives`), so the character is lost with no Warning: unicode-math +
    `\Umathchardef\myalpha="7 "0 "03B1` then `$\myalpha + \mybeta$` gives xelatex "α +", ours `tex="+"`. Fix shape: as
    `\Udelimiter` (class → role, code → glyph); content loss (review RC2T3 C UMATHPDFTEX P1); 1
  - UMATHSIBLINGS — [kernel] `\Umathcharnum`, `\Udelcodenum`, `\Umathchar` are undefined, so a raw package's Unicode
    branch taken after fontspec errs where xelatex is clean: fontspec + amsmath + rmathbr gives xelatex 0 `!`, ours 15
    Errors (rmathbr.sty:172-206; spanish.ldf:399 the same class), base alike; 1
  - DISPLAYMATHINTERTEXT — [binding] a `{displaymath}` inside an amsmath `\intertext` leaves the next `align` row
    numbered: sect07.rs:268 never calls `prepare_equation_counter`, so in `a&=b\\ \intertext{x \begin{displaymath}
    u=v \end{displaymath} y} k&=l\label{k}` ours tags k (2) where pdflatex prints no tag (`k=??`), a later `{equation}`
    shifts by one, and the intertext's MathFork main keeps only `tex="y"` (`text="[x] * [=uv] * [y]"`; review RC2T3 K
    p7, C dmi.tex; a `$$…$$` there matches pdflatex); 1

## Notes

  - LUATEXPARAMS: `\mathnolimitsmode`, `\mathitalicsmode`, `\scantextokens` defined under pdfTeX (pdflatex none); move under `unicode_engine_profile()` with luatexbase_sty.rs:35's `\let`.

## Closes

  - WIN1R's item "`\Umathcode` defined under the pdfTeX persona", and EOFPUTBACK's RED
    `umath_primitives_undefined_under_pdftex_red` (now GREEN as
    `backend-persona/umath_primitives_undefined_under_pdftex`): the seven XeTeX/LuaTeX math-code primitives are
    defined by `define_unicode_math_primitives` (latex_constructs_rust_only.rs) under a Unicode-engine persona or by
    unicode-math or fontspec only; witness 2302.01695's amsmath_iop.sty:432-447; guard rows in `backend-persona/`,
    `perfect_kernel_batch56::umathcodenum_is_an_internal_integer`.
