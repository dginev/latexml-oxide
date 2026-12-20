## Rows

LONG_TAIL:

  - PSFILEWINDOWANGLE — [binding] a `psfile=` special whose `hsize`/`vsize` window cuts a figure turned by an `angle`
    not a multiple of 90 keeps the figure whole: the cut part is no axis-parallel rectangle, so no graphicx `viewport`
    says it. Minimal: `\special{psfile=sq.eps angle=45 hsize=50 vsize=50}` (a 100 bp square): dvips draws 0..50 x
    0..50, ours the whole turned square. Synthetic; 1
  - PSFILEANGLEORDER — [binding] a `psfile=` special scales after it turns (special.pro `@setspecial`: `hsc vsc scale
    ang rotate`), its graphicx options before (`xscale=…,angle=…`, Perl's order too): `\special{psfile=sq.eps
    hscale=50 angle=90}` (a 100 bp square) is 50 x 100 bp in dvips, 100 x 50 bp ours (HTML 134 x 67 px); `hscale=-50
    vscale=50 angle=90` likely reflects about the other axis (unchecked). Synthetic; 1

  - GRAPHICXNEGREFLECT — [post] a negative graphicx factor is shown at its size but never reflected (`physical_ops`,
    `latexml_post/src/graphics.rs`, keeps only crop and turn): `\special{psfile=stripe.eps hscale=-100 hoffset=100}` and
    `\includegraphics[scale=-1]{stripe.eps}` put dvips's ink on the right (or turned 180°), ours reuse the natural render
    with the ink on the left; both factors negative is a 180° turn, one needs a raster flip. Synthetic; 1
  - GRAPHICXNEGSIZE — [post] a negative `width`/`height` is still drawn 1 px wide (the magnitude is taken for `Scale`, not
    `ScaleTo`): `\includegraphics[width=-50bp]{f.eps}` 1×1, `[height=-50bp,width=50bp]` 67×1, where dvips draws 50×50
    reflected. Synthetic; 1
  - GRAPHICXNEGSVG — [post] (suspected) the vector path still clears its sizing for a negative factor
    (`graphics.rs` `size_svg` branch): `scale=-0.5` gives an `<img>` of 108×54 but an SVG root of its natural 216×108,
    full size under a stylesheet that sizes the object `auto`; its comment's "1x1" reason is stale. Synthetic; 1

## Notes

  - PSFILEWINDOWEMPTY: a `psfile=` window or `clip` box that cuts all the ink draws nothing in dvips; ours keeps the figure whole.
  - PSFILEHSIZEUNIT: `hsize=3in` is dvips's `3 @hsize` (a 3 bp window); ours keeps Perl's `width=3in`, per the brief.

## Closes

  - PSFILEHSIZECLIP
  - PSFILEBBOX
