% ../MRM.cls declaring itself `mrmlocal`: a copy the loader does not read as MRM's (it names another class and defines
% too few of the binding's names, `own_file::stood_in_file`), so the class's `\@abssection` is the binding's.
% A stand-in written from scratch for the shape of MRM.cls's abstract (2506.14995's copy, :1573-1575 and :1581-1589;
% every copy seen has it: 2202.01479's mrm.cls, 2409.04353, 2511.23135, 2608.27212): `\abstract[2][]` stores its text,
% under its heading, in an `\@abstract` that sets `\let\section\@abssection`, a run-in bold "#1:". Its `\author` takes
% the class's three parts (:1404 `\@@author[3][]`). Layout cut; over article.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{mrmlocal}
\LoadClass{article}
\expandafter\newcommand\csname abssection\endcsname{\@ifstar{\@abssection}{\@@abssection}}%
\newcommand\@abssection[1]{{\par\textbf{#1:}\ }}%
\newcommand\@@abssection[1]{{\par\textbf{#1:}\ }}%
\renewcommand\abstract[2][]{%
  \gdef\@abstract{%
    \setlength{\parindent}{\z@}%
    \let\section\@abssection%
    \hbox{\bfseries#1}\par
    {#2\par}}}
\expandafter\renewcommand\csname author\endcsname[3][]{\gdef\@author{#2}}
\def\@abstract{}
% (two names of the binding's among twelve, and two by `\csname`: a copy the loader does not read)
\newcommand\address[2][]{}\newcommand\email[1]{}
\newcommand\locala{}\newcommand\localb{}\newcommand\localc{}\newcommand\locald{}\newcommand\localk{}
\newcommand\localf{}\newcommand\localg{}\newcommand\localh{}\newcommand\locali{}\newcommand\localj{}
\renewcommand\maketitle{\par\begingroup\centering{\Large\@title\par}\@author\par\endgroup
  \begingroup\@abstract\endgroup\par}
