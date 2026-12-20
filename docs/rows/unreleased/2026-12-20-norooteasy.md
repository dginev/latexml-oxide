## Rows

LONG_TAIL:

  - INCLUDEPAR — [kernel] a document `\include` ends no paragraph: latex.ltx:9592,9615,9618 `\clearpage` before and
    after the file, ours (sect11.rs `\include`) and Perl's (`Input`) none. Minimal:
    `Before words.\include{bj}After words.` with `bj.tex` "Chapter words.": pdflatex three pages; ours
    `<p>Before words.Chapter words.` (words glued). SHARED; found by NOROOTEASY's repro; corpus count not taken.
