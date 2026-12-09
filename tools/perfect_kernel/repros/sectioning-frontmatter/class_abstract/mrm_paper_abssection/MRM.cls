% ../MRM.cls declaring itself `mrmlocal`: a copy the loader does not read as MRM's (it names another class and defines
% too few of the binding's names, `copy_is_the_stood_in_file`), so the class's `\@abssection` is the binding's.
% A stand-in written from scratch for the shape of MRM.cls's abstract (2506.14995's copy, :1573-1575 and :1581-1589;
% every copy seen has it: 2202.01479's mrm.cls, 2409.04353, 2511.23135, 2608.27212): `\abstract[2][]` stores its text,
% under its heading, in an `\@abstract` that sets `\let\section\@abssection`, a run-in bold "#1:". Its `\author` takes
% the class's three parts (:1404 `\@@author[3][]`). Layout cut; over article.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{mrmlocal}
\LoadClass{article}
\newcommand{\abssection}{\@ifstar{\@abssection}{\@@abssection}}%
\newcommand\@abssection[1]{{\par\textbf{#1:}\ }}%
\newcommand\@@abssection[1]{{\par\textbf{#1:}\ }}%
\renewcommand\abstract[2][]{%
  \gdef\@abstract{%
    \setlength{\parindent}{\z@}%
    \let\section\@abssection%
    \hbox{\bfseries#1}\par
    {#2\par}}}
\renewcommand\author[3][]{\gdef\@author{#2}}
\def\@abstract{}
\renewcommand\maketitle{\par\begingroup\centering{\Large\@title\par}\@author\par\endgroup
  \begingroup\@abstract\endgroup\par}
