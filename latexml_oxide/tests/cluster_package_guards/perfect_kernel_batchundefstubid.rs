//! Red/green guards for batch UNDEFSTUBID: every use of one undefined name is digested as one `<ltx:ERROR/>` stub
//! (`LogState::error_stubs`), so the stomach's cycle guard, which knows a whatsit by its definition's address, sees a
//! loop over undefined names repeat (2509.22524). Repros expansion-primitives/cycle_guard_undefined_names*.
use latexml::util::test::{convert_files_with, records};

use super::perfect_kernel_batch46::warning_count;

/// Converts `tex` under ar5iv, asserts that it ends in the cycle Fatal of a two-box window, each undefined name of
/// `names` reported once and nothing else, and returns its count of warnings.
fn warnings_before_the_cycle_fatal(tex: &str, names: [&str; 2]) -> usize {
  let (log, _) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  // (the class, the category and the message's start: the rest gives the hold in boxes; the log is megabytes long)
  let heads = |class: &str, chars: usize| -> Vec<String> {
    records(&log, class)
      .map(|line| line.chars().take(chars).collect())
      .collect()
  };
  let fatal = "Fatal:Stomach:Recursion Infinite digestion loop: a window of 2 box(es) repeated";
  assert_eq!(heads("Fatal", fatal.len()), [fatal]);
  let named = |line: String| line.split(' ').next().unwrap_or_default().to_string();
  let errors: Vec<String> = heads("Error", 120).into_iter().map(named).collect();
  assert_eq!(errors, names.map(|name| format!("Error:undefined:{name}")));
  warning_count(&log)
}

/// A loop over two undefined names, no register read. Before: 6 GB of boxes and a memory Fatal.
#[test]
fn a_loop_over_undefined_names_is_a_cycle_fatal() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/expansion-primitives/cycle_guard_undefined_names.tex"
  );
  let warnings = warnings_before_the_cycle_fatal(tex, ["\\undefinedA", "\\undefinedB"]);
  assert_eq!(warnings, 0);
}

/// 2509.22524's loop: each turn warns of a missing number, so the log's size is the loop's length (764,431 warnings
/// before; 50,728 now, the guard's hold of 50,000 boxes past its floor).
#[test]
fn a_loop_over_undefined_names_ends_before_its_warnings_flood() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/expansion-primitives/cycle_guard_undefined_names_read_a_number.tex"
  );
  let warnings = warnings_before_the_cycle_fatal(tex, ["\\XeTeXcharclass", "\\XeTeXcharclassID"]);
  assert!((1..60_000).contains(&warnings), "{warnings} warnings");
}

/// The loop with registers that repeat on each turn, in the preamble and in the body. Before: the gullet's Fatal, after
/// 20,000,000 tokens.
#[test]
fn a_loop_over_undefined_names_with_registers_is_a_cycle_fatal() {
  for tex in [
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/cycle_guard_undefined_names_reset_counter.tex"
    ),
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/cycle_guard_undefined_names_in_the_body.tex"
    ),
  ] {
    let warnings = warnings_before_the_cycle_fatal(tex, ["\\undefinedA", "\\undefinedB"]);
    assert_eq!(warnings, 0);
  }
}
