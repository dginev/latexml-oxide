  - **eepic drawings are drawn**: tpic `\special`s (`pn pa fp ip da dt sp ar ia sh wh bk`) in a picture, through which
    eepic draws its `\path`, `\arc`, `\ellipse`, `\spline`, `\dottedline`, fills and `\circle`, and through which
    WinTpic writes its figures, become picture lines, circles and ellipses where a DVI driver (dvips, dvisvgm) draws
    them; before, every eepic picture (xfig's `fig2dev -L eepic` figures among them) came out empty with only an Info
    line per special. eepic's arcs and circles are drawn in their `\put` even in a theorem's display, and its `\line`
    is the kernel's picture line, so a figure's lines meet. `\dashline` is one dashed line; a dotted line's dots are
    spaced as dvips spaces them. A font with no standard metric of its own or its family's has its TFM's parameters,
    so eepic's `\thinlines` and `\thicklines` draw 0.4pt and 0.8pt lines, not none. Other specials (`em:`, `color`,
    `ps:`) are as before, and so is a tpic special outside a picture: an Info, nothing drawn. A box in a picture holding
    only drawings (`\put(50,50){\hbox{\circle{20}}}`) is drawn in the HTML, where it showed nothing. The pen a `pn`
    sets stays until the next, as dvips keeps it. Guards `perfect_kernel_batcheepictpic::{eepic_path_is_one_polyline,
    eepic_line_and_circles_are_drawn, eepic_fills_act_where_shipped_out, eepic_arc_ellipse_dashes_dots_spline,
    eepic_thinlines_pen_is_line10_rule_width, xfig_eepic_figure_is_drawn, raw_tpic_operations,
    tpic_state_per_picture_and_per_copy, no_tpic_picture_unchanged, tpic_drawing_reaches_the_svg,
    boxed_kernel_pictures_reach_the_svg, tpic_outside_a_picture_is_not_drawn,
    tpic_pen_persists_and_a_non_finite_number_is_zero, a_tfm_with_fewer_than_seven_parameters_pads_zeros,
    tpic_on_a_vertical_list_opens_nothing, eepic_arcs_in_a_theorem_draw_in_their_put, eepic_line_is_the_kernel_line,
    eepic_filltype_fills_the_unboxed_circle}`.
