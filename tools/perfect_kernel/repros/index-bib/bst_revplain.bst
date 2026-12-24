% unsorted, listed backwards: a style of the paper's own
ENTRY {author title year}{}{label}
INTEGERS {n}
FUNCTION {any}{ newline$ "\bibitem{" cite$ * "}" * write$ newline$ author " " * title * ". " * year * write$ newline$ }
FUNCTION {default.type}{ any }
FUNCTION {misc}{ any }
READ
FUNCTION {begin.bib}{ "\begin{thebibliography}{9}" write$ newline$ }
EXECUTE {begin.bib}
REVERSE {call.type$}
FUNCTION {end.bib}{ newline$ "\end{thebibliography}" write$ newline$ }
EXECUTE {end.bib}
