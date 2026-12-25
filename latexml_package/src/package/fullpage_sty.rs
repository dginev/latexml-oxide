//! fullpage.sty (preprint bundle, 1999/02/23 1.1): one-inch (`in`, the default) or 1.5cm (`cm`) margins.
//!
//! Perl's binding ignores the options and keeps the class's `\textwidth`; we keep that for the HTML flow in one column,
//! and compute fullpage's text width and height (fullpage.sty:63-72; 469.75502pt wide for 11pt article on letter paper)
//! for SVG-producing pictures only, as geometry's are (OXIDIZED_DESIGN #99, `install_svg_page`): a tikzpicture's
//! `\includegraphics[width=\textwidth]` is the PDF's size under the note and arrow drawn over it (2211.09760 Fig. 1).
//! In two columns the flow takes the page (OXIDIZED_DESIGN_DIVERGENCES #1329).
use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // fullpage.sty:42-58; the page styles and the head/foot registers are not set (Perl ignores the options), only
  // what the text height counts.
  RawTeX!(r#"\newlength{\FP@margin}
\newif\ifFP@plain \newif\ifFP@empty
\newdimen\FP@textwidth \newdimen\FP@textheight
\DeclareOption{in}{\setlength{\FP@margin}{1in}}
\DeclareOption{cm}{\setlength{\FP@margin}{1.5cm}}
\DeclareOption{plain}{\FP@plaintrue \FP@emptyfalse}
\DeclareOption{empty}{\FP@plaintrue \FP@emptytrue}
\DeclareOption{headings}{\FP@plainfalse \FP@emptyfalse}
\DeclareOption{myheadings}{\FP@plainfalse \FP@emptyfalse}
\ExecuteOptions{in,plain}
\ProcessOptions*
% fullpage.sty:63-72, where `plain` zeroes \headheight and \headsep and `empty` \footskip (:56-62)
\FP@textwidth=\paperwidth
\advance\FP@textwidth-2\FP@margin
\FP@textheight=\paperheight
\ifFP@plain\else \advance\FP@textheight-\headheight \advance\FP@textheight-\headsep \fi
\ifFP@empty\else \advance\FP@textheight-\footskip \fi
\advance\FP@textheight-2\FP@margin"#);
  // In two columns the flow takes the page, its column halved less `\columnsep` (pdflatex: `\columnwidth` 229.8775pt in
  // an `[11pt,twocolumn]` article; OXIDIZED_DESIGN_DIVERGENCES #1329).
  geometry_sty::install_svg_page()?;
  RawTeX!(r"\lx@page@open\textwidth\FP@textwidth\textheight\FP@textheight\lx@page@close");
});
