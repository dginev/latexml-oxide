## Closes

  - QA69 — FIXED: an encoding without a font map decodes through OT1 wherever the document's encoding is selected, its
    symbols are T1's, OT1's or TS1's, and T5 has its map (OD #645, #777). The row understated it: T5 is 761 papers, IL2
    lost characters too (33 of 92 papers), and 2605.10376 is a fontspec paper, no T5 witness. U stays as it is.

## Rows

v0.8.2:

  - UNMAPPEDENCWARN — [kernel] text set in an encoding with no font map is read as OT1, told only by
    `Info:missing_font_encoding` (`decoding_encoding`, tex_fonts.rs), so a wrong glyph is uncounted. One Warning per
    unmapped encoding that sets text, `U` excepted, and not a second one where its family already warns
    (`nfss_selected_font`, sect13.rs). Reach: chess LSB/LSF/LSI 588/120/37 papers, IL2 92, mTT 61, LO1 41, LS1 32; 2
  - ENCMAPS2 — [binding] font maps for L7x (14 papers), LCY and OT6, from l7xenc.def, lcyenc.def and ot6enc.def, as
    `t4_fontmap.rs`; until then their own letters print OT1's glyph or are dropped with a Warning; 3

  - VNTEXT5 — [binding] `\usepackage{vntex}` (and its input-encoding options) does not select T5: vntex_sty.rs, written
    when TeX Live had no vntex.sty, loads t5enc.def's commands only, so `Ơn Ấn` prints `n ´n`; `[T5]{fontenc}` and
    `[utf8]{vietnam}` are right. Fix: load the real vntex.sty where it is found. RED
    `unicode-catcodes/vntex_selects_t5_red`; 2

## Notes

  - TXTSYMUNAVAIL stays open: a text symbol neither its encoding nor a default defines (`\dj` under `[L7x]{fontenc}`)
    is dropped silently where pdflatex errs "unavailable in encoding".
