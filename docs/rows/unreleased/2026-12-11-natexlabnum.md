## Rows

Residuals found by NATEXLABNUM's probes and its review; each is the same on main 9701d298bba.

v0.8.2:

  - NATBIBNUMLABEL — [binding] natbib's numbers-mode bibliography label ignores `\bibnumfmt` (the kernel's `\@biblabel`,
    `[#1]`, at begin document, natbib.sty:623-626):
    `\usepackage{natbib}\setcitestyle{numbers}` lists "(1)" (the citation's round brackets) and `[super]` lists "1",
    where pdflatex lists "[1]" in both. Repros `index-bib/natexlab_setcitestyle_numbers_prints_no_letter`,
    `index-bib/natexlab_super_prints_no_letter` (their guards assert the entry's block, not the label); 2
  - NATBIBBIBNUMSTYLE — [post] a `.bib` database and no `.bbl`: the post stage lays the list out author-year, with the
    same-author-year letter ("Ahmad et al. (2025a)", `\citeyear` "2025b"), when the bibliography's `citestyle` is not
    `numbers` although natbib cites by number: `[super]` (`citestyle="super"`, which Perl MakeBibliography.pm:481 also
    reads as author-year) and a preamble `\setcitestyle{numbers}` followed by a body `\bibliographystyle{plainnat}`
    (`CITE_STYLE` reset to authoryear while `\ifNAT@numbers` stays true). pdflatex + bibtex number the list "[1]" and
    print "2025". Minimal input: `\usepackage[super]{natbib}` … `\citeyear{a2}` `\bibliographystyle{plainnat}`
    `\bibliography{rb}` with two entries of the same authors and year; synthetic; 1
  - ACMCITEYEARBRACKETS — [binding] `\documentclass[sigconf]{acmart}` (numeric citations) `\citeyear{a2}` prints
    "[2025]", pdflatex "2025". Minimal input: acmart sigconf with the two-entry `thebibliography` of
    `index-bib/natexlab_numbers_prints_no_letter` and `\citeyear{a2}`; 1
  - NATBIBSUPERBRACKETS — [binding] `\usepackage{natbib}\bibpunct{[}{]}{,}{s}{}{,}` then `See\cite{a1}`: pdflatex
    prints "See [1] ." with the bracketed number superscript, ours "See 1" without brackets; synthetic; 1

## Closes

  - NATEXLABNUM (new: natbib's numbers and super modes print no `\natexlab` letter, natbib.sty:645-674, and neither
    does numbers-mode `\citeyear` on a `.bib` database; author-year routes keep it: a stand-in's copy calling
    `\setcitestyle` (icml2025.sty:577), the AAS classes' `\@citestyle{aas}`; KNOWN_PERL_ERRORS #1445; guards
    `perfect_kernel_batchnatbib::natexlab_*`)
