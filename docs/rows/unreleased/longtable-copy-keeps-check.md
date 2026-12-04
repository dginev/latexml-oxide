## Rows

- v0.8.1:
  - NOSKIPRESET — (LTCHECKFREE; DG 2026-12-04 interim, normal ranking) clear `\if@noskipsec` at `\begin{document}`
    (latex.ltx:9509), add fancyvrb's vertical-mode `\par` (fancyvrb.sty:646), restore longtable.sty:93 in the binding's
    `\longtable` and remove OD #1202's stock keep; witnesses `paragraph-mode/noskipsec_reset_by_document_red.tex`, a
    changed copy keeping the :93 line (empty paragraph before each table); 3
  - LT-ENDCONTENT — (LTCHECKFREE) a longtable.sty copy whose `\endlongtable` adds visible material is set with the
    binding's `\endlongtable`, dropping it (pdflatex prints it); 1
  - LT-SHIPPED-OWNS — (LTCHECKFREE) with the paper's own longtable.sty, a stand-in copy read later that redefines a
    longtable name (`\setlongtables`) keeps LaTeXML's definition (pdflatex: the copy's text); 1

## Notes

- VERBENDPAR: text, a fancyvrb `Verbatim`, text with no blank line runs on as one paragraph (pdflatex and Perl split it).
- VBOXPARA: a `<p>` opened by vertical-mode `\hbox`es outlives vertical mode (Perl the same).
- LTCHECKFREE-R13: a copy declared longtable under another name, then `\usepackage{longtable}`: pdflatex reloads it (3 errors), ours 0.
- LT-ENDORDER: a copy defining `\endlongtable` before `\longtable` pairs its `\longtable` with the binding's end.
- LT-MISSED-COLFLAG: mnras, elsarticle `[5p]`, ltablex and xltabular in two columns miss longtable's column Error.
- LT-PATCHCMD: a `\patchcmd` keyed on the tagging line of a stock `\longtable` fails, as on base.
- LT-GUARDSKIP: the stock-copy guard fails rather than skips on a TeX Live whose `\longtable` matches neither stock shape.
