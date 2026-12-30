//! Red/green guards for batch GNFLINK: what stands in a formula refers from an element the page holds. A page shows
//! one half of an aligned row's `ltx:MathFork` (its cells without their ids, or its whole formula: the stylesheet's
//! choice) and gives a formula in the text of a formula no id, so the scan refers from the row and from the
//! outermost formula (`Scan::fork_depth`, `math_depth`; Perl refers from each, KNOWN_PERL_ERRORS #1705).
use latexml::util::test::xml_elements;

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    (
      $path,
      include_str!(concat!(
        "../../../tools/perfect_kernel/repros/cross-references/",
        $path
      )),
    )
  };
}

/// The in-page link targets of `html`, each checked to be the id of one element of the page.
fn live_links(html: &str, name: &str) -> Vec<String> {
  (html.split("href=\"#").skip(1))
    .map(|link| {
      let target = link.split('"').next().unwrap_or_default();
      let holders = html.matches(&format!(" id=\"{target}\"")).count();
      assert_eq!(holders, 1, "{name}: elements with id {target}\n{html}");
      target.to_string()
    })
    .collect()
}

/// Seven shapes of a citation or `\ref` in the text of a formula (each file's header names its shape and the dead
/// link GNF6 gave): the entry is cited by the row or by the outermost formula, once each, and every link is live,
/// also with ids on the cells (`[ids]latexml.sty`, as every arXiv page is built), which the page does not write.
#[test]
fn in_formula_links_reach_the_page() {
  let cases: [((&str, &str), &[&str]); 7] = [
    (repro!("cited_by_formula_in_text_of_aligned_row.tex"), &[
      "S0.E1",
    ]),
    (repro!("cited_by_text_of_one_aligned_row.tex"), &["S0.E1"]),
    (repro!("cited_by_formula_in_text_of_equation.tex"), &[
      "S0.E1.m1", "p1.m1",
    ]),
    (
      repro!("cited_by_deeper_formula_with_ref_in_aligned_row.tex"),
      &["S1.E1"],
    ),
    (repro!("cited_by_parbox_in_text_of_aligned_rows.tex"), &[
      "S0.E1", "S0.E2",
    ]),
    (
      repro!("cited_by_formula_in_text_of_gather_and_table_cell.tex"),
      &["S0.E1.m1", "p1.m1"],
    ),
    (
      repro!("cited_by_equation_in_parbox_in_text_of_formula.tex"),
      &["p1.m1.1"],
    ),
  ];
  let legs: [&[&str]; 2] = [&[], &["--preload=[ids]latexml.sty"]];
  for (((name, tex), referrers), args) in
    cases.iter().flat_map(|case| legs.map(|args| (*case, args)))
  {
    let (log, pages) = super::glossary_refs_post::convert_html_pages(tex, args, &["t.html"]);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name} {args:?}: {log}"
    );
    let html = &pages[0];
    live_links(html, name);
    let cited_by = xml_elements(html, "span", &["class=\"ltx_bibblock ltx_bib_cited\""]);
    assert_eq!(cited_by.len(), 1, "{name}: {html}");
    let targets: Vec<&str> = (cited_by[0].split("href=\"#").skip(1))
      .map(|link| link.split('"').next().unwrap_or_default())
      .collect();
    assert_eq!(targets, *referrers, "{name} {args:?}: {}", cited_by[0]);
  }
}

/// A `format.name$` pattern without a brace's partner is named in the line that reports it, as bibtex names it
/// (bibtex.web 402 `braces_unbalanced_complaint`; GNF6 printed the unfilled `"{}"`).
#[test]
fn an_unbalanced_name_pattern_is_named_in_its_line() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/index-bib/bst_unbalanced_name_pattern_is_named.tex"
  );
  let (log, _) = super::glossary_refs_post::convert_html_pages(tex, &[], &["t.html"]);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let lines: Vec<&str> = (log.lines())
    .filter(|line| line.contains("brace-balanced"))
    .collect();
  assert_eq!(
    lines,
    ["Info:bibliography:bst \"{ff}{ll{}\" isn't a brace-balanced string"],
    "{log}"
  );
}
