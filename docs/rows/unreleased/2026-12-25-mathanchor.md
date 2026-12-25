## Closes

  - MATHHYPERSELF (`\hypertarget` in a formula keeps its name on the page, links reach it: 2109.03678, 2211.14645)

## Notes

  - With no MathML on the page (`--nopmml --mathtex`) a link to a target in a formula is `href="#A1"` with no such id.
  - A target named as one of our own ids (`\hypertarget{S1.E1}`, `{bib}`) is renamed; its link reaches our element.
