## Rows

v0.8.2:

  - CORTEXTTWOEMAILS — [frontmatter] elsarticle: a `\cortext` that names two people with an address each, `Send correspondence to:
    A (email: (a@x.org) and B (email: b@x.org)`: the addresses go to A and B as their emails, and the note shown beside them reads
    "A (email: and B (email:)" (2503.19860); either the note keeps its words or the whole phrase goes; 1
  - TIKZTABULARFRAME — [graphics] a rounded tikz frame around a `tabular` node is 5 to 15 px narrower than its table in the
    browser, so the last column runs over the line (2112.02405, six tables); near FOLABELWIDTH; 1
  - ADJBGCOLUMNCOLOR — [binding] adjustbox `bgcolor` around a tabular with `>{\color{red}}c` prints `[rgb]1,0,0r`; no paper; 1
  - ADJBGTIKZ — [binding] a tikz node in an adjustbox with a `bgcolor` loses its text, a picture of 1×1 px; no paper known; 1
  - ADJBGFOOTNOTE — [binding] a `\footnote` in an adjustbox with a `bgcolor` is lost, mark and text (TeX: the mark); no paper; 1
  - ADJFRAMEPARA — [binding] adjustbox `cframe=blue 1pt` with `minipage=` or around a `tabular` has a frame without its colour; no
    paper; 1
  - BEAMERTEXTCOLOR — [binding] beamer's `\textcolor<1>{red}{word}` prints "1¿redword" with one Error: ours reads `[model]` only,
    where xcolor's `\textcolor` hands all that stands before the brace to `\color`; no paper known; 1
  - XCUNDECLLOOP — [binding] a paper's `\color` that calls xcolor's internal `\XC@undeclaredcolor{model}{spec}` expands for ever, a
    Fatal (pdflatex 0 errors): `xcolor_sty.rs` defines it by `\color[#1]{#2}`. Cure: `\lx@color` there, as `\@declaredcolor` and
    `\@undeclaredcolor` have it now; no paper; 1
  - COLORMONO — [binding] the option `monochrome` of color and xcolor is ignored, as in Perl: the page is coloured where pdflatex
    prints black text and no grounds (xcolor.sty:156); papers not counted; 1
  - ADJBGREDIGEST — [binding] adjustbox's `bgcolor` turns its box back into source and digests it again, so each command the paper
    redefines is read anew (`\fcolorbox` with two arguments prints its colour; `\pagecolor` and `\color` are cured). One rule to
    try: the ground goes around the finished box; it may cure ADJBGCOLUMNCOLOR, ADJBGTIKZ and ADJBGFOOTNOTE too; no paper; 1

## Closes

- COLORBRACKET — our cells, `\colorbox`, adjustbox's `bgcolor` and framed's title set a background by `\lx@pagecolor`
  (`color_sty.rs`, `xcolor_sty.rs`), which no document redefines; the Error of an undefined colour states its place.
- IOSCOLOR — the same defect (2309.17333: 45 Errors, now 0).

## Notes

- A binding that calls a user command of a colour package calls the document's own where pagecolor.sty, bclogo.sty or the paper
  redefines it. A box digested again (adjustbox's `\lx@RE@BOXCONTENT`) reads our reversions: they are written by our own
  signature (`\lx@color`, `\lx@pagecolor`), and what they say is let to ours there.
- 2309.17333 still ends inside a group: a `{` of its own (conclusions.tex:29), not a defect of ours.
