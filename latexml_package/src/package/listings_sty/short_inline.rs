//! `\lstMakeShortInline` and `\lstDeleteShortInline`: a character that starts and ends an inline listing. listings names it
//! by itself or escaped (`\|`, `\#`); Perl (listings.sty.ltxml:70-93) keeps the escaped form's catcode under a name no input
//! can have, so nothing happens. Witnesses 1210.5980 (`\|`), 1105.4136 (`{\"}`). KNOWN_PERL_ERRORS 1577.
use crate::prelude::*;

/// The character an escaped delimiter stands for, `|` for `\|`: the active character puts the name before the listing.
pub(super) fn character_of(delimiter: &Token) -> Option<String> {
  if delimiter.get_catcode() != Catcode::CS {
    return None;
  }
  let name = delimiter.to_string();
  let mut chars = name.strip_prefix('\\')?.chars();
  chars
    .next()
    .filter(|_| chars.next().is_none())
    .map(String::from)
}

/// Whether `\lstMakeShortInline` made the delimiter's character one (listings.sty:1999 tests the same name).
pub(super) fn is_made(delimiter: &Token) -> bool {
  let name = T_CS!(s!("\\lst@ShortInlineOldCatcode{delimiter}"));
  has_meaning(&name) && !x_equals(&name, &T_CS!("\\relax"))
}

pub(super) fn define() -> Result<()> {
  // listings.sty:1996-2063, as it stands
  RawTeX!(
    r##"\newcommand\lstMakeShortInline[1][]{%
  \def\lst@shortinlinedef{\lstinline[#1]}%
  \lstMakeShortInline@}%
\def\lstMakeShortInline@#1{%
  \expandafter\ifx\csname lst@ShortInlineOldCatcode\string#1\endcsname\relax
    \lst@shortlstinlineinfo{Made }{#1}%
    \lst@add@special{#1}%
    \expandafter
    \xdef\csname lst@ShortInlineOldCatcode\string#1\endcsname{%
      \the\catcode`#1}%
    \begingroup
      \catcode`\~\active  \lccode`\~`#1%
      \lowercase{%
        \global\expandafter\let
          \csname lst@ShortInlineOldMeaning\string#1\endcsname~%
          \expandafter\gdef\expandafter~\expandafter{%
            \lst@shortinlinedef#1}}%
    \endgroup
    \global\catcode`#1\active
  \else
    \PackageError{Listings}%
    {\string\lstMakeShorterInline\ definitions cannot be nested}%
    {Use \string\lstDeleteShortInline first.}%
    {}%
  \fi}
\def\lstDeleteShortInline#1{%
  \expandafter\ifx%
      \csname lst@ShortInlineOldCatcode\string#1\endcsname\relax%
    \PackageError{Listings}%
    {#1 is not a short reference for \string\lstinline}%
    {Use \string\lstMakeShortInline first.}%
    {}%
  \else
    \lst@shortlstinlineinfo{Deleted }{#1 as}%
    \lst@rem@special{#1}%
    \global\catcode`#1\csname lst@ShortInlineOldCatcode\string#1\endcsname
    \global \expandafter\let%
      \csname lst@ShortInlineOldCatcode\string#1\endcsname \relax
    \ifnum\catcode`#1=\active
      \begingroup
        \catcode`\~\active  \lccode`\~`#1%
        \lowercase{%
          \global\expandafter\let\expandafter~%
          \csname lst@ShortInlineOldMeaning\string#1\endcsname}%
      \endgroup
    \fi
  \fi}
\def\lst@shortlstinlineinfo#1#2{%
     \PackageInfo{Listings}{%
       #1\string#2 a short reference for \string\lstinline}}
\def\lst@add@special#1{%
  \lst@rem@special{#1}%
  \expandafter\gdef\expandafter\dospecials\expandafter
    {\dospecials \do #1}%
  \expandafter\gdef\expandafter\@sanitize\expandafter
    {\@sanitize \@makeother #1}}
\def\lst@rem@special#1{%
  \def\do##1{%
    \ifnum`#1=`##1 \else \noexpand\do\noexpand##1\fi}%
  \xdef\dospecials{\dospecials}%
  \begingroup
    \def\@makeother##1{%
      \ifnum`#1=`##1 \else \noexpand\@makeother\noexpand##1\fi}%
    \xdef\@sanitize{\@sanitize}%
  \endgroup}"##
  );
  Ok(())
}
