## Rows

Residuals found by BLKFENCEUNK's probes; each is the same on main 3990bda4699.

v0.8.2:

  - EMPTYTOKUNKNOWN — [post] a math token with no text and no role prints its default role as text: `<mi>UNKNOWN</mi>`,
    where Perl prints the token's `name`, else its `meaning`, else its own `role` attribute, else nothing (MathML.pm:708-714,
    `$role` is the attribute, never a default), in red. presentation.rs `pmml_token_inner` defaults the role to
    `UNKNOWN` before the fallback reads it, and reads `meaning` before `name`. No producer left after BLKFENCEUNK
    (an emptied fence strut was the one witness: 2310.17416); probe a token emptied by a binding's `\lx@…` constructor; 1

## Closes

- BLKFENCEUNK (a blkarray block in `align`/`align*`/`alignat`/`flalign`/`eqnarray`/`aligned`, a `\bordermatrix` in a
  text cell or at a paragraph's end, printed "UNKNOWN" after its closing fence: the cell and paragraph edge trims stop
  at a formula, as TeX's `\unskip` and paragraph end do; guards `perfect_kernel_batchblkfenceunk`; ar5iv issue 473)
