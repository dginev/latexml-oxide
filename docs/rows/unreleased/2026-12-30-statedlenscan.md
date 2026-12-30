## Rows

v0.8.2:

  - STATEDLENREPLAY — [figures] a stated length that holds a measured text under or beside an operator on lengths
    (calc's `\maxof`, `\minof`, `\ratio`) is not evaluated at the class's real geometry: the text's part is not additive
    there, so the float's rows fall back to the line before the panel rule and its box is no line box. Minimal inputs,
    with `[margin=1in]{geometry}`: three `width=.3\linewidth` images with `\hspace{\maxof{\widthof{xx}}{.1\linewidth}}`
    or `\hspace{\widthof{xx}*\ratio{\linewidth}{100pt}}` between (no panel widths); with `[margin=2in]`:
    `\makebox[\maxof{\widthof{x}}{\linewidth}][c]{…two sub-floats…}` then a small one (three in a row for pdflatex's
    two and one). Two more shapes take the same cure: a measured text that itself reads the line
    (`\makebox[\widthof{\rule{.97\linewidth}{1pt}}]` under `[margin=2in]`: a break before the small panel that pdflatex
    does not set), and a rest whose line-relative part changes after the first reading
    (`\hspace{\widthof{xx}+.02\linewidth*\value{cc}}` then `\setcounter{cc}{5}` in the float). Keeping each text's
    measured value at its first reading would make them exact; 1
  - FLOATROWTEXTBOX — [figures] in a figure, an image, then `\makebox[\widthof{…}][c]{--}`, then an image give
    `panelcols="1"` and a break where pdflatex sets one line; and a 10pt absolute image among `.3\linewidth` panels
    gives three columns where pdflatex breaks. Both as before this batch; 1
  - STATEDLENFIRSTREAD — [figures] a length that holds a measured text is evaluated at its first reading a different
    number of times than TeX does: `\parbox` twice for once, `minipage` and `\includegraphics[width=]` once for twice
    (a counter stepped in the text shows it; outside floats too). As before this batch; 1
  - OPENALIGN3 — [alignments] 1709.02346, 2512.04755, 2304.12827 end with an alignment still open after Errors of their
    own, outside any float and with no `\widthof`: unstudied, not this mechanism; 3

## Notes

- STATEDLENSCAN. TeX reads a stated length once (latex.ltx:16099-16102 `\@imakebox`; calc.sty:124-137 typesets the
  text of `\widthof` once, in a box it discards; Perl never reads a width again). The panel rule's second reading
  (`evaluate_stated_length`, `latex_constructs/mod.rs`) now scans the expression only (`stated_length_reads`): a brace
  group is passed over as written, an operator's lengths (`\maxof`, `\minof`, `\ratio`) are entered, and a text an
  operator measures (`\widthof`, `\heightof`, `\depthof`, `\totalheightof`) is neither expanded nor typeset: the length
  is `Unevaluable::Text`. calc's binding declares both kinds (`gullet::set_length_operators`); the engine names no
  package's command. The reading puts back the alignment's brace count and the open conditionals
  (`mark_align_group_count`, `StomachMark`); a scan that fails evaluates nothing. A wrap float whose width is a text's
  still states one (`own_width_stated`).
- What stands for a length that is not evaluated again: a text's natural width is no line's, so for a text ALONE (also
  a register alone that a `\setlength` measured one into) the width the glue or box was given is its width at both
  geometries (`Unevaluable::Text`); for a text and more (`\widthof{xx}+.1\linewidth`, `Unevaluable::TextAnd`) the scan
  keeps the expression with each text at 0pt, and the width on the real line is (given − that rest on our line) + the
  rest on the real one. Exact for sums, differences, parentheses and multiples by a number or `\real`; not under
  `\maxof`/`\minof` or with a `\ratio` (row STATEDLENREPLAY). `note_line_box` judges by the same two values.
- Before: the scan x-expanded the text without running it. xparse's argument grabber left the brace count above 0,
  so the cell's `\\` was a line break and, in a `p{}` or `X` cell, everything to `\end{document}` was dropped with a
  Warning only (2108.01744, 2501.05340); macros that end only when executed looped (1707.05350: the shipped mhchem's
  `\futurelet` loop; 2607.20734: acl.sty's `\def\scriptsize{\@setsize…}`; 1410.6759 ended after about 168 s with
  `Fatal:Document:Malformed`, no root element, not a time-limit Fatal); and the text was typeset twice more, its
  counters stepped three times.
- Guards (`guard_rows`, `captions-floats/`): `a_width_of_text_in_a_cell_is_read_once.tex`,
  `a_width_of_a_number_in_a_tabularx_cell_keeps_the_paper.tex`, `a_width_of_text_in_a_paragraph_cell_keeps_the_paper.tex`,
  `a_width_of_text_in_a_tabularx_cell_keeps_the_paper.tex`, `a_framebox_width_of_text_in_a_cell_is_read_once.tex`,
  `a_width_of_text_in_an_array_cell_is_read_once.tex`, `a_width_of_text_steps_its_counter_once.tex`,
  `a_width_of_text_its_macros_must_run_is_not_expanded.tex`, `a_width_of_text_with_a_size_macro_is_not_expanded.tex`,
  `a_width_of_text_under_an_operator_a_macro_or_a_sum_is_read_once.tex`, `a_wrap_floats_width_of_text_is_read_once.tex`,
  `a_makebox_as_wide_as_a_text_wider_than_the_line_leaves_no_room.tex` (no-regression: the rule's text arm);
  what stands for the length: `a_glue_as_wide_as_a_text_keeps_the_floats_panel_widths.tex`,
  `a_glue_register_set_to_a_texts_width_keeps_the_floats_panel_widths.tex`,
  `boxes_as_wide_as_a_text_keep_the_floats_rows.tex`,
  `a_glue_of_a_texts_width_and_a_part_of_the_line_scales_its_part.tex`,
  `a_makebox_of_a_texts_width_and_a_part_of_the_line_is_judged_on_the_real_line.tex`,
  `a_box_of_a_texts_width_and_a_part_of_the_line_through_a_frame_a_register_or_an_operator.tex`.
- The two loop repros end on the base binary after 7 s and 1.7 s with an open-conditional Warning (0.1 s after); the
  papers repeat them many times.
- Cured with it: the silent loss of the text after a `\makebox[\widthof{…}]` in a float's table cell (a regression of
  the panel rule's line boxes), and three papers' Fatals or loops in a measured text (1410.6759, 1707.05350, 2607.20734).
