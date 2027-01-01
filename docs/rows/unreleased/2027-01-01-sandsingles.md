## Rows

v0.8.1:

  - TEXTCOLORPROTECTED — [binding] `\textcolor` and `\colorbox` are `\protected` in LaTeX (color.sty:103, :157; xcolor.sty:809,
    :820), plain macros here and in Perl: `\textcolor{gray!60}&` at a cell's head ends the cell inside the colour's group
    (2605.02247: 34 Errors, 23 in 0.8.0, none in pdflatex). `protected => true` on both cures it, but the reader of a `.bib` address
    (bibtex/identifier.rs `expand_unexecuted`) opens no protected macro and loses `url={\textcolor{blue}{https://…}}`
    (guard index-bib/amsrefs_url_behind_a_size_command): both in one change; 3
  - OPENMATHARG — [binding] an argument that the package sets bare ends a formula left open in it, as `\unit`'s did. Each file is
    `Xa … Xb.`, pdflatex 0 `!`, Errors on 0.8.0 and on main 1814: natbib `\citetext{see 6 keV$_{ee}}$` (natbib.sty:739) 1 and 2,
    "Xb" in math letters; amsrefs `\MR{5$^{b}}$` 0 and 2, a regression against 0.8.0, and "MathReviews" printed for "MR5b";
    eurosym `\EUR{5$^{b}}$` (eurosym.sty:59) 1 and 1; colordvi `\Color{1 0 0 0}{5$^{b}}$` 1 and 1; and `\unit[6]{\kee}$` with
    `\def\kee{keV$_{ee}}`, the formula opened inside a macro, 0 and 2. All synthetic; 2
  - TBLREMPTYMATH — [binding] `\begin{tblr}{colspec={cp{1cm}c},column{2}={mode=math}} a & b & c \\ g & & i \\ \end{tblr}`: the empty
    cell of a middle `p` or `m` column gives "Missing $ inserted", 1 Error on 0.8.0 and main 1814, none in pdflatex; synthetic; 1
  - ELSENDFM — [binding] `{frontmatter}` of the Elsevier classes, what the files' lock under elsart does not reach; synthetic, no
    paper in the census: under autart a `.sty` whose `\endfrontmatter` runs the class's internals (1 Error on every build, none in
    pdflatex beside a paper's autart.cls; the pair there is OmniBus's); under elsart the same text in the document itself (3
    Errors, 0 on main 1814), and a `.sty` that extends the command by `\edef` or a pair of its own, whose addition is refused; a
    document that extends both halves runs neither (`\begin{frontmatter}` would have to run `\frontmatter`);
    under elsarticle `\renewenvironment{frontmatter}{\begin{center}}{\end{center}}`, whose end half alone runs (2 Errors on
    every build, none in pdflatex); 1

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
  - APANATBIBCMDS — [binding] the commands apacite adds under `natbibapa` (apacite.sty:1012-1027, its mask commands after
    `\if@APAC@any@natbib`; apacite manual 4.2) are undefined: `\citeauthorp`, `\citeauthort`, `\citefullauthorp`, `\citefullauthort`,
    their capitalized forms, `\maskcite`, `\maskcitep`, `\maskcitet`, `\maskciteauthor`, `\maskciteyear`, `\maskcitealp`, `\masknocite`,
    `\masktext`; synthetic (the census papers that name them only ship apacite.sty); 1
  - TBLRSPANCMD — [binding] `\SetCell[c=2]{c} k1 & \\` under `column{2}={cmd=\q}`: the covered cell's `cmd` runs on nothing and prints
    its own text ("k1 []"); pdflatex prints "k1"; synthetic; 1

## Notes

  - APAFIRSTFULL stays: `longnamesfirst` is now passed to natbib under `natbibapa`, and our natbib does not act on it, so a
    first `\citep` prints "Mid et al." where pdflatex lists all authors.
  - Without the old file beside it `\setlength{\headrulewidth}{0pt}` under `fancyheadings` is an Error of today's TeX Live too:
    astro-ph0601469, hep-ph9605314, math0608529, physics0012049 keep theirs.
