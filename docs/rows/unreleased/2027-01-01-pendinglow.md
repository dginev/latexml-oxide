## Rows

LONG_TAIL:

  - LIMITOUTLIVED — [reliability] after `Fatal:timeout:wallclock` at 180 s the process lived 34 and 46 s more (4.2 GB; endless loops
    over 100,000 stored tokens, MAIN1814 alike); cause not looked for; compare with the fleet's kill grace; 1
  - LOOPSUNSEEN — [digestion] `\def\x{{\hbox{a}\kern1pt\aftergroup\x}}\x` and `\def\x{a\cr\x}\halign{#\cr\x}` run to the time limit: no guard
    of ours sees them. Synthetic; 1
  - LEADERWIDTHVARIES — [math] one build gives two pages for 0709.4185 (60 Errors in its own `nath.sty`, then a cycle Fatal): the 24
    `ltx_leader` dashes are 0.528em wide in some runs, 0.083em in others (MAIN1810: 2 of 16 runs the first); cause not looked for; 1

## Notes

- CYCLELONGPERIOD stays open: only "a period at every check and no new low of the pending input for about 200 million tokens"
  would tell its loop from 2410.02434 and 2210.07754, which read that much; the gullet's ring starts again at each duty window,
  so the run and its low would have to live across the gaps.
- CYCLEPERSISTREST (c) and (d) are closed by PENDINGLOW: finite repeated data in memory is no loop, whatever its length or window.
  `perfect_kernel_batch108b`'s fixture holds a real loop now. (b) and (e) stay, and OD 538's finite counter loop of at most 10 boxes.
- An endless loop that eats a big store in memory ends later than before, with a Fatal of ours: a list of 8,192 × 10 boxes expanded
  again each turn went from 2 s to the box cap (26 s), 30 boxes for each of 131,072 tokens eaten to the box cap (20 s), a list of nested boxes to
  the memory fuse (123 s), 30 boxes for each of 100,000 tokens in a vertical list to the 180 s limit (row VLISTSLOW), where no page is written; so do a macro that
  eats 131,072 tokens in a formula and one that replays 65,536 boxes. No paper among 47 recorded with a loop Fatal.

## Closes

- CYCLESTOMACHDRAIN — the box guard's holds count from the last new low of the input pending in memory (`cycle_guard::PendingLow`, OD #538):
  2610.13704 converts, both drawings (8,456 and 12,616 equal points). Guards: the rows of
  `expansion-primitives/cycle_guard_{stored_path_replayed,items_in_an_argument,equal_items_in_memory}`, `cycle_guard::tests::a_store_eaten_falls_at_every_check_and_a_loop_settles`.
- CYCLESTOMACHDRAIN (LONG_TAIL) — the same; its recipe (the pushback length as `CycleGuard::push`'s backlog) compares tokens with
  boxes and is not what was built. Guard: the `eat` cell of `cycle_guard_equal_items_in_memory`.
- CYCLEARGBODY — the same; `expansion-primitives/cycle_guard_{figure,lines}_in_an_argument`.
