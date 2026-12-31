% A stand-in for a paper's shipped kapproc.cls, written for this repro after the shape of the 2004 class's author
% index (kapproc.cls 2004 :2729-2779): `\startauthorindex` saves `\,` and redefines it through the saved copy, so a
% second call (the first `\anx`/`\anxx` makes one) leaves a `\,` that calls itself in math. `\copyonly` is the copy's own.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{kapproc}[2004/04/04]
\LoadClass{article}
\newif\ifnotsilent
\def\authorastsplit#1*#2#3{{\ifnotsilent#1\global\notsilentfalse\fi}}
\def\authorpickup#1{\authorastsplit#1*\relax\relax}
\newif\ifauthorind
\def\anx#1{\ifauthorind\else\global\authorindtrue\startauthorindex\fi%
\global\notsilenttrue\authorpickup{#1}}
\def\anxx#1{\ifauthorind\else\global\authorindtrue\startauthorindex\fi%
\authorastsplit#1*\relax\relax}
\let\savecomma\,
\def\startauthorindex{\global\let\catchcomma\,
\gdef\,{\ifmmode\catchcomma\else\savecomma\fi}}
\def\articletitle#1{\section*{#1}}
\def\copyonly{COPYONLY}
