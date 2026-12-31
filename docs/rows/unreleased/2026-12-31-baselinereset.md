## Rows

v0.8.2:

  - CLASSSTRETCHDEFAULT — [bindings] a class's own stretch other than 1 is not set: REVTeX `preprint` and `12pt` 1.5
    (aps12pt4-2.rtx:116), elsarticle `review` 1.5, IEEEtran draft modes 1.5 and `\CLASSINPUTbaselinestretch`, mnras `referee` 1.5
    and `doublespacing` 2, acmart manuscript 1.25, JHEP and PoS 1.1, achemso 1.655, ut-thesis 1.25. With the value put in by hand, 2 of 24 such papers change
    (2304.12856, 1810.06314), in the size of scaled boxes; 2
  - SELECTFONTSTRETCH — [kernel] `\renewcommand{\baselinestretch}{1.5}\selectfont` leaves the leading at 12pt, pdflatex 18pt:
    latex.ltx:12555 compares `\f@linespread` with the stretch, ours does not; 1
  - PRECLASSSTRETCHLOADERS — [bindings] a stretch set before a class whose real file loads article or reads size1x.clo while our
    binding stands on article's or OmniBus (elsarticle, llncs, amsldoc, moderncv, quantumarticle, spie, jmlr, kluwer, achemso,
    oup-authoring-template, standalone): LaTeX reads the size file under it, so a preamble's `\baselineskip` is still
    stretched, `\textheight` follows it, and a stretch of 0 is an Error (elsarticle). Our bindings drop it first, as for the
    classes without a size file (REVTeX, amsart). The document's line height is right either way; no paper seen; 2
  - SLIDESPRECLASSSTRETCH — [bindings] slides.cls:207 ends a stretch set before the class; ours keeps it; no paper seen; 1
  - DRCUNDEFINEDNAME — [kernel] `\DeclareRobustCommand{\x{2}}` with `\x` undefined or `\relax`: LaTeX also prints "2" where it stands
    (latex.ltx:1387 `\ifx\@undefined#1`, `\ifx\relax#1`), ours does not; so too `{!{b}}` for an active `!`; no paper seen; 1
