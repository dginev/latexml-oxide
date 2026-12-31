## Rows

v0.8.2:

  - STALELETRESIDUAL — [expansion] a tab mark an old `gastex.sty`'s `\gasset` leaves in `\@let@token` still ends the
    first primed cell where no definer stands between it and the table, or only a `\newtheorem`, `\usepackage` or
    `\section` (3 to 5 Errors each, pdflatex 0, 0.8.0 0): LaTeX's own forms of these and `\begin{tabular}` peek too
    (latex.ltx:18706-18712). No paper seen; 1

## Notes

- BEGINDOCLETTOKEN: `\begin{document}` re-lets `\@let@token` only through some packages' begin-document code.
- Dead end: letting the peeked token in the `\@star@or@long` closure sees the command being defined (`\let\amp=&
  \renewcommand\amp{\&}`: 8 Errors); row `kernel-alignment/definer_star_read_lets_nothing_over_the_command_CONTROL`.

## Closes

- STALELET — `\newcommand`, `\renewcommand`, `\providecommand`, `\DeclareRobustCommand`, `\newenvironment` and
  `\renewenvironment` leave `\@let@token` as `{` once their arguments are read (`end_declarator_read`, `sect08.rs`):
  39 papers 584 -> 0 Errors (math0410050, cs0412048). Guards: rows `kernel-alignment/stale_let_token_is_relet_by_*`.
