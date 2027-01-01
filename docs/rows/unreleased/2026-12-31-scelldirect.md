## Rows

v0.8.2:

  - SIRANGEPHRASE — siunitx sets `range-open-phrase` as it comes (siunitx.sty:4670-4678); our layer expands it first
    (`\__siunitx_compound_print_boundary:n`, `siunitx_sty/version3/compounds.rs`), so a macro in it that assigns is an Error
    and a star macro a Fatal without a page (pdflatex 0 errors; 0.8.0 has no Error but drops the phrase):
    `package-bindings/siunitx_range_open_phrase_runs_as_it_comes.tex`. No paper seen. Batch KNOWNCAUSEB cures it: close with it; 1
  - TBLRCENTERING — [tables] `\centering`, `\raggedright` and their like in the last column of a `{tblr}` swallow the row's end
    without an Error: `\begin{tblr}{ll}Ka & \centering ab \\ Kb & cd \\ \end{tblr}` is one row, pdflatex two (tabularray cuts
    the rows before a cell runs, so a cell cannot change the `\\`). 0.8.0 the same. 51 of 35,942 papers use `{tblr}`; 1

LONG_TAIL:

  - STARINEXPANSION — a command that tests for a star (`\@ifstar`, `\futurelet`) inside `\num`, `\unit`, a `\bibitem` label, or
    `\MakeUppercase` under siunitx or after another use, loops and the page is lost; TeX stops as well (no PDF), 0.8.0 gave the
    page: `package-bindings/star_command_read_by_expansion_keeps_the_page.tex`. No paper seen; 2
  - SIINTEGERPART — a colour or a key set before the decimal marker of an unparsed `S` cell ends at the marker in the PDF
    (`\color{red}4.5`: only the 4 is red), ours goes on to the cell's end:
    `package-bindings/siunitx_unparsed_cell_integer_part_settings_outlive_the_marker.tex`. A group of its own inside the
    formula would end them too, but not where the author's `$` closes the formula (`$2.14$`, valid). No paper seen. Beside
    it: `\centering 15 \\` without a marker merges the next row (pdflatex: 101 errors, no PDF); 2
  - SIANGPRODUCT — `number-angle-product` prints nothing in `\ang` (pdflatex `1.5q°` for `q`; ours and 0.8.0 `1.5°`):
    `package-bindings/siunitx_ang_number_angle_product.tex`. No paper seen; 1

## Notes

- A parsed `S` cell (`parse-numbers = true`, the default) is still read by expansion, as siunitx does: an unbraced `\makecell`,
  `\thead` or star macro in it fails in pdflatex too.
