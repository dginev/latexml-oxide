## Closes

- ALIGNLINEGLUE (rows of every alignment stack as TeX's lines, KNOWN_PERL_ERRORS #1578; 2211.09760, 2604.15727, 2609.20353,
  2605.25310)

## Notes

- `$\displaystyle\sum$` is sized as the text-style operator (7.5+2.5pt, TeX 10.5+5.5pt), so its array row stays 8pt short.
- An `\hbox` in script style is sized at script size (`$\scriptstyle\hbox{y}$` 3.01+1.36pt, TeX 4.31+1.94pt): a tikz-cd
  `align=` label stays short by that. The box's own size (tex_box.rs), no alignment row.
