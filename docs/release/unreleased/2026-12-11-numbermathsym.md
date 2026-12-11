  - **A math symbol is a number where TeX reads one**: `\number\partial` gives 320, `\the\alpha` 267, and
    `\count0=\partial`, `\mathchar\sim`, `\mathcode`l=\ell` and `\mathchardef\myphi=\varphi` read the symbol's number, as
    in TeX. A paper that writes `\edef\partial{\mathchar\number\partial\noexpand\!}` no longer stops on a runaway
    definition: it prints ∂ with the negative thin space it asked for. `\mathchar\sim` prints ∼ instead of a stray Γ.
    A `\DeclareMathSymbol` in the operators, letters, symbols or largesymbols font gets its number too. Guards:
    `perfect_kernel_batchnumbermathsym`.
