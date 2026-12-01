//! geometry.sty — page layout.
//!
//! Perl LaTeXML (`geometry.sty.ltxml`) makes every geometry macro a no-op:
//! page geometry is meaningless for the reflowable HTML body, so `\textwidth`
//! stays at the class default (345pt in Perl; ours the size file's, 390pt at 12pt, OXIDIZED_DESIGN_DIVERGENCES
//! #1020). We keep that behaviour for the HTML flow
//! — a `\rule{0.5\linewidth}`, a text minipage, `\includegraphics[width=
//! \linewidth]` etc. are all sized from the class default exactly as in Perl.
//!
//! **Divergence from Perl (OXIDIZED_DESIGN #99):** a *measured SVG graphic*
//! that reads `\linewidth` — a `tcolorbox`, `tikzpicture`, or bare `pgfpicture`
//! — is emitted as a fixed-size `<svg>` whose aspect ratio is baked at
//! conversion time, so ignoring the real page width there makes the picture
//! `0.5 x 345pt` instead of the `0.5 x 472pt` the PDF draws (letterpaper minus
//! the document's margins). The narrow interior over-wraps the content, roughly
//! doubling the box height and pushing text through the border
//! (arXiv:2605.29955, Figure 1). So we DO compute the geometry text width/height
//! and inject it into `\linewidth`/`\hsize`/`\columnwidth`/`\textwidth` — but
//! ONLY inside SVG-producing pictures, never into the main HTML flow. The guard
//! `\ifdim\linewidth=\textwidth` applies it only at the top level, leaving a
//! locally-reduced `\linewidth` (nested minipage/parbox) alone.
use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Dependencies — Perl L22-25
  RequirePackage!("keyval");
  RequirePackage!("ifpdf");
  RequirePackage!("ifvtex");
  RequirePackage!("ifxetex");

  RawTeX!(r#"\makeatletter
%% ---- state ---------------------------------------------------------------
\newdimen\Gm@pw \newdimen\Gm@ph            % paper width/height
\newdimen\Gm@l \newdimen\Gm@r              % left/right margins
\newdimen\Gm@t \newdimen\Gm@b              % top/bottom margins
\newdimen\Gm@tw \newdimen\Gm@th            % computed text width/height (SVG scope)
\newdimen\Gm@doctw                         % class-default \textwidth (the full column)
\newdimen\Gm@bindingoffset                 % geometry.sty L51; read by classes
\newdimen\Gm@lmargin \newdimen\Gm@rmargin \newdimen\Gm@tmargin \newdimen\Gm@bmargin
\newdimen\Gm@width \newdimen\Gm@height    % geometry.sty:767 names read by classes (stocksize-doc)
                                           % (tudapub.cls L506 \g_ptxcd_headwidth_dim)
\newif\ifGm@lset \newif\ifGm@rset \newif\ifGm@tset \newif\ifGm@bset
\newif\ifGm@twset \newif\ifGm@thset
% The paper is kept PORTRAIT (\Gm@ppw/\Gm@pph) plus a landscape flag
% (geometry.sty:34 \ifGm@landscape, :471-473 the `landscape` key only sets it);
% \Gm@setpaper derives \Gm@pw/\Gm@ph from both, so `landscape,a4paper` and
% `a4paper,landscape` agree (the eager swap of the KERNEL registers was
% order-dependent and a later paper key clobbered it — elzcards root-causer).
\newdimen\Gm@ppw \newdimen\Gm@pph
\newif\ifGm@landscape
\Gm@ppw=\paperwidth \Gm@pph=\paperheight
\def\Gm@setpaper{\ifGm@landscape\Gm@pw=\Gm@pph\Gm@ph=\Gm@ppw\else\Gm@pw=\Gm@ppw\Gm@ph=\Gm@pph\fi}
\Gm@setpaper
\Gm@tw=\textwidth  \Gm@th=\textheight
\Gm@doctw=\textwidth

%% ---- helpers -------------------------------------------------------------
% Split a value that is either scalar `v` or a pair `{a,b}` into \Gm@vA/\Gm@vB.
% For a scalar, both halves are `v` (so margin=1in => all four margins 1in).
\def\Gm@pair#1{\Gm@pair@#1,#1,\@nil}
\def\Gm@pair@#1,#2,#3\@nil{\def\Gm@vA{#1}\def\Gm@vB{#2}}

%% ---- keys (family Gm, prefix KV) -----------------------------------------
% A length value is set with \setlength, which calc makes take an expression,
% as geometry.sty:369 \Gm@setlength does: bookcover.cls:188 passes
% paperwidth=2\marklength+2\bleedwidth+...+\spinewidth, and a register
% assignment read `2\marklength' and ran the rest as arithmetic on the
% operands (\spinewidth became 0: the cover's spine and flaps vanished).
% (geometry defers each \setlength to \Gm@expandlengths; here it runs at the key.)
% Paper sizes
\define@key{Gm}{paperwidth}{\Gm@papersettrue\setlength\Gm@ppw{#1}\Gm@setpaper}
\define@key{Gm}{paperheight}{\Gm@papersettrue\setlength\Gm@pph{#1}\Gm@setpaper}
\define@key{Gm}{papersize}{\Gm@papersettrue\Gm@pair{#1}\setlength\Gm@ppw{\Gm@vA}\setlength\Gm@pph{\Gm@vB}\Gm@setpaper}
\define@key{Gm}{letterpaper}[]{\Gm@papersettrue\Gm@ppw=8.5in\Gm@pph=11in \Gm@setpaper}
\define@key{Gm}{legalpaper}[]{\Gm@papersettrue\Gm@ppw=8.5in\Gm@pph=14in \Gm@setpaper}
\define@key{Gm}{executivepaper}[]{\Gm@papersettrue\Gm@ppw=7.25in\Gm@pph=10.5in \Gm@setpaper}
\define@key{Gm}{a4paper}[]{\Gm@papersettrue\Gm@ppw=210mm\Gm@pph=297mm \Gm@setpaper}
\define@key{Gm}{a5paper}[]{\Gm@papersettrue\Gm@ppw=148mm\Gm@pph=210mm \Gm@setpaper}
\define@key{Gm}{b5paper}[]{\Gm@papersettrue\Gm@ppw=176mm\Gm@pph=250mm \Gm@setpaper}
\define@key{Gm}{landscape}[true]{\csname Gm@landscape#1\endcsname\Gm@setpaper}
\define@key{Gm}{portrait}[true]{\ifx f#1\Gm@landscapetrue\else\Gm@landscapefalse\fi\Gm@setpaper}
% Margins (each with the aliases geometry accepts)
\define@key{Gm}{left}{\setlength\Gm@l{#1}\Gm@lsettrue}
\define@key{Gm}{lmargin}{\setlength\Gm@l{#1}\Gm@lsettrue}
\define@key{Gm}{inner}{\setlength\Gm@l{#1}\Gm@lsettrue}
\define@key{Gm}{right}{\setlength\Gm@r{#1}\Gm@rsettrue}
\define@key{Gm}{rmargin}{\setlength\Gm@r{#1}\Gm@rsettrue}
\define@key{Gm}{outer}{\setlength\Gm@r{#1}\Gm@rsettrue}
\define@key{Gm}{top}{\setlength\Gm@t{#1}\Gm@tsettrue}
\define@key{Gm}{tmargin}{\setlength\Gm@t{#1}\Gm@tsettrue}
\define@key{Gm}{bottom}{\setlength\Gm@b{#1}\Gm@bsettrue}
\define@key{Gm}{bindingoffset}{\setlength\Gm@bindingoffset{#1}}
\define@key{Gm}{bmargin}{\setlength\Gm@b{#1}\Gm@bsettrue}
% margin={h,v}: h -> left+right, v -> top+bottom (scalar -> all four)
\define@key{Gm}{margin}{\Gm@pair{#1}%
  \setlength\Gm@l{\Gm@vA}\Gm@lsettrue \setlength\Gm@r{\Gm@vA}\Gm@rsettrue
  \setlength\Gm@t{\Gm@vB}\Gm@tsettrue \setlength\Gm@b{\Gm@vB}\Gm@bsettrue}
% hmargin={l,r}
\define@key{Gm}{hmargin}{\Gm@pair{#1}%
  \setlength\Gm@l{\Gm@vA}\Gm@lsettrue \setlength\Gm@r{\Gm@vB}\Gm@rsettrue}
% vmargin={t,b}
\define@key{Gm}{vmargin}{\Gm@pair{#1}%
  \setlength\Gm@t{\Gm@vA}\Gm@tsettrue \setlength\Gm@b{\Gm@vB}\Gm@bsettrue}
% Body dimensions given directly
\define@key{Gm}{textwidth}{\setlength\Gm@tw{#1}\Gm@twsettrue\Gm@widthsettrue}
\define@key{Gm}{width}{\setlength\Gm@tw{#1}\Gm@twsettrue\Gm@widthsettrue}
\define@key{Gm}{totalwidth}{\setlength\Gm@tw{#1}\Gm@twsettrue\Gm@widthsettrue}
\define@key{Gm}{textheight}{\setlength\Gm@th{#1}\Gm@thsettrue}
\define@key{Gm}{height}{\setlength\Gm@th{#1}\Gm@thsettrue}
\define@key{Gm}{totalheight}{\setlength\Gm@th{#1}\Gm@thsettrue}
% scale=s (or {sh,sv}) — fraction of the paper size
\define@key{Gm}{scale}{\Gm@pair{#1}%
  \Gm@tw=\Gm@vA\Gm@pw\Gm@twsettrue \Gm@th=\Gm@vB\Gm@ph\Gm@thsettrue}

%% ---- recompute the text box from the collected keys ----------------------
\def\Gm@recalc{%
  \ifGm@twset\else
    \ifGm@lset\ifGm@rset
      \Gm@tw=\Gm@pw \advance\Gm@tw-\Gm@l \advance\Gm@tw-\Gm@r
      \advance\Gm@tw-\Gm@bindingoffset
    \fi\fi
  \fi
  \ifGm@thset\else
    \ifGm@tset\ifGm@bset
      \Gm@th=\Gm@ph \advance\Gm@th-\Gm@t \advance\Gm@th-\Gm@b
    \fi\fi
  \fi}

% The page a float's line is a share of (OXIDIZED_DESIGN_DIVERGENCES #1190): the class's declared page, as TeX's,
% only where every key given is one computed here and a text width was (\Gm@recalc), on a paper given here or the
% class's ([a4paper]{article}: the kernel's \paperwidth stays letter's). Any other key, or none setting
% the width, leaves geometry's own (geometry.sty's default `scale=0.7': pdflatex 430pt for an article), not known here.
\newif\ifGm@exact \Gm@exacttrue \newif\ifGm@widthset \newif\ifGm@paperset
\def\Gm@checkkeys#1{\@for\Gm@kv:=#1\do{\expandafter\Gm@checkkey\Gm@kv=\@nil}}
\def\Gm@checkkey#1=#2\@nil{\edef\Gm@key{\zap@space#1 \@empty}%
  \ifx\Gm@key\@empty\else\@ifundefined{KV@Gm@\Gm@key}{\global\Gm@exactfalse}{}\fi}
