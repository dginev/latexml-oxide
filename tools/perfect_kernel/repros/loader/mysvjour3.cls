\ProvidesClass{svjour3}[2007/05/08 v3.2]
\LoadClass{article}
\def\institute#1{\gdef\@institute{#1}}
\def\abstract#1{\gdef\@abstract{#1}}
\def\maketitle{{\bfseries\@title\par}\@author, \@institute\par Abstract. \@abstract\par}
