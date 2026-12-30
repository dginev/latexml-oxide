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
    `@float`, `@framed` tokens repeated in `@class`, `extra_classes`, a `mode="classes"` override, an element whose
    class already holds its own `ltx_<name>` (only `ltx:break` is handled; hand XML `<listing class="ltx_listing">`);
    none seen; 1
  - EQGROUPANCHORCLASS — [validator] schema to learn: the anchor of an equation group with no row. Shapes, in block
    context `<div id="S0.E4" class="ltx_equationgroup">` holding nothing or only such `div`s, one per nested group
    (`<div id="S0.E4.1" class="ltx_equationgroup"></div>`, any depth); in inline context (a note, a caption) the
    same with `span`. `id` is absent when the group has none; other tokens of the group's own class may follow
    (cond-mat/0101378; today "Bad value ltx_equationgroup for attribute class on element div"); 1
  - AR5IVCSS-COLSPAN — [ar5iv-css] before a fleet or ar5iv run on a build with XSLTVALID, ar5iv.css needs
    `LaTeXML.css`'s three `span.ltx_eqn_table … :is([colspan], .ltx_colspan)` selectors: under the pinned 0.9.15 an
    `\intertext` or id row of a display in a note or `\parbox` wraps in the first column (no text lost); 1
  - CONTACTREFDEPTH — [post] a contact's note that holds a link is set after the contact's own link only as a
    child of the contact; one inside a font run of the address stays inside the link (a link in a link). Hand XML
    only: `<contact role="email"><text font="italic">a@b.org<note>see <ref href="…">e</ref></note></text></contact>`; 1
  - EQIDROWTBODY — [post] a tagged equation group with no row inside an unspanned equation table is written as a `tr`
    with its id beside `tbody` siblings: a content-model error in the xhtml and epub formats (the html parser repairs
    it); keep the `tbody` with the id and put the row inside. Hand XML only (no TeX input found); 1
  - CONTACTNOTEORDER — [post] a contact's link-bearing note that is not its last node is written behind the later text
    and notes (marks 3, 2, 4), `mailto:` is built from the first text node only (`ann[note]@b.org` → `mailto:ann`), and
    such a note in a contact outside a creator loses its popover button: put the link around the nodes before the first
    such note and write the rest after it in document order. Hand XML only; 1
  - TBODYNEST — [post] an id'd or tagged equation group holding a group with rows writes a `tbody` in a `tbody`
    (before this batch too). Hand XML only: nested `subequations` from TeX do not produce it; 1
  - ORCIDGUARDWARN — [frontmatter] the content check calls a word missing that the page prints inside a link in a
    superscript formula: `\author{A. Name$^{\href{https://orcid.org/0000-0002-4751-3925}{ID}}$}` (IEEEtran) warns
    "1 words … missing from the placed frontmatter: ID", also with `\textrm{ID}` (2201.07362); the check should
    count a formula's text; 1
  - ORCIDSUPLOST — [frontmatter] `\textsuperscript{\href{https://orcid.org/…}{ID}}` in an IEEEtran author: the
    contact's link is not in a `sup`, though the PDF raises it; 1
  - EMPTYALIGNNUM — [amsmath] `\begin{subequations}\label{o}\begin{align}\end{align}\end{subequations}`: pdflatex
    prints an empty row numbered (2a); we write no row and no number; 1
  - NESTEDSUBEQNUM — [amsmath] after a `subequations` nested in a `subequations` pdflatex's next number repeats the
    outer one (the inner `\end` overwrites `parentequation`: 3, 3b, then 3 again); we count on (4); 1

## Notes

- XSLTVALID item 1: `f:maxcolumns` returns a number (0 for no equation) and counts through `ltx:equationgroup`s at
  any depth (`f:grouprows`); an `ltx:equationgroup` with no row is an empty `div` carrying its id (1902.04813,
  cond-mat/0101378, quant-ph/0007111). "No row" is what the table's own selects find (`f:rowkids`,
  `f:shown-constraints`): a group holding only a shown constraint keeps its table. Every id below a group is on the
  page: the groups nested in an anchor are anchors inside it, and a tagged group with no row inside a table is an
  id row, not an empty `tbody`. Guards `cluster_xslt_split::html_validity::a_group_table_s_colspan_is_a_number`,
  `a_group_with_no_row_is_an_anchor`, `a_group_with_only_a_constraint_keeps_its_table`.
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
  A link in a contact's note is not the contact's own (`f:contact-refs`): an email, url or orcid contact with such
  a note keeps its link, the note set after it. Guards `an_orcid_link_in_a_superscript_is_the_only_link`,
  `a_link_in_a_contact_s_note_is_not_the_contact_s_link`.
- Item 6: `ltx:listing`'s `mode="classes"` override is gone; `base-classes` skips a font or alignment token the
  element's class has (tokens split at a tab or newline too), `ltx:break` its own name's; `merge_class` joins by
  token. Guards `no_class_repeats_a_token`, `a_tab_separates_class_tokens`,
  `latexml_post` `merge_class_repeats_no_token`.
