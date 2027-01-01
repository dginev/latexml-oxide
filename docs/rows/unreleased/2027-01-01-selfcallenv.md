## Rows

v0.8.2:

  - SELFCALLRING — [digestion] environments that begin themselves in a way `own_environment.rs::copies_another` cannot read end
    in `Fatal:Timeout:GroupLimit` with the text before them: a ring of two, a name from a macro, `\csname begin\endcsname`, a
    name as an argument, no environment of ours, a theorem (`theorem_runs_its_macros`), the saved end, `{tabular}` (it has
    no `\begin{tabular}` of its own). pdfTeX stops in each; 0.8.0 printed five of the eight. Repro
    `boxes-groups/environment_that_begins_itself_still_endless` (`\cell` 0 to 7). No paper seen; 2
  - ENVRENEWTOOTHER — [digestion] `\renewenvironment{description}{\begin{itemize}…}` or `{\begin{enumerate}…}`: LaTeX runs the
    document's list, ours keeps its own `{description}` and drops the document's code; the same by `\let` is right. A list's
    `\X` that begins another list needs what `runs_another_display` does for displays. Repro
    `list-structure/environment_renewed_to_another_list_red`. No paper seen; 1
  - BINDINGENVVIAOTHER — [bindings] a raw `\newenvironment{A}{\begin{B}…}` in a binding, to be compared with its class as
    IEEEtran's `{LaTeXdescription}` was: `lmcs_cls.rs`, `oup_authoring_template_cls.rs`, `siamart_cls.rs`, `wileynjd_cls.rs`,
    `ws_journal_cls.rs` (`latexml_contrib`), `beamer_cls.rs`, `svjour3_cls.rs`, `svmult_cls.rs`. A document's `\let\B\A` no
    longer loops where `{B}` is a list or a display. No paper seen; 1

## Notes

- A list whose end code alone runs `\end{X}` again (`\endX` = `\end{X}`) still ends in `Fatal:Timeout:PushbackLimit`, as
  pdfTeX stops ("input stack size"); `\X` = `\X` runs to the time limit, as pdfTeX does.

## Closes

- SELFCALLENV — IEEEtran's `{LaTeXdescription}` is LaTeX's `{description}`, saved before the class changes it
  (`ieeetran_cls.rs`), and an `\X` that runs `\begin{X}` again is no copy of another command (`copies_another`). Witness
  2102.08340. Guards: the rows of `class-bindings/ieeetran_lists_by_their_latex_names`,
  `class-bindings/ws_itemlist_taken_for_itemize`, `list-structure/environments_that_begin_themselves_stay_ours`,
  `list-structure/environments_let_to_wrappers_run_them_CONTROL`.
