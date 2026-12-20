## Rows

LONG_TAIL:

  - EMPHEQNOTAGLABEL — [binding] in `{empheq}`, an `[overload]` gather or a multline, a `\label` on a `\notag` row is lost
    in pdflatex (`\ref` gives `??`); ours keeps it on the row. Minimal: `\usepackage[overload]{empheq}`,
    `\begin{gather} x=1\label{a}\notag\end{gather}` then `\ref{a}`. Pre-existing, synthetic; 1
  - XCOLORRAWREPEAT — [kernel] a repeat load of a `\ProcessKeyOptions` package is given its options raw (`\@raw@opt@`,
    latex.ltx:18753-18760): `[dvipsnames]` then `[ table , dvips names]{xcolor}` errs "Unknown option 'dvips names'" in
    pdflatex; ours is silent. Pre-existing, synthetic; 1
  - COLLCELLINPUTTAIL — [binding] a collcell cell cut by an `\input` end collects, in pdflatex, the tail of `\input`'s
    file hooks (`\detokenize` shows `\@expl@@@filehook@file@pop@assign@@nnnn …`); ours collects none. Visible text is
    the same when the cell prints its argument. Synthetic; 1
  - CAPTESTOPT — [kernel] a caption's last command defined by `\newcommand` with an optional argument
    (`\newcommand\oo[2][x]{…}`, body `\@protected@testopt`, latex.ltx:1261-1266) is left as written by
    `\protected@write`, 0 `!` in pdflatex; ours errs twice from the list copy (`write_leaves_last_command` knows only a
    leading `\protect`; `\@testopt` must keep erring). Pre-existing, synthetic; 1
  - INTERTEXTVSPACE — [binding] `\intertext{and\vspace{1pt} so}` prints "and" alone, "so" lost with 0 errors; pdflatex
    prints "and so" (Perl loses it with 1 error). Pre-existing, synthetic; 1
  - VSPACEHMODESPACE — [kernel] `\section{Sec\vspace{1pt} One}` titles "SecOne", pdflatex "Sec One": `\vspace` in
    horizontal mode ends the paragraph instead of latex.ltx's `\@vspace` `\vadjust`, dropping the space after it (Perl
    the same). Pre-existing, synthetic; 1
  - BIBDISPURL — [kernel] `bibtex.rs` `display_closes` does not skip the verbatim groups the field scanner copies
    (`\url`, `\href`, `\path`, `\doi`, `\nolinkurl`): a `.bib` title `$$x \url{a$$b} y$ end` errs once (as before the
    lenient field reading). Synthetic; 1
  - BIBVERBDOLLAR — [kernel] `\verb|…|` is not among the field scanner's verbatim commands, so a `$` inside it toggles
    math in a `.bib` field: `\verb|$$| x $y$ end` errs once (11 before the lenient field reading). Synthetic; 1
  - NAMESETTERXPARSE — [kernel] an xparse `\NewDocumentCommand\abstractname{m}{…}` setter has no TeX-level parameters,
    so `name_reads_arguments` does not see it as a setter and the heading reads its `}` (suspected, unprobed). Synthetic; 1
