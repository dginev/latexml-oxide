  - **Inference rules look as mathpartir sets them**: every `\inferrule` is set in display style, also in inline math,
    in an array cell or under `\scriptsize`, its `\\`-separated premises 2em apart, so premises no longer run together
    or shrink to script size. A named rule shows its name above the rule at its left edge instead of beside it, and
    the name goes through mathpartir's own hooks, so a document's `\renewcommand\TirNameStyle`, the `lab` key's
    `\LabTirName` and the `style`, `leftstyle`, `rightstyle` and `sep` keys of `\inferrule*` and of `\mprset` take
    effect (`\mprset`'s `andskip` too, when set before the `{mathpar}`). In a `{mathpar}`, a `\par` in an `\mbox` of a named rule or of stacked premise
    rows is the 2em break mathpartir makes of it, as in any other rule. Guards: `perfect_kernel_batchmprlayout`.
