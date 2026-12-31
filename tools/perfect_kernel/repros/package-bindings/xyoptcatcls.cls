\LoadClass{article}
\RequirePackage{xy}
\edef\catA{\the\catcode`\@}
\xyoption{all}
\edef\catB{\the\catcode`\@}
\newcommand\diag[2]{$\xymatrix@R=3mm{#1 \ar@{|->}[r] & #2}$}
