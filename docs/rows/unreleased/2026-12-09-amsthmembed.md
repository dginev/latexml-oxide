## Rows

v0.8.2:

  - AMSTHMEMBEDMARKUP — [binding] a class copy that inlines amsthm 2.20's raw `\newtheorem` and `{proof}` replaces the
    amsthm binding's, so a proof is a trivlist item tagged "Proof." where Perl (through OmniBus) gives `ltx:theorem
    class="ltx_proof"`, and its theorems lose their ltx:theorem markup; minimal
    `tools/perfect_kernel/repros/class-bindings/amsthm_inlined/class_copy_inlining_amsthm.tex`; witnesses math0512035,
    1209.0223 (276 papers: icmart, emsprocart, irmaems, icm2010, ws-rv975x65 copies). Options: reload the binding's
    definitions after the class, protect the binding's definers, or accept; a root-causer first; the text matches the
    PDF, only the markup differs (inflow rule: markup alone → v0.8.2); 3

  - AMSTHMEMBEDPATCH-END — [expansion] the xpatch recipe that numbers every display
    (`\xpatchcmd{\[}{$$}{\begin{equation}}`
    + `\xpatchcmd{\]}{\dollardollar@end}{\end{equation}}`) leaves `\[ a+b \]` unnumbered with 0 Errors ("CLOSE
    FAILED"), where pdflatex prints "(1)": our `\]` is `\lx@end@display@math`, with no `\dollardollar@end` for the
    patch to find (latex.ltx's `\] ` ends in it); synthetic only, no census paper patches `\[`; repro
    `class-bindings/amsthm_inlined/display_numbered_by_a_patch.tex`; 3

LONG_TAIL:

  - ETBPATCHCAT — [expansion] etoolbox's `\patchcmd` rescans the patched body under the internal catcode table
    (`latexml_package/src/package/etoolbox_sty.rs:1633`, `mouth::tokenize_internal`), not the current one: with `$` at
    catcode 12, pdflatex reports "PATCH FAILED" (TL 2025 and legacy) while ours applies the patch and takes the success
    branch; same output on the probe, a failure branch with content would diverge; synthetic only; 1

## Notes

- AMSTHMEMBEDROBUST (pre-existing): our `\[` and `\]` are not robust and do not test the mode, so `$a \[ b \] c$`
  (pdflatex 2 `!`; ours 1 Error), `$x\mbox{ and \[ y \] }z$` and `\mbox{In \[ a+b \] box.}` (pdflatex 1 `!` each; ours
  0) and
  `\begin{equation} a \]` (pdflatex 1 `!`, "\begin{equation} ended by \end{document}"; ours 0, the display closed) are
  accepted where LaTeX's `\@badmath` errs; so is `\[ c \]` as a plain `\halign`
  cell (pdflatex 1 `!`, ours 0). An Error count alone, no content lost.
- A patch that removes or splits `\[`'s `$$` (`\patchcmd{\[}{$$}{}`, `{$\relax$}`) applies here, as on LaTeX 2004, and
  errs once at `\]` as LaTeX 2004 does (legacy-TL oracle 1 `!`); on TL 2025 etoolbox's patch fails on the robust `\[`
  (0 `!`).
- `\expandafter\@gobbletwo\[` leaves `$\lx@mathdisplay@hook`: 2 Errors (legacy-TL 3 `!`, TL 2025 0: its robust `\[`
  survives the gobble).
