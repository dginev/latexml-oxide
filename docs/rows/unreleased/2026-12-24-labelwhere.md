## Rows

LONG_TAIL:

  - TWOSTEPSONEFLOAT — [kernel] a label after a second number of one float prints the float's: `\refstepcounter{subfigure}
    \label{setup:a}` after the caption (1907.06904: 2 for TeX's 2a, 2b), two `\refstepcounter{figure}` in two minipages (4 for
    TeX's 5); with LABELANCHOR, whose anchors can hold the second; 1
  - LABELSCOPE — [kernel] `\@currentlabel` and the raw step's record are global here where LaTeX's are local: a step is
    forgotten after a list, an equation, a `\todo` or a numbered `\footnote` (`\refstepcounter{s}\begin{itemize}…
    \end{itemize}\section*{X}\label{a}`: no number, TeX the step's); made local, `keeping_raw_refstep` can go; with
    LABELANCHOR; 2

## Notes

- LABELANCHOR: an item's own label after a labelled step inside it (`\item\begin{exer}A\label{a}\end{exer}\label{b}`) prints
  the step's number, TeX the item's; a second step in one item after its label prints the item's.
- LABELANCHOR: math-ph0209020's 28 theorem items set `\@currentlabel` themselves (`\def\@currentlabel{\mylabel}`), so no raw
  step names them; 2407.04428's two labels after a step stand in items whose own label keeps its number.
- Seen, as before the batch: `\ref` to a label in an itemize's item or a `\list` without a counter, with no step before it,
  prints the bullet and the section ("• ‣ 2"; pdflatex "2"); post's scan takes the item's printed tag for its number.

## Closes

  - LABELWHERE — theorems over an aliased counter, starred headings and items beside a raw step, captionless floats, labels after
    a note, unnumbered theorems, with THMEXPNAME (a theorem named by a macro) and ITEMBULLET (OXIDIZED_DESIGN #813; 141 papers: 911 wrong labels before, 540 after, none newly wrong; rows
    `cross-references/raw_step_*`, `theorem_*`, `captions-floats/label_after_a_raw_step_in_a_captionless_float`)
  - THMRECOUNT (rows `cross-references/theorem_of_the_class_redeclared_by_section_restarts`)
  - SUBAPPENDIXRESET (1612.03553, 70 wrong labels to 0; `\counterwithout` after `\numberwithin` is right in both builds; rows
    `sectioning-frontmatter/subappendices_*`)
