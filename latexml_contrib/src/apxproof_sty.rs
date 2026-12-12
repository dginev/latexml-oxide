use latexml_package::prelude::*;

// apxproof.sty — "Automatic proofs in appendix" (Senellart, CTAN).
//
// No Perl LaTeXML binding exists (neither upstream nor ar5iv-bindings),
// so Perl relies on raw-loading apxproof.sty under --includestyles and
// *fails*: apxproof L58 `\ProcessLocalKeyvalOptions*` trips Perl's
// kvoptions handling ("intended for packages only") → the whole
// bibliography is dropped (0 rendered entries). See
// docs/parity/KNOWN_PERL_ERRORS.md.
//
// This binding's single action is to force the raw .sty to load in EVERY
// config (bare, --includestyles, ar5iv), not only under raw-style loading.
// That is required because apxproof, when merely skipped (missing_file in
// bare mode), still leaves a `<?latexml package="apxproof"?>` footprint
// while its biblatex citation wiring never runs — so `\cite`s render
// unlinked and every entry warns `expected:ids Missing Entry`. Forcing the
// raw load runs apxproof's real setup (it internally `\RequirePackage`s
// biblatex, kvoptions, etc.), so proofs keep LaTeXML's usual amsthm
// `ltx_proof` markup and citations resolve against the bibliography.
//
// Rust's kvoptions raw-load handles `\ProcessLocalKeyvalOptions*`, so the
// raw apxproof.sty loads cleanly where Perl aborts — a faithful
// surpass-Perl improvement.
//
// apxproof builds on amsthm's proof rather than replacing it: it keeps the binding as `\axp@oldproof`
// (apxproof.sty:136-137) and its `\def\proof` (:393-417) sends the proof of a `theoremrep` to the appendix file, which
// reads it back as `\begin{axp@oldproof}`, and every other proof to `\axp@oldproof`. amsthm's lock against the class
// and package files (amsthm_sty.rs, OXIDIZED_DESIGN_DIVERGENCES #596) holds only against a copy of its interface (a
// redefinition taking an optional argument with a default first, state.rs `files_lock_holds`), so these parameterless
// wrappers go through and no lift is needed; its `\let\proof\apx@oldamsthmproof` (:46), which puts back a proof defined
// before amsthm, is refused only when that proof was a file's copy (the binding's own, borrowed by theorem.sty's
// binding, goes through). Without the wrappers 2502.18805's 53 proofs stayed in the body instead of the appendix, after their
// restated theorems, where pdflatex prints them. Guards `perfect_kernel_batch67s::apxproof_wraps_the_locked_proof`,
// `perfect_kernel_batch67ps::theorem_then_apxproof_wraps_the_proof`.
//
// The kernel's lock refuses apxproof's `\section` wrapper (apxproof.sty:476-477), so the appendix lost its "Proofs
// for Section N" headings (KNOWN_PERL_ERRORS #1448; issue 1328, 2411.16612): the unlocked binding re-issues it in the
// deferring branch, the only one that defines `\axp@@@section`. Guards `perfect_kernel_batchissue1328`.
LoadDefinitions!({
  InputDefinitions!("apxproof", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  if is_defined("\\axp@@@section") {
    RawTeX!(r"\def\section{\@ifstar\@section\@@section}");
  }
  // Each appendix block is written inside `\begingroup\axp@unactivateeightbit` (apxproof.sty:215-226), whose
  // `\catcode 128..255 = 12` lets pdfTeX write a character's UTF-8 bytes raw (utf8.def:180-188 makes them active). In
  // the native mouth a character above U+00FF is one active token that loop misses, so the write expanded a
  // `\DeclareUnicodeCharacter` (`{}ensuremath`, lost spaces, Errors; issue 1328, 2504.12846, 2410.10627, 2410.10643,
  // 2507.18238): the wrapper makes those OTHER too, in the same group (KNOWN_PERL_ERRORS #1451).
  if is_defined("\\axp@unactivateeightbit") {
    Let!("\\lx@axp@unactivateeightbit", "\\axp@unactivateeightbit");
    DefPrimitive!("\\lx@axp@unactivatewide", {
      if !lookup_bool("PDFTEX_BYTE_MOUTH") && !unicode_engine_profile() {
        for c in chars_above_with_catcode('\u{FF}', Catcode::ACTIVE) {
          assign_catcode(c, Catcode::OTHER, Some(Scope::Local));
        }
      }
    });
    RawTeX!(r"\def\axp@unactivateeightbit{\lx@axp@unactivateeightbit\lx@axp@unactivatewide}");
  }
});
