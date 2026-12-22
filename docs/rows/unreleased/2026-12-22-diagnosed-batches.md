## Closes

  - RASTERDPI (v0.8.1) — fixed (OD #1188, #1189; guard `perfect_kernel_batchd4units`): 2112.02721's PNG is 15 px as in TeX
  - PGFPLOTCLIP (v0.8.1) — does not reproduce on 6d20ae4ba3d
  - PERF2106 (v0.8.1) — cured by #1432: 2106.10165 takes 48 s, was 223 s (fleet limit 180 s)
  - I777 (v0.8.1) — measured: the reporter's shape is linear to 1,600 subsections; NOTELISTS takes the quadratic steps
  - DOTCUT (v0.8.1) — cured on 6d20ae4ba3d
  - FMNOTESHAPES (v0.8.1) — three shapes without a paper; the mark-led note on every carrier is the charter's mark rule
  - PICCAPSPILL (v0.8.1) — is PSFILEORIGIN (the EPS file's own origin is ignored), in batch PICTRIO below
  - TIKZFOFIT (v0.8.1) — is TIKZNODEWRAP
  - XYCSMLBIGFOOT (v0.8.1) — batch REGALLOC below
  - ADDCHILDNULL (v0.8.1) — batch BLOCKNODE below
  - ARABTEXSETCODE (v0.8.1) — batch BLOCKNODE below: the binding exists, `\setcode` inside the environment is read too late
  - PICTEXDRAW (v0.8.1) — moves to v0.8.2: HARD, 25 papers
  - WRAPTABOVERLAP (v0.8.1) — the CSS half is on ar5iv-css main (#96); batch BOXPLACE below takes the converter half

## Rows

The v0.8.1 rows from SOLEFIG to RAISEWD are diagnosed batches, each with a brief (`agent_reports/BRIEF_<ID>_2026-12-21.md`)
and a population for its comparison; the main session starts them in the order of its slot queue.

v0.8.1:

  - SOLEFIG — [post] an image set directly in a float is drawn at the width its author stated (FIGURE_MODEL step); 3
  - COLKNOWN — [layout] the column width is stated for REVTeX, elsarticle, mnras and geometry pages (FIGURE_MODEL step); 3
  - AUTHBIND — [frontmatter] espcrc (2,166 papers, worse than Perl), solarphysics (770, no title and no creators) and
    dmtcs lose authors' addresses or their markup; 3
  - IFACCONF — [frontmatter] ifacconf prints the authors' addresses as body text (1,263 of 2,159 papers); 3
  - WILEYLABEL — [frontmatter] the Wiley classes drop author-address labels (1,052 papers with two or more), and
    `\jnlcitation`'s `\author` makes creators (485 papers); takes MRMAUTHLABEL, ORCIDRAWHREF, WILEYCORRES; 3
  - COVERCREATOR — [frontmatter] a hand-made title page keeps its authors, addresses and notes (about 470 papers); 3
  - BIBCITESTORE — [xref] a class's own citation command reads `\b@<key>`, which we never fill: a bold "?" for a listed
    entry (about 0.18 % of papers: pasj00, overcite, tlp, ptptex, ws-*, aaai, acl); takes AAAICITE, PASJCITE; HARD; 3
  - SETSIZE — [digestion] `\@setsize` is a no-op, so iclr*, acl and proceed styles lose every text size (about 2 % of
    papers); Perl alike; 3
  - REGALLOC — [registers] `\newinsert` returns a stale number and `\newdimen` walks into the inserts' range: 9 papers, 3
    Fatals (1307.0064); its Error is Rust-only; needs new dumps; 3
  - XYCURVE — [picture] curved xymatrix arrows start at the object's centre, not its edge (about 0.45 % of papers); 2
  - PAGEREGS — [layout] the standard classes' page registers are 0 where the size file sets a value (31 sampled papers
    warn falsely, 21 size something by `\marginparwidth`); 2
  - BLOCKNODE — [document] `insert_block` returns unwrapped nodes: a Fatal (2401.10137) and a lost `align`; 2
  - ACTIVEKEY — [expansion] a label key inside a macro argument expands babel's active characters; takes BABELREFOPT; 2
  - FMFIELDEND — [frontmatter] a call that reads to the end of its field is covered to that end (FMCUTREADER part 1); 2
  - VISBIND — [binding] empty sides of mathpartir rules (MPRSTUB, MPREMPTYBAR), circledsteps, kbordermatrix: 41 papers; 2
  - POSTIMG — [post] an author's SVG without a viewBox, and an implausible stated resolution; takes SVGNOVIEWBOX; 2
  - FRAMEMERGE — [document] a frame moves to the box around it: `\makebox[60pt]{\fbox{x}}`; 2
  - NOTELISTS — [perf] three quadratic steps: footnote marks (4,000 pairs 16 s), nested lists, sections; 2
  - HSSBOX — [document] a box narrower than its content records its alignment and that it overflows; takes RULEBOX; 2
  - BOXPLACE — [document] where a box stands is not how its text is aligned; floatrow's wrap width; 2
  - TIKZNODETEXT — [picture] text in TikZ nodes: line distance, centring, no wrap in LaTeXML.css; 2
  - PICTRIO — [picture] PSFILEORIGIN, PICAUTO with PICAFTERIMG, OVERPICNEGPUT; 2
  - XYROWDEPTH — [picture] an xymatrix row counts its depth; 2
  - THMNAME — [structure] a theorem or caption name with a side effect runs once; 2
  - BMMARGIN — [binding] `\bm $x$` in text (7 papers fail), `\marginpar` as `\marginnote`, `\afterpage` loops: 3 Fatals; 2
  - LOSTDOC — [post] a document lost in a late phase is a Fatal with what was built, never an empty success; 2
  - NESTPARSE — [math] a formula in a formula's text box is parsed once, not 2^depth times; 2
  - STARTHOOK — [structure] the kernel's section hook takes a private name (1 Fatal); 1
  - OLDFONTROBUST — [fonts] the old font switches are robust, as in the classes (1 Fatal, 2012.13407); 1
  - GINNATWIDTH — [graphics] `width=\maxwidth` is not zero wide; `\setkeys{Gin}` defaults apply; 2
  - RAISEWD — [digestion] `\raise` and `\moveleft` keep a box's assigned `\wd`, `\ht`, `\dp` (tex.web §653); 2
  - BOXEDIMG — [post] images in a panel's `\parbox` keep their grid; a transform box writes pt, not em; 2
  - OUTERQUOTELOOP — [expansion] `\MakeOuterQuote` with a pgfmath string ends in a Fatal, the document lost; 2
  - NODEALIGNCENTER — [picture] `center` and `text centered` in a node with `text width` carry no alignment (2102.04360); 1
  - EMPTYBOXSHELL — [document] a float in `\scalebox` climbs out and leaves an empty box of its height (1705.07115); 1
  - CHICAGOCITE — [bib] chicago.sty and apalike.sty print "[Brill 1992, Brill 1994]", pdflatex "(Brill 1992; Brill
    1994)"; about 25 in 30,000 papers; not diagnosed; 1

v0.8.2:

  - EQUATIONLOCK — [locks] the `{equation}` lock ignores an author's `\def\equation{…}` used as a plain macro (2606.08524:
    Fatal, no text); needs a ruling with LOCKEDSECTREDEF (OD #500); 2
  - PGFPLINTERP — [picture] pgfplots `shader=interp` surfaces (24 of 1,381 sampled pgfplots papers); HARD; 2
  - PICTEXDRAW — [picture] PiCTeX drawings (25 papers); HARD; 2
  - FLATSPILL — [document] a document without sections never spills to disk (1111.1264, 2203.11836); 1
  - LSTCAP — [expansion] a loop cap's false positive on a listing (2305.15486); 1
  - CREFFLOATLABEL — [expansion] 2606.06529's loop at a cleveref float label; not traced; 1
  - MATCHLEADS — [expansion] 2604.13452 `\DeclareMathOperator*{\\argmax}`, 1408.1718 two-argument `\bibliographystyle`; 1
  - CLASSBASEEXTRA — [class] aastex5, SNmult, svmono, svmult and atlasdoc load a base class theirs does not; 1

LONG_TAIL:

  - ARRAYCRCR — [alignment] `\lx@alignment@newline` ignores a redefined `\cr` (since the fix for 2605.23849); Rust-only; 1
  - SEPDROP — [frontmatter] `|` or `$\cdot$` between author names vanishes (2401.17245); Rust-only; 1
  - CHARDEFNAMEENC — [fonts] a `\chardef` named `<encoding>\<cs>` prints that font map's glyph; no paper; 1
  - EMPTYSLOTBODY — [fonts] an empty slot of a mapped encoding falls through to the body font; 1
  - PDFROTATEBOX — [graphics] a PDF with `/Rotate 90` is measured unrotated (1402.2554); 1
  - CLIPBOXWD — [binding] about 20 of 35,942 sampled papers; plan: a trimclip binding with `\@cliptoboxdim` a no-op; 1
  - NODEPARHEAD — [picture] `\paragraph` in a TikZ node is a block, run-in in TeX (2012.05628); 1
  - GEOMREGS — [layout] our geometry binding does not write `\oddsidemargin`; 1

## Notes

- FMCUTREADER part 2 is v0.8.2: agn_authors.sty's recursive reader loses one author (1912.08447, 2008.11631, 2406.19914).
- CYCLEOOMCAP: the list that grows is a `\edef` body's token list, not the pushback; the oom Fatal's wording is wrong there.
- XYROWHEIGHT's Fatals (1312.7155, 1104.3607) come from measuring an 11pt or 12pt body at 10pt: DOCPTSIZE, v0.8.2.
- ARROWGLYPH also covers `\textrightarrow` (5.0pt, TeX 9.998pt) and `\mapsto` (0.00002pt, TeX 10.0pt).
- PAIRUNIT's measured reach is 14 papers (2305.11699, 2602.07369); site `read_pair_float` (base_parameter_types.rs).
- I802R left: about 25 frontmatter queries, make_index's placeholders, svg.rs:715; no arXiv reach.
- IMGINTENT inside floats is FIGURE_MODEL's; outside floats it is INTENT-TEXT, v0.8.2.
- MEMCHECKUNINIT: valgrind reports 32 uses of uninitialised values on main, no invalid read or write; not placed.
- GROUPDEPTH: a bare `\begingroup` loop runs to the memory fuse in 5 s; TeX stops at 255 levels.
- CITEKEYPRINT: 1803.09981's citations print the key where the PDF has [5]; not traced.
- ISSUE1134-AR5IVCSS: only half of it shipped in ar5iv-css 0.9.9; a lone box in `flushright` is on its main (#96).
