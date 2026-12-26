//! Batch BOXEDIMG, the *rendered* half: an image in a scaled, mirrored or turned box, or in a `{picture}`, is drawn under LaTeXML.css at TeX's
//! size, inside its box. Opt-in as the other browser guards (`browser_harness`).

/// Each image's width and height, and whether it is in a box, against `expected` (TeX's px), in every browser at hand; one
/// in a box stays within 12 px of it.
fn assert_images(doc: &str, expected: &[(f64, f64, bool)]) {
  let measured = super::browser_harness::render_and_measure("BOXEDIMG", doc, "measure_images.js");
  let Some(stdout) = measured else { return };
  let engines: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  for (engine, images) in engines.as_object().expect("an object") {
    let images: Vec<(f64, f64, Option<f64>)> =
      serde_json::from_value(images.clone()).expect("the images' sizes");
    assert_eq!(images.len(), expected.len(), "{engine}: {stdout}");
    for (image, (width, height, boxed)) in images.iter().zip(expected) {
      assert!(
        (image.0 - width).abs() < 3.0 && (image.1 - height).abs() < 3.0,
        "{engine}: {image:?} for {width}x{height}: {stdout}"
      );
      assert_eq!(image.2.is_some(), *boxed, "{engine}: {stdout}");
      assert!(image.2.is_none_or(|out| out < 12.0), "{engine}: {stdout}");
    }
  }
}

/// 1307.3809, 1303.4687, 1107.5112: 1.2 times these on the base. The one outside any box is in em of the page's 16 px.
#[test]
fn an_image_in_a_scaled_box_is_drawn_at_its_size() {
  let doc = include_str!(
    "../../../tools/perfect_kernel/repros/graphics-post/image_in_a_scaled_box_is_sized_in_pt.tex"
  );
  assert_images(doc, &[
    (214.0, 161.0, true),
    (152.0, 114.0, true),
    (321.0, 428.0, true),
    (428.0, 321.0, true),
    (321.0, 428.0, true),
    (161.0, 214.0, true),
    (214.0, 161.0, true),
    (152.0, 114.0, true),
    (96.0, 128.0, true),
    (428.0, 321.0, true),
    (514.0, 385.0, false),
    (321.0, 428.0, true),
  ]);
}

/// 1712.02271, 1104.2983, 0909.4013: 514x385 px on the base, over the labels. The last is pgf's, which scales its em with it.
#[test]
fn an_image_in_a_picture_fills_its_slot() {
  let doc = include_str!(
    "../../../tools/perfect_kernel/repros/graphics-post/natural_image_in_a_picture_fills_its_slot.tex"
  );
  assert_images(doc, &[
    (428.0, 321.0, false),
    (214.0, 161.0, true),
    (428.0, 321.0, false),
    (495.0, 371.0, false),
  ]);
}

/// 1506.08572, q-bio0611062: 258x80 px each on the base, where the panel's cap squeezed the image its box scales.
#[test]
fn a_panel_does_not_cap_the_image_its_box_scales() {
  let doc = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/three_turned_pages_in_a_row.tex"
  );
  assert_images(doc, &[(215.0, 152.0, true); 3]);
}

/// A natural-size image a panel or a minipage narrows keeps its shape: 422x385 px and 189x385 px on the base.
#[test]
fn an_image_narrowed_by_its_panel_keeps_its_shape() {
  let doc = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/natural_images_narrowed_by_panels.tex"
  );
  assert_images(doc, &[
    (422.4, 316.6, false),
    (422.4, 316.6, false),
    (189.7, 142.2, false),
  ]);
}

/// 1608.01930, 1604.05518: the images of one box stood in a column, up to 1763 px from their place, on the base.
/// The two of the figure are 0.346 of its line each, 828 px here less the gaps (1.5 times the print line, FIGURE_MODEL.md 5).
#[test]
fn images_in_one_box_stand_side_by_side() {
  let doc = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/images_in_one_scaled_box_stand_side_by_side.tex"
  );
  assert_images(doc, &[
    (151.7, 214.5, true),
    (151.7, 214.5, true),
    (151.7, 214.5, true),
    (280.0, 396.2, false),
    (280.0, 396.2, false),
    (159.3, 225.3, true),
  ]);
}
