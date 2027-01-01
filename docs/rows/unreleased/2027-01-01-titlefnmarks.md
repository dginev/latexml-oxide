## Rows

v0.8.2:

  - TITLEFNMARKSEMPTY — [frontmatter] a class whose `\maketitle` ends with `\let\thefootnote\relax` or `\def\thefootnote{}`
    (fcaa.cls: 1812.09734, no notes; dgruyter_NEW.sty: 2103.02282, 7 notes): the PDF's body notes have no mark, ours stay
    1, 2, 3. To be ruled on. Control `sectioning-frontmatter/class_maketitle_mark_that_prints_nothing_keeps_the_numbers_CONTROL.tex`; 1
  - TITLEFNMARKSFIELDDEP — [frontmatter] a class's `\maketitle` that restores `\thefootnote` only where a title field is not
    empty: our replay reads the fields empty, sees no change and keeps the old mark (the other direction is cured). Minimal
    input: `\ifx\@author\@empty\else\renewcommand\thefootnote{\roman{footnote}}\fi` as its last line (also under
    `\ifx\@thanks\@empty`). None of 1,468 classes; 1
  - TITLEFNMARKSGATE — [frontmatter] araya.cls:163 `\@ifundefined{theabstract}{}{\abscontent}`: the vocabulary check
    (`body_vocabulary_is_defined`, `sect05.rs`) reads the branch TeX does not take, so the `\maketitle` is not replayed and
    its notes stay symbols, 4 Errors (2508.16877); 1
  - SPIEFNSYMBOL — [binding] spie.cls:205 (TeX Live) leaves `\fnsymbol` in force after `\maketitle`; `spie_cls.rs` prints 1, 2, 3.
    40 census papers, which would also get TeX's Error at a tenth note; 2
  - FNMARKMATHSOURCE — [frontmatter] a `\thefootnote` in math is written as its TeX source, `mark="$\star$"`; also where a class's
    `\maketitle` leaves one. Minimal input: `\renewcommand\thefootnote{$\star$}a\footnote{b}`; from MAKETITLETHEFOOTNOTE; 1

## Closes

- VCLSABSTRACT — a refused begin code that collects the environment's body is not replayed (`collects_the_body`, `sect05.rs`).
- MAKETITLETHEFOOTNOTE, TITLEFNMARKS — the footnote mark a class's refused `\maketitle` ends with stays in force
  (`keep_the_footnote_mark`, `sect05.rs`; OD 1632); what is left is in the rows above.
