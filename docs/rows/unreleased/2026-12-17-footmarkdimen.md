## Rows

FOOTMARKDIMEN's residuals (footnote marks, latex_constructs/sect03.rs `\@footnotetext`, mod.rs `footnote_number_digits`);
synthetic, no witness yet.

LONG_TAIL:

  - FNTEXTTHEFNMARK — [expansion] `\@footnotetext{…}` with no `[…]` marks its note by the footnote counter, not by the
    `\@thefnmark` its caller set (latex.ltx:17658-17672 prints `\@thefnmark`): `\begingroup\c@footnote 7\relax
    \protected@xdef\@thefnmark{\thefootnote}\endgroup\@footnotemark\@footnotetext{Seven.}` after one `\footnote` is
    marked 1 in the note, 7 in the text (pdflatex 0 `!`, 7 both). OD #1311 takes `\@thefnmark` only after a dropped class
    `[…]`: our locked `\footnote`/`\footnotemark` set no `\@thefnmark`, so it would go stale for a later bare call; 0
  - FNMARKMUSKIP — [expansion] `\number`/scan_int of a muskip register: TeX errs "Incompatible glue units" and reads its
    width (`\newmuskip\mymu \mymu=3mu`, `\number\mymu` → 196608); ours 2 Warnings ("Missing number", "Expecting mudimen")
    and 0, so `\footnotetext[\mymu]{Mu.}` loses its mark with a Warning (pdflatex 1 `!`, the note marked 196608); 0
  - FMSIDENOTEAUTHOR — [frontmatter] a tufte `\sidenote` in `\author` (`\author{Alice and Bob\protect\sidenote{Bob note.}}`,
    tufte-handout; pdflatex 0 `!`) gives `<personname>…footnoteBob note</personname>`: the word "footnote" is invented and
    the note lost; a later body sidenote is then marked 1 where pdflatex prints 3; synthetic; 0

## Closes

- FOOTMARKDIMEN (tufte's `\sidenote[][<offset>]` passes its offset to `\@footnotetext[…]`, read as the mark and typeset
  ".22636pt14": 2004.05631, ar5iv issue 333; 2007.14442, 2309.03201, 2512.12049; OD #1311, KPE #1467; guard rows
  `cross-references/{tufte_sidenote_vertical_offset_is_no_mark, tufte_sidenote_given_number_marks_its_note,
  saved_footnotetext_called_with_a_class_offset, tufte_sidenote_is_no_footnotemark_text,
  footnotetext_dimen_and_glue_register_marks_are_their_sp_value, footnotemark_toks_register_is_missing_number}`)
