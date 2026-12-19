## Rows

LONG_TAIL (both synthetic):

  - LUATEXPARAMS — [kernel] `\mathnolimitsmode`, `\mathitalicsmode` and `\scantextokens` (LuaTeX manual §7.3, §2;
    latex_constructs_rust_only.rs, after `define_unicode_math_primitives`) are defined under the pdfTeX persona, where
    pdflatex has none: `[\t\mathnolimitsmode\t\mathitalicsmode\t\scantextokens]` with `\t` printing a defined name
    gives pdflatex "[]", ours the three names. Fix shape: move them under `unicode_engine_profile()` as the seven
    math-code primitives went (mathfont.sty, homework, jwjournal reach them under the luatex profile); 1
  - DISPLAYMATHINTERTEXT — [binding] a `{displaymath}` inside an amsmath `\intertext` leaves the next `align` row
    numbered: sect07.rs:268 never calls `prepare_equation_counter`, so in `a&=b\\ \intertext{x \begin{displaymath}
    u=v \end{displaymath} y} k&=l\label{k}` ours numbers k (4), and a later `{equation}` (5), where pdflatex prints
    k as ?? and the equation as 4 (review RC2T3 K probe p7; a `$$…$$` there matches pdflatex); 1

## Closes

  - WIN1R's item "`\Umathcode` defined under the pdfTeX persona", and EOFPUTBACK's RED
    `umath_primitives_undefined_under_pdftex_red` (now GREEN as
    `backend-persona/umath_primitives_undefined_under_pdftex`): the seven XeTeX/LuaTeX math-code primitives are
    defined by `define_unicode_math_primitives` (latex_constructs_rust_only.rs) under a Unicode-engine persona or by
    unicode-math or fontspec only; witness 2302.01695's amsmath_iop.sty:432-447; guard rows in `backend-persona/`,
    `perfect_kernel_batch56::umathcodenum_is_an_internal_integer`.
