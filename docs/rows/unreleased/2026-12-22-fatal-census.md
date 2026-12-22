## Closes

  - SVGCOLLAPSE (v0.8.1) — moves to v0.8.2: two of the 300 slowest TikZ papers gain a second or more
  - LOOP423 — replaced by the census rows below: every Fatal paper of run 423 was converted again on 600b6b3590b (2,234:
    520 clean, 218 with Errors only, 1,496 Fatal, 561 of them clean in TeX) and each of the 561 has a cause or stands in
    FATALOPEN. Of its ten named papers eight are no longer Fatal; 1704.02889 and 1910.11719 are LASTBOXROW and LOOPENG's
  - DIGFATAL-EOF — replaced likewise: only nlin0306053 of its named papers is still Fatal (B2's list)
  - MEMBUDGETREST — 1912.12759 and math0306435 have causes (LOOPBIND's and TIMEHARD's); math0111222, math0305287 and
    1701.09181 do not build in TeX either (170 and 968 `!`)

## Rows

v0.8.1:

  - FATBIND1 — [binding] five binding gaps that end 64 papers in a Fatal: thmtools' helper names, biblatex's `.bbl` hook,
    xstring for acronym and acmart, colours defined inside a group, babel's English loop after ethiop; 3
  - OWNFILE — [loader] a paper's own file is read, not a binding of the same name; 3
  - FATPGF — [picture] four pgf gaps, 14 Fatal papers; 2
  - FATBIND2 — [binding] twelve one-site gaps, 15 Fatal papers; 3
  - FATENG — [kernel] seven engine gaps, 10 Fatal papers; 3
  - FATCOL — [alignment] `D`, `\collectcell`, aastex, mdwtab, tabulary, ctable and nccmath columns, 26 Fatal papers; 3
  - FATTEXTMATH — [math] an argument that TeX sets in an `\hbox` is digested as math, 28 Fatal papers; 3
  - FATNAMES — [binding] a name the real class does not define belongs to the author, 9 Fatal papers; `\NewCommandCopy`
    copies the inner macro, so a later `\RenewDocumentCommand` no longer changes the copy (wrong text, no message); 3
  - FATLIST — [binding] theorem heads, enumitem hooks, listings and siunitx, 25 Fatal papers; a listing whose end sits
    in an escape swallows the rest of the document with no message; 3
  - FATENG2 — [kernel] seven engine gaps, 13 Fatal papers; `\pgfmathsetmacro` bypasses the current parser and draws a
    wrong pgfplots curve with no message; 3
  - ETHIOPPRIME — [math] with babel's ethiop, `f'^2` is a double superscript (`\bbl@pr@m@s`): 4 papers keep 3 to 92
    Errors; one shows `\_` in a formula; 1
  - FATNEST1 — [binding] six gaps behind 20 papers that nest without end: papers' over-arrows, `\swapnumbers` heads (a
    wrong head, no message), robust old font switches, `\{` in `cases`, autonum's `\[`, `\bm $x$`; 3
  - FATNEST2 — [loader] eight gaps, 9 Fatal papers: macros in `\input@path`, `a//b` read twice, `\verb` in a keyword
    list, enumitem's `after`, a nested missing class, a glossary field citing itself, a counter stepped in a theorem name; 3
  - LOOPBIND — [binding] ten small faults behind 22 endless loops: a pgfkeys item keeps its braces (wrong without a
    message in any TikZ paper), `rand` and `rnd` are constants (every random point on one spot, no message), `\Xhline`,
    `\Citeauthor`, `%` in `\nolinkurl`, gb4e's `_` in a URL, amsrefs' `doi`, bindings that save and wrap twice, `\sptilde`; 3
  - LOOPENG — [kernel] commands that are macros in TeX and native here (`\include`, `\-`, `\label`), so an author's
    expand-once wrapper calls itself; readers that expand without `\protect`; `\caption` restored at `\begin{document}`;
    a saved `\item` loses its item with no message: 16 Fatal papers; 3
  - LOOPONE — [mixed] fourteen single causes, 13 papers: `\nomenclature` keys, mathpazo's `:`, units, forest, listings'
    counter name, `\subcaptionbox`, `\addcontentsline` after hyperref, siunitx names, pgfmath lists; 3
  - LOOPSELF — [kernel] native definitions that run themselves: a `\footnotemark` inside its own `\footnotetext` (9
    papers), amsaddr's size names over an AMS-derived class (9), public names defined through public names (4), a title
    page that calls itself, a binding loaded twice: 24 papers that never finish; 3
  - TIMEBIND — [mixed] ten small gaps behind 20 papers that never finish; one is silent in every paper that measures it:
    a `\mathchar` box is 0pt wide (TeX 5.00pt; 2,755 of 35,942 papers use `\mathchar`); arcs.sty, a key without value in
    csquotes, `\ifpatchable`, `\text_purify`; 3
  - MATHTIME — [perf] 14 papers spend their whole time in math parsing, single formulas 4-6 s each with ambiguous
    vertical bars (1912.07731, 2202.05585, 2307.06609, 2409.02585, 2501.00690, 2604.12091, 1508.07800, 2310.08196,
    2512.20197, 2608.00784, 2610.35808, 2205.14808, 2210.14939, 1912.10969): profile, same readings, less work; 3

v0.8.2:

  - PGFSURF — [perf] pgfplots surfaces cost 3.3 ms a cell: 8 papers run out of time (2407.16774, 2307.09212, 2609.08966,
    2611.24333, 2405.01094, 1905.07288, 2311.16467, 2610.36609); a native shading path; 3
  - NOTXPATH — [perf] every `\not` searches the whole document for its reference (`math_common.rs:796`): 2211.07462 with
    937 `\slashed`, 2407.13649; an index of `idref` values; 1
  - TIMEHARD — [mixed] lpretex.sty's own unit system under our `equation` (math0412287, math0306435); nath's active
    backquote (2511.15558); 2
  - SVGCOLLAPSE — [picture] `collapse_svg_group` step 3 (`tex_box.rs:716-736`) moves every hoisted group again at each
    level: half of 2605.19500's time (Rust-only), ~4 s in 2102.07648, ~3 s in 2604.02939, under 1 s elsewhere in the 300
    slowest TikZ papers. Design: batch the hoisted run in `\lxSVG@closescope` (`pgfsys_latexml_def.rs:1623`), ~100 lines,
    the tree unchanged; deferring to the outermost close is a dead end. Easy second one: `\lxSVG@drawpath@unclipped` looks
    up the inherited stroke and fill at every path (:886-900); 3
  - FATALHARD — [mixed] Fatal papers whose cure is HARD: amsmath's alignment internals patched by the author (2409.05228),
    arydshln's cell patches, jmlr2e copies, forest's `content=` images (2405.15719), a source that decrypts itself
    (2609.30073), catcode changes inside `align*` (1701.04526), mathenv's column specification (0905.3117); 3
  - PGFLIST — [picture] `\pgfmathparse{12,7}` gives 12 (TeX `{12}{7}`), so `\pgfmathmax{12}{7}` is 2.0 and a negative argument
    errs (2502.05373); rare; in FATPGF; 1
  - ARRAYHEAD — [alignment] `\array` as the first thing in a cell errs, because its body starts with a conditional that is
    expanded before the cell's `$` (1911.00268; Perl and TeX clean); in FATENG; 1
  - FATALOPEN — [mixed] TeX-clean Fatal papers with no cause found: 2309.13135 (its class alone never ends), 2509.19607,
    2402.12769, 1311.6759, 2607.05393, 2610.20317, 2409.20267, 2210.01917, 1610.09822, 1806.01746, 2608.04607, 2203.00145,
    2402.04500, 1811.06324, 1008.0370, 1306.3000 (a tap.tex table: `\omit` cannot be used here), 2504.16617; 2
  - VSPACEINPAR — [kernel] `\vspace` inside a paragraph is a `\vadjust` (latex.ltx:9361-9370); ours and Perl's ends the
    paragraph, so "One \vspace{1cm} two" is two paragraphs, and `\let\par\smallskip` never ends (1005.0600, 1101.2803).
    Touches every `\vspace`: needs its own comparison run; `\bigskip\hrule` must hold (`sect12.rs:426-436`); 3
  - BARETHEOREM — [kernel] a theorem used as a command and never ended nests the next one inside it (2505.08321); 2
  - SELFTITLEMARK — [frontmatter] the title's marks run the author's `\thefootnote`, which sets a footnote and so itself,
    where the class resets `\thefootnote` in `\maketitle` (siuro250211.cls:445; 2611.38461); 1
  - AMSSUMMACRO — [math] amsmath makes `\sum` a macro (amsmath.sty:338-339), ours is a primitive (OXIDIZED_DESIGN #1100),
    so `\xdef\sum{…\sum…}` never ends (1305.0453); touches every big operator; 2
  - AMSBODY — [math] amsmath reads a display's whole body before it runs it (amsmath.sty:1412-1434); ours reads it live, so
    a catcode change inside the body takes effect, and csquotes' `\@disablequotes` never runs (2202.13253, 2405.19095); 2

## Notes

  - OLDFONTROBUST is FATNEST1's item (1906.05984 and 2410.10464 too).
  - LASTBOXROW: nine Fatal papers loop on `qbordermatrix.sty`'s `\lastbox` (1110.5305, 1704.02889, 1711.05309, 1912.08505,
    2110.03356, 2308.12232, 2310.18618, 2501.01655, 2404.00655); Taylor's `diagrams` (0805.0686) reads cells the same way.
  - BMMARGIN: `\afterpage` that re-arms itself ends 11 papers (2611.40339, 2611.01701, 2611.41502, 2610.39882, 2611.28697,
    2611.22281, 1912.01249, 2611.15154, 2610.08444), not 2; some place a saved float only once the page number is reached.
