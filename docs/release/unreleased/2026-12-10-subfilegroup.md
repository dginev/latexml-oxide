  - **`\subfile` loads its file inside a group, as subfiles.sty does**: a `\newcommand` made in a subfile no longer
    outlives it (used after the subfile it is undefined, an error, as in LaTeX), while `\gdef`, `\global`, new counters,
    theorems and labels stay. A list or other environment a subfile leaves open now ends where the subfile ends, so the
    rest of the document is no longer set inside it. A subfile whose `\begin{document}` has no `\end{document}` ends
    there too, and `\subfix` is defined. The group covers the subfile's text, not its own preamble: a package that
    preamble loads stays defined for the rest of the document, as before. A `\subfile` in the main preamble used to load
    a file of definitions no longer makes them available to the document, as in LaTeX: load such a file with `\input`.
    A `\section` after `\appendix` that lands inside a list item is a section of the appendix there, where it was an
    error (OXIDIZED_DESIGN_DIVERGENCES #1288). Guards: `perfect_kernel_batchsubfilegroup`.
