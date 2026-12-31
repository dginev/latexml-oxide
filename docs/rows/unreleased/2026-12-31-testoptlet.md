## Rows

v0.8.2:

  - STALELETOTHERS — [expansion] after a tab mark a list peeked, the first primed cell of an environment whose own binding
    reads its options still ends early: `tabulary`, `tabu`, `xltabular` (14 Errors, the text after lost), `supertabular`,
    `blockarray`, `pNiceMatrix`, physics' `\mqty`, `IEEEeqnarray`, `IEEEeqnarraybox`, and `align` first in a theorem (2-4
    Errors each); pdflatex 0, 0.8.0 0. No paper seen. Fix: `\lx@let@tabarray@peek` or a `\let` in each, after
    `\meaning\@let@token` in pdflatex; 1
  - TESTOPTLETDEFINERS — [expansion] optional readers LaTeX lets and ours does not: etoolbox's `\newrobustcmd`, an active
    character's `\newcommand"[1][]`, a direct `\@xargdef`, an xargs macro with a second optional argument, mathtools'
    `\newcases` and `\newgathered` (2-3 Errors each before `align` with a prime; pdflatex 0, 0.8.0 0). No paper seen.
    Fix: give each its `\@protected@testopt` call (`TestoptCall`), and `end_declarator_read` to the last two; 1

  - PEEKCONDITIONAL — [expansion] a macro that looks with `\@ifnextchar` just before `\if…`, `\else` or `\fi` leaves that token in
    `\@let@token` (sect13.rs `let_peeked_token`), and a branch skipped later that names it (`\futurelet\@let@token\chk` in
    `\ifdraft…\fi`) ends early or never: 1 Error, the text after lost; pdflatex 0, 0.8.0 the same. No paper seen. Fix: the
    clause of `let_optional_peek`, or the lets our `\textbf` and `\section` lack (STALELETCOMMANDS); 1

## Notes

- STALELETCOMMANDS covers a macro inside the command's argument too (`\section{\BM[x]}`, `\footnote`, `\parbox`,
  `\emph`): the argument's group ends the macro's let, and the command's own is missing.
- A macro body stored by one `\expandafter` step and run later peeks nothing here, as before; pdflatex peeks when it runs.
- What the peek saw is left as `\relax` where it is a column end (`&`, `\cr`, `\crcr`, `\span`): left as it is, it ends
  the cell where LaTeX's own next peek is one ours lacks (hyperref's `\subequations`; 2312.10816). So `align` or `split`
  directly in an environment that opened on a tab stays silent where pdflatex errs, as before.
- A conditional the peek saw is left as `\relax` too, for the same reason (`\x\fi`; tex.web §494). Guard: row
  `kernel-alignment/optional_argument_macro_before_a_conditional_CONTROL`.
- Dead end: letting before a macro's arguments once: twoopt's second `[` is peeked for too (twoopt.sty:92-98).

## Closes

- STALELETTESTOPT — a macro of `\newcommand\BM[1][]` leaves the token it peeked in `\@let@token` where LaTeX's
  `\@protected@testopt` does (`runs_testopt_peek`, `expandable.rs`): 1611.08231 4 -> 0 Errors. Guards: rows
  `kernel-alignment/{stale_let_token_is_relet_by_an_optional_argument_macro,optional_argument_macro_leaves_the_token_peeked}`,
  `optional_argument_read_without_testopt_lets_nothing_CONTROL`.
- STALELETRESIDUAL — `tabular`, `tabular*`, `array`, `tabularx`, amsmath's matrices, `cases`, `aligned`, `alignedat` and
  mathtools' starred matrices and gathered family leave what their opening leaves in LaTeX. Guards: rows
  `kernel-alignment/stale_let_token_is_relet_by_{a_table_position,an_amsmath_array}`,
  `{environment_option_before_a_tab_leaves_no_column_end,environment_option_before_a_tab_in_ieeeeqnarray,aligned_opening_with_a_tab_leaves_relax}_CONTROL`.
