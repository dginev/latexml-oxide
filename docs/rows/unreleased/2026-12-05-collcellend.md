## Rows

- v0.8.2:
  - COLLCELLSUPERTAB — a supertabular's `\@currenvir` is `table` (supertabular_sty.rs `\@supertabular@start` opens
    `\begin{table}`), so `\end{supertabular}` never ends a collcell-collected last cell: `{cC} d & f \\ g & h
    \end{supertabular}` gives 1 Error and `[h` (pdflatex clean, "[h]"; base `[h` silently). Fix: give the body TeX's
    `\@currenvir`; audit deluxetable_sty.rs, float_sty.rs, aas_support_sty.rs, emulateapj_cls.rs. RED
    `alignment-bindings/collcell_supertabular_last_cell_at_end_supertabular_red`; 1
  - COLLCELLPAIR — the same-name rule (OD #1220) cannot pair an own-name `\end` hidden in a macro
    (`\newcommand\stoptab{\end{tabular}}` in a nested `tabular`) or an own-name `\begin` that opens no table
    (`\string\begin{tabular}`): the collected cell runs to the end of input with an Error where pdflatex is clean
    (base lost the `]` silently). Probes `scratch_COLLCELLEND/r2/m/m02*`,
    `scratch_revCOLLCELLEND2/p/r13_string_begin.tex`; 1

## Notes

- COLLCELLTEX: an `array`'s Math `tex` attribute shows the `\\` that collcell inserts before the end.
