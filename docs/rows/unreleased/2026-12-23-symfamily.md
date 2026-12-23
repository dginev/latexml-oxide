## Rows

v0.8.2:

  - ALPHAINFAMILY — [math] `{\fam\symsfx a\mathrm{b}\mathbf{c}}`: a math alphabet inside a family in force does not take its letters: one sans name `abc`
    (pdflatex cmss10 a, cmr10 b, cmbx10 c); no paper found; 1
  - AMSBINDINGNUMBERS — [expansion] a symbol the amssymb binding defines has no number: `\usepackage{amssymb}\number\square` is 0 + Warning
    (pdflatex 1027), and `\edef\square{\mathchar\number\square\noexpand\!}` still loops into Fatal:Timeout:Recursion; no paper found; 3

LONG_TAIL:

  - OOALIGNFORMULAROW — [alignment] an `\ooalign` row that holds only a formula of a raw `\mathchar` is dropped:
    `\ooalign{\hfil R\hfil\crcr\mathhexbox20D}` prints R without its circle (pdflatex ®); 1
  - MATHRADICALDECL — [math] `\DeclareMathRadical{\Sqrt}{symbols}{"70}{largesymbols}{"70}` defines nothing: `$\Sqrt{x}$` is an undefined-command
    Error (pdflatex 0 errors, a root; fntguide); no paper found; 1
  - LETTERSLOTOFSIGNS — [math] the slot of an ASCII letter or digit in a font of signs without a map prints that letter, silently:
    `\mathchar"0\hexnumber@\symding 34` (`{U}{pzd}`) is 4 (pdflatex ✔), `{U}{psy}` "61 is a (pdflatex α); no paper found; 1
  - UNPARSEDSPACE — [math] in a formula that does not parse, `\mathit{not\ }a` loses its space in the MathML (0802.3137 "nota"); 1
  - MDSYMBOLNAMES — [math] under mdsymbol the kernel's `\times`, `\cap`, `\pm`, `\cdot`, `\sum`, `\int`… are U+FFFD, where the
    binding's own signs would be right; no paper of 30,000 loads it; 1

## Notes

- `\mathchar` and `\fam` with a slot the msbm map gives two characters print U+FFFD: a math character is one `char`.
- A symbol font without a bold version is bold under `\boldmath` (pdflatex: medium): `\boldmath` sets the series of the whole formula.
- `\DeclareMathOperator` does not read a redefined `\operator@font` (`\mathgroup\symsfoperators`, 2403.07862, 2312.10789): the name is upright serif.

## Closes

  - AMSSYMBOLNUMBERS
  - **Letters and symbols of a package's own math fonts**: a font declared with `\DeclareSymbolFont` is a math family with a number, as in
    LaTeX, so a letter, sign, accent or delimiter set through it prints in that font. Letters of zed-csp, oz, aopmath and struktxf papers are
    italic again (row SYMFAMLETTERS), sfmath's letters are sans, and mathdesign's `\hbar` is ℏ.
