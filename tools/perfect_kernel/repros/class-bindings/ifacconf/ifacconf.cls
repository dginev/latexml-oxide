% A stand-in for ifacconf.cls, written for the repros beside it (the class may not be redistributed): esl.dtx's author
% block, its `\author`, `\address` and `\thanks` as the class defines them (:960-961, :1123-1127, :1196-1211, v3.2ModD).
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{ifacconf}
\LoadClass{article}
\newcounter{address}
\def\theaddress{\fnsymbol{address}}
\newtoks\t@loc@notes
\newtoks\t@glob@notes
\newcount\note@cnt
\let\real@refstepcounter\refstepcounter
\def\report@elt#1{}
\def\beg@elem{\global\t@loc@notes={}\global\note@cnt\z@}
\long\def\add@tok#1#2{\global#1\expandafter{\the#1#2}}
\def\add@thanksref#1{\global\advance\note@cnt\@ne\ifnum\note@cnt>\@ne\add@tok\t@loc@notes{,}\fi
  \add@tok\t@loc@notes{\ref{#1}}}
\def\proc@elem#1#2{\begingroup\def\thanksref##1{\add@thanksref{##1}}%
  \setbox\z@\hbox{\let\\\relax #2}\endgroup
  \begingroup\let\thanksref\@gobble\expandafter\protected@xdef\csname @#1\endcsname{#2}\endgroup}
\def\@sup{$^{\mathrm{\the\t@loc@notes}}$}
\def\author{\@ifnextchar[{\author@optarg}{\author@optarg[]}}
\def\author@optarg[#1]#2{\stepcounter{author}%
  \beg@elem
  \@for\@tempa:=#1\do{\expandafter\add@thanksref\expandafter{\@tempa}}%
  \report@elt{author}\proc@elem{author}{#2}%
  \hbox{\@author\,\@sup}}
\newcounter{author}
\def\address{\@ifstar{\address@star}%
  {\@ifnextchar[{\address@optarg}{\address@noptarg}}}
\def\address@optarg[#1]#2{\real@refstepcounter{address}%
  \beg@elem
  \report@elt{address}\proc@elem{address}{#2}%
  \address@fmt{$^{\theaddress}$}\label{#1}\ignorespaces}
\def\address@noptarg#1{\real@refstepcounter{address}%
  \beg@elem
  \proc@elem{address}{#1}%
  \address@fmt{}\ignorespaces}
\def\address@star#1{%
  \beg@elem
  \proc@elem{address}{#1}%
  \address@fmt{}\ignorespaces}
\def\address@fmt#1{\par\noindent{\itshape #1\@address\,\@sup\par}}
\def\thanks{\@ifnextchar[{\@tempswatrue
  \thanks@optarg}{\@tempswafalse\thanks@optarg[]}}
\def\thanks@optarg[#1]#2{\refstepcounter{footnote}\if@tempswa\label{#1}\fi
  \add@tok\t@glob@notes{\par\footnotesize #2}}
\def\title#1{\beg@elem\proc@elem{title}{#1}{\Large\@title\,\@sup\par}}
\newenvironment{frontmatter}{\global\t@glob@notes={}\setcounter{address}{0}\centering}{\par{\the\t@glob@notes\par}}
