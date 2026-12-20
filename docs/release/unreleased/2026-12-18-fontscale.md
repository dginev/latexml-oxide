  - **A relative font size is also a CSS custom property.** An element set in a smaller or larger size keeps its
    inline `font-size:70%` and also carries `--ltx-font-scale:0.7`, so a stylesheet can set a minimum size for tiny
    tables and listings, which the inline percent alone does not allow. Pages without a stylesheet look as before.
    Guards in `perfect_kernel_batchfontscale` and `only_a_percent_font_size_gets_its_scale`.
