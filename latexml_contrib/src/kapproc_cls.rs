//! kapproc.cls (Kluwer Academic Publishers' proceedings book class, "KapProc", Amy Hendrickson / TeXnology; not in
//! TeX Live; versions 2000/10/19 to 2004/04/04 ship in hep-th0202015, astro-ph0410295). A paper is one article of the
//! book: its title is `\articletitle`, the class's `\chapter` (:1004 `\let\articletitle\chapter`), the authors,
//! affiliations and e-mails follow it in the body, as OmniBus reads them, and its references are a chapter
//! bibliography (:1772). OmniBus supplies the rest. Witnesses (undefined under OmniBus alone): astro-ph0209066,
//! q-bio0310016, astro-ph0612071, cond-mat0307735, astro-ph0409327. Line numbers are the 2000 version's unless marked
//! (2004 = astro-ph0410295's copy). A paper's shipped copy is an author's file (`author_files::AUTHOR_FILE_STAND_INS`):
//! read after the binding, it provides only what the binding lacks (OXIDIZED_DESIGN_DIVERGENCES #731).
use latexml_package::prelude::*;

LoadDefinitions!({
  LoadClass!("OmniBus");
  RawTeX!(
    r"\let\savefootnote\footnote
\let\savefootnotetext\footnotetext
\let\savefootnoterule\footnoterule
\def\articletitle{\@ifstar{\kap@articletitle}{\kap@articletitle}}
\def\kap@articletitle{\@ifnextchar[{\kap@articletitle@opt}{\kap@articletitle@arg}}
\def\kap@articletitle@opt[#1]#2{\title[#1]{#2}}
\def\kap@articletitle@arg#1{\title{#1}}
\def\articlesubtitle#1{\lx@add@subtitle{#1}}
\def\prologue#1#2{\begin{quote}\small\itshape #1\par\hfill\upshape---#2\end{quote}}
\def\chaptitlerunninghead#1{\gdef\rrunninghead{#1}}
\def\booktitlerunninghead#1{\gdef\lrunninghead{#1}}
\let\rightrunninghead\chaptitlerunninghead
\let\rhead\chaptitlerunninghead
\let\lhead\booktitlerunninghead
\def\chapsectrunningheads{}
\newif\ifupperandlower
\def\upperandlowercase{\global\upperandlowertrue}
\def\useuppercase{\global\upperandlowerfalse}
\def\lcitebracket{}\def\rcitebracket{}
\def\kluwerbib{}
\def\normallatexbib{}
\let\alphabib\normallatexbib
\def\notes{}
\def\chapthebibliography{\begin{thebibliography}}
\def\endchapthebibliography{\end{thebibliography}}
\def\chapreferences{\begin{thebibliography}{}}
\def\endchapreferences{\end{thebibliography}}
\def\chapbblname#1{\def\currentfilename{#1}}
\def\chapbibliography#1{\ifx\currentfilename\undefined\else\input{\currentfilename.bbl}\fi}
\let\nochapequationnumber\relax
\def\sectionequationnumber{\@addtoreset{equation}{section}\def\theequation{\the\c@section.\arabic{equation}}}
\newcount\c@alphanum
\newcount\c@calphanum
\def\appendix#1{\global\advance\c@alphanum\@ne\kap@appendix{alphanum}{#1}}
\def\chapappendix#1{\global\advance\c@calphanum\@ne\kap@appendix{calphanum}{#1}}
\def\kap@appendix#1#2{\par\xdef\applett{\Alph{#1}}%
  \setcounter{section}{0}\setcounter{figure}{0}\setcounter{table}{0}\setcounter{equation}{0}%
  \def\theequation{\applett.\arabic{equation}}%
  \def\kap@title{#2}\ifx\kap@title\@empty
    \section*{\appendixname\ifnum\csname c@#1\endcsname>\@ne\ \applett\fi}%
  \else\section*{\appendixname: #2}\fi}
\def\sphline{\hline}
\def\tablenotes{\par\footnotesize}
\def\endtablenotes{\par}
\def\theletter{}
\def\thefigure{\@arabic\c@figure\theletter}
\def\thetable{\@arabic\c@table\theletter}
\def\kap@lastcaption{}
\def\kap@a{a}\def\kap@A{A}
\def\letteredcaption#1{\gdef\theletter{#1}\def\kap@letter{#1}\edef\kap@thiscaption{\@captype:\the\value{\@captype}}%
  \ifx\kap@thiscaption\kap@lastcaption
    \ifx\kap@letter\kap@a\else\ifx\kap@letter\kap@A\else\addtocounter{\@captype}\m@ne\fi\fi
  \fi
  \@ifnextchar[{\kap@lcaption@opt}{\kap@lcaption}}
\def\kap@lcaption@opt[#1]#2{\caption[#1]{#2}\kap@lcaption@done}
\def\kap@lcaption#1{\caption{#1}\kap@lcaption@done}
\def\kap@lcaption@done{\xdef\kap@lastcaption{\@captype:\the\value{\@captype}}\gdef\theletter{}}
\def\narrowcaption{\caption}
\long\def\sidebyside#1#2{\par
  \begin{minipage}[t]{.45\textwidth}\centering #1\end{minipage}\hfill
  \begin{minipage}[t]{.45\textwidth}\centering #2\end{minipage}\par}
\def\glossary{\section*{GLOSSARY}}
\def\endglossary{\par}
\def\term#1{\par\noindent{\bf #1}\hskip1em\relax}"
  );
  // The 2001/05/23 version (astro-ph0209256, astro-ph0212395: their shipped copy) carries AASTeX's figure and symbol
  // macros (:1458-1480, :3373-3388). The plots are defined; `\la`/`\ga` only where the document has not defined its own
  // by `\begin{document}` (the other versions have none, and cond-mat0504307 makes `\la` its `\label`).
  DefMath!("\\lx@kapproc@la", None, "\u{2272}", role => "RELOP", meaning => "less-than-or-similar-to", alias => "\\la");
  DefMath!("\\lx@kapproc@ga", None, "\u{2273}", role => "RELOP", meaning => "greater-than-or-similar-to", alias => "\\ga");
  RawTeX!(
    r"\def\eps@scaling{1.0}
\def\epsscale#1{\gdef\eps@scaling{#1}}
\def\plotone#1{\centering\leavevmode\includegraphics[width={\eps@scaling\columnwidth}]{#1}}
\def\plottwo#1#2{\centering\leavevmode{\columnwidth=.45\columnwidth
  \includegraphics[width={\eps@scaling\columnwidth}]{#1}\hfil\includegraphics[width={\eps@scaling\columnwidth}]{#2}}}
\def\plotfiddle#1#2#3#4#5#6#7{\centering\leavevmode\includegraphics[scale=#4,angle=#3,origin=c]{#1}}
\AtBeginDocument{\@ifundefined{la}{\let\la\lx@kapproc@la}{}\@ifundefined{ga}{\let\ga\lx@kapproc@ga}{}}"
  );
});
