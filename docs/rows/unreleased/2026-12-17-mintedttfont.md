## Rows

Residuals found by MINTEDTTFONT's probes (pdflatex TL 2025, `\usepackage[verbatim]{minted}`, no shell escape).

v0.8.1:

  - NOTMATHALPHANAME — [kernel] a text font switch in math warns naming the family's default, not the command:
    `$a \ttfamily b$` gives `Warning:unexpected:\ttdefault Command "\\ttdefault" invalid in math mode`, pdflatex
    "LaTeX Error: Command \ttfamily invalid in math mode" (latex.ltx `\not@math@alphabet`). Now reached by a
    `\mintinline` in math (2105.01632, 2 Warnings; pdflatex 2 Errors). Pre-existing (MAIN1362 alike); 1
  - MINTEDCACHELANG — [binding] a minted display drawn from a `_minted/` frozencache has no `ltx_lst_language_<lang>`
    class (`class="ltx_lstlisting"`), where the uncached listing has it. Pre-existing; 1
  - AR5IVTTNEST — [css] under ar5iv.css 0.9.6 `.ltx_text{font-family:var(--text-font-family)}` resets every nested
    `ltx_text` without its own `ltx_font_*` class to serif, inside a typewriter span too: in minted/listings code the
    spaces and strings after the first run render in Noto Serif (2112.05682 S4.F1 lines 5 and 44; `\texttt{ab
    \textit{cd}}` the same). Fix in ar5iv-css: `.ltx_font_typewriter
    .ltx_text:not([class*=ltx_font_]){font-family:inherit}`, mirroring its `.ltx_font_typewriter .ltx_parbox
    .ltx_text:not([class*=ltx_font_])` rule (sans the same); pre-existing; 2

## Closes

- MINTEDTTFONT (a minted listing is set in fancyvrb's font, typewriter with straight quotes: `basicstyle` is
  `\lx@minted@setupfont`, fancyvrb's `\FV@SetupFont` fonts, and `upquote` follows fvextra's `curlyquotes`; guard
  `perfect_kernel_batchmintedttfont::minted_sets_typewriter_with_straight_quotes`; 2105.06361, 2401.13034, 2405.21060,
  2112.05682)
- MINTEDFONTSIZE (minted's `fontsize`, `fontfamily`, `fontseries`, `fontshape` set the listing's font through
  `\fvset`, as fancyvrb reads them; same guard)
