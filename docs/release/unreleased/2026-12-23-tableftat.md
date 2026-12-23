  - **A table is as wide as in TeX**: `@{}` before the first column takes its space away, a cell that spans columns widens only the last
    one, an empty cell keeps its spaces, and a `tabular*` or `tabularx` has the width it states. So a table in `\resizebox`
    or a node is scaled right, and the text after an `@{}` starts at the rule's end.
