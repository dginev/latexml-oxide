% A stand-in for a paper's shipped kapproc.cls, written from scratch (no code of kapproc.cls): its own
% \articletitle prints a marker, which the binding, read before it, keeps out of the document; its extra
% \kapextra is the copy's own and stays. As the class, it names the figure "Fig." and hard-codes "Figure" in its tag.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{kapproc}[2004/04/04]
\LoadClass{article}
\def\articletitle#1{\section*{RAWCLASS #1}}
\def\affil#1{\par #1\par}
\def\kluwerbib{}
\def\kapextra{copy extra}
\renewcommand{\figurename}{Fig.}
\def\fnum@figure{Figure\ \thefigure}
