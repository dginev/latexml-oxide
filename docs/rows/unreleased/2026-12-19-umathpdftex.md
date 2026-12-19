## Closes

  - WIN1R's item "`\Umathcode` defined under the pdfTeX persona", and EOFPUTBACK's RED
    `umath_primitives_undefined_under_pdftex_red` (now GREEN as `backend-persona/umath_primitives_undefined_under_pdftex`):
    the seven XeTeX/LuaTeX math-code primitives are defined by `define_unicode_math_primitives`
    (latex_constructs_rust_only.rs) under a Unicode-engine persona or by unicode-math only; witness 2302.01695's
    amsmath_iop.sty:432-447; guard rows in `backend-persona/`, `perfect_kernel_batch56::umathcodenum_is_an_internal_integer`.
