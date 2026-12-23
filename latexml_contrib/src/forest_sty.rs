//! forest.sty: the real package runs, so a tree is the TikZ picture of the PDF (surveys' taxonomies 2212.04612,
//! 2301.00234, 2309.07864; 1605.07330's Farey tree; `\forest … \endforest` in 2412.10588 and 2606.20837, prooftrees).
//! Only loaded, it brings its TikZ libraries and environ (1910.06571, 2003.06880, 2012.09112, 2610.20317). Perl has no
//! binding. Repros `graphics-tikz/forest_*`.
use latexml_package::prelude::*;

LoadDefinitions!({
  // `\locbox`: a paper's own forest 1.x has it from etex.sty, which etoolbox loaded then (1606.07046).
  RequirePackage!("elocalloc");
  InputDefinitions!("forest", noltxml => true, extension => Some(Cow::Borrowed("sty")), handleoptions => true);
  // The option `external` sets a tree only in a second TeX run, started by a system call (forest.sty:8541-8606): with
  // `\tikzexternalize` the trees were lost without a message. Switched off, they are drawn in place.
  RawTeX!(r"\csname forest@external@false\endcsname");
});
