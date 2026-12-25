## Closes

  - ZCRAWSTEP (v0.8.1) — is part of LABELANCHOR

## Rows

v0.8.1:

  - LABELNUM1 — [kernel] references and captions print another number than TeX, with no message: 107 of 929 papers
    compared with pdflatex's own labels. subcaption's prefix is frozen at load (1,387 of 30,000 papers can meet it), a raw
    `\cr` in `align` takes a number, SIAM classes do not number by section, listings, `\appendix` in autart, tlp and
    svjour3+epjc3, a second llncs `\maketitle`, svmult theorems, mnras `\contcaption`; 5
  - LABELWHERE — [kernel] a label goes to the wrong element: a theorem whose counter thmtools or aliascnt aliased has no
    id, so its references print the section (1410.2128, 33 labels); a float numbered by `\captionof`, a starred heading, an
    `\item[…]` after a raw step, a label after a footnote, "Lemma Lemma" for an unnumbered lemma (1304.7952); 4
  - LABELANCHOR — [kernel] after an author's own `\refstepcounter` in running text, a table cell, a formula or a float, or an
    author-set `\@currentlabel`, `\ref` prints the section's or the figure's number, without a message: 1,315 labels in 117
    of 313 papers compared with pdflatex (1805.08679 141 of 160 references, math9904034, 2309.03642, 2309.14859, ar5iv
    424; LaTeXML issues 2112, 2282). DG 2026-12-25: v0.8.1. One serial for every step, id and object and one registry
    from serial to element (no output change), then an `ltx:anchor` for a step without an object; 5
  - CAPSTEPTWICE — [kernel] a class whose `\caption` steps the counter itself counts twice (latex.ltx:17391-17400 steps
    in `\caption`, ours in `\@caption`): topcapt, 2203.10653, astro-ph0003435; 2

v0.8.2:

  - SHOWONLYREFS — [math] mathtools' `showonlyrefs` and autonum number only the equations a reference names; ours and
    Perl number all, so every number is wrong (2603.17721, 2107.03780, 2510.03982). The references must be known first; 3
  - CLASSPREFIX — [loader] a class answered by a binding with a shorter name (`aamm` by `aa`, `spieman` by `spie`) keeps
    that binding when its own file fails the identity test; 2
  - LABELBEFORECAP — [kernel] a `\label` before its `\caption` prints the previous number in TeX; ours names the figure's own
    (2503.05842 and six more): kept, needs a ruling as an exception; 0
