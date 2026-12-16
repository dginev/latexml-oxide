//! Red/green guards for batch XYMEASURE: `\xymatrix@measureit` (Perl xylatexml.tex.ltxml:1068) feeds the alignment's
//! row heights and column widths through xymatrix.tex's own size hooks (`\mkHrow@`, `\mkWcol@`, `\mkHmax@`, `\mkWmax@`,
//! `\mkHWmax@`, xymatrix.tex:240-254), which the `@!` options rebind (:399-414). Each guard converts its repro under
//! `tools/perfect_kernel/repros/package-bindings/` (pdflatex: 0 errors) and reads the nodes' centres off the SVG.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $path
    ))
  };
}

/// One matrix node: its text and its centre in pt, y growing downwards.
#[derive(Debug)]
pub(super) struct Node {
  pub(super) text: String,
  pub(super) x:    f64,
  pub(super) y:    f64,
}

/// Every `ltx:picture`'s nodes (the SVG groups holding a `foreignObject`), in document order.
pub(super) fn pictures(xml: &str) -> Vec<Vec<Node>> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name("picture"))
    .map(|picture| {
      picture
        .descendants()
        .filter(|g| g.tag_name().name() == "g")
        .filter_map(|g| {
          let object = g.children().find(|c| c.is_element())?;
          (object.tag_name().name() == "foreignObject").then_some((g, object))
        })
        .map(|(g, object)| {
          let (mut x, mut y) = (0.0, 0.0);
          for shift in g
            .attribute("transform")
            .unwrap_or("")
            .split("translate(")
            .skip(1)
          {
            let (dx, dy) = shift.split_once(')').unwrap().0.split_once(',').unwrap();
            x += dx.parse::<f64>().unwrap();
            y += dy.parse::<f64>().unwrap();
          }
          let width: f64 = object.attribute("width").unwrap().parse().unwrap();
          let text = object
            .descendants()
            .filter(|t| t.has_tag_name("XMTok"))
            .filter_map(|t| t.text())
            .filter(|t| *t != "\u{2062}")
            .collect();
          // SVG px are 1/100 in, TeX pt 1/72.27 in
          Node {
            text,
            x: (x + width / 2.0) * 0.7227,
            y: -y * 0.7227,
          }
        })
        .collect()
    })
    .collect()
}

/// The node texts of a picture, in order.
pub(super) fn texts(nodes: &[Node]) -> Vec<&str> { nodes.iter().map(|n| n.text.as_str()).collect() }

/// `got` is `want` pt to within the SVG's two-decimal rounding.
pub(super) fn assert_pt(got: f64, want: f64, what: &str, nodes: &[Node]) {
  assert!(
    (got - want).abs() < 0.05,
    "{what}: {got:.3}pt, expected {want:.3}pt\n{nodes:#?}"
  );
}

