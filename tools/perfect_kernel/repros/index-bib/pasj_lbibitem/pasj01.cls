%% A stand-in for the PASJ class shipped with its papers (not in TeX Live): its `\bibitem`, verbatim from pasj01.cls of
%% 2311.01721 (:1616-1645; pasj00.cls:1532-1559, pasj02.cls:1591-1618 alike), over article's list.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{pasj01}
\LoadClass{article}
\let\@ref@prefix\@empty
\def\bibitem{\@ifnextchar[\@lbibitem\@bibitem}
\def\@bibitem{%
   \let\@bib@author\@prev@author
   \@set@biblabel}
\def\@lbibitem[#1]{%
   \@bib@parse#1()\@nil
   \@set@biblabel}
\def\@bib@parse#1(#2)#3\@nil{%
   \def\@bib@author{#1}%
   \protected@edef\@bib@year{\zap@space#2 \@empty}}
\def\@set@biblabel#1{%
   \ifx\@bib@author\@empty
      \@latex@warning{Author name should be given
         for reference entry ``#1''}%
   \fi
   \ifx\@bib@year\@empty
      \@latex@warning{Publication year should be given
         for reference entry ``#1''}%
   \fi
   \if@filesw
      \begingroup
      \let\protect\noexpand
      \immediate\write\@auxout{%
         \string\bibcite{\@ref@prefix#1}{{\@bib@author}{\@bib@year}}}%
      \endgroup
   \fi
   \let\@prev@author\@bib@author
   \item[]}
\let\@prev@author\@empty
\let\@bib@year\@empty
