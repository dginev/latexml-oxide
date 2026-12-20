# graphics-tpic: tpic specials

- **Mechanism.** eepic.sty draws through tpic `\special`s (`pn pa fp ip da dt sp ar ia sh wh bk tx`): `\path` :376-388,
  `\arc`/`\circle`/`\ellipse` :275-300, its `\line` :303-342 (replaced by the kernel's), `\spline` :363-375,
  `\dottedline` :112-145, fills :466-476. Perl (TeX_FileIO.pool.ltxml:177-193) and our `\special` read `psfile=` only;
  pdftex drops the rest (pdftex.web:16431-16444). Classification SHARED (Perl drops them too), a Rust-visible loss since
  raw styles load by default. Fix: `latexml_engine/src/tpic.rs` (absorb-time driver state, `\lx@tpic@special`),
  eepic_sty.rs (`\@dashline` as `pa pa da`, `\@arc` unboxed, the kernel `\line`), tex_fonts.rs (a font with no standard
  metric has its TFM's parameters: eepic's `\thinlines` reads `\fontdimen8\tenln`, KNOWN_PERL_ERRORS #1470). OD #1313.
- **Oracle.** latex + dvips -R2 (what arXiv ran) and dvisvgm 3.4.3 (TeX Live 2025's; the system's 3.6 alike) for
  numbers; pdflatex only validates the input. Geometry compared element by element against dvisvgm's SVG, anchored at the first non-arc element, in bp
  (our px × 0.72): within 0.01bp for polylines, circles, ellipses and splines.
- **Why absorption.** The state changes as the whatsit is absorbed, not as `\special` is digested: eepic's `\circle*`
  copies a box holding `\special{bk}` (eepic.sty:294-295, :471-476), set at load and again by each `\filltype`, and a
  driver acts on each copy shipped out and never on a box only set (guard `eepic_fills_act_where_shipped_out`: the
  `\circle*` filled, the plain `\circle` after an unused `\filltype{shade}` not). dvisvgm 3.4.3 starts an arc whose
  start angle s ≠ 0 at −s (3.6 too); dvips draws from s (checked with `ar 0 0 500 500 0.5 2`), which we follow.
- **Pen and placement.** The pen stays until the next `pn`, as dvips keeps its `setlinewidth` (dvisvgm resets it
  after each object; guard `tpic_pen_persists_and_a_non_finite_number_is_zero`); each outermost picture starts at the
  default pen, where dvips carries it across the page (eepic re-sends `pn`). A tpic special outside any picture is an
  Info and draws nothing, as in the base: a zero-size picture there is not painted in the HTML (row ZEROPICPAINT,
  row TPICOUTSIDE; guard `tpic_outside_a_picture_is_not_drawn`). Inside a picture a drawing goes in its picture or
  `\put` group; after other material in a box (`AB\special{…}CD`) in a zero-size picture of its own, closed at once,
  so `CD` stays in the box; on a vertical list (a minipage in a `\put`) it is an Info and opens no paragraph (guard
  `tpic_on_a_vertical_list_opens_nothing`).
- **eepic's boxes.** eepic.sty:282-290 sets each `ar` special in a zero-width `\hbox`, which is positionally inert in
  TeX (a whatsit has no width, tex.web §1354, §1368) but in our XML an `ltx:text` that can hold no circle: a nested
  zero-size picture, unpainted wherever the box carries a font (0811.0075's arcs in a theorem). eepic_sty.rs's `\@arc`
  sets no box (`\unskip` takes the space after `\@circlespecial`'s `ar`), so the arc lands in its `\put` group (guard
  `eepic_arcs_in_a_theorem_draw_in_their_put`). eepic.sty:311's `\line` (rules for horizontal and vertical lines,
  a boxed `\@linespecial` for a slope) is replaced by the kernel's constructor, saved before the raw load and
  restored after, so the lines of a figure meet (guard `eepic_line_is_the_kernel_line`).
