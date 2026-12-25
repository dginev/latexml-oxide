## Closes

  - BLOCKNODE (v0.8.1) — is fixed: one rule takes a paragraph apart (`base_utilities/paragraph_unwrap.rs`), and
    `insert_block` returns the nodes in the tree (OXIDIZED_DESIGN_DIVERGENCES #244)
  - VSPACEINHBOX (v0.8.1; no row, ar5iv issue 465) — is fixed: KNOWN_PERL_ERRORS #1666, 2003.02320 Fig. 4
  - ADDCHILDNULL (v0.8.1) — is fixed: 2401.10137 converts whole; `{itembox}`'s title went into a freed paragraph
  - ARABTEXSETCODE (v0.8.1) — is fixed: 2312.08032 converts whole, 1,001 errors and a Fatal before

## Rows

v0.8.2:

  - FLUSHINCENTERING — [engine] a `{flushleft}` or `{flushright}` inside a float's `\centering` is centred, TeX sets
    it at its side: the notes under a table (63 of 35,942 papers: 1109.0388); inside `{center}` it is right
    (`ALIGNING_CAPTURE`); 2
  - CENTERTHENRAGGED — [engine] in a float's minipage, `\centering A\par{\raggedright B\par}C` loses the centring of A
    and C; 1
  - PARBOXTEXTCENTRED — [css] LaTeXML.css centres the lines of a centred `\parbox` or `{screen}`, TeX justifies them;
    ar5iv.css is right for a `\parbox` (2308.02720; with BOXPLACE); 1
  - ITEMBOXTITLE — [post] ascmac's `{itembox}` title is an `ltx:note role="itembox-title"`, which HTML hides behind a
    `†` mark; the PDF prints it on the frame (2401.10137 Fig. 3 and 5, 2402.10627, 2502.04706). In a display formula
    two titles stand together after it; 1

## Notes

  - VSPACECELLNODE: a TikZ node with a tabular whose cell holds a `\vspace` is as high as without it (42 px, TeX 67).
  - `\vskip` in an `\hbox` is a TeX error we do not report.
