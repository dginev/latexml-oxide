//! Guards for NUMBERMATHSYM: a kernel math symbol keeps the number of the `\mathchardef` it displaces (the dump's), and
//! `\number`, `\the`, `\count0=`, `\numexpr`, `\mathchar`, `\mathcode…=` and `\mathchardef…=` read it as TeX reads a
//! `math_given` integer (tex.web §413); `\DeclareMathSymbol` numbers a kernel symbol font's symbol as latex.ltx:13528
//! does (OXIDIZED_DESIGN_DIVERGENCES #1292). The numbers come from the latex dump, so each guard skips visibly without
//! one. Each repro is distinct: a reader of the number (`\number`/`\the`/`\count`/`\numexpr`, the `\edef` idiom,
//! `\mathchar` in a box, `\mathcode`, `\mathchardef`), the meaning's copy and replacement, `\DeclareMathSymbol`'s two
//! font kinds, and amsmath's operators (the approved divergence of #1292).

use latexml::util::test::{
  assert_all_elements, dump_available, error_count, kpse_has, markup_text, warning_count,
  xml_element,
};

use super::perfect_kernel_batchz4::run;

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/",
      $name,
      ".tex"
    ))
  };
}

fn fatal_count(log: &str) -> usize { log.lines().filter(|l| l.starts_with("Fatal:")).count() }

/// The numbers are the latex dump's: without one, prints the visible SKIP line.
fn has_dump(test: &str) -> bool {
  if !dump_available() {
    eprintln!("SKIP {test}: no latex dump (the kernel symbols' numbers are the dump's)");
    return false;
  }
  true
}

/// The text of the document's first paragraph.
fn first_text(xml: &str) -> String {
  markup_text(&xml_element(xml, "p", &[]).unwrap_or_else(|| panic!("no <p>: {xml}")))
}

