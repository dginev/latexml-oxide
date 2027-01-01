## Rows

v0.8.2:

  - ALIGNEDNOTEROW — [math] a note in a later row of an `{aligned}` that is alone in its display is printed by the first:
    `rearrange_lone_ams_aligned` (`amsmath_sty.rs`) leaves every note before the rows of the group it makes, so the row
    is not in the XML. 2502.11323 (row 4 of 4). The like for a middle row of three or more joined `{eqnarray}` rows,
    printed by the last. Repro `cross-references/display_note_of_a_later_row`; 1
  - EQNROWINK (corrects the row) — not `equationgroup_join_rows`: the cells are already empty when it runs. Also lost: a row
    holding only `\footnotemark`, with its number. Same repro; 1
  - SUBEQGROUPTAG (widens the row) — also with one `{equation}` under `\notag`, `\nonumber` or `\tag*{}` (28 cells of
    the display grid; 6 papers, mostly with `{equation*}`); Perl too; 1
  - EQNOLABEL — [xref] `$$ a=b \eqno(7)\label{h} $$`: `\ref{h}` prints "(7)", pdflatex the section's number, as `\eqno` sets
    no `\@currentlabel`. `\lx@eqno` (`tex_math.rs`) gives the display tags, which the reference reads; Perl too. 20 cells;
    hep-th0012173, hep-th9804008. Needs a ruling: ours is kinder to the reader; 1
  - QEDEMPHEQ — [binding] `\qedhere` in `{empheq}`: in `{empheq}{align}` our number stays beside the QED, where TeX
    replaces it (`\@currenvir` is `empheq` there), and the page shows a QED where TeX loses it (also in `{split}`).
    57 cells; 10 papers load empheq and use `\qedhere`, none found wrong; 1
  - INTERTEXTLABELERR — [xref] a labelled `{equation*}` in an `\intertext`, a labelled row after it and a labelled `{align}` after
    that: a false "Multiple \label's" Error, pdflatex none; with `{displaymath}` there too now. No paper seen; 1

LONG_TAIL:

  - JATSFORKNOTE — [post] `LaTeXML-jats.xsl` drops the notes of an equation with two or more `MathFork`s, and a note in a
    cell of the display; 1
  - DOLLARINDISPLAYMATH — `$$ … $$` in a `{displaymath}`'s text under amsmath: 1 Error, pdflatex none; as before the batch. Input: `\begin{displaymath} a=1 $$ M $$ b=2 \end{displaymath}`; 1

## Notes

- Notes of a display: LaTeXML floats a note out of the formula to its equation (OXIDIZED_DESIGN_DIVERGENCES 272), so a group
  can hold one beside its rows; the page prints it by the row before it, else by the group's first (`f:note-row`).
- A first `key()` in a stylesheet builds every key of the sheet. Any note on a page already does (`LaTeXML-meta-xhtml.xsl:106`:
  +2.6 % instructions on a page of 3,000 displays, before the batch too), so `f:row-notes` spares only the pages without one.
  Without a key the cost is the same, and quadratic in the notes.
