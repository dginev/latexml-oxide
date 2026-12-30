## Rows

LONG_TAIL:

  - PICTEXDOTSPACE — [pictex] a raw-read PiCTeX picture inside `\hbox{\beginpicture … \endpicture}` writes the source's
    line ends as whitespace text between its dot boxes (about 13 spaces between two dots), where TeX's `\hbox` sets
    them as interword glue beside zero-width boxes; outside an `\hbox` none is written. Origin not traced; the page
    holds one space per dot more than it needs (1407.5206: 27,672 dots; repro
    `graphics-tikz/pictex_dots_apart_by_whitespace_in_an_hbox.tex`); 8
  - PICTEXDOTS — [pictex] a PiCTeX curve is one zero-width `ltx:text` per dot, tens of thousands in one parent, not a
    drawing: math0111229 takes 46 s of user time and 4.7 GB for a 32 MB page, 2601.13952 28 s and 2.6 GB for 41 MB,
    with or without this change (their cost is before the XSLT step); 2

## Notes

- XSLTTEXTPRED: `LaTeXML-block-xhtml.xsl` dropped the whitespace of a listing line's `ltx:tags` (OD #1298) with a
  template `match="ltx:listingline/ltx:tags/text()[not(normalize-space())]"`. libxslt tries a pattern whose last step
  is `text()[…]` or `node()[…]` on every text node of the document, at a cost that grows with the node's number of
  siblings (measured with `xsltproc`, libxslt 1.1.45: 16,000 whitespace-separated children of one parent, 0.03 s
  without such a template and 0.88 s with one; a predicate on an element, `*`, attribute, comment or
  processing-instruction step, two predicates on one element step, and `text()` with no predicate cost nothing). A
  PiCTeX curve drawn dot by dot inside an `\hbox` is such a parent, and its papers reached the time limit in "Applying
  XSLT stylesheet". The test now stands in the `select` of the `ltx:listingline/ltx:tags` template; pages are
  byte-identical. Perl's stylesheet has no such template.
- The rule: no `xsl:template` `match` ends in a predicate on a `text()` or `node()` step; test in the template's body
  or in its caller's `select`. Guard `latexml_post` `integration::no_template_match_ends_in_a_predicate_on_text_or_node`
  (reads every stylesheet under `resources/XSLT/`). The listing output stays under
  `perfect_kernel_batchoverflowwrap::numbered_breaklines_listing_lines_hold_no_indentation`; the input shape is the
  row repro `graphics-tikz/pictex_dots_apart_by_whitespace_in_an_hbox.tex`.
- User CPU to HTML, before → after (one run each, same host and hour): 1407.5206 19.3 → 4.1 s, 0909.4994 19.8 → 4.2,
  1705.01628 29.9 → 5.5, 1308.4031 49.2 → 14.2, 2601.13952 100.2 → 27.6, 1809.02461 46.2 → 6.1, 0805.2494 14.7 → 4.7,
  math0111229 46.1 → 45.7 (not this cost). Under load the old figures grew several-fold (a sibling walk is a
  cache-bound list walk), which is what took them past 180 s.

## Closes

- The PiCTeX time-limit cluster of the 2026-12-30 study (the XSLT step): 1407.5206, 0909.4994, 1705.01628, 1308.4031,
  2601.13952, 1809.02461, 0805.2494.
