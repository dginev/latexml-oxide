//! Guards for batch COLKNOWN (FIGURE_MODEL.md §7 row 2b, `panelcolumn` for more classes): the pages whose column stays
//! unstated. The stated ones are the repros `captions-floats/column_of_*.tex`, by their `% row:` lines.
use latexml::util::test::{check_requirements, convert_files_with};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchd4line::figures,
};

/// The one figure's attributes of a document: its preamble up to `\begin{document}`, and the files beside it.
fn figure(preamble: &str, files: &[(&str, &str)]) -> Vec<String> {
  figure_after(preamble, "Words.", files)
}

/// `figure`, after the body text `before`.
fn figure_after(preamble: &str, before: &str, files: &[(&str, &str)]) -> Vec<String> {
  let tex = format!(
    "{preamble}\n\\usepackage{{graphicx}}\n\\begin{{document}}\n{before}\n\\begin{{figure}}\n\
     \\includegraphics[width=0.5\\linewidth]{{a.png}}\n\\caption{{C}}\n\\end{{figure}}\n\\end{{document}}\n"
  );
  let (log, xml) = convert_files_with(&tex, files, Some("ar5iv.sty"));
  assert_eq!(
    (error_count(&log), warning_count(&log)),
    (0, 0),
    "{preamble}: {log}"
  );
  let mut figures = figures(&xml);
  assert_eq!(figures.len(), 1, "{preamble}: {xml}");
  figures.remove(0)
}

/// A one-column geometry page states its column only where every key was computed on a known class: not under a key the
/// binding does not compute (none since GEOMRAW: `paper=a4paper` gives pdflatex's A4 452.968pt), nor with a
/// renewed `\normalsize` or a derived class. The page of the first row does (red on MAIN1442).
#[test]
fn a_geometry_page_not_known_states_no_column() {
  const MARGIN: &str = "\\usepackage[margin=1in]{geometry}";
  let line = ["id=S0.F1", "inlist=lof", "panelline=1"];
  let column = [
    "id=S0.F1",
    "inlist=lof",
    "panelcolumn=46.976",
    "panelline=1",
  ];
  assert_eq!(
    figure(&format!("\\documentclass{{article}}{MARGIN}"), &[]),
    column
  );
  assert_eq!(
    figure(
      "\\documentclass{article}\\usepackage[margin=1in,paper=a4paper]{geometry}",
      &[]
    ),
    [
      "id=S0.F1",
      "inlist=lof",
      "panelcolumn=45.297",
      "panelline=1"
    ]
  );
  // (`11 pt` is `11pt`, latex.ltx:18717: pdflatex 469.755pt of 10.95pt)
  assert_eq!(
    figure(&format!("\\documentclass[11 pt]{{article}}{MARGIN}"), &[]),
    ["id=S0.F1", "inlist=lof", "panelcolumn=42.9", "panelline=1"]
  );
  let renewed = format!(
    "\\documentclass{{article}}{MARGIN}\\makeatletter\
       \\renewcommand\\normalsize{{\\@setfontsize\\normalsize\\@ixpt\\@xipt}}\\makeatother\\normalsize"
  );
  assert_eq!(figure(&renewed, &[]), line, "{renewed}");
  let derived = "\\ProvidesClass{own}\\LoadClass{article}\n";
  assert_eq!(
    figure(&format!("\\documentclass{{own}}{MARGIN}"), &[(
      "own.cls", derived
    )]),
    line
  );
}

/// A class that loads REVTeX, or a copy of it the paper ships, states no column: its page and its body size are not
/// known to be the binding's (the first row red, 51, with `declare_panel_body_size`'s test of the own class reverted).
#[test]
fn a_class_not_the_trees_own_states_no_column() {
  if !check_requirements(&["revtex4-2.cls"]) {
    return;
  }
  let line = ["id=S0.F1", "inlist=lof", "panelline=1"];
  for (class, file, text) in [
    (
      "own",
      "own.cls",
      "\\ProvidesClass{own}\\LoadClass[aps,prl,twocolumn]{revtex4-2}\n",
    ),
    ("revtex4-2", "revtex4-2.cls", "\\LoadClass{article}\n"),
  ] {
    let preamble = format!("\\documentclass[aps,prl,twocolumn]{{{class}}}");
    assert_eq!(figure(&preamble, &[(file, text)]), line, "{class}");
  }
}

