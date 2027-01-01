## Rows

v0.8.2:

  - TITLEPAGEPRINTHIDDEN — a `{titlepage}` of the document's own that holds the abstract, in a document whose own `\title` and `\author` print: the
    print is lifted into the title block, which the HTML hides beside the `<titlepage>`, so title and authors are not on the
    page (0.8.0 alike). `settle_covers_beside_the_title` mends it only after a `\maketitle`. Repro
    `sectioning-frontmatter/titlepage_printing_setters_and_abstract_hide_the_title.tex`; no paper seen; 1

  - COVERFLOATABSTRACT — a hand-set cover in `{center}` holding a float, before the abstract: the cover lines beside the float
    stand after the abstract in the HTML, as without `\titlepage` (0.8.0 alike). Minimal input:
    `\begin{center}A\begin{figure}[h]X\end{figure} B\end{center}\begin{abstract}C\end{abstract}`; no paper seen; 1
