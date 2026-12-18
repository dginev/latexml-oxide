  - **A robust or optional-argument command in a declared unit is kept for typesetting**: a `\DeclareSIUnit` body
    holding a `\DeclareRobustCommand` command or a `\newcommand` with an optional argument, as in
    `\DeclareSIUnit\gbps{G\bitname{bit}/s}`, is typeset when the unit is used ("400 Gbit/s"), as LaTeX does, instead
    of being expanded into its internals, which raised errors and could loop a whole paper to a Fatal (hepunits'
    `\eVc` and `\MeVcsq` with siunitx v2). Guards `perfect_kernel_batchsiunitdrc::*`.
