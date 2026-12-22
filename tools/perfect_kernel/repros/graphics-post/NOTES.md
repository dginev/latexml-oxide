# graphics-post: a converted graphic's file against its display size

- `svg_root_display_size_picture_1605.07806.tex`, `svg_root_display_size_figure.tex` (GREEN, SVGSCALE): RUST-ONLY (Perl
  has no SVG path; it scales its raster, `Util/Image.pm` L382-389). The `<object>`'s `width`/`height` are presentational
  hints, so a stylesheet's `width:auto` (ar5iv.css) showed the SVG root's own size. Fix: `Graphics::size_svg`
  sets the root to the display size and each size gets its own file, the first the stem unless converted in place
  (OXIDIZED_DESIGN_DIVERGENCES #1034). Guard
  `latexml_post graphics::tests::a_sized_vector_render_carries_its_display_size`.
- `raster_render_keeps_its_density_size_red.tex` (RED, post-merge): the PNG path renders at the 120-dpi density and does
  not resample to the size (Perl does), so ar5iv.css shows the PNG at the density's size. Fix site: the raster branch of
  `Graphics::process`'s worker (a resample after `transform_raster_inplace`), or the stylesheet.
- `copied_svg_source_keeps_its_own_size_red.tex` (RED, post-merge; files `svgsrc.pdf`, `svgsrc.svg`): where an author's
  SVG sits beside the PDF, LaTeXML prefers the SVG and copies it, so its root keeps its own size while the object
  carries the requested one. pdfTeX takes the PDF. Fix site: the copy branch (size the copied root as
  `Graphics::size_svg` does a render's). Our own `<stem>.svg` on an in-place re-run is GREEN: a candidate the
  destination's cache records as our output ranks last (`Graphics::our_output`, OD #1157 (7); guard
  `graphics::tests::a_figure_converted_in_place_again_reads_the_authors_source`).
- `inplace_rerun_sizes_by_our_raster_red.tex` (RED, post-merge; files `epsonly.eps`, `epsonly-eps-converted-to.pdf` for pdflatex; convert it twice in place): the
  TeX stage lists our own `epsonly.png` (a declared extension) before the EPS and sizes the natural box from its pixels
  (260.172pt for 216.81pt), base and head alike. The post side reads the EPS again (`Graphics::our_output`). Fix site:
  `latexml_core` `image_candidates`/`first_natural_size`, which do not see the destination's cache. An SVG render never
  leaks there: `.svg` is no declared extension, so the PDF sorts first (`in_graphics_type_order`).
- `overpic_image_under_its_labels.tex`, `overpic_percent_and_abs_modes.tex`, `overpic_package_abs_option.tex`,
  `picture_label_colour_fills_its_text.tex`, `picture_boxed_graphic_in_put.tex`,
  `picture_text_label_with_inner_markup.tex` (GREEN, OVERPICSVG): a picture's `svg:text` draws characters only, so an
  `ltx:text` holding a graphic or formula (overpic's base image, an `\mbox`/`\fbox` round a graphic) is one
  `foreignObject` (a nested font run, `A \textbf{B}`, a `tspan` since PICLABELS), and a label's `color` fills its text (OXIDIZED_DESIGN_DIVERGENCES #1293,
  KNOWN_PERL_ERRORS #1442); overpic's package options and `\setOverpic`. Guards `perfect_kernel_batchoverpicsvg`.
- `picture_label_stays_on_one_line.tex`, `picture_stray_text_at_origin.tex`, `overpic_setoverpic_unknown_key.tex`
  (GREEN, OVERPICSVG r1, r2): that `foreignObject`'s span says `white-space:nowrap` (a `\put` label is an `\hbox`), and
  each `ltx_p`/`ltx_td` in it (a `\scalebox`'s or `\shortstack`'s line, a cell), a box set at a measure (`width` and
  `vattach`, untransformed: `\parbox`, `minipage`, a `p{}` block) `white-space:normal`; a `\scalebox` put alone is a
  label too; a `\\` in the label's own `\hbox` gives no `br`; content outside a `\put` sits at the origin with its own size;
  `\setOverpic` is strict. `picture_stray_text_swallows_later_puts_red.tex` (RED, row PICSTRAYTEXT): the stray
  text's `ltx:text` takes in the later `\put` and the next picture.
- `picture_lines_take_the_current_colour.tex`, `picture_label_runs_are_tspans.tex`,
  `picture_makebox_text_is_anchored.tex` (GREEN, PICLABELS): picture lines, curves, circles, ovals and frames stroke in
  the colour in force; a label of font runs (an `ltx:text` whose nested `ltx:text`s carry only a font, size or colour)
  is one `svg:text` of `tspan`s, sibling runs of a `\put` joined; `\makebox[W][c|r]{text}` anchored at W/2 or W.
  Guards `perfect_kernel_batchpiclabels`. Not covered: a `\makebox[W]` holding a formula (row PICMAKEBOXMATH), the
  space between sibling runs the document drops (row PICSIBLINGSPACE).
- `picture_decorated_label_is_one_foreign_object.tex`, `picture_label_font_survives_a_stylesheet.tex` (GREEN, PICLABELS
  r1): a label carrying its own frame, background, underline class or `cssstyle` (`\fbox{F \textbf{B}}`,
  `\colorbox{white}{\textbf{(a)}}`) is one `foreignObject`, with or without nested runs; a run's `typewriter`,
  `sansserif`, `serif` is its `tspan`'s `font-family`, a family SVG cannot name (fraktur) keeps the label foreign, and a
  label's own size or family is said on a `tspan` holding its content (ar5iv.css's `svg text` rule overrides both on
  the `svg:text`). Guards `perfect_kernel_batchpiclabels`.
- `picture_vector_heads.tex`, `picture_pict2e_vector_heads.tex` and `graphics-tikz/pstricks_arrowheads.tex` (GREEN,
  PICPOST): the arrowheads of `\vector`, pict2e's `\Vector`/`\polyvector` and PSTricks' `{<->}` are paths of TeX's
  size in the line's colour (OD #1525), the line font's whatever `\linethickness` says (`graphics-tikz/eepic_slope_pen.tex`
  with eepic). Guards `perfect_kernel_batchpicpost`. Not covered: row PSTERMINATORS.
- `picture_alone_in_a_display.tex` (GREEN, PICPOST): PERL-ORIGIN, the display's cell selected `ltx:svg`
  (KNOWN_PERL_ERRORS #1526). Guard `perfect_kernel_batchpicpost::picture_alone_in_a_display_is_drawn`.
