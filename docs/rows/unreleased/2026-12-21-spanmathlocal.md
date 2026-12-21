## Notes

  - SPANMATHCOLGROUP: a `\def` in a template (non-`\omit`) math `array` column survives a `\span`: `x & \def\x{B}a\span [\x]`, pdflatex "[A]" (the `$` group), ours "[B]" (base, Perl alike).
  - SPANPASTROW: `\omit a\span\omit b` past the last column of an `array`: TeX turns the `\span` into `\cr` (b starts a row); ours keeps b in a fallback column, 1 Error (base alike).

## Closes

  - SPANMATHLOCAL
