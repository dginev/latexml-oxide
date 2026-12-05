## Rows

- v0.8.2:
  - EQDD-REOPENLABEL — a `\label` in an `{equation}` reopened after a `$$ … $$` intertext names the wrong number: TeX's
    `\@currentlabel` (empty after `\mathdisplay`'s `\global\let\df@label\@empty`, amsmath.sty:2800) gives `()` or `(??)`
    where ours shows `(S0.Ex3)` unsectioned (base `(1)`) or the next equation's number. Probes
    `scratch_revEQDDEMPTYNUM/q/q01.tex`, `q18.tex`, `scratch_revEQDDEMPTYNUM2/q/r05.tex`, `r09.tex`; 1
  - EQDD-TAGINV — after a nested display, amsmath's push inverts `\iftag@` (amsmath.sty:2905), so a later `\tag`/`\tag*`
    in the outer equation raises "Multiple \tag" and pdflatex prints the number; ours prints the tag and every later
    equation is one below pdflatex. Probes `scratch_revEQDDEMPTYNUM3/q/s11.tex` D, `s03.tex` C; 1
  - EQDD-NESTALIGN — an `{align}`/`{gather}`/`{multline}`/`eqnarray` in an `{equation}`'s `\parbox` drops the outer
    number, and a `\[` in an align cell drops row 2's (1) (base the same; pdflatex prints them). Probes
    `scratch_revEQDDEMPTYNUM3/q/s05.tex`, `s06.tex`; 1

## Notes

- EQDD-INNERNUM: an `{equation}` in a footnote inside the intertext gets (3) where pdflatex prints (4) (q07);
  `$$ \begin{eqnarray} … $$` (q10); the label half of the inner-counter quirk (`s09` H, `s04` b).
- EQDD-TAGKEEP: a `\tag*{S}`/`\tag{A}` before a text intertext is lost (q03, q11); EQDD-ALIGNSTAR, EQDD-NONUMBER as
  in the batch report; EQDD-DMRENEW: a document `\renewenvironment{displaymath}` still clears (r06, the binding is
  locked); EQDD-NESTGUARD: no guard row for a nested `{equation}` (`x = \parbox{3cm}{\begin{equation} a=b
  \end{equation}} c=d`).