\def\Gm@declarepage{\lx@panel@page@inexact
  \ifGm@exact\ifGm@widthset\lx@panel@page@exact\else\ifGm@twset\Gm@paperpage\else
    \ifGm@lset\ifGm@rset\Gm@paperpage\fi\fi\fi\fi\fi}
% (a width from the paper, the margins' or `scale''s: TeX's on a paper given here or on the class's)
\def\Gm@paperpage{\ifGm@paperset\lx@panel@page@exact\else\lx@panel@page@exact@paper\Gm@pw\fi}

% \geometry{keys} — parse (ignoring unimplemented keys) and recompute.
\def\geometry#1{\Gm@checkkeys{#1}\setkeys*{Gm}{#1}\Gm@recalc\Gm@declarepage}
\def\newgeometry#1{\Gm@checkkeys{#1}\setkeys*{Gm}{#1}\Gm@recalc\Gm@declarepage}
\let\restoregeometry\@empty
\def\savegeometry#1{}
\def\loadgeometry#1{}

% Package options — `\usepackage[left=...,margin=...]{geometry}` — are routed
% through the same key parser; each comma item arrives as \CurrentOption.
\def\Gm@opt#1{\Gm@checkkeys{#1}\setkeys*{Gm}{#1}}
\DeclareOption*{\expandafter\Gm@opt\expandafter{\CurrentOption}}
\ProcessOptions*\relax
\Gm@recalc\Gm@declarepage

%% ---- SVG-scope injection -------------------------------------------------
% Applied at the start of an SVG-producing picture: raise \linewidth (and the
% siblings measured graphics read) to the geometry text width, but ONLY when the
% picture is at the FULL column width — compared against the class-default
% \textwidth captured at load (\Gm@doctw), NOT the live \textwidth. A minipage
% sets \textwidth=\linewidth locally, so `\linewidth=\textwidth` is true inside
% one too; comparing to \Gm@doctw instead keeps a reduced \linewidth (nesting
% minipage/parbox) untouched. Scoped to the picture's group, so the surrounding
% HTML flow is never touched.
\def\Gm@applysvgwidth{%
  \ifdim\linewidth=\Gm@doctw
    \linewidth=\Gm@tw \columnwidth=\Gm@tw \hsize=\Gm@tw \textwidth=\Gm@tw
    \textheight=\Gm@th
  \fi}

% Install the picture hooks after all packages have loaded (tcolorbox/tikz/pgf
% are raw-loaded and only then defined). Prepend, so the width is in force
% before the box reads its `width=...\linewidth` key.
\AtBeginDocument{%
  \@ifundefined{tcolorbox}{}{%
    \let\Gm@orig@tcolorbox\tcolorbox
    \def\tcolorbox{\Gm@applysvgwidth\Gm@orig@tcolorbox}}%
  \@ifundefined{tikzpicture}{}{%
    \let\Gm@orig@tikzpicture\tikzpicture
    \def\tikzpicture{\Gm@applysvgwidth\Gm@orig@tikzpicture}}%
  \@ifundefined{pgfpicture}{}{%
    \let\Gm@orig@pgfpicture\pgfpicture
    \let\Gm@orig@endpgfpicture\endpgfpicture
    % \pgfpicture opens its own group internally, so wrap it in an explicit
    % group of our own to keep the width change from leaking past the picture.
    \def\pgfpicture{\begingroup\Gm@applysvgwidth\Gm@orig@pgfpicture}%
    \def\endpgfpicture{\Gm@orig@endpgfpicture\endgroup}}%
}
\makeatother"#);
});
