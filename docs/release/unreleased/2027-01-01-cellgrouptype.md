  - **Tables written by Sphinx convert without errors and lose no text**: `\currentgrouptype` is 6 inside a table, as in TeX,
    so a command that leaves the groups of a cell until it reads 6 stops there, and `\@arstrutbox` has the row's height,
    which Sphinx's merged cells divide by.
