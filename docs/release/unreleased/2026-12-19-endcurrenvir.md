  - **An older class's own `\enddocument` no longer errs.** `\@currenvir` reads `document` at the top level, as in
    LaTeX, so a class whose `\document` ends `\begin`'s group no longer reports "\begin{} ended by \end{document}".
    Guard rows in `macro-state/currenvir_is_document_at_top_level`.
