\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{refusedqed}[2026/12/20 article with amsthm's proof inlined, its end mark more than a mark]
\newif\if@param
\DeclareOption{param}{\@paramtrue}
\ProcessOptions
\LoadClass{article}
\DeclareRobustCommand{\qed}{%
  \ifmmode \else \leavevmode\unskip\penalty9999 \hbox{}\nobreak\hfill\fi
  \quad\hbox{\qedsymbol}}
\if@param
  \newcommand{\qedsymbol}[1][QED]{#1}
\else
  \newcommand{\qedsymbol}{\par QED}
\fi
\newenvironment{proof}[1][\proofname]{\par
  \normalfont \topsep6\p@\@plus6\p@\relax
  \trivlist
  \item[\hskip\labelsep\itshape #1.]\ignorespaces
}{%
  \qed\endtrivlist\@endpefalse
}
\providecommand{\proofname}{Proof}