/// A REVTeX or emulateapj page the binding does not track states no column (each row red on COLKNOWNr0, pdflatex's value
/// first): a substyle file of the paper's own (1406.1006's osajnl4-1.rtx), another society's default size, revtex4-1's
/// `galley`, `{widetext}` in a one-column class and what follows emulateapj's `{references}`. The controls keep theirs, and
/// emulateapj's one-column appendix states TeX's.
#[test]
fn a_revtex_page_not_tracked_states_no_column() {
  let title = "\\title{T}\\author{A}\\maketitle\nWords.\n\nMore words.\n\nWords.\n\n";
  let own = "\\begin{filecontents*}{osajnl4-1.rtx}\n\\input{aps4-1.rtx}\n\\end{filecontents*}\n\
             \\begin{filecontents*}{osajnl10pt4-1.rtx}\n\\input{aps10pt4-1.rtx}\\textwidth42pc\\relax\n\
             \\end{filecontents*}\n\\documentclass[osajnl,twocolumn]{revtex4-1}";
  let wide =
    "\\twocolumngrid\nWords.\n\n\\begin{widetext}\nWords.\n\nMore.\n\\end{widetext}\nWords.\n\n";
  let refs =
    "\\begin{references}\n\\reference{} Smith, J. 1999\n\\end{references}\nWords.\n\nMore.\n\n";
  let in_wide = "\\twocolumngrid\nWords.\n\n\\widetext\nWords.\n\nMore.\n\n";
  for (class, preamble, after, column) in [
    // (24.3)
    ("revtex4-1.cls", own, "", None),
    (
      "revtex4-1.cls",
      "\\documentclass[osajnl,twocolumn]{revtex4-1}",
      "",
      Some("24.6"),
    ),
    // (24.6)
    (
      "revtex4-1.cls",
      "\\documentclass[aps,aip,twocolumn]{revtex4-1}",
      "",
      None,
    ),
    // (24.6)
    (
      "revtex4-1.cls",
      "\\documentclass[aps,galley]{revtex4-1}",
      "",
      None,
    ),
    // (24.6, in it and after it)
    (
      "revtex4-2.cls",
      "\\documentclass[aps]{revtex4-2}",
      in_wide,
      None,
    ),
    (
      "revtex4-2.cls",
      "\\documentclass[aps]{revtex4-2}",
      wide,
      Some("24.6"),
    ),
    // (51.312)
    (
      "emulateapj.cls",
      "\\documentclass{emulateapj}",
      "\\appendix\nWords.\n\nMore.\n\n",
      Some("51.312"),
    ),
    (
      "emulateapj.cls",
      "\\documentclass[twocolappendix]{emulateapj}",
      "\\appendix\nWords.\n\nMore.\n\n",
      Some("24.527"),
    ),
    // (51.312: its `{references}` ends in one column, 1605.00665)
    ("emulateapj.cls", "\\documentclass{emulateapj}", refs, None),
    (
      "emulateapj.cls",
      "\\documentclass[twocolappendix]{emulateapj}",
      refs,
      None,
    ),
    (
      "emulateapj.cls",
      "\\documentclass[onecolumn]{emulateapj}",
      refs,
      Some("51.312"),
    ),
  ] {
    if !check_requirements(&[class]) {
      continue;
    }
    let column = column.map(|column| format!("panelcolumn={column}"));
    let figure = figure_after(preamble, &format!("{title}{after}Words.\n\n"), &[]);
    let stated = figure
      .iter()
      .find(|attribute| attribute.starts_with("panelcolumn="));
    assert_eq!(stated, column.as_ref(), "{preamble} {after}");
    assert!(
      figure.iter().any(|attribute| attribute == "panelline=1"),
      "{preamble} {after}"
    );
  }
}
