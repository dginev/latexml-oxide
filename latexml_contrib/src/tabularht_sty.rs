//! tabularht.sty (v2.7): its user layer (:43-44, 82-184) over the kernel tables; not read raw, its `\@array` patch
//! (:45-60) cannot match ours and ran off the file into the `vlines` PostScript (2009.06413, 2102.01824, 2205.06372).
use latexml_package::prelude::*;

LoadDefinitions!({
  DeclareOption!("vlines", None);
  DeclareOption!("pdftex", None);
  DeclareOption!("dvips", None);
  ProcessOptions!();
  // :43-44, 82-110: the height spec is read (an unknown prefix is the package's Error) and kept in `\@toarrayheight`,
  // which tabularkv.sty also sets
  RawTeX!(
    r"\let\@toarrayheight\@empty
\let\tabH@array@init\@empty
\def\tabH@setheight#1{\tabH@@setheight#1==\@nil}
\def\tabH@@setheight#1=#2=#3\@nil{%
  \ifx\\#2#3\\%
    \setlength{\dimen@}{#1}%
    \edef\@toarrayheight{to\the\dimen@}%
  \else
    \edef\tabH@temp{\zap@space#1 \@empty}%
    \ifx\tabH@temp\tabH@to
    \else
      \ifx\tabH@temp\tabH@spread
      \else
        \PackageError{tabularht}{Unknown height specifier `\expandafter\strip@prefix\meaning\tabH@temp'}%
          {The height dimension for tabular height can be prefixed\MessageBreak with `to=' or `spread=', default is `to='.}%
        \let\tabH@temp\tabH@to
      \fi
    \fi
    \setlength{\dimen@}{#2}%
    \edef\@toarrayheight{\tabH@temp\the\dimen@}%
  \fi}
\def\tabH@to{to}
\def\tabH@spread{spread}"
  );
  // :112-138
  RawTeX!(
    r"\newenvironment{tabularht}[1]{\tabH@setheight{#1}\tabular}{\endtabular}
\newenvironment{tabularht*}[1]{\tabH@setheight{#1}\@nameuse{tabular*}}{\@nameuse{endtabular*}}
\newenvironment{tabularhtx}[1]{\tabH@setheight{#1}\tabularx}{\endtabularx}
\newenvironment{arrayht}[1]{\tabH@setheight{#1}\array}{\endarray}"
  );
  // :140-174: a `\noalign` space between rows, its optional line list the `vlines` option's
  RawTeX!(
    r"\def\interrowspace{\noalign\bgroup\tabH@interrowspace}
\newcommand*{\tabH@interrowspace}[2][]{\tabH@vspace{#1}{#2}\egroup}
\def\interrowfill{\noalign\bgroup\tabH@interrowfill}
\newcommand*{\tabH@interrowfill}[1][]{\tabH@vspace{#1}{\fill}\egroup}
\def\tabH@vspace#1#2{\tabH@vspace@start{#1}\vspace{#2}\tabH@vspace@stop}
\let\tabH@vspace@start\@gobble
\let\tabH@vspace@stop\@empty
\newcommand*{\interrowstart}{\noalign\bgroup\tabH@interrowstart}
\newcommand*{\tabH@interrowstart}[1][]{\tabH@vspace@start{#1}\egroup}
\newcommand*{\interrowstop}{\noalign{\tabH@vspace@stop}}"
  );
});
