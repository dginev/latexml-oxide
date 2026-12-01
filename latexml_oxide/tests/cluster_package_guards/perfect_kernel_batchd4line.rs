//! Red/green guards for batch D4LINE (FIGURE_MODEL.md §7 row "2 LINE"): a sized float — one holding a graphic or a
//! picture, or a wrap float of a declared width — states its line as a fraction of the running-text column
//! (`panelline`) only where exact: the class declares its page, or every width in it is a multiple of its line; and the
//! column in em of the class's body font (`panelcolumn`) only on a declared page whose body size the binding states. A
//! float of text or tabulars alone and a margin float state none; a document counts its sized floats left on today's
//! rules in one Info line. `panelrows` and `panelspan` are
//! retired (R9, R10). Each guard converts its repro under `tools/perfect_kernel/repros/captions-floats/`
//! (pdflatex-checked), asserts the diagnostics by count and each float's attributes whole.
//! OXIDIZED_DESIGN_DIVERGENCES #1190.
use latexml::util::test::convert_with;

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
fn figures(xml: &str) -> Vec<Vec<String>> { elements(xml, "figure") }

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
fn inexact_lines(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter(|l| l.starts_with("Info:figure:panelline"))
    .collect()
}

/// The line counting `n` sized floats left on today's rules.
fn inexact_line(n: usize) -> String {
  format!("Info:figure:panelline {n} sized float(s) state no exact line and keep today's sizing")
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
  assert_eq!(inexact_lines(&log), vec![inexact_line(1)]);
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
      "panelcols=2",
      "panelcolumn=22.95",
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
  // (an exact float of graphics states its line, its panels' fill none: nothing is counted, D4LINE round 2)
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// A margin float is not of the model (FIGURE_MODEL.md rule 27): acmart's `{marginfigure}` marks its whatsit
/// (`declare_margin_float`), states no line and is not counted; a body figure beside it is a relative chain. Red
/// (D4LINE 7e936977118): the margin figure `panelline` 1 (review blocker 1).
#[test]
fn a_margin_float_states_no_line() {
  let (log, xml) = convert_clean(repro!("float_line_of_a_margin_float.tex"));
  assert_eq!(figures(&xml), vec![
    vec!["class=ltx_marginfigure", "id=S0.F1", "inlist=lof"],
    vec!["id=S0.F2", "inlist=lof", "panelline=1"],
  ]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// In two columns `\textwidth` is not the line at a `figure`: two `0.45\textwidth` graphics (0.926 of amsart's 175pt
/// column each) are no relative chain and are counted, two `0.45\columnwidth` ones are; a `\dimexpr` less 2cm is
/// not. Red (D4LINE 7e936977118): F1 `panelline` 1, one counted (review blocker 2).
#[test]
fn a_text_width_share_in_two_columns_is_no_relative_chain() {
  let (log, xml) = convert_clean(repro!("float_line_two_column_text_width.tex"));
  assert_eq!(figures(&xml), vec![
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F1",
      "inlist=lof",
      "panelcols=1",
      "panelfill=0.9"
    ],
    vec![
      "class=ltx_panels_gallery",
      "id=S0.F2",
      "inlist=lof",
      "panelcols=2",
      "panelfill=0.9",
      "panelline=1"
    ],
    vec!["id=S0.F3", "inlist=lof"],
  ]);
  assert_eq!(inexact_lines(&log), vec![inexact_line(2)]);
}

/// A float of a tabular, of words, or of two minipages of words side by side holds no sized thing (FIGURE_MODEL.md rule
/// 8, I7): no `panelline`, `panelcolumn` or `panelfill`, the gallery kept, nothing counted. Red (D4LINE 7e936977118):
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

/// `panelcolumn` is the column in em of the class's body font where its binding states it for the options given
/// (`declare_panel_page`): mnras 9pt (244pt, 27.111), `[preprint]{revtex4-1}` 12pt (468pt, 39); svjour3, whose class
/// file TeX Live lacks, states none, so its float carries `panelline` alone; so do REVTeX's options whose page or font
/// the binding does not state. Red (D4LINE 7e936977118): 24.4, 46.8 and 23.896, a 10pt guess (review blocker 4).
#[test]
fn the_column_is_in_em_of_the_class_body_font() {
  let tex = repro!("float_line_column_of_the_class_font.tex");
  let column = |class: &str, expected: Vec<&str>| {
    let (log, xml) = convert_clean(&tex.replace("{mnras}", class));
    assert_eq!(figures(&xml), vec![expected], "{class}");
    assert!(inexact_lines(&log).is_empty(), "{log}");
  };
  column("{mnras}", vec![
    "id=S0.F1",
    "inlist=lof",
    "panelcolumn=27.111",
    "panelline=1",
  ]);
  column("[preprint]{revtex4-1}", vec![
    "id=S0.F1",
    "inlist=lof",
    "panelcolumn=39",
    "panelline=1",
  ]);
  column("[twocolumn]{svjour3}", vec![
    "id=S0.F1",
    "inlist=lof",
    "panelline=1",
  ]);
  // (round 2, review rev D4LINE r1 B2, S2: only the options a class file states; pdflatex 468pt at 12pt for aip's
  // default and `[12pt]` where the binding declares 510pt, mnras `referee` 468pt in one column at 12pt, IEEEtran
  // `compsoc` 9.5bp = 9.536pt. Red: 51, 42.5, 20.333, 25.295)
  for class in ["[aip]{revtex4-1}", "[12pt]{revtex4-1}"] {
    column(class, vec!["id=S0.F1", "inlist=lof", "panelline=1"]);
  }
  column("[referee]{mnras}", vec![
    "id=S0.F1",
    "inlist=lof",
    "panelcolumn=39",
    "panelline=1",
  ]);
  column("[compsoc]{IEEEtran}", vec![
    "id=S0.F1",
    "inlist=lof",
    "panelcolumn=26.526",
    "panelline=1",
  ]);
}

/// A wrap float's own width is its line (FIGURE_MODEL.md rules 14, 20): on amsart's undeclared page `{0.4\textwidth}`
/// and `{0.4\linewidth}` (its `width=\linewidth` graphic then at that line) state 0.4, the absolute `{5cm}` none and
/// are counted (pdflatex 0.395 of the 360pt column, ours 0.412 of 345pt); a `{0pt}` wrap float's sub-floats state no
/// line. Witnesses 2109.08655, 1201.0130. Red (D4LINE 86f5131d640): F1 `panelline` 0.412, F3 none, F5's sub-floats
/// 0.2 (review rev D4LINE r1 B1, S4).
#[test]
fn a_wrap_float_of_an_absolute_width_on_an_undeclared_page_states_no_line() {
  let (log, xml) = convert_clean(repro!("float_line_of_a_wrap_width.tex"));
  let lines: Vec<Vec<String>> = figures(&xml)
    .into_iter()
    .map(|attrs| {
      attrs
        .into_iter()
        .filter(|a| {
          ["panelline=", "panelcolumn=", "panelfill="]
            .iter()
            .any(|k| a.starts_with(k))
        })
        .collect()
    })
    .collect();
  assert_eq!(lines, vec![
    vec![],
    vec!["panelline=0.4"],
    vec!["panelline=0.4"],
    vec![],
    vec![],
    vec!["panelfill=0.9"],
    vec!["panelfill=0.9"],
  ]);
  assert_eq!(inexact_lines(&log), vec![inexact_line(2)], "{log}");
}

/// The standard class's declared page holds only while the engine's page is it (FIGURE_MODEL.md rule 14): fullpage,
/// geometry's `total=` (pdflatex 469.755pt where the engine keeps 345pt), `\twocolumn` in one column (167.5pt), geometry
/// `margin=1in` on `[a4paper]` (452.968pt, the kernel's paper letter's) and an author's `\textwidth` withdraw it: the
/// relative chain's `panelline` alone. geometry's `margin=1in` on letter keeps it, 469.755pt = 46.976em. Red (D4LINE
/// 86f5131d640): `panelcolumn` 34.5, 32.877, 34.5, 46.976 (review rev D4LINE r1 B3).
#[test]
fn the_declared_page_holds_only_while_the_engine_has_it() {
  let tex = repro!("float_line_on_a_page_changed_after_its_class.tex");
  let page = |(from, to): (&str, &str), column: Option<&str>| {
    let (log, xml) = convert_clean(&tex.replacen(from, to, 1));
    let mut expected = vec!["id=S0.F1", "inlist=lof", "panelline=1"];
    if let Some(column) = column {
      expected.insert(2, column);
    }
    assert_eq!(figures(&xml), vec![expected], "{to}");
    assert!(inexact_lines(&log).is_empty(), "{log}");
  };
  let graphicx = "\\usepackage{graphicx}";
  page((graphicx, graphicx), Some("panelcolumn=34.5"));
  page((graphicx, "\\usepackage{graphicx,fullpage}"), None);
  page(
    (
      graphicx,
      "\\usepackage{graphicx}\\usepackage[letterpaper,total={6.5in,9in}]{geometry}",
    ),
    None,
  );
  page(
    (
      graphicx,
      "\\usepackage{graphicx}\\setlength{\\textwidth}{6.5in}",
    ),
    None,
  );
  page(("\\begin{figure}", "\\twocolumn\\begin{figure}"), None);
  let margins = "\\usepackage{graphicx}\\usepackage[margin=1in]{geometry}";
  page((graphicx, margins), Some("panelcolumn=46.976"));
  let (log, xml) = convert_clean(&tex.replacen(graphicx, margins, 1).replacen(
    "{article}",
    "[a4paper]{article}",
    1,
  ));
  assert_eq!(figures(&xml), vec![vec![
    "id=S0.F1",
    "inlist=lof",
    "panelline=1"
  ]]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}

/// An exact float states its line though a panel beside its graphic states no width, and is not counted; a data
/// table's icons in its cells make it no sized float (FIGURE_MODEL.md rules 1, 11). Red (D4LINE 86f5131d640): F1 no
/// `panelline`, counted (review rev D4LINE r1 S1).
#[test]
fn an_exact_float_is_never_counted_and_a_tables_icons_size_nothing() {
  let (log, xml) = convert_clean(repro!("float_line_exact_beside_an_unsized_panel.tex"));
  assert_eq!(figures(&xml), vec![vec![
    "class=ltx_panels_gallery",
    "id=S0.F1",
    "inlist=lof",
    "panelcols=2",
    "panelcolumn=34.5",
    "panelline=1",
  ]]);
  assert_eq!(elements(&xml, "table"), vec![vec![
    "id=S0.T1",
    "inlist=lot"
  ]]);
  assert!(inexact_lines(&log).is_empty(), "{log}");
}