/// `\xymatrix@!0` sets every size to 0pt (`\HWmax@set\z@`), so a 343pt-wide entry no longer reaches
/// `\R@=\xy@cotabs@@\dimen@` (100 × the size, xymatrix.tex:201), and the rows stand 2pc apart. Red (MAIN1210): 2 ×
/// `Error:expected:<dimen> Dimension too large.`, the rows 31.3pt apart. Witness 0711.3845. Repro
/// package-bindings/xymatrix_fix_zero_keeps_a_wide_entry_in_range.
#[test]
fn fix_zero_keeps_a_wide_entry_in_range() {
  let (log, xml) = convert_files_with(
    repro!("xymatrix_fix_zero_keeps_a_wide_entry_in_range.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let pictures = pictures(&xml);
  assert_eq!(pictures.len(), 1, "{xml}");
  let nodes = &pictures[0];
  assert_eq!(texts(nodes), ["A".repeat(45), "B".repeat(24)], "{nodes:#?}");
  assert_pt(nodes[1].y - nodes[0].y, 24.0, "row pitch", nodes);
  assert_pt(nodes[1].x - nodes[0].x, 0.0, "column offset", nodes);
}

/// `\xymatrix@!` gives every row and column the larger of the widest column and the tallest row (`\Hrow@HWmax`,
/// `\Wcol@HWmax`, `\HWmax@max`): rows stand as far apart as columns, 70.69pt + 2pc (pdflatex 94.09bp and 94.34bp,
/// its glyph boxes). Red (MAIN1210): the option ignored, columns 66.28pt and rows 31.34pt apart. Witnesses 0809.2627,
/// 0911.4047, 1305.2495. Repro package-bindings/xymatrix_fix_spaces_rows_and_columns_equally.
#[test]
fn fix_spaces_rows_and_columns_equally() {
  let (log, xml) = convert_files_with(
    repro!("xymatrix_fix_spaces_rows_and_columns_equally.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let pictures = pictures(&xml);
  assert_eq!(pictures.len(), 1, "{xml}");
  let nodes = &pictures[0];
  assert_eq!(texts(nodes), ["A", "BBBBBBBB", "C", "D"], "{nodes:#?}");
  assert_pt(
    nodes[1].x - nodes[0].x,
    94.69,
    "column pitch, first row",
    nodes,
  );
  assert_pt(
    nodes[3].x - nodes[2].x,
    94.69,
    "column pitch, second row",
    nodes,
  );
  assert_pt(nodes[2].y - nodes[0].y, 94.69, "row pitch", nodes);
}

/// `@!R` and `@!C` equalize one axis (`\Hrow@max`, `\Wcol@max`: the largest row or column), `@!=2pc` sets every size
/// (`\HWmax@set{24pt}`). Red (MAIN1210): every option ignored — rows of growing height ever farther apart, `@!C`'s columns 66.28pt, `@!=2pc`'s pitches those of the plain matrix. Witnesses 1402.7117,
/// 1405.3695. Repro package-bindings/xymatrix_fix_one_axis_or_a_set_size.
#[test]
fn fix_one_axis_or_a_set_size() {
  let (log, xml) = convert_files_with(
    repro!("xymatrix_fix_one_axis_or_a_set_size.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let pictures = pictures(&xml);
  assert_eq!(pictures.len(), 4, "{xml}");
  // @!R: three rows of growing height evenly spaced (read on the second column's one-glyph nodes), farther apart than
  // without the option (33.73pt and 41.64pt), the columns as without it (42.99pt); `@!` or `@!R0` fail one of these
  let rows = &pictures[0];
  assert_eq!(texts(rows), ["A", "B", "xy", "D", "uvwt", "F"], "{rows:#?}");
  assert_pt(
    rows[5].y - rows[3].y,
    rows[3].y - rows[1].y,
    "@!R second row pitch",
    rows,
  );
  assert!(
    rows[3].y - rows[1].y > 41.64 + 0.05,
    "@!R row pitch {:.3}pt, expected more than the plain matrix's 41.64pt\n{rows:#?}",
    rows[3].y - rows[1].y
  );
  assert_pt(rows[1].x - rows[0].x, 42.99, "@!R column pitch", rows);
  // @!C: the columns as far apart as the widest, the rows as in the plain matrix
  let (columns, plain) = (&pictures[1], &pictures[2]);
  assert_eq!(texts(columns), ["A", "BBBBBBBB", "C", "D"], "{columns:#?}");
  assert_pt(
    columns[1].x - columns[0].x,
    94.69,
    "@!C column pitch",
    columns,
  );
  assert_pt(
    columns[2].y - columns[0].y,
    plain[2].y - plain[0].y,
    "@!C row pitch",
    columns,
  );
  // @!=2pc: 2pc sizes + 2pc separations both ways
  let fixed = &pictures[3];
  assert_eq!(texts(fixed), ["A", "BBBBBBBB", "C", "D"], "{fixed:#?}");
  assert_pt(fixed[1].x - fixed[0].x, 48.0, "@!=2pc column pitch", fixed);
  assert_pt(fixed[2].y - fixed[0].y, 48.0, "@!=2pc row pitch", fixed);
}

/// No-regression: each `\xymatrix` starts from `\mkHWdefaults@` (xymatrix.tex:66, 225-230), so a plain matrix after an
/// `@!0` one is measured again; its picture is the one MAIN1210 draws. Repro
/// package-bindings/xymatrix_plain_after_fix_zero_keeps_its_sizes.
#[test]
fn plain_matrix_after_fix_zero_keeps_its_sizes() {
  let (log, xml) = convert_files_with(
    repro!("xymatrix_plain_after_fix_zero_keeps_its_sizes.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="S0.Ex2.m1.pic1""#],
    r##"<picture class="ltx_markedasmath" height="17.76" width="71.38" xml:id="S0.Ex2.m1.pic1">
        <svg:svg height="1.284em" overflow="visible" style="font-size:1rem;vertical-align:-0.55em" version="1.1" viewBox="9.34 7.61 71.38 17.76" width="5.159em">
          <svg:g transform="matrix(1 0 0 -1 9.339975093399751 17.75745535945932) translate(0,3.46) translate(9.34,0)">
            <svg:g transform="translate(-9.34,0) translate(4.15,0) translate(0,-3.46)">
              <svg:foreignObject height="9.46" overflow="visible" style="--ltx-fo-width:0.75em;--ltx-fo-height:0.68em;--ltx-fo-depth:0em;font-size:10pt;" transform="matrix(1 0 0 -1 0 9.46)" width="10.38"><Math mode="inline" tex="\textstyle{A}" text="A" xml:id="S0.Ex2.m1.pic1.m1">
                  <XMath xml:id="S0.Ex2.m1.pic1.m1.1">
                    <XMTok font="italic" role="UNKNOWN">A</XMTok>
                  </XMath>
                </Math></svg:foreignObject>
            </svg:g>
            <svg:path d="M 9.339996206986388 -0.27673578005007266 L 9.339996206986388 0.27673578005007266" fill="none" stroke="#000000"/>
            <svg:g transform="translate(42.55,0)">
              <svg:path d="M 0 0 A 13.84 13.84 45 0 0 -6.92 2.77" fill="none" stroke="#000000"/>
              <svg:path d="M 0 0 A 13.84 13.84 45 0 1 -6.92 -2.77" fill="none" stroke="#000000"/>
            </svg:g>
            <svg:path d="M 9.339996206986388 -0.27673578005007266 L 42.548775425487754 0.27673578005007266" fill="none" stroke="#000000"/>
            <svg:path d="M 42.548775425487754 -0.27673578005007266 L 42.548775425487754 0.27673578005007266" fill="none" stroke="#000000"/>
            <svg:g transform="translate(42.55,0) translate(4.15,0) translate(0,-3.46)">
              <svg:foreignObject height="9.46" overflow="visible" style="--ltx-fo-width:0.81em;--ltx-fo-height:0.68em;--ltx-fo-depth:0em;font-size:10pt;" transform="matrix(1 0 0 -1 0 9.46)" width="11.19"><Math mode="inline" tex="\textstyle{B}" text="B" xml:id="S0.Ex2.m1.pic1.m2">
                  <XMath xml:id="S0.Ex2.m1.pic1.m2.1">
                    <XMTok font="italic" role="UNKNOWN">B</XMTok>
                  </XMath>
                </Math></svg:foreignObject>
            </svg:g>
          </svg:g>
        </svg:svg>
      </picture>"##,
  );
}
