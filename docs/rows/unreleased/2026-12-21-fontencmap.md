## Closes

  - QA69 — FIXED: an encoding without a font map decodes through OT1 wherever the document's encoding is selected, a
    symbol T1, OT1 or TS1 also names prints their glyph, and T5 has its map (OD #645, #777). IL2's own quotes `\clqq` and
    `\crqq` still drop: ENCMAPS2. The row understated it: T5 is 761 papers, IL2 lost characters too (33 of 92 papers),
    and 2605.10376 is a fontspec paper, no T5 witness. U stays as it is.

## Rows

v0.8.1:

  - BOXACCENTS — [kernel] `minipage`, `\parbox` and the `tcolorbox` environment do not put the kernel's accents back
    (`\@parboxrestore`, latex.ltx:16277 `\let\'\@acci` …), so inside `tabbing` `\begin{minipage}{3cm}m\'a \=o \`e\end{minipage}`
    gives 9 Errors and the `\parbox` form 5, letters lost (pdflatex 0, "má ō è"); after `\def\'#1{P#1}` they print `Pa`,
    pdflatex `á`. Fix: the three lets where those boxes open, now that `\@acci` … are our accents; 2

v0.8.2:

  - UNMAPPEDENCWARN — [kernel] text set in an encoding with no font map is read as OT1, told only by
    `Info:missing_font_encoding` (`decoding_encoding`, tex_fonts.rs), so a wrong glyph is uncounted. One Warning per
    unmapped encoding that sets text, `U` excepted, and not a second one where its family already warns
    (`nfss_selected_font`, sect13.rs). Reach: chess LSB/LSF/LSI 588/120/37 papers, IL2 92, mTT 61, LO1 41, LS1 32; 2
  - ENCMAPS2 — [binding] font maps for IL2 (92 papers), L7x (14), LCY and OT6, from il2enc.def, l7xenc.def, lcyenc.def and
    ot6enc.def, as `t4_fontmap.rs`; until then their own letters print OT1's glyph or are dropped. Under
    `[IL2]{fontenc}` and `[czech]{babel}` `\uv{cz}` prints „cz“ in pdflatex, `cz` here: `\clqq` (slot 254) goes with a Warning,
    `\crqq` (il2enc.def:144, `\char255`) silently; 3
  - TEXTCMDREDEF — [kernel] `\DeclareTextCommand` leaves a class's `\def\d`, `\def\c` or `\def\b` in place where
    latex.ltx:9848 redefines it (`text_command_may_define`, sect08.rs; `\DeclareTextAccent` does redefine): after
    `\def\d#1{D#1}\def\c#1{C#1}` and `[T5]{fontenc}`, `\d a \c c` prints `ạ ç` in pdflatex, `Da Cc` here; T2A alike; 2
  - VNTEXT5 — [binding] `\usepackage{vntex}` (and its input-encoding options) does not select T5: vntex_sty.rs, written
    when TeX Live had no vntex.sty, loads t5enc.def's commands only, so `Ơn Ấn` prints `n ´n`; `[T5]{fontenc}` and
    `[utf8]{vietnam}` are right. Fix: load the real vntex.sty where it is found. RED
    `unicode-catcodes/vntex_selects_t5_red`; 2

## Notes

  - TXTSYMUNAVAIL stays open: a text symbol neither its encoding nor a default defines (`\dj` under `[L7x]{fontenc}`)
    is dropped silently where pdflatex errs "unavailable in encoding".
