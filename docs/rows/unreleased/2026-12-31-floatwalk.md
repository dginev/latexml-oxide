## Rows

v0.8.2:

  - PICTURELINEXSLT — [perf] `picture_line` (`LaTeXML-picture-xhtml.xsl:51`, since #1386) counts a picture's siblings for
    each picture directly in a figure: of a figure of 2,000 the transform costs 30.2 G instructions, 18.7 G with it
    passed by. The rest is quadratic in 0.8.0 too (18.0 G), its cause not looked for. The line's pictures could be found
    once, by a key. No paper seen; `PERF_PICTEXXSLTMATCH`, second finding; 2
  - PICDARKDOT — [css] on a dark page each dot of a PiCTeX curve set by `\circle*` stands 5 px right of its place
    and 5 px above it, and a curve of 183 dots makes its figure 92 px taller (Chrome; Firefox 78): since the class
    `ltx_picture` is on every drawing of a float (1211.2024: 74,432, 7 in 0.8.0), ar5iv.css's dark
    `svg.ltx_picture { padding:.33rem }` pads each dot. On a light page the dots stand as in 0.8.0. Cure in ar5iv.css:
    no padding in a box 0pt wide. The curve itself is PICTEXDRAW's, its dots strewn over lines, as in 0.8.0; 1
  - PICWORDLINE — [figure model] a small picture of a float beside words is still taken for a drawing where it opens the
    line (it stands before the `ltx:p`, `FIGURE_MODEL.md` §7 FRACTION-INLINE: a share of the line too) or where the
    words are in a `\textbf` (`is_float_drawing`, `svg.rs`, does not enter it). Only the class and the share; the words
    and pictures are right. RED `captions-floats/pictures_that_open_a_line_of_words_red`; 1

## Notes

- FLOATWALKFOLD: a `\scalebox` image that folds makes its paragraph be read again: 800 in one `\mbox` cost 7.0 G
  instructions (11.0 G before; 0.8.0: 1.6 G). No paper seen.
- FLOATMBOXLINE: `\mbox{\I{.13}\\ Word}` in a float states 0.13 beside a word: our line ends at the `\\`, TeX's `\hbox`
  is one line (tex.web §649). Synthetic.
- An image that opens a line of words stands before the `ltx:p` and states a share (`FIGURE_MODEL.md` §7,
  FRACTION-INLINE): 84 cells of FLOATWALK's matrix, as before.

## Closes

- PICTEXFLOATWALK — a float reads each paragraph once for all its images (`latex_constructs::ParagraphLines`), not once
  for each: a PiCTeX curve of 2,200 dots cost 70.1 G instructions, 2.3 G now. Witnesses 1211.2024, math0701084 (XML).
  Guard: `perfect_kernel_batchfloatwalk`; control: the rows of `captions-floats/things_of_one_line_share_its_words`.
- SVGFLOATWALK — the SVG step keeps one answer a line and pass (`SVG::lines`, `svg.rs`) to whether its pictures stand in
  words: 1211.2024 to HTML, over 1,018 G instructions at the time limit, takes 234 G (0.8.0: 212 G). Guard:
  `svg::tests::a_line_is_read_once_for_all_its_pictures`.
- PICTEXXSLTMATCH — two patterns with one predicate on `ltx:text` made libxslt count a text's siblings again at each
  picture: the phantom's, which is Perl's (`LaTeXML-inline-xhtml.xsl:57`), and the 0pt-wide box's of mode `styling`
  (#1575), dear since a picture's label may be an `ltx:text` (#1335). Each test is in its template now: math0701084 to
  HTML 136 G instructions, 271 G before (0.8.0: 118 G), the page the same. Guard:
  `perfect_kernel_batchfloatwalk::no_pattern_of_the_page_counts_the_siblings_of_a_text`.
