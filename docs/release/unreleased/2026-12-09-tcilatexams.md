  - **Scientific Word's tcilatex.tex defines its `\Q…` fractions, `\stackunder` and `\Sb … \endSb`** where each was an
    undefined-command error: `\QATOP{n}{2}`, `\QATOPD\{ . {a}{b}`, `\QDABOVE{1pt}{a}{b}` are the file's `\atop`,
    `\…withdelims` and `\above` fractions whatever was loaded first; `\stackunder`, `\sum\Sb j=1 \\ j\neq i \endSb`
    (a two-row script), `\overarrow` and `\underarrow` only when no AMS package (amsmath, amstex, amsgen) came before
    `\input{tcilatex}` and the paper's own copy loads no amsmath, as the file's guard decides, so an author's later
    `\newcommand` of these names stands.
