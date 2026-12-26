//! Batch FIGSWITCH, the *rendered* half: LaTeXML.css draws a float from the numbers it states (docs/parity/FIGURE_MODEL.md
//! §5): its images at their shares of its line, in the PDF's rows, inside it at any window width. Opt-in as the other
//! browser guards (`browser_harness`).

use rustc_hash::FxHashMap;

/// The rows of a float, each image's or table's width over the float's and an image's height over its width; how far (px)
/// one stands outside the float; whether the float scrolls; how far (px) a panel's caption runs over the panel; how far (px)
/// a float with words beside it stands off the edge of the column, or a float's one centred image off its centre.
type Float = (Vec<Vec<(f64, Option<f64>)>>, f64, bool, f64, f64);
/// Whether a gallery wraps into balanced lines; how far (px) the page runs over the window; the floats; the least share of a
/// hovered note of a float that can be seen; how many floats and panels scroll on paper.
type Window = (bool, f64, Vec<Float>, Option<f64>, usize);

/// The measures of a repro at each engine and window width; none without a browser.
fn windows(doc: &str) -> Option<(String, FxHashMap<String, Window>)> {
  let stdout = super::browser_harness::render_and_measure("FIGSWITCH", doc, "measure_figures.js")?;
  let windows = serde_json::from_str(stdout.trim()).expect("parse the measures");
  Some((stdout, windows))
}

fn panels_per_row(floats: &[Float]) -> Vec<Vec<usize>> {
  let count = |(rows, ..): &Float| rows.iter().map(Vec::len).collect();
  floats.iter().map(count).collect()
}

/// On MAIN1614 at 390 px: 3+1 panels, the two of .6 and .3 one above the other, and images up to 176 px outside.
#[test]
fn a_float_is_drawn_from_its_shares() {
  let doc = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/figures_are_drawn_from_their_shares.tex"
  );
  let Some((stdout, windows)) = windows(doc) else {
    return;
  };
  for (window, (balances, page_overflow, floats, ..)) in &windows {
    let phone = window.ends_with(" 390");
    let context = format!("{window}: {stdout}");
    assert!(*page_overflow < 1.5, "{context}");
    // (a browser that cannot divide two lengths in CSS keeps a gallery in one row)
    let four = match (phone, balances) {
      (false, _) => vec![4],
      (true, true) => vec![2, 2],
      (true, false) => vec![4],
    };
    // (a table does not shrink, so on a phone it has a line of its own)
    let table = if phone { vec![1, 1] } else { vec![2] };
    assert_eq!(
      panels_per_row(floats),
      [
        four,
        vec![2],
        vec![3, 3],
        vec![1, 1],
        vec![1],
        vec![2],
        table,
        vec![1]
      ],
      "{context}"
    );
    for (index, (rows, outside, scrolls, ..)) in floats.iter().enumerate() {
      let matrix = index == 2;
      assert_eq!(*scrolls, matrix && phone, "{context}");
      assert!(*outside < 1.5 || matrix && phone, "{context}");
      for aspect in rows.iter().flatten().filter_map(|(_, aspect)| *aspect) {
        assert!((aspect / 0.75 - 1.0).abs() < 0.02, "{context}");
      }
    }
    // the shares of a row are to each other as the source states them, whatever the window
    let width = |float: usize, row: usize, image: usize| floats[float].0[row][image].0;
    assert!(
      (width(1, 0, 0) / width(1, 0, 1) - 2.0).abs() < 0.02,
      "{context}"
    );
    assert!((width(7, 0, 0) - 1.0).abs() < 0.02, "{context}");
    if phone {
      assert!((width(5, 0, 0) - 0.3).abs() < 0.02, "{context}");
      assert!((width(1, 0, 0) - 0.6).abs() < 0.02, "{context}");
      assert!((width(3, 0, 0) - 0.5).abs() < 0.02, "{context}");
    }
  }
}

