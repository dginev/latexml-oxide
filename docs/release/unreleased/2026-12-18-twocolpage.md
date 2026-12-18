  - **Two-column documents use their real column width.** `\columnwidth`, `\linewidth` and `\hsize` now follow the
    page as LaTeX sets them: half the text width less the column separation in a two-column document, the full text
    width after `\onecolumn`, in a `\twocolumn[…]` header, in the title block, in cuted's `{strip}`, widetext's
    `{widetext}`, REVTeX's abstract and acmart's teasers. The two-column classes LaTeXML
    knows (article, book, IEEEtran, elsarticle, amsart, mnras, REVTeX, acmart and others) also give their real
    `\textwidth`. Images, rules, boxes and pgfplots axes sized from these widths now come out at the PDF's size, and
    pgfplots papers that failed with "Dimension too large" convert cleanly. Guards
    `perfect_kernel_batchtwocolpage::*`.
