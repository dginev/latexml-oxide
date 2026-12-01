  - **A file that ends a table row may be followed by a rule.** A table whose rows come from `\input{rows}`, the file
    ending its last row with `\\`, often puts `\hline` (or booktabs' `\midrule`, or `\cline`) right after the
    `\input`. LaTeX since its 2020-10 release leaves its own bookkeeping after the file, which makes that rule
    misplaced; LaTeX before then did not, and these tables were written for it. When no file hook is set, the
    bookkeeping now happens as the file ends: the table keeps its rows only, with the rule where the author put it,
    and no error. A rule misplaced for another reason (the file starts with `\hline`, or ends inside a row) is still an
    error. Inside the file and after it, `\CurrentFile` holds the file's name as text, so a name with `_` no longer
    errs. Guard: `perfect_kernel_batchinputhline::input_ending_a_row_leaves_the_rule_at_the_rows_start`.
