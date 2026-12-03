  - **Content wider than its figure or table stays in scroll reach (issue 1135).** The class stylesheets centre a
    float's content with a column flexbox, and content wider than the float, such as a long tabular in a figure
    without `\centering`, an equation or a `verbatim` block, was centred too: its left part spilled off the left
    edge of the page, where no scrollbar reaches. The rule now reads `align-items: safe center`, so such content
    starts at the float's left edge and extends to the right, where the page scrolls to it, as TeX sets an overfull
    box; content that fits stays centred, and a browser without `safe` keeps the plain `center`.
    OXIDIZED_DESIGN_DIVERGENCES #1199; guards `browser_render_float_overflow::wide_float_child_stays_in_scroll_reach`
    and `witnessed_css_delta::float_safe_center_delta_stays_present`.
