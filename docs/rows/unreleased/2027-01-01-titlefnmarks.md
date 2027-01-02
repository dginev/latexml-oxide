## Rows

v0.8.2:

  - TITLEFNMARKSEMPTY — [frontmatter] a class whose `\maketitle` ends with `\let\thefootnote\relax` or `\def\thefootnote{}`
    (fcaa.cls: 1812.09734, no notes; dgruyter_NEW.sty: 2103.02282, 7 notes): the PDF's body notes have no mark, ours stay
    1, 2, 3. To be ruled on. Control `sectioning-frontmatter/class_maketitle_mark_that_prints_nothing_keeps_the_numbers_CONTROL.tex`; 1
  - TITLEFNMARKSHELPER — [frontmatter] a class's `\maketitle` leaves a mark that calls a helper, symbols or a switch local to it: we
    carry the mark alone, and not where it prints something else outside, so the notes keep the number of before. pdflatex (i), ours
    1: `\def\form{\roman}\renewcommand\thefootnote{(\form{footnote})}`; `†`, ours 1: `\thefootnote` tests `\@thanks`, which
    `\maketitle` leaves set. Green guard of today's state: `class_maketitle_mark_that_reads_what_is_local_is_not_carried.tex`. No paper
    known; 1
  - TITLEFNMARKSHELPERONLY — [frontmatter] a class's `\maketitle` changes a helper of an unchanged `\thefootnote`, and the body keeps
    the old mark: `\def\fnform{\arabic}\def\thefootnote{\fnform{footnote}}`, `\maketitle` ends `\def\fnform{\roman}`: pdflatex i,
    ours 1. So is a `\thempfootnote` it sets: `\renewcommand\thempfootnote{\Alph{mpfootnote}}`, pdflatex A, ours a. No paper known; 1
  - TITLEFNMARKSSECOND — [frontmatter] a second `\maketitle` of a class that keeps its fields (no `\@maketitle`, `\@title` or `\@thanks`
    after our first): a mark that tests `\@thanks` or `\@author` there takes the empty branch. Trigger:
    `class_maketitle_mark_the_papers_own_fields_decide.tex` with its `\author` given once. No paper known; 1
  - TITLEFNMARKSCOUNT — [frontmatter] a class whose `\maketitle` leaves its mark and does not reset `footnote` after the `\thanks`
    notes: pdflatex's first note of the text goes on (‡ after ∗ and †), ours starts again (*), as our `\thanks` steps no counter.
    The title-page reading has TeX's count where it prints the mark. No paper known; 1
  - ABSTRACTCOLLECTCELL — [frontmatter] an `{abstract}` that collects its body (environ) inside a table cell, or in a box its own
    begin code opens: 7 and 4 Errors and the text lost, pdflatex none; 0.8.0 alike. No paper known; 1
  - TITLEFNMARKSGATE — [frontmatter] araya.cls:163 `\@ifundefined{theabstract}{}{\abscontent}`: the vocabulary check
    (`body_vocabulary_is_defined`, `sect05.rs`) reads the branch TeX does not take, so the `\maketitle` is not replayed and
    its notes stay symbols, 4 Errors (2508.16877); 1
  - SPIEFNSYMBOL — [binding] spie.cls:205 (TeX Live) leaves `\fnsymbol` in force after `\maketitle`; `spie_cls.rs` prints 1, 2, 3.
    40 census papers, which would also get TeX's Error at a tenth note; 2

## Closes

- VCLSABSTRACT — a refused begin code that collects the environment's body costs neither the page nor the abstract: its replay
  stands in a group of its own and is undone where it does not reach its end (`replay_dropped_class_code`, `sect05.rs`).
- MAKETITLETHEFOOTNOTE — the footnote mark a class's refused `\maketitle` ends with, its
  title fields the paper's, stays in force (`keep_the_footnote_mark`, `sect05.rs`; OD 1632); left: the rows above, and a mark
  in math (row MFMATHMARK).
- TITLEFNMARKS — with MAKETITLETHEFOOTNOTE, the mark read from a run with the paper's own fields.
- NOTEMARKMATH — the same defect as NOTEMATHMARK, which stays (a class's `\maketitle` that leaves `$\fnsymbol{footnote}$` in
  force reaches it too).

## Notes

- REPLAYENDTAIL (LONG_TAIL) holds for begin codes too: one that ends in a parameterless macro (`\gdef\seen{x}\myhdr`) is refused by
  `tail_reads_ahead` and its `\gdef` lost, pdflatex runs it; all builds alike. A begin code's own run could now decide, but
  frontmatter_stores.rs asks the same function where nothing is run.
