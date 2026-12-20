\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{nyjmqed}[2026/12/20 article with amsthm's proof inlined and its end mark, as nyjm.cls:1668-1830]
\newif\if@noams
\DeclareOption{noamsfonts}{\@noamstrue}
\ProcessOptions
\LoadClass{article}
% nyjm.cls:1664-1670, 1697 (icmart.cls:1162-1168, 1195)
\DeclareRobustCommand{\qed}{%
  \ifmmode \mathqed
  \else
    \leavevmode\unskip\penalty9999 \hbox{}\nobreak\hfill
    \quad\hbox{\qedsymbol}%
  \fi
}
\newcommand{\mathqed}{\quad\hbox{\qedsymbol}}
% nyjm.cls:1811-1822 (univzil.cls:1275-1286; icmart.cls:1352-1361 provides \openbox alone)
\newcommand{\openbox}{\leavevmode
  \hbox to.77778em{%
  \hfil\vrule
  \vbox to.675em{\hrule width.6em\vfil\hrule}%
  \vrule\hfil}}
\DeclareRobustCommand{\textsquare}{%
  \begingroup \usefont{U}{msa}{m}{n}\thr@@\endgroup
}
\if@noams
  \providecommand{\qedsymbol}{\openbox}%
\fi
\providecommand{\qedsymbol}{\textsquare}
\newenvironment{proof}[1][\proofname]{\par
  \normalfont \topsep6\p@\@plus6\p@\relax
  \trivlist
  \item[\hskip\labelsep\itshape #1.]\ignorespaces
}{%
  \qed\endtrivlist\@endpefalse
}
\providecommand{\proofname}{Proof}
