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
