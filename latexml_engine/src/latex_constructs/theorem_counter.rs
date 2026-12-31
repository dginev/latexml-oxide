//! The name and the counter a theorem declaration gives a theorem ([`define_new_theorem`]).

use latexml_core::binding::counter::dialect::{
  NewCounterOptions, define_counter_ids, is_counter_alias,
};

use super::*;

/// A theorem's name as latex.ltx `\@nthm` and amsthm read it, through `\csname` (`\newtheorem{\zap@space main theorem
/// \@empty}[…]`: 1504.03674, 1605.09748; `\newtheorem*{\fakeenv}`: 2604.21792, 0809.2554). A name whose expansion is
/// not all characters (an active `é` that expands to its accent, 1509.06785) stays as written.
pub(super) fn theorem_name(name: Tokens) -> Result<Tokens> {
  if !name.unlist_ref().iter().any(Token::is_active_or_cs) {
    return Ok(name);
  }
  let expanded = expand_as_csname_text(name.clone())?;
  Ok(
    if expanded.is_empty() || expanded.unlist_ref().iter().any(Token::is_active_or_cs) {
      name
    } else {
      expanded
    },
  )
}

/// How a theorem declared without a shared counter comes by its counter `\c@<name>`.
#[derive(PartialEq)]
enum Allocation {
  /// A counter of its own (latex.ltx:17176-17189 `\@xnthm`, `\@ynthm`: `\@definecounter`).
  New,
  /// The one that stands keeps its register, its resets and its `\the`.
  Refused,
}

/// amsthm.sty:115-117 allocates with `\newcounter`, which refuses a `\c@<name>` the document made before it declared the
/// theorem (`\newaliascnt{rem}{thm}\newtheorem{rem}{Remark}`: the alias stays); ntheorem.sty:841-853 keeps it, but adds
/// the reset. A second declaration of a theorem is one over a binding's set, whose class has none (2406.05221) or shares
/// a counter without `\c@<name>` (1410.2128).
fn allocation(thmset: &str) -> Allocation {
  let declared = is_defined(&s!("\\lx@name@{thmset}"));
  let newcounter = lookup_bool(THEOREM_RELAX_NAMES_NO_COUNTER);
  let kept = newcounter || (lookup_bool(THEOREM_UNNUMBERED_STEPS) && is_counter_alias(thmset));
  if kept && !declared && is_defined(&s!("\\c@{thmset}")) {
    Allocation::Refused
  } else {
    Allocation::New
  }
}

/// Gives the theorem `thmset`, declared without a shared counter, its counter, reset by `within`. `false`: it shares
/// another's through an alias and prints that one's `\the` (without `within`).
pub(super) fn allocate_theorem_counter(
  thmset: &str,
  counter: &str,
  within: Option<&str>,
  idprefix: &str,
) -> Result<bool> {
  let c_counter = s!("\\c@{counter}");
  let alias = is_counter_alias(counter);
  let allocation = allocation(thmset);
  if alias && allocation == Allocation::Refused {
    return Ok(within.is_some());
  }
  // A theorem declared with a counter of its own steps that counter, even where an earlier `\newtheorem{X}[Y]`
  // made X share Y's (latex.ltx `\@xnthm`: `\newcounter{X}`, `\theX` its own): the shared mapping goes, or its
  // numbers step Y's counter and print X's, "Proposition 1.0" (2407.21129, a paper's `\newtheorem{proposition}
  // {Proposition}[section]` over a binding's `[theorem]` one, as tac's binding once declared it) and
  // "Remark 0" (1205.2947, 1307.5990: arxbj's `\newtheorem{rem}{Remark}` over elsart_support's `[thm]` one). Guards
  // `perfect_kernel_batch77v::{newtheorem_over_shared_counter_theorem, elsart_support_theorem_tag_zero}`.
  // A name with a space keeps the mapping to its renamed counter (`main theorem` → `main.theorem`, Perl
  // latex_constructs.pool.ltxml:2903-2907; repro `cross-references/theorem_name_with_space`).
  assign_mapping(
    "counter_for_type",
    thmset,
    (counter != thmset).then(|| counter.to_string()),
  );
  if alias {
    // (`new_counter` ends the alias where `\c@` is free)
    let_i(&T_CS!(&c_counter), &T_RELAX!(), Some(Scope::Global));
  }
  let within = within.unwrap_or("");
  let options = NewCounterOptions {
    idprefix,
    ..NewCounterOptions::default()
  };
  if alias || !is_defined(&c_counter) || resets_anew(counter, within, &allocation) {
    new_counter(counter, within, Some(options))?;
  } else if !is_defined(&s!("\\the{counter}@ID")) {
    define_counter_ids(counter, within, Some(&options))?;
  }
  Ok(true)
}

/// Whether a declaration within `within` finds a counter `within` does not reset yet: a class's theorem declared again
/// (1505.02579: llncs's `theorem`, `\spnewtheorem{theorem}{Theorem}[section]`).
fn resets_anew(counter: &str, within: &str, allocation: &Allocation) -> bool {
  !within.is_empty() && *allocation == Allocation::New && !resets_directly(within, counter)
}
