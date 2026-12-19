## Closes

  - PASJBIBLABEL (rc2 regression, no row of its own: a PASJ `\bibitem` label `{M{\u}ller}` raised 2 Errors that
    pdflatex never meets; guards `perfect_kernel_batchpasjbiblabel`)

## Rows

v0.8.1:

  - PASJCITE — [binding] a shipped PASJ class's own `\citep` prints a bold "?": its `\b@key` (`\@set@biblabel`'s
    `\bibcite{key}{{author}{year}}`, pasj01.cls:1626-1645) is never defined under the locked `\bibitem`
    (2311.01721: 84 citations; 0.8.0 alike). Pre-existing; 3

LONG_TAIL:

  - NATLABELDATA — [digestion] natbib's `\bibitem` digests its raw label as typeset text:
    `\bibitem[{M{\u}ller}(2016)]{x}` errs 4 times uncited (pdflatex 0) and 4 under `\citet` (pdflatex 2); the general
    reading is row LBIB. Pre-existing, synthetic; 2
