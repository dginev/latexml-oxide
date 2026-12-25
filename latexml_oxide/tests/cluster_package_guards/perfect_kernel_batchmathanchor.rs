//! MATHANCHOR: a `\hypertarget` in a formula is a link's target on the page, once, under the author's name.
use latexml::util::test::{error_count, warning_count};

use super::glossary_refs_post::convert_html_pages;

/// Each of `names` is one element's id over all `pages`, each of `links` is there, and no link has lost its target.
fn assert_targets(tex: &str, args: &[&str], pages: &[&str], names: &[&str], links: &[&str]) {
  let (log, html) = convert_html_pages(tex, args, pages);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let html = html.concat();
  for name in names {
    let id = format!(" id=\"{name}\"");
    assert_eq!(html.matches(&id).count(), 1, "{name}: {html}");
  }
  for link in links {
    assert!(html.contains(&format!("href=\"{link}\"")), "{link}: {html}");
  }
  assert!(!html.contains("ltx_ref_self"), "a dead link: {html}");
  assert!(
    !html.contains("name=\"\""),
    "a target without a name: {html}"
  );
}

/// Targets in text formulas, `align`, `cases`, an array, a script, and in both cells of a lone `aligned`'s row.
#[test]
fn targets_in_formulas_are_reached() {
  // with content MathML beside the shown copy, and as the only copy
  for args in [&[][..], &["--pmml", "--cmml"], &["--nopmml", "--cmml"]] {
    assert_targets(
      include_str!(
        "../../../tools/perfect_kernel/repros/cross-references/targets_in_displays_keep_their_names.tex"
      ),
      args,
      &["t.html"],
      &["def..a", "A1", "S", "Act", "TX", "sub", "dup"],
      &["#def..a", "#A1", "#S", "#Act", "#TX", "#sub", "#dup"],
    );
  }
  assert_targets(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/target_in_a_lone_aligned_keeps_its_name.tex"
    ),
    &[],
    &["t.html"],
    &["E1"],
    &["#E1"],
  );
  assert_targets(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/targets_beside_a_formula.tex"
    ),
    &[],
    &["t.html"],
    &["pi", "M", "TG"],
    &["#pi", "#M", "#TG"],
  );
}

/// A target in a formula of the first section, linked from the second section's page.
#[test]
fn a_link_to_a_formula_of_another_page_names_the_page() {
  assert_targets(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/targets_in_formulas_of_another_page.tex"
    ),
    &["--splitat=section"],
    &["t.html", "S1.html", "S2.html"],
    &["def..x", "def..phi"],
    &["S1.html#def..x", "S1.html#def..phi"],
  );
}
