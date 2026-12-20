\NeedsTeXFormat{LaTeX2e}\ProvidesClass{cimart}
\LoadClass{article}
% cimart.cls:133-195 (2606.20584): name fields are one-argument setters
\def\newfield@CiM#1{\def#1##1{\@namedef{the\string#1}{##1}}}
\def\newlongfield@CiM#1{\long\def#1##1{\long\@namedef{the\string#1}{##1}}}
\newfield@CiM\abstractname  \abstractname{Abstract}
\newlongfield@CiM\abstract  \abstract{Abstract of the paper...}
\newfield@CiM\acknowledgmentsname  \acknowledgmentsname{Acknowledgments}
\newlongfield@CiM\acknowledgments  \acknowledgments{}
