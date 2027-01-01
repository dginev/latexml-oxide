## Rows

v0.8.2:

  - FILEALIGNTEXT — [kernel] a shipped `.sty` that makes an amsmath environment's name a text command, `\def\align{\textit{…}}`,
    is refused by the files' lock (it yields to the document's own text, OD 1589): `\align` opens an alignment that takes the
    rest of the paper (2606.10210: 188 words of about 10,850; Perl the same). `\renewcommand\align[1]` and `\let\align\relax` the
    same; `\def\equation{words}` and `\def\text{words}` lose the words silently. Cure: the lock yields to a file's `\X` with no
    `\endX` beside it whose body opens no display; linenoaa.sty, amams.sty and eqndefns stay refused. Also cs0205025; 3
  - AMSLABELCURRENT — [binding] (the row's text stays; to add) 2605.01522: ezlib.sty:1211-1273 replaces `\label@in@display` to
    number the labelled rows of `align*`, and our display `\label` never runs it: 17 "Multiple \label" Errors and nine wrong
    references; 3
  - EQNDEFNSMULTLINE — [kernel] with STARTALIGNGRP: eqndefns-left.sty redefines `{multline*}` over amsmath's internals, 4 Errors
    for a display of two lines, none in pdflatex (2606.02458, 2601.10843, 2602.04048); 3
  - APACITESTYLE — [binding] under `natbibapa` apacite ends with `\citestyle{apacite}` (apacite.sty:1035), which puts an earlier
    `numbers` aside: `\PassOptionsToPackage{numbers}{natbib}` gives "[1, 2, 3]" here, "(Able, 2001; …)" in pdflatex; synthetic; 1

## Notes

  - APAFIRSTFULL stays: `longnamesfirst` is now passed to natbib under `natbibapa`, and our natbib does not act on it, so a
    first `\citep` prints "Mid et al." where pdflatex lists all authors.
  - Without the old file beside it `\setlength{\headrulewidth}{0pt}` under `fancyheadings` is an Error of today's TeX Live too:
    astro-ph0601469, hep-ph9605314, math0608529, physics0012049 keep theirs.
