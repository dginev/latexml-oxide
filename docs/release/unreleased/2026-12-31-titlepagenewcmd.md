  - **A thesis class that defines its title block inside `\maketitle` keeps its title page**: `\newcommand\@maketitle`
    under `report`, `book` or `article[titlepage]`, where LaTeX defines no `\@maketitle`, defines it again; the degree,
    program and committee lines are back (a regression against 0.8.0).
