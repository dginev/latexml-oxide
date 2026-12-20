## Closes

  - MSCOUNTLATEX (plain's `\mscount` defined in LaTeX mode, KNOWN_PERL_ERRORS #1413: latex.rs retracts it at the format
    seam, so a raw pst-node.tex `\psspan` spans; plain, 2.09 and AMS-TeX keep one; repro rows
    `macro-state/mscount_undefined_in_latex_red`, `package-bindings/psspan_raw_pst_node_tex_loops_red`,
    `macro-state/mscount_kept_in_{plain_tex,documentstyle}`, `amstex/amstex_keeps_plain_mscount`)
