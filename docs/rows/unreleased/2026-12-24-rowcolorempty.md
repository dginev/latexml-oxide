## Rows

v0.8.2:

  - MATHROWLEAK — [tables] a `\rowcolor` in an array, or after a table's last `\\`, is never cleared: the text of the
    next rows and of the next table's first row takes it (2110.06084 green column heads, 2410.08415 grey behind the
    symbols; Perl alike). colortbl clears it at every row's end (colortbl.sty:118); 1

## Notes

  - ROWCOLOREMPTY is cured (KNOWN_PERL_ERRORS #1654): 177 of 562 papers that colour cells or rows gain colours.
  - THINROW: `\\[-6pt]` writes `padding-bottom:-6.0pt`, which CSS refuses, so a thin separator row is a full line
    high; in an array too (2410.08415).
  - COVEREDCELLCOLOR: `\cellcolor` in a cell a `\multirow` covers paints half of the span in TeX; we leave it out.
  - TBLRCOLOR: tabularray's `\SetRow`, `\SetCell{bg=…}`, `row{2}={…}` and `column{1}={…}` paint nothing.
  - CODEBEFORE: nicematrix's `\CodeBefore\rowcolor{…}{2}` paints nothing.
  - ONECOLSTRIPE: under `\rowcolors` a blank line of a one-column table is dropped, where TeX paints its stripe.
