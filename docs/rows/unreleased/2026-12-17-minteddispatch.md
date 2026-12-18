## Rows

Residuals found by MINTEDDISPATCH's probes (pdflatex TL 2025, `[verbatim]{minted}` and `[draft]{minted2}`, no shell
escape; the binding beside stand-in `minted.sty` copies dated 2.9 and 3.7.0).

v0.8.1:

  - MINTEDBEGINLINEOPTS — [binding] minted 3 reads a `[…]` after `\begin{minted}{<lexer>}` on the same line as options
    (`\FV@Environment`'s `\@ifnextchar[`, fancyvrb.sty:93-98, for fvextra's `VerbatimBuffer`): `\begin{minted}{python}
    [linenos]` numbers its lines in pdflatex; ours drops the options without a message (minted 2 errs, as ours).
    Synthetic, no A/B paper; 1
  - MINTEDUNDATEDCOPY — [kernel] a paper's `minted.sty` copy that provides no date reads as `\fmtversion` (a binding's
    `\ver@`, `mark_version`), so the dispatch binds minted 3, where LaTeX's empty `\ver@minted.sty` reads as oldest
    (minted 2). 0 census papers; 1

The escape-side trigger of the 2303.07142 begin-line loss (csquotes' active `"` in a minted escape) is row
MINTEDESCVERBQUOTES (LSTESCAPELEAK's fragment); with `\lx@lst@escape`'s line-end fix the begin line reads its own
tail (guard `perfect_kernel_batchminteddispatch::minted_begin_line_after_an_open_escape_group_keeps_the_body`).

## Closes

  - MINTEDAUTOGOBBLEV3 (`autogobble` with a cut follows the loaded minted: minted 2 dedents the shown lines apart,
    minted 3 the whole body; guards `perfect_kernel_batchminteddispatch::{minted_v2_autogobble_dedents_the_shown_lines,
    minted_v3_autogobble_dedents_the_whole_body}`)
  - MINTEDFIRSTLINEMACRO (`firstline=\fl` read as fancyvrb reads it, a number after expansion; guard
    `perfect_kernel_batchminteddispatch::minted_v2_firstline_macro_dedents_the_shown_lines`)
