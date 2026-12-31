//! kapproc.cls (Kluwer Academic Publishers' proceedings book class, "KapProc", Amy Hendrickson / TeXnology; not in
//! TeX Live; versions 2000/10/19 to 2004/04/04 ship in hep-th0202015, astro-ph0410295). A paper is one article of the
//! book: its title is `\articletitle`, the class's `\chapter` (:1004 `\let\articletitle\chapter`), the authors,
//! affiliations and e-mails follow it in the body, as OmniBus reads them, and its references are a chapter
//! bibliography (:1772). OmniBus supplies the rest. Witnesses (undefined under OmniBus alone): astro-ph0209066,
//! q-bio0310016, astro-ph0612071, cond-mat0307735, astro-ph0409327. Line numbers are the 2000 version's unless marked
//! (2004 = astro-ph0410295's copy). A paper's shipped copy is an author's file (`author_files::AUTHOR_FILE_STAND_INS`):
//! read after the binding, it provides only what the binding lacks (OXIDIZED_DESIGN_DIVERGENCES #731).
use latexml_core::definition::origin::{DefinitionOrigin, OriginGuard};
use latexml_package::prelude::*;

LoadDefinitions!({
  LoadClass!("OmniBus");
  // The class processes its options (:314-322; 2004 declares `a4paper`, a page height): any other is left unused, so
  // `\documentstyle[psfig]{kapproc}` loads psfig.sty, as LaTeX 2.09 compatibility does (astro-ph0306553).
  DeclareOption!("a4paper", "");
  ProcessOptions!();
  // The class's user layer. The title block's fonts are its `\font`s (2000 :2136-2150, 2004 :2389-2403;
  // `{\emailfont …}` in math0309216's text); `\chapbibliography` reads the named `.bbl` by `\@input` (:1976-1990), so
  // a missing one is skipped; enumerate labels carry no period (2000 :521-524, 2004 :526-529).
  RawTeX!(
    r"\let\savefootnote\footnote
\let\savefootnotetext\footnotetext
\let\savefootnoterule\footnoterule
\font\authorfont=cmr10 at 11pt
\font\affilfont=cmti10 at 9pt
\font\emailfont=cmss10 at 8pt
\def\articletitle{\@ifstar{\kap@articletitle}{\kap@articletitle}}
\def\kap@articletitle{\global\appendonfalse\@ifnextchar[{\kap@articletitle@opt}{\kap@articletitle@arg}}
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
\def\chapbibliography#1{\expandafter\ifx\csname currentfilename\endcsname\relax\else\@input{\currentfilename.bbl}\fi}
\def\acknowledgmentsname{Acknowledgments}
\def\labelenumi{\theenumi}
\def\labelenumiii{\theenumiii}
\def\labelenumiv{\theenumiv}
\def\sphline{\hline}
\def\tablenotes{\par\footnotesize}
\def\endtablenotes{\par}
"
  );
  // The author index (2004 :2729-2779, 2001 .sty :2520-2546, 1996 :2483-2510): `\anx{Name*}` prints the name up to
  // its first `*` in a group (`\authorastsplit`), `\anxx` and `\startauthorindex` print nothing (astro-ph0309439,
  // astro-ph0501572). Ours, so a shipped 2004 copy's never arm its self-calling `\,` under `\documentstyle`
  // (astro-ph0501138).
  RawTeX!(
    r"\def\startauthorindex{}
\def\kap@name#1*#2\@nil{{#1}}
\def\anx#1{\kap@name#1*\@nil}
\def\anxx#1{}"
  );
  // The headings every version prints (2000 :1996-2000, 2004 :2241-2249; astro-ph0209256): `\acknowledgments`
  // "Acknowledgments" (above), `\acknowledgment` and its environment "Acknowledgment".
  DefConstructor!(
    "\\acknowledgment",
    "<ltx:acknowledgements name='Acknowledgment'>"
  );
  Let!("\\endacknowledgment", "\\endacknowledgments");
  // Numbering (2000 :1029-1076, :1345-1373; 2004 :1088-1137, :1457-1493, :1686-1714) as the 2004 class: appendix
  // floats lettered (math0309216), tags "Figure 1" from `\fnum@figure` while `\figurename` is "Fig." (astro-ph0301448).
  RawTeX!(
    r"\newif\ifappendon
\def\theequation{\ifappendon\applett.\arabic{equation}\else\arabic{equation}\fi}
\let\nochapequationnumber\relax
\def\sectionequationnumber{\@addtoreset{equation}{section}%
  \def\theequation{\ifappendon\applett.\arabic{equation}\else\the\c@section.\arabic{equation}\fi}}
\newcount\c@alphanum
\newcount\c@calphanum
\def\appendix#1{\global\advance\c@alphanum\@ne\kap@appendix{alphanum}{#1}}
\def\chapappendix#1{\global\advance\c@calphanum\@ne\kap@appendix{calphanum}{#1}}
\def\kap@appendix#1#2{\par\xdef\applett{\Alph{#1}}\global\appendontrue
  \edef\kap@thiscaption{\kap@captions}\ifx\kap@thiscaption\kap@lastcaption\gdef\kap@lastcaption{0:0}\fi
  \setcounter{section}{0}\setcounter{figure}{0}\setcounter{table}{0}\setcounter{equation}{0}%
  \def\kap@title{#2}\ifx\kap@title\@empty
    \section*{\appendixname\ifnum\csname c@#1\endcsname>\@ne\ \applett\fi}%
  \else\section*{\appendixname: #2}\fi}
\def\theletter{}
\def\thefigure{\ifappendon\applett.\fi\@arabic\c@figure\theletter}
\def\thetable{\ifappendon\applett.\fi\@arabic\c@table\theletter}
\def\figurename{Fig.}
\def\tablename{Table}
\def\fnum@figure{Figure\ \thefigure}
\def\fnum@table{Table\ \thetable}
\newif\ifxfirsttime
\xfirsttimetrue
\def\kap@captions{\the\c@figure:\the\c@table}
\def\kap@lastcaption{}
\def\kap@a{a}\def\kap@A{A}
\def\letteredcaption#1{\gdef\theletter{#1}\def\kap@letter{#1}\edef\kap@thiscaption{\kap@captions}%
  \ifx\kap@thiscaption\kap@lastcaption\else\global\xfirsttimetrue\fi
  \ifx\kap@letter\kap@a\global\xfirsttimetrue\fi
  \ifx\kap@letter\kap@A\global\xfirsttimetrue\fi
  \ifxfirsttime\global\xfirsttimefalse\else\addtocounter{\@captype}\m@ne\fi
  \@ifnextchar[{\kap@lcaption@opt}{\kap@lcaption}}
\def\kap@lcaption@opt[#1]#2{\caption[#1]{#2}\kap@lcaption@done}
\def\kap@lcaption#1{\caption{#1}\kap@lcaption@done}
\def\kap@lcaption@done{\xdef\kap@lastcaption{\kap@captions}\gdef\theletter{}}
\def\narrowcaption{\caption}
\long\def\sidebyside#1#2{\par
  \begin{minipage}[t]{.45\textwidth}\centering #1\end{minipage}\hfill
  \begin{minipage}[t]{.45\textwidth}\centering #2\end{minipage}\par}
\def\glossary{\section*{GLOSSARY}}
\def\endglossary{\par}
\def\term#1{\par\noindent{\bf #1}\hskip1em\relax}"
  );
  // The 2001/05/23 version (astro-ph0209256, astro-ph0212395: their shipped copy) carries AASTeX's figure and symbol
  // macros (:1458-1480, :3373-3401); the other versions have none, so a paper written for one of them defines such a
  // name itself, and its own `\newcommand` wins over ours, in the preamble or the text (`DefinitionOrigin::Fallback`,
  // as jfm_cls.rs's union of versions does): cond-mat0504307 makes `\la` its `\label`.
  {
    let _versions = OriginGuard::new(DefinitionOrigin::Fallback);
    DefMath!("\\la", None, "\u{2272}", role => "RELOP", meaning => "less-than-or-similar-to");
    DefMath!("\\ga", None, "\u{2273}", role => "RELOP", meaning => "greater-than-or-similar-to");
    RawTeX!(
      r"\def\eps@scaling{1.0}
\def\epsscale#1{\gdef\eps@scaling{#1}}
\def\plotone#1{\centering\leavevmode\includegraphics[width={\eps@scaling\columnwidth}]{#1}}
\def\plottwo#1#2{\centering\leavevmode{\columnwidth=.45\columnwidth
  \includegraphics[width={\eps@scaling\columnwidth}]{#1}\hfil\includegraphics[width={\eps@scaling\columnwidth}]{#2}}}
\def\plotfiddle#1#2#3#4#5#6#7{\centering\leavevmode\includegraphics[scale=#4,angle=#3,origin=c]{#1}}"
    );
    // :3401 `\ion{H}{1}` "H I" in small roman numerals, over OmniBus's "H \textsc{1}" (astro-ph0212395); its `$\;$`
    // is the unbreakable space here.
    RawTeX!(r"\def\ion#1#2{#1~{\small\rm\@Roman{#2}}}");
  }
});
