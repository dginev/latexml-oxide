  - **empheq's `left=` before a `\multicolumn` or a rule**: an `{empheq}` (or an overloaded AMS environment) whose first
    row opens with `\multicolumn`, `\hline` or `\noalign` no longer errs; `left` opens the first cell after a leading
    rule, or the spanned cell's content. Guard row `package-bindings/empheq_left_before_multicolumn.tex`.
