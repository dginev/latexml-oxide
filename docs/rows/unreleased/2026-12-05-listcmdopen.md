## Rows

- v0.8.1:
  - LISTCMDOPEN-PROOF — `\begin{proof}Start.\itemize\item Two.\end{proof} After.`: "After." stays inside
    `<ltx:proof>`, no diagnostic (main the same); pdflatex sets it after the proof. The macro-path `\endproof` runs
    before the `\endgroup` that ends the list, so `\end@proof` cannot close the proof (repro: review probe q03); 2
  - LISTCMDOPEN-SAMEEND — `\begin{itemize}\item A.\itemize\item B.\end{itemize}\item Gamma.\end{itemize} After.`:
    "Gamma." and "After." share one paragraph and 2 Errors (no "Lonely \item"); pdflatex 3 errors, two paragraphs: the
    erring `\end{itemize}` runs no `\endlist` `\par` here (review probe q01; main kept Gamma as item 2, clean); 1
  - LISTCMDOPEN-BALHOOK — `\AtBeginEnvironment{claim}{\itemize\item Pre.}` + `\AtEndEnvironment{claim}{\enditemize}`:
    2 Errors, 1 Warning, the claim ("Body.") after the list; pdflatex clean, the claim in the item (main the same;
    QA47REC's family; review probe q18); 2
  - LISTCMDOPEN-AFTERGROUP — `\AddToHook{env/quote/end}{Hooked.\aftergroup\foo}` with a bare `\itemize` open in
    the quote: `\foo`'s text lands inside the quote, after the list; pdflatex sets it after the quote. The hooks are
    read in the list's frame, whose end fires the `\aftergroup` and undoes the hook's local assignments (review probes
    c02, e02; main the same); 1
  - LISTCMDOPEN-HOOKOPEN — `\AddToHook{env/quote/end}{\begin{center}Cee.}` with a bare `\itemize` open in the quote:
    "Cee." twice (E=1 W=1); pdflatex 2 `!`, "Cee." once; base once. The end constructor reads the hooks-ran flag on
    the innermost environment frame (center's), not Y's (dialect.rs `environment_end_hooks_ran`; probe e07); 1
  - LISTCMDOPEN-GROUPEND — `\begin{center}\begingroup\enumerate\item A.\endgroup\end{center}` with an
    `env/center/end` hook: "Hooked." after the list; pdflatex prints it in the item ("1. A. Hooked."): the
    `\endgroup` ends the list here (`close_environment_frame`), in TeX only its settings (review probe c11; main
    the same); 1

## Notes

- LISTCMDOPEN-DIGEST: a `\end{Y}` met in `digest` of a token list (a constructor's argument) is not checked; only
  `digest_body` checks it, as for the `\left` and `$` recoveries.
- LISTCMDOPEN-ABSTRACT: `\begin{abstract}We show:\itemize\item One.\end{abstract}` gives 1 Warning naming
  `\lx@end@abstract` (main the same); pdflatex clean; XML right.

## Closes

- LISTCMDOPEN: an environment's `\end` ends a command-form environment (bare `\enumerate`, `\itemize`, `\description`,
  a theorem's command form, a raw `\list`) left open inside it, as TeX's group does (OD #1252, KNOWN_PERL_ERRORS #1411;
  guard `guard_rows::boxes_groups`, repros `boxes-groups/bare_list_ended_by_enclosing_end*`; RED
  `boxes-groups/bare_theorem_ended_by_enclosing_end` green). Narrows AR5IVOPEN: ar5iv #158 (math9706207, "`\end{proof}`
  unexpected") converts error-free.
