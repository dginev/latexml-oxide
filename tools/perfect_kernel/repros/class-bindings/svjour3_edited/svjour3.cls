% The theorems of a paper's edited svjour3.cls, its definer in short: a caption in UTF-8, a theorem set aside.
\ProvidesClass{svjour3}\LoadClass{article}
\RequirePackage[utf8]{inputenc}
\def\@spynthm#1#2#3#4{\expandafter\@ifdefinable\csname #1\endcsname
   {\@definecounter{#1}\expandafter\xdef\csname the#1\endcsname{\@thmcounter{#1}}%
   \expandafter\protected@xdef\csname #1name\endcsname{#2}%
   \global\@namedef{#1}{\@spthm{#1}{\csname #1name\endcsname}{#3}{#4}}\global\@namedef{end#1}{\endtrivlist}}}
\def\@spthm#1#2#3#4{\refstepcounter{#1}\trivlist\item[\hskip\labelsep{#3#2\ \csname the#1\endcsname}]#4\ignorespaces}
\let\spn@wtheorem=\@spynthm
\spn@wtheorem{remark}{Remark}{\itshape}{\rmfamily}
\iffalse
\spn@wtheorem{remark}{Bemerkung}{\bfseries}{\rmfamily}
\fi
\spn@wtheorem{hyp}{Démonstration}{\itshape}{\rmfamily}
