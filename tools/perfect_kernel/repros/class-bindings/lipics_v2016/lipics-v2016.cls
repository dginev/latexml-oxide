%% A stand-in for a paper's copy of lipics-v2016.cls (1610.00361's, 1702.01877's): it holds only what the lipics binding
%% reads from a copy, a `\Copyright` of one argument, the DOI's parts, and the sources its footer's `\copyrightline`
%% names, set as the foot (the class's :151-176); as the class, it defines no `\hideLIPIcs`.
%% Written for latexml-oxide's repros, not part of the LIPIcs class.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{lipics-v2016}[2016/01/01 latexml-oxide stand-in]
\LoadClass{article}
\newcommand*\Copyright[1]{\def\@Copyright{#1}}
\def\lxstandin@doi{\@DOIPrefix.\@EventAcronym.\@EventYear.\@ArticleNo}
\def\copyrightline{\@Copyright\@EventLongTitle\@EventEditors\@ArticleNo
  Leibniz International Proceedings in Informatics; Schloss Dagstuhl}
\def\ps@plain{\let\@oddfoot\copyrightline}
\endinput
