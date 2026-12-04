  - **Under amsmath, `$$ \[ … \] $$` inside an `{equation}` converts without errors.** The bracketed display is an
    unnumbered `{equation*}` between the two `$$`; the emptied outer equation still shows its number, which pdflatex
    leaves out. OXIDIZED_DESIGN_DIVERGENCES #1091; repro `package-bindings/amsmath_dollar_dollar_brackets_in_equation`.
