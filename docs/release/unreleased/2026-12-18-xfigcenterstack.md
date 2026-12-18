  - **An xfig overlay draws its drawing over its labels**: the pictures of `\centering\input{x.pstex_t}` (the drawing
    in a zero-size picture, the labels in a second picture) share one centred line in a figure or a paragraph, as in
    TeX; the drawing hung over the text above the figure before, starting at its middle. Under ar5iv.css the drawing
    now covers its labels exactly; under LaTeXML.css it starts at their left edge but is drawn 1.1 to 1.2 times their
    size, as before. In a figure of panels the drawing goes into its labels' cell. Guards in
    `cluster_xslt_split::picture_svg_on_the_live_dom`.
