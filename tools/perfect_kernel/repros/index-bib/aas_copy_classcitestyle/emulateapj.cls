%% A stand-in for an emulateapj.cls copy before 2009 (astro-ph/0310062's, 1006.0775's): REVTeX's natbib
%% (`sort&compress`), then the sorting alone turned off (the copies' :183-185) and `\@citestyle{aas}` (:193-194).
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{emulateapj}
\LoadClass[nofootinbib,twoside]{revtex4}
\def\NAT@sort{0}
\def\NAT@sort@cites#1{\edef\NAT@cite@list{#1}}
\newcommand{\bibstyle@aas}{\bibpunct{(}{)}{;}{a}{}{,}}
\@citestyle{aas}
