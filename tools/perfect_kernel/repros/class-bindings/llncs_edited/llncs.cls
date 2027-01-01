% The theorem declarations of a paper's edited llncs.cls (1210.3539, 2112.11044), on a short definer of their heads.
\ProvidesClass{llncs}\LoadClass{article}
\def\spnewtheorem{\@ifstar\@unnumbered\@numbered}
\def\@unnumbered#1#2#3#4{\newenvironment{#1}{\trivlist\item[\hskip\labelsep{#3#2.}]#4\ignorespaces}{\endtrivlist}}
\def\@numbered#1{\@ifnextchar[{\@like{#1}}{\@own{#1}}}
\def\@like#1[#2]#3#4#5{\@kind{#1}{#2}{#3}{#4}{#5}}
\def\@own#1#2{\@ifnextchar[{\@within{#1}{#2}}{\newcounter{#1}\@kind{#1}{#1}{#2}}}
\def\@within#1#2[#3]{\newcounter{#1}[#3]\@namedef{the#1}{\csname the#3\endcsname\arabic{#1}}\@kind{#1}{#1}{#2}}
\def\@kind#1#2#3#4#5{\newenvironment{#1}[1][]{\refstepcounter{#2}\def\@note{##1}\trivlist\item[\hskip\labelsep
  {#4#3\ \csname the#2\endcsname\ifx\@note\@empty\else\ (##1)\fi.}]#5\ignorespaces}{\endtrivlist}}
\def\@thmcountersep{}\newif\if@envcntsect
\if@envcntsect
  \spnewtheorem{theorem}{Theorem}[section]{\bfseries}{\itshape}
\else
  \spnewtheorem{theorem}{Theorem}{\bfseries}{\itshape}
\fi
\spnewtheorem{claim}[theorem]{Claim}{\bfseries}{\itshape}{\rmfamily}
\spnewtheorem*{proof}{Proof}{\itshape}{\rmfamily}
\def\spn@wtheorem#1#2#3#4{\spnewtheorem{#1}{#2}{#3}{#4}}
\spn@wtheorem{corollary}{Corollary}{\bfseries}{\itshape}
\spnewtheorem{definition}[corollary]{Definition}{\bfseries}{\itshape}
\newtheorem{lemma}[theorem]{Lemma}{\bfseries}{\itshape}
\newtheorem{fact}{Fact}[section]
\spnewtheorem{note}{Note}{\itshape}{\rmfamily}
\spnewtheorem{remark}{Remark}[section]{\bfseries}{\rmfamily}
%\spn@wtheorem{example}{Example}{\itshape}{\rmfamily}
\newtheorem{example}{Example}
