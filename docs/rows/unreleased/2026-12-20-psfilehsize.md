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

## Notes

  - PSFILEWINDOWEMPTY: a `psfile=` window or `clip` box that cuts all the ink draws nothing in dvips; ours keeps the figure whole.
  - PSFILEHSIZEUNIT: `hsize=3in` is dvips's `3 @hsize` (a 3 bp window); ours keeps Perl's `width=3in`, per the brief.

## Closes

  - PSFILEHSIZECLIP
  - PSFILEBBOX
