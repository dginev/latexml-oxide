  - **A `\newminted` environment keeps a first code line that names its own `\begin`**: after `\begin{pythoncode}%`, a
    next line `\begin{pythoncode}` (or any line holding it) is the code's first line, kept with the commented-line
    Warning, where it was dropped with fvextra's Error; text on the `\begin` line itself, with no `%` after it, gets
    fvextra's Error however the `\begin` is spelled (`\begin {pythoncode} junk` no longer prints the `\begin` line as code). Guard
    `perfect_kernel_batchmintedrep::newminted_begin_line_is_told_by_its_line`.
