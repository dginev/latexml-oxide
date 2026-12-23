//! The math parser of latexml-oxide: it turns the token lists of each formula (`ltx:XMath`) into a parse tree,
//! the work of Perl LaTeXML's `LaTeXML::MathParser`.
//!
//! Where Perl uses a Parse::RecDescent grammar, this crate uses a highly ambiguous Marpa grammar and prunes the
//! parses in its semantic rules. [`MathGrammar`] is the grammar, built once and shared; [`MathParser`] parses the
//! formulas of a document with it (`parse_math`).
//!
//! Read next: [MATH_PARSER_AND_ASF.md](https://github.com/dginev/latexml-oxide/blob/main/docs/math/MATH_PARSER_AND_ASF.md) and
//! [OXIDIZED_DESIGN_MATH.md](https://github.com/dginev/latexml-oxide/blob/main/docs/math/OXIDIZED_DESIGN_MATH.md).

// semantics/tree.rs is under active development and carries intentional
// `todo!()` stubs for not-yet-handled XM node kinds. The workspace lint policy
// warns on `todo!()` (denied in CI via -D warnings); scope an allow to this
// in-progress crate so the math parser is not gated on its own WIP. Remove once
// the XMRef/XMArg semantics land.
#![allow(clippy::todo)]

extern crate rustc_hash;

// Crate-wide diagnostic emission macros (`log_math_error!` /
// `log_math_warn!` / `log_math_info!`). Loaded first via #[macro_use]
// so every math_parser module can use them without explicit imports.
// Mirrors latexml_post's diag.rs — emits structured
// `Error:<class>:<object>` lines for harness aggregation.
#[macro_use]
mod diag;

#[macro_use]
mod grammar;
mod asf_traverser;
mod data;
mod parser;
mod pragmatics;
mod semantics;
mod util;

pub use data::{
  clear_differential_evidence, document_walks, get_grammatical_role, read_differential_evidence,
};
pub use parser::{
  MathGrammar, MathParser, formula_reads, reset_conversion_notices, sampled_trees,
  set_asf_second_chance_alternatives_override, set_hybrid_and_node_limit_override,
  set_parse_deadlines_override, text_form, type_expectation_operators,
};
pub use util::{filter_hints, node_to_grammar_lexemes, node_to_grammar_lexemes_from};

/// Print and reset the thread-local Marpa ASF instrumentation
/// counters (codex's `MARPA_ASF_STATS=1` plan from
/// `marpa/docs/ASF_PERFORMANCE_FINDINGS.md`). No-op when the env
/// var is unset.
///
/// Intended to be called once per document conversion from the
/// `latexml_oxide` converter so each `.tex → .html` run emits at
/// most one stats line; aggregation across a corpus is done
/// offline by piping stderr through `grep MARPA_ASF_STATS`.
pub fn report_and_reset_asf_stats() {
  if marpa::asf::asf_stats_enabled()
    && let Some(snapshot) = marpa::asf::snapshot()
  {
    eprintln!("{}", snapshot.as_log_line());
    marpa::asf::reset();
  }
}
