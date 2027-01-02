\ProvidesClass{classification_label_ending_in_a_dash}
\LoadClass{article}
\def\pacs#1{\gdef\@pacs{#1}}
\def\keywords#1{\gdef\@keywords{#1}}
\def\maketitle{\begin{center}{\Large\@title}\par\@author\end{center}%
  \noindent\textbf{Index Terms—}\@keywords\par
  \noindent\textbf{PACS numbers:} \@pacs\par}
