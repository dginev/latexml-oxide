//! Guard for batch ROWCOLOREMPTY (KNOWN_PERL_ERRORS #1654): the page paints a coloured row of a math array, whose cells
//! are empty (2110.06084). The XML is guarded by the repros `alignment/{cellcolor,rowcolor,rowcolors}_*`.
use super::perfect_kernel_batchphantom::html_of;

#[test]
fn rowcolorempty_a_math_row_carries_its_colour() {
  let html = html_of(include_str!(
    "../../../tools/perfect_kernel/repros/alignment/rowcolor_of_rows_without_text.tex"
  ));
  for (color, rows) in [("#A00510", 2), ("#B00510", 1)] {
    let row = format!("<mtr style=\"--ltx-bg-color:{color};\" mathbackground=\"{color}\">");
    assert_eq!(html.matches(&row).count(), rows, "{row}: {html}");
  }
}
