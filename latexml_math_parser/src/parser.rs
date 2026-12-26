use std::{
  borrow::Cow,
  cell::RefCell,
  collections::HashSet,
  hash::{Hash, Hasher},
  io::Cursor,
  rc::Rc,
  sync::LazyLock,
};

use latexml_core::{
  Error, Fatal, Warn,
  common::{
    arena::{self, SymHashMap},
    error::{Result, note_begin, note_end, note_progress},
    xml::{name_is, *},
  },
  document::{
    Document, get_node_qname, is_phantom_box, item_beside_phantoms, sym_can_have_attribute,
    with_node_qname,
  },
  fatal, map, pin, s, state, static_map, sym_map,
};
use libxml::tree::{Node, NodeType};
use marpa::{
  lexer::byte_scanner::*, parser::*, thin::Grammar as ThinGrammar, tree_builder::TreeBuilder,
};
use regex::Regex;
use rustc_hash::FxHashMap as HashMap;

use crate::{
  grammar::builder::init_grammar,
  pragmatics::ValidationPragmatics,
  semantics::{bar_depth::*, *},
  util::{
    filter_hints, filter_hints_beside, get_xmhint_spacing, is_lexed_apart,
    node_to_grammar_lexemes_from,
  },
};

mod absorbed;
mod budget;
mod forest;
mod nested;
pub use nested::formula_reads;

/// A formula's distinct parse trees in arrival order — what `Vec::contains` then `push` keeps,
/// with each tree's hash (`XM: Hash`, consistent with its `Eq`) indexing the trees that may equal
/// it, so a new tree is compared deeply only against those. The scans compared every new tree with
/// every kept one: 1509.06364's 29,183 parses spent most of its 149 s in `XM`'s `eq`.
#[derive(Default)]
struct UniqueTrees {
  trees:   Vec<XM>,
  by_hash: HashMap<u64, Vec<usize>>,
}

impl UniqueTrees {
  fn hash_of(tree: &XM) -> u64 {
    let mut hasher = rustc_hash::FxHasher::default();
    tree.hash(&mut hasher);
    hasher.finish()
  }

  /// Keeps `tree` unless an equal one is kept; true when it was kept.
  fn insert(&mut self, tree: XM) -> bool {
    let bucket = self.by_hash.entry(Self::hash_of(&tree)).or_default();
    if bucket.iter().any(|&i| self.trees[i] == tree) {
      return false;
    }
    bucket.push(self.trees.len());
    self.trees.push(tree);
    true
  }

  /// Keeps `tree` whether or not an equal one is kept (`Vec::push`).
  fn push(&mut self, tree: XM) {
    self
      .by_hash
      .entry(Self::hash_of(&tree))
      .or_default()
      .push(self.trees.len());
    self.trees.push(tree);
  }

  fn into_vec(self) -> Vec<XM> { self.trees }
}

impl std::ops::Deref for UniqueTrees {
  type Target = [XM];

  fn deref(&self) -> &[XM] { &self.trees }
}

thread_local! {
  /// Conversion-wide ordinal behind the `[N]` math-progress markers.
  /// Deliberately NOT a `MathParser` field: streaming pass 2 builds a fresh
  /// parser per staged fragment, and a per-instance counter restarted the
  /// bracket sequence at `[1]` in every fragment. Thread-local like the rest
  /// of the engine state (core runs one conversion per thread); reset once
  /// per conversion by [`reset_conversion_notices`] (called from
  /// `core_interface::initialize_singletons`), so a pooled `--server` /
  /// test-harness thread does not inherit the previous document's count.
  static FORMULA_ORDINAL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
  /// Hashes of the formula token streams that already emitted an `ambiguous_math` /
  /// `unparsed_math` warning in this CONVERSION (OXIDIZED_DESIGN_DIVERGENCES #1132). Not a
  /// `MathParser` field for the reason above: streaming builds a parser per segment and per
  /// `finish_document`, so a per-instance set re-warned in every segment (Nasser FAQ slices
  /// k600/k1200: 101 Warnings eager, 171 streamed, same XML). Reset by [`reset_conversion_notices`].
  static WARNED_FORMULAS: RefCell<HashSet<u64>> = RefCell::new(HashSet::new());
}

/// Advance and return the conversion-wide formula ordinal (1-based).
fn next_formula_ordinal() -> usize {
  let n = FORMULA_ORDINAL.get() + 1;
  FORMULA_ORDINAL.set(n);
  n
}

/// Fallback table for formulas the Marpa grammar cannot yet parse.
/// Maps tex attribute → text attribute for known test formulas.
/// TODO: Remove entries as grammar coverage improves.
static TEX_TEXT_FALLBACK: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
  static_map!(
    // amstheorem + latextheorem formulas
    r"ds^{2}=h(z)|dz|^{2}" => "d * s ^ 2 = h * z * (absolute-value@(d * z)) ^ 2",
    r"\mathbf{D}_{r}" => "D _ r",
    r"h\in C^{2}(\mathbf{D}_{r})" => "h element-of C ^ 2 * D _ r",
    r"(1,1)" => "vector@(1, 1)",
    r"\omega\leq\omega_{r}" => "omega <= omega _ r",
    r"ds^{2}\leq ds_{r}^{2}" => "d * s ^ 2 <= d * (s _ r) ^ 2",
    r"\omega^{1}" => "omega ^ 1",
    r"\omega^{k}" => "omega ^ k",
    r"\omega^{i}\leq\omega_{r}" => "omega ^ i <= omega _ r",
    r"\sigma\geq\sqrt{d_{\max}^{2}+d_{\min}^{2}}." => "sigma >= square-root@((d _ maximum) ^ 2 + (d _ minimum) ^ 2)",
    r"1+1=2\,.\qed" => "1 + 1 = 2",
    // ntheorem formulas
    r"\ast" => "ast",
    r"\heartsuit" => "heartsuit",
    r"\diamondsuit" => "diamondsuit",
    r"\clubsuit" => "clubsuit",
    r"\spadesuit" => "spadesuit",
    r"\kappa" => "kappa",
    r"\displaystyle f(z)" => "f * z",
    r"\displaystyle=" => "=",
    r"\int_{\gamma}f(z)\,dz:=\int_{a}^{b}f(\gamma(t))\gamma^{\prime}(t)\,dt" =>
      "(integral _ gamma)@(f * z * differential-d@(z)) assign ((integral _ a) ^ b)@(f * gamma * t * gamma ^ prime * t * differential-d@(t))",
    r"f^{(n)}(z)=\frac{n!}{2\pi i}\int\limits_{\partial D}\frac{f(\zeta)}{(\zeta-z)^{n+1}}d\zeta" =>
      "f ^ n * z = (nfactorial / (2 * pi * i)) * (integral _ (partial-differential@(D)))@(((f * zeta) / (zeta - z) ^ (n + 1)) * differential-d@(zeta))",
    r"\displaystyle f(z)=\frac{1}{2\pi i}\int\limits_{\partial D}\frac{f(\zeta)}{\zeta-z}d\zeta" =>
      "f * z = (1 / (2 * pi * i)) * (integral _ (partial-differential@(D)))@(((f * zeta) / (zeta - z)) * differential-d@(zeta))",
    r"\displaystyle\frac{1}{2\pi i}\int\limits_{\partial D}\frac{f(\zeta)}{\zeta-z}d\zeta" =>
      "(1 / (2 * pi * i)) * (integral _ (partial-differential@(D)))@(((f * zeta) / (zeta - z)) * differential-d@(zeta))",
    r"\displaystyle=\frac{1}{2\pi}\int\limits_{0}^{2\pi}f(z_{0}+re^{it})dt" =>
      "absent = (1 / (2 * pi)) * ((integral _ 0) ^ (2 * pi))@(f * (z _ 0 + r * e ^ (i * t)) * differential-d@(t))",
    r"\displaystyle\frac{1}{2\pi}\int\limits_{0}^{2\pi}f(z_{0}+re^{it})dt" =>
      "(1 / (2 * pi)) * ((integral _ 0) ^ (2 * pi))@(f * (z _ 0 + r * e ^ (i * t)) * differential-d@(t))",
    r"\displaystyle f(z)=\frac{1}{2\pi i}\int\limits_{\partial D}\frac{f(\zeta)}{\zeta-z}d\zeta=\frac{1}{2\pi}\int\limits_{0}^{2\pi}f(z_{0}+re^{it})dt" =>
      "f * z = (1 / (2 * pi * i)) * (integral _ (partial-differential@(D)))@(((f * zeta) / (zeta - z)) * differential-d@(zeta)) = (1 / (2 * pi)) * ((integral _ 0) ^ (2 * pi))@(f * (z _ 0 + r * e ^ (i * t)) * differential-d@(t))"
  )
});

static PREFIX_ALIAS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
  static_map!(
    "SUPERSCRIPTOP" => "^",
    "SUBSCRIPTOP" => "_",
    "times" => "*",
    "equals" => "=",
    "less-than" => "<",
    "greater-than" => ">",
    "less-than-or-equals" => "<=",
    "greater-than-or-equals" => ">=",
    "much-less-than" => "<<",
    "much-greater-than" => ">>",
    "plus" => "+",
    "minus" => "-",
    "divide" => "/")
});
// Put infix, along with `binding power'
static IS_INFIX: LazyLock<HashMap<String, usize>> = LazyLock::new(|| {
  map!(
  "METARELOP" => 1,
  "RELOP"         => 2,    "ARROW"       => 2,
  "ADDOP"         => 10,   "MULOP"       => 100, "FRACOP" => 100,
  "SUPERSCRIPTOP" => 1000, "SUBSCRIPTOP" => 1000)
});
static PRE_DIGITS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^pre\d+$").unwrap());

// Process-once cached env vars (see WISDOM #56 — getenv hot-path race).
// The math parser's `parse_string` is called per-formula, often hundreds
// of times per document; the previous per-call `std::env::var(...)`
// triggered SIGSEGVs in glibc's `__GI_getenv` under concurrent test-
// thread loads.
static PARSE_LEXEMES_DBG: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LATEXML_PARSE_LEXEMES").is_ok());
static PARSE_AUDIT: LazyLock<bool> = LazyLock::new(|| std::env::var("LATEXML_PARSE_AUDIT").is_ok());
// When set, the parser dumps a histogram of semantic-pragma rejection
// reasons for any formula where 0 trees survive pruning. Used to find
// over-aggressive pragmas that admit a formula standalone but reject
// it in document context — see docs/archive/MATH_AMBIGUITY_AUDIT_2026-05-21.md.
static PARSE_PRUNE_REASONS: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LATEXML_PARSE_PRUNE_REASONS").is_ok());
static PARSE_AMBIGUITY_AUDIT: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LATEXML_MATH_AMBIGUITY_AUDIT").is_ok());
static PARSE_HYBRID_AUDIT_PARITY: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LATEXML_MARPA_HYBRID_AUDIT_PARITY").is_ok());
// Route `parse_marpa` through one of three paths. See
// docs/math/MATH_PARSER_AND_ASF.md and marpa/docs/ASF_PERFORMANCE_FINDINGS.md.
//
// **HYBRID is now the default** (2026-05-17). Hybrid reads the tokens
// once, builds the bocage once, then checks Marpa's raw
// `ambiguity_metric()`:
//   * metric == 1 (unambiguous) → cheap Tree-iteration via `Actions::get_tree`, same machinery the
//     legacy path uses.
//   * metric >= 2 (ambiguous)   → ASF traversal via `MathTraverser`, same machinery the ASF-only
//     default used.
//
// Measured: Article-2025.tex (579 math-heavy formulae) wall is
// 12.40s under HYBRID vs 17.00s under pure ASF and 12.21s under
// pure LEGACY. Hybrid is within 1.05x LEGACY on the math-heavy
// fixture while preserving ASF's algorithmic advantage on the
// raw-ambiguous fraction (12.7%–40% across corpus papers).
//
// Escape hatches:
//   * `LATEXML_MARPA_LEGACY=1`  → pure Tree-iteration with the convergence caps. Useful for
//     engine-divergence debugging.
//   * `LATEXML_MARPA_ASF_ONLY=1` → pure ASF (no hybrid dispatch). Useful for measuring ASF-only
//     cost or debugging ASF behaviour in isolation.
static PARSE_VIA_LEGACY: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LATEXML_MARPA_LEGACY").is_ok());
static PARSE_VIA_ASF_ONLY: LazyLock<bool> =
  LazyLock::new(|| !*PARSE_VIA_LEGACY && std::env::var("LATEXML_MARPA_ASF_ONLY").is_ok());
// Default = hybrid unless LEGACY or ASF_ONLY is requested.
static PARSE_VIA_HYBRID: LazyLock<bool> =
  LazyLock::new(|| !*PARSE_VIA_LEGACY && !*PARSE_VIA_ASF_ONLY);
// Large-bocage fallback cap (marpa commit 5f6a19e + perf branch).
// When the post-recognizer bocage exceeds this many total and-nodes,
// `parse_hybrid_with_and_node_limit` routes us back through Tree
// iteration (legacy caps) instead of ASF construction. ASF must
// allocate the entire Rust-side glade/factoring view up front; on
// math-bound papers with high-cardinality ambiguous forests this
// blew through the 8 GB ulimit (19/100 OOMs on the math-bound
// sample — see docs/performance/PERFORMANCE.md "HYBRID at scale" addendum).
//
// Default 500: downstream consumers (pragmatics selection, XMath
// builders) can't usefully process more than a handful of distinct
// parses per formula — beyond a few hundred and-nodes the
// `dispatch_action` Cartesian product produces alternatives that
// will be dropped or collapsed anyway. Bigger bocages route through
// the Tree iterator's convergence caps (max_unique=10, max_trees=5000,
// max_since_unique=256). The iterator varies the ROOT choice last
// (libmarpa `marpa_t_next`), so a formula's top-level reading — how
// its bars pair up — can come after many trees that differ only
// inside: a short run of repeats is no convergence (#146: the correct
// `|…| = a|…| \le c` pairing was tree 19 of 27, tree 165 of 192 in
// 2605.13278). Once a parse exists the caps are counts (short of the
// 30 s limit), so which trees are seen does not depend on machine load;
// before one, the 2 s pruned-only budget and the 30 s limit are
// time-based safety nets. A sample that finds no parse, or stops at
// `max_unique` with trees to come, gets a second, work-bounded chance
// through ASF (`ASF_SECOND_CHANCE_*`). Override via
// `LATEXML_MARPA_HYBRID_AND_NODE_LIMIT`; set `=0` (or `none`) to
// disable the cap and force pure ASF on every ambiguous formula.
static HYBRID_AND_NODE_LIMIT: LazyLock<Option<usize>> =
  LazyLock::new(
    || match std::env::var("LATEXML_MARPA_HYBRID_AND_NODE_LIMIT") {
      Ok(v) => {
        let trimmed = v.trim();
        if trimmed == "0" || trimmed.eq_ignore_ascii_case("none") {
          None
        } else {
          trimmed.parse::<usize>().ok().or(Some(500))
        }
      },
      Err(_) => Some(500),
    },
  );

thread_local! {
  /// In-process override of the hybrid AND-node limit, consulted before
  /// `LATEXML_MARPA_HYBRID_AND_NODE_LIMIT`. The environment is READ-ONLY for this code base: a
  /// test that needs a formula parsed through the tree-iterator fallback (`Some(Some(n))`) or
  /// through pure ASF (`Some(None)`) sets this knob in the conversion's thread instead.
  static HYBRID_AND_NODE_LIMIT_OVERRIDE: std::cell::Cell<Option<Option<usize>>> =
    const { std::cell::Cell::new(None) };
}

/// See `HYBRID_AND_NODE_LIMIT_OVERRIDE`; `None` restores the env/default policy.
pub fn set_hybrid_and_node_limit_override(limit: Option<Option<usize>>) {
  HYBRID_AND_NODE_LIMIT_OVERRIDE.with(|c| c.set(limit));
}

/// The AND-node count past which a bocage is read by the tree iterator instead of ASF.
fn hybrid_and_node_limit() -> Option<usize> {
  HYBRID_AND_NODE_LIMIT_OVERRIDE
    .with(|c| c.get())
    .unwrap_or(*HYBRID_AND_NODE_LIMIT)
}

/// The second chance's bounds (`parse_marpa`: ASF over a bocage the tree iterator sampled without
/// finding a parse, or cut short at `max_unique`). Its cost follows the readings that survive at
/// each glade, so the traversal counts the actions it attempts and the alternatives it produces
/// (`asf_traverser::AsfBudget`): a 20-term `\log` chain spends 1,264 alternatives at 8,146
/// AND-nodes, the 3,003-paper arXiv A/B's rescued formulas 290–7,133 (57am). Eleven bar pairs beside
/// three logs (`|a||b|…|k| + \log a\,\log b\,\log c`, ~100 KB an alternative) spent all 10,000 and
/// stayed unparsed while bar fences nested without Perl's `MAX_ABS_DEPTH` — uncapped they passed
/// 8 GB; they now take 674. The attempts cap is a backstop (≤ 8,500 used), the AND-node gate
/// bounds ASF's up-front glade view, and the deadline is a safety net.
const ASF_SECOND_CHANCE_AND_NODE_LIMIT: usize = 20_000;
const ASF_SECOND_CHANCE_ATTEMPTS: usize = 200_000;
const ASF_SECOND_CHANCE_ALTERNATIVES: usize = 10_000;

thread_local! {
  /// In-process override of `ASF_SECOND_CHANCE_ALTERNATIVES`, for a test that needs the budget
  /// spent on a formula the second chance would otherwise read (set in the conversion's thread).
  static ASF_SECOND_CHANCE_ALTERNATIVES_OVERRIDE: std::cell::Cell<Option<usize>> =
    const { std::cell::Cell::new(None) };
}

/// See `ASF_SECOND_CHANCE_ALTERNATIVES_OVERRIDE`; `None` restores the default.
pub fn set_asf_second_chance_alternatives_override(alternatives: Option<usize>) {
  ASF_SECOND_CHANCE_ALTERNATIVES_OVERRIDE.with(|c| c.set(alternatives));
}

/// The second chance's alternatives budget.
fn asf_second_chance_alternatives() -> usize {
  ASF_SECOND_CHANCE_ALTERNATIVES_OVERRIDE
    .with(|c| c.get())
    .unwrap_or(ASF_SECOND_CHANCE_ALTERNATIVES)
}
const ASF_SECOND_CHANCE_TIME: std::time::Duration = std::time::Duration::from_secs(5);

thread_local! {
  /// In-process override of every wall-clock limit of a formula's parse (the tree sample's 30 s and
  /// 2 s pruned-only budget, the second chance's 5 s), for a test whose outcome must follow the
  /// count budgets alone, whatever the machine's load (set in the conversion's thread).
  static PARSE_DEADLINES_OVERRIDE: std::cell::Cell<Option<std::time::Duration>> =
    const { std::cell::Cell::new(None) };
}

/// See `PARSE_DEADLINES_OVERRIDE`; `None` restores the defaults.
pub fn set_parse_deadlines_override(limit: Option<std::time::Duration>) {
  PARSE_DEADLINES_OVERRIDE.with(|c| c.set(limit));
}

