  - **A display listing runs listings' `\lst@Init`/`\lst@DeInit`, so a document's hook on either takes effect.**
    `lstlisting`, `\lstinputlisting` and `\lstnewenvironment` now run them as the inline listing does: text added to
    `\lst@DeInit` follows each listing, as in pdflatex. OXIDIZED_DESIGN_DIVERGENCES #1240.
