//! Batch SPANTABLE (OXIDIZED_DESIGN_DIVERGENCES #1568), the *rendered* half: a table in a box, now a `<table>`, stands
//! under LaTeXML.css as its span form did and TeX sets it. Opt-in as the other browser guards (`browser_harness`);
//! the HTML itself is guarded by `cluster_package_guards::perfect_kernel_batchspantable`.

const DOC: &str = include_str!(
  "../../../tools/perfect_kernel/repros/alignment/boxed_table_stands_as_tex_sets_it.tex"
);

/// Each rule of LaTeXML.css has one check: a label beside a paragraph, the weight and place of a head, a float in a
/// frame, a paragraph after a run-in heading, a paragraph above a table.
#[test]
fn a_table_in_a_box_stands_as_tex_sets_it() {
  let measured =
    super::browser_harness::render_and_measure("SPANTABLE", DOC, "measure_box_tables.js");
  let Some(stdout) = measured else { return };
  let page: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  assert_eq!(page["tables"], 5, "real tables: {stdout}");
  let text = |name: &str, key: &str| page["texts"][name][key].clone();
  let same_line = |one: &str, other: &str| {
    let top = |name| text(name, "top").as_f64().expect(name);
    assert!(
      (top(one) - top(other)).abs() < 2.0,
      "{one} beside {other}: {stdout}"
    );
  };
  same_line("Answer A", "Okay,");
  same_line("Proof", "We use");
  assert_eq!(text("LCModel", "weight"), "400", "{stdout}");
  assert_eq!(text("LCModel", "align"), "left", "{stdout}");
  assert_eq!(text("0.27", "weight"), "700", "{stdout}");
  let off_centre = page["float_off_centre"]
    .as_f64()
    .expect("a float in a frame");
  assert!(off_centre.abs() < 2.0, "the float in the frame: {stdout}");
  let space = page["space_above"].as_f64().expect("words above a table");
  assert!(space.abs() < 8.0, "words above a table: {stdout}");
}

const LINES: &str = include_str!(
  "../../../tools/perfect_kernel/repros/boxes-groups/lined_formulas_and_a_centred_drawing.tex"
);

/// No text decoration reaches a formula and no margin centres a drawing in a box of its size: the line is painted
/// (2011.02499, 2304.09409), the box centred (2004.05631).
#[test]
fn a_lined_formula_has_its_line_and_a_centred_drawing_its_place() {
  let measured =
    super::browser_harness::render_and_measure("SPANTABLE", LINES, "measure_lines_and_drawing.js");
  let Some(stdout) = measured else { return };
  let page: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  assert_eq!(page["lined"], 3, "{stdout}");
  assert_eq!(page["unpainted"], 0, "{stdout}");
  let off_centre = page["drawing_off_centre"].as_f64().expect("a drawing");
  assert!(off_centre.abs() < 2.0, "{stdout}");
}

const DRAWINGS: &str =
  include_str!("../../../tools/perfect_kernel/repros/alignment/table_in_a_drawing_in_a_cell.tex");

/// The section after a table with drawings stands beside it, also as Firefox parses the page (LATEXML_FIREFOX).
#[test]
fn a_table_in_a_drawing_leaves_the_rest_of_the_page_outside() {
  let measured = super::browser_harness::render_and_measure(
    "FFTABLE",
    DRAWINGS,
    "measure_tables_in_drawings.js",
  );
  let Some(stdout) = measured else { return };
  let engines: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  for (engine, page) in engines.as_object().expect("an object") {
    assert_eq!(page["section_in_table"], false, "{engine}: {stdout}");
    assert_eq!(page["rows"], 3, "{engine}: {stdout}");
  }
}

const ICONS: &str = include_str!(
  "../../../tools/perfect_kernel/repros/graphics-tikz/scalerel_icons_are_as_high_as_their_text.tex"
);

/// A `\scalerel` icon is one em of the text it stands in, not of the drawing's own font size (2101.04106), also in a
/// node of a drawing (2401.11605).
#[test]
fn a_scaled_icon_is_as_high_as_its_text() {
  let measured =
    super::browser_harness::render_and_measure("FFTABLE", ICONS, "measure_tables_in_drawings.js");
  let Some(stdout) = measured else { return };
  let engines: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  for (engine, page) in engines.as_object().expect("an object") {
    let icons = page["icons"].as_array().expect("icons");
    assert_eq!(icons.len(), 6, "{engine}: {stdout}");
    for icon in icons {
      let height = icon.as_f64().expect("a height");
      assert!((height - 1.0).abs() < 0.02, "{engine}: {stdout}");
    }
  }
}

