  - **amsmath accents in `\ifthenelse` and `\protected@edef`**: under amsmath, `\hat`, `\tilde`, `\bar`, `\vec` and
    their siblings (and `\Hat`, `\Tilde`, …) are robust, as amsmath makes them, so an accent passed bare to a macro and
    tested with ifthen's `\equal{#1}{}`, or kept by `\protected@edef`, no longer errs "Argument of \hat has an extra }"
    and keeps its formula (`\hat{F}`); `\meaning\hat` reads `\protect \hat` as in LaTeX; accents' `\underaccent{\hat}{x}`
    is unchanged. Guards `perfect_kernel_batchequalhatams::*`.
