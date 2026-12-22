## Closes

  - FATALOPEN (v0.8.2) — every paper has a cause, each an item of the batch that owns its file: FATPGF (2607.05393,
    2610.20317, 2409.20267), FATCOL (1306.3000, 2509.19607), FATNAMES, FATBIND2 (2504.16617), OWNFILE (2309.13135), FATENG2,
    LISTCODE (2203.00145), ROBUSTCS (2402.04500), NODEBOX (1806.01746), XYNEST (1008.0370); 1610.09822 is cured by the change
    to declared Unicode characters; 2210.01917 is SMALLBIND's (floatrow's skips), 2608.04607 TIMEBIND's, 1811.06324 FATLIST's,
    2402.12769 LOOPONE's (a main file that reads itself with `\subfile`); math9902004 and 1811.10950 are OLDFORMOPEN and
    ENDENVBOX below; 1311.6759 redefines `\bibliography`, which is locked
  - MATHTIME (v0.8.1) — is batch MATHSAMPLE below

## Rows

v0.8.1:

  - BMDOLLAR — [binding] outside math, `\bm{$x+y}$`, `\bm $x$` and `\boldsymbol$x$` open a bold group that the `$` overlaps:
    what follows is bold, and a table or box around it stays open and swallows the rest: 180 papers have the Error
    (`\lx@bm@bold`), 7 of 32 measured ones lose over 30 % of their words; Perl alike; 2
  - NICESCOPE — [binding] nicematrix's `\diagbox`, `\Block`, `\RowStyle`, … exist only inside its tables (nicematrix.sty:1624);
    ours are global and locked, so `\diagbox[height=2\line]{x}{y}` elsewhere swallows the paper (2504.02415, 2411.11754,
    2403.12771), an author's own `\Block` vanishes with no message, and a `\\` in a list in a `\Block` ends the cell
    (2409.12034); 2
  - OPENBOX — [mixed] five scans that lose the end of their argument and take the rest of the paper: an empty test that a
    leading dot passes (`\parbox[t][.5in]`, `\unit[.5]{m}` prints "5.m"; 0710.0528), a `}` in an eqnarray cell's `\hbox`
    (2003.05018), a caption's `\label` as a macro's argument (1404.5770), spectralsequences beside sseq (2411.09223),
    `\hypertarget{x}{& …}` in a table (1512.07304); 3
  - ROBUSTCS — [kernel] what LaTeX declares robust is a plain macro here and shows its mode test or body to `\expandafter`,
    `\edef`, `\if` and `\csname`: `\,`, `\text…`, `\dag`, `\mathit`, … (2402.04500, 1905.13419, 2005.11323); one definer; 3
  - SIUNITX — [binding] rounding, ignored input, S cells and unit names; with array loaded `\\` is `\@arraycr` (array.sty:234),
    which adjustbox's `tabular=` key waits for (2410.08258); 2
  - LISTCODE — [binding] listings: excerpts named by `rangeprefix` print the whole file (2203.00145: 240,000 lines), a listing
    inside an argument reads on to the end of the file (2501.01068), escapes' braces and colours; 2
  - LABELCLS — [class] siamart, autart, tlp, svjour3, llncs, svmult and svmultln number theorems, sections and equations by
    their own rules (`envcountsect`, `\numberwithin`); ours print another number, with no message; 3
  - MATHSAMPLE — [perf] formulas with many plain `|` build the same sample of trees up to three times (seven of the 14 papers
    whose whole time is math parsing); same readings, less work; 3
  - NODEBOX — [perf] taking a box out of a node's list copies the whole list: n coloured or sized words in a paragraph cost n²
    (1806.01746); output unchanged; 1

v0.8.2:

  - ENDENVBOX — [kernel] TeX inserts the missing `}` when an environment ends inside an open box; ours leaves the box open and
    the sections after it are lost, with one Error (1811.10950; 11 of 41 sampled papers with that Error have fewer sections
    than their source); Perl alike; HARD; 3
  - OLDFORMOPEN — [binding] after amsmath's "Old form" Error an unbraced `\matrix … \endmatrix` is not read to its end
    (math9902004); Rust-only; 1
  - CEILAS — [memory] the watchdog's ceiling ignores the soft address-space limit (`watchdog.rs` `effective_memory_bytes`): under
    `ulimit -v` alone the engine plans for the host's memory, never streams, and dies at the limit; 1
  - GROUPSEAM — [memory] one brace group around the whole body keeps a document from being spilled to disk (0804.2001, 0804.2002,
    0804.2004); HARD; 2
  - SEEDPIECES — [memory] the part digested before a run switches to streaming is spilled as one piece (2211.11776); 1

## Notes

  - PSTNODELABELS's batch also takes PSMROWEND: a psmatrix row ended by `\\ ` with a space opens a cell too many (0704.1969).
  - `\renewcommand{\align}[1]` and other redefined locked commands (2008.01252 keeps a fifth of its words;
    1311.6759's `\bibliography`) wait for a ruling.
