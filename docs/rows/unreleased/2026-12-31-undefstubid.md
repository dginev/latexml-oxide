## Rows

v0.8.2:

  - CYCLESOURCEPROGRESS — [diagnostics] the stomach's cycle guard stops a long finite run of identical source lines as
    a loop: 20,000 equal `\item`s or `\section`s, 60,000 lines of `\hbox{a}a` (pdflatex sets each), or 60,000 of
    `\undefinedX a` (as on 0.8.0; not between pull request 1621 and UNDEFSTUBID; pdflatex stops at 100 errors). Rule: while a Mouth open before the run advances, the hold does not count, with a
    serial per Mouth (`\loop\input{row}\iftrue\repeat` must still stop); 2
  - GULLETFORLISTFALSEPOSITIVE — [diagnostics] `\@for` over a macro list of 20,000 items ends in `Fatal:Timeout:Recursion`,
    a window of 2 tokens (0.8.0 too); pdflatex is clean; 1
  - WARNINGFLOODCAP — [diagnostics] nothing bounds repeated Warnings (2509.22524's loop: 764,431, a 154 MB log, before
    UNDEFSTUBID). Perl has `MAX_WARNINGS`, unset by default (`Common/Error.pm:378-391`, `Fatal('too_many_warnings')`); 1

## Notes

  - CYCLESTOMACHDRAIN (LONG_TAIL): 20,000 identical `\item`s held in a macro argument (`\wrap{…}`) stop as a loop too;
    passing the pushback length to `CycleGuard::push` is unsafe as written (`w` is in boxes, the pushback in tokens): it
    needs the lowest length per window.
  - UNDEFSTUBID: an endless loop whose turns each digest one equal box (`\def\x{\undefinedA\x}\x`, `{\undefinedA}`,
    `\mbox{\undefinedA}`) is a uniform run, which the box guard exempts: it ends at the box, memory or time limit, on
    0.8.0 too and with `\hbox{a}` for the undefined name.
