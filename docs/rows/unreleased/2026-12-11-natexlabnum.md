## Rows

Residuals found by NATEXLABNUM's probes; each is the same on main 9701d298bba.

v0.8.2:

  - NATBIBNUMLABEL — [binding] natbib's numbers-mode bibliography label ignores `\bibnumfmt` (the kernel's `\@biblabel`,
    `[#1]`, at begin document, natbib.sty:623-626):
    `\usepackage{natbib}\setcitestyle{numbers}` lists "(1)" (the citation's round brackets) and `[super]` lists "1",
    where pdflatex lists "[1]" in both. Repros `index-bib/natexlab_setcitestyle_numbers_prints_no_letter`,
    `index-bib/natexlab_super_prints_no_letter` (their guards assert the entry's block, not the label); 2

## Closes

  - NATEXLABNUM (new: natbib's numbers and super modes print no `\natexlab` letter, natbib.sty:645-674; OD #NEW1;
    guards `perfect_kernel_batchnatbib::natexlab_*`)
