%% A stand-in for a paper's copy of oasics-v2021.cls (2107.00761; the guard derives oasics-v2019's, 1912.06300, by
%% renaming it and its supplement heading). It holds only what the lipics binding reads from a copy, the headings the
%% class prints (`\def\<x>Heading{…\bfseries <text>\enskip}}`), `\ccsdescEnd` and the DOI's parts (`\@oasicsdoi`), and a
%% `\ccsdesc` that, as the class's, stores its entry and prints nothing; the sources its footer's `\copyrightline` names,
%% set as the foot; and `\hideOASIcs`. It names none of the class's colours. Read raw,
%% the classification is lost.
%% Written for latexml-oxide's repros, not part of the OASIcs class.
\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{oasics-v2021}[2021/05/04 latexml-oxide stand-in]
\LoadClass{article}
\RequirePackage{color}
\let\lxstandin@ccs\@empty
\newcommand\ccsdesc[2][100]{\g@addto@macro\lxstandin@ccs{#2;}\ccsdescEnd\relax}
\def\ccsdescEnd#1\relax{}
\def\keywords#1{\def\lxstandin@keywords{#1}}
\def\supplement#1{\def\lxstandin@supplement{#1}}
\def\subjclassHeading{{\bfseries 2012 ACM Subject Classification\enskip}}
\def\keywordsHeading{{\bfseries Keywords and phrases\enskip}}
\def\supplementHeading{{\bfseries Supplementary Material\enskip}}
\def\@oasicsdoi{\@DOIPrefix.\@EventAcronym.\@EventYear.\@ArticleNo}
\def\copyrightline{\@Copyright\@EventLongTitle\@EventEditors\@ArticleNo OpenAccess Series in Informatics; Schloss Dagstuhl}
\def\ps@plain{\let\@oddfoot\copyrightline}
\def\hideOASIcs{\let\@hideOASIcs\relax}
\endinput
