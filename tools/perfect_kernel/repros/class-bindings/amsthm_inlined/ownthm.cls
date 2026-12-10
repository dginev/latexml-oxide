\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{ownthm}[2026/12/10 article with a theorem definer of its own and amsthm's proof inlined]
\LoadClass{article}
% a class's own \newtheorem, as IEEEtran.cls:5612 or asme2ej.cls replace the kernel's: not amsthm's
\renewcommand{\newtheorem}[2]{\newenvironment{#1}{\par\noindent\textbf{#2.}\ }{\par}}
\providecommand{\qedsymbol}{QED}
\newenvironment{proof}[1][\proofname]{\par
  \normalfont \topsep6\p@\@plus6\p@\relax
  \trivlist
  \item[\hskip\labelsep\itshape #1.]\ignorespaces
}{%
  \qedsymbol\endtrivlist\@endpefalse
}
\providecommand{\proofname}{Proof}
