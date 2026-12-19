  - **A unit declared with a protected command prints as in LaTeX**: a `\DeclareSIUnit` body holding a protected command
    (acro's `\acl`, a `\NewDocumentCommand`, a `\protected\def`), as in `\DeclareSIUnit\gbps{G\acl{bit}/s}`, is kept for
    typesetting when the unit is used ("400 Gbit/s"), instead of being read expand-only, which raised errors and could
    loop a whole paper to a Fatal. A protected command that only names other units (`\protected\def\myunit{\metre}`
    then `\DeclareSIUnit\foo{\kilo\myunit}`) now errors, as it does in pdflatex. Guards
    `perfect_kernel_batchsiunitrobust::*`.
