## Rows

v0.8.2:

  - SIRANGEPHRASE — siunitx sets `range-open-phrase` as it comes (siunitx.sty:4670-4678); our layer expands it first
    (`\__siunitx_compound_print_boundary:n`, `siunitx_sty/version3/compounds.rs`), so a star macro in it is a Fatal and no
    page (pdflatex 0 errors, 0.8.0 too): `package-bindings/siunitx_range_open_phrase_runs_as_it_comes.tex`. No paper seen; 1

LONG_TAIL:

  - STARINEXPANSION — a command that tests for a star (`\@ifstar`, `\futurelet`) inside `\num`, `\unit`, a `\bibitem` label, or
    `\MakeUppercase` under siunitx or after another use, loops and the page is lost; TeX stops as well (no PDF), 0.8.0 gave the
    page: `package-bindings/star_command_read_by_expansion_keeps_the_page.tex`. No paper seen; 2

## Notes

- A parsed `S` cell (`parse-numbers = true`, the default) is still read by expansion, as siunitx does: an unbraced `\makecell`,
  `\thead` or star macro in it fails in pdflatex too.
