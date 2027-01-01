//! DISPLAYNOTES: a footnote beside the rows of a display is on the page, once, by the row it belongs to. LaTeXML floats a
//! note out of the formula to the equation (OXIDIZED_DESIGN_DIVERGENCES 272); the page then printed only the rows.
//! Witnesses 2605.29777, 2210.13935, 2502.11323, 2107.02579, 2105.04240.
use libxml::{parser::Parser, tree::Node};
use rustc_hash::FxHashSet;

use super::perfect_kernel_batch46::{convert_html_with, error_count, warning_count};

fn has_class(node: &Node, class: &str) -> bool {
  node
    .get_attribute("class")
    .is_some_and(|c| c.split_whitespace().any(|x| x == class))
}

/// The first descendant `wanted` holds for, in document order.
fn first(node: &Node, wanted: &dyn Fn(&Node) -> bool) -> Option<Node> {
  node.get_child_elements().into_iter().find_map(|c| {
    if wanted(&c) {
      Some(c)
    } else {
      first(&c, wanted)
    }
  })
}

/// The TeX of the formulas of a row, those of its notes aside.
fn formulas(node: &Node) -> String {
  if has_class(node, "ltx_note") {
    String::new()
  } else if node.get_name() == "math" {
    node
      .get_attribute("alttext")
      .unwrap_or_default()
      .replace("\\displaystyle", "")
      .replace(char::is_whitespace, "")
  } else {
    node.get_child_elements().iter().map(formulas).collect()
  }
}

/// `mark words @ formula number` of every note of the page, in document order: its own text (not that of an element in
/// it), the formulas and the number of the nearest equation row around it (`-`: in none).
fn notes(node: &Node, row: &str, ids: &mut FxHashSet<String>, found: &mut Vec<String>) {
  if let Some(id) = node.get_attribute("id") {
    assert!(ids.insert(id.clone()), "the id {id} stands twice");
  }
  let mut row = row.to_string();
  if has_class(node, "ltx_eqn_row") {
    let number = first(node, &|n| {
      has_class(n, "ltx_tag_equation") || has_class(n, "ltx_tag_equationgroup")
    });
    row = formulas(node);
    if let Some(number) = number {
      row.push_str(&format!(" {}", number.get_content().trim()));
    }
  }
  if has_class(node, "ltx_note") {
    let text = |class: &str| first(node, &|n| has_class(n, class));
    let words: String = text("ltx_note_content")
      .map(|c| c.get_child_nodes())
      .unwrap_or_default()
      .iter()
      .filter(|c| c.is_text_node())
      .map(Node::get_content)
      .collect();
    let mark = text("ltx_note_mark")
      .map(|m| m.get_content())
      .unwrap_or_default();
    found.push(format!("{mark} {} @ {}", words.trim(), row.trim()));
  }
  for child in node.get_child_elements() {
    notes(&child, &row, ids, found);
  }
}

fn notes_of_page(tex: &str) -> Vec<String> {
  let (stderr, html) = convert_html_with(tex, "--preload=ar5iv.sty");
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  let doc = Parser::default_html()
    .parse_string(&html)
    .expect("the page parses");
  let mut found = Vec::new();
  notes(
    &doc.get_root_element().expect("a root"),
    "-",
    &mut FxHashSet::default(),
    &mut found,
  );
  found
}

/// The stylesheet: notes that are children of a group (before, between and after its rows, after a nested group, of an
/// `{aligned}`, in a group with no row, in a footnote's own display), and the twins that printed before (21, 31, 71).
/// Red (MAIN1769): only 21, 31, 1 and 71 are on the page.
#[test]
fn display_notes_beside_the_rows_reach_the_page() {
  let found = notes_of_page(include_str!(
    "../../../tools/perfect_kernel/repros/cross-references/display_notes_beside_the_rows.tex"
  ));
  assert_eq!(found, [
    "11 Before. @ a=1 (1a)",
    "12 Between. @ a=1 (1a)",
    "13 After. @ a=2 (1b)",
    "14 Twin. @ a=2 (1b)",
    "21 In words. @ ",
    "22 Nested. @ b=2 (2b)",
    "23 Aligned. @ b=3 (2c)",
    "31 Said. @ ",
    "41 No row. @ -",
    "51 Behind. @ d=1",
    "1 Foot @ -",
    "61  @ e=1 (5)",
    "71 Own. @ f=1 (6)"
  ]);
}
