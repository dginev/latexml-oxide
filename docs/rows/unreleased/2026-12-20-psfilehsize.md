## Rows

LONG_TAIL:

  - PSFILEWINDOWANGLE — [binding] a `psfile=` special whose `hsize`/`vsize` window cuts a figure turned by an `angle`
    not a multiple of 90 keeps the figure whole: the cut part is no axis-parallel rectangle, so no graphicx `viewport`
    says it. Minimal: `\special{psfile=sq.eps angle=45 hsize=50 vsize=50}` (a 100 bp square): dvips draws 0..50 x
    0..50, ours the whole turned square. Synthetic; 1

## Notes

  - PSFILEWINDOWEMPTY: a `psfile=` window that cuts all the ink (`hsize=0`, or `angle=90` with no offset) draws nothing
    in dvips; ours keeps the figure whole, as content (PSFILEHSIZE).
  - PSFILEHSIZEUNIT: `hsize=3in` is dvips's `3 @hsize` (a 3 bp window); ours keeps Perl's `width=3in`, per the brief.

## Closes

  - PSFILEHSIZECLIP
