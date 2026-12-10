  - **Class copies that inline amsthm 2.20 keep their `{proof}` and `\qedsymbol`.** `\[` carries the `$$` LaTeX
    keeps for amsthm's patch of it, so the patch no longer reads on and swallows the class's following definitions up
    to the next paragraph break (icmart, emsprocart, irmaems, icm2010 and other 2004-2016 classes); a display's
    markup is unchanged.
  - **A cell's `\aftergroup` material no longer aborts the conversion.** A box built from a table or alignment
    cell's `\aftergroup` list — amsthm's `\qedhere` square in an `align*` row, a `\lefteqn` — read the alignment
    while the cell's end still held it, and the conversion stopped with a panic; it now converts with the cells whole.
