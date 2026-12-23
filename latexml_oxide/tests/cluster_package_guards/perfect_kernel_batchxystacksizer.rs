//! Red/green guards for batch XYSTACKSIZER: a stacking constructor (`\overset`, `\underset`, `\overunderset`,
//! `\stackrel`) is sized as tex.web §750-751 `make_op` sets `\mathop…\limits` (`tex_math::limits_sizer`), not as its
//! arguments side by side (Perl Whatsit.pm:252-255); the x-arrows keep their summed size (row XARROWPAD). The repros
//! under `tools/perfect_kernel/repros/package-bindings/` are pdflatex-clean; an `\xymatrix` cell reads the size back.
use latexml::util::test::convert_files_with;

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchxymeasure::pictures,
};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $path
    ))
  };
}

/// An `\underset` cell is as wide as its wider part, as its own expansion `\mathop{\kern0pt …}\limits_{…}` is: the two
/// diagrams are the same width and the 309pt column stays below xy's ×100 overflow (xymatrix.tex:201-202). Red
/// (MAIN1387): 2 × `Error:expected:<dimen> Dimension too large.`, the first picture 618.59 wide. Witness 0810.1785.
/// Repro package-bindings/xymatrix_underset_cell_is_as_wide_as_its_wider_part.
#[test]
fn underset_cell_is_as_wide_as_its_wider_part() {
  let (log, xml) = convert_files_with(
    repro!("xymatrix_underset_cell_is_as_wide_as_its_wider_part.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  let sizes: Vec<(&str, &str)> = doc
    .descendants()
    .filter(|n| n.has_tag_name("picture"))
    .map(|p| {
      (
        p.attribute("width").unwrap(),
        p.attribute("height").unwrap(),
      )
    })
    .collect();
  assert_eq!(sizes.len(), 2, "{xml}");
  // The first is TeX's 55.25pt high (pdflatex, both). KNOWN GAP: `\limits_` lacks §751's `big_op_spacing` in
  // `tex_math::script_sizer` (depth 8.17pt, TeX 10.83pt), which shows since a row counts its depth (ROWSTEP).
  assert_eq!(sizes, [("345.68", "76.45"), ("345.68", "74.60")], "{xml}");
  // Both B nodes stand below their cells' middles, the second higher by half of that gap (1.33pt).
  let pictures = pictures(&xml);
  let place = |nodes: &[super::perfect_kernel_batchxymeasure::Node]| {
    let b = nodes.iter().find(|n| n.text == "B").expect("a B node");
    ((b.x * 100.0).round(), (b.y * 100.0).round())
  };
  let (first, second) = (place(&pictures[0]), place(&pictures[1]));
  assert_eq!(first.0, second.0, "{pictures:#?}");
  assert!((first.1 - second.1 - 133.0).abs() <= 1.0, "{pictures:#?}");
}

/// Each stacking constructor's `\Wcol@1` is TeX's (pdflatex, the repro's oracle line), and `\overset` adds TeX's
/// 8.33331pt above the base (§751: `big_op_spacing5` + the script + `max(big_op_spacing3 - depth, big_op_spacing1)`).
/// The x-arrows keep the summed size, 1.37pt narrower than TeX's with one label, where TeX's `\ext@arrow`
/// (amsmath.sty:1012-1025) pads each label with `\mkern` (row XARROWPAD). Red (MAIN1387): every
/// stacked width the sum of the parts (`\underset` 94.21033pt), `\overset` adding no height. Witness 0810.1785.
/// Repro package-bindings/xymatrix_stacked_cell_widths.
#[test]
fn stacked_cells_measure_their_widest_part() {
  let (log, xml) = convert_files_with(
    repro!("xymatrix_stacked_cell_widths.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  let rows: Vec<(String, f64, f64)> = doc
    .descendants()
    .filter(|n| n.has_tag_name("p"))
    .filter_map(|p| {
      let text: String = p
        .descendants()
        .filter(|t| t.is_text())
        .filter_map(|t| t.text())
        .collect();
      let (name, sizes) = text.split_once(": ")?;
      let pts: Vec<f64> = sizes
        .split_whitespace()
        .map(|s| s.trim_end_matches("pt").parse().unwrap())
        .collect();
      assert_eq!(pts.len(), 2, "{text}");
      Some((name.to_string(), pts[0], pts[1]))
    })
    .collect();
  let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
  assert_eq!(
    names,
    [
      "base",
      "underset",
      "overset",
      "overunderset",
      "stackrel",
      "xrightarrow",
      "xrightarrowover",
      "xrightarrowempty",
      "oversetempty",
      "undersetnarrow",
      "undersetnested",
      "undersettwice"
    ],
    "{xml}"
  );
  let width = |name: &str| rows.iter().find(|r| r.0 == name).unwrap().1;
  let height = |name: &str| rows.iter().find(|r| r.0 == name).unwrap().2;
  for (name, tex) in [
    ("base", 54.76416),
    ("underset", 54.76416),
    ("overset", 54.76416),
    ("overunderset", 54.76416),
    ("stackrel", 54.76416),
    ("oversetempty", 54.76416),
    ("undersetnarrow", 54.76416),
    ("undersetnested", 45.44617),
    ("undersettwice", 14.6753),
  ] {
    assert!(
      (width(name) - tex).abs() < 1e-5,
      "{name}: {} != {tex}\n{rows:?}",
      width(name)
    );
  }
  // Whole row heights, TeX's (KNOWN_PERL_ERRORS #1580); the nested `\underset` is 0.3pt short of TeX's 25.80548pt.
  for (name, tex) in [
    ("base", 14.88889),
    ("underset", 23.77774),
    ("overset", 23.2222),
    ("overunderset", 32.11105),
    ("stackrel", 23.2222),
    ("oversetempty", 17.88887),
    ("undersetnarrow", 21.88889),
    ("undersettwice", 19.94444),
  ] {
    assert!(
      (height(name) - tex).abs() < 1e-4,
      "{name}: {} high, TeX {tex}\n{rows:?}",
      height(name)
    );
  }
  // The x-arrows' row heights are not TeX's 26.89091, 18.00206 and 9.66875pt (row XARROWPAD).
  // The summed sizes, labels without the thick space Perl's bearing put beside the arrow (pdflatex: 51.81961pt wide
  // with one label or two, 16.00023pt with none; MAIN1387 92.67006, 53.22389, 13.77773). The arrow glyph counts 5pt,
  // cmmi's `\vec` slot, where cmsy's is 10pt (row ARROWGLYPH): the empty one is 2.78pt further from TeX than MAIN1387.
  for (name, w, h) in [
    ("xrightarrow", 89.89235, 14.50554),
    ("xrightarrowover", 50.44618, 14.50554),
    ("xrightarrowempty", 11.00002, 13.14444),
  ] {
    assert!(
      (width(name) - w).abs() < 1e-5 && (height(name) - h).abs() < 1e-5,
      "{name}: {} {} != {w} {h}\n{rows:?}",
      width(name),
      height(name)
    );
  }
  for (name, tex) in [
    ("overset", 8.33331),
    ("stackrel", 8.33331),
    ("oversetempty", 3.0),
  ] {
    let rise = height(name) - height("base");
    assert!(
      (rise - tex).abs() < 1e-5,
      "{name} rises {rise}, TeX {tex}\n{rows:?}"
    );
  }
}
