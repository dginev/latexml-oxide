% Written for the memsait repro that names it, not a journal's file: memsait.sty's stand-in beside it as the `.cls` a paper ships.
\ProvidesClass{BZpap}
\LoadClass{article}
\newcommand\meeting{Meeting.}
\def\@opening{}
\long\def\opening#1\end#2{\gdef\@opening{#1}\end{#2}}
\def\endopening{}
\def\@pubdate{}
\def\received#1{\gdef\@pubdate{(#1)}}
\def\mem@title#1{{\Large #1\par}}
\def\mem@subtitle#1{{\large #1\par}}
\def\mem@author#1{{\uppercase{#1}\par}}
\def\institute#1{{\it #1\par}}
\let\mem@document\document
\def\document{\mem@document
  \begingroup\let\title\mem@title\let\subtitle\mem@subtitle\let\author\mem@author\def\and{ }%
  \centering\@opening\@pubdate\par\endgroup}
