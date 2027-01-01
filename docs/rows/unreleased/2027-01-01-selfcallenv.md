## Rows

v0.8.2:

  - ENVRENEWTOOTHER — [digestion] `\renewenvironment{description}{\begin{itemize}…}` or `{\begin{enumerate}…}`: LaTeX runs the
    document's list, ours keeps its own `{description}` and drops the document's code; the same by `\let` is right. A list's
    `\X` that begins another list needs what `runs_another_display` does for displays. Repro
    `list-structure/environment_renewed_to_another_list_red`. No paper seen; 1
  - ENVLETIGNORED — [digestion] a document's `\let\abstract\foo`, `\let\verse\foo` or `\let\figure\foo` is not followed:
    `\begin{X}` is ours and the text and code of `\foo` are lost without a message (0.8.0 too). `copies_another` asks only
    names with both lock marks (`names_document_command`); other constructor environments not tried. Repro
    `macro-state/environment_let_to_a_macro_ignored_red`. No paper seen; 1
  - BINDINGENVVIAOTHER — [bindings] a binding's environment written as `{\begin{B}…}`, to be compared with its class
    as IEEEtran's `{LaTeXdescription}` was: `lmcs_cls.rs`, `oup_authoring_template_cls.rs`, `siamart_cls.rs`,
    `wileynjd_cls.rs`, `ws_journal_cls.rs`, `kluwer_cls.rs` (`latexml_contrib`), `beamer_cls.rs`, `svjour3_cls.rs`,
    `svmult_cls.rs`, and `\tablenotes` of `threeparttable_sty.rs` (a `\list` of its own, threeparttable.sty:258-272;
    after `\let\itemize\tablenotes` a `[para]` is printed). A document's `\let\B\A` keeps our `{B}` and drops the rest
    of `\A`: under `ws-ijmpa`, `\let\enumerate\romanlist` prints "1." for "(i)". Where the document reaches `\A` by a
    macro (`\def\foo{\itemlist}\let\itemize\foo`) or patched it (`\appto\itemlist{…}`), the text is its own and the
    loop a `Fatal:Timeout:GroupLimit`. Cure: call the saved list (`ieeetran_cls.rs`). No paper seen; 1
  - RHAIORIGIN — [bindings] a definition of a runtime `.rhai` binding has origin `File`, not `Binding`
    (`converter.rs`, `binding/content.rs`), so a `DefMacro("\\mylist", "\\begin{itemize}")` there and the document's
    `\let\itemize\mylist` end in `Fatal:Timeout:GroupLimit`, where 0.8.0 printed the list and a compiled binding does.
    No paper seen; 1

## Notes

- A document's environment that begins itself ends in `Fatal:Timeout:GroupLimit` (`\endX` = `\end{X}`:
  `Fatal:Timeout:PushbackLimit`) with the text before it, in every spelling; pdfTeX stops in each, 0.8.0 printed our list for some.

## Closes

- SELFCALLENV — IEEEtran's `{LaTeXdescription}` is LaTeX's `{description}`, saved before the class changes it
  (`ieeetran_cls.rs`), and a copy of a command of ours whose text begins `{X}` leaves `{X}` ours (`copies_another`). Witness
  2102.08340. Guards: the rows of `class-bindings/ieeetran_lists_by_their_latex_names`,
  `class-bindings/ws_itemlist_taken_for_itemize`, `list-structure/environments_let_to_wrappers_run_them_CONTROL`.
