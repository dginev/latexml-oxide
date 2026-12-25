//! Guards for LTERRSEV: multicol's `\col@number` is the environment's column count (multicol.sty:145-158), which
//! longtable's one-column check reads (longtable.sty:95-99). The check's `\LT@err` errs, as in longtable.sty:47 (DG
//! ruling 2026-12-02, an Info until LTCHECKFREE; OD #1197). Each table still converts whole.

use latexml::util::test::{error_count, warning_count, xml_elements};

use super::{perfect_kernel_batch84b::text, perfect_kernel_batchz4::run};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// longtable's column-check Error, its first line up to longtable.sty's help text.
const LT_ERROR: &str = "Error:latex:(longtable) Package longtable Error: longtable not in 1-column mode         See \
                        the longtable package documentation for explanation.";

fn lt_errors(log: &str) -> usize {
  log
    .lines()
    .filter(|line| line.starts_with(LT_ERROR))
    .count()
}

/// Each `<p>`'s text, in document order.
fn paragraphs(xml: &str) -> Vec<String> {
  xml_elements(xml, "p", &[])
    .iter()
    .map(|p| text(p))
    .collect()
}

/// Each table's rows, each row's cells' text.
fn tables(xml: &str) -> Vec<Vec<Vec<String>>> {
  xml_elements(xml, "tabular", &[])
    .iter()
    .map(|tabular| {
      xml_elements(tabular, "tr", &[])
        .iter()
        .map(|tr| {
          xml_elements(tr, "td", &[])
            .iter()
            .map(|td| text(td))
            .collect()
        })
        .collect()
    })
    .collect()
}

fn abcd() -> Vec<Vec<String>> { vec![vec!["A".into(), "B".into()], vec!["C".into(), "D".into()]] }

/// latex.ltx's `\twocolumn` sets `\if@twocolumn` and `\onecolumn` clears it, so only the first table errs, as pdflatex
/// (1 `!`), and both convert whole. Red (LTCHECKFREEBASE 2a6f4cf022e, the Info): 0 Errors. Repro
/// package-bindings/longtable_twocolumn_then_onecolumn (the class option's row is
/// `perfect_kernel_batcheofbind::eofbind_rows`).
#[test]
fn longtable_after_twocolumn_is_one_error() {
  let (log, xml) = run(repro!(
    "package-bindings/longtable_twocolumn_then_onecolumn.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_eq!(lt_errors(&log), 1, "{log}");
  assert_eq!(
    paragraphs(&xml),
    ["One.", "Two.", "Three.", "Four."],
    "{xml}"
  );
  assert_eq!(tables(&xml), [abcd(), abcd()], "{xml}");
}

/// Inside `multicols` the count is the environment's, so a longtable there errs (longtable.sty:95-99, pdflatex 1
/// `!`) and one after it does not, the count restored at `\end{multicols}`; `{1}` is raised to 2 with multicol's
/// Warning and `{25}` capped at 20 with its Error (multicol.sty:146-158, pdflatex the same). Red (LTERRSEVBASE
/// 4012815615e): no message and "Columns: 1.", the binding left `\col@number` 1; an Info, not the Error, until
/// LTCHECKFREE. Repros package-bindings/longtable_in_multicols_is_an_error,
/// package-bindings/multicol_col_number_in_the_environment.
#[test]
fn longtable_in_multicols_is_an_error() {
  let (log, xml) = run(repro!(
    "package-bindings/longtable_in_multicols_is_an_error.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_eq!(lt_errors(&log), 1, "{log}");
  assert_eq!(
    paragraphs(&xml),
    ["Text before.", "Inside.", "After.", "Text after."],
    "{xml}"
  );
  assert_eq!(tables(&xml), [abcd(), abcd()], "{xml}");

  let columns = repro!("package-bindings/multicol_col_number_in_the_environment.tex");
  let (log, xml) = run(columns);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(paragraphs(&xml), ["Columns: 3.", "Out: 1."], "{xml}");

  let (log, xml) = run(&columns.replace("{multicols}{3}", "{multicols}{25}"));
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(
    log.contains("\nError:latex:(multicol) Package multicol Error: Too many columns "),
    "{log}"
  );
  assert_eq!(paragraphs(&xml), ["Columns: 20.", "Out: 1."], "{xml}");

  let (log, xml) = run(
    r"\documentclass{article}
\usepackage{longtable}
\usepackage{multicol}
\begin{document}
\begin{multicols}{1}
Inside.
\begin{longtable}{ll}
A & B\\
C & D\\
\end{longtable}
\end{multicols}
\end{document}
",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 1), "{log}");
  assert_eq!(lt_errors(&log), 1, "{log}");
  assert!(
    log.contains(
      "\nWarning:latex:(multicol) Package multicol Warning: Using `1' columns doesn't seem a good idea.\n\tat "
    ) && log.contains("\n\t I therefore use two columns instead"),
    "{log}"
  );
  assert_eq!(tables(&xml), [abcd()], "{xml}");
}

/// No-regression guard (brief LTERRSEV): a one-column article, IEEEtran `[onecolumn]` (its flag cleared, OD #1197)
/// and emulateapj (REVTeX 4.x's unchecked `\longtable`, emulateapj.cls:165-167) convert a longtable with no message,
/// as pdflatex (0 `!`); REVTeX 4.2/4.1/4.0 `twocolumn` is
/// `perfect_kernel_batchlterrpre::revtex_twocolumn_longtable_is_quiet`.
#[test]
fn one_column_longtables_are_quiet() {
  for class in [
    r"\documentclass{article}",
    r"\documentclass[onecolumn]{IEEEtran}",
    r"\documentclass{emulateapj}",
  ] {
    let (log, xml) = run(&format!(
      r"{class}
\usepackage{{longtable}}
\begin{{document}}
Text before.
\begin{{longtable}}{{ll}}
A & B\\
C & D\\
\end{{longtable}}
Text after.
\end{{document}}
"
    ));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{class}: {log}"
    );
    assert!(
      log.lines().all(|line| !line.contains("Package longtable")),
      "{class}: {log}"
    );
    assert_eq!(tables(&xml), [abcd()], "{class}: {xml}");
  }
}
