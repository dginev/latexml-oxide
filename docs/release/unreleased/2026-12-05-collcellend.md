  - **A collcell cell ends at the end of its table, as collcell ends it**: a collected last cell with no `\\` no longer
    takes in the rest of the document, a `\\` inside a nested `array` or `minipage` no longer ends the cell, and a
    `tabular` nested in a collected `tabular` cell stays in the cell, where TeX stops.
