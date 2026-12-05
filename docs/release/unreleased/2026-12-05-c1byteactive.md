  - **A C1 byte under `[utf8]` that the document makes its own** (`\catcode` then `\def` or `\newcommand`, as legacy
    Mac Roman sources do) stays the active character utf8.def makes it, so the document's definition prints instead of
    an error and a control character. `\newcommand` defines any active character, as LaTeX does; `\renewcommand` and
    `\providecommand` ask about its control symbol, as LaTeX does.
