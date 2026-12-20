  - **A declared unit built from other commands prints as LaTeX prints it**: a `\DeclareSIUnit` body naming a
    package's internal command, as hepunits' `\eVc` and `\MeVcsq` do, prints "GeV/c" and "MeV/c²" instead of
    "GeVoverc"; under siunitx v2, a unit command inside such a body prints its unit ("9 m" for a command whose default
    argument is `\metre`), and under siunitx v3 a unit command left undefined there keeps its unit. siunitx's own
    units with a text part print as LaTeX prints them ("g-mol", "c"), without spaces. A document's own `\per`, `\of`,
    `\highlight`, `\tothe` or `\raiseto`, defined in the preamble, is kept, inside a unit body and outside units, as
    siunitx keeps it. Guards `perfect_kernel_batchsiunitprescat::*`.