const RULES: &str = include_str!(
  "../../../tools/perfect_kernel/repros/boxes-groups/thin_rules_are_lines_and_struts_are_not.tex"
);

/// Firefox draws a line of less than a pixel only where a pixel's middle falls on it: half of TeX's 0.4pt rules
/// (1807.08117 Fig. 1). A strut has no area.
#[test]
fn a_thin_rule_is_drawn_and_a_strut_is_not() {
  let measured =
    super::browser_harness::render_and_measure("FFTABLE", RULES, "measure_tables_in_drawings.js");
  let Some(stdout) = measured else { return };
  let engines: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  for (engine, page) in engines.as_object().expect("an object") {
    let rules: Vec<(f64, f64)> = serde_json::from_value(page["rules"].clone()).expect("sizes");
    assert_eq!(rules.len(), 7, "{engine}: {stdout}");
    for (width, height) in &rules[..5] {
      assert!(*width >= 0.99 && *height >= 0.99, "{engine}: {stdout}");
    }
    for (width, height) in &rules[5..] {
      assert!(width * height < 0.01, "{engine}: {stdout}");
    }
  }
}

const TABLE_ROWS: &str = include_str!(
  "../../../tools/perfect_kernel/repros/alignment/panel_box_rows_of_tables_are_seen.tex"
);
const TABLE_ROWS_ENGINE_BREAK: &str = include_str!(
  "../../../tools/perfect_kernel/repros/alignment/panel_box_table_rows_engine_break.tex"
);

/// The table panels of `doc`, in order, as each engine sets them: every cell has a width and every table is seen whole.
fn seen_table_panels(doc: &str, names: &[&str]) -> Vec<(String, Vec<(f64, f64)>)> {
  let measured =
    super::browser_harness::render_and_measure("XSLTPANELFIX", doc, "measure_box_table_rows.js");
  let Some(stdout) = measured else {
    return Vec::new();
  };
  let engines: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  let mut pages = Vec::new();
  for (engine, panels) in engines.as_object().expect("an object") {
    let panels = panels.as_array().expect("panels");
    let texts: Vec<&str> = panels.iter().filter_map(|p| p["text"].as_str()).collect();
    assert_eq!(texts, names, "{engine}: {stdout}");
    let mut places = Vec::new();
    for panel in panels {
      let px = |key: &str| panel[key].as_f64().expect(key);
      assert!(px("cell_width") > 20.0, "{engine}, a cell: {stdout}");
      assert!(
        px("seen_width") > 20.0 && px("seen_height") > 20.0,
        "{engine}, a table: {stdout}"
      );
      places.push((px("left"), px("top")));
    }
    pages.push((engine.clone(), places));
  }
  pages
}

/// Two rows of table panels in a box are two rows of tables: from a flex basis of 0 the cells of both rows shared the
/// line of the row break and were 0 px wide, so no table was seen (the shape of 1603.07142 Table 1 with a second row;
/// the same where the engine ends the row itself, 0.33 + 0.33 + 0.36 of the box).
#[test]
fn rows_of_tables_in_a_box_are_seen() {
  for (engine, at) in seen_table_panels(TABLE_ROWS, &["T1", "T2", "T3", "T4"]) {
    let same_row = |a: usize, b: usize| (at[a].1 - at[b].1).abs() < 2.0 && at[a].0 < at[b].0;
    assert!(same_row(0, 1) && same_row(2, 3), "{engine}: {at:?}");
    assert!(at[2].1 > at[0].1 + 20.0, "{engine}, the second row: {at:?}");
  }
  for (engine, at) in seen_table_panels(TABLE_ROWS_ENGINE_BREAK, &["T1", "T2", "T3"]) {
    assert!(
      (at[0].1 - at[1].1).abs() < 2.0 && at[0].0 < at[1].0,
      "{engine}: {at:?}"
    );
    assert!(at[2].1 > at[0].1 + 20.0, "{engine}, the second row: {at:?}");
  }
}
