//! Batch PICCSS, two rules of LaTeXML.css for drawings, measured in a browser. Opt-in as the other browser guards
//! (`browser_harness`).

const DOC: &str = include_str!(
  "../../../tools/perfect_kernel/repros/graphics-tikz/pictures_stay_in_their_panel_and_place.tex"
);

/// A panel's picture is no wider than the panel, where it covered its neighbour (1911.05953 Fig. 8), and one in a
/// `\scalebox` or `\resizebox` is not shrunk twice (2109.07204 Fig. 6); an image that is a whole node stands in the node's place
/// (2011.09855 Fig. 11), a text beside it at its side.
#[test]
fn pictures_stay_in_their_panel_and_place() {
  let image = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../tools/perfect_kernel/repros/graphics-tikz/trimquad.png"
  );
  let doc = DOC.replace("trimquad.png", image);
  let measured =
    super::browser_harness::render_and_measure("PICCSS", &doc, "measure_pictures_in_place.js");
  let Some(stdout) = measured else { return };
  let page: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  assert_eq!(page["panels"], 3, "{stdout}");
  let over = page["over_panel"].as_f64().expect("pictures in panels");
  assert!(over < 1.0, "a picture over its panel's edge: {stdout}");
  assert_eq!(page["scaled"], 2, "{stdout}");
  let part = page["scaled_part"].as_f64().expect("scaled pictures");
  assert!(part > 0.45, "a scaled picture shrunk again: {stdout}");
  let off = page["image_off"].as_f64().expect("an image in a node");
  assert!(off.abs() < 1.0, "the image off its node: {stdout}");
  let (dx, dy) = (page["text_dx"].as_f64(), page["text_dy"].as_f64());
  assert!(
    dx.is_some_and(|dx| dx.abs() < 2.0) && dy.is_some_and(|dy| dy.abs() < 8.0),
    "the text away from its image: {stdout}"
  );
}

/// A node text TeX set in an `\hbox` stays one line (2201.11903 Fig. 2), a paragraph in a node wraps (each sort of cell and
/// box that has a width), a `\parbox` in a centred node is not centred, and a program keeps its indents (2502.02508).
#[test]
fn a_one_line_node_text_does_not_wrap() {
  let measured = super::browser_harness::render_and_measure(
    "TIKZNODETEXT",
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/tikz_one_line_node_text_stays_one_line.tex"
    ),
    "measure_node_text.js",
  );
  let Some(stdout) = measured else { return };
  let page: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  let lines = page["lines"].as_object().expect("the drawings' texts");
  let wrong: Vec<_> = lines
    .iter()
    .filter(|(text, rows)| {
      let rows = rows.as_u64().unwrap_or(0);
      if text.starts_with("One ") {
        rows != 1
      } else {
        rows < 2
      }
    })
    .collect();
  assert_eq!((lines.len(), wrong), (29, vec![]), "{stdout}");
  let centred = page["centred"].as_f64().expect("the parbox's rows");
  assert!(centred < 1.0, "a parbox's rows are centred: {stdout}");
  assert_eq!(
    page["kept"],
    serde_json::json!(["pre-wrap", "pre"]),
    "{stdout}"
  );
  // (a centred minipage's lone picture, then two on one line)
  let placed: Vec<Vec<[f64; 3]>> =
    serde_json::from_value(page["placed"].clone()).expect("the minipages' pictures");
  let [lone, pair] = &placed[..] else {
    panic!("two minipages hold pictures: {stdout}")
  };
  assert!(
    lone[0][0] > 10.0 && (lone[0][0] - lone[0][1]).abs() < 1.0,
    "a lone picture stands in the middle: {stdout}"
  );
  assert!(
    pair.len() == 2 && (pair[0][2] - pair[1][2]).abs() < 1.0,
    "two pictures stand side by side: {stdout}"
  );
}

/// A label starts at its place in an indented paragraph too, and a rule lies on its foot (hep-ph0003289 Fig. 1).
#[test]
fn a_label_takes_no_paragraph_indent() {
  let measured = super::browser_harness::render_and_measure(
    "DRAWTEXT",
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-post/a_picture_in_an_indented_paragraph.tex"
    ),
    "measure_picture_labels.js",
  );
  let Some(stdout) = measured else { return };
  let page: std::collections::BTreeMap<String, Vec<f64>> =
    serde_json::from_str(stdout.trim()).expect("parse the measures");
  assert_eq!(
    (page["indents"].len(), page["feet"].len()),
    (2, 1),
    "{stdout}"
  );
  assert!(
    page.values().flatten().all(|off| off.abs() < 1.0),
    "a label or rule off its place: {stdout}"
  );
}
