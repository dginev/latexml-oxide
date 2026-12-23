% Written for the geophysics repros beside it, not the journal's file: `\address` and `\email` store their text and
% `{abstract}` prints the title page, as geophysics.cls:379-431 and seg.sty:45-46 do.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{geophysics}
\LoadClass{article}
\newcommand{\seg@title}{}
\renewcommand{\title}[1]{\renewcommand{\seg@title}{#1}}
\providecommand{\seg@address}{}
\providecommand{\address}[1]{\renewcommand{\seg@address}{#1}}
\providecommand{\seg@email}{}
\providecommand{\email}[1]{\renewcommand{\seg@email}{#1}}
\providecommand{\seg@author}{}
\renewcommand{\author}[1]{\renewcommand{\seg@author}{\begin{center}{\LARGE\seg@title}\\{\bfseries #1}\\\emph{\seg@address}\\\seg@email\end{center}}}
\renewcommand{\maketitle}{}
\renewenvironment{abstract}{\seg@author\begin{center}\textbf{ABSTRACT}\end{center}}{\par}
