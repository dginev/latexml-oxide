//! geometry.sty — page layout.
//!
//! Perl LaTeXML (`geometry.sty.ltxml`) makes every geometry macro a no-op:
//! page geometry is meaningless for the reflowable HTML body, so `\textwidth`
//! stays at the class default (345pt in Perl; ours the size file's, 390pt at 12pt, OXIDIZED_DESIGN_DIVERGENCES
//! #1020). We keep that behaviour for the HTML flow in one column (in two the flow has geometry's page,
//! OXIDIZED_DESIGN_DIVERGENCES #1329)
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
//! and, in one column, inject it into `\linewidth`/`\hsize`/`\columnwidth`/`\textwidth` — but
//! ONLY inside SVG-producing pictures, never into the main HTML flow. The guard
//! `\ifdim\linewidth=\textwidth` applies it only at the top level, leaving a
//! locally-reduced `\linewidth` (nested minipage/parbox) alone. The injection
//! (`install_svg_page`) is shared with fullpage.sty's binding.
use crate::prelude::*;

/// The page a page-layout package computed (`width`/`height`: the registers it keeps, geometry's `\Gm@tw`/`\Gm@th`,
/// fullpage's `\FP@textwidth`/`\FP@textheight`). Defines `page` (`\Gm@svgpage`, `\FP@svgpage`), which the package runs
/// each time it sets its page (geometry's load, `\geometry`, `\newgeometry`, a repeat load): the last page assignment
/// sets the page, as the last `\textwidth` assignment does in TeX. In two columns the flow takes the page
/// (`\lx@layout@page`, OXIDIZED_DESIGN_DIVERGENCES #1329); in one column only SVG-producing pictures do (OXIDIZED_DESIGN
/// #99). The hooks are installed once.
pub(crate) fn install_svg_page(page: &str, width: &str, height: &str) -> Result<()> {
  if !is_defined("\\lx@svgpage@apply") {
    RawTeX!(SVG_PAGE_HOOKS);
  }
  // The class-default `\textwidth` (the full column) as this package found it.
  RawTeX!(&format!(
    "\\lx@svgpage@doctw=\\textwidth \\def{page}{{\\lx@svgpage@set{{{width}}}{{{height}}}}}"
  ));
  Ok(())
}

#[rustfmt::skip]
const SVG_PAGE_HOOKS: &str = r#"\newdimen\lx@svgpage@doctw
% Applied at the start of an SVG-producing picture in one column (in two the flow has the package's page,
% \lx@layout@page): raise \linewidth (and the
% siblings measured graphics read) to the package's text width, but ONLY when the
% picture is at the FULL column width — compared against the class-default
% \textwidth captured at load (\lx@svgpage@doctw), NOT the live \textwidth. A minipage
% sets \textwidth=\linewidth locally, so `\linewidth=\textwidth` is true inside
% one too; comparing to \lx@svgpage@doctw instead keeps a reduced \linewidth (nesting
% minipage/parbox) untouched. Scoped to the picture's group, so the surrounding
% HTML flow is never touched.
\def\lx@svgpage@apply{%
  \iflx@page@twocolumn\else\ifdim\linewidth=\lx@svgpage@doctw
    \linewidth=\lx@svgpage@tw \columnwidth=\lx@svgpage@tw \hsize=\lx@svgpage@tw
    \textwidth=\lx@svgpage@tw \textheight=\lx@svgpage@th
  \fi\fi}
% The page: its width and its height, the flow's in two columns.
\def\lx@svgpage@set#1#2{\def\lx@svgpage@tw{#1}\def\lx@svgpage@th{#2}\lx@layout@page{#1}{#2}}
% Install the picture hooks after all packages have loaded (tcolorbox/tikz/pgf
% are raw-loaded and only then defined). Prepend, so the width is in force
% before the box reads its `width=...\linewidth` key.
\AtBeginDocument{%
  \@ifundefined{tcolorbox}{}{%
    \let\lx@svgpage@orig@tcolorbox\tcolorbox
    \def\tcolorbox{\lx@svgpage@apply\lx@svgpage@orig@tcolorbox}}%
  \@ifundefined{tikzpicture}{}{%
    \let\lx@svgpage@orig@tikzpicture\tikzpicture
    \def\tikzpicture{\lx@svgpage@apply\lx@svgpage@orig@tikzpicture}}%
  \@ifundefined{pgfpicture}{}{%
    \let\lx@svgpage@orig@pgfpicture\pgfpicture
    \let\lx@svgpage@orig@endpgfpicture\endpgfpicture
    % \pgfpicture opens its own group internally, so wrap it in an explicit
    % group of our own to keep the width change from leaking past the picture.
    \def\pgfpicture{\begingroup\lx@svgpage@apply\lx@svgpage@orig@pgfpicture}%
    \def\endpgfpicture{\lx@svgpage@orig@endpgfpicture\endgroup}}%
}"#;

