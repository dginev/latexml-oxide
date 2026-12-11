  - **Inference rules in a `mathpar` wrap at the column's width, as in the PDF**: mathpartir's `{mathpar}` and
    `{mathparpagebreakable}` are now a centred paragraph with one formula per rule, so a long run of rules breaks into
    lines instead of making the page scroll sideways. `\and` and a blank line separate the rules with space, `\\` starts
    a new line, and no stray word "and" is printed between them. Inside `\inferrule`, `\\\\` stacks the premises (or the
    conclusion) in rows, and an `\and` among the premises is a wide space, as mathpartir sets them. As in mathpartir,
    the whole `mathpar` is one formula and one group: a `\newcommand`, `\def` or setting between two rules holds for
    the rules after it, and a blank line inside an environment in the `mathpar` separates rules too, while in a
    tabular, `\parbox` or `minipage` within a rule it keeps its usual meaning.
    Guards: `perfect_kernel_batchmprbreaks`.
