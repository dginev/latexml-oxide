  - **Inline listings keep their code**: `\begin{lstinline}` is `\lstinline` in a group, as in LaTeX, and no longer loses
    what follows; `\lstinline` over a line end in an `align` or `tabularx` is whole (a regression), the line end a space.
  - `escapeinside=!`, without a closing character, installs no escape, as in listings: each `!` is printed.
