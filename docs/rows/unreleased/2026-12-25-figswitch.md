## Rows

v0.8.2:

  - FIGPARBOXROW — [figures] a float whose images state absolute widths on a page that is not TeX's (six 10.7mm images a
    line in a `\parbox`) states no line, so ar5iv.css blows each image up to the box: 259px each, the figure 3,395px high;
    2006.06676 S2.F2; 1
  - FIGCELLTABLEFONT — [css] ar5iv.css drops the scale of a `\resizebox`ed table but keeps the font its source states
    (`\fontsize`, 2.49 times the text), so the table is wider than its panel; 2110.02178 S2.F3, S4.F6; 1

  - GRAPHTRIMBRACE — [graphics] `trim=0 0 {.1\textwidth} 0` and `trim=0 0 \mylen{} 0` (a braced length, a register) are read as
    two lengths, so the image is not trimmed; pdflatex trims it; 1
  - FIGWRAPLIST — [css] under LaTeXML.css a list beside a wrap float overprints the float's image; 2102.06571 S1.F1; 1
  - FIGPICPAIR — [css] a `{picture}` that holds an image, beside a plain image: on a phone the picture shrinks to the column and
    its neighbour does not (358 and 126px at 390; the PDF sets two equal boxes); 1304.1807 S3.F4; 1
  - FIGNARROWMATH — [css] a formula wider than its narrow panel above 40rem makes the figure scroll by 24px under ar5iv.css
    (`minipage` of .1); 1805.05344 S5.F10; 1
  - FIGCUTABOVE — [css] a mark set 36px above a table of a figure by a negative kern is cut by the figure's scroller under
    ar5iv.css; 2211.14308 A9.F3; 1
  - FIGRAISEDIMAGE — [figures] of images of one width in a paragraph, one with words on its line states no share and the others
    do, so under LaTeXML.css it is drawn up to 1.7 times smaller; 2204.12080 Sx4.F5 (`\raisebox` and "(b)"); treat them alike; 1
  - FIGPREVIEWEDGE — [css] a note's hover preview at the foot of the window covers a mark there (a click then misses), is cut at
    the top when longer than the window, and stands by its mark inside a kept transform; 1
  - FIGTRANSFORMABOVE — [css] under LaTeXML.css a table with a kept transform (`\resizebox`) stands above its float and
    overprints what precedes it or its caption, as before; 2006.06676 S4.F11, 2006.14978 A8.T8, 2609.34318 S5.T1, 2307.05784
    Table 6; 2
  - FIGTWOCAPTIONS — [figures] two captioned minipages in one `table` state no line, and their wide tables overlap under
    LaTeXML.css, as before; synthetic (review probe `scr`); 1

LONG_TAIL:

  - FIGINLINEPAIR — [css] two images of .4 set in a line of text stand one above the other on a phone, as before; 1809.05332 S1.F3; 1
  - FIGPICFOLD — [figures] a TikZ drawing in a `\resizebox`, in a box of its own, does not fold: under LaTeXML.css it keeps its
    pt size, stands up to 55px above its box (its transform is for TeX's 10pt, its `em` is 16px) and is wider than a phone;
    2110.02178 S1.F1, 1705.07115 S1.F2, S5.F5, 2406.02745 S4.F2; 1

## Notes

  - A balanced gallery grows its panels by the row's mean, and none beyond its cell: panels of .3 and .23 differ by up to 1.2
    from the PDF's ratio on a phone (2006.06676 S2.F4; FIGURE_MODEL.md rule 17).
  - Playwright's Firefox 151 cannot divide two lengths in CSS and keeps a gallery in one row; Firefox 161 balances.

  - Under LaTeXML.css a kept transform wider than a phone runs out of its figure at the right only, where it can be reached,
    not half to the left (astro-ph0606403 A1.F1-F8, 1705.07115 S5.F5, 2110.02178 S1.F1); no page is wider for it.

## Closes

  - PICNOCOLUMN (2026-12-24-pinlabel.md): every drawing of a float has the class `ltx_picture` (`is_float_drawing`, svg.rs)
  - FIGCOLLAPSEFILL (2026-12-22-figrows.md): `panelfill` is read from the rows once every panel has stated its width
  - SOLEFIG-ROWS, SOLEFIG-FULLBOX, IMGPHONE (2026-12-21-solefig.md): FIGURE_MODEL.md section 5's rules size them
  - IMGCOLUMN (2026-12-21-solefig.md): its witnesses state their column now, and keep their 590px (2205.11795, 2509.03574)
  - D4FRAC-CSS (LONG_TAIL): rule 3 leaves `.ltx_transformed_outer` alone; of D4FRAC-DECLARED the sub-floats of words or a tabular
