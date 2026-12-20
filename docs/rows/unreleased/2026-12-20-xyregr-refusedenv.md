## Rows

LONG_TAIL:

  - REFUSEDTHMRAN — [kernel] OD #647 searches a theorem's `\X` though it ran: `\newtheorem{thm}{Theorem}`
    `\let\oldthm\thm \def\thm{{\def\foo{TT}}\oldthm}` then `\begin{thm} got:\foo. \end{thm}`: pdflatex `!` Undefined
    control sequence, "got:."; ours "got:TT." and 0 Errors (base alike). sect01.rs runs `\thm` (`\lx@env@indirected`)
    but `begin_environment_by_macro` (mod.rs) pushes `thm` as searchable; fix: a name whose `\X` ran that way is
    searched only through `\lx@dropped@X`. Re-review XYREGR REFUSEDENVCURRENVIR r2 t1; 1

  - REFUSEDBEGINGATEDEAD — [kernel] OD #647's `\begin` gate counts a `\def\@currenvir` it reads by spelling, also inside
    `\iffalse…\fi` or in a helper a wrapper only `\let`s (no conditional skip; `handed_to` queues every CS a body names):
    a kernel-`\begin` wrapper with `\iffalse\def\@currenvir{#1}\fi`, then a hand-set `\@currenvir{thebibliography}`: pdflatex
    1 `!` "Text 7 end."; ours "Text V. 7. end.", 0 Errors (base 1). Re-review XYREGR REFUSEDENVCURRENVIR r3 a1, a2; 1
  - REFUSEDBEGINREACH — [kernel] the gate's walk misses a 2.09 `\begin` reached through `\@nameuse`, a `\csname` built from a
    macro, `\expandafter\def\csname @currenvir\endcsname`, or past its 64-macro cap: pdflatex "V. 134."; ours an undefined
    `\volume` Error (base alike). Re-review XYREGR REFUSEDENVCURRENVIR r3 a4, a5, a7, a8; 1
  - REFUSEDHANDSET209 — [kernel] under a real 2.09 `\begin`, a hand-set `\@currenvir` reads as an open environment: pdflatex 1 `!`
    "Text 7 end."; ours "Text V. 7. end.", 0 Errors (base 1). Re-review XYREGR REFUSEDENVCURRENVIR r3 a9; 1

## Notes

  - REFUSEDGROUPLOCAL (xyregr.md) also has a `\begingroup…\endgroup` form, which a brace-depth counter misses:
    `\renewenvironment{thebibliography}[1]{…\begingroup\def\foo{GL}\endgroup\list…}` then `got:\foo.` in the body:
    pdflatex `!` Undefined control sequence, ours "got:GL." (re-review XYREGR REFUSEDENVCURRENVIR r2 t2).
