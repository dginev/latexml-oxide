% A stand-in written for latexml-oxide's tests, not LIPIcs' class: a renamed lipics-v2019-style class (its `\author`
% takes five arguments and gathers the funding into a paragraph, "name: funding", as lipics-v2019.cls :618-633 does,
% 1902.11263's copy), with lipics-v2019.cls's `anonymous` option (:191, 2010.09096's renamed no-lipics-v2019.cls), under
% which the author is "Anonymous author", "Anonymous affiliation" and the related version the class's placeholder. The
% lipics binding reads only the copy's `\def\author#1#2#3#4#5{…}`, `\DeclareOption{anonymous}` and placeholder text.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{lipics_v2019_style}[2019/01/01 v1.0 test stand-in]
\DeclareOption{anonymous}{\let\authoranonymous\relax}
\ProcessOptions\relax
\LoadClass{article}
\RequirePackage{hyperref}
\def\lx@test@authors{}\def\lx@test@funding{}\def\lx@test@related{}
\def\author#1#2#3#4#5{%
  \ifx\authoranonymous\relax
    \g@addto@macro\lx@test@authors{\par{\bfseries Anonymous author\par}\if!#2!\else Anonymous affiliation\fi\par}%
  \else
    \g@addto@macro\lx@test@authors{\par{\bfseries #1\par}#2\if!#3!\else\\\href{mailto:#3}{#3}\fi\par}%
    \if!#5!\else\g@addto@macro\lx@test@funding{\par\textit{#1}: #5}\fi
  \fi}
\def\relatedversion#1{\def\lx@test@related{\par Related Version:
  \ifx\authoranonymous\relax{Anonymous related version(s)}\else\url{#1}\fi}}
\def\@maketitle{{\LARGE\@title\par}\lx@test@authors\bigskip\lx@test@funding\lx@test@related\par}
