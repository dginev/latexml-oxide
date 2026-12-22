//! Red/green guards for batch PICPOST (rows PICARROWS, PICDISPLAY): the SVG stage draws the arrowheads a picture's
//! `terminators` ask for, as paths of TeX's size in the line's colour (OD #1525).
use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchoverpicsvg::html_of,
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// The HTML of `tex`, converted without an error or a warning.
fn clean_html(tex: &str) -> String {
  let (stderr, html) = html_of(tex);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  html
}

/// Every drawn `<path>` of `html` in order, as `stroke fill d`.
fn paths(html: &str) -> Vec<String> {
  let tag = regex::Regex::new("<path [^>]*>").unwrap();
  let attribute = |tag: &str, name: &str| {
    let value = regex::Regex::new(&format!(" {name}=\"([^\"]*)\"")).unwrap();
    value
      .captures(tag)
      .map_or_else(|| "-".to_string(), |c| c[1].to_string())
  };
  tag
    .find_iter(html)
    .map(|m| {
      let [stroke, fill, d] = ["stroke", "fill", "d"].map(|name| attribute(m.as_str(), name));
      format!("{stroke} {fill} {d}")
    })
    .collect()
}

/// `\vector` ends in a head: the eight signs, two pictures on a page, no length (the head alone, in its direction), a
/// colour, `\thicklines`; `\line` and `\qbezier` have none. No marker, so no id to keep apart. 1605.07806, 1201.6401.
#[test]
fn picture_vectors_have_heads() {
  let html = clean_html(repro!("graphics-post/picture_vector_heads.tex"));
  assert!(!html.contains("marker"), "{html}");
  assert_eq!(paths(&html), [
    "#000000 - M 0,0 55.35,0",
    "none #000000 M 55.35,0 Q 52.43,0.48 49.5,1.92 L 49.5,-1.92 Q 52.43,-0.48 55.35,0 z",
    "#000000 - M 0,0 0,-55.35",
    "none #000000 M 0,-55.35 Q 0.48,-52.43 1.92,-49.5 L -1.92,-49.5 Q -0.48,-52.43 0,-55.35 z",
    "#000000 - M 0,0 55.35,0",
    "none #000000 M 55.35,0 Q 52.43,0.48 49.5,1.92 L 49.5,-1.92 Q 52.43,-0.48 55.35,0 z",
    "#000000 - M 0,0 -55.35,0",
    "none #000000 M -55.35,0 Q -52.43,-0.48 -49.5,-1.92 L -49.5,1.92 Q -52.43,0.48 -55.35,0 z",
    "#000000 - M 0,0 0,55.35",
    "none #000000 M 0,55.35 Q -0.48,52.43 -1.92,49.5 L 1.92,49.5 Q 0.48,52.43 0,55.35 z",
    "#000000 - M 0,0 0,-55.35",
    "none #000000 M 0,-55.35 Q 0.48,-52.43 1.92,-49.5 L -1.92,-49.5 Q -0.48,-52.43 0,-55.35 z",
    "#000000 - M 0,0 27.67,55.35",
    "none #000000 M 27.67,55.35 Q 25.93,52.95 23.34,50.98 L 26.78,49.26 Q 26.79,52.52 27.67,55.35 z",
    "#000000 - M 0,0 -27.67,55.35",
    "none #000000 M -27.67,55.35 Q -26.79,52.52 -26.78,49.26 L -23.34,50.98 Q -25.93,52.95 -27.67,55.35 z",
    "#000000 - M 0,0 27.67,-55.35",
    "none #000000 M 27.67,-55.35 Q 26.79,-52.52 26.78,-49.26 L 23.34,-50.98 Q 25.93,-52.95 27.67,-55.35 z",
    "#000000 - M 0,0 -27.67,-55.35",
    "none #000000 M -27.67,-55.35 Q -25.93,-52.95 -23.34,-50.98 L -26.78,-49.26 Q -26.79,-52.52 -27.67,-55.35 z",
    "#000000 - M -0.01,0 0,0",
    "none #000000 M 0,0 Q -2.92,0.48 -5.85,1.92 L -5.85,-1.92 Q -2.92,-0.48 0,0 z",
    "#000000 - M 0.0045,0.0089 0,0",
    "none #000000 M 0,0 Q 1.75,2.39 4.35,4.35 L 0.92,6.09 Q 0.89,2.83 0,0 z",
    "#FF0000 - M 0,0 55.35,0",
    "none #FF0000 M 55.35,0 Q 52.43,0.48 49.5,1.92 L 49.5,-1.92 Q 52.43,-0.48 55.35,0 z",
    "#000000 - M 0,0 55.35,0",
    "none #000000 M 55.35,0 Q 51.08,0.7 46.81,2.81 L 46.81,-2.81 Q 51.08,-0.7 55.35,0 z",
    "#000000 - M 0,0 27.67,0",
    "#000000 - M 0.00,0.00 Q 27.67,41.51 55.35,0.00",
  ]);
}

