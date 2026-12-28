  - **`\subfile` in the main preamble no longer empties the document**: subfiles containing their own
    `\documentclass` and `\begin{document}`…`\end{document}` loaded before the main `\begin{document}` now execute
    their definitions and stop at `\end{document}` without prematurely closing the main document (matching `pdflatex`).
