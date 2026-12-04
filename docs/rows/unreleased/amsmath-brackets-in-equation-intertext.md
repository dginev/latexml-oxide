## Rows

- v0.8.1:
  - EQDD-EMPTYNUM — (EQDDBRACKET review; witnesses 1905.10641, 2106.12904; Perl the same) an `{equation}` emptied by
    a `$$ \[ … \] $$` intertext keeps a visible number pdflatex does not print: amsmath's `{equation*}` sets
    `\global\@eqnswfalse` (amsmath.sty:2941-2943), so mark the reopened equation unnumbered and keep the counter step
    (`amsmath_sty.rs` ~:466, `sect07.rs:162-183`); also `\[ … \]` in a footnote inside the intertext; 1

## Notes

- EQDD-NESTED: a nested intertext (`\[ b $$ more $$ c \]` inside the outer one) overwrites the saved state: 1 Error and the next equation numbered (1) (pdflatex 0, (2)).
- EQDD-DISPLAYMATH: `{displaymath}` holding `$$ \[ a=b \]$$` under amsmath gives 1 Error (pdflatex 0), base the same.

## Closes

- RUN423EQSTAR5 (part a: 1905.10641, 2106.12904)
