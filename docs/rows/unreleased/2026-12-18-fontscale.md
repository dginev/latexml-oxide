## Notes

  - ARSCSSMINFONT and LISTINGFONTSIZE stay open until ar5iv-css ships the floor: the engine half is done, every
    relative size is also `--ltx-font-scale` (OD #1333). Measured with ar5iv-css 0.9.8 in Chrome at 800 and 1400 px:
    a floor of 0.6rem lifts the smallest text from 5.04 px (2203.07814) and 8 px (1611.02036) to 9.33 and 9.6 px;
    p-column cells sized by TeX for the small text then wrap (1611.02036 Table 3: 1 row at 0.6rem, 6 at 0.7rem, none
    at 0.55rem), and listings in side-by-side minipages scroll (2203.07814 A6.F14/F15: scrolled lines 106 → 147 at
    0.55rem, 171 at 0.6rem, 182 at 0.7rem; all in `overflow-x:auto` listings, none lost).
