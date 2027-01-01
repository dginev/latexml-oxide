  - **Tables written by Sphinx keep their rows, and the tables after them stay tables**: `\currentgrouptype` is 6 inside a
    table, as in TeX, so a command that leaves the groups of a cell until it reads 6 stops there, and `\@arstrutbox` has the
    row's height, which Sphinx's merged cells divide by. One paper was a Fatal error since 0.8.0; others lost tables and text.
