% A stand-in written for latexml-oxide's tests, not OASIcs' class: oasics-v2019.cls's five-part
% `\def\author#1#2#3#4#5` (:618-640), which prints its first argument whole as one name block, the affiliation, email
% and ORCID link under it, and gathers the funding into a paragraph, "name: funding". The lipics binding reads only
% the copy's `\def\author#1#2#3#4#5{…}`.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{oasics-v2019}[2019/01/01 v1.0 test stand-in]
\LoadClass{article}
\RequirePackage{hyperref}
\def\lx@test@authors{}\def\lx@test@funding{}
\def\author#1#2#3#4#5{%
  \g@addto@macro\lx@test@authors{\par{\bfseries #1\if!#4!\else\ \href{#4}{ORCID}\fi\par}#2%
    \if!#3!\else\\\href{mailto:#3}{#3}\fi\par}%
  \if!#5!\else\g@addto@macro\lx@test@funding{\par\textit{#1}: #5}\fi}
\def\@maketitle{{\LARGE\@title\par}\lx@test@authors\bigskip\lx@test@funding\par}
