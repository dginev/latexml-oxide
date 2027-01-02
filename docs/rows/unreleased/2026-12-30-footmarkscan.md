## Rows

v0.8.1:

  - FOOTMARKSCANIOPART — [binding] `is_footnote_number` (`iopart_cls.rs` ~:53) is a second copy of the look FOOTMARKSCAN
    removed: it expands the whole `[…]` of iopart's `\footnote`, so one left open to the document's end is 101 Errors and a
    Fatal: `\documentclass{iopart}\newcommand\tfn[1]{\footnote[{#1}]{T}}\begin{document}A\tfn{(b run\end{document}`.
    Plan: make `read_footnote_number` (`latex_constructs/mod.rs`) public and call it there. No paper known; 1

## Notes

- FOOTMARKNOBRACKET, EXPANDTHETOKS and AATABLEFOOTMARKLONG stay as they are (`LONG_TAIL.md`).
- FNMK: `[\relax 2]` and `[\value{nosuch}2]` are no longer read as the number 2, but still print "2" as a mark given as it
  stands; pdflatex prints the mark 0 and a "2" in the text. The rest of the row is unchanged.

## Closes

- FOOTMARKSCAN, EOFRUNAWAYLOOP — the number a footnote is given is read by the engine's number scan
  (`read_footnote_number`, `latex_constructs/mod.rs`), which expands nothing behind the first token that prints.
- FOOTMARKUNDEFPAIR — `\footnotemark[\undefinedcs]` and its `\footnotetext` are one note
  (`cross-references/footnote_number_with_silent_or_undefined_tokens.tex`).