/// Red on 956a2bdde: at 1280 px the rows of the two wide tables broke and the formula's image was 1.8 times its size; at
/// 390 px a table began left of its float, a formula ran 60 px out of its panel and the note was cut by its float.
#[test]
fn a_row_stays_and_what_does_not_shrink_scrolls_in_its_panel() {
  let doc = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/figures_keep_their_rows_and_formulas.tex"
  );
  let Some((stdout, windows)) = windows(doc) else {
    return;
  };
  for (window, (_, page_overflow, floats, note, scrollers_on_paper)) in &windows {
    let phone = window.ends_with(" 390");
    let context = format!("{window}: {stdout}");
    assert!(*page_overflow < 1.5, "{context}");
    let pair = if phone { vec![1, 1] } else { vec![2] };
    assert_eq!(
      panels_per_row(floats),
      [
        pair.clone(),
        pair.clone(),
        pair.clone(),
        vec![1],
        vec![2],
        pair.clone(),
        pair,
        vec![8, 8],
        vec![1],
        vec![1],
        vec![1]
      ],
      "{context}"
    );
    for (index, (rows, outside, scrolls, caption_overflow, off_its_place)) in
      floats.iter().enumerate()
    {
      // the matrix of images in a table and the one of two rows of eight
      let matrix = matches!(index, 4 | 7);
      assert_eq!(*scrolls, matrix && phone, "{context}");
      let wide_table = matches!(index, 1 | 5);
      assert!(*outside < 1.5 || wide_table || matrix && phone, "{context}");
      assert!(*caption_overflow < 1.5, "{context}");
      assert!(off_its_place.abs() < 1.5, "{context}");
      for aspect in rows.iter().flatten().filter_map(|(_, aspect)| *aspect) {
        assert!((aspect / 0.75 - 1.0).abs() < 0.04, "{context}");
      }
    }
    assert!(note.is_some_and(|seen| seen > 0.9), "{context}");
    assert_eq!(*scrollers_on_paper, 0, "{context}");
  }
}

/// A figure states no line where its table has one image a row, or under a class whose page is not known: such a figure
/// scrolls, not the page, and the note of its last cell stays in sight. On MAIN1622 at 390 px the page ran 106 px over the
/// window (of 210 figures with a table of images, 154 ran out of their box there).
#[test]
fn a_table_of_images_scrolls_in_its_figure() {
  let doc = r"\documentclass{article}\usepackage{graphicx}\begin{document}Words.
\begin{figure}\centering\begin{tabular}{c}\includegraphics[height=9cm]{example-image-a}\\
(a)\hspace{9cm}(b)\footnote{A note.}\end{tabular}\caption{One.}\end{figure}\end{document}";
  let Some((stdout, windows)) = windows(doc) else {
    return;
  };
  for (window, (_, page_overflow, floats, note, scrollers_on_paper)) in &windows {
    let context = format!("{window}: {stdout}");
    assert!(*page_overflow < 1.5, "{context}");
    assert_eq!(panels_per_row(floats), [vec![1]], "{context}");
    assert_eq!(floats[0].2, window.ends_with(" 390"), "{context}");
    assert!(note.is_some_and(|seen| seen > 0.9), "{context}");
    assert_eq!(*scrollers_on_paper, 0, "{context}");
  }
}

/// A missing image keeps its share of the line and a shape of 4 to 3 (FIGURE_MODEL.md rule 26): its place in the row.
#[test]
fn a_missing_image_keeps_its_place() {
  let doc = r"\documentclass{article}\usepackage{graphicx}\begin{document}Words.
\begin{figure}\includegraphics[width=.4\linewidth]{no-such-image}\caption{None.}\end{figure}\end{document}";
  let Some((stdout, windows)) = windows(doc) else {
    return;
  };
  for (window, (_, _, floats, ..)) in &windows {
    let [(rows, ..)] = &floats[..] else {
      panic!("{stdout}")
    };
    let [(width, Some(aspect))] = rows[0][..] else {
      panic!("{stdout}")
    };
    assert!((aspect - 0.75).abs() < 0.02, "{window}: {stdout}");
    assert!(width > 0.27, "{window}: {stdout}");
  }
}
