## Closes

  - ENDCURRENVIR (rc2 regression, no row of its own: a pre-2020 class's `\enddocument` erred "\begin{} ended by
    \end{document}" since its `\document` ended `\begin`'s group, leaving `\@currenvir` empty;
    OXIDIZED_DESIGN_DIVERGENCES 1498; guard rows `macro-state/currenvir_is_document_at_top_level.tex`)

## Rows

LONG_TAIL:

  - CLASSDOCPARA — [kernel] after a class `\document` whose `\endgroup` ends `\begin{document}`'s group (biometrika.cls
    :1720, 1904.09632), a blank line no longer ends the paragraph: `Hello.` + blank line + `Body.` is one `<p>` where
    pdflatex sets two (also 0.8.0; not root-caused; trigger: the ENDCURRENVIR repro plus a second
    paragraph); 2
  - CLASSDOCENDGROUP — [kernel] under a 2020+ kernel (no latexrelease) the same class `\document` is pdflatex's
    "Extra \endgroup" (latex.ltx `\@execute@begin@hook` already ended the group for `document`); ours reports none; 1
