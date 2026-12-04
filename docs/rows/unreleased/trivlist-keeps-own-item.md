## Rows

- v0.8.2:
  - ATITEMLOOP — `\@item` loops into a document or class `\item` that calls it, a Fatal on base too: a `\list{}{}`
    whose body does `\def\item{\@noitemargtrue\@item[]}` (cupbook.cls:1719's shape), a trivlist that defines `\item`
    after it opens, and a top-level `\@item` call. Perl's pool:1297 `DefMacro('\@item','\item')` ("Hopefully no
    circles") is the cause. Fix: `\@item` is the innermost list's item command, recorded at `begin_itemize`
    (latex.ltx:15964-15979); a no-bracket item keeps its default label and number (`\@noitemargtrue`,
    :16021-16025); outside every list, `\par` plus an Error where TeX says "Lonely \item" (:9016). Same root: a
    document `\item` defined inside a list, with a trivlist nested in it, prints "X, x" where pdflatex prints
    "X (x)". No arXiv witness. Probes `scratch_TRIVLISTITEM/r2/` c08, c09, c12, p07; 2

## Notes

- ITEMBEFORELIST: a document's own `\item` set before an itemize, enumerate or description is still replaced; `\let\olditem\item\def\item#1,#2{\olditem #1 (#2)}` then `\begin{itemize}\item {X}, {x}` prints "X, x" (pdflatex "• X (x)").
- LETITEM: a document's `\let\item\mymacro` (a let, not a def) is still rebound by a trivlist, as before.

## Closes

- TRIVLISTITEM
