## Rows

v0.8.2:

  - UNMAPPEDENCWARN — [kernel] text set in an encoding with no font map is read as OT1, told only by
    `Info:missing_font_encoding` (`decoding_encoding`, tex_fonts.rs), so a wrong glyph is uncounted. One Warning per
    unmapped encoding that sets text, `U` excepted, and not a second one where its family already warns
    (`nfss_selected_font`, sect13.rs). Reach: chess LSB/LSF/LSI 588/120/37 papers, IL2 92, mTT 61, LO1 41, LS1 32; 2
  - ENCMAPS2 — [binding] font maps for L7x (14 papers), LCY and OT6, from l7xenc.def, lcyenc.def and ot6enc.def, as
    `t4_fontmap.rs`; until then their own letters print OT1's glyph or are dropped with a Warning; 3

## Notes

  - TXTSYMUNAVAIL stays open: a text symbol neither its encoding nor a default defines (`\dj` under `[L7x]{fontenc}`)
    is dropped silently where pdflatex errs "unavailable in encoding".
