## Rows

v0.8.1:

  - BIBCITEBOUND — [binding] the next batch on `\b@<key>`: a writer of its own shape whose binding vouches for it, PASJ
    (pasj01.cls:1619-1645 `{author}{year}`; 2311.01721, 1108.5982, 1201.5075) and mnras_cite.sty:37 / general_cite's
    `\bibitem[A<Y>]` (astro-ph0003324, 0806.2232, 0911.1888), still prints "?"; takes PASJCITE; 3

v0.8.2:

  - BIBCITEWRITER — [xref] a paper's own `\@lbibitem` of any other shape: run the writer itself to learn its record; 2
  - BIBCITESCAN — [perf] the scan for the entries' heads tokenizes the main file a second time (+1.00 % instructions on
    1304.1996; only documents that ask for `\b@<key>`); 1
  - BIBCITESWITCH — [xref] trust a switch the source never sets after `\begin{document}`: cs0501032's `\ifConf` list and
    its `.bbl` disagree, and 16 citations print "?" where TeX prints the `.bbl`'s label; 1
  - BIBCITEOWNHEAD — [xref] a paper's own `\newcommand\bi[2]{\bibitem[#1]{#2}}`: `\bi{X}{a}` after `\bibitem[Old]{a}`
    prints "Old" with no Warning, pdflatex "X"; synthetic; 1

## Notes

- BIBCITESTORE: overcite and cite.sty print a run of numbers one by one, "1), 2), 3)" for "1)-3)": the number is a link.
- BIBCITESTORE: a label whose command only the `.bbl` defines (alpha.bst's `\etalchar`; `\natexlab`, 1109.1172) keeps
  "?" (1 Info, no Error).
- BIBCITESTORE: the heads are read with the meanings of the first citation. A key keeps "?" (1 Info) where its heads
  disagree (a key repeated in one list too, where TeX prints the last), its label reads a counter, or its only head may
  not run (a switch's untaken branch, a conditional that is not known, a macro's dropped argument).
- BIBCITESTORE: a head TeX drops unseen by the scan prints its raw key, with 2 Warnings, where pdflatex prints "?": a
  macro's macro (`\def\drop{\dropit}\def\dropit#1{}`), a switch true at the citation and false at the list,
  `\ifthenelse{\boolean{long}}{\bibitem[C]{c} F.}{}`, a `\def` body never called; no arXiv witness.
- BIBCITESTORE: a label macro redefined between the citation and the list prints its earlier meaning, with 1 Warning.
- BIBCITESTORE: an unprotected `\citeauthoryear` label that the first citation's group redefines keeps "?" everywhere.
- `\let\bibitem\mybibitem` ends in a PushbackLimit Fatal, before and after BIBCITESTORE; pdflatex 0 errors; synthetic.

## Closes

  - AAAICITE (v0.8.1) — aaai18.sty's `\citeauthor`/`\citeyear` print the entry's label (1710.10044; guard
    `class_cite_prints_the_entry_label.tex`)
  - BIBCITESTORE (v0.8.1) — `\b@<key>` is filled at a document's first use where the records are LaTeX's own
    (`bibcite_store.rs`, KNOWN_PERL_ERRORS #1533; witnesses 1710.10044, hep-ph0103281, cs0511055, 1106.2652)
  - PASJCITE (v0.8.1) — taken by BIBCITEBOUND above, still open
