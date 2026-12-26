//! Red/green guards for batch D4LINE (FIGURE_MODEL.md §7 row "2a LINE-REL"): a sized float — one holding a graphic or
//! a picture, or a wrap float of a declared width — states its line as a fraction of the running-text column
//! (`panelline`) only where exact: it is set at the column and every width in it, a wrap float's own included, is a
//! multiple of its line. An absolute width, a starred float and a float whose line a list moved state none on any page,
//! a declared one included (batch 2b LINE-PAGE's); a float of text or tabulars alone and a margin float state none; a document counts its sized
//! floats left on today's rules in one Info line. `panelrows` and `panelspan` are retired (R9, R10). Each guard converts its repro under `tools/perfect_kernel/repros/captions-floats/`
//! (pdflatex-checked), asserts the diagnostics by count and each float's attributes whole.
//! OXIDIZED_DESIGN_DIVERGENCES #1190.
use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, skip_without_mwe, warning_count};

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
pub(super) fn figures(xml: &str) -> Vec<Vec<String>> { elements(xml, "figure") }

/// Every `tag` element's attributes, in document order, as `name=value` sorted by name.
fn elements(xml: &str, tag: &str) -> Vec<Vec<String>> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name(tag))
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

/// The document's `Info:figure:panelline` lines.
pub(super) fn inexact_lines(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter(|l| l.starts_with("Info:figure:panelline"))
    .collect()
}

/// The line counting `n` sized floats left on today's rules.
pub(super) fn inexact_line(n: usize) -> String {
  format!("Info:figure:panelline {n} sized float(s) state no exact line and keep today's sizing")
}

