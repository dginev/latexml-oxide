## Rows

- v0.8.2:
  - FNMARKDOUBLE — when raw code prints the in-text mark before a footnotetext note, the HTML shows the mark twice:
    `\usepackage{nccfoots} … Alpha\Footnote{*}{Starred note.}` gives `Alpha<sup>*</sup>` and the note's own
    `ltx_note_mark` "*"; manyfoot's `\footnotemark<X>` + `\footnotetext<X>` alike. Same on MAINDEC07 (plain-text
    mark then). No witness; 1
  - FOOTREFTEXREV — the `tex=` of `$a\mbox{\footref{fa}}$` shows the kernel's expansion,
    `a\mbox{\hbox{\@textsuperscript{\ref{fa}}}}`, where it should revert to `\footref{fa}` (a raw macro's expansion
    in math is reverted as expanded; Perl the same, plus `\penalty 10000`, which ours also drops). No witness; 1

## Notes

- At the merge of pk/ISSUE1211 (the second to land): flip
  `cross-references/footref_under_hyperref_prints_the_kernel_mark_red.tex` to GREEN (or retire it in favour of
  `footref_prints_the_kernel_superscript_mark.tex`), close FOOTREFSUP, and correct OD-1234's sentence "ours stubs
  `\@makefnmark`".
