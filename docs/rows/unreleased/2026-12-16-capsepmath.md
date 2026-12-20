## Rows

Residuals found by CAPSEPMATH's review probes (the reviewer's 62-separator matrix, pdflatex 0 `!`); each is the same on
main (MAIN1337).

v0.8.2:

  - ATTRLIG — [kernel] a tag's text `close=" -- "` shows "--" where the PDF has "–": TeX ligatures are not applied in
    attribute strings (`Digested::to_attribute`); minimal `\DeclareCaptionLabelSeparator{d}{ -- }`,
    `\captionsetup{labelsep=d}`; 1
  - CAPSEPFONT — [binding] caption's `font=` is not applied to the separator: caption_sty.rs (~1823-1850) applies it to
    the label and the text only, where `\caption@applyfont` (caption3.sty:1686) covers the separator too; under
    `font=small` the label and text are 90 % around a 100 % bar (2406.16860); 1
  - SUBCAPLABELSEP — [binding] subcaption ignores `\captionsetup[sub]{labelsep=pipe}`: its tag writes `close=" "`
    where the PDF shows "(a) | Sub q." (the bar is lost); 1

## Notes

  - TEXTSEPFONT: a separator `\textbf{:}`, `\textsc{x}` or `\textcolor{red}{:}` becomes a plain `close=` string and loses its
    font and colour (an `\emph{:}` keeps its italic, typeset in the tag by OD #1303).
  - LXTAGSIZER: Perl's `\lx@tag` has `sizer => '#4'` (Base_Utility.pool.ltxml:997); the Rust constructor has none.
  - MATHATTR: math in another attribute is written as its TeX source (Whatsit.pm:163-165, :217-223), e.g. a footnote mark
    `\ensuremath{\dagger}` → `mark="$\dagger$"` (Perl the same); the mark renders from its tag.
  - MBOXLABELSEP: an empty `\mbox{}` label is zero-width in TeX (no separator, caption3.sty:1673-1675) but builds an empty
    `<text/>` here, so the separator shows (main shows its source `$|$`).
