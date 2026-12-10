## Rows

v0.8.1:

  - FORESTNARGS — [binding] a forest style with `n args` that appends its own children (`SB/.style n
    args={2}{content=$\frac{#1}{#2}$, if={#1>0}{append={[,SB={0}{#2}]}}{}}` then `[,SB={1}{2}]`) gives one empty
    `ltx_forest_node` and no Warning; pdflatex 0 `!`, nodes 1/2 and 0/2. Rust-only (the forest binding; Perl has none:
    `{forest}` is undefined there and its source leaks as text, 5 errors); a silent loss with a corpus witness:
    1605.07330 Fig. 1 (the Farey tree), seen once ARABTEXBEGIN let its forest environment run; under the forest
    full-support row of OPEN_ROWS.md; 3
  - VERBSTYTAB — [binding] with `\usepackage{verbatim}`, a tab inside `verbatim` prints as Ψ (OT1 slot 9) where pdflatex
    prints a space; with or without arabtex, base and head; Perl prints Ψ too (0 errors), and KPE #165 fixed only the
    kernel's verbatim. Wrong visible content with a corpus witness: 1605.07330 (its Maple appendix); 1

v0.8.2:

  - BEGINONLYENV — [binding] an environment a binding defines only as `\begin{name}` (about 50: `lstlisting`, `minted`,
    `forest`, `dmath`, `NoHyper` …), or whose `\name` form does not open the frame `\end{name}` closes, is invisible to
    a copy of latex.ltx's `\begin` (`\@ifundefined{#1}…\csname #1\endcsname`): a preamble's own copy,
    `\protected\def\begin#1{\@ifundefined{#1}{…}{…\csname #1\endcsname}…\begingroup\let\end\a@l@end…}`, then
    `\begin{figure}\caption{A caption.}\end{figure}` gives 1 Error "Can't close environment figure" and 1 Warning
    (pdflatex 0 `!`; the same with `\let\a@l@end\end` and no arabtex). arabtex's own copy (alatex.sty:113-120) is
    answered by its binding since ARABTEXBEGIN. Witness 2510.12845 (295 errors, its preamble patches `\begin` for
    arabtex; unchanged by ARABTEXBEGIN); reach not measured; 3
  - ARABTEXVERB — [binding] alatex.sty:34-41 replaces `\verb`, so under arabtex an inline `\verb|a%b|` is `<text
    font="typewriter">` instead of the binding's `<verbatim>` (the text is kept, the markup lost); the fix restores the
    kernel's `\verb` as ARABTEXBEGIN restores `\begin`/`\end`, and flips the row of
    `arabtex_utf8_wrapper_environment_ends_at_its_end.tex` that pins the typewriter text; synthetic; 1
  - ARABTEXSETCODE — [expansion] `\begin{arabtext}\\ \setcode{utf8} \begin{center}\textbf{\large …}` (2312.08032
    document.tex:486-489) cascades into 1,001 errors (530 from `\unp@ck@token`, awrite.sty: 265 `unexpected:}` and 265
    `unexpected:\par`; 471 from `\kill@space`: 235 `expected:Match` and 236 `unexpected:\else`) and the TooManyErrors
    Fatal, keeping 2,398 words; the same on base and head. pdflatex errs 9 times (8 "Loading a class or package in a
    group", 1 "Illegal arabic command: \propagate@doendpe" at the `\end{center}` inside `arabtext`, document.tex:490)
    and writes the whole PDF. arabtex is loaded raw (no binding in Perl or Rust). Reach not measured; 3

## Notes

- ARABTEXEDMAC: with plain edmac.tex, aedpatch.sty:183-188 patches `\begin`; the ARABTEXBEGIN restore overwrites that
  patch. Not probed, no witness.
