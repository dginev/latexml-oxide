\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{letcopy}[2026/12/10 article whose theorem definer is let to a copy of amsthm's]
\LoadClass{article}
\RequirePackage{amsthm}
\def\letcopy@newtheorem{\@ifstar{\@xnthm *}{\@xnthm \relax}}
\let\newtheorem\letcopy@newtheorem
