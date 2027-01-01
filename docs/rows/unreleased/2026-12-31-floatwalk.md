## Rows

v0.8.1:

  - SVGFLOATWALK — [perf] the HTML step has the same fault: `is_float_drawing` (`latexml_post/src/svg.rs:1131`, since
    #1622) reads the whole paragraph of a float again for each picture in it, so 1211.2024 still ends at the 180 s limit
    in HTML (over 1,018 G instructions; 0.8.0: 212 G), though its XML is read in time. Cure: remember for one document
    which lines hold words (tried: the same page, about a sixth of the instructions); 1
  - PICTEXXSLTMATCH — [perf] math0701084 to HTML takes 271 G instructions, 118 G in 0.8.0, its XML 78 G: 47 % of it is
    `xsltGetTemplate`, the stylesheets' template matching; which template is not found yet; 2

## Notes

- FLOATWALKFOLD: a `\scalebox` image that folds makes its paragraph be read again: 800 in one `\mbox` cost 7.0 G
  instructions (11.0 G before; 0.8.0: 1.6 G). No paper seen.
- FLOATMBOXLINE: `\mbox{\I{.13}\\ Word}` in a float states 0.13 beside a word: our line ends at the `\\`, TeX's `\hbox`
  is one line (tex.web §649). Synthetic.
- An image that opens a line of words stands before the `ltx:p` and states a share (`FIGURE_MODEL.md` §7,
  FRACTION-INLINE): 84 cells of FLOATWALK's matrix, as before.

## Closes

- PICTEXFLOATWALK — a float reads each paragraph once for all its images (`latex_constructs::ParagraphLines`), not once
  for each: a PiCTeX curve of 2,200 dots cost 70.1 G instructions, 2.3 G now. Witnesses 1211.2024, math0701084 (XML; to
  HTML see SVGFLOATWALK). Guard: `perfect_kernel_batchfloatwalk`; control: the rows of
  `captions-floats/things_of_one_line_share_its_words`.