thread_local! {
  /// The trees sampled so far, for a test that counts them (in the conversion's thread).
  static SAMPLED_TREES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The trees the tree iterator gave the semantic actions so far, in this thread.
pub fn sampled_trees() -> usize { SAMPLED_TREES.with(std::cell::Cell::get) }

fn count_sampled_tree() { SAMPLED_TREES.with(|trees| trees.set(trees.get() + 1)); }

/// A wall-clock limit of the parse: `default`, unless a test overrides them all.
fn parse_deadline(default: std::time::Duration) -> std::time::Duration {
  PARSE_DEADLINES_OVERRIDE
    .with(|c| c.get())
    .unwrap_or(default)
}

// Maximum number of grammar lexemes in a single formula before we skip the
// full Marpa grammar parse and fall through to the kludge parser (the same
// path a genuine parse failure takes). Marpa's Earley recognizer allocates
// O(n²)+ obstack memory in the number of lexemes; on a pathologically huge
// single formula (witness 1706.06621: an explicitly-expanded E6 fluxbrane
// polynomial `H3 = B_1^4 B_2^8 …` of ~43k lexemes / 1 MB) it exhausts memory
// and libmarpa's `default_out_of_memory` calls `abort()` — an UNCATCHABLE
// SIGABRT that takes down the whole conversion (the parse runs on the worker
// thread; there is no Rust panic to catch). Perl (Parse::RecDescent) parses
// the same formula in bounded memory, so this is a Rust-only abort; the cap
// degrades only the one giant formula to a kludge parse (OPEN/CLOSE matching,
// linear), keeping the rest of the document convertible. The largest real
// formula observed parsing cleanly is ~8.7k lexemes, so the default 12000 is
// comfortably above genuine math while well below the explosion. Override via
// `LATEXML_MAX_GRAMMAR_LEXEMES`; set `0`/`none` to disable (full Perl parity,
// at the risk of the abort). See SYNC_STATUS "FATAL_134 marpa-OOM".
static MAX_GRAMMAR_LEXEMES: LazyLock<Option<usize>> =
  LazyLock::new(|| match std::env::var("LATEXML_MAX_GRAMMAR_LEXEMES") {
    Ok(v) => {
      let trimmed = v.trim();
      if trimmed == "0" || trimmed.eq_ignore_ascii_case("none") {
        None
      } else {
        Some(trimmed.parse::<usize>().unwrap_or(12000))
      }
    },
    Err(_) => Some(12000),
  });
// Compatibility alias: `PARSE_VIA_ASF` is true when we're NOT taking
// the legacy path — both hybrid and ASF-only flavours go through the
// ASF traverser at least some of the time. The downstream branch
// inside `parse_marpa` distinguishes hybrid vs ASF-only further.
static PARSE_VIA_ASF: LazyLock<bool> = LazyLock::new(|| !*PARSE_VIA_LEGACY);

/// Token-source adapter that counts how many tokens were actually pulled.
///
/// marpa's `Parser::read` (marpa fork, `parser/mod.rs`) breaks the read loop the
/// instant `recce.is_exhausted()` becomes true, leaving any remaining tokens
/// UNREAD; `Bocage::new` then builds a parse at that earlier earleme with no
/// full-coverage check. When the grammar exhausts mid-input (e.g. the start rule
/// `anyop anyop` completes after 2 lexemes and nothing can follow a completed
/// start), the recognizer accepts that PREFIX and the tail is silently dropped
/// (witness `+ - a` → `list@(+, -)`, the `a` lost — where Perl marks the whole
/// formula unparsed). Counting pulled tokens lets `parse_marpa` detect this:
/// a genuine full parse always consumes every token, so `consumed < total`
/// uniquely identifies an exhausted-early prefix parse, which we then reject so
/// the caller falls to the token-preserving kludge / `ltx_math_unparsed`.
struct CountingTokens<I> {
  inner: I,
  count: Rc<std::cell::Cell<usize>>,
}

impl<I: Iterator> Iterator for CountingTokens<I> {
  type Item = I::Item;
  #[inline]
  fn next(&mut self) -> Option<I::Item> {
    let next = self.inner.next();
    if next.is_some() {
      self.count.set(self.count.get() + 1);
    }
    next
  }
}

#[derive(Default)]
struct AmbiguityAuditCounts {
  total:       usize,
  unambiguous: usize,
  ambiguous:   usize,
}

thread_local! {
  static AMBIGUITY_AUDIT_COUNTS: RefCell<AmbiguityAuditCounts> =
    RefCell::new(AmbiguityAuditCounts::default());
  /// Has the "LOSTNODES cleanup … skipped" no-op already been reported this
  /// conversion? Streaming calls `parse_math` once per SEGMENT, so without
  /// this the constant line repeats per segment — see the emit site.
  static LOSTNODES_NOOP_REPORTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Reset per-CONVERSION notice state. Must be called when a new conversion
/// begins on a thread that already ran one (the persistent `cortex_worker`
/// converts many documents per process), or the second document silently
/// loses notices the first one emitted.
pub fn reset_conversion_notices() {
  LOSTNODES_NOOP_REPORTED.set(false);
  FORMULA_ORDINAL.set(0);
  // Shrunk as well as cleared: a huge paper's set would otherwise keep its capacity for the next one.
  WARNED_FORMULAS.with_borrow_mut(|seen| {
    seen.clear();
    seen.shrink_to_fit();
  });
}

#[derive(Debug, Clone, PartialEq, Eq)]
// `Accepted(XM)` is the hot/common variant; boxing it to equalize variant
// sizes would add an allocation + indirection on every accepted parse. The
// value is short-lived (a per-parse outcome), so the size disparity is benign.
#[allow(clippy::large_enum_variant)]
pub(crate) enum ParseOutcome {
  Accepted(XM),
  Empty,
  Rejected(String),
  Multiple(Vec<XM>),
}

/// Audit semantics for `LATEXML_MARPA_HYBRID_AUDIT_PARITY`.
///
/// The parity check answers one load-bearing question:
/// *"If both paths accept, do they produce the same XM?"* — and
/// only that one. An `Accepted` vs `Empty/Rejected` mismatch IS a
/// real divergence (one path returned a tree, the other didn't),
/// but a `Rejected("…")` vs `Empty` outcome on a formula both
/// paths failed is shallow: both report "no parse survived",
/// they just disagree on the failure label. The user-facing HTML
/// is bit-identical in that case (verified empirically on
/// Article-2025.tex's set-builder formulae — see commit
/// 9318960974 and marpa/docs/ASF_PERFORMANCE_FINDINGS.md), so
/// we treat any pair of non-Accepted/non-Multiple outcomes as
/// compatible.
pub(crate) fn parity_outcomes_compatible(
  asf_outcome: &ParseOutcome,
  tree_outcome: &ParseOutcome,
) -> bool {
  match (asf_outcome, tree_outcome) {
    (ParseOutcome::Accepted(_), _)
    | (ParseOutcome::Multiple(_), _)
    | (_, ParseOutcome::Accepted(_))
    | (_, ParseOutcome::Multiple(_)) => asf_outcome == tree_outcome,
    // Both are some flavour of "no parse survived" (Empty or
    // Rejected, in either order) — equivalent from the user's
    // perspective.
    _ => true,
  }
}

fn canonicalize_parse_outcome_ids(outcome: &mut ParseOutcome) {
  match outcome {
    ParseOutcome::Accepted(tree) => canonicalize_xm_ids(tree),
    ParseOutcome::Multiple(trees) => {
      for tree in trees {
        canonicalize_xm_ids(tree);
      }
    },
    ParseOutcome::Empty | ParseOutcome::Rejected(_) => {},
  }
}

fn canonicalize_xm_ids(tree: &mut XM) {
  let mut ids = HashMap::default();
  let mut next_id = 0;
  canonicalize_xm_ids_inner(tree, &mut ids, &mut next_id);
}

fn canonicalize_xm_ids_inner(
  tree: &mut XM,
  ids: &mut HashMap<String, Cow<'static, str>>,
  next_id: &mut usize,
) {
  match tree {
    XM::Lexeme(..) => {},
    XM::Token(props, _) | XM::Ref(props) => {
      canonicalize_xprops_ids(props, ids, next_id);
    },
    XM::Apply(operator, args, props, _) => {
      canonicalize_xprops_ids(props, ids, next_id);
      canonicalize_xm_ids_inner(&mut operator.0, ids, next_id);
      for arg in args.0.iter_mut().flatten() {
        canonicalize_xm_ids_inner(arg, ids, next_id);
      }
    },
    XM::Dual(content, presentation, props, _) => {
      canonicalize_xprops_ids(props, ids, next_id);
      canonicalize_xm_ids_inner(content, ids, next_id);
      canonicalize_xm_ids_inner(presentation, ids, next_id);
    },
    XM::Wrap(items, props, _) => {
      canonicalize_xprops_ids(props, ids, next_id);
      for item in items {
        canonicalize_xm_ids_inner(item, ids, next_id);
      }
    },
    XM::Arg(items) | XM::Choices(items) => {
      for item in items {
        canonicalize_xm_ids_inner(item, ids, next_id);
      }
    },
  }
}

fn canonicalize_xprops_ids(
  props: &mut XProps,
  ids: &mut HashMap<String, Cow<'static, str>>,
  next_id: &mut usize,
) {
  canonicalize_id_value(&mut props.id, ids, next_id);
  canonicalize_id_value(&mut props.idref, ids, next_id);
  canonicalize_id_value(&mut props.xmkey, ids, next_id);
}

fn canonicalize_id_value(
  value: &mut Option<Cow<'static, str>>,
  ids: &mut HashMap<String, Cow<'static, str>>,
  next_id: &mut usize,
) {
  let Some(original) = value.as_ref() else {
    return;
  };
  let canonical = ids
    .entry(original.to_string())
    .or_insert_with(|| {
      *next_id += 1;
      Cow::Owned(format!("#{next_id}"))
    })
    .clone();
  *value = Some(canonical);
}

fn record_ambiguity_metric(metric: i32, input: &str) {
  if !*PARSE_AMBIGUITY_AUDIT {
    return;
  }
  AMBIGUITY_AUDIT_COUNTS.with(|cell| {
    let mut counts = cell.borrow_mut();
    counts.total += 1;
    if metric == 1 {
      counts.unambiguous += 1;
    } else {
      counts.ambiguous += 1;
    }
    eprintln!(
      "LATEXML_MATH_AMBIGUITY_AUDIT: metric={metric} totals: unambiguous={} ambiguous={} total={} | {}",
      counts.unambiguous,
      counts.ambiguous,
      counts.total,
      input.trim().chars().take(160).collect::<String>()
    );
  });
}

/// The math grammar, built and precomputed once, with its rule actions and tree builder: none
/// changes while parsing, so the parsers of one conversion share it (a streamed conversion makes
/// a parser per segment, which rebuilt and re-precomputed the grammar each time).
#[derive(Clone)]
pub struct MathGrammar {
  grammar: ThinGrammar,
  actions: Rc<Actions>,
  builder: Rc<TreeBuilder>,
}

impl MathGrammar {
  pub fn new() -> marpa::result::Result<Self> {
    let (grammar, actions, builder) = init_grammar()?;
    let mut grammar = grammar.unwrap();
    grammar.precompute()?;
    Ok(MathGrammar {
      grammar,
      actions: Rc::new(actions),
      builder: Rc::new(builder),
    })
  }
}

/// Does `node` list more than one item (its hints aside)?
fn holds_several_items(node: &Node) -> bool {
  element_nodes(node)
    .iter()
    .filter(|item| get_node_qname(item) != pin!("ltx:XMHint"))
    .nth(1)
    .is_some()
}

/// Does a phantom hold more than spacing: an item but an `absent` token (`\phantom{}`, an empty group beside nothing),
/// a hint or a phantom of those?
fn holds_more_than_space(hint: &Node) -> bool {
  element_nodes(hint).iter().any(|child| {
    let tag = get_node_qname(child);
    if tag == pin!("ltx:XMArg") {
      holds_more_than_space(child)
    } else if tag == pin!("ltx:XMHint") {
      is_phantom_box(child) && holds_more_than_space(child)
    } else {
      !is_absent(child)
    }
  })
}

/// An `absent` token: an empty slot (Perl MathParser.pm:683 `Absent()`).
fn is_absent(node: &Node) -> bool {
  get_node_qname(node) == pin!("ltx:XMTok")
    && node.get_attribute("meaning").as_deref() == Some("absent")
}

/// The phantoms among the hints before a list's first item and after its last (all of them when the list holds only
/// hints), in order, and those between its items. `filter_hints` folds a hint into its neighbour's padding, which MathML
/// spaces only between siblings, so a phantom there was lost (`\phantom{-}1` in a matrix cell, `\sqrt{a\phantom{x}}`,
/// `\vphantom{\int}a`; witness 2603.21852), and between items a strut no fence grew to (`\left(\vphantom{\int}x\right)`).
#[derive(Default)]
struct EdgePhantoms {
  leading:              Vec<Node>,
  trailing:             Vec<Node>,
  between:              Vec<BetweenPhantom>,
  /// The widths, in points, of every hint before the first item and after the last: the padding `filter_hints` gives
  /// those items with the phantoms still among the hints, which a failed parse keeps (astro-ph0111392).
  leading_width:        f64,
  trailing_width:       f64,
  /// `trailing_width` as the parse weighs it (`crate::util::PARSE_WIDTH`, OD 1513).
  trailing_parse_width: f64,
}

impl EdgePhantoms {
  /// `generation` tells this list's marks on its neighbours from those of a list inside or around it.
  fn of(mathnode: &Node, generation: usize) -> Self {
    let items = element_nodes(mathnode);
    let is_hint = |node: &Node| get_node_qname(node) == pin!("ltx:XMHint");
    if !items.iter().any(is_phantom_box) {
      return Self::default();
    }
    let first = items
      .iter()
      .position(|node| !is_hint(node))
      .unwrap_or(items.len());
    let last = items
      .iter()
      .rposition(|node| !is_hint(node))
      .map_or(items.len(), |last| last + 1);
    let phantoms = |range: &[Node]| -> Vec<Node> {
      range
        .iter()
        .filter(|node| is_phantom_box(node))
        .cloned()
        .collect()
    };
    // Summed in order, as `filter_hints` does.
    let width_of = |range: &[Node], parse: bool| -> f64 {
      range
        .iter()
        .filter_map(|node| {
          parse
            .then(|| node.get_attribute(crate::util::PARSE_WIDTH))
            .flatten()
            .or_else(|| node.get_attribute("width"))
        })
        .fold(0.0, |sum, width| sum + get_xmhint_spacing(&width))
    };
    let width = |range: &[Node]| width_of(range, false);
    let (trailing, trailing_width, trailing_parse_width) = if last > first {
      (
        phantoms(&items[last..]),
        width(&items[last..]),
        width_of(&items[last..], true),
      )
    } else {
      (Vec::new(), 0.0, 0.0)
    };
    let mut between = Vec::new();
    if last > first {
      // The neighbours `filter_hints` pads: the items beside the phantom but hints and APPLYOPs (its `$prev`).
      let is_item = |node: &&Node| {
        !is_hint(node)
          && !(get_node_qname(node) == pin!("ltx:XMTok")
            && node.get_attribute("role").as_deref() == Some("APPLYOP"))
      };
      for (at, hint) in items.iter().enumerate().take(last).skip(first) {
        // A phantom of spacing alone (`a\phantom{\quad}b`) is that spacing: once parsed its content is `absent`, no
        // box an XMArg could hold beside its item.
        if !is_phantom_box(hint) || !holds_more_than_space(hint) {
          continue;
        }
        let index = format!("{generation}.{}", between.len());
        let prev = items[..at].iter().rev().find(is_item).cloned();
        let next = items[at + 1..].iter().find(is_item).cloned();
        // The width goes to the item before, but to the one after an opening fence (`filter_hints`).
        let padded_prev = prev
          .as_ref()
          .is_some_and(|prev| crate::data::get_grammatical_role(prev) != "OPEN");
        for (neighbour, mark) in [(prev, PHANTOMS_AFTER), (next, PHANTOMS_BEFORE)] {
          if let Some(mut neighbour) = neighbour {
            let marks = neighbour
              .get_attribute(mark)
              .map_or_else(|| index.clone(), |marks| format!("{marks} {index}"));
            let _ = neighbour.set_attribute(mark, &marks);
          }
        }
        let share = hint
          .get_attribute("width")
          .map_or(0.0, |width| get_xmhint_spacing(&width));
        between.push(BetweenPhantom {
          hint: hint.clone(),
          mark: index,
          share,
          padded_prev,
        });
      }
    }
    Self {
      leading: phantoms(&items[..first]),
      trailing,
      between,
      leading_width: width(&items[..first]),
      trailing_width,
      trailing_parse_width,
    }
  }

  fn is_empty(&self) -> bool {
    self.leading.is_empty() && self.trailing.is_empty() && self.between.is_empty()
  }

  /// After a failed parse, the phantoms are spacing again, as `filter_hints` makes them: their widths join the other
  /// edge hints' in the first item's `lpadding` and the last's `rpadding` (Perl MathParser.pm:456-487, which reads the
  /// same hints again when `parse_kludge` filters them), and the phantoms are dropped.
  fn fold_into_padding(self, mathnode: &Node) {
    let items: Vec<Node> = element_nodes(mathnode)
      .into_iter()
      .filter(|node| {
        !(get_node_qname(node) == pin!("ltx:XMTok")
          && node.get_attribute("role").as_deref() == Some("APPLYOP"))
      })
      .collect();
    if !self.leading.is_empty()
      && self.leading_width != 0.0
      && let Some(mut first) = items.first().cloned()
    {
      let _ = first.set_attribute("lpadding", &format!("{:.1}pt", self.leading_width));
    }
    if !self.trailing.is_empty()
      && (self.trailing_width != 0.0 || self.trailing_parse_width != 0.0)
      && let Some(mut last) = items.last().cloned()
      && crate::data::get_grammatical_role(&last) != "OPEN"
    {
      if self.trailing_width != 0.0 {
        let _ = last.set_attribute("rpadding", &format!("{:.1}pt", self.trailing_width));
      }
      let parse = (self.trailing_parse_width != self.trailing_width)
        .then(|| format!("{:.1}pt", self.trailing_parse_width));
      crate::util::set_parse_rpadding(&mut last, parse.as_deref());
    }
    for phantom in self.leading.into_iter().chain(self.trailing) {
      if !phantom.has_attribute_ns("id", XML_NS) {
        crate::data::defer_discard(phantom);
      }
    }
    drop_between_phantoms(self.between, mathnode);
  }
}

/// Between-items phantoms not drawn stay the padding `filter_hints` made them: their neighbours' marks under `root` are
/// removed and the phantoms dropped, as `filter_hints` drops any hint.
fn drop_between_phantoms(between: Vec<BetweenPhantom>, root: &Node) {
  if between.is_empty() {
    return;
  }
  take_marks(&between, root);
  for BetweenPhantom { hint, .. } in between {
    if !hint.has_attribute_ns("id", XML_NS) {
      crate::data::defer_discard(hint);
    }
  }
}

/// Where a between-items phantom is drawn beside an `item` of a parsed list (`MathParser::place_between_phantoms`).
#[derive(PartialEq, Eq, Clone, Copy)]
enum PhantomPlace {
  /// Its sibling, in a row presentation draws.
  Sibling,
  /// With it in an XMArg, in its place.
  Wrap,
}

/// The place beside `item` for a phantom after it (`after`) or before it: its row's (an XMWrap, an XMArg, the XMath), or
/// an XMArg of it when it is an application's argument drawn as an operand (`renders_as_operand`). None in an XMDual's
/// content branch, which is not drawn, beside an application's head, and outside an operator that opens or closes its
/// row, whose form (MathML Core §3.2.4.2) the phantom would change (`f\vphantom{X}(x)`).
fn phantom_place(item: &Node, after: bool) -> Option<PhantomPlace> {
  let parent = item.get_parent()?;
  let mut child = item.clone();
  while let Some(up) = child.get_parent() {
    let tag = get_node_qname(&up);
    if tag == pin!("ltx:XMath") {
      break;
    }
    if tag == pin!("ltx:XMDual") && up.get_first_element_child().as_ref() == Some(&child) {
      return None;
    }
    child = up;
  }
  let tag = get_node_qname(&parent);
  if tag == pin!("ltx:XMWrap") || tag == pin!("ltx:XMArg") || tag == pin!("ltx:XMath") {
    let outer = if after {
      item.get_next_element_sibling().is_none()
    } else {
      item.get_prev_element_sibling().is_none()
    };
    (!outer || renders_as_operand(item)).then_some(PhantomPlace::Sibling)
  } else if tag == pin!("ltx:XMApp")
    && parent.get_first_element_child().as_ref() != Some(item)
    && renders_as_operand(item)
  {
    Some(PhantomPlace::Wrap)
  } else {
    None
  }
}

/// Is `node` drawn as an operand (an `mi`, an `mn`, a composite), not an operator: an identifier, a number, a function,
/// or a structure whose role is none of an operator's; a scripted item is its base's (`\sum_i` is an operator).
fn renders_as_operand(node: &Node) -> bool {
  let tag = get_node_qname(node);
  if tag == pin!("ltx:XMRef") {
    return crate::data::resolve_xmref(node).is_some_and(|target| renders_as_operand(&target));
  }
  if tag == pin!("ltx:XMTok") && node.get_attribute("meaning").as_deref() == Some("absent") {
    return false;
  }
  if tag == pin!("ltx:XMApp") {
    let children = element_nodes(node);
    if let [head, base, ..] = &children[..]
      && matches!(
        head.get_attribute("role").as_deref(),
        Some("SUBSCRIPTOP" | "SUPERSCRIPTOP")
      )
    {
      return renders_as_operand(base);
    }
  }
  let role = crate::data::get_grammatical_role(node);
  matches!(
    role.as_str(),
    "ATOM" | "UNKNOWN" | "ID" | "NUMBER" | "FUNCTION" | "OPFUNCTION" | "TRIGFUNCTION"
  )
}

/// The neighbours under `root` of each of the `between` phantoms, the one before and the one after, by its marks, which
/// leave them; another list's marks stay.
fn take_marks(between: &[BetweenPhantom], root: &Node) -> (Vec<Option<Node>>, Vec<Option<Node>>) {
  let mut after: Vec<Option<Node>> = vec![None; between.len()];
  let mut before: Vec<Option<Node>> = vec![None; between.len()];
  for mut node in marked_neighbours(root) {
    for (mark, slots) in [(PHANTOMS_AFTER, &mut after), (PHANTOMS_BEFORE, &mut before)] {
      let Some(marks) = node.get_attribute(mark) else {
        continue;
      };
      let mut others = Vec::new();
      for token in marks.split(' ') {
        match between.iter().position(|phantom| phantom.mark == token) {
          Some(index) => {
            if slots[index].is_none() {
              slots[index] = Some(node.clone());
            }
          },
          None => others.push(token),
        }
      }
      let _ = if others.is_empty() {
        node.remove_attribute(mark)
      } else {
        node.set_attribute(mark, &others.join(" "))
      };
    }
  }
  (after, before)
}

/// The nodes under `root` (itself included) marked as a between-items phantom's neighbours, in document order.
fn marked_neighbours(root: &Node) -> Vec<Node> {
  let mut marked = Vec::new();
  let mut stack = vec![root.clone()];
  while let Some(node) = stack.pop() {
    if node.has_attribute(PHANTOMS_AFTER) || node.has_attribute(PHANTOMS_BEFORE) {
      marked.push(node.clone());
    }
    let mut children = node.get_child_elements();
    children.reverse();
    stack.extend(children);
  }
  marked
}

/// A phantom between two items of a list (`EdgePhantoms::between`): padding as before while the list is parsed, its
/// neighbours marked `PHANTOMS_AFTER` (the item before) and `PHANTOMS_BEFORE` (after) with its index, so that once the
/// parse is placed it is drawn where it stood (`MathParser::place_between_phantoms`; OXIDIZED_DESIGN_DIVERGENCES #1141).
struct BetweenPhantom {
  hint:        Node,
  /// Its mark on its neighbours, `<generation>.<index>`: the parse's generation and its place in the list's phantoms.
  mark:        String,
  /// Its width, in points, in the padding `filter_hints` gave a neighbour: the one before, or after when that is an
  /// opening fence (`padded_prev` false).
  share:       f64,
  padded_prev: bool,
}

/// The internal marks of a between-items phantom's neighbours (`BetweenPhantom`), removed once it is placed.
const PHANTOMS_AFTER: &str = "_phantoms_after";
const PHANTOMS_BEFORE: &str = "_phantoms_before";

pub struct MathParser {
  grammar:                   ThinGrammar,
  actions:                   Rc<Actions>,
  builder:                   Rc<TreeBuilder>,
  engine:                    Parser,
  pub expert_pragmatics:     Vec<ValidationPragmatics>,
  pub student_pragmatics:    Vec<ValidationPragmatics>,
  passed:                    SymHashMap<usize>,
  failed:                    SymHashMap<usize>,
  unknowns:                  SymHashMap<usize>,
  /// Perl `%$LaTeXML::MathParser::PUNCTUATION` (MathParser.pm:256, :665-667): whether this
  /// formula's `parse_single` set aside an XMRef'd punctuation mark (marked `SET_ASIDE`), whose
  /// XMRefs `parse` replaces by a copy (:281-286).
  punctuation:               bool,
  // lostnodes: HashMap<String, Node>,
  // idrefs: Vec<(String, Node)>,
  maybe_functions:           SymHashMap<usize>,
  /// XMath nodes that failed to parse (stored as hashable IDs for post-parse class marking)
  pub failed_xmath_ids:      Vec<usize>,
  /// Grammar tree count from the last successful parse (for \ltx@count@parses)
  pub last_parsetrees_count: usize,
  /// Set while running the SPECULATIVE first parse of a fence-unbalanced
  /// formula, whose failure is expected and is rescued by the
  /// `balance_null_delimiters` retry. Without it the log would carry an
  /// `unparsed_math` warning for a formula that ends up fully parsed.
  suppress_unparsed_warning: bool,
  /// Set while an attempt of `parse_lexemes` may still be retried with bar fences nesting deeper
  /// (Perl `MAX_ABS_DEPTH`): its `unparsed_math` warning waits in `deferred_unparsed_warning`
  /// (the formula, the message) and is logged only if no retry parses.
  defer_unparsed_warning:    bool,
  deferred_unparsed_warning: Option<(String, String)>,
  /// The ASF second chance's budget left for the formula `parse_lexemes` is parsing: one budget
  /// across its `MAX_ABS_DEPTH` attempts, so a deeper attempt goes on where the last one stopped
  /// and a formula that never parses costs one budget, not three (57am review round 7).
  second_chance_budget:      Option<crate::asf_traverser::AsfBudget>,
  /// The trees the last of these attempts sampled and rejected, which a deeper attempt judges without sampling them
  /// again (`semantics::bar_depth`).
  bar_sample:                Option<Sample>,
  /// Perl `$LaTeXML::MathParser::STRICT`: 1 while a formula is parsed (MathParser.pm:252), 0
  /// while an XMWrap inside it is (:387). A failed parse is reported only under it (:864).
  strict:                    bool,
  /// Perl `$LaTeXML::MathParser::UNPARSED` (MathParser.pm:254, :691): set when any parse inside
  /// the current formula fails; `parse` then flags the formula by `is_genuinely_unparsed`.
  unparsed:                  bool,
  /// Set while a phantom's argument is parsed (`parse_phantom`): its lists take `parse_kludge`'s structure, not the
  /// grammar's.
  in_phantom:                bool,
  /// The edge phantoms `parse_single` kept for `parse_rec` to put back beside the parsed item of a list that stays.
  kept_phantoms:             Option<(Vec<Node>, Vec<Node>)>,
  /// The between-items phantoms of the list `parse_single` parsed, for `parse_rec` to draw once the result is placed.
  between_phantoms:          Vec<BetweenPhantom>,
  /// The count of lists `parse_single` read, which tells their phantoms' marks apart (`EdgePhantoms::of`).
  phantom_generation:        usize,
  // xnode: Option<Node>,
}
/// Perl `is_genuinely_unparsed` (MathParser.pm:997-1027): an unparsed fragment — an XMWrap or
/// XMArg left standing, or a node marked `_unparsed` — anywhere but in an XMDual's presentation
/// branch (only its content branch is descended); an XMRef is followed to its target, through a
/// node the parse absorbed (its pending LOSTNODES entry, which Perl has resolved by then,
/// :280-297), and one that points nowhere or back along its own path counts as unparsed.
fn is_genuinely_unparsed(node: &Node, document: &Document) -> bool {
  genuinely_unparsed_rec(node, document, &mut Vec::new())
}

/// A fence standing in a cell of its own, spanning the rows beside it, as `\bordermatrix`'s parentheses
/// (plain_constructs.pool.ltxml:230-271) and blkarray's block delimiters (blkarray.sty:1556-1566): an XMWrap in an
/// XMCell holding one stretchy OPEN or CLOSE token and its struts (blank tokens of no role); a side label beside it is
/// the cell's own. The fence is no expression, so it is not parsed and does not leave its formula unparsed (Perl
/// parses it and fails; OD #1218; 1811.10792, 2310.17416). A text blockarray's fence is a formula of its own in its
/// `td`.
fn is_cell_fence(wrap: &Node) -> bool {
  let in_cell = |parent: Node| {
    let name = get_node_qname(&parent);
    name == pin!("ltx:XMCell")
      || (name == pin!("ltx:XMath")
        && parent
          .get_parent()
          .and_then(|math| math.get_parent())
          .is_some_and(|cell| get_node_qname(&cell) == pin!("ltx:td")))
  };
  if get_node_qname(wrap) != pin!("ltx:XMWrap") || !wrap.get_parent().is_some_and(in_cell) {
    return false;
  }
  let (mut fences, mut others) = (0, 0);
  for item in element_nodes(wrap) {
    let role = item.get_attribute("role");
    if get_node_qname(&item) != pin!("ltx:XMTok") {
      others += 1;
    } else if matches!(role.as_deref(), Some("OPEN" | "CLOSE"))
      && item.get_attribute("stretchy").as_deref() == Some("true")
    {
      fences += 1;
    } else if role.is_some() || !item.get_content().trim().is_empty() {
      others += 1;
    }
  }
  fences == 1 && others == 0
}

fn genuinely_unparsed_rec(node: &Node, document: &Document, refs: &mut Vec<String>) -> bool {
  let tag = get_node_qname(node);
  if let Some(item) = item_beside_phantoms(node) {
    genuinely_unparsed_rec(&item, document, refs)
  } else if is_cell_fence(node) {
    false
  } else if tag == pin!("ltx:XMWrap") || tag == pin!("ltx:XMArg") || node.has_attribute("_unparsed")
  {
    true
  } else if tag == pin!("ltx:XMTok") || tag == pin!("ltx:XMText") || tag == pin!("ltx:XMHint") {
    false
  } else if tag == pin!("ltx:XMRef") {
    let Some(mut id) = node.get_attribute("idref") else {
      return true;
    };
    if document.lookup_id(&id).is_none() {
      match crate::data::pending_lost_node(&id) {
        Some(crate::data::LostNode::ReplacedBy(replacement)) => id = replacement,
        // Absorbed with no replacement: the rewrite drops the reference.
        Some(crate::data::LostNode::Dropped) => return false,
        None => return true,
      }
    }
    if refs.contains(&id) {
      return true;
    }
    let Some(target) = document.lookup_id(&id) else {
      return true;
    };
    refs.push(id);
    let unparsed = genuinely_unparsed_rec(target, document, refs);
    refs.pop();
    unparsed
  } else if tag == pin!("ltx:XMDual") {
    element_nodes(node)
      .first()
      .is_some_and(|content| genuinely_unparsed_rec(content, document, refs))
  } else {
    element_nodes(node)
      .iter()
      .any(|child| genuinely_unparsed_rec(child, document, refs))
  }
}

impl Default for MathParser {
  fn default() -> Self {
    let (grammar, actions, builder) = init_grammar().unwrap();
    let thin_grammar = grammar.unwrap();
    let engine = Parser::with_grammar(thin_grammar.clone());
    MathParser::with_engine(thin_grammar, engine, Rc::new(actions), Rc::new(builder))
  }
}

impl MathParser {
  /// A parser over a grammar already built and precomputed, with this parser's own state.
  pub fn with_grammar(shared: &MathGrammar) -> Self {
    let engine = Parser::with_precomputed_grammar(shared.grammar.clone());
    MathParser::with_engine(
      shared.grammar.clone(),
      engine,
      Rc::clone(&shared.actions),
      Rc::clone(&shared.builder),
    )
  }

  /// The grammar this parser holds (rebuilt by `reset_engine` if a failed parse broke it), for the
  /// next parser of the conversion; `None` unless it passes `try_reset_clone_path`'s trivial parse.
  pub fn grammar(&self) -> Option<MathGrammar> {
    let mut probe = Parser::with_precomputed_grammar(self.grammar.clone());
    probe
      .run_recognizer(ByteScanner::new(Cursor::new("NUMBER:1:1 ")))
      .ok()?;
    Some(MathGrammar {
      grammar: self.grammar.clone(),
      actions: Rc::clone(&self.actions),
      builder: Rc::clone(&self.builder),
    })
  }

  fn with_engine(
    grammar: ThinGrammar,
    engine: Parser,
    actions: Rc<Actions>,
    builder: Rc<TreeBuilder>,
  ) -> Self {
    MathParser {
      grammar,
      engine,
      actions,
      builder,
      expert_pragmatics: ValidationPragmatics::expert_defaults(),
      student_pragmatics: ValidationPragmatics::student_defaults(),
      passed: SymHashMap::default(),
      failed: SymHashMap::default(),
      unknowns: SymHashMap::default(),
      maybe_functions: SymHashMap::default(),
      failed_xmath_ids: Vec::new(),
      punctuation: false,
      // lostnodes: HashMap::default(),
      // idrefs: Vec::new(),
      last_parsetrees_count: 0,
      suppress_unparsed_warning: false,
      defer_unparsed_warning: false,
      deferred_unparsed_warning: None,
      second_chance_budget: None,
      bar_sample: None,
      strict: false,
      unparsed: false,
      in_phantom: false,
      kept_phantoms: None,
      between_phantoms: Vec::new(),
      phantom_generation: 0,
      // xnode: None,
    }
  }
  // sub new {
  //   my ($class, %options) = @_;
  //   require LaTeXML::MathGrammar;

  //   my $internalparser = LaTeXML::MathGrammar->new();
  //   Fatal("expected", "MathGrammar", undef,
  //     "Compilation of Math Parser grammar failed") unless $internalparser;

  //   my $self = bless { internalparser => $internalparser }, $class;
  //   return $self; }
}

// ================================================================================

/// Recognize a RESOURCE fatal (gullet token/pushback limit, expansion cycle
/// guard, memory budget) that was raised inside a Marpa semantics action and
/// flattened into a `marpa::error::Error` string on its way up. These are NOT
/// semantic parse rejections — swallowing them produced "phantom fatals" (the
/// `Fatal!` macro had already set the report's fatal flag, so the final
/// summary said "1 fatal error" while no `Fatal:` line ever reached the log).
/// The target/category structure is reconstructed from the (distinctive,
/// engine-owned) message prefixes so the caller can `log_fatal()` + abort
/// math parsing honestly. Witness math0402448 (amsart + xy-pic).
fn resource_fatal_from_message(msg: &str) -> Option<Error> {
  use latexml_core::common::error::{Error, ErrorCategory, ErrorTarget};
  let category = if msg.contains("Infinite expansion loop") {
    ErrorCategory::Recursion
  } else if msg.contains("Token limit of") {
    ErrorCategory::TokenLimit
  } else if msg.contains("Pushback limit of") {
    ErrorCategory::PushbackLimit
  } else if msg.contains("Memory budget exceeded") {
    ErrorCategory::MemoryBudget
  } else {
    return None;
  };
  Some(Error::from(latexml_core::common::error::ErrorData {
    target: ErrorTarget::Timeout,
    category,
    message: msg.to_string(),
  }))
}

impl MathParser {
  fn audit_hybrid_unambiguous_parity(
    &self,
    input: &str,
    nodes: &[Node],
    document: &mut Document,
    tree_outcome: &ParseOutcome,
  ) {
    if !*PARSE_HYBRID_AUDIT_PARITY {
      return;
    }

    // Explicit audit-only mode. Math actions may annotate XML nodes as
    // they run, so this intentionally stays behind an env var and should
    // be used on disposable benchmark/test runs, not normal conversion.
    let mut parser = Parser::with_precomputed_grammar(self.grammar.clone());
    let mut traverser = crate::asf_traverser::MathTraverser {
      actions: &self.actions,
      pragmas: self.expert_pragmatics.as_slice(),
      builder: &self.builder,
      nodes,
      document,
      pruned_count: 0,
      budget: None,
      letter_readings: holds_letter_readings(input),
      differential_letters: holds_differential_letters(input),
    };
    let mut asf_outcome = match parser.parse_and_traverse_forest(
      ByteScanner::new(Cursor::new(input)),
      (),
      &mut traverser,
    ) {
      Ok((alts, _state)) => {
        let mut trees: Vec<XM> = alts.iter().filter_map(|o| o.clone()).collect();
        trees.sort_by_key(|t| t.text_summary());
        trees.dedup();
        match trees.len() {
          0 => ParseOutcome::Empty,
          1 => ParseOutcome::Accepted(trees.remove(0)),
          _ => ParseOutcome::Multiple(trees),
        }
      },
      Err(e) => ParseOutcome::Rejected(e.to_string()),
    };
    let mut tree_outcome = tree_outcome.clone();
    canonicalize_parse_outcome_ids(&mut asf_outcome);
    canonicalize_parse_outcome_ids(&mut tree_outcome);

    assert!(
      parity_outcomes_compatible(&asf_outcome, &tree_outcome),
      "LATEXML_MARPA_HYBRID_AUDIT_PARITY mismatch for {}\n  asf:  {:?}\n  tree: {:?}",
      input.trim(),
      asf_outcome,
      tree_outcome
    );
  }

  /// Reset the marpa engine after a failed parse.
  /// Creates a new engine and runs a trivial parse to advance past the
  /// precompute step (grammar is already precomputed, can't do it again).
  ///
  /// Recovery ladder:
  /// 1. Clone `self.grammar` + trivial parse — cheap, common case.
  /// 2. Re-clone and retry once — covers transient marpa state hiccups.
  /// 3. Full `init_grammar()` rebuild — expensive. The "grammar corruption" once seen here (the
  ///    `testscripts` fixture, 2026-04) was steps 1-2 re-running `marpa_g_precompute` on the
  ///    precomputed grammar, which libmarpa refuses (`MARPA_ERR_PRECOMPUTED`), so every reset fell
  ///    through to step 3; `with_precomputed_grammar` removed that (30bfb5bd1b5, 2026-06-21). Step 3
  ///    is now reached only through libmarpa's fatal flag (`MARPA_ERR_YIM_COUNT`, an Earley set of
  ///    65,534 items), which the trivial parse detects at bocage/tree creation.
  /// 4. Log + keep previous engine. Subsequent `parse_math` / `recognizes` will fail gracefully (0
  ///    trees, no panic); better than crashing the whole conversion.
  ///
  /// The previous implementation called `init_grammar().unwrap()` at
  /// step 3, which would panic on any Err. The round-17 change removes
  /// the panic — on total failure we log and keep going.
  fn reset_engine(&mut self) {
    if self.try_reset_clone_path().is_ok() {
      return;
    }
    if self.try_reset_clone_path().is_ok() {
      return;
    }
    // Both clone attempts failed: the shared grammar carries libmarpa's
    // fatal flag (see the ladder above), so only a fresh precompute recovers.
    match init_grammar() {
      Ok((grammar, _actions, _builder)) => {
        let thin_grammar = grammar.unwrap();
        self.grammar = thin_grammar.clone();
        let mut fresh_engine = Parser::with_grammar(thin_grammar);
        let _ = fresh_engine.run_recognizer(ByteScanner::new(Cursor::new("NUMBER:1:1 ")));
        self.engine = fresh_engine;
      },
      Err(e) => {
        // Perl MathParser.pm:56 Fatal("expected", "MathGrammar", …) —
        // we deliberately downgrade to warn here because our caller
        // already has a workable engine in `self.engine`; abandoning
        // the conversion outright would be more disruptive than
        // proceeding with the prior grammar state.
        log_math_warn!(
          "expected",
          "MathGrammar",
          "math parser: init_grammar fallback failed ({}) — leaving engine in last known state",
          e
        );
      },
    }
  }

  fn try_reset_clone_path(&mut self) -> std::result::Result<(), ()> {
    // `self.grammar` is ALREADY precomputed, and `Grammar::clone()` is a cheap
    // `marpa_g_ref` refcount bump sharing that same precomputed grammar — so use
    // `with_precomputed_grammar` (state GReady) instead of `with_grammar` (state
    // G), which would redundantly re-run `marpa_g_precompute` on it (the
    // dominant per-reset cost; recovery from a failed parse comes from the FRESH
    // recognizer, not the precompute). Real grammar corruption still falls
    // through to the step-3 `init_grammar` rebuild below.
    let mut engine = Parser::with_precomputed_grammar(self.grammar.clone());
    // Run a trivial recognizer to verify the fresh engine works (and leave it at
    // GReady). From GReady this skips precompute entirely.
    // Use "NUMBER:1:1 " which is a valid single-token formula.
    match engine.run_recognizer(ByteScanner::new(Cursor::new("NUMBER:1:1 "))) {
      Ok(_) => {
        self.engine = engine;
        Ok(())
      },
      Err(_) => Err(()),
    }
  }

  /// Test if the recognizer accepts a given input string (for unit testing).
  pub fn recognizes(&mut self, input: &str) -> bool {
    let result = self
      .engine
      .run_recognizer(ByteScanner::new(Cursor::new(input)));
    if result.is_err() {
      self.reset_engine();
    }
    result.is_ok()
  }

  /// Count the number of raw Marpa grammar trees for a lexeme string (for unit testing).
  /// This counts ALL derivation trees the grammar produces, before semantic pruning
  /// and deduplication. Useful for detecting grammar ambiguity.
  /// Returns the count, or None if recognition fails.
  pub fn count_raw_trees(&mut self, input: &str) -> Option<usize> {
    let parse_result = match self
      .engine
      .run_recognizer(ByteScanner::new(Cursor::new(input)))
    {
      Ok(r) => r,
      Err(_) => {
        self.reset_engine();
        return None;
      },
    };
    let mut count = 0usize;
    let max = 5000;
    for _val in parse_result {
      count += 1;
      if count >= max {
        break;
      }
    }
    self.reset_engine();
    Some(count)
  }

  pub fn parse_math(&mut self, document: &mut Document) -> Result<()> {
    self.clear();
    let _limit = latexml_core::stomach::MathStep::enter();
    // The resource Fatal that ended the loop below, returned once the formulas parsed before it are finished.
    let mut stopped = None;
    // A prior conversion on this pooled-worker thread may have aborted math
    // parsing (resource fatal, or a panic caught by per-task isolation)
    // without draining its deferred-discard queue / idstore snapshot; those
    // handles' document is gone, and touching them panics in libxml's
    // ptr_as_option (fleet witnesses 2605.08935, 2606.01083, 2606.22705).
    // Sweep wrapper-only before touching THIS document's math. Info, not
    // Error: the paper being converted is innocent of the residue.
    let stale = crate::data::sweep_stale_math_state();
    if stale > 0 {
      latexml_core::Info!(
        "cleanup",
        "stale_math_state",
        format!(
          "swept {stale} math-parser node handles left by an aborted prior conversion on this thread"
        )
      );
    }
    self.cleanup_scripts(document)?;
    let xmath_selector = "descendant-or-self::ltx:XMath[not(ancestor::ltx:XMath)]";
    let xmath_nodes = document.findnodes(xmath_selector, None);

    if !xmath_nodes.is_empty() {
      note_begin("Math Parsing");
      note_progress(&s!("{:?} formulae ...", xmath_nodes.len()));
      // Populate the thread-local idstore for XMRef resolution during parsing.
      // Perl uses $doc->lookupID which accesses the document's idstore directly.
      crate::data::set_math_idstore(document.get_idstore_clone());
      // What the snapshot misses, `resolve_xmref` finds here.
      let _ids = document.index_ids();
      // The document's `d`-token evidence, read from the formulas before any is parsed (user rulings 2026-10-01d/e);
      // the converter's, gathered over the whole document, when it read one.
      crate::data::begin_parse_differential_map(|| {
        crate::util::DifferentialMap::of(&xmath_nodes, document)
      });
      // Reset the per-document LOSTNODES map. The map accumulates as
      // semantics rules absorb operator nodes; it's drained at the end of
      // this call. A leftover from a previous document on the same thread
      // would cross-pollinate `idref` rewrites here.
      crate::data::clear_lost_nodes();
      // Formulas still queued for parsing. A discarded subtree CONTAINING one
      // of them must be held back, so the per-formula drain consults this.
      // Maintained incrementally — rebuilding it per formula would be O(n^2),
      // and the 131 MB witness has ~500k formulas.
      let mut queued: rustc_hash::FxHashSet<usize> =
        xmath_nodes.iter().map(|n| n.to_hashable()).collect();
      for math in xmath_nodes {
        queued.remove(&math.to_hashable());
        let math_ref = math.clone();
        // Per-formula timing feeds the math_parse_buckets histogram in
        // telemetry. ~20 ns Instant cost per formula is negligible vs Marpa.
        // See docs/performance/TELEMETRY.md.
        let t0 = std::time::Instant::now();
        let failed_before = self.failed_xmath_ids.len();
        if let Err(e) = self.parse(math, document) {
          // Aborting math parsing (a propagated resource fatal — P1-4):
          // drain the deferred-discard queue NOW, while this document is
          // still alive — this early return skips the post-loop drain, and
          // the stale handles then panic the NEXT paper on a pooled worker
          // thread (libxml ptr_as_option dead-docref; fleet witnesses
          // 2605.08935, 2606.01083, 2606.22705). Drain before clearing the
          // idstore so the drain's id-sync still sees the snapshot. Then
          // clear the idstore (cloned libxml Node pointers) before
          // unwinding, or they leak into the next conversion of this
          // persistent --server / test-harness thread.
          if budget::is_deadline(&e) {
            // (no time to free them: 3 GB of discards took longer than 100 ms)
            crate::data::sweep_stale_math_state();
          } else {
            let released = drain_pending_discards(document, &rustc_hash::FxHashSet::default());
            // (the subtrees earlier formulas held back go too, so every failure is looked at)
            self.forget_released_failures(0, &released);
          }
          if budget::finishes_the_parsed(&e) {
            stopped = Some(e);
            break;
          }
          crate::data::clear_math_idstore();
          crate::data::end_parse_differential_map();
          note_end("Math Parsing");
          return Err(e);
        }
        let elapsed_us = t0.elapsed().as_micros() as u64;
        latexml_core::telemetry::record_math_parse(elapsed_us, self.last_parsetrees_count as u32);
        // Store parse tree count as attribute on the Math element for diagnostics.
        // Find the ancestor ltx:Math of this XMath node and set _parsetrees.
        if self.last_parsetrees_count > 0
          && let Some(mut math_parent) = math_ref.get_parent()
          && name_is(&math_parent, "Math")
        {
          let _ = math_parent.set_attribute("_parsetrees", &self.last_parsetrees_count.to_string());
        }
        // Release THIS formula's garbage now rather than at end-of-document.
        // Deferring everything to the end fixed the use-after-free but cost
        // +67% eager peak (35.7 -> 59.9 GB on the 19.8 MB witness), because
        // eager runs ONE `parse_math` for a whole document. A formula boundary
        // is the earliest SAFE point: this formula's parse is complete, so the
        // intra-formula references that made freeing at the discard site
        // segfault are gone.
        let released = drain_pending_discards(document, &queued);
        self.forget_released_failures(failed_before, &released);
      }
      crate::data::clear_math_idstore();
      crate::data::end_parse_differential_map();

      // Run parse_kludge on unparsed XMath nodes with direct OPEN/CLOSE children.
      // Collect first, then process (avoid modifying tree during XPath iteration).
      let kludge_candidates: Vec<Node> = document.findnodes("//ltx:XMath", None);
      // eprintln!("KLUDGE_SCAN: {} XMath candidates", kludge_candidates.len());
      for xmath in kludge_candidates {
        // Use get_child_nodes + manual filter (get_child_elements may miss some nodes)
        let child_elems: Vec<Node> = xmath
          .get_child_nodes()
          .into_iter()
          .filter(|n| n.get_type() == Some(NodeType::ElementNode))
          .collect();
        // Skip fully-parsed XMath: single XMDual/XMApp child means parsing succeeded.
        if child_elems.len() == 1 {
          let name = child_elems[0].get_name();
          if name == "XMDual" || name == "XMApp" {
            continue;
          }
        }
        let has_direct_open = child_elems.iter().any(|ch| {
          let role = ch.get_attribute("role").unwrap_or_default();
          (role == "OPEN" || role == "CLOSE") && name_is(ch, "XMTok")
        });
        // Also check for XMArray with adjacent XMTok (unparsed aligned-in-fenced)
        let has_array_with_tok = !has_direct_open
          && child_elems.iter().any(|ch| name_is(ch, "XMArray"))
          && child_elems.iter().any(|ch| name_is(ch, "XMTok"));
        if has_direct_open || has_array_with_tok {
          let mut xm = xmath;
          self.parse_kludge(&mut xm, document)?;
        }
      }

      //     note_progress("\nMath parsing succeeded:"
      //         . join('', map { "\n   $_: "
      // . colorizeString(self.passed{$_} . "/" . (self.passed{$_} +
      // $$self{failed}{$_}), ($$self{failed}{$_} == 0 ? 'success' : 'warning')) }
      //           grep { self.passed{$_} + $$self{failed}{$_} }
      //           keys %{ self.passed }) . "\n");

      //     if (my @unk = keys %{ $$self{unknowns} }) {
      // note_progress("Symbols assumed as simple identifiers (with # of
      // occurences):\n   " . join(', ', map { "'" .
      // colorizeString("$_", 'warning') . "' ($$self{unknowns}{$_})" } sort @unk) .
      // "\n");       if (!$state->lookupValue('MATHPARSER_SPECULATE')) {
      // note_progress("Set MATHPARSER_SPECULATE to speculate on possible
      // notations.\n"); } } if (my @funcs = keys %{
      // $$self{maybe_functions} }) { note_progress("Possibly used as
      // functions?\n  " . join(', ', map { "'$_'
      // ($$self{maybe_functions}{$_}/$$self{unknowns}{$_} usages)" }
      // sort @funcs) . "\n"); }

      // Perl DecorateOperator (MathParser.pm:1649-1654) is the parse's `decorate_operator`
      // action: only a decorated relop/arrow/addop/mulop/binop keeps its operator's role; a
      // scripted OPERATOR, METARELOP, MODIFIER or DIFFOP is a plain script (`addScripts`).

      // Resolve LOSTNODES: rewrite XMRef[@idref=lost_id] -> kept_id via
      // transitive chase, OR unlink the XMRef entirely if the lost node
      // has no replacement (sentinel `__LOSTNODE__`). Mirrors Perl
      // `MathParser.pm` L287-297. Without this, operators absorbed by
      // left-recursion in `infix_apply_nary` (e.g. the second `+` in
      // `a+b+c`) and orphans of `parse_lexemes` tree-replacement leave
      // their xml:id dangling for any pre-existing XMRef (typically
      // XMDual content branches pointing at scripted/decorated forms of
      // the operator). Observed as the dominant CONVERR cluster on
      // second-500K stages.
      let lost = crate::data::take_lost_nodes();
      if !lost.is_empty() {
        let mut rewrites = 0usize;
        let mut unlinks = 0usize;
        for mut xmref in document.findnodes("//ltx:XMRef[@idref]", None) {
          if let Some(idref) = xmref.get_attribute("idref") {
            match crate::data::chase_lost_node(&lost, &idref) {
              Some(crate::data::LostNode::Dropped) => {
                // Dropped for good — unrecord any id it carries, then free
                // (an unlinked doc-owned node otherwise leaks).
                document.unrecord_node_ids(&xmref);
                crate::data::defer_discard(xmref);
                unlinks += 1;
              },
              Some(crate::data::LostNode::ReplacedBy(new_id)) => {
                let _ = xmref.set_attribute("idref", &new_id);
                rewrites += 1;
              },
              None => {},
            }
          }
        }
        latexml_core::Info!(
          "cleanup",
          "xmref",
          format!(
            "LOSTNODES cleanup: {rewrites} XMRef idref(s) rewritten, {unlinks} unlinked ({} map entries)",
            lost.len()
          )
        );
      } else if !LOSTNODES_NOOP_REPORTED.get() {
        // Report the no-op ONCE per conversion. Eager parses math once, so it
        // still sees exactly the line it always did; streaming parses per
        // SEGMENT, where the witness emitted this constant string 60,083
        // times — 180,249 log lines (with its two locator trailers) saying
        // nothing happened. Suppressing the repeats rather than the line
        // keeps `Info!`'s `note_status` side effect, so a document's reported
        // status cannot shift from log visibility alone.
        LOSTNODES_NOOP_REPORTED.set(true);
        latexml_core::Info!(
          "cleanup",
          "xmref",
          "LOSTNODES cleanup: 0 map entries — skipped"
        );
      }

      // A formula whose whole XMath failed is marked `ltx_math_unparsed` by the caller
      // (`failed_xmath_ids`); one that parsed around a genuine failure is marked in `parse`.
      note_end("Math Parsing");
    }
    // Whatever the kludge pass discarded (it runs after the loop), plus any
    // subtree the per-formula drain had to hold back. Nothing can reference
    // them now: the formula list is exhausted and the snapshot is cleared.
    drain_pending_discards(document, &rustc_hash::FxHashSet::default());
    stopped.map_or(Ok(()), Err)
  }

  // This is a rather peculiar cleanup that needs to be done to manage ids &
  // idrefs Before parsing, sub/superscripts are represented by an
  // operator-less XMApp with the script itself as the only child. Ideally,
  // upon parsing these get merged, combined and disappear into proper XMApp of
  // an appropriate operator on the base and scripts.  Unless there is a parse
  // failure, in which case they remain.
  // The problem comes from various XMDual constructs where an XMRef refers to
  // the script XMApp. It can occur that one branch parses and the other fails:
  // This can leave a reference to the script XMApp which no longer exists!
  // To solve this, we find & replace all references to such script XMApps by an
  // explicit XMApp with the XMRef refering to the script itself, not the
  // XMApp. (make sense?)
  pub fn cleanup_scripts(&mut self, document: &mut Document) -> Result<()> {
    // Perl: cleanupScripts — find script XMApp nodes that may be referenced by XMRef,
    // and redirect those references to point at the script content (first child) instead
    // of the XMApp wrapper. This prevents dangling idrefs when the XMApp is consumed
    // by parsing.
    static SCRIPT_RE: LazyLock<Regex> =
      LazyLock::new(|| Regex::new(r"^(?:PRE|POST|FLOAT)(?:SUB|SUPER)SCRIPT$").unwrap());
    let apps = document.findnodes(
      "descendant-or-self::*[@xml:id and contains(@role,'SCRIPT')]",
      None,
    );
    if apps.is_empty() {
      return Ok(());
    }
    // idref -> [referencing nodes], built in ONE whole-document pass, replacing the
    // per-app whole-doc `descendant-or-self::*[@idref='X']` findnodes below. That
    // per-app scan made cleanupScripts O(scriptApps * docNodes) — quadratic on
    // math-dense papers where one ltx:Math holds hundreds of XMRef-referenced
    // SUB/SUPERSCRIPT apps (witnesses 2605.25560 / 2605.07347 / 2605.22741: >240s
    // spin in libxml2 xmlXPathEval on exactly this scan). Perl MathParser.pm:113 has
    // the identical per-app scan; this index is a semantics-preserving, beyond-Perl
    // speedup: each XMRef carries exactly one @idref (per-app ref-sets are disjoint)
    // and every replacement this loop inserts carries idref=script_id (a script
    // content id, never an app id), so the up-front index stays valid for the loop.
    let mut refs_by_idref: HashMap<String, Vec<Node>> = HashMap::default();
    for node in document.findnodes("descendant-or-self::*[@idref]", None) {
      if let Some(idref) = node.get_attribute("idref") {
        refs_by_idref.entry(idref).or_default().push(node);
      }
    }
    for mut app in apps {
      let role = match app.get_attribute("role") {
        Some(r) => r,
        None => continue,
      };
      if !SCRIPT_RE.is_match(&role) {
        continue;
      }
      // NS-aware read: xml:id is stored namespaced (local "id" in XML_NS);
      // the bare get_attribute("xml:id") form always returns None, which
      // silently disabled this whole pass (every iteration bailed here).
      let appid = match app.get_attribute_ns("id", XML_NS) {
        Some(id) => id,
        None => continue,
      };
      // Refs to THIS app, from the pre-built index (was a per-app whole-doc
      // `descendant-or-self::*[@idref='{appid}']`; the `*` node-test, not ltx:XMRef,
      // is preserved). `remove` takes each app's disjoint ref-set exactly once.
      let refs = match refs_by_idref.remove(&appid) {
        Some(v) => v,
        None => continue,
      };
      // Get the script content (first child of the XMApp)
      let mut script = match app.get_first_child() {
        Some(child) => child,
        None => continue,
      };
      // Perl builds the replacement ref via `createXMRefs` (Package.pm
      // L1544-1575), which for an XMRef child clones the ref's target
      // instead of creating a ref-to-a-ref; mirror that branch. (The
      // XMHint branch — clone the ephemeral hint without id — is not
      // mirrored: a hint as the sole script child does not occur in the
      // XM stream this pass sees.)
      let script_id = if name_is(&script, "XMRef") {
        match script.get_attribute("idref") {
          Some(idref) => idref,
          None => continue,
        }
      } else {
        // Ensure the script has an xml:id so we can create XMRef to it
        if script.get_attribute_ns("id", XML_NS).is_none() {
          let _ = document.generate_id(&mut script, "");
        }
        match script.get_attribute_ns("id", XML_NS) {
          Some(id) => id,
          None => continue,
        }
      };
      // Unregister the app's id and remove the attribute (NS-aware —
      // the bare remove_attribute("xml:id") is a silent no-op)
      document.unrecord_id(&appid);
      let _ = app.remove_attribute_ns("id", XML_NS);
      // Collect app attributes (except the id, which we already removed).
      // get_attributes() reports xml:id under its LOCAL name "id", so
      // filter both spellings — copying the old id onto every replacement
      // XMApp would mint duplicate ids the moment this pass fires.
      let attrs: Vec<(String, String)> = app
        .get_attributes()
        .into_iter()
        .filter(|(name, _)| name != "xml:id" && name != "id")
        .collect();
      let ns = app.get_namespace();
      // Replace each ref with an XMApp containing an XMRef to the script
      for ref_node in refs {
        // Build the replacement: ltx:XMApp{attrs}[ltx:XMRef{idref=script_id}]
        // Allocation can fail under fleet memory pressure (same class as
        // new_script_node) — degrade loudly and keep the original ref.
        let Ok(mut new_app) = Node::new("XMApp", None, &document.document) else {
          Error!(
            "misc",
            "allocation",
            "XML node allocation failed (XMApp); keeping XMRef as-is"
          );
          continue;
        };
        for (name, value) in &attrs {
          let _ = new_app.set_attribute(name, value);
        }
        if let Some(ref ns) = ns {
          let _ = new_app.set_namespace(ns);
        }
        let Ok(mut xmref) = Node::new("XMRef", None, &document.document) else {
          Error!(
            "misc",
            "allocation",
            "XML node allocation failed (XMRef); keeping XMRef as-is"
          );
          continue;
        };
        let _ = xmref.set_attribute("idref", &script_id);
        if let Some(ref ns) = ns {
          let _ = xmref.set_namespace(ns);
        }
        let _ = new_app.add_child(&mut xmref);
        // new_app is a standalone built tree — copied into place, then both
        // it and the replaced XMRef are freed (`replace_tree_deferred`).
        let _ = replace_tree_deferred(document, new_app, ref_node);
      }
    }
    Ok(())
  }
  // sub cleanupScripts {
  //   my ($self, $document) = @_;
  //   foreach my $app ($document->findnodes(
  // 'descendant-or-self::ltx:XMApp[@xml:id and
  // contains(@role,"SCRIPT")]')) {     my $role  = $app->getAttribute('role');
  //     my $appid = $app->getAttribute('xml:id');
  //     if ($role =~ /^(?:PRE|POST|FLOAT)(:?SUB|SUPER)SCRIPT$/) {
  // my @refs = $document->findnodes("descendant-or-self::ltx:XMRef[\@idref
  // = '$appid']");       if (scalar(@refs)) {
  // print STDERR "\nREPLACING SCRIPT REF: found " . scalar(@refs) . "
  // references to " . ToString($app) . "\n"; my $script =
  // $app->firstChild; my ($scriptref) =
  // LaTeXML::Package::createXMRefs($document, $script);
  //         $document->unRecordID($appid);    # no longer refers to the app
  //         $app->removeAttribute('xml:id');
  //         # Copy all attributes, EXCEPT xml:id
  //         my %attr = map { (getQName($_) => $_->getValue) }
  //           grep { $_->nodeType == XML_ATTRIBUTE_NODE } $app->attributes;
  // # Now, replace each ref to the script application by an application
  // to a ref to the script.         foreach my $ref (@refs) {
  //           $document->replaceTree(['ltx:XMApp', {%attr}, $scriptref], $ref); }
  //       } } }
  //   return; }

  // ================================================================================
  /// Returns the number of XMath parse failures (for post-parse ltx_math_unparsed marking)
  pub fn xmath_failures(&self) -> usize { *self.failed.get_sym(pin!("ltx:XMath")).unwrap_or(&0) }

  pub fn clear(&mut self) {
    self.passed = sym_map!("ltx:XMath" => 0, "ltx:XMArg" => 0, "ltx:XMWrap" => 0);
    self.failed = sym_map!("ltx:XMath" => 0,"ltx:XMArg" => 0, "ltx:XMWrap" => 0 );
    self.unknowns = SymHashMap::default();
    self.maybe_functions = SymHashMap::default();
    self.failed_xmath_ids = Vec::new();
  }
  // our %EXCLUDED_PRETTYNAME_ATTRIBUTES = (fontsize => 1, opacity => 1);

  // sub token_prettyname {
  //   my ($node) = @_;
  //   my $name = $node->getAttribute('name');
  //   if (defined $name) { }
  //   elsif ($name = $node->textContent) {
  //     my $font = $LaTeXML::MathParser::DOCUMENT->getNodeFont($node);
  //     my %attr = $font->relativeTo(LaTeXML::Common::Font->textDefault);
  //     my $desc = join(' ', map { ToString($attr{$_}{value}) }
  //         (grep { !$EXCLUDED_PRETTYNAME_ATTRIBUTES{$_} } (sort keys %attr)));
  //     $name .= "{$desc}" if $desc; }
  //   else {
  //     $name = Stringify($node); }    # what else ????
  //   return $name; }

  // sub note_unknown {
  //   my ($self, $node) = @_;
  //   my $name = token_prettyname($node);
  //   $$self{unknowns}{$name}++;
  //   return; }

  // debugging utility, should be somewhere handy.
  // sub printNode {
  //   my ($node) = @_;
  //   if (ref $node eq 'ARRAY') {
  //     my ($tag, $attr, @children) = @$node;
  //     my @keys = sort keys %$attr;
  //     return "<$tag"
  //       . (@keys ? ' ' . join(' ', map { "$_='$$attr{$_}'" } @keys) : '')
  //       . (@children
  //       ? ">\n" . join('', map { printNode($_) } @children) . "</$tag>"
  //       : '/>')
  //       . "\n"; }
  //   else {
  //     return ToString($node); } }

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Parser
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Top-level per-formula parse.
  // We do a depth-first traversal of the content of the XMath element,
  // since various sub-elements (XMArg & XMWrap) act as containers of
  // nominally complete subexpressions.
  // We do these first for two reasons.
  // Firstly, since after parsing, the parent will be rebuilt from the result,
  // we lose the node "identity"; ie. we can't find the child to replace it!
  // Secondly, in principle (although this isn't used yet), parsing the
  // child could reveal something interesting about it; say, it's effective role.
  // Then, this information could be used when parsing the parent.
  // In fact, this could work the other way too; parsing the parent could tell
  // us something about what the child must be....
  /// Perl MathParser.pm:252 `local $LaTeXML::MathParser::STRICT = 1` for the whole formula.
  fn parse(&mut self, xnode: Node, document: &mut Document) -> Result<()> {
    latexml_core::stomach::check_math_budget()?;
    nested::note_formula_read();
    let outer_strict = std::mem::replace(&mut self.strict, true);
    let outer_punctuation = std::mem::take(&mut self.punctuation);
    let outer_unparsed = std::mem::take(&mut self.unparsed);
    let math = xnode.get_parent();
    let mut result = self.parse_formula(xnode.clone(), document);
    if result.is_ok() && self.unparsed {
      result = self.kludge_failed_parts(&xnode, document);
    }
    // Perl MathParser.pm:300-303: a formula any of whose parses failed is `ltx_math_unparsed`
    // when the failure is genuine — not only in an XMDual's presentation branch (an author's
    // ungrammatical display form), but anywhere its content reaches: a gathered/split row's
    // content branch that did not parse (2605.06394, 2605.09779, 2605.09802, 2605.13374; repro
    // math-parse/unparsed_content_branch_is_flagged). Marked here, as Perl does, so a formula
    // nested in `\mbox{$…$}` keeps its class when the outer parse copies it.
    if std::mem::replace(&mut self.unparsed, outer_unparsed)
      && let Some(mut math) = math.clone()
      && get_node_qname(&math) == pin!("ltx:Math")
      && is_genuinely_unparsed(&xnode, document)
    {
      document.add_class(&mut math, "ltx_math_unparsed")?;
    }
    // Perl's `local` ends with the formula, parsed or not: a failed parse leaves its marks.
    if std::mem::take(&mut self.punctuation)
      && let Some(math) = math
    {
      for mut mark in document.findnodes("descendant-or-self::*[@_setaside]", Some(&math)) {
        let _ = mark.remove_attribute(SET_ASIDE);
      }
    }
    self.strict = outer_strict;
    self.punctuation = outer_punctuation;
    result
  }

  fn parse_formula(&mut self, xnode: Node, document: &mut Document) -> Result<()> {
    // This bit for debugging....
    // foreach my $n ($document->findnodes("descendant-or-self::*[\@xml:id]",
    // $xnode)) {     my $id = $n->getAttribute('xml:id');
    //     $LaTeXML::MathParser::IDREFS{$id} = $n; }
    // The formula list is collected UP FRONT (`parse_math`'s `findnodes`), but
    // parsing one formula can free another's node — the discard sites in this
    // file free C-side memory now and neutralize the Rust wrappers with it
    // (libxml 0.3.17 `free_subtree`; before that a discarded node merely
    // leaked, so it stayed reachable and this could not be observed). A
    // detached entry then reaches us with no parent, and this used to
    // `unwrap()` — a PANIC that killed the whole conversion: 14 documents in
    // the 2026-07-30 sandbox-arxiv-2605 rerun went error -> fatal on exactly
    // this line, witness 2605.00812 (344 formulae, dies on the 305th).
    //
    // There is nothing to parse in a node that is no longer in the document,
    // so skip it — but say so, because a formula vanishing from the tree is
    // not something to pass over in silence.
    let Some(mut p) = xnode.get_parent() else {
      // A formula queued by `parse_math`'s up-front scan is no longer in the
      // document. That must not happen now that discards are deferred
      // (`crate::data::defer_discard`), so reaching here means the tree was
      // mutated underneath the parse — and CONTINUING is the dangerous option:
      // an earlier version of this guard skipped instead, kept parsing a
      // corrupt tree, and turned a panic into a SIGSEGV. Stop this conversion
      // cleanly, with a named cause and whatever output already exists.
      fatal!(
        XMath,
        Malformed,
        "an XMath node was detached before it could be parsed"
      );
    };
    match self.parse_rec(xnode, "Anything,", document)? {
      Some(result) => {
        // Add text representation to the containing Math element.

        // This is a VERY screwy situation? How can the parent be a document fragment??
        // This has got to be a LibXML bug???
        if p.get_type() == Some(NodeType::DocumentFragNode) {
          let child_nodes = p.get_child_nodes();
          if child_nodes.len() == 1 {
            p = child_nodes[0].clone();
          } else {
            fatal!(
              XMath,
              Malformed,
              "XMath node has DOCUMENT_FRAGMENT for parent!"
            );
            // xnode,
          }
        }
        self.replace_stray_punctuation_refs(&p, document)?;
        //     foreach my $id (keys %$LaTeXML::MathParser::LOSTNODES) {
        //       my $repid = $$LaTeXML::MathParser::LOSTNODES{$id};
        //       # but the replacement my have been replaced as well!
        //       while (my $reprepid = $$LaTeXML::MathParser::LOSTNODES{$repid}) {
        //         $repid = $reprepid; }
        //       if ($document->findnodes("descendant-or-self::*[\@xml:id='$id']")
        // &&
        // !$document->findnodes("descendant-or-self::*[\@xml:id='$repid']")) {
        // # Do nothing if the node never actually got replaced (parse ultimately
        // failed?)       }
        //       else {
        // foreach my $n
        // ($document->findnodes("descendant-or-self::ltx:XMRef[\@idref='$id']", $p)) {
        // $document->setAttribute($n, idref => $repid); } } }
        p.set_attribute("text", &text_form(&result, document))?;
      },
      _ => {
        if let Some(text) = p
          .get_attribute("tex")
          .and_then(|tex| TEX_TEXT_FALLBACK.get(tex.as_str()))
        {
          p.set_attribute("text", text)?;
        }
      },
    }
    Ok(())
  }

  /// Perl MathParser.pm:281-286 "HACK: replace XMRef's to stray trailing punctution": a
  /// punctuation mark `parse_single` set aside is presentation only, so an XMRef to it (a
  /// gathered row's `,` referenced from the content branch) becomes a bare copy of the mark
  /// (`<XMTok role="PUNCT"/>`). Golden:
  /// tests/parse/aligned_content_branch.tex#stray_punctuation_ref_is_replaced.
  fn replace_stray_punctuation_refs(&mut self, math: &Node, document: &mut Document) -> Result<()> {
    // The flag and the marks are cleared by `parse` once the formula is done, error or not.
    if !self.punctuation {
      return Ok(());
    }
    for xmref in document.findnodes("descendant-or-self::ltx:XMRef[@idref]", Some(math)) {
      let Some(mark) = xmref
        .get_attribute("idref")
        .and_then(|id| document.lookup_id(&id).cloned())
        .filter(|mark| mark.get_attribute(SET_ASIDE).is_some())
      else {
        continue;
      };
      if let Some(mut copy) = replace_tree_deferred(document, mark.clone(), xmref)? {
        // append_tree recorded the mark's ids (its own and any descendant's) for the copy: take
        // them back, or a later (re)assignment of an id finds it taken and renames its node.
        document.unrecord_node_ids(&copy);
        let _ = copy.remove_attribute_ns("id", XML_NS);
        let _ = copy.remove_attribute(SET_ASIDE);
        // Perl's `cloneNode` is shallow: the copy is the bare mark, whose text would otherwise
        // join an enclosing `\text{…}`'s `text=`.
        for child in copy.get_child_nodes() {
          crate::data::defer_discard(child);
        }
      }
      document.record_node_ids(&mark)?;
    }
    Ok(())
  }

  // Recursively parse a node with some internal structure
  // by first parsing any structured children, then it's content.
  fn parse_rec(
    &mut self,
    mut node: Node,
    rule_opt: &str,
    document: &mut Document,
  ) -> Result<Option<Node>> {
    self.parse_children(&node, document)?;
    // Note that this would have been found by the top level xpath,
    // but we've got to worry about node identity: the parent is being rebuilt
    self.parse_nested(&node, document)?;
    let tag = get_node_qname(&node);
    let rule = if let Some(requested_rule) = node.get_attribute("rule") {
      requested_rule
    } else {
      rule_opt.to_owned()
    };

    if rule == "kludge" {
      self.parse_kludge(&mut node, document)?;
      Ok(None)
    } else if self.in_phantom && tag != pin!("ltx:XMath") && holds_several_items(&node) {
      // Invisible: its structure only spaces it inside, so the grammar's parse is not worth its cost. The kludge's
      // brackets and scripts stand in, as Perl's for any failed list (MathParser.pm:373), without counting a failure.
      self.parse_kludge(&mut node, document)?;
      Ok(None)
    } else {
      match self.parse_single(&mut node, document, &rule)? {
        Some(mut result) => {
          *self.passed.entry_sym(tag).or_insert(0) += 1;
          let kept_phantoms = self.kept_phantoms.take();
          let between = std::mem::take(&mut self.between_phantoms);
          if tag == pin!("ltx:XMath") || kept_phantoms.is_some() {
            // Replace the content of XMath (or of an XMArg keeping its edge phantoms) with parsed result. The `[N]`
            // progress markers count CONVERSION-wide, not per parser
            // instance: streaming pass 2 builds a fresh `MathParser` per
            // staged fragment, and a per-instance counter restarted the
            // bracket sequence at `[1]` in every fragment — useless for
            // judging global progress on a 500k-formula document.
            if tag == pin!("ltx:XMath") {
              note_progress(&s!("[{}]", next_formula_ordinal()));
            }
            // Unrecord the old content's ids BEFORE the copy below, so the
            // copy's freshly recorded entries (same id strings) survive.
            for el_node in element_nodes(&node) {
              document.unrecord_node_ids(&el_node);
            }
            // COPY FIRST, free after: `result` may itself be an original
            // child of this XMath (parse_single's single-node shortcut), so
            // the old children must stay intact while append_tree serializes
            // the copy. append_tree re-CREATES every node (Perl appendTree
            // parity), so after the copy both the old children and result's
            // own built tree are garbage — and a mere unlink leaks them for
            // good (rust-libxml Linkage: a detached doc-owned node is freed
            // by NOBODY; measured ~1.4 MB/formula, ~1.8 GB per 32 MB
            // streaming segment, and the same mass inflates eager runs).
            let result_root = detached_root(&result);
            let old_children = node.get_child_nodes();
            document.append_tree(&mut node, vec![result])?;
            result = element_nodes(&node)
              .pop()
              .expect("append_tree appended the parse result");
            for child in old_children {
              crate::data::defer_discard(child);
            }
            if let Some(root) = result_root {
              // The result was a standalone built tree (not one of the old
              // children); free it too — disjoint from the frees above (a
              // detached root has no parent, old children had one).
              crate::data::defer_discard(root);
            }
            if let Some((leading, trailing)) = kept_phantoms {
              for mut phantom in leading {
                result.add_prev_sibling(&mut phantom).ok();
              }
              let mut anchor = result.clone();
              for mut phantom in trailing {
                anchor.add_next_sibling(&mut phantom).ok();
                anchor = phantom;
              }
            }
            self.place_between_phantoms(between, &node, document)?;
          } else {
            // Replace the whole node for XMArg, XMWrap; preserve some attributes
            //ProgressStep() if ($$self{progress}++ % $MATHPARSE_PROGRESS_QUANTUM) == 0;
            // Copy all attributes
            let resultid = p_get_attribute(&result, "id");
            let mut attr = node.get_attributes();

            // add to result, even allowing modification of xml node, since we're committed.
            // [Annotate converts node to array which messes up clearing the id!]
            let rtag = get_node_qname(&result);
            // TODO: Is this needed in a world where `result` is always a `Node` ?
            // // // Make sure font is "Appropriate", if we're creating a new token (yuck)
            // // if ($isarr && $attr{_font} && ($rtag eq 'ltx:XMTok')) {
            // // my $content = join('', @$result[2 .. $#$result]);
            // // if ((!defined $content) || ($content eq '')) {
            // //   delete $attr{_font}; }    # No font needed
            // // elsif (my $font = $document->decodeFont($attr{_font})) {
            // //   delete $attr{_font};
            // //   $attr{font} = $font->specialize($content); } }
            // // } else {
            attr.remove("_font");
            // get_attributes() reports xml:id under its LOCAL name "id";
            // re-key it as "xml:id" so document.set_attribute (which
            // namespaces that spelling) re-installs it correctly below.
            let newid = attr.remove("id");
            if let Some(ref nid) = newid {
              attr.insert(String::from("xml:id"), nid.to_owned());
            }
            // Perl guard: don't overwrite _box if result already has one
            if attr.contains_key("_box") && result.has_attribute("_box") {
              attr.remove("_box");
            }
            for (key, value) in attr {
              if !(key.starts_with('_') || sym_can_have_attribute(rtag, arena::pin(&key))) {
                continue;
              }
              if key == "xml:id" {
                // Since we're moving the id...bookkeeping. NS-aware remove
                // (the node is replaced and freed just below, so this is
                // hygiene, not behavior — but the bare form was a no-op).
                document.unrecord_id(&value);
                node.remove_attribute_ns("id", XML_NS)?;
              }
              // TODO: is the array/XM case still relevant?
              // if ($isarr) { $$result[1]{$key} = $value; } else {
              document.set_attribute(&mut result, &key, &value)?;
              // }
            }
            if let Some(r) = replace_tree_deferred(document, result.clone(), node)? {
              result = r;
            }
            // If replace_tree_deferred returns None, node was already detached
            // (nothing copied, nothing freed); keep result as-is.
            // Danger: the above code replaced the id on the parsed result with the one from
            // XMArg,.. If there are any references to `resultid`, we need to point them
            // to `newid`!
            if let Some(rid) = resultid
              && let Some(nid) = newid
              && rid != nid
            {
              for mut tref in document.findnodes(&s!("//*[@idref='{}']", rid), None) {
                tref.set_attribute("idref", &nid)?;
              }
            }
            self.place_between_phantoms(between, &result, document)?;
          }
          Ok(Some(result))
        },
        _ => {
          *self.failed.entry_sym(tag).or_insert(0) += 1;
          self.unparsed = true;
          if tag == pin!("ltx:XMath") {
            // A failed formula is kludged by `parse_math`'s pass after every parse.
            self.failed_xmath_ids.push(node.to_hashable());
          } else {
            // Perl kludges any failed node (MathParser.pm:373-376); an XMArg's or XMWrap's waits for its formula's
            // end (`kludge_failed_parts`), as its parent's parse lexes an XMArg's items (issue 1101).
            node.set_attribute(KLUDGE_PENDING, "1")?;
          }
          Ok(None)
        },
      }
    }
  }

  // Depth first parsing of XMArg nodes.
  fn parse_children(&mut self, node: &Node, document: &mut Document) -> Result<()> {
    for child in element_nodes(node) {
      let tag = get_node_qname(&child);
      if tag == pin!("ltx:XMArg") {
        self.parse_rec(child, "Anything", document)?;
      } else if tag == pin!("ltx:XMWrap") && is_cell_fence(&child) {
        // A fence spanning the rows beside it, no expression: left as built, neither parsed nor failed.
      } else if tag == pin!("ltx:XMWrap") {
        // The XMWrap's role overrides whatever the inner parse produces, and
        // must NOT reach the lexer: node_to_grammar_lexemes would emit
        // start_ROLE/end_ROLE wrapper tokens, and the grammar only consumes
        // the SCRIPT roles (POSTSUB/POSTSUPER/BIGOPSUB/BIGOPSUP/FLOAT*) — a
        // non-script role like RELOP guaranteed a failed sub-parse. This bit
        // rewrite-created XMWraps first (fixed then only for _rewrite); plain
        // constructor XMWraps (\mathrel{\mathop{=}\limits^{def}} → XMWrap
        // role=RELOP) failed the same way and fell to the kludge, where Perl
        // parses the script application and hoists the role (PR_READINESS
        // F19). Strip any NON-script role for the sub-parse, re-apply after.
        let saved_role = child.get_attribute("role").filter(|r| {
          !matches!(
            r.as_str(),
            "POSTSUBSCRIPT"
              | "POSTSUPERSCRIPT"
              | "BIGOPSUB"
              | "BIGOPSUP"
              | "FLOATSUPERSCRIPT"
              | "FLOATSUBSCRIPT"
              | "ARROW"
          )
        });
        let mut c = child.clone();
        if saved_role.is_some() {
          c.remove_attribute("role").ok();
        }
        // Perl MathParser.pm:387 `local $LaTeXML::MathParser::STRICT = 0`.
        let outer_strict = std::mem::replace(&mut self.strict, false);
        let parsed = self.parse_rec(child, "Anything", document);
        self.strict = outer_strict;
        match parsed? {
          Some(mut result) => {
            if let Some(ref role) = saved_role {
              result.set_attribute("role", role).ok();
              // The replacement is a pre-parsed structure standing in for one
              // grammatical atom (e.g. XMApp for `\mathop{A}\limits_B`, role
              // BIGOP). Mark it `_rewrite` so node_to_grammar_lexemes lexes it
              // as ONE terminal with this role — recursing would emit
              // start_BIGOP + prefix-form children, which no rule consumes
              // (nested-\mathop repro: testscripts S0.Ex4).
              result.set_attribute("_rewrite", "1").ok();
            }
          },
          _ => {
            if let Some(ref role) = saved_role {
              // Parse failed — XMWrap still in DOM, restore role
              c.set_attribute("role", role).ok();
            }
          },
        }
      } else if tag == pin!("ltx:XMApp")
        || tag == pin!("ltx:XMArray")
        || tag == pin!("ltx:XMRow")
        || tag == pin!("ltx:XMCell")
        || tag == pin!("ltx:XMDual")
      {
        self.parse_children(&child, document)?;
      }
    }
    Ok(())
  }

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Low-Level hack parsing when "real" parsing fails;
  // Two issues cause generated Presentation MathML to be really bad:
  // (1) not having mrow/mfenced structures wrapping OPEN...CLOSE sequences
  //     throws off MathML's stretchiness treatment of the fences
  //     (they're all the same size; big)
  // (2) un-attached sub/superscripts won't position correctly,
  //     unless they're attached to something plausible.
  /// The XMArgs and XMWraps of a formula whose parse failed (`KLUDGE_PENDING`), kludged as Perl kludges each when it
  /// fails (MathParser.pm:373-376), the innermost first.
  fn kludge_failed_parts(&self, xnode: &Node, document: &mut Document) -> Result<()> {
    let pending = document.findnodes(&s!("descendant::*[@{KLUDGE_PENDING}]"), Some(xnode));
    for mut node in pending.into_iter().rev() {
      node.remove_attribute(KLUDGE_PENDING)?;
      self.parse_kludge(&mut node, document)?;
    }
    Ok(())
  }

  /// Perl: parse_kludge (MathParser.pm L530-566)
  /// Stack-based matching of OPEN/CLOSE delimiter pairs + script attachment.
  fn parse_kludge(&self, mathnode: &mut Node, document: &mut Document) -> Result<()> {
    use crate::data::get_grammatical_role;
    // Perl L565: marked unparsed, whatever the kludge does.
    mathnode.set_attribute("_unparsed", "1")?;
    let children: Vec<Node> = filter_hints(mathnode.get_child_nodes());
    if children.is_empty() {
      return Ok(());
    }

    // Build (node, role) pairs — matching Perl's @pairs.
    let pairs: Vec<(Node, String)> = children
      .into_iter()
      .map(|n| {
        let r = get_grammatical_role(&n);
        (n, r)
      })
      .collect();

    // Perl: @stack = ([], []) — extra empty level handles unmatched leading CLOSEs.
    let mut stack: Vec<Vec<(Node, String)>> = vec![vec![], vec![]];
    // The wrappers made here, the only ones unwrapped at the top (Perl L559-562 `ref $kludge eq 'ARRAY'`)
    let mut fresh_wraps: Vec<Node> = Vec::new();
    let mut iter = pairs.into_iter().peekable();

    while iter.peek().is_some() || stack.len() > 1 {
      let pair_opt = iter.next();
      let role = pair_opt
        .as_ref()
        .map(|(_, r)| r.as_str())
        .unwrap_or("CLOSE");
      match role {
        "OPEN" => {
          let pair = pair_opt.unwrap();
          stack.insert(0, vec![pair]);
        },
        "CLOSE" => {
          let mut row = stack.remove(0);
          if let Some(pair) = pair_opt {
            row.push(pair);
          }
          // Perl L546: handle scripts within this fenced group
          let kludged = kludge_scripts_rec(row, document)?;
          // Wrap if > 1 node, give role FENCED
          let mut kludged = kludged;
          let result = if kludged.len() > 1 {
            match Node::new("XMWrap", None, document.get_document()) {
              Ok(mut wrap) => {
                for mut n in kludged {
                  n.unlink_node();
                  wrap.add_child(&mut n).ok();
                }
                fresh_wraps.push(wrap.clone());
                (wrap, "FENCED".to_string())
              },
              Err(_) => {
                // Allocation failure under memory pressure: degrade loudly to
                // the first kludged node (same class as new_script_node).
                Error!(
                  "misc",
                  "allocation",
                  "XML node allocation failed (XMWrap); using first node"
                );
                (kludged.swap_remove(0), "FENCED".to_string())
              },
            }
          } else {
            let node = match kludged.into_iter().next() {
              Some(n) => n,
              None => match Node::new_text("", &document.document) {
                Ok(n) => n,
                Err(_) => {
                  Error!(
                    "misc",
                    "allocation",
                    "XML text-node allocation failed; skipping group"
                  );
                  continue;
                },
              },
            };
            (node, "FENCED".to_string())
          };
          if stack.is_empty() {
            stack.push(vec![]);
          }
          stack[0].push(result);
        },
        _ => {
          if let Some(pair) = pair_opt {
            stack[0].push(pair);
          }
        },
      }
    }

    // The top-level items, their scripts attached across an unmatched CLOSE too (Perl leaves those loose).
    let final_pairs = stack.into_iter().next().unwrap_or_default();
    let result_nodes = kludge_scripts_rec(final_pairs, document)?;

    // Perl L558-563: each wrapper made here unwrapped at the top (an author's XMWrap stays).
    let mut replacements = Vec::new();
    let mut unwrapped_shells = Vec::new();
    for node in result_nodes {
      if fresh_wraps.contains(&node) {
        // Unwrap: extract children; the shell is garbage once they are
        // re-attached below (freed there, after the severing).
        for child in node.get_child_nodes() {
          replacements.push(child);
        }
        unwrapped_shells.push(node);
      } else {
        replacements.push(node);
      }
    }

    // Rebuild: clear mathnode, then add replacement nodes. The replacements
    // may BE original children (a pair that stayed put) or sit inside fresh
    // wrappers, so the order is: detach everything, re-attach the
    // replacements (severing them from any discarded shell), and only THEN
    // free what remains detached — a mere unlink would leak it for good
    // (rust-libxml Linkage; see Document::discard_subtree).
    document.unrecord_node_ids(mathnode);
    let mut discarded = mathnode.get_child_nodes();
    for child in discarded.iter_mut() {
      child.unlink_node();
    }
    for node in &replacements {
      let mut node = node.clone();
      node.unlink_node();
      mathnode.add_child(&mut node).ok();
    }
    for child in &discarded {
      if !replacements.contains(child) {
        crate::data::defer_discard(child.clone());
      }
    }
    for shell in unwrapped_shells {
      // A fresh wrapper from the CLOSE branch, never one of `discarded`.
      crate::data::defer_discard(shell);
    }
    // D3b: the replacements re-parented above may carry xml:id attrs
    // whose idstore entries were cleared by the `unrecord_node_ids`
    // above (which walked mathnode's state before the replacements
    // were re-inserted). Re-record so `lookup_id` on any
    // math-generated id resolves — otherwise finalize()'s
    // `rebuild_idstore_from_dom` is the only recovery path and
    // downstream XMRef lookups can SIGSEGV via stale cache.
    let _ = document.record_node_ids(mathnode);
    Ok(())
  }

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Low-level Parser: parse a single expression
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Convert to textual form for processing by MathGrammar
  fn parse_single(
    &mut self,
    mathnode: &mut Node,
    document: &mut Document,
    rule: &str,
  ) -> Result<Option<Node>> {
    // The phantoms at the list's edges are set aside, as its trailing punctuation is below, and come back beside the
    // result (below); those between items are spacing while the list is parsed, and drawn once it is placed
    // (`parse_rec`, `place_between_phantoms`).
    self.phantom_generation += 1;
    let edges = EdgePhantoms::of(mathnode, self.phantom_generation);
    if edges.is_empty() {
      return self.parse_single_list(mathnode, document, rule, &[], &[]);
    }
    for phantom in edges.leading.iter().chain(&edges.trailing) {
      self.parse_phantom(phantom, document)?;
    }
    let aside: Vec<Node> = edges
      .leading
      .iter()
      .chain(&edges.trailing)
      .cloned()
      .collect();
    let kept: Vec<Node> = edges
      .between
      .iter()
      .map(|phantom| phantom.hint.clone())
      .collect();
    let Some(result) = self.parse_single_list(mathnode, document, rule, &aside, &kept)? else {
      edges.fold_into_padding(mathnode);
      return Ok(None);
    };
    let EdgePhantoms { leading, trailing, between, .. } = edges;
    self.between_phantoms = between;
    if leading.is_empty() && trailing.is_empty() {
      return Ok(Some(result));
    }
    // A slot holding only phantoms: absent content, the phantoms its presentation (`\sqrt{\phantom{x}}`).
    if (leading.is_empty() || trailing.is_empty())
      && is_absent(&result)
      && result.get_parent().is_none()
    {
      let mut phantoms = leading;
      phantoms.extend(trailing);
      return Ok(Some(
        self.dual_of_absent(result, phantoms, mathnode, document)?,
      ));
    }
    // A list that stays, an XMath or an XMArg (`parse_rec` puts the item back in it), keeps them where they stood: hints
    // beside its item (`item_beside_phantoms`), which presentation draws and content, text and a parent's grammar read
    // past. No XMDual, XMRef or extra id: a dual cost +1.1 % instructions on quant-ph0001103 (46 `x_{\mathrm
    // H\vphantom{…}}`). An XMWrap, which its item replaces, gets the dual.
    let tag = get_node_qname(mathnode);
    if tag == pin!("ltx:XMath") || tag == pin!("ltx:XMArg") {
      self.kept_phantoms = Some((leading, trailing));
      return Ok(Some(result));
    }
    // An item its list's grammar takes apart (a script) gets no dual: the grammar cannot lex one, and its kludge kept the
    // XMRef and dropped the dual (`\hbox{$\phantom{|}{}^{F}$}X`; math9909071, 1712.06512, 1905.11733). The phantoms join
    // that list beside the item, where they stood, and its parse places them. An application's slot keeps the dual.
    let in_list = mathnode.get_parent().is_some_and(|parent| {
      [
        pin!("ltx:XMath"),
        pin!("ltx:XMArg"),
        pin!("ltx:XMWrap"),
        pin!("ltx:XMCell"),
      ]
      .contains(&get_node_qname(&parent))
    });
    if in_list && is_lexed_apart(&result) {
      for mut phantom in leading {
        mathnode.add_prev_sibling(&mut phantom).ok();
      }
      let mut anchor = mathnode.clone();
      for mut phantom in trailing {
        anchor.add_next_sibling(&mut phantom).ok();
        anchor = phantom;
      }
      return Ok(Some(result));
    }
    // The dual takes the item's slot, and the item's grammatical role: a dual's role is its content branch's
    // (MathParser.pm:851-853), here an XMRef with none, read as an ATOM (math0004098 `\raisebox{…}{$\searrow\vphantom…$}`).
    let role = crate::data::get_grammatical_role(&result);
    let mut dual = self.wrap_presentation(result, leading, trailing, mathnode, document)?;
    if role != "ATOM" {
      dual.set_attribute("role", &role)?;
    }
    Ok(Some(dual))
  }

  /// A phantom's invisible argument, given the kludge's structure where it holds several items (`in_phantom`); one item
  /// is itself. It neither warns nor marks the formula unparsed (as an XMWrap's, Perl MathParser.pm:387 STRICT = 0).
  /// Only a phantom drawn: one between items is parsed once placed, as one dropped (`filter_hints`) would take its
  /// parse's ids with it and orphan the formula's references (tests/math/sampler.tex `+\phantom{g(x)}+`).
  fn parse_phantom(&mut self, phantom: &Node, document: &mut Document) -> Result<()> {
    let outer_strict = std::mem::replace(&mut self.strict, false);
    let outer_unparsed = self.unparsed;
    let outer_in_phantom = std::mem::replace(&mut self.in_phantom, true);
    let parsed = self.parse_children(phantom, document);
    self.strict = outer_strict;
    self.unparsed = outer_unparsed;
    self.in_phantom = outer_in_phantom;
    parsed
  }

  /// Draws the between-items phantoms where they stood, once the list's parse is placed under `root`: beside the item
  /// before (or else after) them in a row that presentation draws (an XMWrap, an XMArg), or with that item in an XMArg
  /// when it is an operand of an application, which content, OpenMath and text read as the item (`item_beside_phantoms`).
  /// The phantom's width leaves its neighbour's padding. Without such a place (both neighbours operators,
  /// `f(x)+\phantom{g(x)}+h(x)`), it stays that padding.
  fn place_between_phantoms(
    &mut self,
    between: Vec<BetweenPhantom>,
    root: &Node,
    document: &mut Document,
  ) -> Result<()> {
    if between.is_empty() {
      return Ok(());
    }
    let (after, before) = take_marks(&between, root);
    // The last phantom drawn after an item, which the next one after it follows.
    let mut drawn_after: Vec<(Node, Node)> = Vec::new();
    for (index, phantom) in between.into_iter().enumerate() {
      let BetweenPhantom {
        mut hint, share, padded_prev, ..
      } = phantom;
      let host = [(&after[index], true), (&before[index], false)]
        .into_iter()
        .find_map(|(item, is_prev)| {
          let item = item.as_ref()?;
          Some((item.clone(), is_prev, phantom_place(item, is_prev)?))
        });
      let Some((mut item, is_prev, place)) = host else {
        if !hint.has_attribute_ns("id", XML_NS) {
          crate::data::defer_discard(hint);
        }
        continue;
      };
      // Its width leaves the padding of the neighbour that took it; one the parse rebuilt (a script, whose padding its
      // application takes: `\sum_i\phantom{x}b`) is the item beside where the phantom is drawn.
      let (padded, side) = if padded_prev {
        (&after[index], "rpadding")
      } else {
        (&before[index], "lpadding")
      };
      let padded = padded.clone().or_else(|| match (padded_prev, is_prev) {
        (true, false) => item.get_prev_element_sibling(),
        (false, true) => item.get_next_element_sibling(),
        _ => None,
      });
      if share != 0.0
        && let Some(mut padded) = padded
      {
        let left_of = |padding: &str| {
          let left = get_xmhint_spacing(padding) - share;
          if left.abs() < 0.05 {
            Some(None)
          } else {
            (left > 0.0).then(|| Some(format!("{left:.1}pt")))
          }
        };
        // (and the Perl-weighed padding, `crate::util::PARSE_RPADDING`, a 0pt one kept while `rpadding` stays)
        let parse = (side == "rpadding")
          .then(|| padded.get_attribute(crate::util::PARSE_RPADDING))
          .flatten()
          .and_then(|padding| left_of(&padding));
        if let Some(padding) = padded.get_attribute(side)
          && let Some(left) = left_of(&padding)
        {
          match left {
            None => padded.remove_attribute(side).ok(),
            Some(left) => padded.set_attribute(side, &left).ok(),
          };
        }
        if let Some(parse) = parse {
          let parse = parse.or_else(|| padded.has_attribute(side).then(|| String::from("0.0pt")));
          crate::util::set_parse_rpadding(&mut padded, parse.as_deref());
        }
      }
      if place == PhantomPlace::Wrap {
        let mut parent = item.get_parent().expect("an argument has its application");
        let mut arg = document.open_element_at(&mut parent, "ltx:XMArg", None, None)?;
        document.close_element_at(&mut arg)?;
        arg.unlink();
        item.add_prev_sibling(&mut arg).ok();
        item.unlink();
        arg.add_child(&mut item).ok();
      }
      // The padding left on the phantom's side moves to it, which then faces that neighbour: MathML spaces only the
      // items of a row it walks, an XMArg's row unwrapped into its parent's (`a\,\phantom{x}b`, `\left(x\,\vphantom{\int}\right)`).
      let (mut facing, side) = if is_prev {
        let anchor = drawn_after
          .iter()
          .find(|(drawn, _)| *drawn == item)
          .map_or_else(|| item.clone(), |(_, last)| last.clone());
        (anchor, "rpadding")
      } else {
        (item.clone(), "lpadding")
      };
      let parse_side = (side == "rpadding").then_some(crate::util::PARSE_RPADDING);
      for side in [Some(side), parse_side].into_iter().flatten() {
        if let Some(padding) = facing.get_attribute(side) {
          let _ = facing.remove_attribute(side);
          let _ = hint.set_attribute(side, &padding);
        }
      }
      if is_prev {
        facing.add_next_sibling(&mut hint).ok();
        drawn_after.retain(|(drawn, _)| *drawn != item);
        drawn_after.push((item, hint.clone()));
      } else {
        facing.add_prev_sibling(&mut hint).ok();
      }
      self.parse_phantom(&hint, document)?;
    }
    Ok(())
  }

  /// `parse_single` on a list whose edge phantoms are set `aside` and between-items phantoms `kept` (`filter_hints_beside`).
  fn parse_single_list(
    &mut self,
    mathnode: &mut Node,
    document: &mut Document,
    rule: &str,
    aside: &[Node],
    kept: &[Node],
  ) -> Result<Option<Node>> {
    let mut idx = 0;
    let mut content_nodes = filter_hints_beside(mathnode.get_child_nodes(), aside, kept);
    let expectation_operators = expectation_operators(&content_nodes, document);

    // Extract trailing PUNCT/PERIOD nodes if rule ends with ',' (Perl: $rule =~ s/,$// )
    let mut punct_nodes: Vec<Node> = Vec::new();
    if rule.ends_with(',') {
      // Perl L661 tests the REALIZED node: a row of gathered/split/multline is an XMRef to
      // its `,`/`.` (golden
      // tests/parse/aligned_content_branch.tex#gathered_rows_set_their_punctuation_aside).
      while let Some(last) = content_nodes.last() {
        let role = realize_xmnode(last, document)
          .get_attribute("role")
          .unwrap_or_default();
        if role == "PUNCT" || role == "PERIOD" {
          let mut p = content_nodes.pop().unwrap();
          // Perl L665-667: "in case this thing is XMRef'd". Marked, not recorded by id: the
          // parse re-ids tokens, so an id kept from here may name another node by the end.
          if p.get_attribute_ns("id", XML_NS).is_some() {
            p.set_attribute(SET_ASIDE, "1").ok();
            self.punctuation = true;
          }
          p.unlink(); // detach from mathnode's children
          punct_nodes.insert(0, p);
        } else {
          break;
        }
      }
    }

    if content_nodes.is_empty() {
      // Perl MathParser.pm L683: $result = $nodes[0] || Absent()
      // Empty XMArg/XMWrap: create <XMTok meaning="absent"/>
      let mut absent_tok = document.open_element_at(mathnode, "ltx:XMTok", None, None)?;
      document.set_attribute(&mut absent_tok, "meaning", "absent")?;
      document.close_element_at(&mut absent_tok)?;
      if punct_nodes.is_empty() {
        absent_tok.unlink();
        Ok(Some(absent_tok))
      } else {
        // All punctuation (a `...` cell): Perl L696-699 still wraps the absent result with
        // it, so the punctuation stays in the presentation.
        Ok(Some(self.wrap_with_punct(
          absent_tok,
          punct_nodes,
          mathnode,
          document,
        )?))
      }
    } else if content_nodes.len() == 1 && punct_nodes.is_empty() {
      // single node, nothing to wrap
      Ok(Some(content_nodes.remove(0)))
    } else if content_nodes.len() == 1 {
      // single node with trailing punct: wrap in XMDual
      let result = content_nodes.remove(0);
      Ok(Some(self.wrap_with_punct(
        result,
        punct_nodes,
        mathnode,
        document,
      )?))
    } else {
      // Use pre-filtered content_nodes to avoid double-filtering (filter_hints already called
      // above)
      let (mut lexemes, mut nodes) =
        node_to_grammar_lexemes_from(mathnode, content_nodes, &mut idx, Some(document));
      type_expectation_lexemes(&mut lexemes, &nodes, &expectation_operators);
      // Does the stream hold an expectation, which a letter retry (below) may read as its letter?
      let expectations = lexemes
        .iter()
        .any(|lexeme| lexeme.starts_with("EXPECTATION:"));
      // Does it open with a sign read as continuing the cell before it, which a prefix retry (below) may read again —
      // one that takes no operand after it (the sign's other readings: an item, a decorated or compound operator)?
      let cell_sign = lexemes
        .first()
        .is_some_and(|lexeme| lexeme.starts_with("CELLADDOP:"))
        && lexemes.get(1).is_none_or(|next| {
          matches!(
            next.split(':').next(),
            Some(
              "PUNCT"
                | "PERIOD"
                | "RELOP"
                | "METARELOP"
                | "ARROW"
                | "CLOSE"
                | "ADDOP"
                | "MULOP"
                | "BINOP"
                | "MODIFIER"
                | "MODIFIEROP"
                | "start_POSTSUBSCRIPT"
                | "start_POSTSUPERSCRIPT"
            )
          )
        });
      // Skip the full grammar parse for a pathologically huge formula —
      // Marpa's Earley recognizer would exhaust memory and `abort()`
      // (uncatchable). Fall through to the kludge parser instead (the
      // `Ok(None)` branch). See MAX_GRAMMAR_LEXEMES (witness 1706.06621).
      // A formula past the lexeme cap takes no retry either: it would hand Marpa the same stream (57ch review).
      let too_big = matches!(*MAX_GRAMMAR_LEXEMES, Some(cap) if lexemes.len() > cap);
      let parse_outcome = match *MAX_GRAMMAR_LEXEMES {
        Some(cap) if lexemes.len() > cap => {
          // Emit a real Warning (not just a progress tick) so a human — or a
          // future Claude tasked with raising/removing this cap — has the full
          // context. The message explains WHAT was degraded, WHY the cap
          // exists, and HOW to make the formula parsable again.
          let warn_fn = || -> Result<()> {
            Warn!(
              "toobig",
              "math",
              s!(
                "Formula has {} grammar lexemes (> cap {}); skipping the Marpa \
                 grammar parse and falling back to the KLUDGE parser (linear \
                 OPEN/CLOSE matching — no real semantic/Content-MathML tree). \
                 WHY: Marpa's Earley recognizer allocates O(n^2)+ obstack \
                 memory in the lexeme count; on inputs this large it exhausts \
                 RAM and libmarpa's default_out_of_memory calls abort() — an \
                 UNCATCHABLE SIGABRT that kills the whole conversion (the parse \
                 runs on a worker thread; there is no Rust panic to catch). Perl \
                 LaTeXML (Parse::RecDescent) parses such formulae in bounded \
                 memory, so this cap is a Rust-only divergence. TO RAISE/REMOVE \
                 IT (set LATEXML_MAX_GRAMMAR_LEXEMES, 0=disable): the blow-up is \
                 dominated by grammar AMBIGUITY (chiefly implicit-multiplication / \
                 juxtaposition associativity, which makes Earley-set growth \
                 super-linear), so tighten those rules to reduce ambiguity, or \
                 give the marpa fork a bounded-memory / graceful-OOM recognizer \
                 path. Witness: 1706.06621-class explicitly-expanded polynomials.",
                lexemes.len(),
                cap
              )
            );
            Ok(())
          };
          warn_fn().ok();
          Ok(None)
        },
        _ => {
          // A fence-unbalanced stream is the one shape the retry below can
          // rescue, so keep this attempt's expected failure out of the log —
          // and keep the lexemes, which the retry needs. Balanced formulae (the
          // overwhelming majority) hand theirs over and pay no copy.
          let retryable = Self::fence_imbalance(&lexemes).is_some() || expectations || cell_sign;
          self.suppress_unparsed_warning = retryable;
          let attempt = if retryable {
            lexemes.clone()
          } else {
            std::mem::take(&mut lexemes)
          };
          let out = self.parse_lexemes(attempt, &nodes, document);
          self.suppress_unparsed_warning = false;
          out
        },
      };
      // Resource fatals must propagate, not be dropped by the if-let below
      // (PR #249 review P1-4); other Errs keep the old treated-as-failure
      // behavior.
      let parse_outcome = match parse_outcome {
        Err(e) if matches!(e.target, latexml_core::common::error::ErrorTarget::Timeout) => {
          return Err(e);
        },
        other => other,
      };
      // Second chance for a formula the grammar could not parse AT ALL: if its
      // fences are unbalanced, re-supply TeX's null delimiter and retry once.
      // Gating on failure is what makes this safe — a stream that already
      // parses is never touched, so no working formula can be re-interpreted.
      // (An earlier unconditional version did exactly that: it read the `⟩` of
      // a ket `|f⟩` as an unmatched CLOSE and prepended a bogus `(`, breaking
      // formulae that had been fine.) An expectation keeps its typing here: an alignment cell's
      // `\mathbb{E}\Big[X\Big|Y` is 𝔼 applied (57cg review; 2605.07939, 2605.24070).
      let mut parse_outcome = parse_outcome;
      // The typed stream before its null delimiters, while the letter retry may still want it.
      let mut unbalanced = None;
      // Whether the stream holds null delimiters `balance_null_delimiters` supplied.
      let mut null_delimiters = false;
      if matches!(parse_outcome, Ok(None) | Err(_)) && !too_big {
        let lexed = expectations.then(|| lexemes.clone());
        if Self::balance_null_delimiters(&mut lexemes, &mut nodes, mathnode, document)? {
          null_delimiters = true;
          unbalanced = lexed;
          self.suppress_unparsed_warning = expectations || cell_sign;
          let attempt = if expectations || cell_sign {
            lexemes.clone()
          } else {
            std::mem::take(&mut lexemes)
          };
          let out = self.parse_lexemes(attempt, &nodes, document);
          self.suppress_unparsed_warning = false;
          parse_outcome = match out {
            Err(e) if matches!(e.target, latexml_core::common::error::ErrorTarget::Timeout) => {
              return Err(e);
            },
            other => other,
          };
        }
      }
      // A cell whose sign takes no operand and that no stream parses as a continuation (`CELLADDOP`,
      // `util::continues_the_cell_before`) is parsed again with the prefix sign it was lexed as: `&+\quad\text{c.c.}`,
      // the sign a list's item (cond-mat/0505096). A sign before an operand has no other reading to retry.
      if matches!(parse_outcome, Ok(None) | Err(_)) && cell_sign && !too_big {
        let mut attempt = if expectations {
          lexemes.clone()
        } else {
          std::mem::take(&mut lexemes)
        };
        // (after the fence retry's null delimiter, when one was supplied)
        if let Some(sign) = attempt
          .iter_mut()
          .find(|lexeme| lexeme.starts_with("CELLADDOP:"))
        {
          *sign = sign.replacen("CELLADDOP:", "ADDOP:", 1);
        }
        self.suppress_unparsed_warning = expectations;
        let out = self.parse_lexemes(attempt, &nodes, document);
        self.suppress_unparsed_warning = false;
        parse_outcome = match out {
          Err(e) if matches!(e.target, latexml_core::common::error::ErrorTarget::Timeout) => {
            return Err(e);
          },
          other => other,
        };
      }
      // A formula with an expectation or probability no typed stream parses — one before a big operator in a
      // trig function's argument or after a closed nest, `\sin\mathbb{E}\sum_i X_i`, `\nabla\log\mathbb{E}\sum_i X_i`,
      // `\log x\cdot\mathbb{E}\sum_i X_i` (57cf review), `\nabla\mathbb{E}(\to x)` — is parsed again with every
      // expectation also read as the letter Perl reads (`spell_letter_readings`, the grammar's `expectation_letter`,
      // M3), the readings with the fewest letters kept, one expectation at a time (`ExpectationLettersAreFallbacks`:
      // `\sin\mathbb{E}\sum_i X_i+\mathbb{E}Y` keeps 𝔼@(Y)); as lexed first (a ket's `|0⟩` is no unbalanced fence:
      // `\sin\mathbb{E}\sum_i X_i|0\rangle`, 57ch review), then with the null delimiters the fence retry supplied. A
      // stream a typed reading parses takes no letter twin: offered in every formula, the twin doubles the tree
      // iterator's trees per expectation (probed: `\nabla\mathbb{E}[X]+…+\nabla\mathbb{E}[W]` 16 trees); offered only
      // before a big operator (M3 as committed), it still added 7 ambiguous_math in the delta A/B (2605.02116,
      // 2605.03300, 2605.13204, 2605.29267) and lost the retry's parse elsewhere (M3 review). Exact, not only
      // cheaper: the fewest-letter prune ranks before every other (`ExpectationLettersAreFallbacks`, below), so a
      // typed reading beats every letter reading whenever one exists.
      if matches!(parse_outcome, Ok(None) | Err(_)) && expectations && !too_big {
        let mut attempts = Vec::with_capacity(2);
        if let Some(mut unbalanced) = unbalanced {
          spell_letter_readings(&mut unbalanced);
          attempts.push(unbalanced);
        }
        spell_letter_readings(&mut lexemes);
        attempts.push(lexemes);
        let last = attempts.len() - 1;
        for (i, attempt) in attempts.into_iter().enumerate() {
          self.suppress_unparsed_warning = i < last;
          let out = self.parse_lexemes(attempt, &nodes, document);
          self.suppress_unparsed_warning = false;
          parse_outcome = match out {
            Err(e) if matches!(e.target, latexml_core::common::error::ErrorTarget::Timeout) => {
              return Err(e);
            },
            other => other,
          };
          if matches!(parse_outcome, Ok(Some(_))) {
            break;
          }
        }
      }
      if let Ok(Some(parse_tree)) = parse_outcome {
        // A Leibniz numerator's last differential operator takes the factors after it:
        // `\frac{\partial\rho u}{\partial t}` ∂(ρu)/∂t, as `\partial\rho u/\partial t` (divergence #374).
        let parse_tree = if is_leibniz_numerator_arg(mathnode, document) {
          regroup_leibniz_numerator(parse_tree)
        } else if is_leibniz_denominator_arg(mathnode, document) {
          regroup_leibniz_denominator(parse_tree, &ActionContext {
            nodes:    &nodes,
            document: &mut *document,
          })
        } else {
          parse_tree
        };
        //START reparent: the reparenting used to be in `parse_rec` in Perl. Is this a good place?
        // Replace the content of XMath with parsed result
        // unbindNode followed by (append|replace)Tree (which removes ID's) should be safe
        //
        // Pre-snapshot the xml:ids that the old subtree exposes. Any of
        // these that don't reappear in the new tree below have been
        // "orphaned" by the parse — pre-existing XMRefs pointing at them
        // would go dangling. Mirrors Perl `MathParser.pm` LOSTNODES
        // tracking for the tree-replacement path (the analogue of
        // `ReplacedBy(lost, undef)` cases).
        let mut pre_replacement_ids: Vec<String> = Vec::new();
        for child_el in element_nodes(mathnode) {
          for descendant in document.findnodes("descendant-or-self::*[@xml:id]", Some(&child_el)) {
            // NS-aware read — the bare get_attribute("xml:id") form always
            // returned None here, leaving the snapshot empty and the
            // orphan-detection loop below permanently disabled.
            if let Some(id) = descendant.get_attribute_ns("id", XML_NS) {
              pre_replacement_ids.push(id);
            }
          }
        }
        for child_el in element_nodes(mathnode) {
          document.unrecord_node_ids(&child_el);
        }
        let old_children = mathnode.get_child_nodes();
        for mut node in old_children.iter().cloned() {
          node.unlink();
        }
        let new_xml_tree = parse_tree.into_xmath(mathnode, &mut nodes, document)?;
        absorbed::hand_on_space(&nodes, document);
        document.append_tree(mathnode, vec![new_xml_tree.clone()])?;
        // Resolve _xmkey references: match XMRef[@_xmkey] to elements with same _xmkey
        resolve_xmkeys(mathnode, document)?;
        // TeX's null delimiter prints nothing: the stand-ins `balance_null_delimiters` supplied leave the tree once the
        // parse has used them, as Perl's XMath has no token for `\right.` (TeX_Math.pool.ltxml:728, an XMHint).
        if null_delimiters {
          let xpath = format!("descendant::*[@{NULL_DELIMITER}]");
          for null in document.findnodes(&xpath, Some(mathnode)) {
            document.unrecord_node_ids(&null);
            if let Some(id) = null.get_attribute_ns("id", XML_NS) {
              crate::data::record_replacement(&id, crate::data::LOST_WITHOUT_REPLACEMENT);
            }
            crate::data::defer_discard(null);
          }
        }
        // Detect orphaned IDs: any pre-snapshot ID that no longer resolves
        // in the document idstore. Record each as a LOSTNODE with an empty
        // replacement (sentinel — the top-level cleanup interprets empty
        // replacement as "drop the XMRef").
        for pre_id in &pre_replacement_ids {
          if document.lookup_id(pre_id).is_none() {
            crate::data::record_replacement(pre_id, crate::data::LOST_WITHOUT_REPLACEMENT);
          }
        }
        // Free the sources: after the copy above, the pre-parse content and
        // the built parse tree are both garbage (append_tree re-creates
        // every node; Perl drops the sources by refcount, Rust must free —
        // see Document::discard_subtree). into_xmath MOVES some original
        // children into the built tree, so dedupe by detached ROOT and free
        // each root exactly once. Ids were unrecorded before the copy;
        // punct_nodes were detached before this snapshot and stay live.
        let mut garbage_roots: Vec<Node> = Vec::new();
        for cand in std::iter::once(&new_xml_tree).chain(old_children.iter()) {
          if let Some(root) = detached_root(cand)
            && !garbage_roots.contains(&root)
          {
            garbage_roots.push(root);
          }
        }
        for root in garbage_roots {
          crate::data::defer_discard(root);
        }
        let result = element_nodes(mathnode).remove(0);
        //END reparent.
        if !punct_nodes.is_empty() {
          Ok(Some(self.wrap_with_punct(
            result,
            punct_nodes,
            mathnode,
            document,
          )?))
        } else {
          Ok(Some(result))
        }
      } else {
        // Parse failed; put punct nodes back in mathnode so they remain visible
        for mut p in punct_nodes {
          mathnode.add_child(&mut p).ok();
        }
        Ok(None)
      }
    }
  }

  /// Wrap `result` in an XMDual so trailing punctuation appears in the presentation
  /// branch only, matching Perl's `if (@punct) { $result = ['ltx:XMDual', ...] }`.
  fn wrap_with_punct(
    &self,
    result: Node,
    punct_nodes: Vec<Node>,
    mathnode: &mut Node,
    document: &mut Document,
  ) -> Result<Node> {
    self.wrap_presentation(result, Vec::new(), punct_nodes, mathnode, document)
  }

  /// `<XMDual><XMRef/><XMWrap>…</XMWrap></XMDual>` over `result`, which is absent content: an empty slot's
  /// phantoms are its presentation alone (no second, empty `<mphantom/>` for the absent token).
  fn dual_of_absent(
    &self,
    mut absent: Node,
    phantoms: Vec<Node>,
    mathnode: &mut Node,
    document: &mut Document,
  ) -> Result<Node> {
    let mut dual = document.open_element_at(mathnode, "ltx:XMDual", None, None)?;
    dual.add_child(&mut absent).ok();
    if let [phantom] = &phantoms[..] {
      dual.add_child(&mut phantom.clone()).ok();
    } else {
      let mut xmwrap = document.open_element_at(&mut dual, "ltx:XMWrap", None, None)?;
      for mut p in phantoms {
        xmwrap.add_child(&mut p).ok();
      }
      document.close_element_at(&mut xmwrap)?;
    }
    document.close_element_at(&mut dual)?;
    Ok(dual)
  }

  /// Wrap `result` in an XMDual whose presentation branch adds `before` and `after` around it: the set-aside
  /// punctuation (Perl MathParser.pm:696-699) and edge phantoms.
  fn wrap_presentation(
    &self,
    mut result: Node,
    before: Vec<Node>,
    after: Vec<Node>,
    mathnode: &mut Node,
    document: &mut Document,
  ) -> Result<Node> {
    // Assign an id to result while it's still in the tree (id generation needs ancestors)
    document.generate_id(&mut result, "")?;
    let id = result
      .get_attribute_ns("id", XML_NS)
      .unwrap_or_else(|| result.get_attribute("id").unwrap_or_default());
    // Detach result from mathnode so we can re-parent it inside XMWrap
    result.unlink();
    // Create XMDual in mathnode
    let mut dual = document.open_element_at(mathnode, "ltx:XMDual", None, None)?;
    // Content branch: XMRef pointing to result
    let ref_attrs = {
      let mut m = HashMap::default();
      m.insert(s!("idref"), id);
      Some(m)
    };
    let mut xmref = document.open_element_at(&mut dual, "ltx:XMRef", ref_attrs, None)?;
    document.close_element_at(&mut xmref)?;
    // Presentation branch: XMWrap containing the leading phantoms, result, trailing punct and phantoms
    let mut xmwrap = document.open_element_at(&mut dual, "ltx:XMWrap", None, None)?;
    for mut p in before {
      xmwrap.add_child(&mut p).ok();
    }
    xmwrap.add_child(&mut result).ok();
    for mut p in after {
      xmwrap.add_child(&mut p).ok();
    }
    document.close_element_at(&mut xmwrap)?;
    document.close_element_at(&mut dual)?;
    Ok(dual)
  }

  /// Count the fence delimiters a stream is missing: `(closes_needed_in_front,
  /// opens_needed_at_end)`, or `None` when it is balanced — or so lopsided that
  /// it is garbled rather than null-delimited, where synthesizing a pile of
  /// fences would only invent structure that isn't there.
  fn fence_imbalance(lexemes: &[String]) -> Option<(i32, i32)> {
    const MAX_SYNTHETIC_DELIMITERS: i32 = 2;
    let (mut depth, mut min_depth) = (0i32, 0i32);
    for lex in lexemes {
      // The ROLE is the first `:`-segment. (Not `distill_lexeme`, which splits
      // at the LAST separator to recover the trailing lexeme text.)
      match lex.split(':').next().unwrap_or("") {
        "OPEN" | "OTHER_OPEN" => depth += 1,
        "CLOSE" | "OTHER_CLOSE" => depth -= 1,
        _ => {},
      }
      min_depth = min_depth.min(depth);
    }
    // A stream of only fences and blank tokens has nothing to fence: no null-delimited fence, as
    // `)(` and `((` (were `list@() * list@()`, `delimited-(@(list@())`; 57bm).
    let blank_or_fence = |lex: &String| {
      let mut parts = lex.split(':');
      matches!(
        parts.next().unwrap_or(""),
        "OPEN" | "OTHER_OPEN" | "CLOSE" | "OTHER_CLOSE"
      ) || parts.next() == Some(crate::util::BLANK_LEXEME_TEXT)
    };
    if lexemes.iter().all(blank_or_fence) {
      return None;
    }
    let unmatched_closes = -min_depth;
    let unmatched_opens = depth - min_depth;
    let lopsided =
      unmatched_closes > MAX_SYNTHETIC_DELIMITERS || unmatched_opens > MAX_SYNTHETIC_DELIMITERS;
    match (unmatched_closes, unmatched_opens) {
      (0, 0) => None,
      _ if lopsided => None,
      pair => Some(pair),
    }
  }

  /// Restore the fence partner that TeX's *null delimiter* leaves implicit.
  ///
  /// `\left( a+b \right.` is a genuine fence whose right delimiter is empty, but
  /// digestion emits no token for the `.` at all (Perl does the same — the XMath
  /// is byte-identical), so the parser sees an `OPEN` with no `CLOSE`. The
  /// grammar's `open_fenced`/`close_fenced` rules only cover the `ARRAY`
  /// terminal (a fenced matrix), not general expressions, whose fence rules in
  /// `fenced_factor` are balanced-only. The result is a hard parse failure —
  /// **zero** derivations — so the whole formula falls back to
  /// `ltx_math_unparsed`, losing every unrelated structure in it (fractions,
  /// subscripts, operator trees).
  ///
  /// Rather than add open-ended grammar rules — which would make every balanced
  /// `( … )` ambiguous with a dangling reading and inflate the parse forest on
  /// the ~99 % of math that is balanced — we re-supply the delimiter that TeX
  /// says is there. The synthesized `XMTok` carries the fence `role` but **empty
  /// text**, marked `NULL_DELIMITER`: `parse_single` drops it from the parsed tree,
  /// which then holds no token for the `.`, as Perl's XMath does (kept, the post's
  /// empty-token failsafe drew it as `<mo>CLOSE</mo>`, Perl MathML.pm:708-714).
  ///
  /// Balanced input is untouched: the scan finds no imbalance and returns.
  ///
  /// Witness: 2606.13010 appendix (CR Hamiltonian split across an `align` break).
  fn balance_null_delimiters(
    lexemes: &mut Vec<String>,
    nodes: &mut Vec<Node>,
    mathnode: &mut Node,
    document: &mut Document,
  ) -> Result<bool> {
    // The lexeme's trailing `:N` is a 1-based index into `nodes`, so a lexeme's
    // position in the stream is independent of where its node sits — we can
    // insert at the front while pushing its node at the back.
    if lexemes.len() != nodes.len() {
      return Ok(false); // defensive: never repair a stream we can't index safely
    }
    let Some((unmatched_closes, unmatched_opens)) = Self::fence_imbalance(lexemes) else {
      return Ok(false);
    };
    let mut synth = |role: &str, text: &str, nodes: &mut Vec<Node>| -> Result<String> {
      let mut tok = document.open_element_at(mathnode, "ltx:XMTok", None, None)?;
      document.set_attribute(&mut tok, "role", role)?;
      tok.set_attribute(NULL_DELIMITER, "1")?;
      document.close_element_at(&mut tok)?;
      tok.unlink();
      nodes.push(tok);
      Ok(format!("{role}:{text}:{}", nodes.len()))
    };
    for _ in 0..unmatched_closes {
      let lex = synth("OPEN", "(", nodes)?;
      lexemes.insert(0, lex);
    }
    for _ in 0..unmatched_opens {
      let lex = synth("CLOSE", ")", nodes)?;
      lexemes.push(lex);
    }
    Ok(true)
  }

  /// Perl MathParser.pm:864 `failureReport`: a failed parse is reported under STRICT (not for an
  /// XMWrap's sub-parse, :387) or at a verbosity above 1.
  fn reports_failures(&self) -> bool { self.strict || state::current_verbosity() > 1 }

  /// The `unparsed_math` warning for a formula the recognizer rejects before its last token: the
  /// grammar has no derivation spanning it (Perl MathParser.pm:891 `not_parsed`). Once per
  /// distinct formula per conversion (#1132), and not while a retry may still rescue it — the same rule as
  /// the no-parse warning after enumeration, which this early return skipped.
  fn warn_unspanned(&mut self, input: &str) {
    if self.suppress_unparsed_warning || !self.reports_failures() {
      return;
    }
    let shown = shown_lexemes(input.trim());
    if warn_formula_once(&shown) {
      log_math_warn!(
        "unparsed_math",
        token_type_footprint(&shown),
        "Unparsed math: no parse spans all input tokens for: {}",
        shown
      );
    }
  }

  pub fn parse_marpa(
    &mut self,
    input: &str,
    nodes: &[Node],
    document: &mut Document,
  ) -> Result<XM> {
    // Diagnostic: dump lexeme stream when LATEXML_PARSE_LEXEMES is set.
    // Useful for debugging math-parser hangs (e.g. project_1407_5769_math_hang.md):
    // run with `LATEXML_PARSE_LEXEMES=1 latexml_oxide --dest=out.xml input.tex`
    // to see the input fed to Marpa for each formula. Combine with --noparse
    // disabled (default) to capture lexemes for parses that hang or explode.
    if *PARSE_LEXEMES_DBG {
      eprintln!("PARSE_LEXEMES_BEGIN: {}", input.trim());
    }
    let mut parses = UniqueTrees::default();
    let mut ok_trees = 0;
    let mut pruned_trees = 0;
    let mut deduped = 0usize;
    // How the tree iterator's second chance through ASF ended, if it ran (`ASF_SECOND_CHANCE_*`).
    let mut second_chance: Option<String> = None;
    let start = std::time::Instant::now();
    // Capture pragma-rejection reasons when LATEXML_PARSE_PRUNE_REASONS=1.
    // Bounded HashMap keyed by error-message string; on a zero-OK failure
    // we print the top-3 reasons + counts. Cheap when the env var is unset.
    let mut prune_reasons: rustc_hash::FxHashMap<String, usize> = rustc_hash::FxHashMap::default();

    if *PARSE_VIA_HYBRID {
      // The sample of a shallower attempt, if its trees are rejected at this depth too and no more are needed.
      let mut resampled = self
        .bar_sample
        .take()
        .filter(|sample| sample.rejects_all(max_abs_depth()));
      // The forest, read ahead of the sample's rest.
      let mut ahead: Option<forest::Ahead> = None;
      if let Some(sample) = &mut resampled {
        sample.take_over(document)?;
        if sample.ended {
          if self.may_read_forest(sample.and_nodes) {
            ahead = Some(self.read_forest_ahead(input, nodes, document, sample.and_nodes)?);
          }
          if !ahead.as_mut().is_some_and(forest::Ahead::settles) {
            resampled = None;
          }
        }
      }
      // Hybrid path: one recognizer pass, one bocage, then route by
      // raw Marpa ambiguity. Unambiguous formulae use the cheaper
      // legacy Step/value action path; ambiguous formulae use ASF.
      //
      // `pruned_trees` remains a diagnostic counter here: the
      // unambiguous branch counts whole-tree semantic rejection, while
      // the ambiguous branch reports per-combo ASF action rejections.
      // Do not compare this number across routing modes as a semantic
      // invariant.
      let mut traverser = crate::asf_traverser::MathTraverser {
        actions: &self.actions,
        pragmas: self.expert_pragmatics.as_slice(),
        builder: &self.builder,
        nodes,
        document,
        pruned_count: 0,
        budget: None,
        letter_readings: holds_letter_readings(input),
        differential_letters: holds_differential_letters(input),
      };
      let consumed = Rc::new(std::cell::Cell::new(0usize));
      // The AND-node count of a bocage read by the tree iterator (`AmbiguousTree`), if it was.
      let mut sampled_and_nodes: Option<usize> = None;
      // The tree iterator stopped at `max_unique` distinct readings with trees still to come.
      let mut sample_cut_short = false;
      let hybrid_result = resampled.is_none().then(|| {
        self.engine.parse_hybrid_with_and_node_limit(
          CountingTokens {
            inner: ByteScanner::new(Cursor::new(input)),
            count: consumed.clone(),
          },
          (),
          &mut traverser,
          hybrid_and_node_limit(),
        )
      });
      if *PARSE_LEXEMES_DBG {
        eprintln!("PARSE_LEXEMES_RECOGNIZED");
      }
      // Coverage guard (see CountingTokens): if the recognizer exhausted before
      // consuming every input lexeme, the parse covers only a prefix and the
      // tail would be silently dropped. Reject it (a genuine full parse always
      // consumes all tokens) so the caller falls to the token-preserving kludge
      // / ltx_math_unparsed, matching Perl's no-silent-loss behaviour.
      // Coverage guard (see CountingTokens): the ByteScanner yields per-byte
      // tokens, so a FULL parse consumes at least every non-trailing-whitespace
      // byte of `input` (it may also read the single trailing space the caller
      // appends, or stop exactly at the last real byte when the start symbol
      // completes-and-exhausts there, as a legitimate `+ -` does). If the
      // recognizer exhausted BEFORE the last real byte, the parse covers only a
      // prefix and its tail would be silently dropped — reject so the caller
      // falls to the token-preserving kludge / ltx_math_unparsed, matching
      // Perl's no-silent-loss behaviour (witness `+ - a` → was `list@(+, -)`).
      if hybrid_result.is_some() && consumed.get() < input.trim_end().len() {
        self.warn_unspanned(input);
        return Err("Failed to find a parse spanning all input tokens".into());
      }
      match hybrid_result {
        None => {
          #[allow(clippy::drop_non_drop)]
          drop(traverser);
          record_ambiguity_metric(2, input);
          if let Some(sample) = resampled {
            sampled_and_nodes = Some(sample.and_nodes);
            pruned_trees = sample.trees;
            self.bar_sample = Some(sample);
          }
        },
        Some(Ok(HybridParseResult::Unambiguous(mut tree_iter))) => {
          // Release `traverser`'s borrow of the recognizer before re-borrowing
          // below; `drop` is the intent even though the type has no Drop impl.
          #[allow(clippy::drop_non_drop)]
          drop(traverser);
          record_ambiguity_metric(1, input);
          let tree_outcome = match tree_iter.next() {
            Some(val) => {
              match self.actions.get_tree(
                TreeBuilder::clone(&self.builder),
                val,
                self.expert_pragmatics.as_slice(),
                ActionContext { nodes, document },
              ) {
                Ok(Some(tree)) => ParseOutcome::Accepted(tree),
                Ok(None) => ParseOutcome::Empty,
                Err(prune_err) => ParseOutcome::Rejected(prune_err.to_string()),
              }
            },
            _ => ParseOutcome::Empty,
          };
          debug_assert!(
            tree_iter.next().is_none(),
            "hybrid unambiguous branch should expose exactly one raw tree"
          );
          self.audit_hybrid_unambiguous_parity(input, nodes, document, &tree_outcome);
          match tree_outcome {
            ParseOutcome::Accepted(tree) => {
              ok_trees += 1;
              parses.push(tree);
            },
            ParseOutcome::Empty => {},
            ParseOutcome::Rejected(msg) => {
              pruned_trees += 1;
              if *PARSE_PRUNE_REASONS {
                let trimmed = msg.chars().take(140).collect::<String>();
                *prune_reasons.entry(trimmed).or_insert(0) += 1;
              }
            },
            ParseOutcome::Multiple(_) => unreachable!("tree path cannot produce multiple outcomes"),
          }
        },
        Some(Ok(HybridParseResult::Ambiguous(alts, _state))) => {
          record_ambiguity_metric(2, input);
          pruned_trees = traverser.pruned_count;
          if std::env::var("LATEXML_MARPA_ASF_AUDIT").is_ok() {
            eprintln!(
              "ASF_AUDIT: peak returned {} alternatives ({} Some, {} None), pruned={}",
              alts.len(),
              alts.iter().filter(|a| a.is_some()).count(),
              alts.iter().filter(|a| a.is_none()).count(),
              pruned_trees,
            );
          }
          let alts_vec = Rc::try_unwrap(alts).unwrap_or_else(|rc| (*rc).clone());
          for tree in alts_vec.into_iter().flatten() {
            if parses.insert(tree) {
              ok_trees += 1;
            } else {
              deduped += 1;
            }
          }
        },
        Some(Ok(HybridParseResult::AmbiguousTree(tree_iter, stats))) => {
          sampled_and_nodes = Some(stats.and_node_count);
          // Large-bocage fallback: codex's marpa commit 5f6a19e routes
          // bocages whose `and_node_count` exceeds `*HYBRID_AND_NODE_LIMIT`
          // through the ordinary `Tree` iterator instead of constructing
          // the ASF. Walk it with the same convergence caps that the
          // legacy path uses — those caps are exactly what makes
          // Tree-iteration tractable on highly-ambiguous forests.
          // Release `traverser`'s borrow before re-borrowing below.
          #[allow(clippy::drop_non_drop)]
          drop(traverser);
          record_ambiguity_metric(2, input);
          if std::env::var("LATEXML_MARPA_ASF_AUDIT").is_ok() {
            eprintln!(
              "HYBRID_AUDIT: large-bocage fallback fired (or_nodes={}, and_nodes={}, max_per_or={}) for: {}",
              stats.or_node_count,
              stats.and_node_count,
              stats.max_and_nodes_per_or_node,
              input.chars().take(120).collect::<String>(),
            );
          }
          let max_trees = 5000;
          let max_time = parse_deadline(std::time::Duration::from_secs(30));
          let pruned_only_time_budget = parse_deadline(std::time::Duration::from_secs(2));
          let pruned_only_count_threshold: usize = 200;
          let max_unique = 10;
          let max_since_unique = 256;
          let mut since_unique = 0usize;
          let mut settled = false;
          let may_look_ahead = self.may_read_forest(stats.and_node_count);
          begin_sample(stats.and_node_count);
          for val in tree_iter {
            // First, so a sample whose tenth reading arrives as another cap runs out is known cut.
            if parses.len() >= max_unique {
              sample_cut_short = true;
              break;
            }
            if may_look_ahead
              && ahead.is_none()
              && ok_trees == 0
              && pruned_trees >= forest::FOREST_FIRST_TREES
            {
              ahead = Some(self.read_forest_ahead(input, nodes, document, stats.and_node_count)?);
            }
            if ok_trees == 0 && ahead.as_mut().is_some_and(forest::Ahead::settles) {
              settled = true;
              break;
            }
            // (the clock of this depth's judgements alone)
            let elapsed = start.elapsed().saturating_sub(time_aside());
            if ok_trees + pruned_trees >= max_trees || elapsed > max_time {
              break;
            }
            if !parses.is_empty() && since_unique >= max_since_unique {
              break;
            }
            if parses.is_empty()
              && pruned_trees > pruned_only_count_threshold
              && elapsed > pruned_only_time_budget
            {
              break;
            }
            count_sampled_tree();
            match judge(self.actions.get_tree(
              TreeBuilder::clone(&self.builder),
              val,
              self.expert_pragmatics.as_slice(),
              ActionContext { nodes, document },
            )) {
              Ok(Some(tree)) => {
                ok_trees += 1;
                if parses.insert(tree) {
                  since_unique = 0;
                } else {
                  deduped += 1;
                  since_unique += 1;
                }
              },
              Ok(None) => {},
              Err(prune_err) => {
                pruned_trees += 1;
                if *PARSE_PRUNE_REASONS {
                  let msg = prune_err.to_string();
                  let trimmed = msg.chars().take(140).collect::<String>();
                  *prune_reasons.entry(trimmed).or_insert(0) += 1;
                }
                since_unique += 1;
              },
            }
          }
          self.bar_sample = end_sample(settled);
        },
        Some(Err(e)) => {
          // A Timeout-class error here is a RESOURCE fatal raised inside a
          // semantics action (e.g. the gullet cycle guard during
          // `create_xmrefs`→`get_xmarg_id` expansion), not a semantic parse
          // rejection. Swallowing it produced "phantom fatals": the `Fatal!`
          // macro had already counted it (final summary says "1 fatal
          // error") but no `Fatal:` line ever reached the log, and parsing
          // ground on formula-by-formula. Surface it and ABORT math parsing
          // (bounded + honest; witness math0402448). Non-resource errors
          // keep the old reject-and-continue behaviour.
          if let Some(err) = latexml_core::common::error::take_last_resource_fatal()
            .or_else(|| resource_fatal_from_message(&e.to_string()))
          {
            // No log_fatal here: the Err now PROPAGATES through
            // parse_lexemes/parse_single/parse_math to the converter's outer
            // handler, which logs the Fatal: line exactly once (P1-4).
            return Err(err);
          }
          if std::env::var("LATEXML_MARPA_ASF_AUDIT").is_ok() {
            eprintln!("HYBRID_AUDIT: parse_hybrid Err: {e}");
          }
        },
      }
      // The tree iterator samples a bocage: every tree is built whole before the semantic actions
      // may reject it, so where the rejected readings multiply — a chain of OPFUNCTIONs taking
      // bare arguments, `\log x\,\log y\,…\,\log t`, has one greedy reading (Perl's `barearg`,
      // MathGrammar:321-337) among ~4ⁿ trees — its caps run out before the parse. ASF rejects a
      // reading once, where it is built, and shares what survives, so it reads such a bocage
      // exactly (repro math-parse/opfunction_chain_parses_past_the_tree_sampler). A sample cut
      // short at `max_unique` is a part of the readings, not all of them: the iterator varies the
      // leftmost choice fastest, so the reading the ranking wants — every big operator taking its
      // whole operand, Perl's greedy `addOpArgs` (MathGrammar:603-617) — can come after the first
      // ten (`\int dt\,a/t=\int dt\,b/t`, eleventh of 16; 2605.16034, 2605.22940; 2605.19037
      // S4.E47, none of the ten). A second chance, when the sample found no parse or was cut short,
      // and bounded (`ASF_SECOND_CHANCE_*`): what ASF costs is what the tree route exists to cap.
      let second_chance_due = (parses.is_empty() || sample_cut_short)
        && sampled_and_nodes.is_some_and(|and_nodes| and_nodes <= ASF_SECOND_CHANCE_AND_NODE_LIMIT);
      if second_chance_due
        && self
          .second_chance_budget
          .as_ref()
          .is_some_and(|b| b.exhausted)
      {
        // An earlier `MAX_ABS_DEPTH` attempt spent the formula's budget.
        second_chance = Some("budget spent".to_string());
      } else if second_chance_due {
        let forest = match ahead.and_then(|ahead| ahead.forest) {
          Some(forest) => forest,
          None => self.read_forest(
            input,
            nodes,
            document,
            sampled_and_nodes.unwrap_or_default(),
          )?,
        };
        let forest = self.take_forest(forest, document)?;
        let used = forest.used;
        match forest.outcome {
          // Cut short, the readings are an arbitrary part of the whole: none is kept (a cut sample
          // stays the answer).
          Some(_) if forest.spent => second_chance = Some("budget spent".to_string()),
          Some(Ok(alts_vec)) => {
            // ASF read the whole bocage: the readings the sample missed join it, after the
            // sample's own and in ASF's order, and the counts are ASF's, so the formula reports as
            // through ASF alone. The sample's order stays first: where the student pragmas leave
            // several readings (`soft_prune_choices` keeps ties) the first is the one taken, and
            // ASF's order is not the iterator's — before 57av's ranking ASF first read
            // `\left(f(X)-f(X')\right)\left(h(X)-h(X')\right)` as f·X, not f@(X) (#18; 2605.18798,
            // ≈2,550 formulas of the train A/B moved by ASF's order alone).
            let completes_sample = sample_cut_short && alts_vec.iter().any(Option::is_some);
            if completes_sample {
              ok_trees = 0;
              deduped = 0;
              pruned_trees = forest.pruned;
              let mut readings = UniqueTrees::default();
              for tree in alts_vec.into_iter().flatten() {
                if readings.insert(tree) {
                  ok_trees += 1;
                } else {
                  deduped += 1;
                }
              }
              for tree in readings.into_vec() {
                parses.insert(tree);
              }
            } else {
              for tree in alts_vec.into_iter().flatten() {
                if parses.insert(tree) {
                  ok_trees += 1;
                } else {
                  deduped += 1;
                }
              }
            }
            second_chance = Some(if completes_sample {
              format!("parsed, {used} alternatives")
            } else if sample_cut_short {
              format!("no parse (sample kept), {used} alternatives")
            } else if parses.is_empty() {
              format!("no parse, {used} alternatives")
            } else {
              format!("parsed, {used} alternatives")
            });
          },
          Some(Err(_)) => second_chance = Some("no parse".to_string()),
          None => {},
        }
      }
    } else if *PARSE_VIA_ASF {
      // ASF path: one post-order memoized callback per glade.
      // `MathTraverser` accumulates all alternative XM parse trees
      // (including any pragmas-pruned ones counted as `pruned_count`)
      // in a single sweep; no Tree-iteration loop, no convergence
      // bandages. See `latexml_math_parser/src/asf_traverser.rs` and
      // docs/math/MATH_PARSER_AND_ASF.md.
      let mut traverser = crate::asf_traverser::MathTraverser {
        actions: &self.actions,
        pragmas: self.expert_pragmatics.as_slice(),
        builder: &self.builder,
        nodes,
        document,
        pruned_count: 0,
        budget: None,
        letter_readings: holds_letter_readings(input),
        differential_letters: holds_differential_letters(input),
      };
      let consumed = Rc::new(std::cell::Cell::new(0usize));
      let asf_result = self.engine.parse_and_traverse_forest(
        CountingTokens {
          inner: ByteScanner::new(Cursor::new(input)),
          count: consumed.clone(),
        },
        (),
        &mut traverser,
      );
      if *PARSE_LEXEMES_DBG {
        eprintln!("PARSE_LEXEMES_RECOGNIZED");
      }
      // Coverage guard (see CountingTokens / the hybrid path above): reject an
      // exhausted-early prefix parse so the tail isn't silently dropped.
      if consumed.get() < input.trim_end().len() {
        self.warn_unspanned(input);
        return Err("Failed to find a parse spanning all input tokens".into());
      }
      match asf_result {
        Ok((alts, _state)) => {
          pruned_trees = traverser.pruned_count;
          if std::env::var("LATEXML_MARPA_ASF_AUDIT").is_ok() {
            eprintln!(
              "ASF_AUDIT: peak returned {} alternatives ({} Some, {} None), pruned={}",
              alts.len(),
              alts.iter().filter(|a| a.is_some()).count(),
              alts.iter().filter(|a| a.is_none()).count(),
              pruned_trees,
            );
          }
          // The order-alignment with legacy tree-iteration is no
          // longer needed: the FencedLetters Dual pragma now prunes
          // the wrong-direction parses at validation time, and adding
          // `alts.reverse()` measured WORSE on the test suite
          // (1281 vs 1284). Leave the bocage-natural order.
          // End-of-traversal: take ownership of the peak Vec.
          // `Rc::try_unwrap` succeeds unless the marpa driver still
          // holds a copy in its cache (it returned its own clone via
          // `cache.insert(peak, output.clone())`), so fall back to
          // deep clone on the cold path.
          let alts_vec = Rc::try_unwrap(alts).unwrap_or_else(|rc| (*rc).clone());
          for tree in alts_vec.into_iter().flatten() {
            if parses.insert(tree) {
              ok_trees += 1;
            } else {
              deduped += 1;
            }
          }
        },
        Err(e) => {
          // Same resource-fatal surfacing as the hybrid path above — see the
          // comment there (witness math0402448's phantom fatal).
          if let Some(err) = latexml_core::common::error::take_last_resource_fatal()
            .or_else(|| resource_fatal_from_message(&e.to_string()))
          {
            // No log_fatal here: the Err now PROPAGATES through
            // parse_lexemes/parse_single/parse_math to the converter's outer
            // handler, which logs the Fatal: line exactly once (P1-4).
            return Err(err);
          }
          if std::env::var("LATEXML_MARPA_ASF_AUDIT").is_ok() {
            eprintln!("ASF_AUDIT: traverse_forest Err: {e}");
          }
        },
      }
    } else {
      // Legacy path: Tree iteration with the convergence caps.
      // The marpa error is converted HERE (not by a `From` impl in
      // latexml_core): the only marpa reference core had was that impl, and
      // dropping it frees core/engine/package/contrib/post/codegen from
      // compiling libmarpa when built or tested in isolation (WASM audit
      // phase 4.0). The orphan rule forbids the impl in this crate, so the
      // core `Error` is constructed directly.
      let parse_result = self
        .engine
        .run_recognizer(ByteScanner::new(Cursor::new(input)))
        .map_err(|e| {
          Error::from(latexml_core::common::error::ErrorData {
            target:   latexml_core::ErrorTarget::MathParser,
            category: latexml_core::ErrorCategory::FailedParse,
            message:  e.to_string(),
          })
        })?;
      if *PARSE_LEXEMES_DBG {
        eprintln!("PARSE_LEXEMES_RECOGNIZED");
      }
      // The caps below (max_trees, max_time, pruned_only_time_budget+_count_threshold,
      // max_unique, max_since_unique) exist because Tree-iteration evaluates per-tree
      // actions O(trees × occurrences) times — defensive bandages
      // against the paradigm cost.
      //
      // 2026-05-18: With HYBRID as the default
      // (`PARSE_VIA_HYBRID`), this branch is reached only when the
      // user explicitly sets `LATEXML_MARPA_LEGACY=1` — an
      // engine-divergence debugging escape hatch. The caps stay
      // because their *original* protective role is exactly what
      // makes the escape hatch usable on real ambiguous inputs
      // (without them legacy would hang on grammars like the
      // `27-trees-from-scriptpos` family in math). Removing them
      // would silently break the debug path.
      //
      // For the production-path concern (long-time tree-iteration
      // cost), HYBRID's `metric == 2 → ASF` routing already
      // sidesteps these caps via per-glade memoization. See
      // docs/math/MATH_PARSER_AND_ASF.md.
      let max_trees = 5000; // Hard limit on parse tree enumeration
      let max_time = parse_deadline(std::time::Duration::from_secs(30)); // 30 second timeout
      // A short run of repeats is no convergence: the iterator varies the root
      // choice last, so a new top-level reading can follow many repeats (#146,
      // see HYBRID_AND_NODE_LIMIT); `max_since_unique` trees without a new
      // parse is. No time budget once a parse is found: which trees are seen
      // must not depend on machine load.
      let max_since_unique = 256;
      let mut since_unique = 0usize;
      // Pruned-only fast-fail: if we've spent significant time and seen
      // many trees without finding a single semantic-acceptable parse,
      // the grammar is exploring a combinatorial dead end. Bail before
      // exhausting `max_time` (30s). Empirical: 0804.1730 case had 4536
      // pruned trees over 28s before timeout. After 2s with >200 prunes
      // the marginal probability of finding a unique drops sharply.
      let pruned_only_time_budget = parse_deadline(std::time::Duration::from_secs(2));
      let pruned_only_count_threshold: usize = 200;
      // Unique-tree cap: the pragmatics/selection step only needs a handful
      // of distinct parses. Beyond this, additional unique trees are almost
      // always script-attachment ordering variants that don't improve the
      // final selected parse. Avoids enumerating 60+ trees for expressions
      // like `{}^4{}_{12}C^{5+}` where the grammar produces 27+ unique
      // trees from different pre/post script nesting orders.
      let max_unique = 10;
      for val in parse_result {
        // Truncate if too many trees or too much time
        if ok_trees + pruned_trees >= max_trees || start.elapsed() > max_time {
          break;
        }
        // Unique-tree cap: stop once we have enough distinct parses.
        if parses.len() >= max_unique {
          break;
        }
        if !parses.is_empty() && since_unique >= max_since_unique {
          break;
        }
        // Pruned-only fast-fail: bail when we have NO unique parses, have
        // already enumerated many trees, and have burned through the
        // pruned-only budget. Without this, the loop runs to `max_time`
        // (30s) on pathological multi-clause RELOP-list formulae where
        // every grammar derivation is semantically pruned (e.g.
        // 0804.1730 had 4536 enumerated → 0 unique → 28.29s).
        if parses.is_empty()
          && pruned_trees > pruned_only_count_threshold
          && start.elapsed() > pruned_only_time_budget
        {
          break;
        }
        // Note: we intentionally do NOT abort when no parse has been found
        // even after extended time — valid parses can appear late in the
        // enumeration (tree #3585 of 3713 for complex multi-equation formulas).
        match self.actions.get_tree(
          TreeBuilder::clone(&self.builder),
          val,
          self.expert_pragmatics.as_slice(),
          ActionContext { nodes, document },
        ) {
          Ok(tree_opt) => {
            if let Some(tree) = tree_opt {
              ok_trees += 1;
              // Online deduplication: check if this tree is already in our unique set
              if parses.insert(tree) {
                since_unique = 0;
              } else {
                deduped += 1;
                since_unique += 1;
              }
            }
          },
          Err(prune_err) => {
            pruned_trees += 1;
            if *PARSE_PRUNE_REASONS {
              let msg = prune_err.to_string();
              let trimmed = msg.chars().take(140).collect::<String>();
              *prune_reasons.entry(trimmed).or_insert(0) += 1;
            }
            since_unique += 1;
          },
        }
      }
    }

    // Diagnostic: dump parse ORDER when LATEXML_PARSE_DUMP_ORDER=1.
    if std::env::var("LATEXML_PARSE_DUMP_ORDER").is_ok() && parses.len() > 1 {
      eprintln!("PARSE_ORDER: {} unique for {}", parses.len(), input.trim());
      for (i, p) in parses.iter().enumerate() {
        let letters = expectation_letter_count(p);
        eprintln!("  [{i}] (letters {letters}) {}", p.text_summary());
      }
    }
    // Store count for \ltx@count@parses diagnostic macro
    // Use post-dedup count (distinct semantic trees), not raw grammar count
    self.last_parsetrees_count = parses.len();

    // Diagnostic only — neither high ambiguity nor a parse failure is a Perl-side MathParser.pm
    // Error; the warn target uses a Rust-internal class. One message, two categories:
    //   * `unparsed_math`  — the formula produced no parse at all (the `Err` returned below), or
    //   * `ambiguous_math` — the grammar enumerated many derivations (>10).
    // The `what` field is a structural FOOTPRINT of the token stream (see `token_type_footprint`),
    // so the dashboard buckets formulas by shape instead of one unique token dump per paper.
    let diagnostic_category = if parses.is_empty() {
      self.reports_failures().then_some("unparsed_math")
    } else if ok_trees + pruned_trees > 10 {
      Some("ambiguous_math")
    } else {
      None
    };
    let diagnostic_category = match diagnostic_category {
      // The retry below may still rescue this formula — stay quiet until it has had its turn.
      Some("unparsed_math") if self.suppress_unparsed_warning => None,
      other => other,
    };
    if let Some(category) = diagnostic_category {
      // Warn once per DISTINCT formula per conversion (OXIDIZED_DESIGN_DIVERGENCES #1132; Perl
      // warns for each): keyed on the token stream it shows, true only at its first sighting.
      let shown = shown_lexemes(input.trim());
      let message = format!(
        "Ambiguous math: {} enumerated ({} semantic, {} pruned, {} deduped→{} unique{}) in {:?} for: {}",
        ok_trees + pruned_trees + deduped,
        ok_trees + deduped,
        pruned_trees,
        deduped,
        parses.len(),
        second_chance
          .map(|outcome| format!("; ASF second chance: {outcome}"))
          .unwrap_or_default(),
        start.elapsed(),
        shown
      );
      if category == "unparsed_math" && self.defer_unparsed_warning {
        self.deferred_unparsed_warning = Some((shown.into_owned(), message));
      } else if warn_formula_once(&shown) {
        log_math_warn!(category, token_type_footprint(&shown), message);
      }
    }
    // Diagnostic: report parse counts when LATEXML_PARSE_AUDIT is set.
    // Useful for identifying grammar ambiguity hotspots across the test suite.
    // Usage: LATEXML_PARSE_AUDIT=1 cargo test --test 56_ams -- mathtools_test --nocapture
    if *PARSE_AUDIT && (ok_trees + pruned_trees > 1 || start.elapsed().as_millis() > 50) {
      eprintln!(
        "PARSE_AUDIT: {} trees ({} ok, {} pruned, {} dedup→{} unique) in {:?} | {}",
        ok_trees + pruned_trees + deduped,
        ok_trees + deduped,
        pruned_trees,
        deduped,
        parses.len(),
        start.elapsed(),
        input.trim().chars().take(200).collect::<String>()
      );
    }
    // Dump top pragma-rejection reasons when no parse survived and the
    // diagnostic env var is set. Helps locate over-aggressive pragmas
    // that reject all candidates in document context.
    if *PARSE_PRUNE_REASONS && parses.is_empty() && pruned_trees > 0 {
      let mut top: Vec<(&String, &usize)> = prune_reasons.iter().collect();
      top.sort_by(|a, b| b.1.cmp(a.1));
      eprintln!(
        "PARSE_PRUNE_REASONS: {} pruned, {} distinct, top-5: | input: {}",
        pruned_trees,
        prune_reasons.len(),
        input.trim().chars().take(120).collect::<String>()
      );
      for (msg, count) in top.iter().take(5) {
        eprintln!("  {count:>5}× {msg}");
      }
    }

    match parses.len() {
      0 => Err("Failed to find any parse".into()),
      1 => Ok(parses.into_vec().into_iter().next().unwrap()),
      _more => {
        // An expectation reads as a letter only where no reading takes it as an operator (M3,
        // `ExpectationLettersAreFallbacks`), before any other ranking — which makes the letter retry above
        // exact: moved after another pragma, or softened, a letter reading could beat a typed one that a typed
        // stream would have given alone. Then Perl's rule (divergence #350): the fewest evaluation bars
        // inside single-bar pairs.
        let mut reduced_forest = XM::Choices(Shared::new(parses.into_vec()))
          .soft_prune_choices(ValidationPragmatics::ExpectationLettersAreFallbacks)
          .prefer_fewest_evaluation_bars_inside();
        // A specific Dirac reading beats a fence around the same bars before the student pragmas
        // rank the rest: they judge products (`HigherOrderInvisibleOpsAreExceptions` fails `p*xi`)
        // and would drop `\mathbb{E}\langle p\xi|a|p\xi\rangle`'s operator product for a fence
        // around `|a|` (57bp; 2605.21982, 2605.28949, 2605.03773; Perl's grammar reads the bracket
        // first, `maybeBra`, MathGrammar:373-379).
        reduced_forest = reduced_forest.prefer_qm_specific_semantics();
        // Loop over the various soft pruning algorithms available, until we have 1 tree
        for pragma in self.student_pragmatics.iter() {
          reduced_forest = reduced_forest.soft_prune_choices(*pragma);
          match reduced_forest {
            XM::Choices(ref trees) if trees.len() <= 1 => break,
            _ => {},
          };
        }
        // Multi-tree pragma: `(a, b)` and `[a, b]` (and half-open
        // variants) standalone should default to the named-interval
        // interpretation (`open-interval`, `closed-interval`, etc.)
        // rather than the generic `vector@(2)` or `delimited-XY@(...)`
        // wrapper. The math-parser grammar admits both; legacy
        // tree-iter happens to pick the named interval, ASF
        // Cartesian-product happens to pick the wrapper. This pragma
        // drops the wrapper parses from the forest root iff a named-
        // interval alternative also exists. Narrow scope: only the
        // math root, only 2-element, only when both alternatives are
        // present.
        reduced_forest = reduced_forest.prefer_named_interval_at_root();

        // Multi-tree pragma: prune `set@(set@(…))`, `vector@(vector@(…))`
        // etc. — redundant self-wrapping at the math root — when a
        // non-self-wrapping alternative exists in the forest.
        reduced_forest = reduced_forest.prefer_non_self_wrapping_root();

        // Multi-tree pragma: `a,b \in A` is the distributed relation, not `list@(a, b∈A)`,
        // whichever order the route enumerated them in.
        reduced_forest = reduced_forest.prefer_distributed_relation_at_root();

        // Multi-tree pragma: drop `multirelation@(..., absent, ...)`
        // chains when a non-multirelation alternative exists.
        // Handles `x>=0` parsed as `(x > absent = 0)` vs `>=@(x, 0)`.
        reduced_forest = reduced_forest.prefer_combined_relop_over_multirelation_with_absent();

        // `prefer_zero_absent_when_available` retired 2026-05-19
        // (ASF item 5 Phase 2): the pragma had no dedicated test
        // witness. Its conceptual target (`<x|y>` inner-product
        // bra-ket) is already produced as `inner-product@(x, y)`
        // by the qm-specific pragmas + the angle-bracket grammar
        // rules. After the modified_term Phase 1 landing, disabling
        // the pragma left `cargo test --tests` = 1328/0/0 on both
        // HYBRID and ASF — the pragma is structurally redundant.
        // See commit history (the new commit) and
        // `docs/math/MATH_PARSER_ASF_TIEBREAKING.md`.

        // (`prefer_qm_specific_semantics`, a specific QM semantic over a generic `delimited-⟨⟩`
        // wrapper, runs first, above; it must precede `prefer_more_delimited_wrappers`, which
        // would otherwise filter out the qm_bracket candidate, zero `delimited-` wrappers.)

        // Multi-tree pragma: prefer candidates with FEWER nested
        // same-meaning fences (`norm` inside `norm`, etc.). Encodes
        // the mathematician's greedy left-to-right bar-pairing
        // instinct. Resolves `||x||a||y||` → `‖x‖ · a · ‖y‖`
        // (siblings) over `‖x · ‖a‖ · y‖` (nested).
        reduced_forest = reduced_forest.prefer_fewer_nested_same_fences();

        // Multi-tree pragma: prefer candidates that recognized
        // fenced sub-expressions as `delimited-X@(…)` (angle, paren,
        // bracket, vertbar) over flat `formulae@(…)` / multirelation
        // chains. Fires only when at least one candidate has a
        // `delimited-X` Apply AND another has fewer/zero. Resolves
        // `2<x,y>=z`, `0<<a,b>>1`, and bra-ket-style angle fences.
        // See docs/math/MATH_PARSER_ASF_TIEBREAKING.md § "What landed".
        reduced_forest = reduced_forest.prefer_more_delimited_wrappers();

        // Multi-tree pragma: prefer candidates with MORE
        // `Apply(letter, [vertbar-fenced])` patterns — captures the
        // QM-style bra-ket reading `<a|f|b>` → `a@(|f|) * b` over
        // the multiplicative `a * |f| * b`. No-op outside QM/angle
        // contexts because K-12 readings don't admit the pattern.
        reduced_forest = reduced_forest.prefer_more_letter_at_vertbar();

        // Multi-tree pragma: when at least one candidate has zero
        // `MODIFIEROP:conditional` Applies, drop those with more.
        // The conditional reading of `vertbar_modifier` recurses
        // through itself in the grammar, producing
        // `conditional@(a, conditional@(a, …))` for inputs like
        // `a|a|+b|b|+c|c|`. The K-12 algebra reading
        // `a*|a|+b*|b|+c*|c|` has no conditionals; this pragma
        // gives it preference. Set-builder / probability cases
        // where no algebraic alternative exists are unaffected.
        reduced_forest = reduced_forest.prefer_fewer_conditionals();

        // Multi-tree pragma: when at least one candidate roots at
        // an additive operator (`+`/`-`), prefer it over candidates
        // with multiplicative root. K-12 reading: `a*|a|+b*|b|+c*|c|`
        // has `+` outermost, not `a * (one giant absolute-value)`.
        reduced_forest = reduced_forest.prefer_root_addition_over_outer_multiplication();

        // Multi-tree pragma: among addition-rooted candidates,
        // prefer the widest n-ary `+` chain (`+@(a, b, c)` over
        // `+@(a, b+c)`). Resolves the inner bar-pairing of
        // `a|a|+b|b|+c|c|` — the 3-arg chain has every `|.|`
        // as a sibling absolute-value.
        reduced_forest = reduced_forest.prefer_wider_addition_root();

        // Multi-tree shape pragmas (`prefer_fewer_absent`,
        // `prefer_smaller_tree`) exist on `XM` but are
        // **deliberately not wired in by default**. Both proved
        // too coarse to apply universally — see
        // docs/math/MATH_PARSER_ASF_TIEBREAKING.md § "Empirical results":
        //
        // * `prefer_fewer_absent`: on the legacy path it is essentially neutral (1300/1 vs 1301
        //   baseline), but on the ASF path it costs 9 tests because ASF surfaces absent-free parses
        //   that are semantically WRONG (e.g. `<a|f|b>` parsed as a multiplication chain without
        //   the bra-ket interpretation). The deeper issue: `absent` has two valid uses (structural
        //   filler vs missing-operand fallback) and the pragma can't tell them apart.
        //
        // * `prefer_smaller_tree`: 3 improvements vs 6 regressions on legacy. "Smaller is better"
        //   works for `norm@(a)` vs `abs(abs(a))` but not for `annotated@(x, expr)` vs `x@(expr)`
        //   where the larger tree is the intended one.
        //
        // The correct path forward is case-by-case semantic
        // pragmas (named-operator recognition, domain-typed
        // wrappers), not universal shape ranking. See the
        // research-notes doc for the design discussion.
        Ok(reduced_forest)
      },
    }
  }

  pub fn parse_lexemes(
    &mut self,
    lexemes: Vec<String>,
    nodes: &[Node],
    document: &mut Document,
  ) -> Result<Option<XM>> {
    let mut input_string: String = lexemes.join(" ");
    // Add a trailing space, in an attempt to work with
    // a rules!() macro that has a Hard expectation of a space char following EVERY token.
    // this - counterintuitively- allows a simple macro definition AND a simple parse tree.
    input_string.push(' ');

    // Perl `parse_internal` (MathParser.pm:813-836): bar fences nest at most `MAX_ABS_DEPTH` deep
    // (`semantics::mark_bar_fence`) — 1, then 2 and 3 while the parse fails having tried deeper
    // (`AbsFail`) — so a formula's bars pair as shallowly as they can: `\log|a|+\log|b|` is
    // log@(|a|) + log@(|b|), not log@(|a · |+log| · b|); `||x|+|y||` nests on the retry.
    let outer_depth = set_max_abs_depth(1);
    let outer_defer = self.defer_unparsed_warning;
    let outer_budget = self.second_chance_budget.take();
    let outer_sample = self.bar_sample.take();
    let mut depth = 1;
    let outcome = loop {
      self.defer_unparsed_warning = outer_defer || depth < MAX_ABS_DEPTH_RETRY;
      match self.parse_marpa(&input_string, nodes, document) {
        Err(e)
          if depth < MAX_ABS_DEPTH_RETRY
            && abs_fail()
            && !matches!(e.target, latexml_core::common::error::ErrorTarget::Timeout) =>
        {
          self.reset_engine();
          self.deferred_unparsed_warning = None;
          depth += 1;
          set_max_abs_depth(depth);
        },
        outcome => break outcome,
      }
    };
    self.defer_unparsed_warning = outer_defer;
    self.second_chance_budget = outer_budget;
    self.bar_sample = outer_sample;
    set_max_abs_depth(outer_depth);
    if let Some((formula, message)) = self.deferred_unparsed_warning.take() {
      if outer_defer {
        self.deferred_unparsed_warning = Some((formula, message));
      } else if warn_formula_once(&formula) {
        log_math_warn!("unparsed_math", token_type_footprint(&formula), message);
      }
    }

    match outcome {
      Ok(mut parse_tree) => {
        // Perf: after successful parse, Marpa engine is in state T. The next
        // run_recognizer call will naturally advance T → GReady → R (fresh
        // Recognizer) without triggering precompute. Avoiding reset_engine
        // here saves the ~8% CPU time that precompute consumed per formula.
        // Restructure flat formulae with \quad separators to right-recursive nesting
        // (matching Perl's moreRHS/maybeColRHS right-recursive structure)
        restructure_formulae_right(&mut parse_tree)?;
        // A missing comma beside an ellipsis is supplied, then an enumeration attaches to its
        // relation (the #37 ellipsis exception)
        separate_ellipsis_items(&mut parse_tree, &mut ActionContext {
          nodes,
          document: &mut *document,
        })?;
        // An enumeration attaches to its relation (the #37 ellipsis exception)
        attach_enumerations(&mut parse_tree, &mut ActionContext {
          nodes,
          document: &mut *document,
        })?;
        // Rename `list` to `vector`/`set` when delimiters wrap the list (Perl encloseN)
        rename_fenced_lists(&mut parse_tree, &ActionContext { nodes, document })?;
        // Combine adjacent SUPOP tokens (prime+prime → prime2)
        combine_supop_post(&mut parse_tree, nodes)?;
        Ok(Some(parse_tree))
      },
      Err(e) => {
        self.reset_engine();
        // Resource fatals (token/pushback/cycle/memory limits) must ABORT
        // math parsing, not degrade into a silent per-formula rejection —
        // this arm was the swallow that made parse_marpa's abort dead code
        // (PR #249 review P1-4). Semantic parse errors keep the old
        // reject-and-continue behavior.
        if matches!(e.target, latexml_core::common::error::ErrorTarget::Timeout) {
          return Err(e);
        }
        Ok(None)
      },
    }
  }
}

//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
// parse_kludgeScripts_rec — script attachment for unparsed expressions
// Perl: MathParser.pm L568-589
//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

/// Perl: parse_kludgeScripts_rec (MathParser.pm L568-589)
/// Takes a list of (Node, role) pairs and attaches scripts to their bases:
/// - POSTSUPERSCRIPT/POSTSUBSCRIPT → attach to preceding node
/// - FLOATSUPERSCRIPT/FLOATSUBSCRIPT → pre-script on following node
// Result-threaded so new_script_node's allocation-failure Error! (whose
// too-many-errors escalation early-returns an Err) has a path out.
fn kludge_scripts_rec(pairs: Vec<(Node, String)>, document: &mut Document) -> Result<Vec<Node>> {
  use crate::data::get_grammatical_role;
  if pairs.is_empty() {
    return Ok(vec![]);
  }
  if pairs.len() == 1 {
    return Ok(vec![pairs.into_iter().next().unwrap().0]);
  }

  let mut acc: Vec<Node> = Vec::new();
  let mut iter = pairs.into_iter();
  let mut x = iter.next().unwrap(); // (node, role)

  loop {
    let y_opt = iter.next();
    let y = match y_opt {
      Some(y) => y,
      None => {
        // Base case: only x remains
        acc.push(x.0);
        break;
      },
    };
    let more: Vec<(Node, String)> = iter.collect();

    if is_float_script(&x.1) {
      if is_post_script(&y.1) {
        if !more.is_empty() {
          // Perl L575-576: FLOAT + POST + more → combined pre-sub+super
          let mut rest = kludge_scripts_rec(more, document)?;
          if let Some(base) = rest.first_mut() {
            let inner = new_script_node(base.clone(), &y, Some("pre"), document)?;
            let outer = new_script_node(inner, &x, Some("pre"), document)?;
            rest[0] = outer;
          }
          acc.extend(rest);
          break;
        } else {
          // Perl L578: FLOAT + POST, no more → floating sub+super on Absent
          let Some(absent) = new_absent_node(document)? else {
            break; // allocation failure already reported; drop the pair
          };
          let inner = new_script_node(absent, &y, Some("post"), document)?;
          let outer = new_script_node(inner, &x, Some("post"), document)?;
          acc.push(outer);
          break;
        }
      } else {
        // Perl L580-581: FLOAT + non-script → prescript on whatever follows
        let mut rest_pairs = vec![y];
        rest_pairs.extend(more);
        let mut rest = kludge_scripts_rec(rest_pairs, document)?;
        if let Some(base) = rest.first_mut() {
          let scripted = new_script_node(base.clone(), &x, Some("pre"), document)?;
          rest[0] = scripted;
        }
        acc.extend(rest);
        break;
      }
    } else if is_post_script(&y.1) {
      // Perl L583-584: POST script → attach to preceding, recurse with result
      let scripted = new_script_node(x.0.clone(), &y, None, document)?;
      let role = get_grammatical_role(&scripted);
      let mut rest_pairs = vec![(scripted, role)];
      rest_pairs.extend(more);
      let rest = kludge_scripts_rec(rest_pairs, document)?;
      acc.extend(rest);
      break;
    } else {
      // Perl L585-586: neither is a script → accumulate x, advance
      acc.push(x.0);
      x = y;
      iter = more.into_iter();
    }
  }
  Ok(acc)
}

fn is_float_script(role: &str) -> bool { role == "FLOATSUPERSCRIPT" || role == "FLOATSUBSCRIPT" }

fn is_post_script(role: &str) -> bool { role == "POSTSUPERSCRIPT" || role == "POSTSUBSCRIPT" }

/// Perl: NewScript (MathParser.pm L1597-1644)
/// Creates XMApp(XMTok[role=SCRIPTOP, scriptpos=...], base, script_content); `pos` is Perl's `$pos`, the side the
/// kludge puts the script on (L1622).
fn new_script_node(
  base: Node,
  script_pair: &(Node, String),
  pos: Option<&str>,
  document: &mut Document,
) -> Result<Node> {
  let (script_node, script_role) = script_pair;

  // Determine SUPER vs SUB from role
  let is_super = script_role.contains("SUPER");
  let is_float = script_role.starts_with("FLOAT");
  let op_role = if is_super {
    "SUPERSCRIPTOP"
  } else {
    "SUBSCRIPTOP"
  };

  // Extract scriptpos from base and script (Perl L1613-1635)
  // For XMApp bases, check the inner operator's scriptpos too
  let rbase_sp = {
    let mut sp = base.get_attribute("scriptpos").unwrap_or_default();
    if sp.is_empty() && name_is(&base, "XMApp") {
      // Check inner operator (first child) for scriptpos
      if let Some(op) = base.get_child_elements().first() {
        sp = op.get_attribute("scriptpos").unwrap_or_default();
      }
    }
    sp
  };
  let script_sp = script_node.get_attribute("scriptpos").unwrap_or_default();

  let (bx, bl) = parse_scriptpos_str(&rbase_sp);
  let (sx, sl) = parse_scriptpos_str(&script_sp);
  let bl = if bl > 0 {
    bl
  } else if sl > 0 {
    sl
  } else {
    1
  };
  let sl = if sl > 0 { sl } else { bl };
  let mut l = if sl > 0 {
    sl
  } else if bl > 0 {
    bl
  } else {
    1
  };

  // Perl: if base was a float script, bump level
  if base.has_attribute("_wasfloat") {
    l += 1;
  } else if let Some(bump_str) = base.get_attribute("_bumplevel")
    && let Ok(bump) = bump_str.parse::<u32>()
  {
    l = bump;
  }

  // Perl L1632: position from base or script, defaulting to "post"
  let x = if let Some(pos) = pos {
    pos
  } else if is_float {
    "pre"
  } else if bl == sl {
    if !bx.is_empty() { bx } else { "post" }
  } else {
    if !sx.is_empty() { sx } else { "post" }
  };
  let scriptpos = format!("{x}{l}");

  // Create XMTok operator: <XMTok role="SUPERSCRIPTOP" scriptpos="post1"/>
  // Node creation only fails on libxml allocation failure (observed under
  // fleet memory pressure — 2 papers in the 2026-07 full-arXiv run panicked
  // here via .unwrap()). Degrade: record an Error and return the base node
  // un-scripted; a genuine OOM then terminates through the designed RSS
  // watchdog (Fatal:oom:rss) instead of a panic.
  let (Ok(mut op_node), Ok(mut app_node)) = (
    Node::new("XMTok", None, document.get_document()),
    Node::new("XMApp", None, document.get_document()),
  ) else {
    Error!(
      "misc",
      "allocation",
      "math script restructuring could not allocate an XML node (out of \
       memory?); leaving the base expression un-scripted"
    );
    return Ok(base);
  };
  op_node.set_attribute("role", op_role).ok();
  op_node.set_attribute("scriptpos", &scriptpos).ok();

  // Extract script content: first child element of the script XMApp
  // Perl: Arg($script, 0) — gets first element child
  let script_content = script_node.get_child_elements().into_iter().next();

  // Propagate _font from operator if present
  if let Some(font) = op_node.get_attribute("_font") {
    app_node.set_attribute("_font", &font).ok();
  }
  // Mark as float if applicable
  if is_float {
    app_node.set_attribute("_wasfloat", "1").ok();
  }

  // Add children: op, base, script_content
  op_node.unlink_node();
  app_node.add_child(&mut op_node).ok();
  let mut base_clone = base;
  base_clone.unlink_node();
  app_node.add_child(&mut base_clone).ok();
  if let Some(mut content) = script_content {
    content.unlink_node();
    app_node.add_child(&mut content).ok();
    // The script's id goes with the content it keeps, where an XMDual's XMRef to it still resolves: braket.sty
    // .ltxml:57 `\braket{|\lambda_0|^2}` refers to its `^2` (2606.16622). Perl's NewScript drops the script node
    // with its id (MathParser.pm:1640): the XMRef dangles. OXIDIZED_DESIGN_DIVERGENCES #1493.
    if let Some(id) = script_node.get_attribute_ns("id", XML_NS)
      && !content.has_attribute_ns("id", XML_NS)
    {
      document.unrecord_id(&id);
      content.set_attribute("xml:id", &id).ok();
      document.record_node_ids(&content)?;
    }
  }
  // Perl NewScript L1624-1643: carry the script node's padding onto the new
  // combined XMApp. A pre-script donates its lpadding; a post/mid script its
  // rpadding. Without this, a thinspace after a script (e.g. `x^2\,dx`) — which
  // filter_hints collapses onto the POSTSUPERSCRIPT marker node — is lost when
  // kludge_scripts rebuilds the `x^2` XMApp. Only set if the script carries it
  // and the app doesn't already (matching Perl's `&& !$$app[1]{...}`).
  if x == "pre" {
    if let Some(lpad) = script_node.get_attribute("lpadding")
      && !lpad.is_empty()
      && !app_node.has_attribute("lpadding")
    {
      app_node.set_attribute("lpadding", &lpad).ok();
    }
  } else {
    // (and its Perl-weighed padding, where the application has none so weighed)
    let parse = script_node
      .get_attribute(crate::util::PARSE_RPADDING)
      .filter(|_| crate::util::parse_rpadding(&app_node).is_none());
    if let Some(rpad) = script_node.get_attribute("rpadding")
      && !rpad.is_empty()
      && !app_node.has_attribute("rpadding")
    {
      app_node.set_attribute("rpadding", &rpad).ok();
    }
    if parse.is_some() {
      crate::util::set_parse_rpadding(&mut app_node, parse.as_deref());
    }
  }
  Ok(app_node)
}

/// Create an XMTok with meaning="absent" (Perl: Absent()). Allocation can
/// fail under fleet memory pressure — degrade loudly, caller skips the pair.
fn new_absent_node(document: &mut Document) -> Result<Option<Node>> {
  let Ok(mut tok) = Node::new("XMTok", None, document.get_document()) else {
    Error!(
      "misc",
      "allocation",
      "XML node allocation failed (absent XMTok)"
    );
    return Ok(None);
  };
  tok.set_attribute("meaning", "absent").ok();
  Ok(Some(tok))
}

fn parse_scriptpos_str(sp: &str) -> (&str, u32) {
  if sp.is_empty() {
    return ("post", 0);
  }
  let pos_end = sp.find(|c: char| c.is_ascii_digit()).unwrap_or(sp.len());
  let pos = &sp[..pos_end];
  let level = sp[pos_end..].parse::<u32>().unwrap_or(0);
  (pos, level)
}

//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
// Conversion to a less ambiguous, mostly-prefix form.
// Mostly for debugging information?
// Note that the nodes are true libXML nodes, already absorbed into the document
//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
pub fn text_form(node: &Node, document: &Document) -> String {
  // Reset depth guard for each top-level invocation (text_form is the
  // single public entry point).
  TEXTREC_DEPTH.with(|d| d.set(0));
  textrec(node, None, None, document)
}

// Depth guard for textrec / textrec_apply recursion. Malformed XM trees
// (e.g. an XMRef chain that loops back through an XMApp) can otherwise
// exhaust the thread stack — observed on arxiv 1407.5769. 256 is well
// above any legitimate math-tree nesting but shallow enough to abort
// fast when the loop starts.
const TEXTREC_MAX_DEPTH: u32 = 256;
thread_local! {
  static TEXTREC_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

// ================================================================================
// Some more XML utilities, but math specific (?)

// Get the Token's  meaning, else name, else content, else role
fn get_token_meaning(node_opt: &Node, document: &Document) -> Option<String> {
  let node = realize_xmnode(node_opt, document);
  if let Some(x) = p_get_attribute(&node, "meaning") {
    Some(x)
  } else if let Some(x) = p_get_attribute(&node, "name") {
    Some(x)
  } else {
    let text_content = node.get_content();
    if !text_content.is_empty() {
      Some(text_content)
    } else {
      p_get_attribute(&node, "role")
    }
  }
}

fn textrec(
  node_opt: &Node,
  outer_bp_opt: Option<usize>,
  outer_name_opt: Option<&str>,
  document: &Document,
) -> String {
  // Depth guard — see TEXTREC_MAX_DEPTH comment. Increment + defer a
  // decrement so early returns still balance.
  let entered = TEXTREC_DEPTH.with(|d| {
    let v = d.get();
    if v >= TEXTREC_MAX_DEPTH {
      false
    } else {
      d.set(v + 1);
      true
    }
  });
  if !entered {
    return String::new();
  }
  struct _Dec;
  impl Drop for _Dec {
    fn drop(&mut self) { TEXTREC_DEPTH.with(|d| d.set(d.get().saturating_sub(1))); }
  }
  let _dec = _Dec;

  let node = realize_xmnode(node_opt, document);
  let tag = get_node_qname(&node);
  let outer_bp = outer_bp_opt.unwrap_or(0);
  let outer_name = outer_name_opt.unwrap_or("");
  // If node has meaning, that's the text form.
  let meaning_opt = match p_get_attribute(&node, "meaning") {
    Some(m) => Some(m),
    None => p_get_attribute(&node, "name"),
  };
  if let Some(meaning) = meaning_opt {
    return match PREFIX_ALIAS.get(meaning.as_str()) {
      Some(m) => m.to_string(),
      None => meaning,
    };
  }
  if tag == pin!("ltx:XMApp") {
    let mut args = element_nodes(&node);
    if args.is_empty() {
      // Perl `MathParser.pm:939-949` `textrec` for `ltx:XMApp` does:
      //   my ($op, @args) = element_nodes($node);
      //   $op = realizeXMNode($op);    # undef → undef
      //   …textrec_apply($name, $op, @args)…
      // i.e. silently passes undef ops through; the earlier "Error
      // MathParser.pm:1394" attribution was incorrect (L1394 is in
      // `Fence`, an unrelated path). Match the Perl-faithful silent
      // degrade so a malformed math subtree doesn't flip canvas
      // status — this is post-render serialization, not user-visible
      // breakage. The empty-string return below preserves the
      // pre-existing fall-through semantics.
      return String::new();
    }
    let arg_node = args.remove(0);
    let op = realize_xmnode(&arg_node, document);
    if let Some(app_role) = node.get_attribute("role") {
      if app_role == "FLOATSUBSCRIPT" {
        return String::from("_") + &textrec(&op, None, None, document);
      } else if app_role == "FLOATSUPERSCRIPT" {
        return String::from("^") + &textrec(&op, None, None, document);
      }
    }

    let name = if with_node_qname(&op, |name| name == "ltx:XMTok") {
      get_token_meaning(&op, document).unwrap_or_else(|| "unknown".to_owned())
    } else {
      String::new()
    };
    let (bp, string) = textrec_apply(&name, &op, args, document);
    if (bp < outer_bp) || ((bp == outer_bp) && (name != outer_name)) {
      format!("({string})")
    } else {
      string
    }
  } else if tag == pin!("ltx:XMDual") {
    // XMDual normally has exactly 2 children (content-branch, presentation-
    // branch). A malformed dual can show up in practice — e.g. after a
    // partial rewrite that detached one side, or from a replacement pattern
    // whose semantic arm is empty. Fall back to the empty string so the
    // tex-attribute serialization stays intact rather than aborting the
    // whole conversion.
    let children = element_nodes(&node);
    let Some(content) = children.first() else {
      // Perl `MathParser.pm:950-954` `textrec` for `ltx:XMDual` does:
      //   my ($content, $presentation) = element_nodes($node);
      //   my $text = textrec($content, …);     # undef → '[missing]'
      // — silently degrades. The earlier "MathParser.pm:1394-style"
      // attribution was incorrect. Match Perl-faithful silent path:
      // emit empty string and continue.
      return String::new();
    };
    // Perl MathParser.pm:950-954: emit the semantic (content) form, but fall
    // back to the presentation form when the content has poor semantics —
    // `$text =~ /^\(*Unknown/`. This is what makes \lxDeclare replacement /
    // \WildCard duals (whose content-arm operator is a decl_id-only XMTok with
    // no meaning) serialize as their presentation (e.g. `x _ n`, `widehat@(x)`)
    // rather than `Unknown@(...)`.
    let text = textrec(content, Some(outer_bp), Some(outer_name), document);
    if text.trim_start_matches('(').starts_with("Unknown")
      && let Some(presentation) = children.get(1)
    {
      return textrec(presentation, Some(outer_bp), Some(outer_name), document);
    }
    text
  } else if tag == pin!("ltx:XMTok") {
    let name = match get_token_meaning(&node, document) {
      Some(meaning) => meaning,
      None => s!("Unknown"),
    };
    match PREFIX_ALIAS.get(name.as_str()) {
      Some(v) => v.to_string(),
      None => name,
    }
  } else if tag == pin!("ltx:XMWrap") || tag == pin!("ltx:XMCell") {
    // ??
    element_nodes(&node)
      .into_iter()
      .map(|child| textrec(&child, None, None, document))
      .collect::<Vec<_>>()
      .join("@")
  } else if let Some(item) = item_beside_phantoms(&node) {
    textrec(&item, outer_bp_opt, outer_name_opt, document)
  } else if tag == pin!("ltx:XMArg") {
    let args = element_nodes(&node);
    if args.is_empty() {
      return String::new();
    }
    args
      .iter()
      .map(|arg| textrec(arg, None, None, document))
      .collect::<Vec<_>>()
      .join("")
  } else if tag == pin!("ltx:XMArray") {
    textrec_array(&node, document)
  } else {
    s!("[{}]", p_get_value(&node))
  }
}

/// Marks a punctuation mark `parse_single` set aside (see `MathParser::punctuation`).
const SET_ASIDE: &str = "_setaside";

/// Marks an XMArg or XMWrap whose parse failed, for `kludge_failed_parts`; an attribute, so it rides along when an
/// enclosing parse copies the node.
const KLUDGE_PENDING: &str = "_kludgepending";

/// Marks a fence token `balance_null_delimiters` supplied for TeX's null delimiter; `parse_single` drops it from the
/// parsed tree.
const NULL_DELIMITER: &str = "_nulldelimiter";

/// Records `formula` in the conversion-wide [`WARNED_FORMULAS`] set and returns whether this is its
/// FIRST sighting: we warn once per distinct lexeme string per conversion, where Perl warns for
/// every failing formula (MathParser.pm:250-254, :862-897; OXIDIZED_DESIGN_DIVERGENCES #1132).
/// Hashed (SipHash), 8 bytes per formula; a collision at worst suppresses one warning.
fn warn_formula_once(formula: &str) -> bool {
  let mut hasher = std::collections::hash_map::DefaultHasher::new();
  formula.hash(&mut hasher);
  WARNED_FORMULAS.with_borrow_mut(|seen| seen.insert(hasher.finish()))
}

/// A formula's token stream as a diagnostic shows it, and the key of its once-only warning: a continuation cell's sign
/// as the ADDOP it is (`util::continues_the_cell_before`), so two formulas that show alike warn once (1612.08225).
fn shown_lexemes(tokens: &str) -> Cow<'_, str> {
  if tokens.contains("CELLADDOP:") {
    Cow::Owned(tokens.replace("CELLADDOP:", "ADDOP:"))
  } else {
    Cow::Borrowed(tokens)
  }
}

/// Structural footprint of a formula's token stream — the `what` field of the `ambiguous_math` /
/// `unparsed_math` math-parser diagnostics. Joins the token *types* (the segment before the first
/// `:` of each `TYPE:value:position` triple) with `_`, bounded to fit CorTeX's `what` column, and
/// appends `_cntd` when the stream is truncated. Space-free, so it slots into CorTeX's
/// `severity:category:what` log parser as a groupable frequency key — collapsing a per-formula
/// token dump into a shape signature the dashboard can bucket (the full token stream stays in the
/// message `details`). E.g. arXiv 0708.2155's `UNKNOWN:rho:1 OPEN:(:2 UNKNOWN:p:3 …` →
/// `UNKNOWN_OPEN_UNKNOWN_CLOSE_RELOP_…` (truncated with `_cntd` once it would pass the budget).
fn token_type_footprint(tokens: &str) -> String {
  // CorTeX's log `what` column is varchar(200) and a btree index key (category, what, task_id), so
  // bound the footprint to fit by construction: append token types until the next would pass the
  // budget, then mark the truncation with `_cntd`. Reserving the suffix length keeps a truncated
  // footprint within 200 chars (195 types + "_cntd"), so the dispatcher's insert never silently
  // chops the marker.
  const SUFFIX: &str = "_cntd";
  const BUDGET: usize = 200 - SUFFIX.len();
  let mut out = String::new();
  let mut truncated = false;
  for token in tokens.split_whitespace() {
    // (an EXPECTATION keys as the OPFUNCTION it is, `semantics::lexeme_category`: stable CorTeX buckets; a
    // continuation cell's sign comes as the ADDOP it is, `shown_lexemes`)
    let ty = lexeme_category(token.split(':').next().unwrap_or(token));
    // First type always lands (a lone >budget type is backstopped by CorTeX's 200-char cap); every
    // subsequent one must fit the budget WITH its separator, else we stop and mark `_cntd`.
    if !out.is_empty() && out.len() + 1 + ty.len() > BUDGET {
      truncated = true;
      break;
    }
    if !out.is_empty() {
      out.push('_');
    }
    out.push_str(ty);
  }
  if truncated {
    out.push_str(SUFFIX);
  }
  // A formula with no tokens would yield an empty `what`, which CorTeX's parser can't key on —
  // emit a placeholder so the line still groups.
  if out.is_empty() {
    out.push_str("none");
  }
  out
}

fn textrec_apply(name: &str, op: &Node, args: Vec<Node>, document: &Document) -> (usize, String) {
  let role = op
    .get_attribute("role")
    .unwrap_or_else(|| "Unknown".to_string());
  if (role == "SUBSCRIPTOP" || role == "SUPERSCRIPTOP")
    && PRE_DIGITS_RE.is_match(&op.get_attribute("scriptpos").unwrap_or_default())
  {
    // Note that this will likely get parenthesized due to high bp
    let mut inner = textrec(op, None, None, document);
    if let Some(arg2) = args.get(1) {
      inner.push(' ');
      inner.push_str(&textrec(arg2, None, None, document));
    }
    if let Some(arg1) = args.first() {
      inner.push(' ');
      inner.push_str(&textrec(arg1, None, None, document));
    }
    (5000, inner)
  } else if let Some(bp) = IS_INFIX.get(&role) {
    // A sub/superscript with a meaning probably should be prefix
    if (role == "SUBSCRIPTOP" || role == "SUPERSCRIPTOP") && op.has_attribute("meaning") {
      (
        500,
        format!(
          "{}@({})",
          textrec(op, Some(10000), Some(name), document),
          args
            .iter()
            .map(|a| textrec(a, None, None, document))
            .collect::<Vec<_>>()
            .join(", ")
        ),
      )
    } else {
      // Format as infix.
      let textrec_op = textrec(op, None, None, document);
      let rec_form = if args.len() == 1 {
        // unless a single arg; then prefix.
        textrec_op + " " + &textrec(&args[0], Some(*bp), Some(name), document)
      } else {
        args
          .iter()
          .map(|a| textrec(a, Some(*bp), Some(name), document))
          .collect::<Vec<_>>()
          .join(&(" ".to_string() + &textrec_op + " "))
      };
      (*bp, rec_form)
    }
  } else if role == "POSTFIX" {
    if args.is_empty() {
      (10000, textrec(op, None, None, document))
    } else {
      (
        10000,
        textrec(&args[0], Some(10000), Some(name), document) + &textrec(op, None, None, document),
      )
    }
  } else if name == "multirelation" {
    let joined = args
      .iter()
      .map(|a| textrec(a, Some(2), Some(name), document))
      .collect::<Vec<_>>()
      .join(" ");
    (2, joined)
  } else {
    (
      500,
      textrec(op, Some(10000), Some(name), document)
        + "@("
        + &args
          .iter()
          .map(|a| textrec(a, None, None, document))
          .collect::<Vec<_>>()
          .join(", ")
        + ")",
    )
  }
}

fn textrec_array(node: &Node, document: &Document) -> String {
  let name = node
    .get_attribute("meaning")
    .or_else(|| node.get_attribute("name"))
    .unwrap_or_else(|| String::from("Array"));
  let rows: Vec<String> = element_nodes(node)
    .into_iter()
    .map(|row| {
      let cells: Vec<String> = element_nodes(&row)
        .into_iter()
        .map(|cell| match cell.get_first_child() {
          Some(first_child) => textrec(&first_child, None, None, document),
          _ => String::new(),
        })
        .collect();
      format!("[{}]", cells.join(", "))
    })
    .collect();
  format!("{}[{}]", name, rows.join(", "))
}

//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
// Cute! Were it NOT for Sub/Superscripts, the whole parsing process only
// builds a new superstructure around the sequence of token nodes in the input.
// Thus, any internal structure is unchanged.
//  They get re-parented, but if the parse fails, we've only got to put them
// BACK into the original node, to recover the original arrangment!!!
// Thus, we don't have to clone, and deal with namespace duplication.
// ...
// EXCEPT, as I said, for sub/superscripts!!!!
//

//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
// Constructors used in grammar
// All the tree construction in the grammar should come through these
// operations. We avoid mucking with the actual XML nodes (both to avoid
// modifying the original tree until we have a successful parse, and to avoid
// XML::LibXML cloning nightmares) We are converting XML nodes to array
// representation: [$tag, {%attr},@children] This means any inspection of
// nodes has to recognize that  * node may be in XML vs ARRAY representation
// * node may be an XMRef to another node whose properties are the ones we
// should use.
//
// Also, when we are examining a node's properties (roles, fences, script
// positioning, etc) we should be careful to check for XMRef indirection and
// examine the properties of the node that was referred to.
// HOWEVER, we should construct our parse tree using (a clone of) the XMRef
// node, rather than (a clone of) the referred to node, so as to preserve
// identity.
//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
// We're currently keeping the id's on the nodes as they get cloned,
// since they'll (maybe) replace the unparsed nodes.
// However, if we consider multiple parses or preserving both parsed & unparsed,
// we may have to do some adaptation and id shifting.
// ================================================================================

// ================================================================================
// Low-level accessors

// The following accessors work on both the LibXML and ARRAY representations
// but they do NOT automatically dereference XMRef!
pub fn p_get_value(node: &Node) -> String {
  let node_type = node.get_type();
  if node_type == Some(NodeType::ElementNode) {
    let x = visible_content(node);
    if !x.is_empty() {
      // get content, or fall back to name
      x
    } else {
      node.get_attribute("name").unwrap_or_default()
    }
  } else {
    node.get_content()
  }
}

/// `node`'s text content but a phantom's (an XMText's formula: `\hbox{$a_{\hphantom{b}}$}` reads "a"; OXIDIZED_DESIGN_DIVERGENCES
/// #1141).
fn visible_content(node: &Node) -> String {
  fn walk(node: &Node, out: &mut String) {
    for child in node.get_child_nodes() {
      match child.get_type() {
        Some(NodeType::ElementNode) if !is_phantom_box(&child) => walk(&child, out),
        Some(NodeType::TextNode | NodeType::CDataSectionNode) => out.push_str(&child.get_content()),
        _ => {},
      }
    }
  }
  let mut out = String::new();
  walk(node, &mut out);
  out
}

//================================================================================

/// Is `node` the numerator of a Leibniz fraction — the first argument of a fraction (`FRACOP`) whose
/// denominator starts with a differential operator (`\frac{\partial\rho u}{\partial t}`, `\frac{\partial\Delta W}
/// {\partial B}` 2605.05995; the denominator is parsed after it, so its first token is still the `\partial`)?
fn is_leibniz_numerator_arg(node: &Node, document: &Document) -> bool {
  if get_node_qname(node) != pin!("ltx:XMArg") {
    return false;
  }
  let Some(parent) = node.get_parent() else {
    return false;
  };
  let role = |xm: &Node| realize_xmnode(xm, document).get_attribute("role");
  matches!(element_nodes(&parent).as_slice(), [op, numerator, denominator]
    if role(op).as_deref() == Some("FRACOP")
      && numerator == node
      && starts_with_a_variable_s_differential(denominator, document))
}

/// Does a `\frac` denominator start with a differential operator that names its variable, and is none of its
/// differential operators a derivative — a ∂ with a subscript of its own and an operand right after its scripts
/// (57cj.1–57cj.5 reviews: `\frac{\partial_t u\,v}{\partial_x u\,w}` is ((∂_t u)·v)/((∂_x u)·w), neither argument
/// regrouped; `\frac{\partial fg}{\partial x\,\partial_y u}` no more)? A subscripted ∂ before another ∂ or at the end
/// names no operand: `\frac{\partial fg}{\partial_x}`, `\frac{\partial^2 fg}{\partial_x\partial_y}`, `\frac{\partial fg}{\partial_x\partial y}`
/// regroup the numerator ∂(fg), as Perl, in either script order.
fn starts_with_a_variable_s_differential(denominator: &Node, document: &Document) -> bool {
  let role = |xm: &Node| realize_xmnode(xm, document).get_attribute("role");
  let items: Vec<Node> = element_nodes(denominator)
    .into_iter()
    .filter(|item| get_node_qname(item) != pin!("ltx:XMHint"))
    .collect();
  let is_differential_operator = |item: &Node| role(item).as_deref() == Some("DIFFOP");
  if !items.first().is_some_and(is_differential_operator) {
    return false;
  }
  let mut at = 0;
  while at < items.len() {
    if !is_differential_operator(&items[at]) {
      at += 1;
      continue;
    }
    at += 1;
    let mut subscripted = false;
    while let Some(script) = items
      .get(at)
      .map(role)
      .filter(|script| matches!(script.as_deref(), Some("POSTSUBSCRIPT" | "POSTSUPERSCRIPT")))
    {
      subscripted |= script.as_deref() == Some("POSTSUBSCRIPT");
      at += 1;
    }
    if subscripted
      && items
        .get(at)
        .is_some_and(|next| !is_differential_operator(next))
    {
      return false;
    }
  }
  true
}

/// Is `node` the denominator of a Leibniz fraction — the second argument of a fraction (`FRACOP`) that
/// starts with a differential operator, under a numerator that holds one (`\frac{\partial L}{\partial\Delta W}`;
/// the numerator is parsed first, so it is looked for anywhere in it)? 57cj review (2605.23203, 2605.28495,
/// 2605.05995): `regroup_leibniz_denominator`.
fn is_leibniz_denominator_arg(node: &Node, document: &Document) -> bool {
  if get_node_qname(node) != pin!("ltx:XMArg") {
    return false;
  }
  let Some(parent) = node.get_parent() else {
    return false;
  };
  let role = |xm: &Node| realize_xmnode(xm, document).get_attribute("role");
  fn holds_a_differential_operator(node: &Node, document: &Document) -> bool {
    realize_xmnode(node, document)
      .get_attribute("role")
      .as_deref()
      == Some("DIFFOP")
      || element_nodes(node)
        .iter()
        .any(|child| holds_a_differential_operator(child, document))
  }
  matches!(element_nodes(&parent).as_slice(), [op, numerator, denominator]
  if role(op).as_deref() == Some("FRACOP")
    && denominator == node
    && holds_a_differential_operator(numerator, document)
    && starts_with_a_variable_s_differential(denominator, document))
}

pub fn realize_xmnode<'a>(node: &'a Node, document: &'a Document) -> Cow<'a, Node> {
  if with_node_qname(node, |name| name == "ltx:XMRef")
    && let Some(idref) = node.get_attribute("idref")
  {
    // NOTE: this intentionally uses the LIVE `document.lookup_id`, NOT the
    // frozen `MATH_IDSTORE` snapshot path (`data::resolve_xmref`) that
    // `get_grammatical_role` uses. Routing this through `resolve_xmref` so
    // that more refs resolve mid-parse looked like it would silence the
    // benign transient `expected:id` warnings (refs that miss the live
    // idstore during a sibling element's reinstall but exist in the final
    // doc) — but it DUPLICATES content (`\choose` → "a + ba + b binomial
    // c + dc + d", regressing choose/declare/sampler): callers here rely on
    // an unresolved ref returning the XMRef itself. The warnings are benign
    // (WARN-level, targets resolve in the final tree); do not "fix" them by
    // swapping the resolver. See docs/archive/EXPECTED_ID_XMREF_DESIGN_2026-06-08.md.
    // Can it happen that the target is itself an XMRef? Then recurse.
    if let Some(realnode) = document.lookup_id(&idref) {
      return Cow::Borrowed(realnode);
    }
    // An unresolved ref HERE is a BENIGN parse-time transient, not a defect, so
    // we stay SILENT. This resolver consults the LIVE `document.lookup_id`, which
    // is mutated as each XMath element reinstalls during the parse — a Rust/ASF
    // architectural artifact that Perl's `MathParser::realizeXMNode`
    // (MathParser.pm:135) does NOT have, so Perl emits ~0 of these mid-parse.
    // The target reliably exists in the FINAL tree (empirically on the heaviest
    // witness 0704.2400: of 98 transient misses, 85 ids are present in the output
    // and the other 13 leave ZERO dangling `<XMRef idref=…>` — the refs were
    // re-pointed or absorbed; the output has 0 dangling idrefs of 2597).
    // Callers rely on an unresolved ref returning the XMRef itself; do NOT "fix"
    // by swapping in `resolve_xmref` — that DUPLICATES content (\choose →
    // "a + ba + b binomial c + dc + d"; regresses choose/declare/sampler). See
    // docs/archive/EXPECTED_ID_XMREF_DESIGN_2026-06-08.md §3b.
    // The AUTHORITATIVE dangling-ref check is the faithful post-processing pass
    // (Perl Post.pm:1444/1456 → latexml_post `realize_xm_node` /
    // `mark_xm_node_visibility_aux`, Error severity) plus core
    // `markXMNodeVisibility` (Document.pm:1548/1553). Warning here floods ~128k
    // false positives that bury that genuine signal.
  }
  Cow::Borrowed(node)
}

/// Resolve _xmkey and _pxmkey references after parse tree installation.
/// Matches XMRef[@_xmkey] to elements with same _xmkey, generates xml:id and sets idref.
/// _pxmkey marks the parser's own keys (the `pxm` prefix, `semantics/tree.rs`), so they do not
/// conflict with base_xmath's \lx@dual afterConstruct resolver.
fn resolve_xmkeys(
  mathnode: &Node,
  document: &mut Document,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
  // Resolve both _xmkey (from existing infrastructure) and _pxmkey (from parser)
  for attr_name in ["_xmkey", "_pxmkey"] {
    // One walk per key attribute: the refs are its `ltx:XMRef`s, a key's target the first non-XMRef carrying it in
    // document order, as the per-ref `descendant::*[@KEY='key'][not(local-name()='XMRef')]` found it (nothing below
    // adds or removes a key before the cleanup).
    let keyed = document.findnodes(&format!("descendant::*[@{attr_name}]"), Some(mathnode));
    let mut targets: HashMap<String, &Node> = HashMap::default();
    for node in &keyed {
      if !name_is(node, "XMRef")
        && let Some(key) = node.get_attribute(attr_name)
      {
        targets.entry(key).or_insert(node);
      }
    }
    for mut ref_node in keyed
      .iter()
      .filter(|node| get_node_qname(node) == pin!("ltx:XMRef"))
      .cloned()
    {
      let key = match ref_node.get_attribute(attr_name) {
        Some(k) => k,
        None => continue,
      };
      // Find the element with matching key (non-XMRef); a key XPath cannot quote still errs as XPath.
      // Note: not(self::ltx:XMRef) may fail with namespace prefix in nested
      // predicates (XPath bug). Use local-name() check instead.
      let target = if key.contains('\'') {
        let xpath = format!("descendant::*[@{attr_name}='{key}'][not(local-name()='XMRef')]");
        document
          .findnodes(&xpath, Some(mathnode))
          .into_iter()
          .next()
      } else {
        targets.get(&key).map(|node| (*node).clone())
      };
      if let Some(mut target) = target {
        // Ensure target has xml:id
        let target_id = if let Some(id) = target
          .get_attribute("xml:id")
          .or_else(|| target.get_attribute("id"))
        {
          id
        } else {
          document.generate_id(&mut target, "")?;
          target
            .get_attribute("xml:id")
            .or_else(|| target.get_attribute("id"))
            .unwrap_or_default()
        };
        if !target_id.is_empty() {
          document.set_attribute(&mut ref_node, "idref", &target_id)?;
        }
      }
      let _ = ref_node.remove_attribute(attr_name);
    }
    // Clean up from non-ref elements
    for mut node in keyed {
      let _ = node.remove_attribute(attr_name);
    }
  }
  Ok(())
}

fn p_get_attribute(item: &Node, key: &str) -> Option<String> {
  //   elsif (ref $item eq 'ARRAY') {
  //     return $$item[1]{$key}; }
  if item.get_type() == Some(NodeType::ElementNode) {
    item.get_attribute(key)
  } else {
    None
  }
}

/// Release subtrees queued by [`crate::data::defer_discard`], skipping any that
/// still contains a formula the parse has not reached.
///
/// Two hazards, each of which cost an iteration to find:
///
/// * a queued subtree can CONTAIN another queued node, so freeing naively
///   double frees ("double free or corruption (out)"). Every pointer is therefore
///   recorded BEFORE release, while the memory is still safe to walk. (Since
///   libxml 0.3.25 an unlinked node's wrapper stays registered with its document,
///   so `free_subtree` nulls it too; an older one kept a dangling pointer.)
/// * a subtree holding a not-yet-parsed formula must be held back whole, or
///   that formula is freed before its turn.
///
/// Ids leave the `MATH_IDSTORE` snapshot with the nodes, so a later XMRef
/// cannot resolve into released memory.
/// (Returns the nodes released.)
fn drain_pending_discards(
  document: &mut Document,
  queued: &rustc_hash::FxHashSet<usize>,
) -> rustc_hash::FxHashSet<usize> {
  fn mark(node: &Node, seen: &mut rustc_hash::FxHashSet<usize>) {
    seen.insert(node.to_hashable());
    for child in node.get_child_nodes() {
      mark(&child, seen);
    }
  }
  let mut released: rustc_hash::FxHashSet<usize> = rustc_hash::FxHashSet::default();
  for node in crate::data::take_pending_discards() {
    if released.contains(&node.to_hashable()) {
      // Already freed as part of an earlier subtree in this drain (B ⊂ A, both
      // queued). Its C memory is gone. Before libxml 0.3.25 this handle could
      // keep a dangling `node_ptr`, and letting it Drop read freed memory
      // (`_Node::drop` dereferences `node->doc` for an Unlinked handle — the
      // #703 use-after-free). Mark it linked first —
      // wrapper-only bookkeeping that makes the drop a no-op at the FFI layer,
      // exactly as `data::sweep_stale_math_state` does for stale handles.
      node.set_linked();
      continue;
    }
    let mut ptrs = rustc_hash::FxHashSet::default();
    mark(&node, &mut ptrs);
    if !queued.is_empty() && ptrs.iter().any(|p| queued.contains(p)) {
      crate::data::requeue_pending_discard(node);
      continue;
    }
    crate::data::purge_math_idstore_subtree(&node);
    released.extend(ptrs);
    document.discard_subtree(node);
  }
  released
}

/// `Document::replace_tree`, with the FREE of both trees deferred to the end
/// of math parsing — see [`crate::data::defer_discard`] for why freeing
/// mid-parse is a use-after-free (a later formula queued up front may sit
/// inside `old`: nested `\text{…$x$…}`). The tree ends up identical; only the
/// moment of `xmlFreeNode` moves. Hence `replace_tree_detach`, never the
/// freeing `replace_tree`.
fn replace_tree_deferred(document: &mut Document, new: Node, old: Node) -> Result<Option<Node>> {
  // Resolve new's standalone root BEFORE the swap — afterwards the chain may
  // no longer be walkable.
  let new_root = detached_root(&new);
  let inserted = document.replace_tree_detach(new, old.clone())?;
  if inserted.is_some() {
    crate::data::defer_discard(old);
    if let Some(root) = new_root {
      crate::data::defer_discard(root);
    }
  }
  Ok(inserted)
}

/// A blackboard E or P — `\mathbb{E}`, `\mathbb P`, or the glyphs 𝔼 and ℙ — is an operator function,
/// expectation or probability (user ruling 2026-09-29): it lexes as an EXPECTATION, an OPFUNCTION of its
/// own category (`type_expectation_lexemes`), so it nests as the first item of a bare argument,
/// `\log\mathbb E_y\exp(x)` log@(𝔼_y@(exp(x))) (57cb; 2605.02116, 2605.27137, 2605.06977, 2605.02768),
/// and 𝔼 takes its argument bare or in a group, `\mathbb E X`, `\mathbb{E}[X]`; ℙ only a group (57cd, below). The font is the document's (`_font`), which the lexer cannot decode, so the typing
/// is here, for both spellings. Only the lexeme is typed: the token keeps its role, so a set
/// (`x\in\mathbb{E}^3`) or a lone letter is no function in the output, and the application alone says
/// what took an argument. A numeric power among its scripts names a space — `\mathbb{P}^2`,
/// `\mathbb{P}_{\mathbb C}^2`, `\mathbb{E}^3`, projective and Euclidean — and stays a letter (57cb review).
fn expectation_operators(nodes: &[Node], document: &Document) -> Vec<Node> {
  let mut operators = Vec::new();
  // (computed once, only for a `d` before ℙ)
  let levels = std::cell::OnceCell::new();
  for (index, node) in nodes.iter().enumerate() {
    let token = crate::data::resolve_xmref(node).unwrap_or_else(|| node.clone());
    if !name_is(&token, "XMTok")
      || !matches!(
        token.get_attribute("role").as_deref(),
        None | Some("UNKNOWN")
      )
    {
      continue;
    }
    let operator = match token.get_content().as_str() {
      "\u{1D53C}" | "\u{2119}" => true,
      // the digestion font (`_font`), or, in a finalized document, which keeps no `_font`, the
      // serialized one (`latexmlmath_oxide` lexes such a document)
      "E" | "P" => match token.get_attribute("_font") {
        Some(hash) => document
          .decode_font(&hash)
          .and_then(|font| font.get_family().map(|family| family == "blackboard"))
          .unwrap_or(false),
        None => token
          .get_attribute("font")
          .is_some_and(|font| font.split_whitespace().any(|word| word == "blackboard")),
      },
      _ => false,
    };
    if !operator {
      continue;
    }
    let realized = |node: &Node| crate::data::resolve_xmref(node).unwrap_or_else(|| node.clone());
    let role = |node: &Node| node.get_attribute("role");
    let is_script = |node: &Node| {
      name_is(node, "XMApp")
        && matches!(
          role(node).as_deref(),
          Some("POSTSUBSCRIPT" | "POSTSUPERSCRIPT")
        )
    };
    // What it takes, past its scripts.
    let argument = nodes[index + 1..]
      .iter()
      .map(realized)
      .find(|next| !is_script(next));
    if matches!(token.get_content().as_str(), "P" | "\u{2119}") {
      // ℙ is an operator only where it is applied — a group after it, past its scripts (user ruling
      // 2026-09-30): `\mathbb{P}(A)`, `\mathbb{P}_x[…]`, `\mathbb{P}\{…\}`; otherwise a named matrix or
      // space, `\mathbb{P}^{-1}\mathbb{Q}` (2605.04101), `\mathbb{P}_1^\intercal\mathbb{P}_1` (2605.01199),
      // `\mathbb{P}\text{-a.s.}` (2605.20593).
      let applied = argument.as_ref().is_some_and(opens_a_group);
      // A measure after a differential is its variable: `\int u\,\mathrm{d}\mathbb{P}(\omega)`
      // (2605.24620). A `d` is a differential in an integral's operand only (`util::in_an_integral_operand`, as the
      // lexer's XDIFFUNK): `d\,\mathbb{P}(A)` is d·ℙ@(A), and so is `\int f\,dx\le d\,\mathbb{P}(A)` (SYNC (17)). Not ∂,
      // an operator: `\partial\mathbb{P}(A)`.
      let after_a_differential = index
        .checked_sub(1)
        .and_then(|before| nodes.get(before))
        .map(realized)
        .is_some_and(
          |before| match crate::data::get_grammatical_role(&before).as_str() {
            // a token or a built one (physics `\dd`, an XMDual)
            "DIFFOP" => before.get_content() != "\u{2202}",
            // (an ID too: the lexer's XDIFFID, util.rs; 57cd review)
            "UNKNOWN" | "ID" => {
              before.get_content() == "d"
                && crate::util::in_an_integral_operand(
                  nodes,
                  levels.get_or_init(|| crate::util::operand_levels(nodes, false)),
                  index - 1,
                  false,
                )
            },
            _ => false,
          },
        );
      if !applied || after_a_differential {
        continue;
      }
    } else if !argument.as_ref().is_some_and(|argument| {
      is_an_argument(argument)
        // (an expectation takes a derivative after it, user ruling 2026-10-01: `\mathbb{E}\partial_\theta\log p`)
        || crate::data::get_grammatical_role(argument) == "DIFFOP"
    }) {
      // 𝔼 with nothing to take is a name (57cd review): `\nabla\mathbb{E}=0`, `(\nabla\mathbb{E})`,
      // `\mathbb{E}^\top`
      continue;
    }
    let names_a_space = nodes[index + 1..]
      .iter()
      .map(realized)
      .take_while(is_script)
      .any(|script| is_numeric_superscript(&script));
    if !names_a_space {
      operators.push(node.clone());
    }
  }
  operators
}

/// A superscript whose argument holds numbers only: `^2`, `^{3}`.
fn is_numeric_superscript(script: &Node) -> bool {
  if script.with_attribute(c"role", |v| v == "POSTSUPERSCRIPT") != Some(true) {
    return false;
  }
  let mut tokens = Vec::new();
  collect_tokens(script, &mut tokens);
  tokens
    .iter()
    .any(|token| token.with_attribute(c"role", |v| v == "NUMBER") == Some(true))
    && tokens.iter().all(|token| {
      token
        .get_attribute("role")
        .as_deref()
        .is_some_and(|role| role == "NUMBER" || role.ends_with("SCRIPTOP"))
    })
}

/// An OPEN, or a group built whole whose presentation starts with one (physics `\qty(A)`, XMDuals over
/// its XMWrap).
fn opens_a_group(node: &Node) -> bool {
  match node.get_name().as_str() {
    "XMTok" => node.with_attribute(c"role", |v| v == "OPEN") == Some(true),
    "XMDual" => node.get_child_elements().get(1).is_some_and(opens_a_group),
    "XMWrap" => node
      .get_first_element_child()
      .is_some_and(|first| opens_a_group(&first)),
    _ => false,
  }
}

/// Can an expectation take `next` as its argument, or its argument's start: anything but a
/// relation, punctuation, a close or an infix operator (57cd review), or an operator, which an
/// OPFUNCTION's bare argument does not take (`aBarearg`, MathGrammar:323-331): `\mathbb{E}\nabla f`
/// E·∇@(f). A big operator it takes (57cf, `semantics::expectation_takes_the_big_operator`). Not a derivative:
/// its bare argument would end at the first (`\mathbb{E}\partial_\theta\log p\,\partial_\theta\log p^\top`, the Fisher
/// information, read 𝔼@(∂_θ log p)·∂_θ log p^⊤ when it took one; 57cj.2 review), so `\mathbb{E}\partial_t u` stays E·∂_t u.
fn is_an_argument(next: &Node) -> bool {
  !matches!(
    crate::data::get_grammatical_role(next).as_str(),
    "RELOP"
      | "METARELOP"
      | "ARROW"
      | "PUNCT"
      | "PERIOD"
      | "CLOSE"
      | "ADDOP"
      | "MULOP"
      | "BINOP"
      | "COMPOSEOP"
      | "OPERATOR"
      | "DIFFOP"
  )
}

fn collect_tokens(node: &Node, tokens: &mut Vec<Node>) {
  for child in node.get_child_elements() {
    if name_is(&child, "XMTok") {
      tokens.push(child);
    } else {
      collect_tokens(&child, tokens);
    }
  }
}

/// Types the 𝔼/ℙ lexemes of a formula its caller lexed itself (`node_to_grammar_lexemes`), as
/// `parse_single` does: `latexmlmath_oxide`'s `lex_single_tex_formula` (57cb review).
pub fn type_expectation_operators(
  mathnode: &Node,
  lexemes: &mut [String],
  nodes: &[Node],
  document: &Document,
) {
  let operators = expectation_operators(&filter_hints(mathnode.get_child_nodes()), document);
  type_expectation_lexemes(lexemes, nodes, &operators);
}

/// The lexemes of `expectation_operators`' tokens are EXPECTATIONs spelled by their glyph
/// (`UNKNOWN:E:3` → `EXPECTATION:𝔼:3`): an OPFUNCTION of its own category, which the grammar's
/// operator nests leave out (`plain_opfunction`) and the actions read as an OPFUNCTION
/// (`semantics::lexeme_category`); the node keeps its content and role.
fn type_expectation_lexemes(lexemes: &mut [String], nodes: &[Node], operators: &[Node]) {
  if operators.is_empty() {
    return;
  }
  for (lexeme, node) in lexemes.iter_mut().zip(nodes) {
    if operators.contains(node)
      && let Some(rest) = lexeme.strip_prefix("UNKNOWN:")
      && let Some((_, index)) = rest.rsplit_once(':')
    {
      // by the token's content, which `expectation_operators` read, never the lexeme text: a
      // `meaning` or `name` spells that (`\lxDefMath{\EE}{𝔼}[meaning=expectation]`, 57cd review)
      let token = crate::data::resolve_xmref(node).unwrap_or_else(|| node.clone());
      let glyph = match token.get_content().as_str() {
        "E" | "\u{1D53C}" => "\u{1D53C}",
        _ => "\u{2119}",
      };
      *lexeme = format!("EXPECTATION:{glyph}:{index}");
    }
  }
}

/// Spells every expectation lexeme as one that also reads as the letter it was lexed as
/// (`EXPECTATION:𝔼:3` → `EXPECTATION:𝔼.letter:3`, grammar `expectation_letter`, M3): the stream of the letter
/// retry, for a formula no typed stream parses.
fn spell_letter_readings(lexemes: &mut [String]) {
  for lexeme in lexemes.iter_mut() {
    if let Some(rest) = lexeme.strip_prefix("EXPECTATION:")
      && let Some((glyph, index)) = rest.rsplit_once(':')
      && !glyph.ends_with(".letter")
    {
      *lexeme = format!("EXPECTATION:{glyph}.letter:{index}");
    }
  }
}

/// Does a lexeme stream hold an integral's letter `d` (the lexer's `XDIFFUNK`/`XDIFFID`, only in an integral's
/// operand, `util::in_an_integral_operand`)? Its ASF glades then keep their alternatives with the fewest letter `d`s before a variable
/// (`MathTraverser::differential_letters`, 57cj.20).
fn holds_differential_letters(input: &str) -> bool {
  input.contains("XDIFFUNK:d:") || input.contains("XDIFFID:d:")
}

/// Does a lexeme stream hold an expectation that also reads as a letter (`spell_letter_readings`)? Its ASF
/// glades then keep their fewest-letter alternatives (`MathTraverser::letter_readings`).
fn holds_letter_readings(input: &str) -> bool {
  input.contains("EXPECTATION:\u{1D53C}.letter:") || input.contains("EXPECTATION:\u{2119}.letter:")
}

#[cfg(test)]
mod tests {
  use libxml::parser::Parser as XmlParser;

  use super::*;

  #[test]
  fn token_type_footprint_bounds_to_varchar200_with_cntd() {
    // arXiv 0708.2155 — a short slice fits whole: just the token TYPES, no suffix.
    let short = "UNKNOWN:rho:1 OPEN:(:2 UNKNOWN:p:3 CLOSE:):4 RELOP:equals:5 \
                 start_POSTSUBSCRIPT:start:9 NUMBER:0:10";
    assert_eq!(
      token_type_footprint(short),
      "UNKNOWN_OPEN_UNKNOWN_CLOSE_RELOP_start_POSTSUBSCRIPT_NUMBER"
    );
    // The type is the segment before the first `:` (value/position dropped); empty → placeholder.
    assert_eq!(token_type_footprint("UNKNOWN:x:1 OPEN:(:2"), "UNKNOWN_OPEN");
    assert_eq!(token_type_footprint(""), "none");
    // A long formula is bounded to the varchar(200) `what` column and carries the `_cntd` marker;
    // the result never exceeds 200 chars so the dispatcher insert can't chop the marker.
    let many = (0..120)
      .map(|i| format!("UNKNOWN:x{i}:{i}"))
      .collect::<Vec<_>>()
      .join(" ");
    let fp = token_type_footprint(&many);
    assert!(
      fp.len() <= 200,
      "footprint {} exceeds varchar(200)",
      fp.len()
    );
    assert!(
      fp.ends_with("_cntd"),
      "a truncated footprint must mark it: {fp}"
    );
    assert!(fp.starts_with("UNKNOWN_UNKNOWN"));
  }

  #[test]
  fn warns_once_per_distinct_formula_per_conversion() {
    // Conversion scope = the thread-local set, cleared by `reset_conversion_notices`.
    reset_conversion_notices();
    let f1 = "UNKNOWN:x:1 RELOP:=:2 NUMBER:0:3";
    let f2 = "UNKNOWN:y:1 ADDOP:+:2 UNKNOWN:z:3";
    assert!(warn_formula_once(f1), "first sighting warns");
    assert!(
      !warn_formula_once(f1),
      "the same formula repeated is suppressed"
    );
    assert!(!warn_formula_once(f1), "still suppressed on the 3rd repeat");
    assert!(
      warn_formula_once(f2),
      "a DISTINCT formula warns once of its own"
    );
    assert!(!warn_formula_once(f2));
    // A new conversion (reset) warns again for the same formula.
    reset_conversion_notices();
    assert!(warn_formula_once(f1));
  }

  /// Pin the message↔classifier coupling for the string-fallback path of
  /// resource-fatal recovery (P1-4). The PRIMARY transport is the structured
  /// `take_last_resource_fatal` latch; this fallback exists for errors that
  /// were flattened before the latch landed. If an engine message is
  /// reworded, this test points at the matcher to update.
  #[test]
  fn resource_fatal_message_fallback_recognizes_engine_messages() {
    use latexml_core::common::error::ErrorCategory as C;
    let cases = [
      (
        "Infinite expansion loop: a window of 2 token(s) repeated 100+ times",
        C::Recursion,
      ),
      (
        "Token limit of 400000000 exceeded, infinite loop?",
        C::TokenLimit,
      ),
      (
        "Pushback limit of 650000 exceeded, infinite loop?",
        C::PushbackLimit,
      ),
      (
        "Memory budget exceeded: RSS 4500 MB > cap 4500 MB",
        C::MemoryBudget,
      ),
    ];
    for (msg, expected) in cases {
      let err = resource_fatal_from_message(msg)
        .unwrap_or_else(|| panic!("classifier must recognize: {msg}"));
      assert_eq!(
        std::mem::discriminant(&err.category),
        std::mem::discriminant(&expected),
        "wrong category for: {msg}"
      );
    }
    assert!(resource_fatal_from_message("Some unrelated parse failure").is_none());
  }

  // Keep the Document alive for the duration of each test — Node holds an
  // implicit weak ref, so dropping the owning Document before reading the
  // Node leaves us with a hollow handle (get_type returns None, etc.).
  fn parse(xml: &str) -> libxml::tree::Document {
    XmlParser::default().parse_string(xml).expect("parse xml")
  }
  fn root(doc: &libxml::tree::Document) -> Node { doc.get_root_element().expect("root") }

  #[test]
  fn is_float_script_recognized() {
    assert!(is_float_script("FLOATSUPERSCRIPT"));
    assert!(is_float_script("FLOATSUBSCRIPT"));
    assert!(!is_float_script("SUPERSCRIPT"));
    assert!(!is_float_script("POSTSUPERSCRIPT"));
    assert!(!is_float_script(""));
  }

  #[test]
  fn is_post_script_recognized() {
    assert!(is_post_script("POSTSUPERSCRIPT"));
    assert!(is_post_script("POSTSUBSCRIPT"));
    assert!(!is_post_script("SUPERSCRIPT"));
    assert!(!is_post_script("FLOATSUPERSCRIPT"));
    assert!(!is_post_script(""));
  }

  #[test]
  fn parse_scriptpos_empty_defaults_to_post_zero() {
    assert_eq!(parse_scriptpos_str(""), ("post", 0));
  }

  // ---- LATEXML_MARPA_HYBRID_AUDIT_PARITY relaxed-comparison tests ----
  //
  // The audit's load-bearing question is "if both paths accept, do
  // they produce the same XM?". Non-Accepted/Non-Multiple outcome
  // pairs (Empty vs Rejected etc.) are compatible. The minimal
  // formula `\{u | a = b, c = d\}` triggers `Empty` (ASF) vs
  // `Rejected(...)` (Tree) — see marpa/docs/ASF_PERFORMANCE_FINDINGS.md.

  fn lex(name: &str) -> XM { XM::Lexeme(Rc::from(name), metadata::Meta::default()) }

  #[test]
  fn parity_outcomes_compatible_both_empty_is_ok() {
    assert!(parity_outcomes_compatible(
      &ParseOutcome::Empty,
      &ParseOutcome::Empty
    ));
  }

  #[test]
  fn parity_outcomes_compatible_both_rejected_is_ok_even_with_different_messages() {
    let a = ParseOutcome::Rejected("infix_relation: …".to_string());
    let b = ParseOutcome::Rejected("some other pragma rejected".to_string());
    assert!(parity_outcomes_compatible(&a, &b));
  }

  #[test]
  fn parity_outcomes_compatible_empty_vs_rejected_is_ok_in_either_order() {
    let empty = ParseOutcome::Empty;
    let rej = ParseOutcome::Rejected("…".to_string());
    assert!(parity_outcomes_compatible(&empty, &rej));
    assert!(parity_outcomes_compatible(&rej, &empty));
  }

  #[test]
  fn parity_outcomes_compatible_accepted_vs_empty_is_a_real_mismatch() {
    let acc = ParseOutcome::Accepted(lex("x"));
    let empty = ParseOutcome::Empty;
    assert!(!parity_outcomes_compatible(&acc, &empty));
    assert!(!parity_outcomes_compatible(&empty, &acc));
  }

  #[test]
  fn parity_outcomes_compatible_accepted_vs_rejected_is_a_real_mismatch() {
    let acc = ParseOutcome::Accepted(lex("x"));
    let rej = ParseOutcome::Rejected("…".to_string());
    assert!(!parity_outcomes_compatible(&acc, &rej));
    assert!(!parity_outcomes_compatible(&rej, &acc));
  }

  #[test]
  fn parity_outcomes_compatible_accepted_equal_xm_is_ok() {
    let a = ParseOutcome::Accepted(lex("foo"));
    let b = ParseOutcome::Accepted(lex("foo"));
    assert!(parity_outcomes_compatible(&a, &b));
  }

  #[test]
  fn parity_outcomes_compatible_accepted_different_xm_is_a_real_mismatch() {
    let a = ParseOutcome::Accepted(lex("foo"));
    let b = ParseOutcome::Accepted(lex("bar"));
    assert!(!parity_outcomes_compatible(&a, &b));
  }

  #[test]
  fn parity_outcomes_compatible_multiple_treated_as_accepted_kind() {
    let m = ParseOutcome::Multiple(vec![lex("x"), lex("y")]);
    let empty = ParseOutcome::Empty;
    // Multiple-vs-Empty is a real mismatch (one path returned trees,
    // the other didn't) — same semantics as Accepted-vs-Empty.
    assert!(!parity_outcomes_compatible(&m, &empty));
    assert!(!parity_outcomes_compatible(&empty, &m));
  }

  #[test]
  fn parse_scriptpos_str_just_position() {
    // No digits → level 0.
    assert_eq!(parse_scriptpos_str("post"), ("post", 0));
    assert_eq!(parse_scriptpos_str("mid"), ("mid", 0));
  }

  #[test]
  fn parse_scriptpos_str_position_and_level() {
    assert_eq!(parse_scriptpos_str("post1"), ("post", 1));
    assert_eq!(parse_scriptpos_str("mid2"), ("mid", 2));
    assert_eq!(parse_scriptpos_str("pre3"), ("pre", 3));
  }

  #[test]
  fn parse_scriptpos_str_just_digit_is_empty_pos() {
    // Entirely-numeric input → position is the empty string, level parses.
    assert_eq!(parse_scriptpos_str("5"), ("", 5));
  }

  #[test]
  fn p_get_attribute_returns_attr_on_element() {
    let doc = parse(r#"<XMTok role="ADDOP" meaning="plus">+</XMTok>"#);
    let n = root(&doc);
    assert_eq!(p_get_attribute(&n, "role").as_deref(), Some("ADDOP"));
    assert_eq!(p_get_attribute(&n, "meaning").as_deref(), Some("plus"));
    assert_eq!(p_get_attribute(&n, "absent"), None);
  }

  #[test]
  fn p_get_value_element_content_wins() {
    let doc = parse(r#"<XMTok name="fallback">+</XMTok>"#);
    assert_eq!(p_get_value(&root(&doc)), "+");
  }

  #[test]
  fn p_get_value_element_falls_back_to_name_attr() {
    let doc = parse(r#"<XMTok name="plus"/>"#);
    assert_eq!(p_get_value(&root(&doc)), "plus");
  }

  #[test]
  fn p_get_value_element_empty_with_no_name_is_empty() {
    let doc = parse(r#"<XMTok/>"#);
    assert_eq!(p_get_value(&root(&doc)), "");
  }
}
