## Rows

LONG_TAIL:

  - FOOTMARKREGTAIL — [digestion] a mark that begins with a counter and goes on, `\footnotemark[\value{other}-1]`, is no
    number here, and digested as given it prints nothing, without a message; pdflatex prints "-1" and the mark 3. In
    `article` 13 of 99 shapes tried lose their mark so, the same on 0.8.0. Cure: where the first unexpandable token is a
    register, digest `\begingroup\c@footnote <given>\relax\thefootnote\endgroup` (latex.ltx:17679-17682). No paper known; 1

## Notes

- FOOTMARKNOBRACKET, EXPANDTHETOKS and AATABLEFOOTMARKLONG stay as they are (`LONG_TAIL.md`).
- FNMK: `[\relax 2]` and `[\value{nosuch}2]` are no longer read as the number 2, but still print "2" as a mark given as it
  stands; pdflatex prints the mark 0 and a "2" in the text. The rest of the row is unchanged.
- iopart's `\footnote[\opt]`, `\opt` a macro with an optional argument: the mark is as given ("3") and the count is not set,
  by the rule for a mark that is no number (OD 851); pdflatex reads 0 with "Missing number".

## Closes

- FOOTMARKSCAN, EOFRUNAWAYLOOP — the number a footnote is given is read by the engine's number scan
  (`read_footnote_number`, `latex_constructs/mod.rs`; iopart's `\footnote` asks it too), which expands nothing behind the
  first token that prints.
- FOOTMARKUNDEFPAIR — `\footnotemark[\undefinedcs]` and its `\footnotetext` are one note
  (`cross-references/footnote_number_with_silent_or_undefined_tokens.tex`).
