  - **xfig and other zero-size pictures now show in Chrome**: a `picture` with no width or no height (xfig's
    `.pstex_t`/`.pdf_t` overlays draw the figure in a `picture(0,0)` and put its labels in a second one) was not
    painted in Chrome, which showed the labels floating with no drawing; Firefox showed it. Such a picture is now
    drawn at least 1px each way, with a negative margin so the text beside it stays where TeX put it; a centered
    picture, or one alone in its paragraph, stays where it was, and so do a figure's panels beside one, unless
    a zero picture shares a panel's cell with no room for the extra pixel. Chrome
    now shows a centered overlay's drawing above its labels, over the paragraph before the figure, as Firefox did
    before. Guards:
    `cluster_xslt_split` `a_zero_size_picture_is_drawn_one_pixel_wide_with_a_negative_margin`, `cluster_cli`
    `browser_render_zero_size_picture`.
