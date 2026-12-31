## Rows

v0.8.1:

  - TITLEPAGENEWCMDSLIDES — [frontmatter] a class over `slides` whose `\maketitle` `\newcommand`s `\@maketitle` still
    loses its page (0.8.0 kept it; `Warning:frontmatter:unclaimed_store`): slides.cls defines no `\@maketitle` at all,
    and its binding records nothing. Fix: a record of `slides_cls.rs` that `no_title_block_here` reads. No paper seen; 1

v0.8.2:

  - STALELETRESIDUAL — [expansion] a tab mark an old `gastex.sty`'s `\gasset` leaves in `\@let@token` still ends the
    first primed cell of `tabular`, `tabular*`, `array`, `pmatrix`, `cases`, `aligned` (4 Errors) and `tabularx` (11, the
    text after it lost) where no definer stands between, or it stands in a group, or only `\def`, `\let`, `\newtheorem`,
    `\newrobustcmd`, `\DeclareMathOperator`, `\usepackage` or `\section` does; pdflatex 0, 0.8.0 0: LaTeX's `[pos]` peek
    of these environments re-lets it. `align`, `split`, `gather`, `eqnarray`, `\matrix` and `\halign` have none and err in
    pdflatex too. Fix: a local let where the bindings read `[pos]`. No paper seen; 1

## Notes

- BEGINDOCLETTOKEN: `\begin{document}` re-lets `\@let@token` only through some packages' begin-document code.
- Dead end: letting the peeked token in the `\@star@or@long` closure sees the command being defined (`\let\amp=&
  \renewcommand\amp{\&}`: 8 Errors); row `kernel-alignment/definer_star_read_lets_nothing_over_the_command_CONTROL`.
- RAWCLASSTITLE has a further witness, 1905.02956: AEA.cls's page is now printed, with its "Your abstract here, please.",
  as with `\def\@maketitle` before.
- A class that `\newcommand`s `\@maketitle` before its `\LoadClass{article}` keeps its own page (article.cls:236
  replaces it), as with `\def` before. No paper seen.

## Closes

- STALELET — `\newcommand`, `\renewcommand`, `\providecommand`, `\DeclareRobustCommand`, `\newenvironment` and
  `\renewenvironment` leave `\@let@token` as `{` once their arguments are read (`end_declarator_read`, `sect08.rs`):
  39 papers 584 -> 0 Errors (math0410050, cs0412048). Guards: rows `kernel-alignment/stale_let_token_is_relet_by_*`.
- TITLEPAGENEWCMDRAWCLASS — `\newcommand\@maketitle` is taken in a class no binding serves (`no_title_block_here`, OD
  1631; hep-ph0503292, hep-ph0402063, hep-ph9911205). Guards: rows
  `sectioning-frontmatter/title_block_newcommand_{in_an_unbound_class,in_an_unbound_class_maketitle,over_ucthesis}`.
