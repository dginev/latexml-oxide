## Rows

Rows queued while main was frozen for 0.8.1-rc1 (sources: the NEXTBATCH17 study and the ENDDOCOPENENV re-measure). Each is the same on main cbb4cba440f.

v0.8.1:

  - MEMBUDGETREST — [perf] unrooted MemoryBudget Fatals: math0111222, math0305287 (amsppt paperdef.tex),
    1912.12759, math0306435, 1701.09181; root-cause first; a Fatal family joins v0.8.1 at any reach; 2

v0.8.2:

  - MATHSCRIPTSIZE — [digestion] script-size boxes measure at text size: `\underset{long}{X}` 140.4pt vs TeX 88.65pt, a
    `\scriptstyle` run 119.5pt vs 88.65pt; 0810.1785's entry 483.8pt vs 280.5pt. Re-measure first: since XYSTACKSIZER
    (OD #1328) an `\xymatrix` cell's `\underset{<30 letters>}{X}` and `\scriptstyle` run are TeX's 124.3385pt (the
    run already was), and 0810.1785 converts with 0 Errors; 2
  - PTPTEXAMSMATH — [binding] OmniBus's fallback loads amsmath under ptptex, so plain `\pmatrix` raises amsmath's
    "Old form" Error (~12 papers); 1
  - CONSTANTSENDJOB — [binding] constants_sty.rs lacks constants.sty:138-164's `\AtEndDocument{…\deadcycles\z@\@@end}`
    (32 of ENDDOCOPENENV's 167 papers); no output change while ENDDOCOPENENV stays a Warning, a prerequisite for
    making it an Error; 1
  - MDPIISPREPRINTS — [binding] mdpi_cls.rs:444 hard-codes `\isPreprints{}{}` to #2, where mdpi.cls:171-175 tests
    `\@journal`; witness 2602.15083; 1
  - MDPIPARACOL — [binding] mdpi_cls.rs:126-131 opens `\begin{paracol}` at `\AfterEndPreamble` whenever the copy
    contains one, though prev.cls:846-852 opens it only under Supfile (6 papers; witness 2103.04132); 1
  - SNJNLAPPENDICES — [binding] sn-jnl + the appendix package: a bare `\appendices` leaves oldappendices open
    (sn-jnl.cls:1416-1432); witness 2209.05899; not rooted; 1
  - AUTHORTABCR — [binding] nle.cls:553-558's author@tabular, with its brace hacks, is left open (20 of ENDDOCOPENENV's
    167; witnesses 2109.11389, 1803.01707); not rooted; 1
  - REVTEXENDFLOATS — [binding] revtex4[endfloats] leaves figures nested open; witness physics0207116; not minimized; 1

## Notes

- ENDDOCOPENENV re-measured on main cbb4cba440f: the open-environment trio cleared 506 of 673; 167 still warn (166
  error-free); making it an Error is not safe yet (≈1 in 15 true by pdflatex, 5 in 15 silenced by constants.sty).
- Centre/flushright/flushleft class-title families leave an environment open (1208.2244, 1901.09295, 2601.13033
  pos.sty:502's commented `\fi`); not rooted.

## Closes

- XYMEASURE (#1310)
