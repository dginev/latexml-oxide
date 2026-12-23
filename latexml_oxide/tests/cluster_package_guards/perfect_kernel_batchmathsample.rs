//! MATHSAMPLE: the retries of a formula with deeper bar fences (Perl's `MAX_ABS_DEPTH`) judge one sample of trees
//! (`latexml_math_parser::semantics::bar_depth`), and leave what sampling at each depth did.
use super::perfect_kernel_batch46::{convert_with_setup_then, error_count, warning_count};

const ROWS: &str =
  include_str!("../../../tools/perfect_kernel/repros/math-parse/bar_retries_share_one_sample.tex");

/// A document of `formulas`, one a paragraph.
fn document(formulas: &[&str]) -> String {
  let body = formulas
    .iter()
    .map(|formula| format!("${formula}$\n\n"))
    .collect::<String>();
  format!("\\documentclass{{article}}\\begin{{document}}\n{body}\\end{{document}}\n")
}

/// The log, the XML and the trees built, no clock cutting a sample; `alternatives`: the second chance's budget.
fn sampled(tex: &str, alternatives: Option<usize>) -> (String, String, usize) {
  let setup = move || {
    latexml_math_parser::set_parse_deadlines_override(Some(std::time::Duration::from_secs(3600)));
    latexml_math_parser::set_asf_second_chance_alternatives_override(alternatives);
  };
  convert_with_setup_then(tex, None, setup, |_| latexml_math_parser::sampled_trees())
}

/// Three depths, one sample: 332 trees were built three times, 39 three times.
#[test]
fn the_retries_build_no_tree_again() {
  for (formula, trees) in [
    ("|||x|-|y||-|z||+|a|+|b|+|c|+|d|=|e", 332),
    ("|||x|-|y||-|z||+|a|+|b|=|d", 39),
  ] {
    let (log, xml, built) = sampled(&document(&[formula]), None);
    assert_eq!(error_count(&log), 0, "{log}");
    assert_eq!(warning_count(&log), 1, "{log}");
    assert_eq!(xml.matches("ltx_math_unparsed").count(), 1, "{xml}");
    assert_eq!(built, trees, "{formula}");
  }
}

/// With no budget for the forest, only the sampled trees mark a set's bar: a retry that builds none still marks it.
#[test]
fn a_retry_leaves_the_marks_of_its_trees() {
  let (log, xml, _) = sampled(ROWS, Some(1));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(xml.matches(r#"role="MIDDLE""#).count(), 2, "{xml}");
}

const SETTLED: &str =
  include_str!("../../../tools/perfect_kernel/repros/math-parse/bar_forest_settles_the_sample.tex");

/// The forest read after 200 rejected trees ends the sample: at once (`||x|-|y||+…`, a retry), or as soon as the sample
/// has numbered the nodes the forest refers to, or the last formula's ids would move.
#[test]
fn the_forest_settles_a_rejected_sample() {
  let (log, xml, built) = sampled(SETTLED, None);
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 3, "{log}");
  assert_eq!(xml.matches("ltx_math_unparsed").count(), 1, "{xml}");
  assert!(xml.contains(r#"<XMDual xml:id="p3.m1.4">"#), "{xml}");
  assert!(
    built < 4000,
    "{built} trees built, over 12,000 without the forest"
  );
}
