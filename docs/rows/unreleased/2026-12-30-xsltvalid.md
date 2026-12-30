## Rows

LONG_TAIL:

  - EQNSPANGRID — [post] in the span form of an equation table (a display in a note or a caption) the number cell
    does not span its equation's rows and an `\intertext` or id row is a block, not a cell across the columns: CSS
    tables have no spanning; a grid (`grid-column: span N` from the `ltx_colspan_N` class XSLTVALID writes) would
    give both. Needs the page looked at in both browsers; 2
  - ROWSPAN1TD — [post] every numbered row's `td` says `rowspan="1"` (Perl's `eqnumtd`), valid and inert; dropping
    it moves every equation table's bytes and `LaTeXML.css`'s `:not([rowspan]:not([rowspan="1"]))`; 1
  - CLASSDUPGENERAL — [post] a class token is de-duplicated at its three known sources (`ltx:break`'s own class,
    `@font`, `@align`/`@vattach` against `@class`), not for every element in `add_attribute`: that general form cost
    4-9 % of the XSLT step on a listings-heavy page (1811.00890) against the 1 % bar. Not covered: `@role`, `@lists`,
    `@float`, `@framed` tokens repeated in `@class`, `extra_classes`, a `mode="classes"` override; none seen; 1
  - EQGROUPANCHORCLASS — [post] the anchor of an equation group with no row is `<div id class="ltx_equationgroup">`,
    a shape the page validator's schema does not know yet ("Bad value ltx_equationgroup for attribute class on
    element div"); the schema learns it, or the anchor takes another class (cond-mat/0101378); 1

## Notes

- XSLTVALID item 1: `f:maxcolumns` returns a number (0 for no equation) and counts through `ltx:equationgroup`s at
  any depth (`f:grouprows`); an `ltx:equationgroup` with no row is an empty `div` carrying its id (1902.04813,
  cond-mat/0101378, quant-ph/0007111). Guards `cluster_xslt_split::html_validity::a_group_table_s_colspan_is_a_number`,
  `a_group_with_no_row_is_an_anchor`.
- Item 2: `rowspan`/`colspan` only on a `td`; a span cell gets `ltx_colspan ltx_colspan_N` and no rowspan mark;
  `LaTeXML.css`'s three `span.ltx_eqn_table` selectors read `:is([colspan], .ltx_colspan)` (ar5iv-css needs the same
  edit). Guard `a_span_cell_of_an_equation_table_has_no_span_attribute`. The constraint row's writer has the same
  change and no LaTeX input that reaches it in a note.
- Item 3: the `m:math`'s class is not copied over the `ltx:Math`'s; `ltx_lone_formula` is set on the `ltx:Math`.
  An unparsed formula's page class is now `ltx_Math ltx_math_unparsed`. Guards `a_formula_with_a_class_keeps_ltx_math`,
  `latexml_post` `lone_formula_mark_is_on_the_ltx_math`.
- Item 4: no `href` on a glossary reference's inner `abbr`/`span`. Guards
  `a_glossary_reference_s_inner_element_has_no_href`, `anchor_in_a_link::anchor_holding_a_link_is_a_point`,
  `perfect_kernel_batchissue1208`, `stream_a_recall` (moved).
- Item 5: an ORCID contact whose link is below a `sup` gets no second link (2201.07362, 2302.01163, 2208.08888).
  Guard `an_orcid_link_in_a_superscript_is_the_only_link`.
- Item 6: `ltx:listing`'s `mode="classes"` override is gone; `base-classes` skips a font or alignment token the
  element's class has, `ltx:break` its own name's; `merge_class` joins by token. Guards `no_class_repeats_a_token`,
  `latexml_post` `merge_class_repeats_no_token`.
