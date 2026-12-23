% Written for the bullsrsl repros beside it, not the journal's file: `\author[<keys>]{First}{Family}` sets the names with
% their marks, `\correspondance` the address under them, as bullsrsl.cls:290-582, :597-672, :743-785 do.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{bullsrsl}
\LoadClass{article}
\RequirePackage{ifthen,keyval}
\newboolean{BSRSL@french}
\DeclareOption{english}{\setboolean{BSRSL@french}{false}}
\ProcessOptions
\newcounter{BSRSL@nb@authors}\newcounter{BSRSL@nb@corraut}\newcounter{BSRSL@nb@cofirst}\newcounter{BSRSL@nb@affils}
\define@key{ao}{affil}{\def\ao@affil{#1}}
\define@key{ao}{corresponding}[true]{\def\ao@corr{,*}\stepcounter{BSRSL@nb@corraut}}
\define@key{ao}{cofirst}[true]{\def\ao@first{,\S}\stepcounter{BSRSL@nb@cofirst}}
\define@key{ao}{deceased}[true]{}
\def\BS@authors{}\def\BS@affils{}\def\BS@mail{}
\renewcommand\author[3][]{\stepcounter{BSRSL@nb@authors}\def\ao@affil{}\def\ao@corr{}\def\ao@first{}\setkeys{ao}{#1}%
  \protected@xdef\BS@authors{\BS@authors\space#2 \textsc{#3}\textsuperscript{\ao@affil\ao@first\ao@corr}}}
\newcommand\affiliation[2][]{\stepcounter{BSRSL@nb@affils}\protected@xdef\BS@affils{\BS@affils\textsuperscript{#1}#2\par}}
\newcommand\correspondance[1]{\def\BS@mail{#1}}
\renewcommand\date[1]{}
\renewcommand\maketitle{\begin{center}{\LARGE\@title\par}\BS@authors\par\BS@affils
  \ifthenelse{\value{BSRSL@nb@cofirst}>0}{\S\ Co-first authors\par}{}%
  \ifthenelse{\value{BSRSL@nb@authors}=1}{Correspondance to: }{* Corresponding author: }\BS@mail\end{center}%
  \global\let\maketitle\relax}
\newenvironment{furtherinformation}{\section*{Further Information}}{}
\newenvironment{authorcontributions}{\ifthenelse{\value{BSRSL@nb@authors}<2}%
  {\ClassError{bullsrsl}{Not more than one author}{}}{}\subsection*{Author contributions}}{}
