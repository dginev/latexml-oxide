## Rows

v0.8.2:

  - CYCLESTOMACHDRAIN — [digestion] first paper: 2610.13704, one tikz `\path` through 8,456 equal points; pgf stores the path
    and replays it at the `;` (pgfsyssoftpath.code.tex:94), so its boxes come from the pushback while the Mouth stands, and
    the document is a 39-byte stub (0.8.0 converted it: its windows ended at 10 boxes, this one has 15). Plan: the stomach's
    guard takes the pushback's length as its backlog (`CycleGuard::backlog_drained`), by its lowest value in each window,
    since the window counts boxes and the pushback tokens. Repros `expansion-primitives/cycle_guard_stored_path_replayed`,
    `cycle_guard_box_drain_period_twelve`; 3
  - CYCLEARGBODY — [digestion] equal lines inside a macro's argument (`\scalebox{1}{\begin{tikzpicture}…}` typed out,
    `\parbox{5cm}{…}`) are read whole before the first box, so the Mouth stands still and past about 100,000 boxes they are
    called a loop. CYCLESTOMACHDRAIN's backlog probably covers it. Repro `expansion-primitives/cycle_guard_lines_in_an_argument`.
    No paper seen; 1

## Closes

- FINITEREPEAT — the guard's spans take in where every open Mouth stands (OD #1648): 2212.12207, 2412.12807 and 2110.10556
  convert; 2610.13704 is another mechanism, row CYCLESTOMACHDRAIN. Guards: the rows of
  `expansion-primitives/cycle_guard_{input_lines_in_every_list,mplpgf_lines,tikzdevice_lines,input_each_turn,scantokens_each_turn}`,
  `gullet::token_limit_tests::the_read_position_moves_with_a_mouth_and_not_with_a_loop`.
- CYCLEINPUT — the same, `cycle_guard_input_lines_in_every_list`.
