## Closes

  - LIPICSMETAMARKS (the lipics/oasics event, series and copyright setters were eleven document notes, a row of hover
    daggers: now one `copyright` pubnote composed as the class's `\copyrightline` prints it, and the event DOI;
    `\titlerunning`/`\authorrunning` dropped; OXIDIZED_DESIGN_DIVERGENCES #1321)

## Rows

v0.8.2:

  - LIPICSDOIABSTRACT — [frontmatter] lipics-v2021 prints the event DOI ("Digital Object Identifier 10.4230/LIPIcs.…")
    at its `{abstract}`'s end (lipics-v2021.cls:437-442), testing `\hideLIPIcs` there; the binding keeps it where a
    `\maketitle` ran and tests the hide flag at the document's end: `\documentclass{lipics-v2021}…\EventAcronym{CX}
    \EventYear{2020}\ArticleNo{3}\begin{document}\begin{abstract}A.\end{abstract}` keeps no DOI (no `\maketitle`);
    `…\maketitle Body.` keeps one the PDF does not print (no `{abstract}`); `…\maketitle\begin{abstract}A.\end{abstract}
    \hideLIPIcs` drops the one the PDF prints; synthetic; 1
  - LIPICSFOOTSPELL — [frontmatter] the binding finds the copy's footer by the literal needles
    `\let\@oddfoot\copyrightline` and `\def\copyrightline{` (lipics_cls.rs:426-431), so a copy spelling them
    `\let\@oddfoot = \copyrightline`, `\let \@oddfoot\copyrightline` or `\newcommand\copyrightline{…}` gets no block,
    losing the holder, licence, series and publisher lines the PDF prints; all 124 census copies use the literal
    spellings; fix: `class_code_lets(text, "\\@oddfoot", "\\copyrightline")` (shipped_class.rs), and `\newcommand*?` for
    the body; synthetic; 1
  - LIPICSEVENTLOGO — [frontmatter] `\EventLogo{file}` (the event's logo the class sets in the footer's corner,
    lipics-v2021.cls:136-141) is stored and not shown; witnesses 1802.10566, 2212.02345, 2303.00109 (3 of the 131
    lipics/oasics census papers); fix if wanted: an `\includegraphics` line in the `copyright` pubnote; 1
