## Rows

LONG_TAIL:

  - REFUSEDTHMRAN — [kernel] OD #647 searches a theorem's `\X` though it ran: `\newtheorem{thm}{Theorem}`
    `\let\oldthm\thm \def\thm{{\def\foo{TT}}\oldthm}` then `\begin{thm} got:\foo. \end{thm}`: pdflatex `!` Undefined
    control sequence, "got:."; ours "got:TT." and 0 Errors (base alike). sect01.rs runs `\thm` (`\lx@env@indirected`)
    but `begin_environment_by_macro` (mod.rs) pushes `thm` as searchable; fix: a name whose `\X` ran that way is
    searched only through `\lx@dropped@X`. Re-review XYREGR REFUSEDENVCURRENVIR r2 t1; 1

## Notes

  - REFUSEDGROUPLOCAL (xyregr.md) also has a `\begingroup…\endgroup` form, which a brace-depth counter misses:
    `\renewenvironment{thebibliography}[1]{…\begingroup\def\foo{GL}\endgroup\list…}` then `got:\foo.` in the body:
    pdflatex `!` Undefined control sequence, ours "got:GL." (re-review XYREGR REFUSEDENVCURRENVIR r2 t2).
