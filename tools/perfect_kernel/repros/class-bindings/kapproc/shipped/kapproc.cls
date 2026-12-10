% A stand-in for a paper's shipped kapproc.cls, written from scratch (no code of kapproc.cls): its own
% \articletitle prints a marker, which the binding, read in its place, never shows.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{kapproc}[2004/04/04]
\LoadClass{article}
\def\articletitle#1{\section*{RAWCLASS #1}}
\def\affil#1{\par #1\par}
\def\kluwerbib{}
