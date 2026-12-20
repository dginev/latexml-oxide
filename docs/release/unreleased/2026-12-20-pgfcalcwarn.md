  - **calc's `\heightof` or `\widthof` in a pgf expression is a Warning again, as in 0.8.0.** TeX Live 2025's pgf
    rejects the name; calc's value is used, as pgf before 3.0.1 computed it (a TikZ `y=\heightof{\strut}`). Without
    calc, the undefined `\widthof` stays an error.
