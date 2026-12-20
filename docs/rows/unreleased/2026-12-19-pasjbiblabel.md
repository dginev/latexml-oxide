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
    reading is row LBIB; PASJ classes hand the label to natbib too (pasj01.cls:4344 hook; 10 of 65 PASJ papers load
    natbib: pdflatex 0 Errors, ours 4). Pre-existing; 2
  - PASJLABELGDEF — [digestion] a PASJ label's code runs at its `\bibitem` (`{\gdef\sent{NEW}Smith}`, a `\begingroup`, an
    `\egroup` or `\endgroup\endgroup`: pdflatex 0 Errors, ours 3-4); pdflatex never typesets it. Perl alike, synthetic; 1
  - HYPERREFIMPLIED — [binding] a binding that loads hyperref where its package does not (html_sty.rs:8; Perl
    html.sty.ltxml:18 alike) clears the PASJ untypeset-label flag (hyperref_sty.rs:172-176): pasj01 + a shipped
    `html.sty` without hyperref + `\bibitem[{M{\u}ller}(2016)]{a}` gives 2 Errors where pdflatex has 0 (review PASJR1
    t_html.tex). Synthetic; 1
  - OD1335LEN — `docs/parity/unreleased/OD-1335.md` is 43 lines against the 8-line fragment rule; trim to the rule,
    exceptions and guards; 1
