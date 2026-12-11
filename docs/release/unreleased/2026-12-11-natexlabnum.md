  - **natbib's numbered citations print no year letter**: with `\usepackage[numbers]{natbib}` or `[super]`, a class
    that loads natbib numbered (elsarticle), or a `\setcitestyle{numbers}` or `\bibpunct{…}{n}…` before or after
    `\begin{document}`, a bibliography entry written `2025{\natexlab{a}}` prints "2025", as LaTeX does, and
    `\citeyear` prints "2025"; with `[numbers]` also when the bibliography is built from a `.bib` database. Before, the
    letter that only author-year citations need was printed ("2025a"). Author-year citations keep it, and a
    document's own `\AtBeginDocument` definition of `\natexlab` still wins. Guards:
    `perfect_kernel_batchnatbib::natexlab_*`.
