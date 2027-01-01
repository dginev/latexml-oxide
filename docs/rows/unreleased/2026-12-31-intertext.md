## Rows

v0.8.2:

  - TEXTROWSCHEMA — [post] the page schema allows no `p`, `ul`, `ol` or `table` in the `td` of a row of text between equations
    (an `\intertext` with a list); the markup is valid HTML. 1402.0606; 1
  - NOALIGNMATHWORDS — [math] `\noalign{Aa Ab}` in a `{split}`, `{aligned}`, `{cases}` or `{array}` is read in math: letters
    without spaces, and a list or a display there is an Error. `\noalign` (`tex_tables.rs`) sets `MODE`, not `IN_MATH`. Repro
    `package-bindings/amsmath_text_between_rows_still_wrong` (A); 1
  - ALIGNNOALIGNLIST — [binding] a list, a box or a display in a bare `\noalign` of `{align}` stands in an `ltx:equation` without a
    formula; `{gather}` sets it between the equations. Same repro (C); 1
  - INTERTEXTBOXPARA — [binding] words beside a theorem, a proof or a figure in an `\intertext` stand in an
    `ltx:inline-sectional-block`, which takes no bare `ltx:p`; a list there is a `<span>` for a `<ul>` (0.8.0 had the `<ul>`, in
    the first column). Cure (`amsmath_sty/intertext.rs` `as_paragraphs`): choose the box first, unwrap `ltx:para` for
    `ltx:inline-block` only, else `ltx:inline-logical-block` of `ltx:para`s. No paper seen; 1
  - INTERTEXTCENTERING — [post] `\intertext{\centerline{A}}` stands left: the cell reads `@align`, not the paragraph's
    `ltx_align_center` (`LaTeXML-block-xhtml.xsl`, mode `ininalignment`); `\intertext{\centering A}` carries no side. 1
  - NOALIGNPAR — [binding] `\noalign{one\endgraf two}` prints "onetwo" in `{align}` and `{eqnarray}`; with NOALIGNMATHWORDS. 1
  - NUMCASESNOALIGN — [binding] `\noalign{words}` in `{numcases}` loses the words and counts a number: the next row is 3, TeX's
    2 (`rearrange_numcases`); 0.8.0 alike. 1
  - INTERTEXTTEXATTR — [reversion] the `tex` of a formula with an `\intertext` in its array reads `\noalign{\intertext{…}}`, which
    TeX refuses; the author wrote `\intertext{…}`. `revert_noalign` (`tex_tables.rs`). 1403.4227; 1

LONG_TAIL:

  - SPLITNESTEDNUM — [binding] an `{equation}` in an `\intertext` of a `{split}` in an `{equation}`: both print 7, TeX's both 6.
    Same repro (D). No paper seen; 1
  - LASTINTERTEXTNUM — [binding] a trailing `\intertext` is the last row of its display: amsmath prints its number, ours
    counts it and prints none. Same repro (E); 1
  - NOALIGNNOTEMARK — [binding] `\noalign{Ba\footnote{Bb} Bc}` in `{align}` or `{gather}` prints the mark after "Bc". Same repro
    (B); 1
  - SPLITNOTEMARK — [binding] the mark of a `\footnote` in an `\intertext` of a `{split}` stands after the formula, not after its
    word. 1
  - MTINTERTEXTSEP — [binding] mathtools' `above-`/`below-(short)intertext-sep` give an unknown-key Warning each. 1

## Notes

- Text between the rows of a display is built in one place, `amsmath_sty/intertext.rs`: an `\intertext` is a box of paragraphs
  (amsmath.sty:1187-1198) and is valid where the display that sets it gives it a meaning (`\gather@` :1568, `\align@` :1819).
  An `ltx:equationgroup` takes `ltx:p` alone between equations: paragraphs are siblings, the rest stands in one box in one `ltx:p`.

## Closes

- INTERTEXTPARS — an `\intertext` keeps all of its paragraphs, lists and displays (issue 1670). Guards: the rows of
  `package-bindings/amsmath_intertext_holds_paragraphs_and_blocks` and `package-bindings/amsmath_intertext_in_a_split`;
  `perfect_kernel_batchintertext::a_list_in_an_intertext_is_a_list_of_the_page`.
- INTERTEXTVSPACE — the words after a `\vspace` in an `\intertext` are kept (as in running text, LaTeXML ends the paragraph
  there). Guard: the first repro.

- AMSTEX1GATHERSLABEL — `\slabel` in a row of a numbered `{gather}` under AMS-LaTeX 1.x names that row
  (`\lx@amstex@row@slabel`, `amsmath_sty.rs`). Guard: the rows of `cross-references/amstex1_slabel_names_its_gather_row`.
- DOTSGROUPLOOP — the loop of `\lx@math@dots` stops at the group limit (`check_timeout_reading`), and what was read before it
  is kept. Guard: the rows of `boxes-groups/group_loop_after_dots`.
