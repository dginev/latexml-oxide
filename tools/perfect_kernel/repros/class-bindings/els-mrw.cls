% Written for the els-mrw repros beside it, not Elsevier's file: `\chapter` stores the title `\maketitle` prints over the
% authors, the lettered addresses, the copyright line and the article tag, as els-mrw.cls:104-203, :226-330 do, and the table of
% contents 2501.12713's copy adds (:208, :744).
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{els-mrw}
\LoadClass{article}
\def\elsauthors{}\def\elsaddress{}\def\@articletag{}
\def\articletag#1{\gdef\@articletag{#1}}
\def\articlecopyright{\copyright\ 20xx Elsevier Ltd.}
\def\@chaptertitle{}
\newcommand\chapter{\secdef\@chapter\@schapter}
\def\@chapter[#1]#2{\gdef\@chaptertitle{#2}}
\def\@schapter#1{\gdef\@chaptertitle{#1}}
\newcounter{aulink}
\def\mrw@marks#1{\@for\@@affmark:=#1\do{\setcounter{aulink}{\@@affmark}\alph{aulink}}}
\def\author{\@ifstar{\@@author}{\@@author}}
\newcommand{\@@author}[2][]{\g@addto@macro\elsauthors{#2\textsuperscript{\mrw@marks{#1}} }}
\def\address{\@ifstar{\@@address}{\@@address}}
\newcommand{\@@address}[2][]{\g@addto@macro\elsaddress{\textsuperscript{\mrw@marks{#1}}#2\par}}
\let\orgname\@firstofone\let\orgdiv\@firstofone\let\orgaddress\@firstofone
\let\glossary\relax\let\endglossary\relax
\newenvironment{glossary}[1][Glossary]{\section*{#1}}{}
\newcommand\Minitableofcontents{{\section*{Contents}}\@starttoc{toc}}
\renewcommand\maketitle{{\LARGE\@chaptertitle\par}\elsauthors\par\elsaddress\par\articlecopyright\par\@articletag\par\Minitableofcontents}
