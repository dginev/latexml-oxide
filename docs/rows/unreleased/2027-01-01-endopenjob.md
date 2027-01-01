## Rows

v0.8.1:

  - TABULARNOTCLOSED — [alignment] 2302.00761 (Fatal, the cap): every later table nests in the first. Smallest input:
    `{\usepackage{xcolor}}` in the preamble and any `tabular` (9 Errors, Perl and 0.8.0 8, pdflatex 9 `!` and the table right).
    xcolor's commands die with the group, its hooks on the table are global (KNOWN_PERL_ERRORS 614): the undefined
    `\@tabular@row@after` opens a row after the last `\\`. pdflatex makes no page of the paper, 0.8.0 kept 14 words, main about
    15,800; 0 of 44 candidate papers show the fault. Cure: `content.rs` `add_to_macro_scope` local inside a preamble group; 2

v0.8.2:

  - STOPINNERMODE — [engine] (the row's text stays; to add) `\ifinner` in a raw `\list` of the page is true, in TeX false. The list
    cannot take the sign of its place alone: a `{minipage}` or a float in it would lose the sign it has from the list today, and a
    `\stop` there its text. Both frames need a sign of their own first. Repro `expansion-primitives/ifinner_in_every_list_red.tex`.
    So do `{framed}`, `{mdframed}` and `\twocolumn[…]`: a raw `\list` in one with `\stop` in it ends the job and loses the text
    after it, where TeX refuses. Repro `expansion-primitives/stop_in_a_framed_list_red.tex`; no paper in 563 with `\stop`.
  - STOPINARG — [engine] the document's end inside the argument of `\emph`, `\underline` or `\href` gives one false Error
    ("Attempt to close a group that switched to mode internal_vertical"); the words are right. `\end{document}` on every
    build, `\stop` since ENDOPENJOB. Synthetic; 1
  - STOPINPACKAGE — [engine] `\stop` or `\@@end` in a `.sty` or `.cls` does not end the job, on every build. Synthetic; 1
  - AUTHORSTOP — [frontmatter] `\author{A \stop B}` loses the body with 3 Errors; TeX refuses the `\stop` in the box of
    `\maketitle` and goes on, as 0.8.0 did. Synthetic; 1

## Notes

- `\stop` in a formula or an `\mbox` with a list open: the job ends with TeX's Error, but the list keeps the sections after it.
- `\section{C\stop}`, with a list open or not, warns twice of the open groups: the title is digested twice. The page is right.

## Closes

- OWNENDDOCUMENTOPEN — `\@@end` runs the document's end (`sect13.rs` `end_the_job`). Witness cond-mat0606771. Guards: the rows of
  `expansion-primitives/own_enddocument_*` and `stop_*`.
- STOPINABSTRACT — wider than its row: a closed abstract was lost too. Guards: the rows of
  `expansion-primitives/stop_in_an_open_abstract`, `stop_keeps_a_closed_abstract`, `own_enddocument_ends_a_bare_abstract`.
