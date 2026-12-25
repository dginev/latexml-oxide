## Rows

v0.8.2:

  - SUBEQAUTHOR — [binding] a document's `{subequations}` rewritten with counters keeps our numbers, `1a` for its `1A` (1506.03731, 1304.5202,
    2504.20273; red file `attack_subequations_pair_of_the_author.tex`). Ours makes no markup of its own there, so it could run amsmath's
    counter macros (amsmath.sty:1312-1326) and leave `\theequation` to the document; 1
  - BAREFORMSUB — [binding] `gather`, `flalign`, `alignat`, `multline` have no lock and no `\begin{X}` of their own: a document's
    `\def\gather{…}` as a word takes the environment along. `def_macro_environment` covers them; 1
  - ENVHOOKORDER — [engine] the text of `\AtBeginEnvironment{equation}` comes after that of `\pretocmd\equation`; pdflatex prints the hook's first
    (`\AtBeginEnvironment{equation}{\hbox{EQ.}}\pretocmd{\equation}{Ee.}{}{}`); 1
  - HOOKORIGIN — [engine] a document's `\AtBeginDocument{\renewcommand{\text}…}` is refused as a style's hook code is; pdflatex runs it.
    Record who added each hook's code; 1
  - LISTINLIST — [binding] a document's list that runs another list of ours keeps our label: with
    `\renewenvironment{itemize}{\begin{enumerate}}{\end{enumerate}}` we print "• a" for "1. a"; a style's `\let` beside a saved copy too; 2
  - DISPLAYBYBRACKET — [binding] `\renewenvironment{equation}{\[}{\]}` prints a number that TeX does not; around a `{note}`, 2 Errors
    (no paper found in 6,000); 1
  - LETRAWEQNARRAY — [binding] a class's `\let\eqnarray` to `\halign` code of its own (ltxutil.sty:407) gives 2 Errors and a table (no
    paper runs it); 1
  - BBLIFEXISTS — [bibliography] `\InputIfFileExists{\jobname.bbl}` in a document's macro prints no list where only the `.bib` is there; 1

## Closes

  - EQUATIONLOCK (2026-12-22-diagnosed-batches), ALG2EKW (2026-12-23-loopone): AUTHORLOCK. CHAPTERLOCK stays: sectioning was not in the ruling.
  - LOCKEDENVADD (2026-12-23-loopeng) in part: `\equation`, `\itemize` and `\enditemize` run. Left: `\preto\tabular` (2508.00264), and the `[q]` of a
    `\renewenvironment{itemize}[1][]{…}` written with `\list`, printed as text.
