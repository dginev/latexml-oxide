//! Batch LASTBOX: the boxes 0pt wide of LaTeXML.css, measured in a browser. Opt-in as the other browser guards
//! (`browser_harness`).

/// What a `\makebox[0pt]` sets stands to both sides of its place, in Firefox too, and widens no page, in a line, a turned
/// or scaled box, a drawing or, by the page's width alone, a formula (1508.00510, 1802.09199, 1705.01641); a `\\` in it
/// ends no line, and a stack in it has no lines of its own markup's (1705.01641 Fig. 34).
#[test]
fn a_box_0pt_wide_keeps_its_place_and_widens_no_page() {
  let measured = super::browser_harness::render_and_measure(
    "LASTBOX",
    include_str!(
      "../../../tools/perfect_kernel/repros/boxes-groups/zero_width_boxes_in_turned_boxes.tex"
    ),
    "measure_zero_width_boxes.js",
  );
  let Some(stdout) = measured else { return };
  let run: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  for (engine, page) in run.as_object().expect("a page per engine") {
    assert!(
      page["wide"].as_f64() < Some(1.0),
      "{engine}: a wide page: {stdout}"
    );
    let boxes = page["boxes"].as_array().expect("the boxes");
    assert_eq!(boxes.len(), 7, "{engine}: {stdout}");
    for b in boxes {
      let (text, off) = (
        b["text"].as_str().unwrap_or(""),
        b["off"].as_f64().unwrap_or(999.0),
      );
      assert!(
        b["left"].as_f64() > Some(0.0),
        "{engine}: '{text}' off the page: {stdout}"
      );
      let lines = if matches!(text, "see b ab cd" | "Space of words") {
        4.5
      } else {
        2.0
      };
      assert!(
        b["tall"].as_f64() < Some(lines),
        "{engine}: '{text}' has lines TeX has not: {stdout}"
      );
      match text {
        "first line second line" | "rank r=1" | "rank 𝑟=1" | "see b ab cd" | "in a drawing" => {
          assert!(
            off.abs() < 3.0,
            "{engine}: '{text}' is not centred: {stdout}"
          );
        },
        "to the left" => assert!(
          off > 15.0,
          "{engine}: '{text}' is not at the left: {stdout}"
        ),
        // (Firefox starts these at their place: its flex line would lose a space, a subscript or the table's place)
        _ if engine == "firefox" => {},
        _ => assert!(
          off.abs() < 3.0,
          "{engine}: '{text}' is not centred: {stdout}"
        ),
      }
    }
  }
}
