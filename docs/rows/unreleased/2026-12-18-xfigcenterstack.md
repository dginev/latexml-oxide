## Closes

  - XFIGCENTERSTACK (docs/rows/unreleased/2026-12-17-zeropicpaint.md): a centred xfig overlay's two pictures are one
    line, `span.ltx_picture_line` (OD #1323); in a panel row the drawing joins its labels' cell.

## Rows

Residuals of XFIGCENTERSTACK (pdflatex TL 2025). Placement by the row-inflow rule (SYNC_STATUS.md:115): ZEROPICBARE,
PICLINEPAR and EMIMGPIC have corpus witnesses and wrong visible output, so v0.8.1; PANELOVERLAYPAIR has none measured.

v0.8.1:

  - PICLINEPAR — [kernel] adjacent pictures join one line (OD #1323) only in an `ltx:p` or a float's body, since in an
    `ltx:para` (`{center}`, `{quote}`), a minipage's `ltx:block` or a `\parbox`'s `ltx:inline-block` a `\par` between
    them leaves no mark (Perl's XML the same) and TeX sets them on two lines (`\begin{center}\PA` blank line
    `\PB\end{center}`; repro `graphics-post/picture_line_par_scope`). An overlay there still draws its drawing over the
    text above: 1712.02271 figure2 (five overlays in minipages), 1011.3705 (17, each in a `\resizebox`/`\scalebox`'s
    `ltx:inline-block`), hep-th0604065 figures 1, 3, 4, 8-10 (the same). Options: (a) the core records a `\par` that
    ends a paragraph of only inline pictures in such a container as a marked `ltx:break`, as `arrange_panels` does (an
    OD; the join then extends to those parents); (b) join in an LR box's `ltx:inline-block` too, where TeX's `\par` does
    nothing (tex.web §1096 `end_graf` acts in `hmode` only), told from a `\parbox`'s by more than its element name.
    Census, also: pictures opening a paragraph land in its `ltx:para` before its `ltx:p` (`\PZ\PA{} middle \PY\PB`:
    `<para><picture Z/><picture A/><p>middle Y B</p></para>`), so an overlay opening running text is drawn on a line
    above it. Not joined either, and like base: `\break` or `\penalty-10000` between two pictures leaves no mark (in an
    `ltx:p` they join, inline and uncentred as base; in a figure `arrange_panels` makes them one 2-column row), and
    pictures in a `tabular` cell (out of scope); also inside a float the core drops the space TeX puts between two
    pictures (`\PZ{} \PA` sets Z flush with A, TeX 3.3pt left) and `arrange_panels` splits `\PA\ \PB` / `\PA{} \PB` into
    panels where TeX keeps one line; 3
  - EMIMGPIC — [css] an image sized in em (`style="width:19.272em"`) inside a picture's `foreignObject` is drawn at the
    page's em, 16px under LaTeXML.css, against the svg's 100dpi slot, so it is 1.21x its slot (1.10x in 1712.02271):
    an xfig overlay's drawing reaches 25-40px above its figure and 27-41px below its labels (1104.2983 S1.F1, S1.F2,
    S4.F4; 0909.4013 S2.F3, S2.F4; 1712.02271 figure2 23-102px), where ar5iv.css draws it to 0.0px; the same before
    OD #1323; 2

  - ZEROPICBARE — [xslt] a zero picture alone on its line of a panel row (`\\` before or after it, no picture beside
    it) is a bare flex item, which the browser sets at the edge of the 100% `ltx_flex_break`'s line, not at the middle
    where `\centering` puts it (hep-ph0106212 S4.F5, S4.F6: the "(a)"/"(b)" labels at x 812, not 443; 1011.3705
    ThmExa7.fig1 at x 75). Fix: a picture run alone on a row line becomes a cell of its own
    (`ltx_flex_cell ltx_flex_size_1`, `build_subfigure`); `svg.rs` `panel_row_line` then sees no flex item; 2

v0.8.2:

  - PICLINERUNS — [xslt] `picture_line` (LaTeXML-picture-xhtml.xsl) selects a run's members by counting the parent's
    nodes after its first picture, so a paragraph of N runs costs N times its length: one paragraph of 500 / 1500
    two-picture runs takes 1.501G / 2.536G instructions:u on MAIN1375, 2.050G / 6.909G with the join (the 3000-picture
    run 2.496G, 2.718G). An `xsl:key` on the stop before the run measured 1.679G / 3.512G but 24.96G on the long run:
    libxml2 collects a whole axis for `axis::node()[p][1]` (xpath.c:9979-10000, 10309), early exit only for a bare
    `[n]`. Options: (a) a depth-capped walk over `[1]` steps, the count only past the cap; (b) mark run starts in
    `svg.rs` (Rust, linear) for the XSLT. No real paper measured near it; 2

  - PANELOVERLAYPAIR — [kernel] two overlays on one row of a panel figure
    (`\centering\begin{picture}(0,0)…\end{picture}\begin{picture}(40,30)…\end{picture}\begin{picture}(0,0)…\end{picture}\begin{picture}(60,30)…\end{picture}`):
    the core's panel merge (`arrange_panels`, latex_constructs/mod.rs) wraps the first labels picture with the SECOND
    drawing in one `ltx:block ltx_figure_panel`, and leaves the first drawing a bare item, so the second drawing
    starts at the first box's right edge and the first sits at the row's edge; TeX overlays each drawing on the box
    after it. No corpus witness measured; 2
