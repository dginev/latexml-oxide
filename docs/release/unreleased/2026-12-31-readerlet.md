  - **A primed formula in a table keeps its cell after an old `gastex.sty`**: `\newcommand` and its siblings end their
    argument reading as LaTeX's do, so a tab mark a package left behind no longer closes the cell (a regression).
  - **A class of the document's own keeps its title block**: its `\newcommand{\@maketitle}` is taken, authors included.
