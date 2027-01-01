## Rows

v0.8.2:

  - WRAPEXPAND — [bindings] names that cannot expand, wrapped by a binding in a plain macro that assigns, as colortbl's
    were: a read by expansion runs none of it and can spoil its `\let`. `aas_support_sty.rs:1025`
    (`\set@deluxetable@template`, with `\let\decimals\deluxedecimals`), `:994`, `:996` (a catcode change before
    `\@tabular@bindings`, `\@deluxetable@bindings`), `wlpeerj_cls.rs:55` (`\lx@frontmatter@fallback`). No failing input
    seen: LaTeX reaches them through a protected `\begin` or never in an expansion. The cure is `\protected\def`, but
    not for a name the peek at a row's head must expand (`\lx@end@alignment`, tex.web §785). Not affected, as they
    assign nothing: `colortbl_sty.rs` `\@@alignment@hline`, `\lx@cline`; `book_cls.rs:278-289`; `newclude_sty.rs:25`; 1
  - ARRAYCMDEXPAND — [kernel] `\array{c}b\\c\endarray`, the command form, errs where it is read by expansion, 0.8.0 alike:
    `$a\Bigl{[\array{c}b\\c\endarray}]f$` 5 Errors (`\@acol` undefined), 12 with array or colortbl; in a table's cell
    `\MakeLowercase{$\array{|c|}b\\c\endarray$}` 6 and 29, with array its words lost. pdflatex 0. No paper seen; 2
  - DELIMSUBSTACKROWS — [math] in a cell (an `align`, a `tabular`) the rows of a `\substack` in a braced delimiter stand in
    one row: `\begin{align*}y\Biggr{|_{\substack{a\\ b}}}\end{align*}` gives `Array[[a * b]]`, pdflatex a over b, as
    ours outside a cell; 0.8.0 alike. 1912.07640; 2
