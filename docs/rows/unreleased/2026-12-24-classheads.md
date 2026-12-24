## Closes

  - TACTAGORDER (the head is tac.cls's own, "1.1. Definition." in small capitals; guards
    `class-bindings/tac_theorem_number_first`, `tac_own_theorems`)
  - TACSTATERMFONT (`\newtheoremrm`'s theorems are upright; same guards)

## Rows

LONG_TAIL:

  - SPBEGINTHEOREM — [theorem] a paper that redefines the Springer classes' `\@spbegintheorem` or `\@spopargbegintheorem` keeps the
    class's head (0903.3591); 1

## Notes

  - CLASSHEADS: `{theopargself}` sets a note as "Theorem 1 Paren." (llncs.cls `\@Opargbegintheorem`); ours prints "Theorem 1 (Paren)." (2102.03510).
  - CLASSHEADS: ar5iv.css draws every theorem head bold, so an italic or small-capital head shows its font only with LaTeXML.css.
  - CLASSHEADS: a caption that is a macro of a paper's copied class (`\def\hypcap{…}\spn@wtheorem{hyp}{\hypcap}`) is undefined: its `\def` is not read (synthetic).
  - CLASSHEADS: a theorem a llncs, svjour3 or svmult copy declares with `\spnewtheorem{x}[theorem]{…}` or `\newtheorem` stays undefined (synthetic).
  - CLASSHEADS: svjour.cls's "Claim." and "Proof." lack the stop where the class sets `\runinend` (0710.3184, 1011.2996, 1104.5632; none has a theorem).
  - CLASSHEADS: svmult copies that redefine `{question}` as a framed box get the class's plain theorem, as before (2302.02384, 2605.10553).
  - CLASSHEADS: svjour3 with `nospthms` prints `\newtheorem{x}{X}[section]` as "X 11" for "X 1.1"; babel's german does not rename `\examplename`.
