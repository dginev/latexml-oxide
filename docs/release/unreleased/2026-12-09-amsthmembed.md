  - **Class copies that inline amsthm 2.20 keep their `{proof}` and `\qedsymbol`**: `\[` carries the `$$` LaTeX
    keeps for amsthm's patch of it, so the patch no longer reads on and swallows the class's following definitions up
    to the next paragraph break (icmart, emsprocart, irmaems, icm2010 and other 2004-2016 classes); a display's
    markup is unchanged.
