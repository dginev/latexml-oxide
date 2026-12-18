%% A stand-in for a paper's copy of lipics.cls of 2012 (1209.2229's): it holds only what the lipics binding reads from a
%% copy, a `\Copyright` of one argument, the series links' `http` scheme, and the sources its footer's
%% `\copyrightline` names, set as the foot (the class's :123-151).
%% Written for latexml-oxide's repros, not part of the LIPIcs class.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{lipics}[2012/01/01 latexml-oxide stand-in]
\LoadClass{article}
\newcommand*\Copyright[1]{\def\lxstandin@copyright{#1}}
\def\lxstandin@series{{http://www.dagstuhl.de/lipics/}}
\def\copyrightline{\@Copyright\@Event\@Editors Leibniz International Proceedings in Informatics; Schloss Dagstuhl}
\def\ps@plain{\let\@oddfoot\copyrightline}
\endinput
