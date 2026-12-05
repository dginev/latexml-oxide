  - **An amsmath `{equation}` whose `$$ … $$` intertext holds a `\[ … \]`, `{equation*}` or `{displaymath}` prints no
    number after it**, as pdflatex (amsmath.sty:2819, :2943); plain text, or one of those displays nested in the
    equation's own math, keeps it. OD #1226; repro `package-bindings/amsmath_intertext_display_clears_equation_number`.
