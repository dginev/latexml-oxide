%% A stand-in for a paper's copy of lipics-v2016-arxiv.cls (1705.02257's): it holds only what the lipics binding reads
%% from a copy, a `\Copyright` of one argument and a footer's `\copyrightline` that names the holder's and licence
%% lines alone, set as the foot (the class's :151-166).
%% Written for latexml-oxide's repros, not part of the LIPIcs class.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{lipics-v2016-arxiv}[2016/01/01 latexml-oxide stand-in]
\LoadClass{article}
\newcommand*\Copyright[1]{\def\@Copyright{#1}}
\def\copyrightline{\@Copyright{}}
\def\ps@plain{\let\@oddfoot\copyrightline}
\endinput
