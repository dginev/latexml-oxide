## Rows

v0.8.1:

  - TITLEPAGENEWCMDSLIDES — [frontmatter] a class over `slides` whose `\maketitle` `\newcommand`s `\@maketitle` still
    loses its page (0.8.0 kept it; `Warning:frontmatter:unclaimed_store`): slides.cls defines no `\@maketitle` at all,
    and its binding records nothing. Fix: a record of `slides_cls.rs` that `no_title_block_here` reads. No paper seen; 1

  - STALELETTESTOPT — [expansion] a user macro with an optional argument leaves `\@let@token` stale: a tab mark a list
    peeked before `\newcommand\BM[1][]` … `\BM` `\begin{align} a'` ends the cell (2 Errors; pdflatex 0, 0.8.0 0), as LaTeX's
    `\@testopt` re-lets it. Witness 1611.08231 (4 Errors; 0 with `\@testopt` written out). Fix: let the peeked token where a
    `Parameter::testopt` is read (`expandable.rs`), only where the meaning changes; opt-in, so nothing that peeks nothing in
    LaTeX (`\ref`, `\title`, natbib) is touched, which is where LETPEEK's rule for every reader failed; 1
  - STALELETRESIDUAL — [expansion] the same before the first primed cell of `tabular`, `tabular*`, `array`, `pmatrix`,
    `cases`, `aligned` (4 Errors) and `tabularx` (11, the text after it lost), whose `[pos]` peek re-lets in LaTeX, where no
    definer stands between or it stands in a group; pdflatex 0, 0.8.0 0. No paper seen. Fix: the same declaration on the
    `[pos]` parameter; 1

v0.8.2:

  - STALELETCOMMANDS — [expansion] the same before `align` with a prime where one kernel command that peeks stands
    between: `\section`, `\section*`, `\cite`, `\footnote`, `\item`, `\\` in text, `\emph`, `\textbf`, `\hspace*`,
    `\vspace`, a theorem with `[n]` (pdflatex 0, ours 2 Errors each). No paper seen. Fix: declare each after
    `\meaning\@let@token` in pdflatex; never `\ref`, `\title`, `\textcolor`, natbib, cleveref, which peek nothing. With no
    peek between, `align`, `split`, `gather`, `eqnarray`, `\matrix` and `\halign` err in pdflatex too; 1

## Notes

- BEGINDOCLETTOKEN: `\begin{document}` re-lets `\@let@token` only through some packages' begin-document code.
- Dead end: letting the peeked token in the `\@star@or@long` closure sees the command being defined (`\let\amp=&
  \renewcommand\amp{\&}`: 8 Errors); row `kernel-alignment/definer_star_read_lets_nothing_over_the_command_CONTROL`.
- RAWCLASSTITLE has a further witness, 1905.02956: AEA.cls's page is now printed, with its "Your abstract here, please.",
  as with `\def\@maketitle` before.
- A class that `\newcommand`s `\@maketitle` before its `\LoadClass{article}` keeps its own page (article.cls:236
  replaces it), as with `\def` before. No paper seen.
- TITLEPAGEDEPOSITNOTRUN: also a raw class whose `\maketitle` does not run its `\@maketitle`; its words are printed, with
  `\def` before and now with `\newcommand`.
- TITLEPAGEIFUNDEFINED: also in a class no binding serves: `\@ifundefined{@maketitle}{\newcommand…}{}` loses the class's
  line, as before.

## Closes

- STALELET — `\newcommand`, `\renewcommand`, `\providecommand`, `\DeclareRobustCommand`, `\newenvironment` and
  `\renewenvironment` leave `\@let@token` as `{`, or `[` with a default, once their arguments are read
  (`end_declarator_read`, `sect08.rs`): 39 papers 584 -> 0 Errors (math0410050, cs0412048). Guards: rows
  `kernel-alignment/stale_let_token_is_relet_by_*`, `definer_with_a_default_leaves_a_bracket_peeked`.
- TITLEPAGENEWCMDRAWCLASS — `\newcommand\@maketitle` is taken in a class no binding serves (`no_title_block_here`, OD
  1631; hep-ph0503292, hep-ph0402063, hep-ph9911205). Guards: rows
  `sectioning-frontmatter/title_block_newcommand_{in_an_unbound_class,in_an_unbound_class_maketitle,over_ucthesis}`.
