## Closes

  - AR5IVAUTHNOTE (v0.8.1) — fixed on ar5iv-css main; ships with its next release
  - AR5IVPORTRAIT (v0.8.1) — fixed on ar5iv-css main; ships with its next release
  - AR5IVWRAPCSS (v0.8.1) — fixed on ar5iv-css main; ships with its next release
  - CWDSCAN (v0.8.1) — measured: 1.4 s for a folder of 50,000 files, pdflatex 1.8 s; none of 22,695 papers has 5,000 files

## Rows

v0.8.1:

  - CAPMEMO — [xref] an alias of `\label` after a caption (`\Crefname`d floats lose their number), memoize, and pdfTeX's
    `\pdfmdfivesum`/`\pdfescapestring` reading expanded text: 2 Fatals (2606.06529, 2605.03102); 2
  - OVALPART — [picture] `\oval(w,h)[t]` draws the whole oval, Perl alike (about 0.1 % of papers); in batch PICTRIO; 1
  - NATHBIND — [binding] nath.sty: 4 papers, all Fatal (1402.0613, 1206.0321, 0709.4185, 2511.15558); in batch SMALLBIND; 2
  - RESIZESP — [binding] `\resizebox`'s reversion prints a bare count of sp and drops `!` (Rust-only); 3 Errors where a mark
    is read again (2611.19830); in batch GFXSIZER; 1
  - PSTNODELABELS — [binding] our pst-node binding returns the wrong argument: `\naput`, `\nbput`, `\ncput`, `\nput`, `\aput`,
    `\bput`, `\mput` lose their labels and print an angle or an option, with no message (1212.5853, 506 labels); 10 of 35,942
    sampled papers; in batch PSTNODE; 2

v0.8.2:

  - FILESPLIT — [code] no behaviour change (DG 2026-12-22, low priority): split `latexml_engine/src/latex_constructs/mod.rs`
    (12,696 lines, 364 functions) into topic submodules that `mod.rs` re-exports, so no caller changes: title and
    `\maketitle` marks, equation rows and numbers, theorems, floats and page registers, panels, index and bibliography,
    environment hooks, `\verb` and boxes. One pull request per topic, moves only, when no open batch touches the file. Then
    the other files over 2,000 lines, largest first: 70 outside the tests, 16 over 5,000 (`font/standard_metrics.rs` is a
    data table and stays). Until then a new mechanism gets its own submodule; 5
  - SUBPKGSIBLING — [loader] a package loaded by one standalone child is undefined for its sibling (`_loaded` is global, the
    macros die with the child's group): 5 Fatals (2605.07736, 2504.14380, 2312.12547, 2611.25850, 2512.08749); 137 sampled
    papers use `standalone`; touches OXIDIZED_DESIGN #65; 3
  - CITELABELS — [xref] CITEWIDTH's second part: the real labels, with compressed ranges, once `\b@<key>` is filled; 3
  - MEASURECMR — [fonts] a box's letters are measured in cmr10 even in a Times document (seen in CITEWIDTH's tables); 3
  - MAKEUPPERSIZE — [expansion] `\MakeUppercase{\small x}` with a size command built on `\@setfontsize` runs to the
    pushback limit; TL 2025's pdflatex loops too, older kernels do not; 2
  - MATHSCRIPTFLAT — [fonts] `smallmatrix` and `\substack` are 70 % of the body in every size; TeX has 8pt in `\large`,
    6pt in `\footnotesize`; 1
  - PDFPAGESIZE — [graphics] `\includegraphics[page=2]` is measured from page 1; no use in 48 sampled papers; 1
  - PDFODDFILES — [graphics] three synthetic PDFs measured wrongly: an empty first `/Kids`, an attachment dictionary over
    1,024 bytes, an encrypted page tree; none in 6,662 PDFs; 1
  - ACROTOOLTIP — [binding] an acronym's pdf `tooltip` prints as a note mark before its plural s (2412.08690); 1
  - OVALTHICK — [picture] an `\oval`'s corners stay thin after `\linethickness`; an unknown pict2e option means `original`;
    eepic loads although bxeepic set its `\ver@`; synthetic; 1
  - XYPATHDIGITS — [picture] xy path numbers carry 15 decimals where Perl rounds to 2; changes every xy page; 1
  - EPUBTITLEBREAK — [epub] a `\\` in the title joins two words in `dc:title`; 1

## Notes

- SCALEBOXMATH: about 510 of 35,942 sampled papers scale a box in math; the shrunken width is kept and the factor dropped, so the
  glyph overprints the next token. Cure: carry a uniform factor as `font-size` and drop the size; rotation and mirror later.
- SIFIGPAD: `round-mode` is not implemented at all, so numbers are not rounded either (98 papers).
- MINTEDESCAPEUNKNOWNLANG: `cpp`, `rust`, `julia`, `yaml`, `javascript` fail too; 9 of its 10 papers ship Pygments' own output.
- PSMATRIXFIGLOSS: the cause is pst-pdf's pdfTeX mode, which swallows every `psmatrix`; six figures of the paper; in batch PSTNODE.
- CITEWIDTH (v0.8.1) is wider than its row: a citation is measured by its keys, a `\ref` by its label's name (Perl alike). 18 of
  60 sampled papers with `\resizebox`, `\cite` and a table scale one that holds a citation. It shows in TikZ nodes and under
  LaTeXML.css; ar5iv.css switches table scaling off. Cure: a sizer with stand-in labels.
- GFXSIZER has more witnesses: 0711.3416, 0712.0944, 0908.4117, 1012.5584, 1304.7309.
- PANELPARBOXIMG's stylesheet half is on ar5iv-css main; the converter half is batch BOXEDIMG.
- LINEPAGEPAPER's reach: amsart with geometry is 774 of 30,000 papers; their floats state neither line nor column.
- COLNEURIPS's reach: the 2020, 2022, 2023 and 2024 styles are 186 of 30,000 papers.
- 2407.16774 takes 128-179 s of CPU, near the fleet's 180 s limit, so it passes or fails by load.
- The math parser's time budget makes an output depend on load: 1001.0023 has one formula more or less parsed when eight
  conversions run side by side, and the same bytes when four run alone.
