//! pst-pdf.sty (no Perl binding), also under auto-pst-pdf: PSTricks in pdfTeX by way of `<jobname>-pics.pdf`.
//!
//! In its pdfTeX mode the package gobbles each `postscript`, `psmatrix` and `pspicture` body and sets the next page of the
//! pictures file (pst-pdf.sty:228-275, :383-460), so a paper without that file lost its diagrams (2503.06763 Figure 13).
//! We draw PSTricks ourselves: the raw package is read for its keys and commands, and at `\begin{document}` the drawings
//! are ours again. The file has a page for each outermost `postscript`, `pspicture`, `psmatrix`, `\pst@object` and EPS graphic
//! (`\PreviewEnvironment`, `\PreviewMacro`, :154-210; `\Gin@ii`, :299-331). A `postscript` body and an object of a raw file
//! (`\pstree`) are their pages (1601.06104, 1510.06998); what we draw ourselves only steps the page counter.
use latexml_package::prelude::*;

LoadDefinitions!({
  // (pst-pdf's own `\AtBeginDocument` lets `\psmatrix` to `\postscript`: the matrix is saved before it runs)
  RawTeX!(r"\AtBeginDocument{\let\lx@ppf@psmatrix\psmatrix\let\lx@ppf@endpsmatrix\endpsmatrix}");
  InputDefinitions!("pst-pdf", extension => Some(Cow::Borrowed("sty")), noltxml => true);
  RawTeX!(
    r"\AtBeginDocument{\ifdefined\ppf@container@max\lx@ppf@drawings\fi}
\def\lx@ppf@drawings{%
  \let\psmatrix\lx@ppf@psmatrix\let\endpsmatrix\lx@ppf@endpsmatrix
  \ifnum\ppf@container@max>\z@\lx@ppf@pages
  \else\renewenvironment{postscript}[1][]{\ignorespaces}{}\fi}
\def\lx@ppf@pages{%
  \pr@outertrue
  \ifdefined\psmatrix
    \def\psmatrix{\begingroup\lx@ppf@drawn\lx@ppf@psmatrix}%
    \def\endpsmatrix{\lx@ppf@endpsmatrix\endgroup}\fi
  \AddToHook{env/pspicture/begin}{\lx@ppf@drawn}\AddToHook{env/pspicture*/begin}{\lx@ppf@drawn}%
  \let\lx@ps@object\lx@ppf@drawn
  \let\lx@ppf@Gin@include\lx@Gin@include\def\lx@Gin@include{\@ifstar{\lx@ppf@graphic*}{\lx@ppf@graphic{}}}%
  \ifdefined\pst@object\let\lx@ppf@object\pst@object
    \def\pst@object{\ifpr@outer\expandafter\lx@ppf@page\else\expandafter\lx@ppf@object\fi}\fi}
\def\lx@ppf@drawn{\ifpr@outer\stepcounter{pspicture}\pr@outerfalse\fi}
\def\lx@ppf@graphic#1[#2]#3{\ifpr@outer\lx@ppf@eps{#3}\fi\lx@ppf@Gin@include#1[#2]{#3}}
\def\lx@ppf@eps#1{\begingroup\let\input@path\Ginput@path\filename@parse{#1}%
  \ifx\filename@ext\relax\edef\@tempb{\Gin@extensions,\ppf@other@extensions}%
    \@for\@tempa:=\@tempb\do{\ifx\filename@ext\relax\IfFileExists{#1\@tempa}{\let\filename@ext\@tempa}{}\fi}%
  \else\edef\filename@ext{.\filename@ext}\fi
  \@expandtwoargs\in@{,\filename@ext,}{,\ppf@other@extensions,}\ifin@\stepcounter{pspicture}\fi\endgroup}
\def\lx@ppf@page#1{\@ifstar\lx@ppf@options\lx@ppf@options}
\def\lx@ppf@options{\@ifnextchar[\lx@ppf@option\lx@ppf@args}
\def\lx@ppf@option[#1]{\lx@ppf@args}
\def\lx@ppf@args{\@ifnextchar\bgroup\lx@ppf@argi\lx@ppf@coords}
\long\def\lx@ppf@argi#1{\@ifnextchar\bgroup\lx@ppf@argii\lx@ppf@coords}
\long\def\lx@ppf@argii#1{\lx@ppf@coords}
\def\lx@ppf@coords{\@ifnextchar(\lx@ppf@coord\ppf@@getpicture}
\def\lx@ppf@coord(#1){\lx@ppf@coords}"
  );
});
