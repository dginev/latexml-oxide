%% A stand-in for a paper's copy of lipics.cls of 2013-2015 (1306.6427's, 1507.05544's): it holds only what the lipics
%% binding reads from a copy, a `\Copyright` with an optional licence (`[2][]`), the series links' `http` scheme, and
%% the sources its footer's `\copyrightline` names, set as the foot (the class's :123-151).
%% Written for latexml-oxide's repros, not part of the LIPIcs class.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{lipics}[2013/01/01 latexml-oxide stand-in]
\LoadClass{article}
\newcommand*\Copyright[2][]{\def\lxstandin@copyright{#1/#2}}
\def\lxstandin@series{{http://www.dagstuhl.de/lipics/}}
\def\copyrightline{\@Copyright\@Event\@Editors Leibniz International Proceedings in Informatics; Schloss Dagstuhl}
\def\ps@plain{\let\@oddfoot\copyrightline}
\endinput
