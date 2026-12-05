## Rows

- v0.8.2:
  - CYCLEINPUT — a box loop over an `\input` file's equal lines is called a cycle: `\setbox0\hbox{\input{eqh}}`
    with 40,000 lines of `a\hbox{}b\hbox{}%` ends in `Fatal:Stomach:Recursion` (a 4-box window held for 50,176
    boxes) where pdflatex is clean, base and head alike; a Mouth token's file position reaches the gullet's fingerprint
    (`gullet.rs:1837-1840`) but not the stomach's span salts. Fix: feed every file read's position into the span
    history, or sample the current Mouth line once the guard is active; no arXiv witness; 1

## Notes

- CYCLEOOMCAP: a loop the cycle guard cannot see ends in `Fatal:oom:alloc_failed` under `ulimit -v` alone, not the
  box cap (`--max-memory` gives `Stomach:MemoryBudget`).
