//! icml2019.sty — paper-bundled ICML 2019 conference style.
//!
//! Perl ships **no** icml2019 binding, and does not read the paper's copy either: its versioned-name fallback
//! (Package.pm:2135-2138, glued suffix `[vV]?[-_.\d]+` :2180) answers `icml2019` with icml.sty.ltxml before the raw
//! file (KNOWN_PERL_ERRORS #684). The bundled icml2019.sty defines the conference machinery AND a long tail of
//! per-paper author-status markers via `\newcommand` (`\icmlInternship`,
//! `\airesident`, `\icmlNiantic`, `\icmlOutsideContribution`, …) each carrying
//! the paper's *specific* institution/notice text, plus the
//! `\toptitlebar`/`\bottomtitlebar` title rules.
//!
//! The shared `icml_support` binding instead *intercepts* the bundled .sty, so
//! none of those paper-specific defs ever run; it then accreted a generic
//! per-marker fallback (`\icmlInternship → "…during an internship"`, etc.) for
//! every marker hit in the corpus — a stopgap its own comments flag, and one
//! that loses each paper's real text and re-breaks on the next unseen marker
//! (`\icmlNiantic`, witness 1906.04409).
//!
//! Beyond Perl (as pdflatex): raw-load the bundled icml2019.sty (`noltxml`) so EVERY
//! paper-specific marker survives verbatim, THEN load `icml_support` to
//! re-apply our surpass-Perl frontmatter overrides (`\icmltitle` → `\title`, a later one a heading,
//! `\icmlaffiliation → ltx:note`, `\icmltitlerunning → ltx:toctitle`, …) on top
//! of the raw layout macros. The raw .sty loads cleanly under our engine
//! (verified: 0 errors, `\icmlNiantic` renders). Witness
//! 1906.04409 (`\icmlNiantic`: RUST 1 → 0).
use crate::prelude::*;

LoadDefinitions!({
  // Raw-load the paper-bundled icml2019.sty (noltxml
  // bypasses this very binding — no recursion — and reads the real file from
  // the document directory). This installs all per-paper `\newcommand` author
  // markers with their genuine institution/notice text.
  InputDefinitions!("icml2019", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // Re-apply our surpass-Perl frontmatter capture on top of the raw layout
  // macros. icml_support's `DefMacro`/`Let` override the raw `\icmltitle`,
  // `\icmlauthorlist`, `\icmladdress`, … with frontmatter-emitting versions;
  // the raw per-paper markers it does NOT name (e.g. `\icmlNiantic`) survive.
  // The copy just read loaded its own algorithm packages, which icml_support's distributed pair would override
  // (`algorithmic`, bailing a paper's algpseudocode: icml_support_sty.rs `load_icml_style`).
  icml_support_sty::load_icml_style()?;
});
