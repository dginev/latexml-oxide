  - **Degree signs, products and French months are right under every input encoding**: with `[applemac]{inputenc}` a unit's "°"
    was "∞", with `[koi8-r]` numprint printed "5в10³" and babel "3 fИvrier", and `kotex` lost letters of "février" with Errors.
  - **numprint's product sign is an operator in formulas and "·" by default**: `$\numprint{5e3}$` had "×" as an unknown symbol after
    an invisible times, and without a language option "×" was printed where LaTeX prints "·".
