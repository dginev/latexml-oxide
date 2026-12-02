  - **A raster stating a resolution too small for its size is set at 72 dpi.** A PNG or JPEG whose file states a
    resolution too small for its pixels, at most one dot per inch for every 226 pixels (1 dpi on a 300-pixel-wide
    image), is now set at `\pdfimageresolution`, 72 dpi by default, with pdflatex's warning "too small image resolution
    ignored", as pdflatex sets it; it was set at its stated resolution, so a 300-pixel image stating 1 dpi came out
    300 inches wide, 28800 pixels in the HTML. A file stating a resolution on one axis only now gets the same warning,
    and a file included more than once is warned about once, as pdflatex does, unless a later inclusion changes its
    `interpolate` or `decodearray`. Guards:
    `perfect_kernel_batchimgonedpi::batchimgonedpi_too_small_resolution_is_ignored_with_its_warning` and
    `latexml_post` `graphics::tests::a_too_small_resolution_is_read_at_72_dpi`.
