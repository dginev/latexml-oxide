## Rows

v0.8.1:

  - SVGFLOATWALK — [perf] the HTML step has the same fault: `is_float_drawing` (`latexml_post/src/svg.rs:1131`, since
    #1622) reads the whole paragraph of a float again for each picture in it, so 1211.2024 still ends at the 180 s limit
    in HTML (over 1,018 G instructions; 0.8.0: 212 G), though its XML is read in time. Cure: remember for one document
    which lines hold words (tried: the same page, a seventh of the instructions); 1
  - PICTEXXSLTMATCH — [perf] math0701084 to HTML takes 271 G instructions, 118 G in 0.8.0, its XML 78 G: 47 % of it is
    `xsltGetTemplate`, the stylesheets' template matching; which template is not found yet; 2

## Notes

- FLOATWALKFOLD: each `\scalebox` image that folds makes its float read its paragraph again: 800 in one `\mbox` cost
  10.7 G instructions (0.8.0: 1.6 G). Cure: keep the reading where no image fills the line. No paper seen.
- FLOATMBOXLINE: in a float's `\mbox`, `\\` and an image as wide as the line end our line (FIGURE_MODEL.md rule 11); TeX's
  `\hbox` is one line (tex.web §649), so `\mbox{\I{.13}\\ Word}` states 0.13 beside a word. Synthetic.
- An image that opens a line of words stands before the `ltx:p` and states a share, though it is beside the words
  (`FIGURE_MODEL.md` §7, FRACTION-INLINE); seen again in 84 cells of FLOATWALK's matrix.

## Closes

- PICTEXFLOATWALK — a float reads each paragraph once for all its images (`latex_constructs::ParagraphLines`), not once
  for each: a PiCTeX curve of 2,200 dots cost 70.1 G instructions. Witnesses 1211.2024, math0701084 (XML; to HTML see SVGFLOATWALK). Guard:
  `perfect_kernel_batchfloatwalk`; control: the rows of `captions-floats/things_of_one_line_share_its_words`.
