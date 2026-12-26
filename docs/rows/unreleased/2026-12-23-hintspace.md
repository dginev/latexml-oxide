## Closes

  - MATHTILDE (its part 1: the space is an `<mspace>`, 2210.00758, ar5iv issue 372; part 2, the `\hbox{$…$}` that keeps
    the formula from parsing, is parked math)
  - NOPLACESPACE (1808.02010, 1505.02579 = ar5iv issue 29, 2105.02156 = ar5iv issue 117)
  - UNPARSEDSPACE (0802.3137, the same mechanism)

## Rows

v0.8.2:

  - BRACEDOPORD — [math] a braced operator alone (`{\cdot}`, `{+}`) is an Ord in TeX, without an operator's spaces: mhchem's
    `\,{\cdot}\,` stands 0.392em from its neighbours where TeX has 0.167em on each side; 1
  - NEGSCRIPT — [post] a `\!` after a script takes the space of an operator beside it, no more (2605.01755 `l_i\!\Bigl(`,
    `x_i\!\!\!\!=y_i`); it belongs outside the script. One at the edge of a list is dropped too (`\!x`, `-\!x`), in
    papers of 499 first/last: a display or an aligned cell 39/28, an array's cell 22/6, prose 11/12, a script 29/7, a
    fraction 4/3, a radical 4/1, under a bar 6/3; mostly 1.67pt; 1
  - CDOTNORM — [post] `\|\cdot\|` sets the dot without space; the PDF has 0.222em on each side, as for any sign between
    two ordinary symbols (1312.0020, 2309.15953); 1

LONG_TAIL:

  - ACCENTOPSPACE — [post] an operator's name under or over an accent (`\overline{\log}x`, `\hat{\log}x`) keeps a name's thin
    space; TeX sets the accented name as an ordinary symbol, without one (2501.01865; `\overbrace` keeps it there too); 1

## Notes

  - NEGFENCE — `\left(\frac ab\right)\!c` puts the `)` in a narrowed `<mpadded>`, where it does not stretch. Not new.
  - PHANTOMSIZE — `\text{\vphantom{\Huge M}x}` prints the `x` at the phantom's size. Not new.
  - PHANTOMINTEXT — a phantom inside `\text` of a formula is its box (2003.02320, 2004.03535, 1506.07222, 2203.05593). Cured here.
  - PRESCRIPTSIGN — `\frac{{}_5\times b}{c}`, `({}_5\otimes S)`: no space beside the sign, TeX 0.222em. No paper met of 185.
