## KPE-NEXT2. `\if\par` and `\ifcat\par` compare the primitive `\par` with the next token

LaTeX's `\par` is the macro `\para_end:` since 2021-06 (latex.ltx:9088-9108, :9134): `\if\par X\else Y\fi` is true in
pdflatex, in a paragraph and between paragraphs (the test reads `\scan_stop:` and `\tex_par:D` or `\tex_unskip:D` from
the expansion). Perl's `\par` is the primitive `\lx@normal@par` (`latex_constructs.pool.ltxml:36`), so
`TeX_Logic.pool.ltxml`'s `\if` compares it with `X`: false. Trigger: `\if\par TRUE\else FALSE\fi` (Perl: FALSE). An
`\input` file ending in `\if` and a blank line is the shape in the wild. Fixed in Rust under OD OD-NEXT (repros
`parameter-conditional/if_par_*`).
