  - **The tabular-header opt-out works under a preload.** `\usepackage[noguesstabularheaders]{latexml}` in a
    document turned off the guessing of a tabular's header rows and columns only when nothing had loaded latexml.sty
    before it; with `--preload=ar5iv.sty` the headers were still guessed, and the log said the option was applied. Now
    the option, and `guesstabularheaders` (which turns the guess back on, for instance after makecell), take effect
    with or without the preload. A repeat load's option that changes nothing is logged as an option clash instead.
    Guards: `perfect_kernel_batchguessoptout` (issue 1393).
