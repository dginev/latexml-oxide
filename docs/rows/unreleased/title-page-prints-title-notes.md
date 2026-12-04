## Rows

- v0.8.1:
  - COVERCREATOR — a creator (and a date or subtitle) beside a title page that stands for the title is lost from the
    HTML: the stylesheet's skip of `ltx:title` (LaTeXML-structure-xhtml.xsl:359) drops `maketitle`'s authors and
    dates too. Witness 1006.5322 (glas.sty's `\author` in a `{titlepage}`): "D.H. Saxon", his affiliation and "On
    Behalf of the H1 and ZEUS collaborations" are in the XML and the PDF's page 1, not in the HTML. Perl the same.
    Printing creators needs a duplicate check (many classes print `\author` on the cover and also store it); 2
  - COVERAFTERTITLE — a `\maketitle` and a separate inked `{titlepage}`, in either order, hide the title, author and
    date in the HTML; pdflatex prints both. `\title{T}\author{A}\maketitle` then
    `\begin{titlepage}\begin{center}A separate cover page.\end{center}\end{titlepage}` (or the cover first). Perl the
    same. The test is whether a `\maketitle` ran, which only the engine knows; up to 668 of the 1,202 census papers
    with a title page (an upper bound). Needs its own A/B; 2
  - COVERNOTEHELD — a title note printed by the cover now prints twice: the cover's own text already holds it (a
    hand-typed copy, or `\thanks{…}\par\@thanks` in one group, where our `\thanks` keeps the note in a local `\def`),
    or the note belongs to a preamble `\title` that no `\maketitle` ever printed (the PDF shows none). The engine has
    to say which notes the cover printed. Probes `scratch_revPNOTE2/q07.tex`, `q02.tex`, `q05.tex`; 1

## Notes

- COVERTWONOTES: with two covers that each hold a `\thanks`, both notes go to the first cover; the XML does not say which cover owns which.
- PNOTEGUARDH1: the guard's `_continued`/`_before` loops check the note appears once; they could also check it sits inside the `<h1>`.

## Closes

- PNOTE2
