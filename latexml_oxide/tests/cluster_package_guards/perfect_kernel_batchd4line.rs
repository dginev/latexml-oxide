//! Red/green guards for batch D4LINE (FIGURE_MODEL.md §7 row "2 LINE"): a sized float — one holding a graphic or a
//! picture, or a wrap float of a declared width — states its line as a fraction of the running-text column
//! (`panelline`) only where exact: the class declares its page, or every width in it is a multiple of its line; and the
//! column in em of the document font (`panelcolumn`) only on a declared page. A float of text or tabulars alone states
//! none; a document counts its sized floats left on today's rules in one Info line. `panelrows` and `panelspan` are
//! retired (R9, R10). Each guard converts its repro under `tools/perfect_kernel/repros/captions-floats/`
//! (pdflatex-checked), asserts the diagnostics by count and each float's attributes whole.
//! OXIDIZED_DESIGN_DIVERGENCES #1190.
use latexml::util::test::{convert_with, convert_with_then};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/captions-floats/",
      $path
    ))
  };
}

/// Convert `tex`: 0 errors, 0 warnings; the log and the XML.
fn convert_clean(tex: &str) -> (String, String) {
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  (log, xml)
}

/// Every `ltx:figure`'s attributes, in document order, as `name=value` sorted by name.
fn figures(xml: &str) -> Vec<Vec<String>> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name("figure"))
    .map(|n| {
      let mut attrs: Vec<String> = n
        .attributes()
        .map(|a| format!("{}={}", a.name(), a.value()))
        .collect();
      attrs.sort();
      attrs
    })
    .collect()
}

/// The document's `Info:missing:panelline` lines.
fn inexact_lines(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter(|l| l.starts_with("Info:missing:panelline"))
    .collect()
}

#[test]
fn a_sole_graphic_states_its_line_and_column_on_a_declared_page() {
  let (log, xml) = convert_clean(repro!("float_line_of_a_sole_graphic.tex"));
  assert_eq!(figures(&xml), vec![vec![
    "id=S0.F1",
    "inlist=lof",
    "panelcolumn=22.95",
    "panelline=1"
  ]]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

#[test]
fn an_absolute_width_on_an_undeclared_page_states_no_line_and_is_counted() {
  let (log, xml) = convert_clean(repro!("float_line_undeclared_absolute.tex"));
  assert_eq!(figures(&xml), vec![vec!["id=S0.F1", "inlist=lof"]]);
  assert_eq!(inexact_lines(&log), vec![
    "Info:missing:panelline 1 sized float(s) state no exact line and keep today's sizing (FIGURE_MODEL.md rule 14)"
  ]);
}

#[test]
fn a_wholly_relative_chain_on_an_undeclared_page_states_its_line_without_a_column() {
  let (log, xml) = convert_clean(repro!("float_line_undeclared_relative.tex"));
  assert_eq!(figures(&xml), vec![vec![
    "id=S0.F1",
    "inlist=lof",
    "panelline=1"
  ]]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

#[test]
fn a_wrap_float_states_its_line_beside_its_share_and_a_0pt_one_none() {
  let (log, xml) = convert_clean(repro!("float_line_of_wrap_floats.tex"));
  assert_eq!(figures(&xml), vec![
    vec![
      "float=right",
      "id=S0.F1",
      "inlist=lof",
      "panelcolumn=34.5",
      "panelline=0.4",
      "width=39%"
    ],
    vec!["float=right", "id=S0.F2", "inlist=lof"],
  ]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

#[test]
fn a_lone_inner_float_is_annotated_once_and_a_matrix_keeps_its_columns() {
  let (log, xml) = convert_clean(repro!("float_line_of_a_lone_inner_float.tex"));
  assert_eq!(figures(&xml), vec![
    vec![
      "align=center",
      "class=ltx_panels_gallery",
      "id=S0.F1",
      "inlist=lof",
      "panelcols=2"
    ],
    vec![
      "class=ltx_panels_matrix",
      "id=S0.F2",
      "inlist=lof",
      "panelcols=2",
      "panelcolumn=22.95",
      "panelline=1"
    ],
  ]);
  assert!(
    !xml.contains("panelrows") && !xml.contains("panelspan"),
    "{xml}"
  );
  // (the gallery's panels state no line of their own: it is counted)
  assert_eq!(inexact_lines(&log).len(), 1, "{log}");
}

/// The page height a declared page gives a stated length (FIGURE_MODEL.md rule 16): `0.3\textheight` at a declared
/// height of 592pt is TeX's 592pt × 19661/65536 on article's page, and nothing on amsart's, which no class declares.
#[test]
fn a_page_height_is_read_only_on_a_declared_page() {
  let read = |class: &'static str| {
    let tex = format!("\\documentclass{{{class}}}\\begin{{document}}x\\end{{document}}");
    let (log, _, value) = convert_with_then(&tex, Some(PRELOAD), move |_| {
      latexml_engine::latex_constructs::declare_panel_page_height(592.0);
      let tokens = latexml_core::mouth::tokenize_internal("0.3\\textheight");
      latexml_engine::latex_constructs::evaluate_page_length(&tokens, [0; 4])
    });
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    value
  };
  assert_eq!(read("article"), Some(592 * 19661));
  assert_eq!(read("amsart"), None);
}
