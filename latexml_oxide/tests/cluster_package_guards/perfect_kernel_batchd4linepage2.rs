//! Guards for batch D4LINEPAGE2 (FIGURE_MODEL.md §7 row "2b LINE-PAGE") that a `% row:` line cannot state: the count of
//! sized floats a document leaves on today's rules. Each repro under `tools/perfect_kernel/repros/captions-floats/`
//! (pdflatex-checked) states its floats' attributes as `% row:` lines (`guard_rows::captions_floats`); here, on TeX's
//! page no float is counted, and every page that is not TeX's counts the floats it states nothing for.
use latexml::util::test::{check_requirements, convert_files_with, convert_with};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchd4line::{figures, inexact_line, inexact_lines},
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/captions-floats/",
      $path
    ))
  };
}

/// Convert `tex` (0 errors, 0 warnings) and return its `Info:figure:panelline` lines.
fn counted(tex: &str) -> Vec<String> {
  let (log, _) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  inexact_lines(&log)
    .into_iter()
    .map(str::to_string)
    .collect()
}

/// On TeX's page every float states its line, so none is counted (red on main: 3 counted); on a page a binding does not
/// reproduce (a4wide), a class declares none for (KOMA's two columns) or before acmart's `\maketitle` turns it
/// two-column, the floats that state nothing are counted (no-regression rows the brief asks for).
#[test]
fn a_page_that_is_not_texs_counts_the_floats_it_states_nothing_for() {
  if !check_requirements(&["example-image.pdf", "a4wide.sty", "scrartcl.cls"]) {
    return;
  }
  assert_eq!(
    counted(repro!("float_line_on_the_class_page.tex")),
    Vec::<String>::new()
  );
  assert_eq!(
    counted(repro!("float_line_not_on_a_page_package_page.tex")),
    vec![inexact_line(2)]
  );
  assert_eq!(
    counted(repro!(
      "float_line_not_on_an_undeclared_two_column_page.tex"
    )),
    vec![inexact_line(2)]
  );
  if check_requirements(&["acmart.cls"]) {
    assert_eq!(
      counted(repro!("float_line_not_before_acmart_maketitle.tex")),
      vec![inexact_line(1)]
    );
  }
}

/// Each page the engine does not know is TeX's counts the float it states nothing for (REV_D4LINEPAGE2; the repros'
/// `% row:` lines state the elements): an unknown mark the title does not clear (B1), a spaced class option (B3), a
/// `{landscape}` (B4, the float after it TeX's again), a graphic key the image sizer does not apply (S1).
#[test]
fn a_page_the_engine_does_not_know_counts_its_floats() {
  if !check_requirements(&["example-image.pdf"]) {
    return;
  }
  assert_eq!(
    counted(repro!("float_line_not_with_a_spaced_class_option.tex")),
    vec![inexact_line(1)]
  );
  if check_requirements(&["acmart.cls"]) {
    assert_eq!(
      counted(repro!(
        "float_line_unknown_page_stays_unknown_after_the_title.tex"
      )),
      vec![inexact_line(1)]
    );
  }
  if check_requirements(&["pdflscape.sty"]) {
    assert_eq!(counted(repro!("float_line_not_in_landscape.tex")), vec![
      inexact_line(1)
    ]);
  }
  if check_requirements(&["adjustbox.sty"]) {
    assert_eq!(
      counted(repro!("float_line_not_with_an_unapplied_graphic_key.tex")),
      vec![inexact_line(2)]
    );
  }
}

/// A class the paper ships its own copy of states no page: 2107.09731's mnras.cls of 2015 sets 504pt in two of 240pt
/// (pdflatex: a `figure*` 2.1 columns), TL's 508pt in two of 244pt (2.082), the page the binding declares. Its `figure*`
/// states no line, counted (red with `binding_class_is_papers_copy` reverted: `panelline="2.082"`). A copy
/// byte-identical to the tree's (2308.00113's IEEEtran.cls) is the tree's: 516/252pt, pdflatex's 2.048.
#[test]
fn a_class_the_paper_ships_its_own_copy_of_states_no_page() {
  let figure = |class: &str| {
    format!(
      "\\documentclass{{{class}}}\n\\usepackage{{graphicx}}\n\\begin{{document}}\n\\begin{{figure*}}\n\
       \\includegraphics[width=0.45\\textwidth]{{a.png}}\\hfill\\includegraphics[width=0.45\\textwidth]{{a.png}}\n\
       \\caption{{C}}\n\\end{{figure*}}\nT\n\\end{{document}}\n"
    )
  };
  let (log, xml) = convert_files_with(
    &figure("mnras"),
    &[("mnras.cls", "\\LoadClass{article}\n")],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(inexact_lines(&log), vec![inexact_line(1)], "{log}");
  assert_eq!(
    figures(&xml),
    [vec![
      "class=ltx_panels_gallery",
      "id=S0.F1",
      "inlist=lof",
      "panelcols=2"
    ]],
    "{xml}"
  );
  // (the file the `\documentclass` argument names, in a subdirectory too: REV_D4LINEPAGE2 B2, TL's mnras page 2.082
  // stated for `cls/mnras` of the 2015 copy's 2.1; red on D4LINEPAGE2 r0)
  let (log, xml) = convert_files_with(
    &figure("cls/mnras"),
    &[("cls/mnras.cls", "\\LoadClass{article}\n")],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(inexact_lines(&log), vec![inexact_line(1)], "{log}");
  assert_eq!(
    figures(&xml),
    [vec![
      "class=ltx_panels_gallery",
      "id=S0.F1",
      "inlist=lof",
      "panelcols=2"
    ]],
    "{xml}"
  );
  let Some(tree) = kpsewhich("IEEEtran.cls") else {
    eprintln!("SKIP: no IEEEtran.cls in the tree");
    return;
  };
  let copy = std::fs::read_to_string(tree).expect("the tree's IEEEtran.cls");
  for (class, file) in [
    ("IEEEtran", "IEEEtran.cls"),
    ("cls/IEEEtran", "cls/IEEEtran.cls"),
  ] {
    let (log, xml) = convert_files_with(&figure(class), &[(file, &copy)], Some("ar5iv.sty"));
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_eq!(inexact_lines(&log), Vec::<&str>::new(), "{log}");
    assert_eq!(
      figures(&xml),
      [vec![
        "class=ltx_panels_gallery",
        "id=S0.F1",
        "inlist=lof",
        "panelcols=2",
        "panelcolumn=25.2",
        "panelfill=0.9",
        "panelline=2.048",
      ]],
      "{class}: {xml}"
    );
  }
}

/// The tree's path of `name`, by `kpsewhich`.
fn kpsewhich(name: &str) -> Option<String> {
  std::process::Command::new("kpsewhich")
    .arg(name)
    .output()
    .ok()
    .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
    .filter(|path| !path.is_empty())
}