/// `\number`, `\the`, `\count0=` and `\numexpr` of `\partial`, `\alpha`, `\sum`, `\leq` print pdflatex's numbers. Red
/// (main 3990bda4699): `N:0∂,0α,0∑,0≤.`, 6 Warnings and 2 Errors `You can't use \partial after \the`.
#[test]
fn kernel_symbol_numbers_are_their_mathchardefs() {
  if !has_dump("kernel_symbol_numbers_are_their_mathchardefs") {
    return;
  }
  let (log, xml) = run(repro!("mathsym_number_is_its_mathchardef"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    first_text(&xml),
    "N:320,267,4944,12820. T:320,267. C:320. E:321."
  );
}

/// The papers' `\edef\partial{\mathchar\number\partial\noexpand\!}` is `\mathchar320 \!`: ∂ with its negative thin
/// space. Red (main): `\partial` defined as itself, Fatal:Stomach:MemoryBudget (1403.2526, 2406.19197 and five more).
#[test]
fn mathchar_number_partial_idiom_is_partial() {
  if !has_dump("mathchar_number_partial_idiom_is_partial") {
    return;
  }
  let (log, xml) = run(repro!("mathsym_mathchar_number_idiom"));
  assert_eq!(
    (error_count(&log), warning_count(&log), fatal_count(&log)),
    (0, 0, 0),
    "{log}"
  );
  assert_all_elements(
    &xml,
    "XMTok",
    &["role=\"DIFFOP\""],
    &["<XMTok meaning=\"partial-differential\" role=\"DIFFOP\" rpadding=\"-1.7pt\">∂</XMTok>"; 2],
  );
}

/// The idiom after the raw mathdesign, which redeclares the symbol fonts but not `\partial`: the same ∂. Distinct: the
/// raw package's `\DeclareSymbolFont`s replace the kernel's `\sym<font>` families before the `\edef`. Red (main): Fatal.
#[test]
fn mathchar_number_partial_idiom_after_mathdesign() {
  if !has_dump("mathchar_number_partial_idiom_after_mathdesign") {
    return;
  }
  if !kpse_has("mathdesign.sty") {
    eprintln!(
      "SKIP mathchar_number_partial_idiom_after_mathdesign: no mathdesign.sty in this TeX tree"
    );
    return;
  }
  let (log, xml) = run(repro!("mathsym_mathchar_number_idiom_mathdesign"));
  assert_eq!((error_count(&log), fatal_count(&log)), (0, 0), "{log}");
  assert_all_elements(
    &xml,
    "XMTok",
    &["role=\"DIFFOP\""],
    &["<XMTok meaning=\"partial-differential\" role=\"DIFFOP\" rpadding=\"-1.7pt\">∂</XMTok>"; 2],
  );
}

/// `\hbox{$\mathchar\sim$}` and `$x\mathchar\frown y$` print ∼ and ⌢. Red (main): a Γ (`\mathchar0`) before each, 2 Warnings.
#[test]
fn mathchar_of_a_symbol_is_that_symbol() {
  if !has_dump("mathchar_of_a_symbol_is_that_symbol") {
    return;
  }
  let (log, xml) = run(repro!("mathsym_mathchar_of_symbol_in_hbox"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_all_elements(&xml, "XMTok", &["role=\"RELOP\""], &[
    "<XMTok meaning=\"similar-to\" role=\"RELOP\">∼</XMTok>",
    "<XMTok role=\"RELOP\">⌢</XMTok>",
  ]);
  assert!(!xml.contains('Γ'), "{xml}");
}

/// `{\mathcode`l=\ell $l+1$}` prints ℓ+1, and the group restores l. Red (main): Γ before ℓ, 1 Warning.
#[test]
fn mathcode_set_to_a_symbol_prints_it() {
  if !has_dump("mathcode_set_to_a_symbol_prints_it") {
    return;
  }
  let (log, xml) = run(repro!("mathsym_mathcode_to_symbol"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_all_elements(&xml, "XMTok", &["role=\"UNKNOWN\""], &[
    "<XMTok role=\"UNKNOWN\">ℓ</XMTok>",
    "<XMTok font=\"italic\" role=\"UNKNOWN\">l</XMTok>",
  ]);
}

/// `\mathchardef\myphi=\varphi` makes `\myphi` `\varphi`'s φ. Red (main): Γ before φ, 1 Warning.
#[test]
fn mathchardef_from_a_symbol_is_that_symbol() {
  if !has_dump("mathchardef_from_a_symbol_is_that_symbol") {
    return;
  }
  let (log, xml) = run(repro!("mathsym_mathchardef_from_symbol"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_all_elements(&xml, "XMTok", &["role=\"UNKNOWN\""], &[
    "<XMTok font=\"italic\" name=\"myphi\" role=\"UNKNOWN\">φ</XMTok>",
    "<XMTok font=\"italic\" name=\"varphi\" role=\"UNKNOWN\">φ</XMTok>",
  ]);
}

/// A `\let` copy of a symbol, the paper's or the kernel's `\le`, has its number. Red (main): `L:0∂,0≤.`, 2 Warnings.
#[test]
fn let_copy_of_a_symbol_has_its_number() {
  if !has_dump("let_copy_of_a_symbol_has_its_number") {
    return;
  }
  let (log, xml) = run(repro!("mathsym_number_follows_let_copy"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(first_text(&xml), "L:320,12820.");
}

/// `\let\partial\relax` leaves no number: the Missing-number Warning and 0, as before (pdflatex: 1 error, 0). A
/// no-regression guard (the brief's (7)): the number is the meaning's, not the name's.
#[test]
fn symbol_let_to_relax_has_no_number() {
  if !has_dump("symbol_let_to_relax_has_no_number") {
    return;
  }
  let (log, xml) = run(repro!("mathsym_number_dropped_by_relax"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains("Warning:expected:<number> Missing number, treated as zero"),
    "{log}"
  );
  assert_eq!(first_text(&xml), "R:0.");
}

/// `\DeclareMathSymbol` from `symbols`, `letters` (class `\mathalpha`), `operators` (class `3`) and `largesymbols`
/// numbers the symbol class·"1000 + family·"100 + slot, the class of a `\let` copy of `\mathrel` 3 (`\mathchar@type`
/// tests by `\ifx`). Red (main): `A:0∼,0α,0=,0∼,0∑.`, 5 Warnings.
#[test]
fn declared_kernel_font_symbol_has_its_number() {
  if !has_dump("declared_kernel_font_symbol_has_its_number") {
    return;
  }
  let (log, xml) = run(repro!("mathsym_declaremathsymbol_number"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(first_text(&xml), "A:12824,28939,12349,12824,9040. ∼α=");
}

/// A symbol of a font the kernel does not declare (AMSa) keeps no number: the Missing-number Warning, as before
/// (pdflatex 13374, row AMSSYMBOLNUMBERS). A no-regression guard (the brief's (9)): its `\sym<font>` is the `\z@` stub.
#[test]
fn declared_other_font_symbol_has_no_number() {
  if !has_dump("declared_other_font_symbol_has_no_number") {
    return;
  }
  let (log, xml) = run(repro!("mathsym_declaremathsymbol_other_font_number"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  // (the 0, then `\fooc` itself, which the scan left unread)
  assert_eq!(first_text(&xml), "B:0⩾. ⩾");
}

/// After amsmath, `\number\sum`, `\number\prod` and `\number\colon` keep the kernel numbers, and the `\edef` idiom
/// prints ∑, with no Error: an approved divergence (DG 2026-12-11; OXIDIZED_DESIGN_DIVERGENCES #1292). TeX's amsmath
/// makes them macros (amsmath.sty:318-347, :409), so pdflatex reads 0 + "Missing number" and prints Γ∑; our amsmath
/// keeps them primitives (OD #1100), where a 0 would re-loop the idiom (row AMSDOTSBNUMBER). Distinct: a package
/// binding over the kernel symbols, not a raw one. Red (main): 4 Missing-number Warnings, Fatal:Timeout:Recursion.
#[test]
fn amsmath_operators_keep_their_numbers() {
  if !has_dump("amsmath_operators_keep_their_numbers") {
    return;
  }
  let (log, xml) = run(repro!("mathsym_amsmath_operator_number"));
  assert_eq!(
    (error_count(&log), warning_count(&log), fatal_count(&log)),
    (0, 0, 0),
    "{log}"
  );
  // (the numbers, then the idiom's formula, ∑ with no Γ before it)
  assert_eq!(first_text(&xml), "S:4944. P:4945. C:24634.∑iai");
  assert_all_elements(&xml, "XMTok", &["role=\"SUMOP\""], &[
    "<XMTok mathstyle=\"text\" meaning=\"sum\" role=\"SUMOP\" scriptpos=\"mid1\">∑</XMTok>",
  ]);
  assert!(!xml.contains('Γ'), "{xml}");
}