/// A float of one graphic states its line by the relative chain, on a declared page too (`[twocolumn]{article}`), with
/// no column in em (batch 2b's). Red (main 22fa3276e98: no line on a float of one panel).
#[test]
fn a_sole_graphic_states_its_line_by_the_relative_chain() {
  if skip_without_mwe(&["example-image-a.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_of_a_sole_graphic.tex"));
  assert_eq!(figures(&xml), vec![vec![
    "id=S0.F1",
    "inlist=lof",
    "panelcolumn=22.95",
    "panelline=1"
  ]]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// On TeX's page an absolute width states its float's line, a two-column `figure*`'s the text width over the column:
/// amsart's 360pt (pdflatex `\linewidth` 360pt, 1, 36em), `[twocolumn]{article}`'s two 100pt graphics in a `figure`
/// (229.5pt, 1) and a `figure*` (469/229.5pt, 2.044), nothing counted. Red (main 7b6fbca3183: none of them a line, 1
/// and 2 counted; D4LINE b68a09c9364 stated them on any page).
#[test]
fn an_absolute_width_or_a_two_column_star_float_states_its_line_on_texs_page() {
  if skip_without_mwe(&["example-image-a.pdf", "example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_undeclared_absolute.tex"));
  assert_eq!(figures(&xml), vec![vec![
    "id=S0.F1",
    "inlist=lof",
    "panelcolumn=36",
    "panelline=1"
  ]]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
  let (log, xml) = convert_clean(repro!("declared_class_pages.tex"));
  assert_eq!(figures(&xml), vec![
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F1",
      "inlist=lof",
      "panelcols=2",
      "panelcolumn=22.95",
      "panelfill=0.872",
      "panelline=1"
    ],
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F2",
      "inlist=lof",
      "panelcols=2",
      "panelcolumn=22.95",
      "panelfill=0.426",
      "panelline=2.044"
    ],
  ]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

#[test]
fn a_wholly_relative_chain_on_an_undeclared_page_states_its_line_without_a_column() {
  if skip_without_mwe(&["example-image-a.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_undeclared_relative.tex"));
  assert_eq!(figures(&xml), vec![vec![
    "id=S0.F1",
    "inlist=lof",
    "panelcolumn=36",
    "panelline=1"
  ]]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

#[test]
fn a_wrap_float_states_its_line_beside_its_share_and_a_0pt_one_none() {
  if skip_without_mwe(&["example-image-a.pdf", "example-image-b.pdf"]) {
    return;
  }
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
  if skip_without_mwe(&[
    "example-image-a.pdf",
    "example-image-b.pdf",
    "example-image-c.pdf",
  ]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_of_a_lone_inner_float.tex"));
  assert_eq!(figures(&xml), vec![
    vec![
      "align=center",
      "class=ltx_panels_gallery",
      "id=S0.F1",
      "inlist=lof",
      "panelcols=2",
      "panelcolumn=22.95",
      "panelfill=0.9",
      "panelline=1"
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
  // (on TeX's page the matrix of a `tabular` states its line too: 229.5pt of 229.5pt, D4LINEPAGE2)
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// A margin float is not of the model (FIGURE_MODEL.md rule 27): acmart's `{marginfigure}` marks its whatsit
/// (`declare_margin_float`), states no line and is not counted; a body figure beside it is a relative chain. Red
/// (D4LINE 7e936977118): the margin figure `panelline` 1 (review blocker 1).
#[test]
fn a_margin_float_states_no_line() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_of_a_margin_float.tex"));
  assert_eq!(figures(&xml), vec![
    vec!["class=ltx_marginfigure", "id=S0.F1", "inlist=lof"],
    vec!["id=S0.F2", "inlist=lof", "panelline=1"],
  ]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// acmart's `{teaserfigure}` is set across the columns (`\maketitle`'s `\hsize=\textwidth`, acmart.cls:2238) though its
/// rows are set at the column (`declare_float_across_columns`): in sigconf its line is the 506.295pt text, not the
/// 241.147pt column, so its `\linewidth` graphic states no line and is counted; in one column (`acmsmall`, text = column)
/// it states 1. Witness 2309.09944. Red (D4LINE a671b5b6917: the sigconf teaser `panelline` 1).
#[test]
fn a_teaser_across_two_columns_is_no_relative_chain() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let tex = repro!("float_line_of_a_teaser_across_columns.tex");
  let (log, xml) = convert_clean(tex);
  assert_eq!(figures(&xml), vec![
    vec!["class=ltx_teaserfigure", "id=S0.F1", "inlist=lof"],
    vec![
      "id=S0.F2",
      "inlist=lof",
      "panelcolumn=26.794",
      "panelline=1"
    ],
  ]);
  assert_eq!(inexact_lines(&log), vec![inexact_line(1)], "{log}");
  let (log, xml) = convert_clean(&tex.replacen("sigconf,nonacm", "acmsmall,nonacm", 1));
  assert_eq!(figures(&xml), vec![
    vec![
      "class=ltx_teaserfigure",
      "id=S0.F1",
      "inlist=lof",
      "panelline=1"
    ],
    vec!["id=S0.F2", "inlist=lof", "panelline=1"],
  ]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// In two columns `\textwidth` is not the line at a `figure`: two `0.45\textwidth` graphics (0.926 of amsart's 175pt
/// column each) are no relative chain, two `0.45\columnwidth` ones are, a `\dimexpr` less 2cm is not; on amsart's
/// page, TeX's (pdflatex 175/360pt), each states its line, nothing counted (D4LINEPAGE2; main 7b6fbca3183: F1 and F3
/// none, 2 counted). Red (D4LINE 7e936977118): F1 `panelline` 1, one counted (review blocker 2).
#[test]
fn a_text_width_share_in_two_columns_is_no_relative_chain() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_two_column_text_width.tex"));
  assert_eq!(figures(&xml), vec![
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F1",
      "inlist=lof",
      "panelcols=1",
      "panelcolumn=17.5",
      "panelfill=0.926",
      "panelline=1"
    ],
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F2",
      "inlist=lof",
      "panelcols=2",
      "panelcolumn=17.5",
      "panelfill=0.9",
      "panelline=1"
    ],
    vec!["id=S0.F3", "inlist=lof", "panelcolumn=17.5", "panelline=1"],
  ]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// A float of a tabular, of words, or of two minipages of words side by side holds no sized thing (FIGURE_MODEL.md rule
/// 8, I7): no `panelline` or `panelfill`, the gallery kept, nothing counted. Red (D4LINE 7e936977118):
/// F3 `panelcolumn` 22.95, `panelfill` 0.92, `panelline` 1 (review blocker 3).
#[test]
fn a_float_of_words_or_tabulars_states_no_line() {
  let (log, xml) = convert_clean(repro!("float_line_of_unsized_floats.tex"));
  assert_eq!(figures(&xml), vec![
    vec!["id=S0.F1", "inlist=lof"],
    vec!["id=S0.F2", "inlist=lof"],
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F3",
      "inlist=lof",
      "panelcols=1"
    ],
  ]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// A wrap float's own width is its line (FIGURE_MODEL.md rules 14, 20): on amsart's page `{0.4\textwidth}` and
/// `{0.4\linewidth}` (its `width=\linewidth` graphic then at that line) state 0.4, the absolute `{5cm}` pdflatex's
/// 0.395 of the 360pt column (D4LINEPAGE2, amsart's page TeX's; main 7b6fbca3183 none, counted); a `{0pt}` wrap
/// float's sub-floats state no line. Witnesses 2109.08655, 1201.0130. Red (D4LINE 86f5131d640): F1 `panelline` 0.412,
/// F3 none, F5's sub-floats 0.2 (review rev D4LINE r1 B1, S4).
#[test]
fn a_wrap_float_of_an_absolute_width_states_texs_line() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_of_a_wrap_width.tex"));
  let lines: Vec<Vec<String>> = figures(&xml)
    .into_iter()
    .map(|attrs| {
      attrs
        .into_iter()
        .filter(|a| {
          ["panelline=", "panelfill="]
            .iter()
            .any(|k| a.starts_with(k))
        })
        .collect()
    })
    .collect();
  assert_eq!(lines, vec![
    vec!["panelline=0.395"],
    vec!["panelline=0.4"],
    vec!["panelline=0.4"],
    vec!["panelline=0.395"],
    vec![],
    vec![],
    vec![],
  ]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// A data `tabular` beside a graphic sizes nothing, so its float states its line (batch 3a: Gemini PR5AUDIT.1; it was
/// counted); an exact float states its line though a panel beside its graphic (words) states no width, and is not
/// counted; a data table's icons in its cells make it no sized float (FIGURE_MODEL.md rules 1, 11, 14; review rev
/// D4LINE r1 S1). Red (main 22fa3276e98: F2 no `panelline`; D4LINE b68a09c9364: F1 `panelline` 1 and `panelcolumn`
/// 34.5 from the declared page; main 31b1d854284: F1 none, counted).
#[test]
fn an_exact_float_is_never_counted_and_a_tables_icons_size_nothing() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_exact_beside_an_unsized_panel.tex"));
  assert_eq!(figures(&xml), vec![
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F1",
      "inlist=lof",
      "panelcols=2",
      "panelcolumn=34.5",
      "panelline=1"
    ],
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F2",
      "inlist=lof",
      "panelcols=1",
      "panelcolumn=34.5",
      "panelfill=0.4",
      "panelline=1"
    ],
  ]);
  assert_eq!(elements(&xml, "table"), vec![vec![
    "id=S0.T1",
    "inlist=lot"
  ]]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// A list in a float moves its line by absolute margins (latex.ltx:15863-15867; `\lx@list@margins` →
/// `panel_line_moved`), so the moved line is no relative chain: on TeX's page changepage's `{adjustwidth}`, whose moved
/// line the engine tracks, states it (amsart: pdflatex 416.9/360pt = 1.158, D4LINEPAGE2); KOMA's `{addmargin}`, a raw
/// `\list` and an itemize (416.9, 416.9, 325.2pt in pdflatex), which it does not, state nothing and are counted, as on
/// fullpage's and REVTeX's pages (fullpage 1.121; REVTeX's column keeps 246pt). Margins summing to zero, a center and a
/// list around a `[H]` float keep the column's line. Red (D4LINE eb89f26a525: F1-F2 1.165, F3-F5 1; fullpage 1.165;
/// REVTeX 1.116; D4LINEPAGE2 r0: F3-F5 1).
#[test]
fn a_line_a_list_moves_is_no_relative_chain() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_moved_by_a_list.tex"));
  assert_eq!(figures(&xml), vec![
    vec![
      "id=S0.F1",
      "inlist=lof",
      "panelcolumn=36",
      "panelline=1.158"
    ],
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F2",
      "inlist=lof",
      "panelcols=2",
      "panelcolumn=36",
      "panelfill=0.778",
      "panelline=1.158"
    ],
    vec!["id=S0.F3", "inlist=lof"],
    vec!["id=S0.F4", "inlist=lof"],
    vec!["id=S0.F5", "inlist=lof"],
    vec!["id=S0.F6", "inlist=lof", "panelcolumn=36", "panelline=1"],
    vec!["id=S0.F7", "inlist=lof", "panelcolumn=36", "panelline=1"],
    vec!["id=S0.F8", "inlist=lof", "panelcolumn=36", "panelline=1"],
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F9",
      "inlist=lof",
      "panelcols=2",
      "panelcolumn=36",
      "panelfill=0.9",
      "panelline=1",
      "placement=H"
    ],
    vec![
      "id=S0.F10",
      "inlist=lof",
      "panelcolumn=36",
      "panelline=1",
      "placement=H"
    ],
  ]);
  assert_eq!(inexact_lines(&log), vec![inexact_line(3)]);
  for tex in [
    repro!("float_line_moved_by_a_list_fullpage.tex"),
    repro!("float_line_moved_by_a_list_revtex.tex"),
  ] {
    let (log, xml) = convert_clean(tex);
    assert_eq!(figures(&xml), vec![vec!["id=S0.F1", "inlist=lof"]]);
    assert_eq!(inexact_lines(&log), vec![inexact_line(1)]);
  }
}

/// A starred float off TeX's page states no line (`page_is_tex`): a `figure*` in `multicols{2}` (TeX 345/167.5pt =
/// 2.06; 1505.01270 S2.F1), tufte-handout's raw wide `figure*` (480/312pt)
/// states nothing and is counted; a `figure` and a `[H]` one in multicols keep 1, and a one-column `figure*` on
/// article's page states 1 (345/345pt, D4LINEPAGE2). Red (D4LINE eb89f26a525: every one of them `panelline` 1).
#[test]
fn a_starred_float_off_texs_page_states_no_line() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_of_starred_floats.tex"));
  assert_eq!(figures(&xml), vec![
    vec!["id=S0.F1", "inlist=lof"],
    vec!["id=S0.F2", "inlist=lof", "panelline=1", "placement=H"],
    vec!["id=S0.F3", "inlist=lof", "panelcolumn=34.5", "panelline=1"],
    vec!["id=S0.F4", "inlist=lof", "panelcolumn=34.5", "panelline=1"],
  ]);
  assert_eq!(inexact_lines(&log), vec![inexact_line(1)]);
  let (log, xml) = convert_clean(repro!(
    "float_line_of_a_star_float_under_twocolumn_geometry.tex"
  ));
  // (TeX's page since GEOMRAW: 430pt in two of 210pt)
  assert_eq!(figures(&xml), vec![vec![
    "id=S0.F1",
    "inlist=lof",
    "panelcolumn=21",
    "panelline=2.048"
  ]]);
  assert_eq!(inexact_lines(&log), Vec::<String>::new());
  let (log, xml) = convert_clean(repro!("float_line_of_a_tufte_wide_float.tex"));
  assert_eq!(figures(&xml), vec![
    vec!["class=ltx_align_left", "id=S0.F1", "inlist=lof"],
    vec![
      "class=ltx_align_left",
      "id=S0.F2",
      "inlist=lof",
      "panelline=1"
    ],
  ]);
  assert_eq!(inexact_lines(&log), vec![inexact_line(1)]);
}

/// The relative chain the starred and moved-line cases leave in place (no-regression rows the fix round's review asked
/// for): nested minipages, sub-figures summing to 1.2, `\leftskip` with `width=\hsize`, a `\parbox`, SCfigure
/// (sidecap's float box is `\columnwidth`, sidecap.sty:253) state 1, a wrap float of `{0.5\linewidth}` 0.5.
#[test]
fn a_float_at_the_column_keeps_its_relative_line() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("float_line_stays_at_the_column.tex"));
  assert_eq!(figures(&xml), vec![
    vec!["id=S0.F1", "inlist=lof", "panelcolumn=34.5", "panelline=1"],
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F2",
      "inlist=lof",
      "panelcols=1",
      "panelcolumn=34.5",
      "panelfill=0.6",
      "panelline=1"
    ],
    vec![
      "align=center",
      "class=ltx_figure_panel",
      "id=S0.F2.sf1",
      "inlist=lof",
      "panelwidth=0.6"
    ],
    vec![
      "align=center",
      "class=ltx_figure_panel",
      "id=S0.F2.sf2",
      "inlist=lof",
      "panelwidth=0.6"
    ],
    vec!["id=S0.F3", "inlist=lof", "panelcolumn=34.5", "panelline=1"],
    vec!["id=S0.F4", "inlist=lof", "panelcolumn=34.5", "panelline=1"],
    vec!["id=S0.F5", "inlist=lof", "panelcolumn=34.5", "panelline=1"],
    vec![
      "float=right",
      "id=S0.F6",
      "inlist=lof",
      "panelcolumn=34.5",
      "panelline=0.5",
      "width=50%"
    ],
  ]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}
