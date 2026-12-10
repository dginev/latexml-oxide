## Rows

Closed: RC_ENVTRACK M4 (`agent_reports/RC_ENVTRACK_2026-12-10.md`; subfiles' group, OD #1288, guards
`perfect_kernel_batchsubfilegroup`). Residuals, each found by this batch's probes (pdflatex-checked) and the same on main
unless said; none has a corpus witness yet, so LONG_TAIL by the row-inflow rule (SYNC_STATUS.md:115, DG 2026-12-09):

LONG_TAIL:

  - SUBFILEBRACEEND — [kernel] a subfile that leaves a `{` open (`Before {\bfseries bold text not closed.`): TeX's
    `\endgroup` meets the brace group, "Missing } inserted" closes it and then the subfile's group, so the bold ends with
    the subfile; ours errs once ("Attempt to close non-boxing group", stomach.rs), as pdflatex's one `!`, but closes
    neither, so the bold runs to the end of the document (on main: no error, the same bold). Fix shape: the
    `\endgroup`-meets-`{` recovery of tex.web §1069 `off_save` (insert the `}`, re-read the `\endgroup`); 2
  - SUBFILESTYPATHS — [binding] subfiles.sty:141-157 redefines `\bibliography` and (with graphics) `\graphicspath` to
    put each name through `\subfix`, so a subfile's `\bibliography{refs}` finds `sections/refs.bib`; the binding binds
    `\subfix` but not the two redefinitions; 1
  - SUBFILEENVDOC — [binding] a subfile with its own `\begin{document}` that leaves an environment open
    (`\begin{itemize}\item x` before its `\end{document}`): pdflatex stops with a Fatal (subfiles.sty's restored `\end`
    is undone by the `\endgroup` that ends the list, so the main `\end{document}` is an `\endinput`: "job aborted, no
    legal \end found"); ours 1 Error ("Attempt to close a group that switched to mode internal_vertical" at
    `\subfile`'s `\endgroup`), 0 on main. Not always invalid: nested in a body-only subfile (outer `\subfile{inner}`,
    inner = `\documentclass[../t.tex]{subfiles}\begin{document}\begin{itemize}\item Inner point.\end{document}`, writer
    probe p42) pdflatex gives 0 `!` and prints "Inner point."; ours 2 Errors / 1 Warning (main 0 E / 1 W), and "Inner
    point." is lost on main and here. Fix shape: the fake `\end{document}` leaves an open environment to the `\endgroup`,
    as TeX's `\endinput` does. Synthetic; 2
  - SUBFILEQUOTEMARGIN — [kernel] a subfile inside `quote` that leaves an `itemize` open (writer probe p12): TeX's
    `\endgroup` ends the list's group, `\@currenvir` stays `quote` and the caller's "Closing text." is set at the quote's
    margin (pdflatex 1 `!`, bbox x=158.675 as the list text); ours ends the list, then closes `<quote>` at `\end{quote}`
    with "Closing text." after it (main kept it in the item; 0 E / 1 W, no words lost); 1
  - SUBFILEINPREAMBLE — [binding] a `\subfile` in the main preamble whose subfile has its own `\begin{document}` …
    `\end{document}` (`\subfile{sections/a}` before `\begin{document}`; review q2) empties the document: ours
    `<document/>`, pdflatex "Main: XCMDTEXT." (subfiles.sty skips the subfile's preamble and its `\end{document}` is an
    `\endinput`). The fake `\begin{document}`/`\end{document}` are armed only at the main `\begin{document}`
    (`\lx@subfiles@setup`), so the subfile's run the real ones; same on main; 2
  - STANDALONEHOOKS — [binding] standalone with `subpreambles=true` and a sub-file preamble that first loads glossaries,
    nomencl and endfloat (review q9): 11 Errors (`\@gls@doautomake`, `\processdelayedfloats`, …) and 1 Warning on main
    and here, pdflatex 0: the subfile bracket (#65) ends the packages' macros while their `\AtEndDocument` code and
    loaded flags stay. The subfiles fix (the sub-preamble outside the group) does not apply: standalone's bracket is its
    own; 2
  - APPXCHAPTERITEM — [kernel] a book `\chapter` after `\appendix` inside a list item (review probe
    `sect/s5_book_chapter_item.tex`): 2 Errors, "`<ltx:chapter>` isn't allowed in `<ltx:item>`" and the same for
    `<ltx:appendix>` (main and here), where the `\section` case is a section of class `ltx_appendix` (#1288,
    sect04.rs); pdflatex 0 `!`; 1
  - SUBFILEPREDEF — [binding] what a subfile defines before its own `\documentclass` (`\providecommand{\subLocal}{…}`)
    is carried over the group's close for its preamble and outlives the subfile (`\ifdefined\subLocal` after it:
    defined; pdflatex: undefined, the definition ending with `\subfiles@subfile`'s group); same on main. The carry
    (`top_frame_new_meanings`) moves definitions only: a catcode change or register assignment before the subfile's
    `\documentclass` (`\makeatletter` there, then a preamble `\def\a@b{}`) is undone before its preamble runs, where main
    kept it (suspected, unprobed). Settles with SUBFILESPREAMBLE; 1
