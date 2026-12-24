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
