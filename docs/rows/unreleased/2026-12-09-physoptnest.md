## Rows

v0.8.2:

  - PHYSDARGPAR — physics' `d()`/`d||` arguments and `\qty[…]` have no `\par` bound: `A $\qty(a$ text.` + blank
    line reads past `\end{document}` (1 Error); pdflatex stops at the `\par`; 1
  - PHYSOPTMOUTHMSG — a physics `[…]` running away in a constructor's argument (`$\mathbf{\Pr[a[b]} + z$`,
    `$\frac{\Pr[a[b]}{c}$`) reports "File ended while scanning use of \opbraces " where TeX says "Argument of
    \opbraces  has an extra }" (OD #1265); 1
  - PHYSOPTREVBRACE — a physics `o` argument whose stripped outer group holds a `]` reverts unbraced: `$\Tr[{x]}]$`
    (pdflatex "Tr[x]]") reverts as `\Tr[x]]`, which reads back as `\Tr[x]` and a `]`; 1
  - PHYSDVBRACE — physics' `\dv` reads a `}` where its function argument should be as an empty function, with no
    Error, and the enclosing group closes after the next argument: `$\sqrt{\dv[a]}{f}{x} + y$` (pdflatex "Argument of
    \derivative  has an extra }" and 5 more) converts with 0 Errors and reverts `{\sqrt{\derivative[a]{}}{f}}{x}+y`; 1

## Notes

- PHYSEXPBRACKET: also the nested form, `$\exp[[a]b](y)$` a power (pdflatex "exp[[a]b](y)"); base read no power
  there, by accident of its first-`]` reading.
- PHYSEXPBRACKET also covers the power's reversion: `$\det[\fat{h}]$` (`\newcommand{\fat}[1]{F(#1)}`) reverts as
  `\det[F(h)]`, `\exp` and `\Pr` alike, where `\Tr[\fat{h}]` keeps `\fat`: operatorP's no-argument branch puts the
  power back as raw digested tokens (physics_sty.rs:804-815).

## Closes

- PHYSOPTNEST: physics' `o` arguments (`\opbraces`, `\trigbraces`, the `\dv`/`\pdv`/`\dd` degrees) are read by the
  kernel's ltcmd `o` reader: nested brackets pair, one outer group is stripped, spaces are skipped, and a runaway
  errs as TeX does and keeps its text (OD #1265, KPE #1418). Guard `guard_rows::parameter_conditional`, rows of
  `physics_optional_argument_pairs_nested_brackets.tex`, `physics_optional_argument_runaway_keeps_its_text.tex`,
  `physics_optional_argument_runaway_at_the_end.tex`; `perfect_kernel_batchphysoptnest::*` (an extra `}`).
