\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{aslqed}[2026/12/10 article with amsthm's proof inlined and its own end mark, as asl.cls:5200-5216]
\LoadClass{article}
% asl.cls:5200 defines its end mark with \newcommand, before its own copy of amsthm's {proof}
\newcommand{\qedsymbol}{\mbox{$\dashv$}}
\newcommand{\proofname}{Proof}
\DeclareRobustCommand{\qed}{%
  \ifmmode \else \leavevmode\unskip\penalty9999 \hbox{}\nobreak\hfill\fi
  \quad\hbox{\qedsymbol}}
\newenvironment{proof}[1][\proofname]{\par
  \normalfont \topsep6\p@\@plus6\p@\relax
  \trivlist
  \item[\hskip\labelsep\itshape #1.]\ignorespaces
}{%
  \qed\endtrivlist\@endpefalse
}
