## Rows

v0.8.2:

  - ANCHORRESIDUE — [kernel] own steps still without their number: in a proof's title or a theorem's note
    (`\begin{proof}[Proof of \refstepcounter{r}\ther\label{a}]`), a second hand-made caption in one float, item text after a
    step in the item's brackets, a second step in a picture outside its text, a TikZ node of plain words;
    `\noalign{\label{b}}` makes an empty table row; an empty picture with a label states a text size; 2
  - LABELLASTSTEP — [kernel] a label where no element took the last step gets no or another number than TeX's
    `\@currentlabel`: after `\section*` in a numbered document, after `\item[…]` in a description, after the
    bibliography (empty; TeX the last step's), before `\caption` (ours the figure's, TeX the section's); a step inside
    `\savebox`, or in a `\caption` with a short form, puts later numbers off; 2

## Notes

- LABELANCHOR: 204 changed papers beside pdflatex's `.aux`: of 19,917 labels 3,507 were wrong, 1,999 are; worse by one label
  each 2107.02579 and 2105.04240, whose theorem numbers run behind TeX's before the batch too (JMLRTHM).
- CREFDIEUDONNE: its ten references print their node's number now ("(1*5), (1*6), (1*7) and (1*8)"; pdflatex "(1*5)
  through (1*8)"); the missing spaces of its second half are open.

## Closes

  - LABELANCHOR (v0.8.1)
  - ZCRAWSTEP (v0.8.1)
  - LABELSCOPE (v0.8.2) — `\@currentlabel` and the step's record are local to their group
  - TWOSTEPSONEFLOAT (LONG_TAIL) — but for two captions made by hand (ANCHORRESIDUE)
