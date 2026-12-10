//! svcmp.clo (`\documentclass[cmp]{svjour}`), bound where TeX finds none (`author_files::BOUND_WHERE_ABSENT`):
//! cond-mat0109175's copy, `\communicated`; 1301.4049, 1711.03503, 1808.00085.
use crate::prelude::*;

LoadDefinitions!({
  // svcmp.clo:23-27, :61-66
  RawTeX!(
    r"\ProvidesFile{svcmp.clo}[2001/03/02 v1.3 style option for CMP]
\let\if@mathematic\iffalse
\def\commname{Communicated by }
\newenvironment{postfix}{\par\addvspace{1.5em}\small\noindent\ignorespaces}{}
\def\communicated#1{\gdef\@communic{#1}\AtEndDocument{\begin{postfix}\commname\@communic\end{postfix}}}"
  );
});
