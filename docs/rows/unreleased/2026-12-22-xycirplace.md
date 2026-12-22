## Closes

  - XYCIRPLACE (KNOWN_PERL_ERRORS #1548; witnesses quant-ph0511056, 1512.07892, 1703.10793, math0602047). Guard repros
    `graphics-tikz/xy_arc_stands_on_its_centre`, `graphics-tikz/xy_xycircle_centre_and_line`,
    `graphics-tikz/xy_xycircle_dotted_dashed_double`
  - XYRULESLANT (same entry). Guard repro `graphics-tikz/xy_straight_rule_is_level`
  - XYTAILHEAD (1008.0370, 1307.4682). Guard repros `graphics-tikz/xy_arrow_head_at_the_start_of_a_level_arrow`,
    `graphics-tikz/xy_turned_arrow_runs_level_below_its_row`
  - XYGRAPHHOOK (2606.19003). Guard repro `package-bindings/xypic_leaves_graph_undefined`

## Rows

v0.8.2:

  - XYCIRCLEOBJ — [pictures] an object as `\xycircle`'s line is one dotted circle; TeX sets copies of it around the circle
    (xycurve.tex:2522-2562): `\xy (0,0)*\xycircle<20pt>{++\dir{<}}\endxy`, `{\dir{-}}`; Perl alike, synthetic; 1

## Notes

  - A straight `\dir{-}` keeps the driver's common 1px stroke, as its slanted lines, curves and frames do; TeX's 0.4pt
    (0.55px) for the rules alone would print them grey beside those.
  - A circle and the cross of its `\targ` share their centre now; the nested picture that holds them stands 0.9px (`\targ`) or
    1.2-2.5px (`\controlo`) above its wire in Chrome with ar5iv.css, as before: XYFOSTRUT.
