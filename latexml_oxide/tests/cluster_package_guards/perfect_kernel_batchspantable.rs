//! Guards for batch SPANTABLE (OXIDIZED_DESIGN_DIVERGENCES #1568): a tabular in a box, or between words, is an HTML
//! `<table>` whose cells span. The XML was right before, so these read the page. Every guard but the last is red on the
//! base, where each `table` reads `span` and no cell spans. How the tables stand is measured in a browser
//! (`browser/box_tables.rs`). Repros `alignment/boxed_table_*`, `table_inside_a_sentence_spans`.
use super::perfect_kernel_batchphantom::html_of;

/// Each tabular of the page in document order: its tag, then each spanning cell as `text[colspan x rowspan]`. Asserts
/// that no block element stands in a `<p>`, a heading, an `<em>` or an `<a>`, which a browser would close or refuse, nor in
/// a `<span>` (but a `<section>`, which Perl writes in any context). A `<foreignObject>` starts afresh, as in a browser.
fn tables(repro: &str) -> Vec<String> {
  let html = html_of(repro);
  let mut open: Vec<&str> = Vec::new();
  let mut found = Vec::new();
  for (start, _) in html.match_indices('<') {
    let (tag, rest) = html[start + 1..].split_once('>').expect("a closed tag");
    let name = tag.split([' ', '\n', '/']).next().unwrap_or("");
    if let Some(closed) = tag.strip_prefix('/') {
      while open.pop().is_some_and(|opened| opened != closed) {}
      continue;
    }
    if name.is_empty() || name.starts_with(['!', '?']) {
      continue;
    }
    if [
      "table",
      "div",
      "p",
      "figure",
      "section",
      "blockquote",
      "ul",
      "h2",
      "h6",
    ]
    .contains(&name)
    {
      let parent = open
        .iter()
        .rev()
        .take_while(|parent| **parent != "foreignObject")
        .find(|parent| ["p", "h2", "h6", "em", "a"].contains(parent))
        .or(
          open
            .last()
            .filter(|parent| **parent == "span" && name != "section"),
        );
      assert_eq!(parent, None, "a <{name}> in it: {tag}");
    }
    let attribute = |key: &str| {
      let value = tag.split_once(&format!(" {key}=\""))?.1.split('"').next()?;
      value.parse::<usize>().ok()
    };
    if tag.contains("class=\"ltx_tabular") {
      found.push(name.to_string());
    }
    if attribute("colspan").is_some() || attribute("rowspan").is_some() {
      let cell = rest.split(&format!("</{name}>")).next().unwrap_or("");
      let text: String = format!(">{cell}")
        .split('<')
        .filter_map(|piece| Some(piece.split_once('>')?.1.trim()))
        .collect();
      let (across, down) = (
        attribute("colspan").unwrap_or(1),
        attribute("rowspan").unwrap_or(1),
      );
      found.push(format!("{text}[{across}x{down}]"));
    }
    if !tag.ends_with('/') && !["meta", "link", "br", "img", "hr", "input"].contains(&name) {
      open.push(name);
    }
  }
  found
}

macro_rules! assert_tables {
  ($repro:literal, $expected:expr) => {
    assert_eq!(
      tables(include_str!(concat!(
        "../../../tools/perfect_kernel/repros/alignment/",
        $repro,
        ".tex"
      ))),
      $expected,
      "{}",
      $repro
    );
  };
}

/// A table in an adjustbox, a frame, a boxed minipage and a scaled box beside words, and between words alone.
#[test]
fn a_table_in_a_box_or_between_words_spans() {
  let head_and_roads = ["table", "Head[2x1]", "Roads[1x2]"];
  assert_tables!("boxed_table_adjustbox_spans", head_and_roads);
  assert_tables!("boxed_table_framed_spans", head_and_roads);
  assert_tables!("boxed_table_minipage_spans", [
    "table",
    "RMSE[2x1]",
    "MAE[2x1]"
  ]);
  assert_tables!("boxed_table_beside_text_spans", head_and_roads);
  assert_tables!("table_inside_a_sentence_spans", head_and_roads);
}

/// What wraps a scaled box or a drawing's label is a `<div>` where it holds a table (2104.10017, 2406.09289), and so is a
/// scaled cell's (2104.10017 A2.T5).
#[test]
fn a_table_in_a_scaled_frame_or_a_drawing_label_stands_in_divs() {
  let head_and_roads = ["table", "Head[2x1]", "Roads[1x2]"];
  assert_tables!("boxed_table_scaled_frame_spans", head_and_roads);
  assert_tables!("table_in_a_drawing_label_spans", head_and_roads);
}

/// A display's text, an algorithm's line and a section in a box lead to a table too.
#[test]
fn a_table_in_a_display_a_listing_or_a_section_in_a_box_spans() {
  assert_tables!(
    "boxed_table_in_displays_listings_sections_spans",
    [["table", "Head[2x1]"]; 4].concat()
  );
}

/// A table on the way to another: a cell, a display's text, a cell holding a section and a list.
#[test]
fn a_boxed_table_keeps_its_place_in_the_page() {
  assert_tables!("boxed_table_in_a_cell_spans", [
    "table",
    "table",
    "Head[2x1]",
    "Roads[1x2]"
  ]);
  assert_tables!("boxed_table_text_in_a_display_spans", ["table"]);
  assert_tables!("boxed_table_with_section_and_list_spans", ["table"]);
}

