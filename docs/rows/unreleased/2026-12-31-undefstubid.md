## Rows

v0.8.2:

  - GULLETFORLISTFALSEPOSITIVE — [diagnostics] `\@for` over a macro list of 20,000 items ends in
    `Fatal:Timeout:Recursion`, a window of 2 tokens (0.8.0 too); pdflatex is clean; 1
  - WARNINGFLOODCAP — [diagnostics] nothing bounds repeated Warnings (2509.22524's loop: 764,431, a 154 MB log, before
    UNDEFSTUBID). Perl has `MAX_WARNINGS`, unset by default (`Common/Error.pm:378-391`, `Fatal('too_many_warnings')`); 1

## Notes

  - CYCLEMOUTHPOS (FINITEREPEAT): long equal runs of undefined names are stopped too, now that the stub is one box:
    from 2,500 turns of a sentence in one long paragraph (3,000 with `\hbox{a}` in it, before UNDEFSTUBID too), 14,000
    `\item`s (20,000), 30,000 one-name paragraphs (40,000) and 3,700 paragraphs of 26 names. 0.8.0 is clean on the first
    and the last (its windows ended at 10 boxes, ours at 32). pdflatex stops at 100 errors only within one paragraph: it
    finishes the other three. No paper seen. The row's rule must still stop `\loop\input{row}\iftrue\repeat`, whose
    Mouth is a new one at each turn.
  - CYCLEFATALTEXT: the words before a loop in the body are lost with the cycle Fatal
    (`cycle_guard_undefined_names_in_the_body`: 39 bytes of XML without "Text."), on 0.8.0 too; cause not looked for
    (SALVAGEFLOOR, v0.8.2).
  - CYCLESTOMACHDRAIN (LONG_TAIL): 20,000 identical `\item`s held in a macro argument (`\wrap{…}`) stop as a loop too;
    passing the pushback length to `CycleGuard::push` is unsafe as written (`w` is in boxes, the pushback in tokens): it
    needs the lowest length per window.
  - UNDEFSTUBID: an endless loop whose turns each digest one equal box (`\def\x{\undefinedA\x}\x`, `{\undefinedA}`,
    `\mbox{\undefinedA}`) is a uniform run, which the box guard exempts: it ends at the box, memory or time limit, on
    0.8.0 too and with `\hbox{a}` for the undefined name.
