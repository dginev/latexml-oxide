\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{proofcopy}[2026/12/10 article with amsthm's proof inlined, as ap-jnmp.cls:1109-1118]
\LoadClass{article}
\providecommand{\qedsymbol}{QED}
\newenvironment{proof}[1][\proofname]{\par
  \normalfont \topsep6\p@\@plus6\p@\relax
  \trivlist
  \item[\hskip\labelsep\itshape #1.]\ignorespaces
}{%
  \qedsymbol\endtrivlist\@endpefalse
}
\providecommand{\proofname}{Proof}
