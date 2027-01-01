  - **Inline listings keep their code**: `\begin{lstinline}` is `\lstinline` in a group, as in LaTeX; `\lstinline` over a
    line end in an `align` or `tabularx` is whole (a regression), the line end a space there and in any argument.
  - **`escapeinside=!`**, without a closing character, installs no escape, as in listings: each `!` is printed.
