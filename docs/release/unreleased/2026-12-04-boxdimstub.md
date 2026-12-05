  - **A document may define `\width`, `\height`, `\depth` and `\totalheight`**, which were refused and printed "0pt";
    `\resizebox{2\width}{!}{…}` measures its box and `\resizebox*` its total height, as graphics.sty does
    (OXIDIZED_DESIGN_DIVERGENCES #1215; rows `boxes-groups/box_size_names_*`, `resizebox_*`).
