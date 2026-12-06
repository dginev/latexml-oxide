  - **A theorem's start and end run as in LaTeX** (`\newtheorem`, amsthm, ntheorem, thmtools, llncs/sv, a class's own):
    `\lem` and `\endlem` are macros that `\begin{lem}` and `\end{lem}` run, so a wrapper over a captured start no longer
    loops to a `PushbackLimit` Fatal, and a wrapper, an etoolbox patch or a command hook of either keeps its text.
