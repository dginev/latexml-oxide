# The figure model: floats, panels and their sizes, from the printed page to a responsive page

Status: design ruled 2026-11-30 (D-39 v2, D-40, D-44, D-45, D-46, D-47); batches 2a LINE-REL, 2b LINE-PAGE, 3a
FRACTION-REL and SOLEFIG (the first part of 5) are implemented (OXIDIZED_DESIGN_DIVERGENCES #1190), the rest not yet. Section 7 is the worklist. Evidence: a 40-figure validation corpus (kept outside the repository) and 15 synthetic stress cases,
rendered in a pinned Chrome 158 at 375 / 800 / 1400 px under ar5iv.css and LaTeXML.css, measured against the PDF.
Labels: **V** verified (read in source or measured), **I** inferred, **A** assumed (with its check).
M = `latexml_engine/src/latex_constructs/mod.rs`.

## 0. The model

1. A float is **sized** when it holds a display graphic, a box that holds one, or a TikZ/pgf/`picture` picture, and
   its line is known exactly. A wrap float with a declared width is sized as a box, whatever it holds. A sized float
   carries `panelline` (its line / the running-text column) and `panelcolumn` (that column in em).
2. Every **sized thing** in it carries one number: `panelwidth` = the width TeX sets it at / the line of its *line
   box* (the nearest row container, else the outermost sized float).
3. Not in the model: a float of text or tabulars alone (subtables, resized tabulars, algorithms, listings) and a
   display graphic outside a float render as today; an inline graphic (caption, running text, table cell,
   em/ex-sized) is sized in em of its own font.
4. HTML: a sized float's unit is `min(its real width, 1.5 x panelline x panelcolumn)`. A row's unit is its real
   width less its gaps, divided by `panelfill` when the row is that full. A thing is `f x unit` wide, its height
   `auto`, its shape from `aspect-ratio`. No `%`, pt, em or transform takes part.
5. Rows are TeX's. On a narrow screen a **gallery** wraps into balanced lines (4 -> 2+2, never 3+1) and its panels
   grow to fill them; a **matrix** shrinks to its floor, then scrolls inside its own float; a wrap float stops
   floating below the theme's breakpoint (screens only). The page never scrolls sideways.
6. Every size keeps a plain encoding: px hints on graphics (TeX's box at 96 px/in), the pt `--ltx-box-width` of a
   box, the `%` of a wrap float. The model sits in `@supports (width:1cqi)`; other readers render as today.
7. A page rotation (`sidewaysfigure`, `sidewaystable`, `landscape`) is set upright and keeps a class
   (`ltx_sideways`, `ltx_landscape`) that our XSLT and CSS do not read.
8. Natural size is TeX's: the file's own box, a raster's stated density, 72 dpi where it states none.

Predictions:

| Source | HTML |
|---|---|
| `figure` + `\includegraphics[width=0.8\linewidth]` | `figure[--ltx-panel-line:1;--ltx-panel-column:34.5]` > `img[--ltx-panel-width:0.8; aspect-ratio; px hints]`, rendered `0.8 x min(column, 1.5 x 34.5em)` |
| two-column `figure*`, 3 x 0.27 + a 0.125 legend (2308.00113) | `figure.ltx_panels_gallery[line:2.048; cols:4; fill:0.935]` > `.ltx_flex_figure` > 4 cells; one line down to 410 px of line, then 2+2 |
| `figure` + `tabular{lccc}` of `0.22\linewidth` graphics with labels | `figure.ltx_panels_matrix[line:1]` > `table` > `img[--ltx-panel-width:0.22]`; at 375 px it scrolls inside its float |
| `subfigure{0.48\linewidth}` holding `width=0.7\linewidth`, no row of its own | the graphic's `f` is 0.336: its line box is the float's row |
| `table` + two `subtable`s of tabulars; `table` + `\resizebox{\linewidth}{!}{tabular}` | no `panelline`: today's markup and rules (#887's row `panelwidth` kept) |
| a caption holding `\includegraphics[height=1em]{icon}` | `img[style="width:1.36em;height:auto;aspect-ratio:19/14"]` with px hints beside: 1em tall in the caption's font, no fraction |
| `sidewaystable` of a tabular | `figure.ltx_table.ltx_sideways`, upright, no rotation attributes, unsized |
| `wrapfigure{r}{0.5\linewidth}` | `figure.ltx_align_floatright[--ltx-panel-line:0.5; --ltx-box-width:50%]`, graphic `f` = 1 |

## 1. Rulings

### 1.1 In force

| # | Rule | Ruling |
|---|---|---|
| 1 | One unitless fraction `f` per sized thing; no `%`, pt, em or transform takes part in sizing | D-39 v2 |
| 2 | `f` is of the nearest line box: the nearest row container, else the outermost sized float | D-44.2 |
| 3 | A float's HTML line is `min(real width, 1.5 x panelline x panelcolumn)`; `panelcolumn` is the print column in em | D-39 v2, D-44.1 |
| 4 | A row divides its real width by `panelfill`; every row owner carries `panelfill` and `panelcols` | D-39 v2, D-44.2 |
| 5 | Width only: height `auto`, `aspect-ratio` of the requested box. A graphic wider than its box is capped by the box, pinned by a RED test with a long-tail row for overflow-with-mark | D-39 v2 |
| 6 | No sizing-kind class; `ltx_panels_gallery` / `ltx_panels_matrix` stay | D-39 v2 |
| 7 | The model applies only to floats that state a size; the others keep today's rules | D-44.3 |
| 8 | Sized = graphics, boxes holding graphics, TikZ/pgf/picture. Floats of text or tabulars alone stay on today's rules until a table corpus exists | D-45.4, narrowed by D-46 A |
| 9 | Inside a sized float a text-only box of declared width (words or a tabular) beside a graphic gets its own fraction | D-47.1 |
| 10 | A `\resizebox` of a tabular keeps today's transform | D-45.4 |
| 11 | A graphic in running text (caption, paragraph with words, table cell) or sized in em/ex is inline. Its size is emitted in em of its own font (TeX's box / the local font size) as `width`, with `height:auto` and `aspect-ratio`. It has no fraction and does not make its float sized | D-39 v2, D-45.3 |
| 12 | Natural size of a graphic = TeX's file box: the stated density, else `\pdfimageresolution` = 72 dpi | D-45.1 |
| 13 | One px/in basis, 96: hints = pt x 96 / 72.27; an explicit document DPI PI is honoured | D-46 |
| 14 | `panelline` / `panelwidth` only when exact (a declared page, or a wholly relative chain); else nothing, counted; `panelwidth` through the relative chain: batch 3a (OXIDIZED_DESIGN_DIVERGENCES #1190) | D-46 B |
| 15 | A wholly relative chain on an undeclared page emits its exact fractions without `panelcolumn`. The CSS default (34.5em) then stands in for the print column wherever the model needs an absolute length: the 1.5x cap, a float's natural width in a shrink-to-fit context, and the print-width cap on the gallery and matrix floors. No emitted attribute depends on it; the gallery's panels-per-line slot does when the print cap binds (this corrects D-47.5's wording, which named only the cap) | D-47.5 |
| 16 | The class's `\textheight` joins the declared page | D-46 B |
| 17 | A gallery wraps into balanced rows (4 -> 2+2, never 3+1); its floor, 6rem capped at the print width, applies to the row's mean panel | D-45.5, D-47.2 |
| 18 | Two orphan limits are accepted: 7 or more panels below 375 px end 3+3+1; unequal TeX rows (6+4) orphan the shorter row (3+3, 3+1) | D-47.3 |
| 19 | A matrix shrinks to its content floor, then scrolls inside its own box; the page never overflows | D-45.5 |
| 20 | Wrap floats un-float below the theme breakpoint under `@media screen` only; every width-declared wrap float carries `panelline` + `panelcolumn`; ar5iv's wrap-listing rules stay | D-44.5 |
| 21 | Every page rotation is upright (`sidewaysfigure`, `sidewaystable`, `landscape`; sized or not); `\rotatebox`, `angle=`, `turn` keep their rotation | D-44.4, D-46 D |
| 22 | A page-rotated float keeps the class `ltx_sideways`; `landscape` wraps its body in a block with the class `ltx_landscape` where the schema allows, else the class goes on each enclosed section or block. Our CSS and XSLT do not act on either; theme authors may decide differently | D-46 D, D-47.4 |
| 23 | Batch ROWS is task #193; the retirement of `sole_graphic_width` follows it directly (done: PANELS). #339 and #529 are not about widths and stay | D-46 C; row PANEL of `docs/SYNC_STATUS.md` |
| 24 | Display graphics outside floats are decided at batch INTENT-TEXT, with their own corpus slice | D-46 E |
| 25 | Every box width goes through `--ltx-box-width`; one rule disables all (OXIDIZED_DESIGN_DIVERGENCES #1045) | 2026-11-14 |
| 26 | A missing image keeps an aspect ratio: with no file and `height:auto` it would collapse to nothing | D-45 |
| 27 | Wrap `{0pt}`, margin floats, beamer / standalone pages are rows, not this design. TeX's two-column geometry for everything else (QA14K3): the line registers are the page since TWOCOLPAGE (OD #1329; TeX's true sizes, no rescale; fractions unchanged), `{multicols}` and geometry's column follow (MULTICOLGEOM), the one-column declared pages after | D-46 B; 2026-11-15; DG 2026-12-18 |
| 28 | A row ends before the piece that overflows only where TeX could end the line (a glue or a break between the two); pieces without a break between them stay on one row | OD #1562 |

### 1.2 Superseded

| Superseded | Replaced by |
|---|---|
| 2026-10-23: width / max(1, `panelfill` x `panelline`) of the theme column; "the converter emits no rem/pt constant" | rule 3, with `panelcolumn` |
| D-39 v1, including "px hints at one DPI-100 basis" | D-39 v2; rules 12, 13 |
| D-39 v2 "a fraction of its float's line" | rule 2 |
| D-39 v2 "a matrix shrinks (no scroll)" | rule 19; the 2026-10-22 "cells shrink, then scroll" stands again, with "inside its own box" |
| D-39 v2: a per-panel floor and item-by-item wrap; 2026-10-22 "reflow by whole rows" | rules 17, 18 |
| 2026-11-20 IMGINTENT direction (c) inside floats (relative scales, absolute keeps its size, a kind class) | rules 1, 6. Outside floats it stands until rule 24 is decided |
| D-45.4 "tabular-only minipages and subtables get their own fraction" | rules 8, 9: only inside a float that a graphic makes sized |
| D-44.4 "`sidewaysfigure` upright" | rules 21, 22 |
| Perl `$DPI = 100` (Image.pm:37; `latexml_core/src/util/image.rs:970-971`); Perl's rotation attributes on sideways floats (rotating.sty.ltxml:94-108; its line 84 names `ltx_sideways` in a comment only, **V**) | rules 12, 13; rules 21, 22: divergences to record |

Text that still states a superseded rule and is brought to this document when it lands:
`docs/parity/FIDELITY_CHARTER.md:62-66` and `:72-75`, OXIDIZED_DESIGN_DIVERGENCES #887, the doc comment M:8073-8076,
the row IMGINTENT of `docs/SYNC_STATUS.md`.

## 2. Concepts and invariants

| Concept | In TeX | In XML | In HTML |
|---|---|---|---|
| column | the running-text column at the float (`panel_page` M:5709, `declare_panel_page` M:5774) | `panelcolumn` (em of the document font) | `--ltx-panel-column` |
| sized float | section 0, sentence 1 | a float with `panelline` | `F`: the outermost float whose style has `--ltx-panel-line:`; a query container |
| line | the `\hsize` / `\linewidth` the float's content is set in (`install_panel_line` M:5572) | `panelline` = line / column | `--ltx-panel-line` |
| sized thing | section 3.3 | `panelwidth` on the element | `--ltx-panel-width`; `width: f x unit` |
| row | one line of two or more boxes with glue between them | the owner's children between `ltx:break`s | `.ltx_flex_figure` > `.ltx_flex_cell`, rows ended by `.ltx_flex_break` |
| line box | the box a fraction refers to | the nearest row owner, else the outermost sized float | the nearest `.ltx_flex_figure`, else `F` |
| fill, cols | the fullest row's sum of widths / its line; its most panels | `panelfill`, `panelcols` on every row owner | `--ltx-panel-fill`, `--ltx-panel-cols` |
| kind | independent captioned panels, or an aligned grid (M:8149-8154) | `ltx_panels_gallery` / `ltx_panels_matrix` | a gallery wraps balanced, a matrix scrolls |
| weight | the width of the one image of a panel, where no line is known | - | `--ltx-panel-weight` (px) on every cell of a row, or on none |
| fallback | the same sizes in absolute units | `imagewidth`/`imageheight`, a box's `width`, a wrap float's `width` | px `width=`/`height=`, `--ltx-box-width` in pt or `%` |

- **I1 One number per size.** `f = width / line of the nearest line box`. A sub-float that owns no row is not a
  line box (a stress case: 0.7 of a 0.48 sub-figure is 0.336 in the PDF and in HTML, **V**).
- **I2 One length per line box.** Float unit `U0 = min(100cqi, Z x panelline x panelcolumn x 1em)`, Z = 1.5. Row
  unit `U = min(W, (W - cols x gap - 1px) / fill)`, `W` the row's real width. A top-level row is `U0` wide.
- **I3 A row never breaks where TeX did not**, except a gallery at its floor (**V**: 40 of 40 corpus figures keep
  the PDF's rows at 800 and 1400 px under both sheets).
- **I4 Nothing is sized against its own box** (the float's real width is read through the container), and
  **I5 width only**: a scale is part of `f`.
- **I6 Nothing leaves its box and the page never scrolls** (**V**: page overflow 0 in every in-float cell).
- **I7 Only sized floats, only when exact.** The rules select a sized float's box, the things that carry
  `panelwidth`, and rows inside a sized float (**V**: unsized floats are box-identical to today; an inline icon is too under the model's CSS with today's attributes, and changes on purpose once FRACTION writes its em size).
- **I8 Rows are explicit** in the markup, at any depth (batch ROWS).
- **I9 Every size has a fallback, and the fallback is today's rendering** (**V**: with the `@supports` test false,
  four probe pages are box-identical to today's).

## 3. Data model

### 3.1 Attributes (unitless)

| Attribute | On | Meaning | Site |
|---|---|---|---|
| `panelline` | every sized float; every sub-float that owns a row | line / column | `annotate_panel_grid` M:8086, 8159-8168 (widen to a sole graphic, M:8109-8116); wrap floats: wrapfig_sty.rs:141-146, wrapstuff_sty.rs:106-114, floatflt_sty.rs:35-47, floatfig_sty.rs:31-43, beside their `width="NN%"` |
| `panelcolumn` (batches 2b, COLKNOWN, landed) | an outermost float whose line is exact, where TeX's running-text column and body size are known: TeX's page (`page_is_tex`), or in one column the page a page package computed (geometry's every key computed) or the registers of a class that states its body size alone; not before the paragraph where REVTeX's grid turns, nor where its grid is not ours (`note_column_untracked`) | real column (`known_column`) / the class's body size (`column_em_points`: `declare_panel_body_size`, `declare_class_normal_size`; never the picture's `root_em`) | `annotate_float_line` (M), beside `panelline` |
| `panelwidth` | every sized thing of a float whose line is exact (batch 3a) | width / line of its line box | a row's panels `annotate_panel_rows`, every other thing `annotate_sized_things` (M); widths from `note_stated_widths_in`, `evaluate_stated_length` |
| `panelfill`, `panelcols` | every element that owns a row: a float, and a box in one whose every piece states its width, two or more on a line (a minipage, `\parbox`, frame or scaled box; `\mbox` and `\hbox` are taken apart) | fullest row's sum of `panelwidth` (none where one is withheld); most panels in a row | `annotate_panel_rows`, `annotate_float_line`, a sub-float's fill and line on a declared page `complete_row_owner` (M); a box's `arrange_boxes`, `own_folded_row` (`panel_rows.rs`) |
| `cssstyle` `aspect-ratio:W/H` | graphic | requested box's aspect | `latexml_post/src/graphics.rs:727-740`; a missing image has one only when the source states both sizes |
| `imagewidth`, `imageheight` | graphic, picture | px hints: the size TeX sets it at x 96 / 72.27, every enclosing scale folded in (3b: a graphic's follow its folded `options`; a `picture`'s are written only in a folded box, an svg of its own carries its em size) | graphics.rs:702-710, svg.rs |
| `width` (-> `--ltx-box-width`) | a box; a wrap float | pt; `%` | unchanged: the fallback |
| class `ltx_sideways`, `ltx_landscape` (new) | section 3.5 | it was rotated in print | section 3.5 |
| `panelrows`, `panelspan` | - | retired (R9, R10) | M:8112, 8145, 8155 |

Schema: `panelspan` leaves `Panel.attributes` (rnc:183-190) and `panelrows` leaves rnc:194-196 (batch 2a);
`panelcolumn` joined `PanelGrid.attributes` in `LaTeXML-common.rnc` with batch 2b, the embedded model and the XSLT's
`--ltx-panel-column` with it.

### 3.2 Exact or nothing

`panelline` and `panelwidth` are emitted only where exact: the whole chain is relative (`width=0.5\linewidth` in
`minipage{0.48\textwidth}`, a wrap float's `{0.4\textwidth}` in one column; `panelcolumn` is then omitted on an
undeclared page, rule 15), or (batch 2b, landed) the page is TeX's (`page_is_tex`: a declared or standard class page
whose registers are pdflatex's, no page package or uncomputed geometry key, no page package's page recomputed from a
paper no binding stated, no class without a TL oracle, no class another class's binding loads or the paper ships its own
copy of, but where its binding takes the copy's page (`take_page_of_copy`: seven classes; without a copy such a class, aa apart, states the page the usual copies give), no `{landscape}`, no preamble Error, `\lx@page@unknown` never cleared), where a
starred float states its line, and an absolute width, a natural size and an `{adjustwidth}` line too where the class's
em is the engine's and TeX's body size at `\begin{document}` and every box is TeX's size (OXIDIZED_DESIGN_DIVERGENCES
#1190; the gate: the kit's `page_matrix.sh`, each class x option row equal to pdflatex within 0.001 or withheld). Otherwise nothing is emitted, the float keeps today's rules, and the document counts it in its log: the code's
standing rule ("never a guess", M:5585-5587, 8069, **V**). Batch 2a writes the relative chain only (a starred float, a float whose line a list moved,
an absolute width and a natural size state nothing on any page, OXIDIZED_DESIGN_DIVERGENCES #1190; batch 3a its
`panelwidth` likewise): the
engine's page keeps Perl's registers and a bound class's 10pt `\normalsize`, so "the declared page" is TeX's only
while no `\columnsep`, `\normalsize`, page package or multicol column has moved it, which 2b must record first. `\textheight` joins the
declared page through an additive declarer beside `declare_panel_page`; `evaluate_stated_length` has no page height
today (**V**). It serves `height=0.3\textheight` and the line of a sideways float.

### 3.3 What is sized

| Thing | In the model | Carries |
|---|---|---|
| a display graphic in a float (`\includegraphics` with any keys, natural size included; `\psfig`, `\epsfbox`) | yes; it makes its float sized | `panelwidth`, px hints. 3a: only a relative `width`/`height` is exact; `\psfig` declares its keys, `\epsfbox` (sized by `\epsfxsize`/`\epsfysize`, whose source lengths are gone) states no relative line, its measured width as an absolute one; a `\special{psfile=…}` states nothing, counted |
| a TikZ / pgf picture or a `picture` environment in a float | yes; it makes its float sized (`states_its_width` M:8313 already counts `ltx:picture`) | `panelwidth` and a `viewBox`. 3b: exact where its box is TeX's: a `picture` or `{pspicture}` by its declared size, a pgf picture by its drawing. One whose nodes hold text (the engine's text widths are not TeX's) or glue, one drawn with an em or ex of a font whose metrics the engine has not or with an undeclared `\textheight`, `remember picture`, `overlay` or a trimmed box states nothing, counted. The svg of a `picture` gets the `viewBox` and id, and the class `ltx_picture` with its share |
| a box of declared width in a sized float (minipage, `\parbox`, `subfigure{w}`, `\subcaptionbox`), whatever it holds | yes (rules 8, 9) | `panelwidth`, pt `--ltx-box-width` |
| a `\resizebox` / `\scalebox` of graphics or pictures | yes: the scale is folded into each `f` and into the px hints; no transform attributes | `panelwidth` on its content, and on the box where it holds more than one thing (3b, landed); one thing takes the box's place, with the markup of an unscaled panel. A stated `\resizebox` width is the share of its one thing, a drawing with text included, or of the box where that does not fold. A float's scaled boxes fold all or none. The transform stays and what is in it is counted: where a length of the box or its content is not TeX's (above), or adjustbox's `width=`, `height=` or `angle=` was dropped; with words, math, a rule, a frame or a tabular in the box; two scales (an svg with a `viewBox` keeps its aspect); a negative one; around or inside a rotation; no exact line. A minipage or `\parbox` whose only content it is states its declared width, the thing in it its folded share |
| a graphic in a caption, a paragraph with words or a table cell, or sized in em/ex | no; it never makes a float sized | `cssstyle` `width:Wem;height:auto` (W = TeX's width / the local font size) beside `aspect-ratio` and the px hints. New for a sized graphic: today only a natural-size one gets em (`is_natural`, graphicx_sty.rs:372-377, 414-419), a `height=1em` icon gets px hints alone (**V**) |
| a float of text or tabulars alone; a `\resizebox` of a tabular anywhere | no | today's rules; today's transform |
| `\rotatebox`, `turn`, `sideways` | the rotation stays | today's. 3a: a rotated box of graphics or pictures states nothing on it or in it, counted; a minipage or `\parbox` whose only content it is states its declared width. A graphic's own `angle=` is in its pixels: its rotated box is sized as any graphic |
| a wrap float with a declared width | its own box, whatever it holds | `panelline` (+ `panelcolumn`) beside `--ltx-box-width:NN%` |
| a missing image with a stated width | yes: the width needs no file | `panelwidth`; its Warning as today |
| a graphic outside a float | not decided (rule 24) | today's |

`evaluate_stated_length(_at)` is the only place a stated length becomes a number. `PANEL_WIDTH_DELTA`, `PANEL_LINE`
on a box and `_panelwidthdelta` merge into one box property that holds the real width (R6).

### 3.4 One natural size, one px/in

- Natural size is TeX's: a vector file's own box in bp; a raster's pixels at its stated density
  (`raster_sizing_dpi`), 72 dpi where it states none or one pdfTeX ignores, above 65535 or too small for its pixels
  (OD #1188) (**V**: pdflatex sets a densityless 200 px PNG at 200 bp, a 300 px one stating 1 dpi at 301.12425pt). `image_graphicx_sizer` (image.rs:969-1052) stops reading `DPI` for it. **A** (batch UNITS): the
  engine sizes the candidate file pdfTeX picks.
- px hints are the TeX box x 96 / 72.27, for graphics and pictures alike: `effective_dpi` (graphics.rs:804) defaults
  to 96, as `latexml_post/src/svg.rs:23` already does (**V** both). An explicit document `DPI` PI still wins.

### 3.5 Page rotations

| Construct | XML | Notes |
|---|---|---|
| `sidewaysfigure(*)`, `sidewaystable(*)` | the ordinary float with class `ltx_sideways` and no `angle`, `xscale`, `yscale`, translate or `inner*` attributes | its line is `\textheight` (rotating.sty:118 `\begin{minipage}\textheight`, **V**): `panelline` = `\textheight` / column when it is sized |
| `landscape` (lscape, pdflscape) | `ltx:logical-block class="ltx_landscape"` around a body of paragraphs, floats and tables (`LaTeXML-para.rnc:60-73`; it emits no element today, lscape_sty.rs:12); around sectioning the class goes on each enclosed section or block | inside it `\linewidth` is `\textheight` |
| `\rotatebox`, `angle=`, `turn`, `sideways` | unchanged | not page rotations |

Today (**V**): a `sidewaysfigure` reaches HTML as a bare `<figure>` with no id or class, and its `0.5\linewidth`
graphic is hinted at half the column (**I**: the binding sets `\hsize` only, rotating_sty.rs:111-112, as Perl's).

## 4. XSLT contract

| Input | Output | Site |
|---|---|---|
| numeric `@panelline`, `@panelcols`, `@panelfill` | `--ltx-panel-line`, `-cols`, `-fill` | LaTeXML-common.xsl:672-680 (unchanged) |
| numeric `@panelcolumn` | `--ltx-panel-column:n` | new, after :677 |
| numeric `@panelwidth` on any element | `--ltx-panel-width:n` in its own style | landed (SOLEFIG), `base-styling`, before `@panelfill` |
| a box's `@width` / `@height` / `@depth`, a wrap float's `@width` | `--ltx-box-width` / `-height` / `-depth`, also when the element has `@panelwidth` | :606-631 (unchanged) |
| a box with `@panelcols`, not framed, not in running text | its rows as a float's; a panel that is a box of a declared width in no cell; an image `min-width` 0.8 of its size there; the box `width:100%` where it is 0.8 of the line or more; a sub-float in it the margin its fill leaves | `box_content`, `build_subfigure`, common.xsl `base-styling`; both exceptions go with batch 5 |
| a panel | `div.ltx_flex_cell.ltx_flex_size_N` with the panel's `--ltx-panel-width` | LaTeXML-para-xhtml.xsl:322-329 (unchanged); delete the `--ltx-panel-span` half :330-332 |
| a row of panels of one image each (a sub-figure's or minipage's with at most its caption), the widest 1.2 times the narrowest or more, one of them without `@panelwidth` | `--ltx-panel-weight:n` on each of its cells: the image's `imagewidth`, a scaled or turned box's own width, in px; for `flex: var(--ltx-panel-weight) 1 0`. No rule of LaTeXML.css reads it (2010.00654 Figs. 16-19) | LaTeXML-para-xhtml.xsl `panel_weights`, `f:image-width` (landed, BOXEDIMG) |
| `@panelrows` | nothing | delete common.xsl:669-671 |
| a graphic, a picture | px `width=` / `height=`; `style` = `aspect-ratio:W/H;--ltx-panel-width:n` | LaTeXML-misc-xhtml.xsl:142-247, LaTeXML-picture-xhtml.xsl:62-69 |
| classes `ltx_sideways`, `ltx_landscape` | passed through; no template | none |

## 5. CSS contract

`F` = `:is(.ltx_figure,.ltx_table,.ltx_float)[style*="--ltx-panel-line:"]:not(:is(.ltx_figure,.ltx_table,.ltx_float)[style*="--ltx-panel-line:"] *)`,
the outermost float that carries a line. `FL` = `:is(.ltx_figure,.ltx_table,.ltx_float)`. `[pw]` =
`[style*="--ltx-panel-width:"]`. `WRAP` = `.ltx_align_floatleft,.ltx_align_floatright`. `GAP` =
`var(--ltx-panel-gap,.4rem)`. Theme variables: `--ltx-zoom` (1.5), `--ltx-em` (1rem), `--ltx-panel-gap` (.4rem),
`--ltx-panel-min` (6rem), `--ltx-matrix-min` (4rem), `--ltx-missing-aspect` (4/3).

### 5.1 The rule set

Appended to LaTeXML.css; the same block inside `@layer components` in ar5iv.css. The eight `!important` are part of
the contract: the `--ltx-box-width` override must beat the element's own inline value, and `width` / `height` of a
sized thing must beat the box-width rules' own `!important` (LaTeXML.css:824-839) and ar5iv's cell and wrap rules.

```css
@supports (width:1cqi) {
/* 0. the document is the column */
.ltx_document{container-type:inline-size}
/* 1. the float: the outer query container; its line is at most Z x its print line */
F{
  --ltx-print-line:calc(var(--ltx-panel-line,1)*var(--ltx-panel-column,34.5)*var(--ltx-em,1rem));
  --ltx-line-max:calc(var(--ltx-zoom,1.5)*var(--ltx-print-line));--ltx-line:min(100%,var(--ltx-line-max));
  container-type:inline-size;box-sizing:border-box;contain-intrinsic-inline-size:min(var(--ltx-print-line),calc(var(--ltx-panel-line,1)*100cqi))}
F:not(WRAP){width:100%;margin-inline:0} F:is(span){display:block}
F>*{--ltx-panel-unit:min(100cqi,var(--ltx-line-max))}
F FL{container-type:normal;contain-intrinsic-inline-size:none;margin:0}
/* a float set directly in a c, l or r cell is no container: its unit is its line on the screen, its content shrinks with the cell */
:is(.ltx_td,.ltx_th)>F{container-type:normal;contain-intrinsic-inline-size:none;width:auto}
:is(.ltx_td,.ltx_th)>F>*{--ltx-panel-unit:min(calc(var(--ltx-panel-line,1)*100cqi),var(--ltx-line-max))}
:is(.ltx_td,.ltx_th)>F .ltx_flex_figure{container-type:normal;flex-wrap:nowrap;width:auto}
:is(.ltx_td,.ltx_th)>F .ltx_flex_figure>*{--ltx-panel-unit:inherit}
/* 2. a wrap float is the fraction panelline of the column; on a narrow screen it stops floating (ar5iv: 52rem) */
F:is(WRAP){max-width:100%;
  --ltx-box-width:calc(var(--ltx-panel-line,1)*min(100%,var(--ltx-zoom,1.5)*var(--ltx-panel-column,34.5)*var(--ltx-em,1rem)))!important;
  width:var(--ltx-box-width)!important}
F.ltx_align_floatright{margin:0 0 .5em 1em} F.ltx_align_floatleft{margin:0 1em .5em 0}
@media screen and (width <= 40rem){F:is(WRAP){float:none;--ltx-box-width:var(--ltx-line)!important;margin-inline:auto}}
/* 3. every sized thing: f x the unit of its line box, never wider than its box; the width goes through --ltx-box-width */
F [pw]:not(.ltx_flex_cell){--ltx-box-width:calc(var(--ltx-panel-width)*var(--ltx-panel-unit))!important;
  width:var(--ltx-box-width)!important;max-width:100%;min-width:0;box-sizing:border-box}
F [pw][style*="--ltx-box-height:"]{height:auto!important;vertical-align:baseline!important}
F :is(.ltx_graphics,.ltx_picture)[pw]{height:auto!important;max-height:none;min-height:0;
  display:inline-block;vertical-align:bottom;margin:0}
F :is(.ltx_graphics,.ltx_picture).ltx_centering[pw]{display:block;margin-inline:auto} F FL[pw]{display:inline-block}
/* a missing image keeps the requested box's shape when the source states one, else the theme's */
F .ltx_missing_image[pw]:not([style*="aspect-ratio"]){aspect-ratio:var(--ltx-missing-aspect,4/3)}
F .ltx_missing_image[pw]{outline:1px dashed currentColor;outline-offset:-1px;overflow:hidden}
/* 4. a row is a line box; it reads its owner's fill and columns once, and its cells hide them from what they hold */
F .ltx_flex_figure{container-type:inline-size;display:flex;justify-content:center;box-sizing:border-box;gap:0;width:100%;
  max-width:100%;margin-inline:auto;padding-inline:0;
  --ltx-row-fill:var(--ltx-panel-fill,1);--ltx-row-cols:var(--ltx-panel-cols,1)}
F:not(WRAP) .ltx_flex_figure{flex-flow:row wrap} F>.ltx_flex_figure{width:var(--ltx-panel-unit)}
F .ltx_flex_figure>*{--ltx-panel-fill:initial;--ltx-panel-cols:initial;
  --ltx-panel-unit:min(100cqi,calc((100cqi - var(--ltx-row-cols)*GAP - 1px)/var(--ltx-row-fill)))}
F .ltx_flex_figure>.ltx_flex_cell{flex:0 1 auto;box-sizing:border-box;margin:0;
  padding:.1rem calc(GAP/2);min-width:0;max-width:100%}
F .ltx_flex_figure>.ltx_flex_cell[pw]{width:calc(var(--ltx-panel-width)*var(--ltx-panel-unit) + GAP)}
F .ltx_flex_cell .ltx_caption{overflow-wrap:break-word}
/* 5. a gallery. Without round() and the trigonometric functions each panel has its own floor and the row wraps item by item */
F.ltx_panels_gallery>.ltx_flex_figure>.ltx_flex_cell[pw]{
  min-width:min(var(--ltx-panel-min,6rem),calc(var(--ltx-panel-width)*var(--ltx-print-line)))}
/* with them it wraps into balanced lines (section 5.4) */
@supports (width:calc(1px*round(down,tan(atan2(1px,1rem)),1))) {
F.ltx_panels_gallery>.ltx_flex_figure>.ltx_flex_cell[pw]{min-width:0;
  --ltx-g-slot:calc(min(var(--ltx-panel-min,6rem),var(--ltx-print-line)*var(--ltx-row-fill)/var(--ltx-row-cols)) + GAP);
  --ltx-g-fit:clamp(1,round(down,tan(atan2(100cqi + .5px,var(--ltx-g-slot))),1),var(--ltx-row-cols));
  --ltx-g-rows:round(up,var(--ltx-row-cols)/var(--ltx-g-fit),1);--ltx-g-n:round(up,var(--ltx-row-cols)/var(--ltx-g-rows),1);
  --ltx-g-wrapped:min(1,var(--ltx-row-cols) - var(--ltx-g-n));
  --ltx-panel-unit:min(calc(100cqi*(1 + 1000*var(--ltx-g-wrapped))),var(--ltx-line-max),
    calc((100cqi - var(--ltx-g-n)*GAP - 1px)*var(--ltx-row-cols)/(var(--ltx-row-fill)*var(--ltx-g-n))));
  width:clamp(calc((100cqi/(var(--ltx-g-n) + 1) + 1px)*var(--ltx-g-wrapped)),
    calc(var(--ltx-panel-width)*var(--ltx-panel-unit) + GAP),
    calc((100cqi - 1px)/var(--ltx-g-n)*(1 + 1000*(1 - var(--ltx-g-wrapped)))))}
}
/* 6. a matrix shrinks to its floor, then scrolls inside its own float; its caption stays in view */
F:is(.ltx_panels_matrix,:has(>.ltx_tabular)){overflow-x:auto;overflow-y:hidden}
F:is(.ltx_panels_matrix,:has(>.ltx_tabular))>.ltx_caption{position:sticky;left:0}
F>.ltx_tabular{margin-inline:auto} F.ltx_panels_matrix .ltx_tabular :is(.ltx_td,.ltx_th){white-space:normal}
F.ltx_panels_matrix .ltx_tabular :is(.ltx_graphics,.ltx_picture)[pw]{
  min-width:min(var(--ltx-matrix-min,4rem),calc(var(--ltx-panel-width)*var(--ltx-print-line)))}
F.ltx_panels_matrix>.ltx_flex_figure{min-width:min(calc(var(--ltx-row-cols)*(var(--ltx-matrix-min,4rem) + GAP)),
  calc(var(--ltx-row-fill)*var(--ltx-print-line) + var(--ltx-row-cols)*GAP))}
/* on paper nothing scrolls */
@media print{F:is(.ltx_panels_matrix,:has(>.ltx_tabular)){overflow-x:visible;overflow-y:visible}}
}
```

Also in LaTeXML.css: delete :221-238 (R1); everything else there stays. The tested rule set also carried batch
ALIGN's three rules (a cell takes `align-self` from its panel's `ltx_align_top/middle/bottom`).

### 5.2 Hardening rules (D-44)

| Rule | In the contract | Measured |
|---|---|---|
| `@supports (width:1cqi)` with the pt fallback | the whole block is inside it; the fallbacks are data under the sheet's existing rules. The model overrides the value of `--ltx-box-width`, not the rule that applies it | test false: box-identical to today. Box widths left to the sheet's own rule: 48 of 48 cells unchanged |
| the c/l/r cell rule | rule 1, last four lines | two floats with `panelline` 1 directly in cells: page overflow 0 at 375 and 800 px, both sheets |
| the nested-unsized-float selector | `F` is the outermost float *that carries a line* | span floats in table cells and wrap floats pass |
| `panelfill` + `panelcols` on every row owner | a data rule; the row reads them once and its cells reset them, so a nested row cannot inherit an outer row's | 2208.01735 passes. **I**: an owner that omits them gets (1, 1), and a full row then wraps visibly |
| `@media screen` on the wrap breakpoint | rule 2 | 2607.15374 keeps floating in print at 664 and 480 px (Chrome 158, Firefox 161) |
| scoped legacy rules | ar5iv's panel rules are not removed; inside `F` the model wins the cascade (5.3) | the block inside ar5iv's `@layer components`: 159 of 159 cells equal to the test overlay |
| wrap-float listings | every width-declared wrap float carries `panelline`; `F:not(WRAP)` leaves a wrap float's row direction to the theme (ar5iv.css:2293-2297), and ar5iv.css:2303-2307 stays | a listing and a tabular in `wrapfigure` / `wraptable{r}{0.4\linewidth}`: the float is 0.4 x min(column, 1.5 x 34.5rem), the listing scrolls inside it, page overflow 0 |

### 5.3 ar5iv.css (one ar5iv-css pull request, with batch CSS)

- The block at the end of `@layer components`; breakpoint 52rem (ar5iv.css:2078). Its own choices stay: row
  alignment (2222-2230), captions, float margins (3101-3104), wrap listings, the table float's scroll (2746-2748).
- Nothing is removed for the model except dead selectors (R2). The legacy panel rules (2207-2213, 2263-2285,
  2308-2320, 2381-2384, 3140-3200) stay for unsized floats and for readers outside `@supports`. Inside `F` they
  lose: plain declarations by specificity (`F` alone is (0,4,0)), `!important` ones to the model's in the same
  layer, un-layered `!important` to any layered one.
- **A defect fixed in the same pull request** (**V**, both browsers): the three shape rules at ar5iv.css:2147-2167
  set `width:auto` (`.ltx_img_landscape` also `height:auto`) and match `figure > figcaption > img`, so a caption
  icon hinted at 19 x 14 px renders 400 x 295 px. Fix: exclude `.ltx_caption` (and `.ltx_personname`,
  `.ltx_author_notes`) parents from those three selectors.

### 5.4 The gallery: how CSS balances

Flexbox wraps greedily and cannot balance. The row decides how many panels a line holds and sizes the cells so
that greedy wrapping can do nothing else.

1. `slot` = the mean panel at its floor, `min(6rem, print line x fill / cols)`, plus the gap.
2. `fit` = `floor(W / slot)`, clamped to 1..cols. The length ratio is `tan(atan2(a, b))`, rounded with `round()`.
3. `rows` = `ceil(cols / fit)`; `n` = `ceil(cols / rows)`. Four panels with room for three give two rows of two.
4. While `n = cols` the row is rule 4's. Once `n < cols` the unit grows to `(W - n x gap) x cols / (fill x n)`,
   capped at the float's `--ltx-line-max`, and every cell is clamped into `(W/(n+1), W/n]`, so exactly `n` fit on a
   line whatever their own sizes. A graphic keeps `f x unit` inside its cell.

Measured at 8 widths from 280 to 800 px under both sheets: 4 equal panels 4 -> 2+2; 3 x 0.27 + a 0.125 legend
(2308.00113) 4 -> 2+2; TeX rows 6+6+5 (1206.5015) -> 3+3, 3+3, 3+2; 7 equal panels 7 -> 4+3 -> 3+3+1. Fourteen
further shapes (3 to 7 panels, sizes up to 9:1) hold at 7 widths in Chrome 158 and Firefox 161: no overflow.

Limits (rule 18): one `n` per float, from its fullest TeX row. Seven or more panels over three or more lines can
end in a single panel (7 -> 3+3+1 below 375 px). Unequal TeX rows orphan the shorter row (6+4 -> 3+3, 3+1; 5+4 ->
3+2, 3+1). One row container per TeX row, each with its own `panelcols` and `panelfill`, removes the second limit:
a row with batch ROWS.

Browsers: `tan()`/`atan2()` since Chrome 111, Firefox 108, Safari 15.4; `round()` since Chrome 125, Firefox 118.
Outside their `@supports` each panel has a `min-width` floor and the row wraps item by item (**V** with the test
forced false, at 375 px: 4 -> 3+1, 7 -> 4+3, page overflow 0). **Not rendered**: Safari.

### 5.5 The matrix: shrink, then scroll in its own float

A tabular of graphics shrinks because a replaced element with `max-width:100%` adds nothing to its cell's minimum
(CSS Sizing 3, 5.2.1). Bare graphics beside an unbreakable label column would shrink to nothing, so a matrix
graphic has a floor, `min(4rem, its print width)`, and a matrix set as flex rows has the matching `min-width` on
its row. Below that the float scrolls, not the page, and its caption is `position:sticky`. The scroller is the
float, not the `table` (which keeps its display type): the declarations ar5iv already uses on table floats
(ar5iv.css:2746-2748). The 4rem floor is a theme default, kept apart from the gallery's 6rem.

Measured at 375 px: a tabular matrix with labels and header words scrolls 97 / 108 px inside its float (ar5iv /
LaTeXML; 168 / 179 px in Firefox, whose header words are wider), page overflow 0, fractions exact; 2 x 6 graphics
as flex rows scroll 79 / 90 px. The corpus's four matrices fit without scrolling. The caption stays pinned.

Print: a scroller clips on paper (measured without the print rule: a matrix cut by 11 px at a 480 px print width
under LaTeXML.css, 0 at 664 px). The contract therefore ends with a `@media print` rule that makes the overflow
visible: content that spills is better than content that is cut. **Not rendered in print**; a gate of batch CSS.

## 6. Retirement list

| # | Item | Status | Replacement / reason | Batch |
|---|---|---|---|---|
| R1 | `.ltx_subgraphics/_subfigure/_subfloat/_subtable` (LaTeXML.css:221-238) | retire | no writer exists | CSS |
| R2 | dead compound selectors in ar5iv.css (within 2324-2377) | retire | no HTML matches | CSS |
| R3 | ar5iv cell-image `width:100%`, min-width floors, `flex:1 1 0px`, cell-children `width:100%` | keep; the model wins inside `F` | unsized floats and non-cq readers need them | - |
| R4 | ar5iv's transform switch (3140-3200) and LaTeXML.css:467-477 | keep | resized tabulars, `\rotatebox`, unsized floats | - |
| R5 | `%` widths of wrap floats | keep as the fallback | `panelline` beside it | - |
| R6 | `PANEL_WIDTH_DELTA`, `_panelwidthdelta`, `note_panel_width_delta`, `panel_width_delta` | retire | one real-width box property (M:5529, 6592, 6653, 7353-7389, 7871-7873; sect12.rs:754, 889); batch 3a's fractions need none of it (a relative chain's fraction is the same at either geometry) | 2b LINE-PAGE (left open by D4LINEPAGE2: rows fragment 2026-12-20-d4linepage2) |
| R7 | em `width` and `height` in the `cssstyle` of a natural-size graphic (graphicx_sty.rs:414-419) | reshape: every inline graphic gets `width` in em with `height:auto` (rule 11); a display graphic in a sized float gets none; display graphics outside floats as today until INTENT-TEXT | `panelwidth` for display graphics; the px hints are the fallback | 3c FRACTION-INLINE |
| R8 | pt `--ltx-box-width` / `-height` / `-depth` of a box with `panelwidth` | keep | rule 25 and the fallback | - |
| R9 | `panelrows`, `--ltx-panel-rows` | retire, after its two internal readers move | no CSS reads it. Core does: the re-entry guard for a lone inner float tests it (M:8092), and it is in `PANEL_GRID_ATTRIBUTES` (M:8059, read at M:8565). First the guard moves to `panelcols` (or a marker of its own) and the constant drops it; then the writers (M:8112, 8155) and common.xsl:669-671 go | 2a LINE-REL |
| R10 | `panelspan`, `--ltx-panel-span` | retire | explicit widths (para-xhtml.xsl:330-332; M:8145, 8566, 8640) | 2a LINE-REL |
| R11 | transform attributes of a `\resizebox` / `\scalebox` of graphics or pictures in a sized float | retire | the fold into `f` and the px hints (graphics_sty.rs:259-300, 514-548). Of a tabular, words, two scales: kept (§3.3) | 3b FRACTION-FOLD, landed |
| R12 | `sole_graphic_width`: the one graphic in a sub-float taken for its width, also against a width the source states | retired | the body's natural width (`latex_constructs/sub_float_width.rs`), for a sub-float of no stated width only. Its glue, kerns and phantoms count, `\hspace*` too; a missing image states no width. A `\makebox` or `\framebox` at least `\hsize` wide ends the row before and after it, inside no larger `\hbox` (`line_box.rs`). The `{\linewidth}` that opens subcaption's `\subfloat` stays as its line, never its width. #339 (a minipage's image goes into its `\captionof` figure) and #529 (a caption leaves a `\rotatebox`) are not about widths and stay | 4b PANELS, landed |
| R13 | rotation attributes on `sidewaysfigure` / `sidewaystable` (rotating_sty.rs:102-124 and the table twins) | retire | class `ltx_sideways`, upright | ROTATE |
| R14 | the DPI-100 default (image.rs:970-971; graphics.rs:804) | retire | TeX's box and 96 px/in | UNITS |

Kept: `PANEL_FALLBACK_LINE` (a line only where exact); `ltx_img_landscape/portrait/square` and ar5iv's caps on them
until INTENT-TEXT; `ltx_flex_size_N` and its caps for unsized floats; `innerheight`/`innerdepth` in the schema.

## 7. Batches

One pull request each. "Stripped" = the A/B compares outputs with the new attributes, properties and classes
removed. Batches 2 to 4 only add to the HTML except where a row says "measured".

| Batch | Content | A/B | Gates |
|---|---|---|---|
| 0 CORPUS (outside the repository) | the stress cases and the measure of this document (scroll inside a box, visible overflow, line shapes) join the validation corpus; a table slice (subtables, boxed and resized tabulars, a `wraptable`, an algorithm, a `sidewaystable`, a `landscape` longtable); a picture slice; an inline-icon slice; an "untouched" check (every unsized float box-identical under today's CSS and the model) | none | baseline recorded; the untouched check green on the table slice |
| 1 UNITS | section 3.4: TeX's natural size; 96 px/in in every hint writer; the OXIDIZED_DESIGN_DIVERGENCES entries for 72 dpi and for 96 px/in | measured: every px hint moves by -4 %; a densityless natural-size raster's box grows x 1.39 | aspect error <= 2 % in every cell; no new overflow; a 1 in graphic, a 72 pt box and a 96 px picture measure the same; the candidate pick cross-checked with pdflatex; both divergence entries present |
| 2a LINE-REL | `panelline` through the wholly relative chain only (exact, with the count), wrap floats' `panelline` beside their `%` where their own width is relative; R9 (the guard move first), R10; schema; XSLT (OXIDIZED_DESIGN_DIVERGENCES #1190) | byte-identical stripped | the model's table with line injection off is unchanged; no text- or tabular-only float gains a line, other than a width-declared wrap float (rule 20); a lone inner float's grid is still annotated once; a starred float, a float whose line a list moved and an absolute width state nothing and are counted |
| 2b LINE-PAGE (landed, D4LINEPAGE2) | on TeX's page (`page_is_tex`) the line of a starred float, an absolute width, a natural size and an `{adjustwidth}` line, and `panelcolumn`; every other page states nothing, counted (multicols, page packages, uncomputed geometry keys, savetrees' tight margins, classes with no TL pdflatex oracle, a derived class binding's inherited page, acmart before `\maketitle`, `{landscape}`, a geometry recomputed from a paper no binding stated); `panelcolumn` in the schema and XSLT. COLKNOWN: `panelcolumn` too for REVTeX, elsarticle, mnras, emulateapj, llncs, acmart's two-column formats, the 12pt classes and a one-column geometry or fullpage page; an absolute width there still states nothing, its line and `panelwidth` need the real page in the registers. PAGECOPIES: a page the paper's own copy of aa, aastex 5, ieeeconf, iopart, mn2e, svjour or svjour3 sets; without a copy these classes, but aa, state the value the usual copies give (iopart 37.2, svjour3 36.526, mn2e 26.667, ieeeconf 24.572, svjour under `epj` 25.031, AASTeX 5 39.146). Left: `\textheight` in the declared page and R6 (rows fragment 2026-12-20-d4linepage2) | byte-identical stripped | `kit/page_matrix.sh` (the class x option pdflatex matrix, every row exact or withheld) |
| 3a FRACTION-REL | `panelwidth` on every sized thing of 3.3 in a float whose `panelline` 2a writes, the fraction of its line box (rule 2: the nearest sub-float owning a flex row — never a `tabular` of panels — else the float), a float of one sized thing included; a sized float without a line, a picture and a transformed box of graphics or pictures with all it holds state nothing, counted (one `Info:figure:panelwidth` line), a minipage or `\parbox` holding only a transform its declared width; a graphic beside words states nothing and is not counted, nor does it size its float (rule 11); a float of text or tabulars alone keeps today's rules; #885's inexact `panelwidth` and its `panelfill` retired; a data `tabular` no longer withholds its float's line, `\psfig` declares its size keys, `\special{psfile=…}` withholds, `\epsfbox` is measured since GFXSIZER (OXIDIZED_DESIGN_DIVERGENCES #1190) | byte-identical stripped; no `ltx_panels_*` class or `panelcols` moves, except a row of `\psfig` panels on a declared page, now set at the real column as `\includegraphics`'s | the probe rows of OXIDIZED_DESIGN_DIVERGENCES #1190, each exact against pdflatex or nothing |
| SOLEFIG (landed; the first part of 5) | `--ltx-panel-width` on every element that states `panelwidth`; in LaTeXML.css an image set directly in an outermost, not wrapped float with `panelline` and `panelcolumn` and no `--ltx-box-width` of its own, on screens wider than 40rem (paper keeps its sizes), is `f x min(float, 1.5 x print line)` wide, in `:where` so a reader's own `!important` width wins. Batch 5 replaces the CSS block | byte-identical stripped; visual for those images | the repro `an_image_set_directly_in_a_float_states_its_width`; at 390 px nothing moves |
| 3b FRACTION-FOLD (landed) | pictures with a `viewBox` (and their `panelwidth`), the fold with folded px hints (R11); PXDIMEN is a row of its own | byte-identical stripped, except measured: folded boxes lose their transform | the table with graphic and box injection off is unchanged; under today's CSS the folded figures (2602.19755, 2606.20056) are no worse than today in any cell |
| 3c FRACTION-INLINE | the inline test and its em writer (rule 11: the test that withholds `panelwidth` writes the em size, from the box UNITS settled), R7; a graphic the arrangement split from the words of its paragraph (it is a panel of its own today) | measured: natural-size display graphics in sized floats lose their em style, sized inline graphics gain one | a `height=1em` caption icon is 1em tall under both sheets (**V** with the style injected: 16 px in a 16 px caption font, both sheets, with and without the model) |
| 4 ROWS = task #193 (landed, FIGROWS, OXIDIZED_DESIGN_DIVERGENCES #1562) | a line of two or more sized boxes inside a wrapper box is a row (schema: a panel inside `ltx:inline-block`); `panelfill` + `panelcols` on every row owner; the line-box rule (I1). Until batch 5 a box or an `\mbox` whose images its rows would set at different scales (today's sheets give each cell an equal share) owns none, and a framed one owns it in the XML only. Follow-up rows: one row container per TeX row (5.4); a tabular's images (PANELS) | measured (structure moves) | 2107.09731 and 2602.19755 pass with no injection; a test asserts both attributes on every row owner |
| 4b PANELS (landed) | R12, directly after ROWS: a sub-float without a stated width is as wide as its body; one that states the whole line states `panelwidth` 1; a body with words or a tabular states nothing (our metrics are Computer Modern's), images, rules and a tabular of one image do. Left to batch 5: under ar5iv.css a small image in a full-line sub-float, now a row of its own as in the PDF, is stretched to the column (2208.07935 A1.F24) | measured | two unsized `\subcaptionbox`es of two 0.24 graphics: one row of four at 800 and 1400 px; the witnesses named in the retired comments re-converted |
| 5 CSS (the switch) | 5.1 into LaTeXML.css; the ar5iv-css pull request (5.3, its caption-icon fix included); R1, R2 | visual | the model's rows of section 8 with no overlay and no injection; page and visible overflow 0 in every in-float cell; aspect <= 2 %; 4 panels 2+2 and never 3+1 over the width sweep; both matrix cases scroll in the float; `@supports` false = today; the gallery fallback wraps item by item; Chrome, Firefox and Safari; print keeps wrap floats floating and clips no matrix; a px-hinted graphic in a caption renders at its hints under ar5iv.css (the 2147-2167 exclusion) |
| 6 ALIGN | vertical placement of panels (`[t]/[c]/[b]`, subcaption's `[b]`) | visual | top spread within a row within 0.15 of the PDF's at 800 / 1400 px; 2208.01735 reads one row at 375 px under ar5iv |
| 7 ROTATE | section 3.5; R13; `\rotatebox` in a unit-free form; the OXIDIZED_DESIGN_DIVERGENCES entry for upright page rotations and their classes | measured | `sidewaysfigure`: `figure.ltx_figure.ltx_sideways` with an id, upright, `f` = 0.5, line = `\textheight` / column; a `sidewaystable` and a `landscape` table upright and unsized; a `landscape` around a `\section` valid against the schema; no selector for either class in our sheets; the divergence entry present |
| 8 INTENT-TEXT | undecided until its own corpus slice (rule 24): display graphics outside floats, `ltx_img_*`, ar5iv's caps | - | first the slice and a baseline, then a ruling |
| 9 TABLES | floats of text or tabulars alone into the model (rule 8) | - | after batch 0's table slice has a baseline and a design |
| 10 QA14K3 | moved ahead by DG 2026-12-18 (rule 27): two-column registers TWOCOLPAGE (OD #1329), then MULTICOLGEOM, then the one-column declared pages | - | batch 3's fractions unchanged within 0.001 |
| rows | wrap `{0pt}`; margin floats; beamer / standalone pages; varwidth; floatrow; a row with an unsized panel; overflow-with-mark for an over-wide graphic (rule 5, with its RED test) | - | one line each in `docs/SYNC_STATUS.md` |

## 8. Validation (2026-11-30)

Basis: HTML from main at 427e6ac8095; the model's attributes injected from the TeX source and the PDF (none tuned
to a render); the rule set of 5.1 as an overlay. Cells are figures at 375 / 800 / 1400 px. "Visible overflow": the
float overflows outside a box made to scroll. In brackets: galleries that wrapped by rule 17 set aside. "Before":
the model's first form (item-by-item gallery wrap, no matrix scroll).

| | sheet | rows = PDF | rows = PDF or a balanced gallery wrap | page overflow | visible overflow | scroll in own float | fraction error > 10 % | aspect error > 2 % |
|---|---|---|---|---|---|---|---|---|
| corpus today | ar5iv | 31 / 36 / 36 | 34 / 36 / 36 | 0 / 0 / 0 | 1 / 1 / 1 | 0 | 30 / 31 / 31 | 3 / 2 / 3 |
| corpus today | LaTeXML | 29 / 34 / 38 | 37 / 37 / 38 | 28 / 2 / 0 | 30 / 8 / 3 | 0 | 36 / 32 / 40 | 0 |
| corpus before | ar5iv | 36 / 40 / 40 | 37 / 40 / 40 | 0 / 0 / 0 | 0 / 0 / 0 | 0 | 7 / 2 / 2 (6 / 2 / 2) | 0 |
| corpus before | LaTeXML | 37 / 40 / 40 | 38 / 40 / 40 | 1 / 0 / 0 | 1 / 0 / 0 | 0 | 7 / 4 / 1 (6 / 4 / 1) | 0 |
| **corpus model** | ar5iv | 36 / 40 / 40 | 38 / 40 / 40 | 0 / 0 / 0 | 0 / 0 / 0 | 0 | 6 / 2 / 2 (4 / 2 / 2) | 0 |
| **corpus model** | LaTeXML | 37 / 40 / 40 | 39 / 40 / 40 | 1 / 0 / 0 | 1 / 0 / 0 | 0 | 6 / 4 / 1 (4 / 4 / 1) | 0 |
| **stress model** (13 paired) | ar5iv | 9 / 13 / 13 | 12 / 13 / 13 | 0 / 0 / 0 | 0 / 0 / 0 | 2 / 0 / 0 | 4 / 1 / 1 (1 / 1 / 1) | 0 |
| **stress model** (13 paired) | LaTeXML | 10 / 13 / 13 | 13 / 13 / 13 | 0 / 0 / 0 | 0 / 0 / 0 | 2 / 0 / 0 | 4 / 0 / 0 (1 / 0 / 0) | 0 |

- Worst aspect error 0.007 (corpus), 0.011 (stress). No cell is worse than "before" on rows, overflow or aspect.
- The shipped form (plain declarations and the eight `!important`; un-layered after LaTeXML.css, and inside
  ar5iv's `@layer components`) equals the overlay in 159 of 159 cells per sheet.
- Outside the model nothing moves: with the `@supports` test false, and for unsized floats and an inline icon (with
  today's attributes) with it true, every measured box has today's size; FRACTION's em writer then changes the icon on
  purpose (its gate).
- Pictures: two TikZ panels at 0.346 of the line, a resized TikZ at 1.000, a `picture` (given a `viewBox`) at 0.495,
  at every width under both sheets. A missing image with `width=0.5\linewidth`: 0.5 of the float at 4:3.
- Rule 9: a 0.4 graphic box and a 0.55 text box stand side by side at every width; with the text box left on
  today's rules it drops below the graphic at every width under ar5iv.css.
- Chrome 158 and Firefox 161: 48 of 48 cells pass in both; print at 664 and 480 px, before the print rule.
- Limits: the attributes are injected (the evaluator, the exactness test and the inline test are not validated);
  2107.09731 and 2602.19755 need batch ROWS's structure; Safari, EPUB and right-to-left are untested; the print
  rule is not rendered in print (the stress cells are unchanged with it and with the gallery fallback in place).

## Appendix: every remaining miss under the model

| Figure | Where | What | Disposition |
|---|---|---|---|
| 2309.04047 (a graphic outside a float) | fraction error 0.19-0.62 at every width; page overflow under LaTeXML.css at 375 | not in the model | rule 24, INTENT-TEXT |
| 1603.00549 (`scale=`, f = 1.14) | fraction error 0.12 where the line is the column | capped by its box | rule 5 |
| 2607.15374, 2609.16389 (`wrapfigure` 0.5) | 375: fills the line; 800: 0.54-0.65 of the column; 1400: 0.500 | un-floated below 52rem | rule 20 |
| 1206.5015, 2308.00113 and the gallery stress cases | 375: more lines than the PDF, balanced; panels up to twice their print fraction | the balanced wrap | rule 17 |
| 7 equal panels; TeX rows 6+4 | below 375 px: 3+3+1; 375-520 px: 3+3, 3+1 | one `n` per float | rule 18; a ROWS row |
| the two matrix stress cases | 375: 79-108 px scrolled inside the float; graphics at the floor | shrink, then scroll | rule 19 |
| 2508.16693 | 375: 3+2+1; its second TeX row is an inline paragraph of three graphics with math labels | a line mixed with text is not arranged, also after batch ROWS | row FIGMIXEDLINE |
| 2208.01735 | 375 under ar5iv: one flex line read as 1+2 (captions of different heights) | vertical placement | batch ALIGN |
| two `[H]` floats in p-cells | the graphic is 0.80 of its float at every width; under LaTeXML.css at 375 the page is 475 px (today 640) | the p-cell boxes are outside any float and keep their pt width | INTENT-TEXT / QA14K3 |
| a `\resizebox` of a tabular in a table float | under LaTeXML.css at 375: page 576 px, today and under the model alike | not in the model | rule 10; batch TABLES |
| an icon in a caption | under ar5iv.css 343-400 px wide for a 19 px hint; it has no em size today | ar5iv.css:2147-2167; rule 11's writer is missing | batch FRACTION (the em size), batch CSS (the exclusion, 5.3) |
| `sidewaysfigure`; the `picture` environment | a bare `<figure>` whose `\linewidth` is the column; an `<svg>` with no `viewBox` (3b: has one) | sections 3.5, 3.3 | batches ROTATE, FRACTION |

Browser facts: [trigonometric functions](https://web.dev/articles/css-trig-functions), [atan2()](https://developer.mozilla.org/docs/Web/CSS/atan2), CSS Sizing 3 (5.2.1), CSS Conditional 5.
