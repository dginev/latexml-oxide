//! tabto.sty (tabto-ltx) — tab to a horizontal position.
//!
//! Perl LaTeXML has NO binding and raw-loads this package. The raw `\tabto`
//! implements positioning via a `$$…$$` display-math measurement hack (it reads
//! `\predisplaysize` inside a one-row `\halign`). Our engine turns that hack into a
//! spurious empty display equation AND breaks the following content onto a new line
//! — so a right-justified `algpseudocodex` `\Comment` (`\tabto{\dimexpr\linewidth-…}`,
//! `\RequirePackage{tabto}` at algpseudocodex.sty L29) stacks BELOW its statement
//! instead of flushing right (witness arXiv 2511.21969 Algorithm 1).
//!
//! LaTeXML has no positional layout model, so we approximate `\tabto` as `\hfill`
//! (fill to the tab stop ≈ push the following content to the right) — the dominant
//! use is exactly the right-justified algorithm comment, which `\hfill` renders as a
//! `float:right` on the same line, matching the pdflatex golden. Surpass over Perl,
//! which raw-loads the `$$` hack and stacks the comment. OXIDIZED_DESIGN #151.
//!
//! The raw hack is tabto.sty L85-120; its empty equation is KNOWN_PERL_ERRORS #108. `\tabto*` and `\tab` are `\hfill`
//! too, and `\CurrentLineWidth`/`\TabPrevPos` exist for algpseudocodex's `\settowidth`/`\dimexpr` reads. A
//! left-directed `\tabto{2cm}` also becomes a right fill, still better than the raw line break and empty equation.
//! (OD #151)
use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Length registers documents read through tabto (algpseudocodex uses both).
  DefRegister!("\\CurrentLineWidth" => Dimension::new(0));
  DefRegister!("\\TabPrevPos" => Dimension::new(0));
  // \tabto{pos} and \tabto*{pos} (the overlap `\tab*` variant) → right-flush.
  DefMacro!("\\tabto OptionalMatch:* {}", "\\hfill");
  // \tab advances to the next tab stop; same approximation.
  DefMacro!("\\tab", "\\hfill");
  DefMacro!("\\NextTabStop", "\\linewidth");
  // Remaining tabto API a document may touch — harmless no-ops / stubs.
  def_macro_noop("\\TabPositions{}")?;
  // tabto.sty:183 `\newcommand\NumTabs[1]`: ONE argument, no star. The former
  // `OptionalMatch:* {}{}` signature swallowed the token after `\NumTabs{5}` —
  // latex-via-exemplos.tex:6690's `\begin{enumerate*}` lost its `\begin`, so
  // the environment never opened and its `\end` errored (2 errors).
  def_macro_noop("\\NumTabs {}")?;
  def_macro_noop("\\TabsBadStop")?;
});
