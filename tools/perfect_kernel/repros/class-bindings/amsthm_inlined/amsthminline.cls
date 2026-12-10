% A stand-in, written for the repros, for the class copies that inline amsthm 2.20 (icmart.cls:1245-1362,
% emsprocart.cls, irmaems.cls, icm2010.cls, ws-rv975x65.cls; witnesses math0512035, 1209.0223): its no-amsmath branch
% patches `\[` by reading up to the `$$` in its expansion.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{amsthminline}[2026/12/09 stand-in]
\LoadClass{article}
\@ifpackageloaded{amsmath}{%
  \def\displaymath@qed{\hbox{\qedsymbol}}%
}{% end of amsmath branch, start plain LaTeX branch
  \def\@tempa#1$#2#3\@nil{%
    \def\[{#1$#2\def\@currenvir{displaymath}#3}%
  }%
  \expandafter\@tempa\[\@nil
}
\providecommand{\qedsymbol}{QED}
\newenvironment{proof}[1][\proofname]{\par
  \normalfont \trivlist
  \item[\hskip\labelsep\itshape #1.]\ignorespaces
}{%
  \qedsymbol\endtrivlist
}
\providecommand{\proofname}{Proof}
