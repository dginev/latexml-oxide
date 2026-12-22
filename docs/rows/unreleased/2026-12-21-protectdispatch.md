## Rows

LONG_TAIL:

  - PDFTEXTENC — [binding] `\hypersetup{pdfauthor={Szcz\textpolhook{e}sniak},pdftitle={A \textesh}}` with tipa records
    the creator `SzczT312esniak` and drops the ʃ (pdflatex, 0 `!`: the title "A ę ʃ"): `\lx@pdfstringdef` (hyperref_sty.rs)
    expands `\UseTextAccent{T3}` where hyperref reads the text in PU (hyperref.sty:386-560). The same before the batch; 2

## Notes

  - **A text command dispatches on the font encoding only while typesetting** (latex.ltx:9871-9888): in `\protected@edef`,
    `\typeout` and `\bibitem[…]` it stays one token. Guards `unicode-catcodes/*_waits_under_protect.tex`.
  - With `\protect` left at `\string`, `\noexpand` or undefined, a declared text command prints nothing, as in pdflatex.
  - `\UseTextSymbol{OT4}{\cs}` typed in a `\protected@edef` is stored expanded (robust in latex.ltx:9966); it prints alike.
  - tipa's `\textipa{\|[t}` stored by a `\protected@edef` prints `∥[t`, pdflatex t̪: `\|` expands to our internal there. Before the batch too.
