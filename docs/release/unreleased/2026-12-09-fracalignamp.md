  - **An `&` inside a fraction's argument in an alignment cell is a character**, as in TeX: `\frac{\partial\ifx&#1&…}`
    in an `align` no longer ends the column and loses the fraction, and `\tfrac`, `\genfrac` or an amscd arrow label in
    an array cell keep the argument they lost without a word.
