## Rows

v0.8.2:

  - LSTWRITEFILE — [binding] listings' `writefile` aspect (`\lst@RequireAspects{writefile}`,
    `\lst@BeginAlsoWriteFile`, `\lst@EndWriteFile`) is not bound: siunitx's own manual, whose examples are written out
    and read back, stops at the first one (582 words); 2

LONG_TAIL:

  - SIXTIGHT — [binding] `tight-spacing` sets no closer `×` and `±` (named by 21 of 1,872 siunitx papers); 1
  - SIXPOWERTWICE — [binding] `\abs{\num{-3.2e4}}` prints its power a second time, after the bar; 1

## Notes

- SIUMANUAL: the 151 examples of siunitx's manual, one to a page, print LuaLaTeX's text; what still differs is a radical
  or a strike that MathML draws. 60 papers used in no earlier test and 85 chosen by shape were read beside their PDFs.
- Left as they are: a section title's digits are not bold (our titles state no font); a comparator without a number
  before it (`<10`) is spaced as a relation; a letter in an option's `$…$` takes the number's font, TeX's math italic.
- Also left: `\boldsymbol{\num{3.2}}` prints bold (PDF medium); a unit's `\text{foo}` stays medium under `detect-all` in
  bold; `range-phrase=-` in a formula prints a hyphen (TeX a spaced minus).
