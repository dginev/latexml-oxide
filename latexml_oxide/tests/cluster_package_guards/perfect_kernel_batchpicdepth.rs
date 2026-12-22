//! Guards for batch PICDEPTH: a picture drawn in a LaTeX `{picture}` hangs from its baseline in the HTML (latexml_post
//! `svg.rs` `convert_picture`). What the XML states is pinned by the `% row:` lines of graphics-tikz/.
use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchoverpicsvg::html_of,
};

/// The transform of each group a nested picture is drawn in.
fn nested(tex: &str) -> Vec<String> {
  let (stderr, html) = html_of(tex);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  html
    .split("transform=\"")
    .filter_map(|rest| rest.split('"').next())
    .filter(|transform| transform.ends_with("scale(1,-1)"))
    .map(str::to_string)
    .collect()
}

/// pdflatex sets the 28.85pt picture 14.2pt below the `\put`'s point: 39.92px less 19.65px.
#[test]
fn pgf_picture_put_in_a_picture() {
  assert_eq!(
    nested(include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/picture_put_in_a_picture_hangs_from_its_baseline.tex"
    )),
    ["translate(0,20.27) scale(1,-1)"]
  );
}

/// The xy-pic twin: 14.23pt of its 42.68pt are below the origin: 59.05px less 19.68px.
#[test]
fn xy_picture_put_in_a_picture() {
  assert_eq!(
    nested(include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/xy_put_in_a_picture_hangs_from_its_baseline.tex"
    )),
    ["translate(0,39.37) scale(1,-1)"]
  );
}
