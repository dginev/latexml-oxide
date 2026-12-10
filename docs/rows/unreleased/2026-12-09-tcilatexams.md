## Rows

v0.8.2:

  - TCISHIPIFX — [binding] a paper that ships tcilatex.tex 2.5 (1108.5392) reads it after the binding, which has loaded
    amsmath, so the copy's guard (:709-718) `\endinput`s inside its `\ifx…\else` and leaves the conditional open: 1
    `Warning:unexpected` ("Attempt to end document with open … conditionals", `\ifx` started tcilatex.tex line 709) per
    such paper, where pdflatex with the copy alone warns nothing (with amsmath first it prints the same "\ifx on line
    709 was incomplete"); pre-existing, pinned by `perfect_kernel_batchtcilatexams::tcilatex_shipped_copy_keeps_section`
    (stand-in copy reading); 1
  - TCIALIGNVERB — [binding] tcilatex.tex 2.5's verbatim stand-ins for `{align}`, `{gather}`, `{multiline}`, `{alignat}`,
    `{xalignat}`, `{arrax}`, `{tabulax}` (:994-1092; "You are using the "align" environment in a style in which it is
    not defined") and its `\tag`/`\@@eqncr`/`\endequation` patches (:1098-1152) are not defined: amsmath's environments
    and `\tag`, which the binding loads, stand instead; 0

## Notes

- `\stackunder{a=1,2}{\sum}` (cond-mat0001144) is a `\mathrel` around the operator, as the file defines it, so the
  parser reads `absent sum _ (…)`: the file's markup, a math-parse matter (parked), not the binding's.
