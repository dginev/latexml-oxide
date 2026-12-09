## Rows

v0.8.1:

  - EQALIGNTWOREFS — [binding] equations.sty's `{eqaligntwo}` (raw `\halign` in one equation) puts every row's `\label` on that
    equation with no number: `\ref` prints nothing where pdflatex prints "1, 2"; the EQALIGNNO eqnarray build over four
    columns is the likely fix (binding numbering); 1

v0.8.2:

  - EQNOPTARG — [binding] equations.sty's `\begin{equation}[$G$]` (header item 8): 2 Errors, "[G]" kept in the formula;
    pdflatex errs too in a 2025 compat run, no oracle (binding argument reading); 1
  - YESNUMLABEL — [xref] (pre-existing; now also `{eqalignno*}`) `\yesnumber[x]\label{k}` makes `\ref{k}` print `x`,
    where equations.sty's `\@yesnumber` sets `\theequation` only inside `\make@eqnnum` and `\@currentlabel` keeps the
    counter: `\begin{eqnarray*} a&=&b\\ c&=&d \yesnumber[**]\label{s}\\ e&=&f \yesnumber\label{t}\end{eqnarray*}`
    `\ref{s}, \ref{t}`: pdflatex "1, 1", ours "**, 1" (`\lx@equation@settag` hands the label the hard tag); 1

## Notes

- EQALIGNNO shares the kernel eqnarray's shapes: an empty `{eqalignno}` and a trailing `\\` row print a lone number in
  pdflatex and none here; a third `&` errs "Too many columns in eqnarray environment" (pdflatex "Extra alignment tab").
- LONG_TAIL SALVCONTRIBUNREAD is moot: equations_sty.rs no longer unreads `\@finish@alignment`.
