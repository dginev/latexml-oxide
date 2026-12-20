## Rows

Residuals found by MSCOUNTLATEX's review probes; each is the same on main 134f9007fed.

v0.8.2:

  - LTXPOOLGROUP — [kernel] a LaTeX pool loaded inside a group (no preload: a trigger such as `\makeatletter`, or a
    braced `\input{x}`, between `\begingroup`/`{` and its end) loses the pool's local definitions at the group's end
    (`\@@input`, `\define@newfont`, `\try@load@fontshape`, the `\lx@enddocument@…` hooks): `\begingroup\makeatletter
    \endgroup\documentclass{article}\begin{document}Text.\end{document}` E=11 where pdflatex has 0 `!`; a plain document
    with the ar5iv preload, `{\input{inc} one.}{\input{inc} two.}\bye`, E=1 (`\@@input`) where pdftex has 0. The eager
    load (tex.rs's triggers, tex_file_io.rs's braced `\input`) runs in the open group and nothing hoists it to global;
    guard `perfect_kernel_batchmscountlatex::latex_pool_loaded_in_a_group_does_not_panic` pins the 11; 3
  - CHARDEFMATHCHARDEF — [kernel] `\chardef\a=5 \mathchardef\b=5 \ifx\a\b` is true (TeX: false, a char_given and a
    math_given differ by command code): both are `RegisterType::CharDef`, compared by value; Perl alike (CharDef.pm:77,
    a KNOWN_PERL_ERRORS candidate). Trigger (pdflatex 0 `!`, "N"): `\chardef\a=5 \mathchardef\b=5
    \ifx\a\b Y\else N\fi`; 1

## Closes

  - MSCOUNTLATEX (plain's `\mscount` defined in LaTeX mode, KNOWN_PERL_ERRORS #1413: latex.rs retracts it at the format
    seam, so a raw pst-node.tex `\psspan` spans; plain, 2.09 and AMS-TeX keep one; repro rows
    `macro-state/mscount_undefined_in_latex_red`, `package-bindings/psspan_raw_pst_node_tex_loops_red`,
    `macro-state/mscount_kept_in_{plain_tex,documentstyle}`, `macro-state/mscount_own_countdef_kept_before_the_pool`,
    `amstex/amstex_keeps_plain_mscount`; guards `perfect_kernel_batchmscountlatex`). With it, a plain document that
    loads the pool by a braced `\input{…}` keeps plain's `\+` (E=2 on main, `\settabs 2\columns \+ left&right\cr`
    after `\input{inc}`), and a pool loaded beside a local `\def\+{\tabalign}` no longer panics at the group's end.
