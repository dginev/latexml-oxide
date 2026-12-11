  - **Long verbatim and listing lines wrap where the PDF wraps them**: a `spverbatim` line breaks at its spaces, as
    spverbatim's breakable spaces let pdflatex break it (the verbatim is marked `ltx_verbatim_breakspaces`, and its
    spaces are plain spaces, no longer no-break spaces), and a `listings` listing set with `breaklines` (directly, by
    `\lstset`, by a style, or tcolorbox's `tcblatex` style) is marked `ltx_lst_breaklines`; LaTeXML.css wraps both. A
    numbered listing's lines no longer show blank rows before their code where the page keeps their spaces. An
    ACM `\showeprint` in an acmart bibliography is a link to the arXiv abstract (`arXiv:` + the eprint), and
    `\showeprint[hal]{…}` prints `hal:…`, as acmart sets them, instead of the bibliography file's plain-text fallback.
    Guards: `perfect_kernel_batchoverflowwrap`.