/// pict2e's `\Vector` and each segment of its `\polyvector` have one.
#[test]
fn pict2e_vectors_have_heads() {
  let html = clean_html(repro!("graphics-post/picture_pict2e_vector_heads.tex"));
  assert_eq!(paths(&html), [
    "#000000 - M 0,0 27.67,27.67",
    "none #000000 M 27.67,27.67 Q 25.26,25.94 22.18,24.9 L 24.9,22.18 Q 25.94,25.26 27.67,27.67 z",
    "#000000 - M 27.67,27.67 55.35,0",
    "none #000000 M 55.35,0 Q 53.62,2.41 52.57,5.49 L 49.86,2.77 Q 52.94,1.73 55.35,0 z",
    "#000000 - M 83.02,0 110.7,0",
    "none #000000 M 110.7,0 Q 107.78,0.48 104.85,1.92 L 104.85,-1.92 Q 107.78,-0.48 110.7,0 z",
  ]);
}

/// `\psline`, `\psbezier` and `\psarc` have a head at each `<` or `>` end, as long as `arrowsize` and `arrowscale` ask; `>-`
/// points into the line; none at a `-` or `|`.
#[test]
fn pstricks_objects_have_heads() {
  let html = clean_html(repro!("graphics-tikz/pstricks_arrowheads.tex"));
  assert_eq!(paths(&html), [
    "black none M 0,0 78.74,39.37",
    "none black M 78.74,39.37 L 72.41,38.6 75.52,37.76 74.33,34.77 z",
    "black none M 0,39.37 78.74,39.37",
    "none black M 0,39.37 L 6.01,37.23 3.6,39.37 6.01,41.51 z",
    "none black M 78.74,39.37 L 72.73,41.51 75.14,39.37 72.73,37.23 z",
    "#FF0000 none M 0,78.74 39.37,78.74 78.74,118.11",
    "none #FF0000 M 0,78.74 L 6.01,76.6 3.6,78.74 6.01,80.88 z",
    "black none M 0,98.43 39.37,98.43",
    "none black M 39.37,98.43 L 33.36,100.57 35.77,98.43 33.36,96.29 z",
    "black none M 78.74,78.74 118.11,78.74",
    "none black M 84.75,78.74 L 78.74,76.6 81.14,78.74 78.74,80.88 z",
    "black none M 78.74,98.43 118.11,98.43",
    "black none M 78.74,0 157.48,0",
    "none black M 157.48,0 L 141.98,5.53 148.18,0 141.98,-5.53 z",
    "black none M 0,118.11 39.37,118.11",
    "none black M 39.37,118.11 L 27.36,122.4 32.16,118.11 27.36,113.82 z",
    "black - M 0.00,0.00 C 39.37,39.37 78.74,0.00 118.11,39.37",
    "none black M 0,0 L 5.76,2.73 2.55,2.55 2.73,5.76 z",
    "none black M 118.11,39.37 L 112.35,36.64 115.56,36.82 115.38,33.61 z",
    "black none M 137.80 59.06 A 19.69 19.69 0 0 1 118.11 78.75",
    "none black M 118.11,78.75 L 123.72,75.72 121.67,78.2 124.37,79.96 z",
  ]);
}

/// A `{picture}` alone in `equation`, `gather` or `\[…\]` is drawn, as one in `align`, an `\hbox` or `{center}` and a
/// TikZ picture in a display are: each label once. 1605.07806 (Example 3.7), 1201.6401. KNOWN_PERL_ERRORS #1526.
#[test]
fn picture_alone_in_a_display_is_drawn() {
  let html = clean_html(repro!("graphics-post/picture_alone_in_a_display.tex"));
  let label = regex::Regex::new("<mi[^>]*>([^<]*)</mi>").unwrap();
  let labels: String = label
    .captures_iter(&html)
    .map(|c| c[1].to_string())
    .collect();
  assert_eq!(labels, "pqrstuv");
}

/// An EPUB's page draws the pictures the HTML page draws, declared in its manifest (row EPUBPICSVG): the SVG stage runs
/// for `LaTeXML-epub3.xsl` too, as Perl's for every sheet but html4's (Config.pm:556-565).
#[test]
fn an_epub_draws_its_pictures() {
  let work = tempfile::tempdir().expect("tempdir");
  let tex = repro!("graphics-post/picture_alone_in_a_display.tex");
  std::fs::write(work.path().join("t.tex"), tex).expect("write t.tex");
  let out = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["t.tex", "--dest=t.epub", "--timeout=110"])
    .current_dir(work.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&out.stderr).replace('\u{1b}', "");
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  let package = std::fs::File::open(work.path().join("t.epub")).expect("the package");
  let mut package = zip::ZipArchive::new(package).expect("a zip");
  let mut member = |name: &str| {
    let mut text = String::new();
    let mut file = package.by_name(name).expect(name);
    std::io::Read::read_to_string(&mut file, &mut text).expect("UTF-8");
    text
  };
  let (page, manifest) = (member("OPS/t.xhtml"), member("OPS/content.opf"));
  // (six pictures and a TikZ one)
  assert_eq!(page.matches("<svg").count(), 7, "{page}");
  assert!(manifest.contains("svg\""), "{manifest}");
}
