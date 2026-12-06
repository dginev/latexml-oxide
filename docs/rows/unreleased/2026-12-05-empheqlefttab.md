## Rows

- v0.8.2:
  - EMPHEQLRPAIR — empheq sets `$<left> <display> <right>$` as one formula (empheq.sty:137, :149-174); ours digests
    each side on its own: `left={\left\{}, right={\right.}` gives 1 Error ("Extra \right.") + 3 Warnings (pdflatex 0
    `!`), the fence unpaired (PARTIAL `package-bindings/empheq_left_right_fence_pair_red`, its rows at those counts;
    witness 2502.03917); 2

## Notes

- EMPHEQLEFTCR: a `\cr` in `left`/`right` (`left={\CR}`, `\CR` = `A \cr B`) is kept with no Error (pdflatex 2 `!`),
  as any `\cr` outside an alignment (Perl the same).
- EMPHEQTAB2X: a tab in `left` or `right` is 1 Error per display where pdflatex has 2 (empheq sets each twice).
- EMPHEQLBRW: `left=\empheqlbrace` gives 2 `unparsed_math` Warnings per display (OPEN with no CLOSE); the fence is not
  grown to the display's height.
- EMPHEQLSTYLE: TeX sets `left` in text style (empheq.sty:149); ours in the cell's `\displaystyle`, so a `\frac` in
  `left` is display-sized; in the `{equation}` form `\ifinner` in `left` is false (pdflatex true).
- RHAILOCWALK+: a message's location now walks past `digest()`'s mouth as Perl's `getLocator` (Gullet.pm:150-162;
  OD #1247): a footnote, a heading, an `\AtBeginDocument` hook, `\scantokens`, a `.rhai` constructor argument; box
  locators (`--source-map`) and RHAILOCWALK's case are unchanged; a `.bib` field's Error (BibTeX mouth, `bibtex.rs`
  "Anonymous String") would now name the `\bibliography` line, not checked.
- AMPLOC: a stray tab's Error, raised as the document is built, says `at Anonymous String.` (`A & B` in a paragraph,
  base the same; Perl no `at` line); TeX gives the line.
- STRAYAMP2: a stray tab outside any alignment gives 1 Error per paragraph where Perl and pdflatex give one per tab
  (`Text A & B more \mbox{C & D}`: ours 1, Perl 2, pdflatex 2 `!` "Misplaced alignment tab character &"); the
  content is kept.

- EMPHEQEGROUP: a stray `\egroup` in `left`/`right` gives "Attempt to close boxing group" where TeX gives "Extra },
  or forgotten $" twice (base the same); its detail line now reads "mode-switch to math".

## Closes

- EMPHEQLEFTTAB — `left` is digested in a box of its own (`\lx@empheq@box`), at the alignment count TeX has there.
- EMPHEQLEFTNL — `left={A \\ B}` before an ordinary first row breaks a line in `left`; no extra tagged row.
- EMPHEQEQBOX — the `{equation}` form boxes `left` too (`empheq_equation_left_box`).
