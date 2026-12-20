% A class whose argument-taking `\@maketitle` (psta.cls:1009-1010 `\selectlanguage{#1}`, 2605.25168) errs and leaves a
% group open when its argument is empty, which its `\maketitle` never gives it (psta.cls:985 `{\languagename}`); its
% `\maketitle` errs when its title is empty, as it is in the replay of the class's `\maketitle`. No code of the class is
% copied.
\NeedsTeXFormat{LaTeX2e}\ProvidesClass{mtarglang}
\input{size10.clo}
\def\@maketitle#1{\begingroup\def\mtarg@lang{#1}\def\mtarglang{#1}%
  \ifx\mtarg@lang\@empty\@latex@error{No language}\@ehc\else\endgroup\fi
  \par{\centering\@title\par}\textit{A Subtitle Written Here}\par}
\newcommand\maketitle{\par\begingroup\ifx\@title\@empty\@latex@error{No title}\@ehc\fi
  \expandafter\@maketitle\expandafter{\languagename}\endgroup}
\def\languagename{english}
