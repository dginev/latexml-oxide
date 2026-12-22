use crate::prelude::*;

/// The active `_`: underscore.sty:12-23, with the literal character inside a `\csname` or a file name
/// (underscore-ltx.sty:38-51, the kernel's first aid since the 2023-11-01 release), whose expansion here leaves
/// `\protect` alone where TeX makes it `\string` (latex.ltx `\set@curr@file`). `\lowercase` turns `~` into `_`.
pub const ACTIVE_UNDERSCORE: &str = r"\begingroup\lccode`\~=`\_\lowercase{\endgroup
\protected\gdef~{\ifincsname\string~\else\ifx\protect\@typeset@protect\ifmmode\sb\else\BreakableUnderscore\fi\else\ifx\protect\@unexpandable@protect\noexpand~\else\protect~\fi\fi\fi}%
\global\let\ActiveUnderscore=~}";

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: underscore.sty.ltxml
  // Don't really need to change \_, but do need to make _ work in text! Perl's `_` is
  // `\ifmmode\sb\else\textunderscore\fi`, which a file name kept as text: `\input{logic_T}` was not found where no
  // first aid replaces it (TeX Live 2022, 2023; KNOWN_PERL_ERRORS #249).
  raw_tex(ACTIVE_UNDERSCORE)?;
  // underscore.sty L38: the public breakable text underscore. Perl's binding
  // omits it, but raw third-party code calls it DIRECTLY — l3doc.cls L694
  // rewrites active `_` into `\BreakableUnderscore` calls, so every
  // l3doc-built manual errored `undefined` (6 TL doc bundles, incl.
  // l3kernel's own). Break behavior is presentation; the glyph is the
  // content.
  DefMacro!("\\BreakableUnderscore", "\\textunderscore");
  // underscore.sty:26-31 `\AtBeginDocument{… \catcode\string`\_\string=\active …}`: registered in the kernel's
  // begin-document hook in load order, so a package loaded later that sets `_` again at the document's start wins, as in
  // pdflatex — mathstyle.sty:233-236 makes it other (12). The binding's `at_begin_document` list (Perl `AtBeginDocument`)
  // ran after every `\AtBeginDocument` and left `_` active, a subscript in text (2507.09194).
  RawTeX!(r"\AtBeginDocument{\catcode`\_\active}");
});
