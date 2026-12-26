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
  // fullpage.sty:42-55; the page styles are not set.
  RawTeX!(r#"\newlength{\FP@margin}
\newif\ifFP@plain \newif\ifFP@empty
\DeclareOption{in}{\setlength{\FP@margin}{1in}}
\DeclareOption{cm}{\setlength{\FP@margin}{1.5cm}}
\DeclareOption{plain}{\FP@plaintrue \FP@emptyfalse}
\DeclareOption{empty}{\FP@plaintrue \FP@emptytrue}
\DeclareOption{headings}{\FP@plainfalse \FP@emptyfalse}
\DeclareOption{myheadings}{\FP@plainfalse \FP@emptyfalse}
\ExecuteOptions{in,plain}
\ProcessOptions*"#);
  // fullpage.sty:56-76, on TeX's page. In two columns the flow takes the page, its column halved less `\columnsep`
  // (pdflatex: `\columnwidth` 229.8775pt in an `[11pt,twocolumn]` article; OXIDIZED_DESIGN_DIVERGENCES #1329).
  geometry_sty::install_svg_page()?;
  RawTeX!(r"\lx@page@open
\ifFP@plain\setlength{\headheight}{0pt}\setlength{\headsep}{0pt}\fi
\ifFP@empty\setlength{\footskip}{0pt}\fi
\setlength{\textwidth}{\paperwidth}\addtolength{\textwidth}{-2\FP@margin}
\setlength{\oddsidemargin}{\FP@margin}\addtolength{\oddsidemargin}{-1in}\setlength{\evensidemargin}{\oddsidemargin}
\setlength{\textheight}{\paperheight}\addtolength{\textheight}{-\headheight}\addtolength{\textheight}{-\headsep}
\addtolength{\textheight}{-\footskip}\addtolength{\textheight}{-2\FP@margin}
\setlength{\topmargin}{\FP@margin}\addtolength{\topmargin}{-1in}\lx@page@close");
});
