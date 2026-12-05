## Rows

- v0.8.2:
  - BOXREREADAMP — amsmath's `\boxed`, math `\underline` and `\textbf` in math digest a read `{}` at the cell's
    alignment count, so an `&` a macro re-reads in it ends the cell (pdflatex 0; Rust 11 Errors per box, Perl 35 for
    the three; KNOWN_PERL_ERRORS #931); fix: `HBoxPlain` where the real definition sets the argument in braces. RED
    `kernel-alignment/math_box_argument_reread_ampersand_red`; 1
  - BRACELESSAMP — an alignment-level token where TeX's box reader errs is silent in ours: `\text&` in an `align`
    cell (pdflatex 12 `!`, ours 0), `\text{b\\c}` (61 vs 0), `\scalebox{0.8}{b\\c}` in a tabular cell (9 vs 0);
    same on base; an Error wherever TeX errs; 1
  - RESIZEREV — `\resizebox{2cm}{!}{c}` reverts in `tex=` as `\resizebox{3729359}{}{c}` (scaled points, the `!`
    lost) and `\resizebox*{2cm}{1cm}{y}` as `\resizebox{3729359}{1864679}{y}` (the star lost); 1

## Notes

- 1908.02166 traced out of the "`\endgroup` later in the log" list: graphics/scalerel box argument at the cell's count
  (KNOWN_PERL_ERRORS #931 addendum); 80 → 0 errors. The list's other ids are other mechanisms.
