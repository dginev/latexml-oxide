## Rows

Residuals found by INLINETIKZBASE's probes; each is the same on main 9701d298bba.

v0.8.2:

  - SVGPXEM — [binding] a pgf picture's `svg:svg` `width`/`height` are px (`pgfsys_latexml_def.rs:512-517`, also put on
    the `ltx:picture`), where Perl writes em in the picture's font (`emValue(2, $font)`,
    pgfsys-latexml.def.ltxml:87-88): the arrow of repro `graphics-tikz/inline_tikz_in_formula_sits_on_the_line` is
    `width="59.38" height="18.68"`, Perl's `width="4.29em" height="1.35em"`. Visible effect: node labels render smaller
    than the formula around them (13.3px against 16px in Chrome: the foreignObject's `font-size:10pt`, which Perl writes
    too, under ar5iv.css's `--svg-text-size:.82em`), where the PDF sets them at the text size. Unmeasured reach; 2
  - PICSYMBASELINE — [post] a LaTeX `picture` inside a formula is a bare svg in its mtext with no `vertical-align`
    (the SVG pass makes it after math; Perl the same): picture-made symbols sit on the line by their box bottom, not
    their baseline. 1505.02579 (a picture in a formula's `menclose notation="updiagonalstrike"`): 2 INLINEDROP on main
    and here, its HTML byte-identical; 21 of 2001.07488's 22 INLINEDROP were INLINETIKZBASE's mechanism (one left: a
    picture in a subscript, on its line). Synthetic:
    `$f:\begin{picture}(20,10)\put(0,0){\line(1,0){20}}\end{picture}$`; 2

## Closes

  - INLINETIKZBASE (new: a picture that is one token of a larger formula is the wrapped picture alone in its mtext,
    Perl `pmml_text_aux` MathML.pm L1061-1063; nested math keeps its `ltx:Math`, OXIDIZED_DESIGN_DIVERGENCES #101;
    guards `perfect_kernel_batchinlinetikzbase`)
