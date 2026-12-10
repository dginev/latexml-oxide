% A stand-in, written for the repros, for irmaems.cls:1444-1606 (amsthm 2.20 inlined; witness math0511271): its
% plain-LaTeX branch, taken when amsmath is loaded after the class, makes `\qedhere` in an `align*` row put
% `\displaymath@qed` after the row's group, whose `\aftergroup` reaches the cell's own list and sets `\openbox`.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{amsthmqed}[2026/12/09 stand-in]
\LoadClass{article}
\let\QED@stack\@empty
\let\qed@elt\relax
\newcommand{\pushQED}[1]{%
  \toks@{\qed@elt{#1}}\@temptokena\expandafter{\QED@stack}%
  \xdef\QED@stack{\the\toks@\the\@temptokena}}
\newcommand{\popQED}{%
  \begingroup\let\qed@elt\popQED@elt \QED@stack\relax\relax\endgroup}
\def\popQED@elt#1#2\relax{#1\gdef\QED@stack{#2}}
\DeclareRobustCommand{\qed}{%
  \ifmmode \mathqed
  \else \leavevmode\unskip\penalty9999 \hbox{}\nobreak\hfill\quad\hbox{\qedsymbol}%
  \fi}
\newcommand{\qedhere}{%
  \begingroup \let\mathqed\math@qedhere
    \let\qed@elt\setQED@elt \QED@stack\relax\relax \endgroup}
\newif\ifmeasuring@
\newif\iffirstchoice@ \firstchoice@true
\def\setQED@elt#1#2\relax{%
  \ifmeasuring@ \else \iffirstchoice@ \gdef\QED@stack{\qed@elt{}#2}\fi \fi #1}
\newcommand{\mathqed}{\quad\hbox{\qedsymbol}}
\def\linebox@qed{\hfil\hbox{\qedsymbol}\hfilneg}
\def\math@qedhere{\aftergroup\displaymath@qed}
\def\displaymath@qed{%
  \relax
  \ifmmode
    \ifinner \aftergroup\aftergroup\aftergroup\linebox@qed
    \else \eqno \let\eqno\relax \let\leqno\relax \hbox{\qedsymbol}%
    \fi
  \else \aftergroup\linebox@qed
  \fi}
\newcommand{\openbox}{\leavevmode
  \hbox to.77778em{\hfil\vrule\vbox to.675em{\hrule width.6em\vfil\hrule}\vrule\hfil}}
\providecommand{\qedsymbol}{\openbox}
\newenvironment{proof}[1][Proof]{\par
  \pushQED{\qed}\normalfont\trivlist
  \item[\hskip\labelsep\itshape #1.]\ignorespaces
}{\popQED\endtrivlist}
