% A stand-in written for latexml-oxide's tests, not LIPIcs' class: a lipics-v2018-style class whose `\author` takes
% five arguments, name, affiliations, email, ORCID and funding, the funding a footnote on the name (as lipics-v2018.cls
% does, 1712.05513's copy :636-645). The lipics binding reads only the copy's `\def\author#1#2#3#4#5{…}`; the rest
% lets pdflatex typeset the repros.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{lipics-v2018}[2018/01/01 v1.0 test stand-in]
\LoadClass{article}
\RequirePackage{hyperref}
% commands of LIPIcs' interface, unused here: by them the class is a copy of lipics.cls (OXIDIZED_DESIGN #1560)
\newcommand\ccsdesc[2][100]{}\def\category#1{}\def\relatedversion#1{}\def\supplement#1{}
\def\lx@test@authors{}
\def\author#1#2#3#4#5{%
  \g@addto@macro\lx@test@authors{%
    \par{\bfseries #1\if!#5!\else\footnote{#5}\fi\par}%
    #2\if!#3!\else\\\href{mailto:#3}{#3}\fi\if!#4!\else\\#4\fi\par}}
% the authors' footnotes numbered from 1, the body's going on from them (lipics-v2018.cls:269-298, :313-314)
\def\@maketitle{{\LARGE\@title\par}%
  {\def\thefootnote{\@arabic\c@footnote}\setcounter{footnote}{0}\lx@test@authors}\bigskip}
\renewcommand\maketitle{\par\begingroup\@maketitle\endgroup\global\let\maketitle\relax}
