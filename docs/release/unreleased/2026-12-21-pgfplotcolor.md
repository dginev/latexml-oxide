  - **pgfplots keeps a plot's colours**: a bare colour (`\addplot[red]`, `red!50!black`), the default cycle list's
    colours, an arrow (`->`) and any other key pgfplots hands on to tikz were dropped without an error and the curves
    drawn black; a misspelt key now raises pgf's own "I do not know the key" error, as in pdflatex.
