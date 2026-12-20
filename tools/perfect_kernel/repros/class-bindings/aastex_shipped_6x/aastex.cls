% An AASTeX 6.3 class a paper ships under the old file name, abridged to the lines the aastex binding reads (2103.01741's
% aastex.cls :83 `\ProvidesClass{aastex63}`, :164-181 its page options, `\gridline`); a guard swaps the declared name.
% The binding answers `\documentclass{aastex}`; pdflatex runs on the paper's full copy (see aastex_shipped_6x.tex).
%\ProvidesClass{aastex}
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{aastex63}%%%
\newif\if@two@col
\newif\ifmodern
\DeclareOption{manuscript}{\@two@colfalse}
\DeclareOption{preprint}{\@two@colfalse}
\DeclareOption{preprint2}{\@two@coltrue}
\DeclareOption{modern}{\@two@colfalse\moderntrue}
\DeclareOption{twocolumn}{\@two@coltrue}
\ProcessOptions
\LoadClass{article}
\newcommand\gridline[1]{\noindent#1\par}
