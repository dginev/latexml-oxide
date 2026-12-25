//! Batch TABSTOPS, the *rendered* half: a `{tabbing}`'s texts stand under LaTeXML.css where TeX sets them, a gap between
//! two of them stays, and no tabbing is wider than its window. Opt-in as the other browser guards (`browser_harness`), in
//! Chrome and, with LATEXML_FIREFOX, in Firefox; the XML is guarded by the rows of `kernel-alignment/tabbing_*`.

/// A line's texts, each with its left and right edge in px.
type Line = Vec<(String, f64, f64)>;

/// The lines of `doc`'s tabbings in each browser and window, named; no page is wider than its
/// window, and the wide window shows each tabbing whole.
fn measured_lines(doc: &str) -> Vec<(String, Vec<Line>)> {
  let measured = super::browser_harness::render_and_measure("TABSTOPS", doc, "measure_tabbing.js");
  let Some(stdout) = measured else {
    return Vec::new();
  };
  let engines: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  let mut pages = Vec::new();
  for (engine, windows) in engines.as_object().expect("an object") {
    for (window, page) in windows.as_object().expect("windows") {
      assert_eq!(page["past"], 0, "{engine} {window}: {stdout}");
      let tables = page["tables"].as_array().expect("tables");
      for table in tables.iter().filter(|_| window == "1280") {
        let width = table["width"].as_f64().expect("a width");
        let rows = table["rows"].as_array().expect("rows").iter();
        let texts = rows.flat_map(|row| row.as_array().expect("texts"));
        let end = texts
          .filter_map(|text| text[2].as_f64())
          .fold(0.0, f64::max);
        assert!(end <= width + 2.0, "{engine}: {end} in {width}: {stdout}");
      }
      let lines = tables
        .iter()
        .flat_map(|table| table["rows"].as_array().expect("rows"))
        .map(|row| {
          let texts = row.as_array().expect("texts").iter();
          texts
            .map(|text| {
              (
                text[0].as_str().expect("a text").to_string(),
                text[1].as_f64().expect("a left edge"),
                text[2].as_f64().expect("a right edge"),
              )
            })
            .collect()
        })
        .collect();
      pages.push((format!("{engine} {window}"), lines));
    }
  }
  pages
}

/// Each named text's left edge in px: `pdflatex`'s, by `mutool draw -F stext`.
fn assert_places(doc: &str, places: &[(&str, f64)]) {
  for (page, lines) in measured_lines(doc) {
    for (name, place) in places {
      let mut texts = lines.iter().flatten();
      let found = texts.find(|(text, ..)| text.starts_with(name));
      let (_, left, _) = found.unwrap_or_else(|| panic!("{page}: no {name:?} in {lines:?}"));
      assert!(
        (left - place).abs() <= 2.0,
        "{page}: {name:?} at {left}, TeX {place}: {lines:?}"
      );
    }
  }
}

/// Stops passed by a text, set again by a second `\kill` line (1507.07147, 1709.04811, 1807.05460).
#[test]
fn a_text_stands_at_its_tab_stop() {
  assert_places(
    include_str!(
      "../../../tools/perfect_kernel/repros/kernel-alignment/tabbing_filled_cell_spans_the_stops_it_passes.tex"
    ),
    &[
      ("learn", 0.0),
      ("; the arguments", 186.0),
      ("d gets", 13.3),
      ("F gets", 13.3),
      ("net", 133.0),
      ("cost of n", 13.3),
      ("all n", 210.0),
      ("(O.1)", 306.0),
      ("(C.1)", 306.0),
    ],
  );
}

/// `\+` and `\-` move the lines after them (1708.05904).
#[test]
fn a_line_starts_at_its_margin() {
  assert_places(
    include_str!(
      "../../../tools/perfect_kernel/repros/kernel-alignment/tabbing_plus_minus_move_the_margin.tex"
    ),
    &[
      ("do", 0.0),
      ("if", 14.0),
      ("abort", 28.0),
      ("fi", 14.0),
      ("od", 0.0),
      ("one", 14.0),
      ("two", 14.0),
      ("next", 0.0),
    ],
  );
}

/// Numbered lines: stops that every line only passes, a long last text, a flush right field (cs0506104, 1412.0193).
#[test]
fn a_numbered_line_keeps_its_depth() {
  let lines = include_str!(
    "../../../tools/perfect_kernel/repros/kernel-alignment/tabbing_every_column_has_a_cell_of_its_own.tex"
  );
  let places = [
    ("while", 13.3),
    ("swap", 41.5),
    ("deep", 69.6),
    ("end", 13.3),
    ("set", 41.5),
    ("far", 69.6),
  ];
  assert_places(lines, &places);
  let minipage = lines
    .replace(
      "\\begin{tabbing}",
      "\\noindent\\begin{minipage}{10cm}\\begin{tabbing}",
    )
    .replace("\\end{tabbing}", "\\end{tabbing}\\end{minipage}\n");
  assert_places(&minipage, &places);
}

/// A gap TeX leaves between two texts stays where the reader's font is wider than TeX's; texts that touch do so
/// (0902.2103, quant-ph0303169, cmp-lg9606025, 2509.00495, 1807.11339).
#[test]
fn a_gap_between_two_texts_stays() {
  let doc = include_str!(
    "../../../tools/perfect_kernel/repros/kernel-alignment/tabbing_gap_between_texts.tex"
  );
  for (page, lines) in measured_lines(doc) {
    for texts in lines.iter().flat_map(|line| line.windows(2)) {
      let gap = texts[1].1 - texts[0].2;
      let touch = texts[0].0 == "ex";
      assert!(
        if touch { gap < 3.0 } else { gap >= 2.0 },
        "{page}: {gap} between {texts:?}"
      );
    }
  }
}

/// Two tabbings are the panels of one figure: neither is held to half of it, so a wide window shows the whole of both
/// (cmp-lg9606025).
#[test]
fn a_panel_shows_all_its_stops() {
  let doc = include_str!(
    "../../../tools/perfect_kernel/repros/kernel-alignment/tabbing_panels_of_one_figure.tex"
  );
  assert_places(doc, &[("second", 254.2), ("third", 363.8)]);
}
