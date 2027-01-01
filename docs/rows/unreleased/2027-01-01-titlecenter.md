## Rows

v0.8.2:

  - TITLEPAGEPRINTHIDDEN — a `{titlepage}` of the document's own that holds the abstract, in a document whose own `\title`
    and `\author` print: the print is lifted into the title block, which the HTML hides beside the `<titlepage>`, so title
    and authors are not on the page (0.8.0 alike). `settle_covers_beside_the_title` mends it only after a `\maketitle`. Repro
    `sectioning-frontmatter/titlepage_printing_setters_and_abstract_hide_the_title.tex`. The word test
    (`lift_titlepage_out`, `settle_covers_beside_the_title`) also counts the abstract's words and passes a title without words
    (`$E=mc^2$`): leave `ltx:abstract` out of what is printed, and take a field without words as not printed; one function for
    both. RED `sectioning-frontmatter/titlepage_abstract_holds_the_titles_words.tex`; no paper seen; 1

  - COVERFLOATABSTRACT — a hand-set cover in `{center}` holding a float, before the abstract: the cover lines beside the float
    stand after the abstract in the HTML, as without `\titlepage` (0.8.0 alike). Minimal input:
    `\begin{center}A\begin{figure}[h]X\end{figure} B\end{center}\begin{abstract}C\end{abstract}`; no paper seen; 1

  - COVERBOXTWICE — a cover typed by hand inside `{center}` or a minipage (`\begin{center}\begin{titlepage}{\bf Title}\\ Author…`)
    beside `\title` and `\author`: the page shows both twice; 0.8.0 once. So does one where a single name differs ("A. Able"
    for "Ann Able") and the abstract is inside. Cure: the word test decides for demoted pages too; pages with cover marks
    (cond-mat9409092) keep today's path. RED `sectioning-frontmatter/titlepage_typed_by_hand_in_a_box_shows_the_title_twice.tex`;
    none among 4,434 papers scanned; 1

  - TITLEPAGEINSECTION — a `{titlepage}` with an abstract inside `{center}` inside a section ends the section and leaves a
    `<titlepage>` after it, which the schema refuses, now without an Error. No paper seen; 1
