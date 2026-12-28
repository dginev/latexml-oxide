## Closes

- SUBFILEINPREAMBLE — `subfiles_sty.rs` now arms its fake `\begin{document}`/`\end{document}` across `\subfile` loads
  called in the main preamble (preserving `inPreamble`, scoping local body definitions to the subfile group, running the
  subfile's preamble outside the group, and restoring the real `\begin{document}`/`\end{document}` on exit; OD #1594,
  KPE #1702).
