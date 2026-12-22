## Closes

  - PARPICFIG (v0.8.1), FLOATROWBOX (v0.8.1), MAKEBOX0FIG (v0.8.1), MINIPAGESQUEEZE (v0.8.2) — ar5iv-css #95, #97, #98 (readers get them with its
    next release). Pictures under 20 px at 1280 px, 0.9.7 against main: math0606318 2 → 0 of 22, 1411.6363 6 → 0 of 35, 1809.04729 7 → 0 of 8,
    2111.12486 14 → 5 of 15 (the 5 are its inline symbols)
  - IMGBGALPHA (#97), INLINEIMG1REM (#95, #98), MINIPAGECENTERAR5IV (#96), HDOTSFORROW (#101), ALGIOLABEL, ALGREQUIREOVERLAP and
    ALGXREQUIREWIDTH (#88) — fixed on ar5iv-css main, same release
  - SIFIGPAD — an item of SIUNITX
  - PICLABELSIZE — an item of DRAWTEXT below
  - SKAKFONT — is CHESSMAP below
  - DUMPTRIM (v0.8.1) — moves to v0.8.2: only its `LATEXML_NODUMP` measurement is left

## Rows

v0.8.1:

  - FLOATCAPS — [captions] which caption owns a float's number: sub-figures in a minipage take the main caption's number (Rust-only;
    1910.02034), and four more shapes of a caption before, inside or beside its sub-captions; 5
  - NUMBERS — [numbering] a wrong number with no message: `\eqno` with a script (Rust-only), IEEEtran and mnras paragraphs, iopart's
    enumerate, `\newfloat` over an existing counter, cimento's marks; 5
  - DRAWTEXT — [pictures] a picture inside a TikZ node loses its drawing with no message (2505.18782: 124 nodes); a picture's labels are
    set at the page's size, up to 1.7 times too large (2003.04321, ar5iv issue 361); small text in a node keeps the page's leading; 5
  - CODEBLOCK — [algorithms] a block's indent is stated, so that a wrapped line can keep it (prepares ALGNOWRAP); 2

v0.8.2:

  - DUMPTRIM — [perf] measure an init without a dump (`LATEXML_NODUMP`) against the trimmed dump; 1
  - CHESSMAP — [fonts] skak's three chess encodings have no glyph map, so `\showboard` prints "rmblkans / opopopop"; easytable's shogi grid
    is torn (ar5iv issue 237, 1911.08265); 10 of 35,942 papers; 3
  - FLOATTWONUM — [captions] two `\caption`s in one float keep one number (KNOWN_PERL_ERRORS #396; 2004.14180; 12 of 1,003 papers have the
    shape); each caption needs a panel of its own with its content; HARD; 5
  - CKPTLIST — [kernel] `\cl@@ckpt` lists only `page` where LaTeX lists every counter (asl.cls's `\savecounters@`, 0705.0395); the first
    value must be set before the first counter; 2
  - NICELABELCELL — [binding] `{NiceTabular}`'s second option group and nicematrix's label cells and diagonal nodes; in one commit with
    NICENOTE, since the group alone would hide the notes (2206.12224, 2404.03434); 2
  - ENVHALFLOCK — [kernel] the lock refuses `\def\eqnarray` but lets `\let\endeqnarray` pass, so half a redefinition stands (1905.10562:
    26 Errors; 1 of 1,087 papers); 2
  - FEYNPICT — [pictures] feynmf's and feynmp's `{fmfgraph}` prints a note "(Feynman diagram, WxH)"; 10 of 76 papers ship the drawn file,
    the others need MetaPost at conversion time (0807.1434, 1003.5820); about 65 of 30,000 papers; HARD; 5
  - CLEARPAGEPAR — [layout] `\clearpage` and `\cleardoublepage` do not end the paragraph: `one\clearpage two` prints "onetwo"
    (latex.ltx:20414-20429; `sect12.rs`); Perl alike; 2

## Notes

  - ALGNOWRAP, LSTLINEBGRD and WRAPALGCLIP share CODEBLOCK's files. WRAPALGCLIP needs a witness that may be used in tests.
  - IMGCELL: images of one table drawn at different scales (1606.00144 figures 2-8, 1403.6193 Fig. 8, 2505.06393 Figs 5-6, 2509.22283). "No
    wider than the width attribute" is wrong: 1105.3736 and 2006.01873 fill the column in the PDF and today, and would shrink to 39 % and
    78 %. PANELS settles it (FIGURE_MODEL §1); in cells outside figures 2 of 6 papers change by little.
  - Settled, no row: `\afterpage` tables numbered in page order (2605.13555), a `\label` after `\section*` (TeX's stale number), 2202.12336's
    `fig:prd*` (its own `subfig` default), 2002.07641 (OD #793).
