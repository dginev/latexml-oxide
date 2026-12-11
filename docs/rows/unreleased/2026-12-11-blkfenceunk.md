## Rows

Residuals found by BLKFENCEUNK's probes; each is the same on main 3990bda4699.

v0.8.2:

  - EMPTYTOKUNKNOWN — [post] a math token with no text and no role prints its default role as text: `<mi>UNKNOWN</mi>`,
    where Perl prints the token's `name`, else its `meaning`, else its own `role` attribute, else nothing (MathML.pm:708-714,
    `$role` is the attribute, never a default), in red. presentation.rs `pmml_token_inner` defaults the role to
    `UNKNOWN` before the fallback reads it, and reads `meaning` before `name`. No producer left after BLKFENCEUNK
    (an emptied fence strut was the one witness: 2310.17416); probe a token emptied by a binding's `\lx@…` constructor; 1
  - NUMCTLSPACE — [math] control spaces before a number merge into the number token (`XMTok role="NUMBER"` text
    "  2", `<mn>  2</mn>`), where after a number `3\ \ ` gives `<XMHint name="quad">`. Trigger (pdflatex 0 `!`):
    `\begin{tabular}{|c|c|} $\ \ 2$ & $y\ \ 2$\\ \end{tabular}` and `$\ \ 2$ middle $\ \ 4$`.
    main 9701d298bba | BLKFENCEUNK | Perl: at a cell's or paragraph's left edge `2` | `  2` | `2`; mid-formula `  2` | `  2` | `  2`
    (the edge trim hid it on main and Perl; OXIDIZED_DESIGN_DIVERGENCES #1294). 1912.00362 `&\ \ \ \ 2\mathbb{E}`:
    `<mn>2</mn>` → `<mn>    2</mn>`. Fix in number-token formation (the spaces become a hint, as after a number), not
    in the trim; 2

## Closes

- BLKFENCEUNK (a blkarray block in `align`/`align*`/`alignat`/`flalign`/`eqnarray`/`aligned`, a `\bordermatrix` in a
  text cell or at a paragraph's end, printed "UNKNOWN" after its closing fence: the cell and paragraph edge trims stop
  at a formula, as TeX's `\unskip` and paragraph end do; guards `perfect_kernel_batchblkfenceunk`; ar5iv issue 473)
