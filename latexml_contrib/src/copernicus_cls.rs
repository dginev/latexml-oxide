//! copernicus.cls (EGU journals, shipped by the papers) is read raw; when TL 2025's babel loads `nil`, the class's own
//! English names are provided at `\begin{document}` (OD #1273). Witnesses 1606.08123, 1810.09239, 2306.03614.
use latexml_package::{
  prelude::*,
  shipped_class::{RawRead, read_raw},
};

const COPERNICUS: RawRead = RawRead {
  shipped: true,
  // `\def` reads its parameter text: with none it provides the name (undefined, `\relax`, or the block's own earlier
  // one), else the real `\def` runs, local to the group; a prefix (`\long`, `\global`) goes to whichever runs
  after: r"\let\lx@copernicus@def\def
\def\lx@copernicus@name#1#2#{\if\relax\detokenize{#2}\relax\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi
  {\lx@copernicus@provide#1}{\lx@copernicus@def#1#2}}
\def\lx@copernicus@provide#1#2{\@ifundefined{lx@copernicus@set@\string#1}%
  {\@ifundefined{\expandafter\@gobble\string#1}}\@firstoftwo
  {\gdef#1{#2}\expandafter\global\expandafter\let\csname lx@copernicus@set@\string#1\endcsname\@empty}%
  {\lx@copernicus@def\lx@copernicus@skip{#2}}}
\def\lx@copernicus@nil{nil}
\AtBeginDocument{\ifx\bbl@main@language\lx@copernicus@nil\ifx\captionsenglish\@undefined\else
  \begingroup\let\def\lx@copernicus@name\captionsenglish\endgroup\fi\fi}",
  ..RawRead::new("copernicus", "cls")
};

LoadDefinitions!({
  // (without a copy of the class: copernicus.cls:953, 977, 1212.3100's)
  if !read_raw(&COPERNICUS)? {
    RequirePackage!("array");
    RequirePackage!("tabularx");
  }
});