/// The lists, quotes and theorems a box may hold lead to a table too.
#[test]
fn a_table_in_a_list_a_quote_or_a_theorem_in_a_box_spans() {
  let one = ["table", "Head[2x1]"];
  assert_tables!(
    "boxed_table_in_lists_quotes_theorems_spans",
    [one, one, one, one].concat()
  );
}

/// The limit of the rule, green on the base too: a heading, an `<em>`, a link and a note keep the span form, and a
/// `\phantom` its own hidden span.
#[test]
fn a_table_in_a_heading_or_a_note_stays_inline() {
  assert_tables!("table_in_inline_content_stays_inline", ["span"; 5]);
}

/// A cell whose drawing holds a table ends in one `<template>`, else Firefox keeps the rest of the page in that cell; a
/// drawing in running text needs none, nor does an EPUB's XHTML. The parsed tree is checked in `browser/box_tables.rs`.
#[test]
fn a_table_in_a_drawing_closes_its_cell_in_firefox() {
  let html = html_of(include_str!(
    "../../../tools/perfect_kernel/repros/alignment/table_in_a_drawing_in_a_cell.tex"
  ));
  // The cells of `Key`, of `Nested`, of its node's own tabular, and of the display.
  assert_eq!(html.matches("<template></template></td>").count(), 4);
  assert_eq!(html.matches("<template").count(), 4);
}

/// Each gap of a table states its own two sides: the negative row gap of a tight table, which CSS refuses, leaves the
/// column gap standing (one shared `padding` lost both).
#[test]
fn a_tight_table_keeps_its_column_gap() {
  let html = html_of(include_str!(
    "../../../tools/perfect_kernel/repros/alignment-bindings/tight_table_keeps_its_column_gap.tex"
  ));
  let cells = |declarations: &str| html.matches(&format!("style=\"{declarations}\"")).count();
  assert_eq!(cells("padding-left:9.0pt;padding-right:9.0pt;"), 4);
  assert_eq!(cells("padding-top:-1pt;padding-bottom:-1pt;"), 4);
  assert_eq!(
    cells("padding-top:-1pt;padding-bottom:-1pt;padding-left:9.0pt;padding-right:9.0pt;"),
    4
  );
  assert_eq!(
    cells("padding-top:2.5pt;padding-bottom:2.5pt;padding-left:9.0pt;padding-right:9.0pt;"),
    4
  );
}

/// The row a page sets its panel tables in: every `div.ltx_flex_figure`, its cells (class and style) and the tables, in
/// document order, each written as its opening tag without the table's own attributes.
fn table_row(repro: &str) -> Vec<String> {
  let html = html_of(repro);
  html
    .match_indices('<')
    .filter_map(|(start, _)| {
      let tag = html[start + 1..].split_once('>')?.0;
      if tag.starts_with("table ") {
        Some("table".to_string())
      } else if tag.starts_with("div class=\"ltx_flex_") {
        Some(tag.to_string())
      } else {
        None
      }
    })
    .collect()
}

/// A row of a box whose panels are tables (the minipages' class is on the tables): one flex row, each table in the cell
/// a panel has, with its share of the row, in source order; LaTeXML.css sets such cells side by side (1603.07142
/// Table 1, where the row is overfull as in TeX). Red on b6cce72f1: the tables stand directly in the row, no cell.
#[test]
fn a_box_row_of_tables_stands_in_cells() {
  const SRC: &str = include_str!(
    "../../../tools/perfect_kernel/repros/alignment/panel_box_row_of_tables_stands_in_cells.tex"
  );
  assert_eq!(tables(SRC), [
    "table",
    "General[2x1]",
    "table",
    "Galactic[2x1]"
  ]);
  assert_eq!(table_row(SRC), [
    "div class=\"ltx_flex_figure\"",
    "div class=\"ltx_flex_cell ltx_flex_size_2\" style=\"--ltx-panel-width:0.485;\"",
    "table",
    "div class=\"ltx_flex_cell ltx_flex_size_2\" style=\"--ltx-panel-width:0.52;\"",
    "table",
  ]);
}

/// The same row inside a minipage beside a word: the box is a `div` with its flex row, the tables real ones in cells.
/// Red on b6cce72f1 for the cells, on its base for the row.
#[test]
fn a_panel_minipage_holding_tables_keeps_its_flex_row() {
  const SRC: &str = include_str!(
    "../../../tools/perfect_kernel/repros/alignment/panel_minipage_holding_tables_keeps_flex_row.tex"
  );
  assert_eq!(tables(SRC), ["table", "table"]);
  assert_eq!(table_row(SRC), [
    "div class=\"ltx_flex_figure\"",
    "div class=\"ltx_flex_cell ltx_flex_size_2\" style=\"--ltx-panel-width:0.45;\"",
    "table",
    "div class=\"ltx_flex_cell ltx_flex_size_2\" style=\"--ltx-panel-width:0.45;\"",
    "table",
  ]);
}
