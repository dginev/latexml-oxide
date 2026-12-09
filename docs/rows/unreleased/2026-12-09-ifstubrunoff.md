## Rows

v0.8.1:

  - IFSTUBPERUSE — [expansion] an undefined `\ifX`'s reading is decided at its first use and stands: a first use its
    input closes makes it `\iffalse`, so a later use nothing closes skips the rest of its file (`First use \ifdraft
    Draft\else Final\fi{} closed. Second use \ifdraft unclosed words. Tail words kept.` keeps nothing after "Second
    use"; pdflatex keeps it all; review probe q10second.tex), likewise a first use closed in an `\edef`, `\message`
    or `\expanded` text, then a bare unclosed use (`\edef\x{\ifXk A\else B\fi}` … `\ifXk Later bare use unclosed
    words.` stops after the bare use; round-1 review probe b5later.tex). The kept `\iffalse` also counts as an opener
    in every later skip, where TeX's `pass_text` (tex.web §494, `cur_cmd=if_test`) passes an undefined name by.
    Decide per use, the name staying undefined (OD #1269 residual); content loss, the defect IFSTUBRUNOFF fixes, at a
    second use; 2

v0.8.2:

  - IFSTUBTEXTFONT — [expansion] a closer from the surrounding command's own code closes the name: `\textit{\ifB
    italic words}` (latex.ltx `#1\check@icr\expandafter\egroup\fi`) skips the argument's words and the `\egroup`, and
    the font runs on (review probe q9wrap.tex: P2 and P6, `\textit` and `\textsc`, lose their words); only TeX's
    reading of the name fixes it; 2
  - AIPPROCIFTHEN — [binding] aipproc's binding, as Perl's, loads no ifthen: hep-ex0402009 typesets both `\ifthenelse`
    branches, 52 "Attempt to end mode math" Errors from the unused branch's `$\rho\$` typo
    (beauty_vub_proceedings.tex:737). The class is not in TL 2025; 1
  - IFSTUBPSTPOLAR — [binding] pst-plot's `\ifPst@polarplot` (pst-plot.tex:935
    `\define@boolkey[psset]{pst-plot}[Pst@]{polarplot}`) is undefined under our pstricks binding: 1 Error, first met
    in an `\edef` whose text closes it, so the false branch is read (1809.02037, 2309.05048: 1 Error each); 1
  - TABLEFOOTNOTEXIFTHEN — [binding] our tablefootnote binding loads no xifthen (tablefootnote.sty:52
    `\RequirePackage{xifthen}`); 2509.20986's recovered text errs on it (101 Errors, the TooManyErrors Fatal, once
    IFSTUBRUNOFF keeps the text); pdflatex 0 `!`; 1
  - VERSIONEDLOCALSTY — [binding] the versioned-package fallback reads TL's mathtools for a paper's own mymathtools.sty
    (2207.12807: `\DeclareTermOperator`'s `\ifteTm` undefined), not the paper's file; 1
  - GEOMETRYINTERNALS — [binding] our geometry binding lacks `\ifGm@includemp`, `\ifGm@includehead`,
    `\ifGm@includefoot`, `\ifGm@layout`, `\ifGm@pass` and `\Gm@initnewgm`, which tudscrbook.cls patches
    (2105.10246: 6 undefined names of its 9 Errors); 1

## Notes

- IFSTUBCROSSNAME (withdrawn): the lookahead counts as openers the name itself and defined conditionals only, as the
  skip it predicts does and as TeX's `pass_text` does (tex.web §494 counts `cur_cmd=if_test`; an undefined name is not
  one, and nothing is expanded while skipping). Counting an undefined `\if…` met ahead would make the lookahead
  disagree with the skip.
- IFSTUBCLOSED (stub reading): an undefined `\ifX` its input closes keeps Perl's `\newif` reading (`\ifdraft A\else
  B\fi` gives "B" with 1 Error; TeX "A B" with 3), also where the closer belongs to other code, and in an `\edef`'s
  text (`\edef\v{\ifX A\else B\fi}` gives "B"; TeX "AB" with 3 `!`) (OD #1269).
- IFSTUBVPART (stub reading): at a column end the stub's own column is not known, so a conditional in any column's
  v-part of the template counts as closing the name (`>{\iffalse}c<{\fi}`, 1504.08100), not only its own column's.
- IFSTUBCOST (performance): each unclosed name reads its input to the file's end once: 1000 unclosed names in 1 MB cost
  32.6 G instructions against 2.5 G (review measurement), capped by the Error limit.
- IFSTUBHELD (stub reading): `StubSite::Held` (a held frontmatter name) is reached by no input found; every probe's
  stub is made at the Input site (round-1 p21 trace).
- IFSTUBSTOMACH (stub reading): the Stomach's undefined `\if…` stub (`invoke_token_undefined`) shares the test, but no
  input found reaches it (`\noexpand\ifX` is `\relax`, no stub).
- The A/B's three new TooManyErrors Fatals (2302.00761, 1511.02087, 2509.20986) and 1511.04790, 2207.12807: the
  recovered text errs on gaps outside this mechanism: versionPO.sty missing (2302.00761: `\ifnotes{…}{…}` loads
  packages inside a group, as TeX reads it), ametsoc2col.sty / ametsoc.sty missing (1511.02087, 1511.04790: no
  natbib, amsmath, ifthen), tablefootnote's binding loading no xifthen (2509.20986, tablefootnote.sty:52; pdflatex 0
  `!`), the versioned-package fallback reading mathtools for the paper's own mymathtools.sty (2207.12807,
  `\DeclareTermOperator`'s `\ifteTm`). 2105.10246's 6 undefined `\ifGm@…`/`\Gm@initnewgm`: our geometry binding lacks
  `\ifGm@includemp`, `\ifGm@includehead`, `\ifGm@includefoot`, `\ifGm@layout`, `\ifGm@pass` and `\Gm@initnewgm`
  (it defines `\ifGm@lset`… `\ifGm@thset`; Perl's binding none).

## Closes

- WIN1R's item "an undefined `\if…` recovery swallows the rest": the stub is the undefined control sequence where the
  input never closes it (OD #1269); `parameter-conditional/undefined_if_name_swallows_the_rest_red.tex` now has rows.
