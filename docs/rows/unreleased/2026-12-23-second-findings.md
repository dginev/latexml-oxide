## Rows

v0.8.1:

  - OWNNAMED — [bindings] a paper's own file that shares only its name with a file we hold a stand-in for is read by nobody: the
    identity test refuses it and the reader returns (about 33 of 30,000 papers; 2601.06173, cond-mat9712192, 2405.18387). Most refused
    files are changed or old copies, which must keep the binding: one decision before the binding loads; 3

v0.8.2:

  - TIMEBUDGETIMG — [reliability] image conversion can run into `--timeout` after math parsing (2210.06397: 360 of 365 s). Of 25,734
    papers with graphics it is the only one over 40 s; a fixed reserve would cut seven whole papers; 3
  - FMFIELDEND — [frontmatter] a call that reads to the end of its field is covered to that end (FMCUTREADER part 1). About 10 of
    3,600 papers change, in capitals, italics or a link; needs `block_names` to cut names by tokens in the same batch; 3
  - SPILLSPACE — [segments] a document built in parts loses the space between styled runs of a reference cut twice
    (`splice_segment_text`), prints an empty first reference for a `.bbl` that opens with definitions (`spill_closed_subtrees`) and
    repeats `\thanks` when the cut falls inside `\maketitle`; 2206.01599, 2402.15081, 2407.01630; 2
  - NORESETCOUNT — [listings] algorithm2e's lines go on under `noresetcount` and for a float `{algorithm}` beside `[algo2e]`, and
    `\setcounter{AlgoLine}` in the body counts; ours start at 1 (1311.7635 61 labels, 2312.16253 41, 2012.03692 16); 2
  - PROCCAPTION — [listings] a `\label` after a procedure's closing caption names the procedure, ours the last line
    (algorithm2e.sty:2418; 2406.03922, 2207.07916); 1
  - SUBAPPENDIXRESET — [numbering] `{subappendices}` puts back a reset that `\counterwithout` took away
    (`begin_appendices_within`), and `\counterwithout` after `\numberwithin` keeps the parent's number (1612.03553, 70 labels); 1
  - TITLERUNS — [numbering] IEEEtran and ieeeconf copies typeset the title more than once, so a teaser figure counts twice in the
    PDF ("Fig. 1", then "Fig. 3": 2309.06440, 2109.13160). Ours counts it once; for a ruling; 1
  - DISPLAYMATHOWN — [math] `{displaymath}` runs a package's own `\[` (oz.sty; 1710.03352, 8 Errors); 1
  - SUBNUMCASESREF — [numbering] `\ref` to the `\label` in cases.sty's `{subnumcases}{\label{h}…}` prints 5b for TeX's 5
    (1804.08508, 11 labels); 1

LONG_TAIL:

  - ATGAPREST — [alignment] beside a column: a negative space is dropped, `w{c}{20pt}` measures its content, `||` has no
    `\doublerulesep`, `@{}S@{}` (siunitx) is too wide. Synthetic; 1

## Closes

  - TIMEBUDGETIMG (v0.8.1) — moves to v0.8.2: one paper of 25,734
  - FMFIELDEND (v0.8.1) — moves to v0.8.2: none of its three witness papers is cured by it

## Notes

- THMEXPNAME (1504.03674, 1605.09748) and ITEMBULLET (2601.06173) go with LABELWHERE; HYPERNORM (2209.06877) with LOOPENG.
- LOCKSIDEFX: also 2605.25168 (psta.cls). SBX419A-O2: also 2511.05248. ALGO2EBESIDE: `{algorithm2e}` and `{algorithm}` count apart.
- BEGINONLYENV: arabtex's `\begin` gives 70 to 96 Errors a paper (2609.01113 2608.02935 2608.21950 2604.16970); latex.ltx's
  `\@checkend` compares `\@currenvir`: accept that name.
- BEGINONLYENV: 2609.25833 2605.19628 2609.17235 have the same Error.
- SPILLSEG: ids follow the segment order; the padding of `\,` after a size switch differs (2302.04212, 2502.05244).
- LaTeXML.css sets one-line labels of drawings up to 1.7 px off TeX's baseline: take ar5iv.css 0.9.10's rule with DRAWTEXT.
- 2604.12783 has 413 Errors in its bibliography (elements named after characters); cause not found.
- TeX fails too, no row: 0904.0563, 1503.01348.
