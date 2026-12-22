## Closes

  - G1 — all 39 papers of run 329's list convert without a Fatal (2606.05500: 0 Errors); 27 are clean, the 12 others have ordinary Errors
  - REGTAIL — of its 192 papers 106 still err (190 on 0.8.0), none with a Fatal; every cause is in REGBIND, REGFM, REGKERN, SIUNITX, FATLIST
    or ROBUSTCS, 12 papers have TeX's own errors, 13 are REGSINGLES
  - LXOOM — 1111.1264 ends in one clean wall-clock Fatal at 4.3 GB, without an abort; that it cannot spill is FLATSPILL (v0.8.2)
  - RENDERFOUND — 7 of its 13 items are fixed, one is no fault, five have owners (BOXEDIMG, FOOTINBIB, ACRONOLIST, HSSBOX, EQNOALT)
  - MPRSTUB — its last residual is an item of VISBIND
  - VCENTERSPLIT (LONG_TAIL) — an item of VCENTER

## Rows

v0.8.1:

  - BBWINDOW — [figures] a PostScript figure is drawn as dvips draws it. Of 5,701 figures checked against dvips 365 are wrong (2.5 % of all
    papers), 40 of them blank, with no message: files that set their own page or have no `showpage`, `%%Orientation: Landscape`, a clipped
    `bb=`, `%%HiResBoundingBox`. dvips's own prologue in one Ghostscript call repairs them; covers GRAPHICSBBCLIP and PSLANDSCAPE; 5
  - REGBIND — [binding] package faults that came with 0.8.0's raw classes and bindings (standalone, mhchem, tabularray, cleveref, …; about 30
    of 192 papers); 4
  - REGFM — [frontmatter] an author's name cut before `\endgroup`, a conditional in an author block, sn-jnl's affiliation marks; 3
  - REGKERN — [kernel] seven faults, among them an abstract that holds a heading in an environment and `\twocolumn[\maketitle]`; 4
  - VCENTER — [math] `\vcenter` is a `\vbox` (Perl alike; 1 % of papers use it themselves): diagrams in equations stand half their height too
    high, fences around them come out twice too tall, hand-made relations fall apart; 5
  - NATALIASLIST — [bib] `\citetalias{a,b}` with a list of keys (about 80 papers of the census); 2
  - FLOATFOOT — [numbering] in REVTeX, emulateapj and AASTeX a footnote inside a float takes a page number, so every later footnote is one
    too high (PDF 1, a, 2; ours and Perl's 1, 2, 3; about 100 papers of the census); 2

v0.8.2:

  - REGSINGLES — 13 papers of the 0.8.0 list without a cause: 1006.3446, 1711.11025, 1901.10414, 2007.09944, 2010.08631, 2011.04684,
    2107.00457, 2212.12779, 2408.03605, 2412.20920, 2504.20240, 2510.08734, 2601.06570; 3
  - RAISEDFORMULABOX — [math] `\raisebox{-.5\height}{image}` in a formula stands right but reserves no space (22 papers); 2
  - ENDBODY — [kernel] an `\end` replaced by LaTeX's own body: ours shares neither the group nor `\@currenvir` with `\begin` (math0002042: 41
    Errors); 2
  - AUTHMINIPAGE — [frontmatter] minipages side by side in `\author` put the second author into the first one's affiliation, with a
    Warning (2512.08264's shape); 1
  - PAGECOPIES2 — [layout] the page of other shipped class copies: 365 of 922 papers in about 120 classes would state a column, 51 of them
    wrongly (sn-jnl through geometry, PoS and JHEP through `\@ptsize`); 2
  - CHAPTERLOCK — [kernel] 2607.15091's own `\chapter` resets `\thechapter`; our lock on `\chapter` keeps it out, and about 140 references
    print I for 2 (belongs to AUTHORLOCK's ruling); 1

## Notes

  - OPENBOX, add: `\frame` outside a picture swallows the text after it (2402.13113; about 70 of 36,000 papers); `\dashbox{.40}` prints
    "40." (hep-ph0308188); `\hyperdef`'s raw text; `\mathop{` over a cell's end.
  - FLOATCAPS, add: `\captionof{figure}` after sub-figures takes the number already stepped, so every later figure is one behind (2607.12114,
    2512.24162); `{subfigure}` in a table counts by the figure; `\ffigbox`; an anchor in a caption goes to the list of figures' copy
    (1607.05979: 23 dead links); a `\label` after the table in a `\captionof` minipage (2403.06741); capt-of's table in a figure (2110.12052).
  - NUMBERS, add: a raw class's `\newcommand\labelenumi` is ignored (jpconf); ieeeaccess's paragraph form.
  - LABELWHERE, add: ntheorem's unnumbered theorems step their counter (0911.2023); a raw step beside a starred heading in any order.
  - LISTCODE, add: `\begin{lstlisting} [options]` with a space drops the options, and with them its escaped labels (1805.00923).
  - FIGROWS, add: `collapse_float` dissolves a minipage of sub-figures that stands beside another panel.
  - PAGECOPIES, add: `\epsscale` and `\plottwo` are ignored (88 of 376 aastex papers); elsarticle's `times` drops the size option.
  - OWNFILE, add: a file that loads its namesake (a declared copy that starts with `\LoadClass` or `\RequirePackage` of itself) is read as
    the author's; 1507.01872's own `units.sty` meets our binding (101 Errors and a Fatal).
  - SECR splits: the forged log line and the Lua child's channel stay in v0.8.1; the orphaned texlua and LUAOSBOX go to v0.8.2.
  - LINEPAGEEM: scaled figures of a 12pt class do not fold (1307.3809, 1607.07806, 1809.03266).
  - TABLECOM-RESIDUAL: only FLOATFOOT is left of it.
