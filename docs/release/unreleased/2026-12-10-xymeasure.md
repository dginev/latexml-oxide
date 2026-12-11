  - **xy-pic's `\xymatrix@!` spacing options take effect**: `\xymatrix@!{…}` spaces rows and columns equally,
    `@!R` and `@!C` equalize only the rows or only the columns, `@!0` spaces the entries as if each had zero size and `@!=<dim>`
    sets every size to `<dim>`, as xy-pic lays them out. Before, these options were ignored. With `@!0`, a very wide
    entry also failed with "Dimension too large" errors, where LaTeX lays the diagram out cleanly. Guards:
    `perfect_kernel_batchxymeasure`.
