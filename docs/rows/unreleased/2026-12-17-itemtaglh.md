## Rows

ITEMTAGLINEHEIGHT's residual (LaTeXML.css lists; tools/perfect_kernel/repros/lists/item_tag_first_baseline_1209.tex).

LONG_TAIL:

  - ITEMTAGDESC — [css] a description label (`dl.ltx_description > dt`, a left float) sits at the top of its `dd`'s
    first line, so a site's `.ltx_p{line-height:2em}` raises it above the body text (Chrome 7 px; 1.5em: 3 px; a
    line-height on `.ltx_para` or the page: 0); a float cannot align to a sibling's baseline, and the multiline
    variant's grid (`align-items:baseline`) would drop the default style's run-in of a label wider than the indent;
    synthetic; 0
  - ITEMTAGBLOCKFIRST — [css] an item whose paragraph does not open with a line of text keeps its label at the top of
    the item's box (LaTeXML.css aligns by the first baseline only under a first `.ltx_p` that is non-empty and not an
    empty anchor alone before a display), where TeX sets it elsewhere: `\item \begin{tabular}{l} cell \end{tabular}
    after` (the tabular lifted out of the paragraph): Chrome -1.6 px with no site CSS, -8.3 px under
    `.ltx_p{line-height:2em}` (Firefox -2.2, -6.7). P1, `\item \includegraphics[height=1cm]{example-image} after` (the
    `<object>` before the `.ltx_p`): the label at the top (Chrome -24 px, Firefox -20), TeX on the image's bottom edge.
    P2, `\item \mbox{} \begin{itemize}\item nested\end{itemize}`: the label beside the nested list's first line, TeX a
    line above; under `.ltx_p{line-height:2em}` the nested line aligns by its baseline and the outer label rides 7 px
    above it (Firefox 4.5; 0 before ITEMTAGLINEHEIGHT). Anchor then text, `\item \hypertarget{x}{} Text \[ i = j \]`: no
    selector sees the text node after the empty anchor, so the rule that keeps `\item \hypertarget{x}{} \[…\]` at the
    top takes it too; under `.ltx_p{line-height:2em}` the label rides 7 px above its text (Firefox 4.5), as before
    ITEMTAGLINEHEIGHT (0 with no site CSS). P3, `\item \marginpar{note} \[ a = b \]` and `\item \footnotetext{ft} \[ c =
    d \]`: the label 6.3 px below its body's first baseline (Firefox 5.4), TeX 22 pt above the display; the same before
    ITEMTAGLINEHEIGHT; synthetic; 0

## Closes

- ITEMTAGLINEHEIGHT (issue #1209: an itemize/enumerate label rode 3 px above its text under the reporter's
  `.ltx_p{line-height:1.5em}`; LaTeXML.css aligns the item's paragraph by its first baseline; Perl's stylesheet the
  same, KPE #1472; guards `cluster_cli::browser_render_item_tags::item_tags_share_the_first_baseline`,
  `witnessed_css_delta::item_tag_first_baseline_delta_stays_present`)
