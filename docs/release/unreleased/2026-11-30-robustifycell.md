  - **etoolbox's `\robustify` inside a table cell no longer breaks the table.** Robustifying a macro with parameters
    in a cell ended the column early and left the macro undefined, and `\ifpatchable` closed the cell's group. Guards:
    the `package-bindings` guard rows.
