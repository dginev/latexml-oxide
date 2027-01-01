## Rows

v0.8.2:

  - CYCLESTOMACHDRAIN — [digestion] first paper: 2610.13704, one tikz `\path` through 8,456 equal points; pgf stores the path
    and replays it at the `;` (pgfsyssoftpath.code.tex:94), so its boxes come from the pushback while the Mouth stands, and
    the document is a 39-byte stub (0.8.0 converted it: its windows ended at 10 boxes, this one has 15). Plan (from the review,
    simulated on traces only): the sum of the pushback lengths of all open Mouths, its lowest value since the last check; below
    the run's low, both holds start again. A real loop reaches a new low only finitely often, replayed data at every check.
    20,000 equal `\item`s in a macro argument stop too. Repros `expansion-primitives/cycle_guard_stored_path_replayed`,
    `cycle_guard_box_drain_period_twelve`; 3
  - CYCLEARGBODY — [digestion] equal lines inside a macro's argument (`\scalebox{1}{\begin{tikzpicture}…}` typed out,
    `\parbox{5cm}{…}`) are read whole before the first box, so the Mouth stands still and past about 100,000 boxes they are
    called a loop. Windows of 11 to 32 boxes converted in 0.8.0: matplotlib's stanza 4,000 times in `\resizebox{5cm}{!}{…}`,
    `\subfloat`, `\fbox`, `\parbox`, `\footnote`, `\sbox`. CYCLESTOMACHDRAIN's rule should cover it. Repros
    `expansion-primitives/cycle_guard_{lines,figure}_in_an_argument`. None of 635 papers with pgf figures has one; 2
  - CYCLELONGPERIOD — [digestion] an expansion loop whose argument grows each turn (`\def\s#1{\s{#1-1}}\s{5}`), or that is longer
    than about 200 tokens (`lp_arg300`, 303), runs to the time limit, for every period; for a period of 2 new with
    CYCLEMOUTHPOS, whose older pushback sample no longer predates the turn's refill (1 s before). siunitx's finite `#1-1`
    recursion is the same stream until it ends: only a long hold without a new low of the pushback can part them, to be
    measured on pgfplots papers of 200 million tokens. Repro `expansion-primitives/cycle_guard_argument_grows_by_two`; 2

## Notes

- CYCLEPERSISTREST (c): repeated data read from a file is no longer a loop, whatever its length; expanded from a macro it is
  (`perfect_kernel_batch108b`'s words come from an `\edef`, so its fixture still ends in the Fatal).
- A file whose boxes repeat for ever more is bounded by the box cap, the memory fuse and the time limit only, as TeX by its memory.

## Closes

- FINITEREPEAT — the guard's spans take in where every open Mouth stands (OD #1648): 2212.12207, 2412.12807 and 2110.10556
  convert; 2610.13704 is another mechanism, row CYCLESTOMACHDRAIN. Guards: the rows of
  `expansion-primitives/cycle_guard_{input_lines_in_every_list,mplpgf_lines,tikzdevice_lines,input_each_turn,scantokens_each_turn}`,
  `gullet::token_limit_tests::the_read_position_moves_with_a_mouth_and_not_with_a_loop`.
- CYCLEINPUT — the same, `cycle_guard_input_lines_in_every_list`.
- CYCLEMOUTHPOS — both guards: FINITEREPEAT and CYCLEINPUT above, CYCLEGUARDW2 below.
- CYCLEGUARDW2, CYCLEREFILL2 — the gullet's guard judges a period by a pushback sample taken inside its repeated span, for a
  window of 2 too (`cycle_guard::need`, compile-time asserts): 2105.14066 and 2111.01722 convert. Guards: the rows of
  `expansion-primitives/cycle_guard_period_two_arguments`, `cycle_guard::tests::data_of_period_two_eaten_after_a_refill_is_data`.
  CYCLELONGPERIOD stays open and is wider (row above).
- CYCLESTOMACHDRAIN (LONG_TAIL) — replaced by the v0.8.2 row above, with the note on `\item`s in an argument. The note on undefined
  names (CYCLEMOUTHPOS) is settled: 20,000 `\item`s with one convert now, its paragraphs did on main already.
- CYCLELONGPERIOD (LONG_TAIL) — replaced by the v0.8.2 row above.
