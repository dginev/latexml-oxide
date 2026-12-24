% A stand-in for a paper's lipics.cls: its own remark style, in force at its end.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{lipics}[2016/01/01 v1]
\LoadClass{article}
\RequirePackage{xcolor}
\RequirePackage{amsthm}
\def\th@remark{\thm@headfont{\textbullet\ \sffamily}\normalfont}
\theoremstyle{plain}\newtheorem{theorem}{Theorem}
\theoremstyle{remark}\newtheorem*{remark}{Remark}
