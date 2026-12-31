## Rows

LONG_TAIL:

  - BIBITEMIDCOUNTER — a `\bibitem` steps LaTeXML's `@bibitem` through the current `\refstepcounter`
    (`RefStepCounter!("@bibitem")`, `latex_constructs/sect11.rs:812`, `bibtex.rs:3126`), so a `{thebibliography}` in a
    floatrow box raises "No counter '@bibitem' defined" (0.8.0 does not). LaTeX steps `enumiv` there: step the id
    directly and send `enumiv` through the meaning. Minimal: `\ffigbox{\begin{thebibliography}{9}\bibitem{a} A.
    \end{thebibliography}}{\caption{C}}`; no paper seen; 1
  - ENCLOSINGCOUNTERLIST — a `\list` numbered by the counter of the list around it is read as an unnumbered list
    (`\lx@trivlist@setup`, sect06.rs, against an endless id expansion), so its items never step the counter:
    `\begin{enumerate}\item one \begin{list}{\theenumi.}{\usecounter{enumi}}\item x\item y\end{list}\end{enumerate}`
    prints "0. x 0. y" where pdflatex prints "1. x 2. y" (0.8.0 alike); no paper seen; 2

  - LATEUSECOUNTER — a `\usecounter` after the setup argument, `\begin{list}{(\thebar)}{}\usecounter{bar}\item x`,
    prints "(0) x": numbering is fixed when the list starts (`\lx@trivlist@setup`, sect06.rs), TeX tests `\if@nmbrlist` at each
    `\item` ("(1) x"); 0.8.0 alike; no paper looked for; 1

## Notes

- ITEMIDCOUNTER: an enumitem itemize with `resume=` inside a floatrow box: its item ids, and the "5th item" of a
  reference's hover title, skip the numbers floatrow's measuring pass stepped (i5, i6 for 0.8.0's i3, i4). Ids stay
  unique, the page prints the same. No other id gets worse.

## Closes

- ITEMIDCOUNTER — where LaTeX's `\item` steps no counter (`\if@nmbrlist` false: itemize, description, a `\list` without
  `\usecounter`, enumitem's lists of those types), LaTeXML's step for the item's id is direct (`ref_step_item_counter`,
  `binding/counter/dialect.rs`), never through the document's `\refstepcounter`. Witnesses 1511.06435, 1810.12683,
  2111.00184, 2112.04031 ("No counter '@itemi' defined" -> 0). Its widest reach is cleveref, read raw, whose
  `\refstepcounter` keeps the last step for `\label`: `\cref@currentlabel` in such an item is now pdflatex's. Guards:
  the rows of `list-structure/unnumbered_items_in_a_floatrow_box`, `unnumbered_items_leave_crefs_label_data`,
  `unnumbered_items_are_unseen_by_a_refstepcounter_wrapper`,
  `enumitem_unnumbered_lists_are_unseen_by_a_refstepcounter_wrapper`, `enumitem_resumed_itemize_in_a_floatrow_box`.
