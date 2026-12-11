  - **natbib's numbered citations print no year letter**: with `\usepackage[numbers]{natbib}` or `[super]`, a class
    that loads natbib numbered (elsarticle), or a `\setcitestyle{numbers}` or `\bibpunct{…}{n}…` before or after
    `\begin{document}`, a bibliography entry written `2025{\natexlab{a}}` prints "2025", as LaTeX does, and
    `\citeyear` prints "2025"; with `[numbers]` also when the bibliography is built from a `.bib` database. Before, the
    letter that only author-year citations need was printed ("2025a"). Author-year citations keep it, and a
    document's own `\AtBeginDocument` definition of `\natexlab` still wins, and an author-year style that a paper's own
    copy of a conference style selects (ICML's `\setcitestyle{authoryear,…}`) keeps the letter. Guards:
    `perfect_kernel_batchnatbib::natexlab_*`.
  - **AAS journals cite author-year again**: AASTeX and emulateapj papers print "Ahmad et al. (2025a)" and "(Ahmad et
    al. 2025b)", as the classes' `\@citestyle{aas}` makes them, where they printed REVTeX's numbers "[1]". Guard:
    `perfect_kernel_batchnatbib::natexlab_aas_class_authoryear`.
