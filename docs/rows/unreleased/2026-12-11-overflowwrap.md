## Rows

Closed by OVERFLOWWRAP (markup side of PAGEOVERFLOW's ar5iv issues 341, 130 and 277; guards
`perfect_kernel_batchoverflowwrap`): the obeyed space is `\@xobeysp` (latex.ltx:15431), so spverbatim's
`\mbox{}\space` (spverbatim.sty:43) is a breakable space and its verbatim is `ltx_verbatim_breakspaces`
(`white-space:pre-wrap` in LaTeXML.css); a listing set with `breaklines` is `ltx_lst_breaklines` (its lines and spaces
`pre-wrap`, `overflow-wrap:anywhere`); acmart's `\showeprint` (acmart.cls:3595-3608) links an arXiv eprint. Witness
renders, pinned Chrome at 1280 px, `doc_overflow_px` base → head with the pinned ar5iv.css → head with the companion
ar5iv-css rules below: 2302.04761 1422 → 1422 → 0, 2203.13474 719 → 719 → 0, 2108.07258 136 → 0 → 0. Also closed:
LSTLINEWS (ar5iv issue 344): the XSLT drops a listing line's tags' indentation, which showed as blank rows (a numbered
line under the pinned ar5iv.css 120 px → 24 px at 1280 px; guard `numbered_breaklines_listing_lines_hold_no_indentation`).

Residuals found by OVERFLOWWRAP; each is the same on main (MAIN1317).

v0.8.1:

  - AR5IVWRAPCSS — [css] ar5iv-css companion to OVERFLOWWRAP: ar5iv.css (0.9.6) drops LaTeXML.css, and its
    `.ltx_listing .ltx_listingline{white-space:pre!important}` and `.ltx_lst_space{white-space:pre!important}` sit in
    `@layer components`, where a layered `!important` beats any unlayered one, so the listing rules go in that layer:
    `.ltx_verbatim.ltx_verbatim_breakspaces{white-space:pre-wrap}` (beats `.ltx_verbatim:not(code)`, unlayered or not) and
    `@layer components{.ltx_listing.ltx_lst_breaklines .ltx_listingline{white-space:pre-wrap!important;overflow-wrap:anywhere}
    .ltx_listing.ltx_lst_breaklines .ltx_lst_space{white-space:pre-wrap!important}}` (without the second rule the
    `.ltx_text{overflow-wrap:break-word}` spans keep the min-content wide and a `p{}` table of listings stays 1690 px);
    ar5iv issues 341 (2302.04761), 130 (2203.13474). Also ar5iv issues 490, 539 and 552 (`breaklines` + `numbers` listings) and 569 and 570 (2507.00833: 6
    `breaklines` prompt listings; the served 0.8.0 page
    predates OVERFLOWWRAP); 1

v0.8.2:

  - OBEYSPMISS — [digestion] an obeyed space read as unbreakable where pdflatex breaks (`obeyed_space_breaks`,
    fail-safe; OXIDIZED_DESIGN_DIVERGENCES #1298): a kern followed by glue (`\def\@xobeysp{\kern1pt\ }`), `\hskip`
    after a penalty (`\nobreak\hskip1pt\penalty0`), a command whose arguments are not a group (`\hbox to 0pt{}\space`),
    a conditional (`\iftrue\space\fi`), a macro with parameters (`\@firstofone\space`); no such package seen; 1
  - OBEYSPGLUECMD — [digestion] the opposite direction, marked breakable where pdflatex overflows (worse than a miss):
    `obeyed_space_breaks` reads a command that adds glue or removes items as one item: `\nobreak\hfil\space`,
    `\nobreak\hfill\ `, `\nobreak\hspace{.5em}\space`, `\nobreak\unskip\ `, `\ignorespaces\space`,
    `\nobreak\color{red}\space` (pdflatex Overfull 117-337pt each); no TeX Live 2025 package sets `\@xobeysp` so. Fix:
    `\hfil`/`\hfill`/`\hss`/`\hfilneg` as glue by meaning, `\unskip`/`\unpenalty`/`\unkern`/`\ignorespaces` stop as no
    break, or fail-safe: any other parameterless unexpandable command reads as no break (`\mbox{}` stays an item);
    probes scratch_revOFW1/v/a01-a11, agent_reports/REV_OVERFLOWWRAP_r1_2026-12-11.md S1; 1
  - LSTBREAKINDENT — [css] a wrapped `breaklines` listing line starts its continuation at the margin; listings indents
    it by `breakindent` (20pt, lstmisc.sty), and `breakatwhitespace` (tcblatex) still breaks inside a long word in the
    HTML (`overflow-wrap:anywhere`); cosmetic; 1
  - EMPTYMBOXTEXT — [digestion] an empty `\mbox{}` is an empty `<ltx:text xml:id=…/>`: spverbatim makes one per space
    (`a<text xml:id="p1.1.1"/> b`), an empty span per space in the HTML; 1
