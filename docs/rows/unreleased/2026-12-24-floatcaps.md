## Closes

  - FLOATCAPS (v0.8.1) — is fixed, with the points its two additions name (`\captionof` after sub-figures, `{subfigure}` in a
    table, an anchor in a caption, a `\label` after the table of a `\captionof` minipage, capt-of's table in a figure
    after its sub-figures; before them: `captionof_table_before_the_subfigures_red`) but `\ffigbox`: FLOATROWBOX (below)
  - CAPSTEPTWICE (v0.8.1) — is fixed: `\@caption` steps nothing (FLOATCAPS, OXIDIZED_DESIGN_DIVERGENCES #1572)
  - SUBTYPEAS (v0.8.1) — is fixed: a sub-float is `sub\@captype` (FLOATCAPS)
  - PHANTOM2 (LONG_TAIL) — is fixed: `\phantomsubcaption` sets the sub-type (FLOATCAPS)

## Rows

v0.8.2:

  - CAPTWO — [kernel] two main captions in one float: both labels name the last number (KNOWN_PERL_ERRORS #396; 1906.05996,
    1910.02034, 2501.14271, 2406.07546, 2407.03746). A caption would need to make a panel of its own; 2
  - FLOATROWBOX — [package-bindings] two `\ffigbox` in a `floatrow`, and `\ttabbox` in a figure: floatrow's `\vbox`es are no
    boxes `begin_caption_box` knows, so the labels name the outer float, and with a `subfloatrow` the sub-figures
    count as figures 3 and 4 for 2a and 2b (1702.04225, 2007.00280, 2103.16229, 2309.16519,
    2310.15055, 1509.01572). RED `captions-floats/floatrow_boxes_own_their_captions_red`; 2
  - SUBCAPCMDS — [package-bindings] subcaption's `\subcaptionlistentry` and `\subcaptiontext` are undefined (1 Error each), and
    caption's `\captionbox` leaves its label on the outer float, as FLOATROWBOX; 1
  - INLINEPANEL — [digestion] a captioned minipage after ink or `\ ` on its line is an inline box, so its caption is
    hoisted out and its label names the float: `x \begin{minipage}…\subcaption{A}\label{a}` prints "1" for "1a"; 2
  - SUBCAPSTAR — [package-bindings] `\caption*` in a sub-float and `\subcaption*` print at normal size, not in subcaption's
    small font; 0
  - SUBFIGCONT — [package-bindings] a `\ContinuedFloat` float with its caption first restarts subfig's letters: `\@ccflag`,
    subfig.sty:564-590; 0
  - SUPERTABLABEL — [package-bindings] a `\label` after supertabular's `\topcaption` stands before the table's element and
    names the previous table (2603.08400); 0
  - CAPINBOX — [figures] a figure whose one minipage holds all its sub-figures becomes that minipage, so the main caption
    under it takes the minipage's width (1508.05918 Fig. 3; `{subfigure}`s in a minipage the same); 0
  - CAPNODE — [graphics-tikz] a `\subcaption` in a minipage in a TikZ node numbers the figure, not a panel (2110.08325); 0

## Notes

  - No witness, so no row (RED `captions-floats/*_red`): floatrow's `capposition` (floatrow.sty:958-961) places the caption,
    not caption's `position`: "0a" for "1a".
  - RED too: a `\caption` after a bare `\subcaption` in a box with `type=figure` loses its "(c)" and its number.
  - RED too: `\captionof{table}` in a figure before its sub-figures (2604.24645, no reference prints them): 9a for 11a.
  - As before: subfig's `\phantomcaption` undefined with a paper's own caption3 and `[caption=false]`; 2308.10122 has three
    labels 7 for 7a-7c.
  - FLOATFOOT stays open: which floats letter their footnotes is the class's, so its binding must tell `begin_float`.
  - CREFTWOCAP: a `\caption` and a `\captionof{table}` in one minipage keep their numbers (repro
    `captions-floats/caption_and_captionof_in_one_minipage`); two captions of ONE type there are CAPTWO.
  - No arXiv witness, so no row: `\subcaptionbox` after a bare `\subcaption` prints a stray "0pt"; two `\subcaption` in one
    `{subfigure}`: the first label reads 1c for 1b (both on MAIN1541 too).
  - 2406.03099 Figure 2: the two plots of a row stand further apart at 1280 px than in the PDF; their sizes are right.
  - No arXiv witness, so no row: `\captionbox*{z}{C}` prints "Figure 3" with a star for its caption; subfig's
    `\hspace{3pt}\caption{…}\subfloat` reads 3a for 4a.
  - No arXiv witness: a `\caption` in a box inside `\sbox`/`\usebox` leaves its label on the float (1 for 1a).