#[rustfmt::skip]
LoadDefinitions!({
  // Dependencies — Perl L22-25
  RequirePackage!("keyval");
  RequirePackage!("ifpdf");
  RequirePackage!("ifvtex");
  RequirePackage!("ifxetex");
  // Before the options: each setting of the page (\geometry, \newgeometry, \Gm@opt at this load or a repeat one) makes
  // it the picture's page again (geometry.sty:1006, :1113-1116, :1130-1137 \Gm@process).
  install_svg_page("\\Gm@svgpage", "\\Gm@tw", "\\Gm@th")?;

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
% The paper as geometry.sty keeps it (:34-35, :377-383, :471-478): the size its paper keys give (\Gm@ppw/\Gm@pph,
% geometry's \Gm@dimlist) and \ifGm@swap@papersize, which a paper key sets from \ifGm@landscape and `landscape`/
% `portrait` flip only when they change the flag; \Gm@setpaper swaps only on it. With no paper key among the class
% options the registers are taken as they stand, the class's landscape already applied (:619-624 \Gm@setdefaultpaper).
% So `landscape,a4paper` and `a4paper,landscape` agree (elzcards root-causer), and a class's `landscape` is not undone.
\newdimen\Gm@ppw \newdimen\Gm@pph
\newif\ifGm@landscape \newif\ifGm@swap@papersize \newif\ifGm@newgm
\let\Gm@paper\@undefined
\Gm@ppw=\paperwidth \Gm@pph=\paperheight
\def\Gm@setpaper{\ifGm@swap@papersize\Gm@pw=\Gm@pph\Gm@ph=\Gm@ppw\else\Gm@pw=\Gm@ppw\Gm@ph=\Gm@pph\fi}
\Gm@setpaper
\Gm@tw=\textwidth  \Gm@th=\textheight
\Gm@doctw=\textwidth
% What \newgeometry puts back (geometry.sty:999-1000 \Gm@save, :1010 again at \begin{document}): the columns of this
% load (a boolean saved as it stands, :85-90, :114), \columnsep as it stands then and at \begin{document} (:82-84, :107).
\edef\lx@Gm@org@columnsep{\the\columnsep}\edef\lx@Gm@org@twocolumn{\iflx@page@twocolumn1\else0\fi}
\AtBeginDocument{\edef\lx@Gm@org@columnsep{\the\columnsep}}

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
% Paper sizes (geometry.sty:61-65, :182-186, :377-478); paper keys are preamble-only, skipped in \newgeometry.
\def\Gm@warning#1{\PackageWarningNoLine{geometry}{#1}}
\def\ifGm@preamble#1{\ifGm@newgm
  \Gm@warning{`#1': not available in `\string\newgeometry'; skipped}\else\expandafter\@firstofone\fi}
\def\Gm@reverse#1{\csname ifGm@#1\endcsname
  \csname Gm@#1false\endcsname\else\csname Gm@#1true\endcsname\fi}
\def\Gm@setsize(#1,#2)#3{\setlength\Gm@ppw{#1#3}\setlength\Gm@pph{#2#3}%
  \ifGm@landscape\Gm@swap@papersizetrue\else\Gm@swap@papersizefalse\fi}
\def\Gm@setpaper@ifpre#1{\ifGm@preamble{#1}{\def\Gm@paper{#1}\@nameuse{Gm@#1}\Gm@setpaper}}
\def\Gm@paperkey#1(#2,#3)#4{\@namedef{Gm@#1}{\Gm@setsize(#2,#3){#4}}%
  \define@key{Gm}{#1}[true]{\Gm@setpaper@ifpre{#1}}}
\Gm@paperkey{a0paper}(841,1189){mm}\Gm@paperkey{a1paper}(594,841){mm}\Gm@paperkey{a2paper}(420,594){mm}
\Gm@paperkey{a3paper}(297,420){mm}\Gm@paperkey{a4paper}(210,297){mm}\Gm@paperkey{a5paper}(148,210){mm}
\Gm@paperkey{a6paper}(105,148){mm}\Gm@paperkey{b0paper}(1000,1414){mm}\Gm@paperkey{b1paper}(707,1000){mm}
\Gm@paperkey{b2paper}(500,707){mm}\Gm@paperkey{b3paper}(353,500){mm}\Gm@paperkey{b4paper}(250,353){mm}
\Gm@paperkey{b5paper}(176,250){mm}\Gm@paperkey{b6paper}(125,176){mm}\Gm@paperkey{c0paper}(917,1297){mm}
\Gm@paperkey{c1paper}(648,917){mm}\Gm@paperkey{c2paper}(458,648){mm}\Gm@paperkey{c3paper}(324,458){mm}
\Gm@paperkey{c4paper}(229,324){mm}\Gm@paperkey{c5paper}(162,229){mm}\Gm@paperkey{c6paper}(114,162){mm}
\Gm@paperkey{b0j}(1030,1456){mm}\Gm@paperkey{b1j}(728,1030){mm}\Gm@paperkey{b2j}(515,728){mm}
\Gm@paperkey{b3j}(364,515){mm}\Gm@paperkey{b4j}(257,364){mm}\Gm@paperkey{b5j}(182,257){mm}
\Gm@paperkey{b6j}(128,182){mm}\Gm@paperkey{ansiapaper}(8.5,11){in}\Gm@paperkey{ansibpaper}(11,17){in}
\Gm@paperkey{ansicpaper}(17,22){in}\Gm@paperkey{ansidpaper}(22,34){in}\Gm@paperkey{ansiepaper}(34,44){in}
\Gm@paperkey{letterpaper}(8.5,11){in}\Gm@paperkey{legalpaper}(8.5,14){in}
\Gm@paperkey{executivepaper}(7.25,10.5){in}\Gm@paperkey{screen}(225,180){mm}
\define@key{Gm}{paperwidth}{\ifGm@preamble{paperwidth}{\def\Gm@paper{custom}\setlength\Gm@ppw{#1}\Gm@setpaper}}
\define@key{Gm}{paperheight}{\ifGm@preamble{paperheight}{\def\Gm@paper{custom}\setlength\Gm@pph{#1}\Gm@setpaper}}
\define@key{Gm}{papersize}{\ifGm@preamble{papersize}{\def\Gm@paper{custom}%
  \Gm@pair{#1}\setlength\Gm@ppw{\Gm@vA}\setlength\Gm@pph{\Gm@vB}\Gm@setpaper}}
% (true/false as geometry's \Gm@doifelse; another value does nothing, where geometry warns)
\def\Gm@orient@true{\ifGm@landscape\else\Gm@landscapetrue\Gm@reverse{swap@papersize}\fi\Gm@setpaper}
\def\Gm@orient@false{\ifGm@landscape\Gm@landscapefalse\Gm@reverse{swap@papersize}\fi\Gm@setpaper}
\define@key{Gm}{landscape}[true]{\ifGm@preamble{landscape}{\@nameuse{Gm@orient@#1}}}
\define@key{Gm}{portrait}[true]{\ifGm@preamble{portrait}{\@nameuse{Gm@orient@\@nameuse{Gm@not@#1}}}}
\def\Gm@not@true{false}\def\Gm@not@false{true}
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
% The separation of two columns is the kernel's register (geometry.sty:569)
\define@key{Gm}{columnsep}{\setlength\columnsep{#1}}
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
\define@key{Gm}{textwidth}{\setlength\Gm@tw{#1}\Gm@twsettrue\lx@Gm@body{textwidth}}
\define@key{Gm}{width}{\setlength\Gm@tw{#1}\Gm@twsettrue\lx@Gm@body{width}}
\define@key{Gm}{totalwidth}{\setlength\Gm@tw{#1}\Gm@twsettrue\lx@Gm@body{width}}
\define@key{Gm}{textheight}{\setlength\Gm@th{#1}\Gm@thsettrue}
\define@key{Gm}{height}{\setlength\Gm@th{#1}\Gm@thsettrue}
\define@key{Gm}{totalheight}{\setlength\Gm@th{#1}\Gm@thsettrue}
% scale=s (or {sh,sv}) — fraction of the paper size
\define@key{Gm}{scale}{\Gm@pair{#1}%
  \Gm@tw=\Gm@vA\Gm@pw\Gm@twsettrue \Gm@th=\Gm@vB\Gm@ph\Gm@thsettrue
  \let\lx@Gm@scale\Gm@vA\lx@Gm@body{scale}}
% `textwidth` outranks `width`, and that `scale`, in any order (geometry.sty:700-719 \Gm@adjustbody); here the last
% stands: two kinds are not computed.
\let\lx@Gm@kind\@empty\let\lx@Gm@scale\@empty
\def\lx@Gm@body#1{\def\lx@Gm@a{#1}%
  \ifx\lx@Gm@kind\@empty\let\lx@Gm@kind\lx@Gm@a\else\ifx\lx@Gm@kind\lx@Gm@a\else\lx@page@layout@inexact\fi\fi}

% geometry.sty's other keys that set the text width or the columns (its manual §5.2-5.5), which this binding does not
% compute: no line or width is stated from the page they set
% (\lx@page@unknown, FIGURE_MODEL.md §7 row 2b; `total={6.5in,9in}` is pdflatex's 469.755pt, ours the class's 345pt).
\@for\Gm@k:=total,body,text,hscale,hdivide,divide,includemp,%
includeall,layout,layoutwidth,layoutsize,layouthoffset,layoutoffset\do{%
  \edef\@tempa{\noexpand\define@key{Gm}{\Gm@k}[]{\noexpand\lx@page@unknown}}\@tempa}
% The keys that set the paper, a margin or the layout otherwise than computed here: no column is stated from their page
% (\lx@page@layout@inexact); nor from a key that is none of geometry's, an error in TeX (\lx@Gm@check). The rest move
% no text width (geometry.sty:483-606): vertical, columns' sides, driver, display.
\@for\Gm@k:=paper,papername,innermargin,outermargin,ignoremp,ignoreall,layoutheight,layoutname,mag,truedimen\do{%
  \edef\@tempa{\noexpand\define@key{Gm}{\Gm@k}[]{\noexpand\lx@page@layout@inexact}}\@tempa}
\@for\Gm@k:=includehead,includefoot,includeheadfoot,ignorehead,ignorefoot,ignoreheadfoot,heightrounded,lines,vscale,%
vdivide,vmarginratio,vratio,vcentering,hratio,ratio,layoutvoffset,twoside,asymmetric,headheight,headsep,footskip,head,%
foot,nohead,nofoot,noheadfoot,footnotesep,hoffset,voffset,offset,%
driver,dvips,dvipdfm,dvipdfmx,xdvipdfmx,pdftex,luatex,xetex,vtex,verbose,resetpaper,%
showframe,showcrop\do{\@namedef{lx@Gm@inert@\Gm@k}{}}
\long\def\lx@Gm@check#1{\@for\lx@Gm@a:=#1\do{\expandafter\lx@Gm@check@\lx@Gm@a=\@nil}}
\long\def\lx@Gm@check@#1=#2\@nil{\edef\lx@Gm@b{\zap@space#1 \@empty}\ifx\lx@Gm@b\@empty\else
  \@ifundefined{KV@Gm@\lx@Gm@b}{\@ifundefined{lx@Gm@inert@\lx@Gm@b}{\lx@page@layout@inexact}{}}{}\fi}
% The marginal notes' registers and side (geometry.sty:564-568, :580-583; the tufte classes' `marginparwidth=12pc`):
% lengths wait in \Gm@dimlist until the page is set (:360-367), and `pass` leaves the class's (:763-768).
\newtoks\Gm@dimlist \newif\ifGm@pass
\def\Gm@setlength#1#2{\let\Gm@len=\relax
  \edef\addtolist{\noexpand\Gm@dimlist={\the\Gm@dimlist\Gm@len{#1}{#2}}}\addtolist}
\def\Gm@expandlengths{\def\Gm@len##1##2{\setlength{##1}{##2}}\the\Gm@dimlist}
\def\Gm@doif#1#2#3{\lowercase{\def\Gm@bool{#2}}\ifx\Gm@bool\@empty\let\Gm@bool\Gm@true\fi
  \ifx\Gm@bool\Gm@true#3\else\ifx\Gm@bool\Gm@false#3\else\Gm@warning{`#1' should be set to `true' or `false'}\fi\fi}
\def\Gm@true{true}\def\Gm@false{false}
\define@key{Gm}{marginparwidth}{\Gm@setlength\marginparwidth{#1}}
\let\KV@Gm@marginpar\KV@Gm@marginparwidth
\define@key{Gm}{marginparsep}{\Gm@setlength\marginparsep{#1}}
\define@key{Gm}{nomarginpar}[true]{\Gm@doif{nomarginpar}{#1}{\ifx\Gm@bool\Gm@true
  \Gm@setlength\marginparwidth\z@\Gm@setlength\marginparsep\z@\fi}}
\define@key{Gm}{reversemp}[true]{\Gm@doif{reversemp}{#1}{\csname @reversemargin\Gm@bool\endcsname}}
\define@key{Gm}{reversemarginpar}[true]{\Gm@doif{reversemarginpar}{#1}{\csname @reversemargin\Gm@bool\endcsname}}
\define@key{Gm}{pass}[true]{\ifGm@preamble{pass}{\lx@page@layout@inexact
  \Gm@doif{pass}{#1}{\csname Gm@pass\Gm@bool\endcsname}}}
% (`reset` of the page's other keys is not computed: its page stays inexact; :607-608 \Gm@restore@org, \Gm@initall)
\define@key{Gm}{reset}[true]{\ifGm@preamble{reset}{\lx@page@layout@inexact
  \Gm@doif{reset}{#1}{\ifx\Gm@bool\Gm@true\lx@Gm@org@mp\Gm@passfalse\Gm@dimlist{}\fi}}}
% The two registers and the side as they stand, for \Gm@restore@org, \Gm@restore@pkg and \savegeometry (:98-114).
\def\lx@Gm@savemp{\marginparwidth\the\marginparwidth\relax\marginparsep\the\marginparsep\relax
  \expandafter\noexpand\csname @reversemargin\if@reversemargin true\else false\fi\endcsname}
\edef\lx@Gm@org@mp{\lx@Gm@savemp}
\expandafter\let\expandafter\lx@Gm@org@side\csname @reversemargin\if@reversemargin true\else false\fi\endcsname
% (\newgeometry puts back the lengths of the preamble's end, the side of this load: :1010)
\AtBeginDocument{\edef\lx@Gm@org@mp{\lx@Gm@savemp\noexpand\lx@Gm@org@side}}
% A margin ratio places the text block; it sets the width only where no width nor both side margins do (geometry.sty
% :248-312 \Gm@detall), as at elsarticle.cls:1253-1296's `textwidth=…,centering` it does not (\Gm@recalc).
\newif\iflx@Gm@ratio
\@for\Gm@k:=hmarginratio,marginratio,hcentering,centering\do{%
  \edef\@tempa{\noexpand\define@key{Gm}{\Gm@k}[]{\noexpand\lx@Gm@ratiotrue}}\@tempa}
% `twocolumn`/`onecolumn` (geometry.sty:576-579) turn the class's columns, which the binding keeps: unknown where they
% differ from the class's (`[twocolumn]{geometry}` under article: 430/210pt in TeX).
\def\lx@Gm@cols#1#2{\def\lx@Gm@a{#1}\def\lx@Gm@b{#2}%
  \ifx\lx@Gm@a\lx@Gm@b\if@twocolumn\else\lx@page@unknown\fi\else\if@twocolumn\lx@page@unknown\fi\fi}
\define@key{Gm}{twocolumn}[true]{\lx@Gm@cols{#1}{true}}
\define@key{Gm}{onecolumn}[true]{\lx@Gm@cols{#1}{false}}

%% ---- recompute the text box from the collected keys ----------------------
% Both margins set the width, a width given too (geometry.sty:309-311 "Over-specification … is ignored"): a class's
% `textwidth=522pt` under a document's `\geometry{margin=1in}` (elsarticle 5p, pdflatex 452.968pt).
\def\Gm@recalc{%
  \ifGm@pass\lx@Gm@org@mp\else\Gm@expandlengths\fi
  \ifGm@lset\ifGm@rset
    \Gm@tw=\Gm@pw \advance\Gm@tw-\Gm@l \advance\Gm@tw-\Gm@r
    \advance\Gm@tw-\Gm@bindingoffset
  \fi\fi
  \ifGm@tset\ifGm@bset
    \Gm@th=\Gm@ph \advance\Gm@th-\Gm@t \advance\Gm@th-\Gm@b
  \fi\fi
  \iflx@Gm@ratio\ifGm@twset\else\ifGm@lset\ifGm@rset\else\lx@page@unknown\fi\else\lx@page@unknown\fi\fi\fi
  \lx@Gm@ratiofalse
  \ifx\lx@Gm@scale\@empty\else\ifGm@lset\ifGm@rset\else\lx@Gm@checkscale\fi\else\lx@Gm@checkscale\fi\fi}
% `scale` is of the paper as it stands in the end, less the binding offset (geometry.sty:700-707, :749); here of the
% paper at the key.
\def\lx@Gm@checkscale{\@tempdima\Gm@pw\advance\@tempdima-\Gm@bindingoffset
  \@tempdima\lx@Gm@scale\@tempdima\ifdim\@tempdima=\Gm@tw\else\lx@page@layout@inexact\fi}

% geometry.sty:625-645 \Gm@adjustpaper: the paper is the kernel's registers, set at the package's load (:1006
% \Gm@process) and by each preamble \geometry (:1113-1116), which a package read after tests (layaureo.sty:35,
% 1807.08269's `\geometry{a4paper}`); \newgeometry keeps the paper (its paper keys preamble-only, :61-65, :1130-1137).
\def\Gm@adjustpaper{\paperwidth=\Gm@pw \paperheight=\Gm@ph}
% \geometry{keys} — parse (ignoring unimplemented keys) and recompute.
\def\geometry#1{\lx@Gm@check{#1}\setkeys*{Gm}{#1}\Gm@recalc\Gm@adjustpaper\Gm@svgpage}
% \newgeometry sets the page from its own keys alone (geometry.sty:1130-1133, :118-144; `margin=1in` then textwidth=5in
% is 5in). A width left to the ratio, or columns other than those of geometry's load (:114) the binding keeps the
% class's: no line or width is stated from that page (FIGURE_MODEL.md §7 row 2b).
\def\Gm@restore@org{\columnsep\lx@Gm@org@columnsep\lx@Gm@org@mp
  \edef\@tempa{\iflx@page@twocolumn1\else0\fi}\ifx\@tempa\lx@Gm@org@twocolumn\else\lx@page@unknown\fi}
% The vertical flags stay set: geometry.sty resets them too, but the binding computes no vertical ratio (\Gm@detall,
% :248-312), so a lone `top=` would keep the preamble's height; the old opposite margin is nearer TeX (GEOMNEWVRATIO).
\def\Gm@initnewgm{\let\lx@Gm@kind\@empty\let\lx@Gm@scale\@empty\Gm@lsetfalse\Gm@rsetfalse\Gm@twsetfalse\Gm@thsetfalse
  \lx@Gm@ratiofalse\Gm@bindingoffset\z@\Gm@passfalse\Gm@dimlist{}}
\def\newgeometry#1{\lx@Gm@check{#1}\Gm@restore@org\Gm@initnewgm\Gm@newgmtrue\setkeys*{Gm}{#1}\Gm@newgmfalse\Gm@recalc
  \ifGm@twset\else\ifGm@lset\ifGm@rset\else\lx@page@unknown\fi\else\lx@page@unknown\fi\fi\Gm@svgpage}
% geometry.sty:1106-1107, :1141-1157: \restoregeometry restores the page as of \begin{document}, \loadgeometry one
% \savegeometry saved (the last page set, a later package's too: \Gm@save reads the kernel's registers).
\def\Gm@savepage{\noexpand\lx@svgpage@set{\the\dimexpr\lx@svgpage@tw\relax}{\the\dimexpr\lx@svgpage@th\relax}\lx@Gm@savemp}
% Neither puts back the column flag and \columnsep geometry.sty:107, :114 save (row GEOMRESTORECOLS): no line or width
% is stated from the page after them (\lx@page@unknown, FIGURE_MODEL.md §7 row 2b).
\def\restoregeometry{\Gm@restore@pkg\lx@page@unknown}
\def\savegeometry#1{\expandafter\edef\csname Gm@restore@@#1\endcsname{\Gm@savepage}}
\def\loadgeometry#1{\@ifundefined{Gm@restore@@#1}{\PackageError{geometry}{\string\loadgeometry : name `#1'
  undefined}{The name `#1' should be predefined with \string\savegeometry}}{\@nameuse{Gm@restore@@#1}\lx@page@unknown}}

% geometry.sty:976-990, :1003 \ProcessOptionsKV[c]: first the class options that name a geometry key
% (`\documentclass[a4paper,landscape]{article}`), then the registers if none was a paper (:1004 \Gm@setdefaultpaper).
\let\@tempa\@empty
\@for\CurrentOption:=\@classoptionslist\do{%
  \@ifundefined{KV@Gm@\CurrentOption}{}{\edef\@tempa{\@tempa,\CurrentOption,}}}
\edef\@tempa{\noexpand\setkeys{Gm}{\@tempa}}
\@tempa
\def\Gm@setdefaultpaper{\ifx\Gm@paper\@undefined
  \Gm@ppw=\paperwidth \Gm@pph=\paperheight \Gm@swap@papersizefalse \Gm@setpaper\fi}
\Gm@setdefaultpaper
% Package options — `\usepackage[left=...,margin=...]{geometry}` — are routed
% through the same key parser; each comma item arrives as \CurrentOption. A repeat load's options take it too, the
% paper reaching the registers as at the first load (:1003-1006; neurips_2022.sty:35 after neurips_sty.rs's load).
\def\Gm@opt#1{\lx@Gm@check{#1}\setkeys*{Gm}{#1}\Gm@recalc\Gm@adjustpaper\Gm@svgpage}
\DeclareOption*{\expandafter\Gm@opt\expandafter{\CurrentOption}}
\ProcessOptions*\relax
\Gm@recalc
\Gm@adjustpaper
\Gm@svgpage
% geometry.sty:1006-1007: the page is set (\Gm@process) before the hook that saves it, which runs at once when the
% package loads in the begin-document hook or the body (pdfreview.sty:545-548).
\AtBeginDocument{\edef\Gm@restore@pkg{\Gm@savepage}}
% With no width and not both side margins the text width is geometry's ratio (geometry.sty:70, :270-295, `hscale` 0.7 by
% default), which the binding keeps the class's: no line or width is stated from that page (FIGURE_MODEL.md §7 row 2b),
% unless a class's declared page stands over it (\lx@page@layout@ratio: acmart's paper-only \geometry).
\AtBeginDocument{\ifGm@twset\else\ifGm@lset\ifGm@rset\else\lx@page@layout@ratio\fi\else\lx@page@layout@ratio\fi\fi}

\makeatother"#);
  // A repeat load's new options are geometry's keys, set as at its first load, where TeX sees that load: after a
  // compiled binding's early load (neurips_sty.rs before the paper's neurips_2022.sty:35
  // `\usepackage[verbose=true,letterpaper]{geometry}`); otherwise LaTeX's "Option clash" (latex.ltx `\@if@ptions`),
  // the first options kept (binding/content.rs `apply_new_options_on_reload`, natbib's rule).
  AssignValue!("geometry.sty_keyval_setter" => "\\Gm@opt", Scope::Global);
  AssignValue!("geometry.sty_repeat_clash" => true, Scope::Global);
});
