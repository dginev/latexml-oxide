//! Red/green guards for batch INPUTHLINE (DG D-48): a content file read by `\input{…}` with both after-hooks empty
//! ends with ltfilehook's stack popped and no token left (content.rs `input_file_ended`, OXIDIZED_DESIGN_DIVERGENCES
//! #1196), as LaTeX before 2020-10 left nothing after `\@@input`: a file ending a table row leaves the next rule at the
//! row's start. Each guard converts its repro under `tools/perfect_kernel/repros/alignment/` with the files it reads.
use latexml::util::test::{convert_files_with, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/alignment/",
      $path
    ))
  };
}

macro_rules! file {
  ($name:literal) => {
    (
      concat!("input_row_hline/", $name),
      include_str!(concat!(
        "../../../tools/perfect_kernel/repros/alignment/input_row_hline/",
        $name
      )),
    )
  };
}

/// The files the repros `\input`, under `input_row_hline/`.
fn files() -> [(&'static str, &'static str); 12] {
  [
    file!("rows.tex"),
    file!("rows_mid.tex"),
    file!("rows2.tex"),
    file!("outer.tex"),
    file!("outer_text.tex"),
    file!("word.tex"),
    file!("hrows.tex"),
    file!("lead.tex"),
    file!("nocr.tex"),
    file!("chap_one.tex"),
    file!("addlate.tex"),
    file!("s_x.tex"),
  ]
}

/// The rows of every `<tag>` (`tabular`, `table` for longtable), each `[cell borders:text | …]`, in order.
fn rows(xml: &str, tag: &str) -> Vec<Vec<String>> {
  xml_elements(xml, tag, &[])
    .iter()
    .map(|table| {
      xml_elements(table, "tr", &[])
        .iter()
        .map(|row| {
          xml_elements(row, "td", &[])
            .iter()
            .map(|cell| {
              let border = cell
                .split("border=\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .unwrap_or("-");
              let text = cell[cell.find('>').map_or(0, |i| i + 1)..]
                .trim_end_matches("</td>")
                .to_string();
              format!("{border}:{text}")
            })
            .collect::<Vec<_>>()
            .join(" | ")
        })
        .collect()
    })
    .collect()
}

/// `\input{rows}\hline` (the file holds `a & b \\`), mid-row `a & \input{rows_mid}\hline`, `\cline` and a second file,
/// booktabs' `\toprule`/`\midrule`/`\bottomrule`, a file read by a file, `\InputIfFileExists`, a plain `\halign`'s
/// `\noalign{\hrule}` and longtable: each table its rows only, the rule under the file's row, 0 errors, as pdflatex
/// with LaTeX before 2020-10 sets them (TL 2025: "Misplaced \noalign" and a stray "height" row in each). After a file
/// `\CurrentFile` is the enclosing file's again, a string (`outer_text.tex`, its `_` no subscript), and an
/// `\include`d file's name is a string too (sect11.rs `\include`). Red (42b94c5d609): 10 "\noalign cannot be used
/// here" and a warning, an empty last row and no bottom rule per table, 4 "Script _" errors. Witnesses
/// 0908.0798, 1106.3602, 1710.05930. Repro alignment/input_ending_a_row_then_a_rule.
#[test]
fn input_ending_a_row_leaves_the_rule_at_the_rows_start() {
  let (log, xml) = convert_files_with(
    repro!("input_ending_a_row_then_a_rule.tex"),
    &files(),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let full = vec!["b l r t:a | b r t:b".to_string()];
  assert_eq!(
    rows(&xml, "tabular"),
    vec![
      full.clone(),
      full.clone(),
      vec![
        "l r t:a | r t:b".to_string(),
        "b l r t:c | b r t:d".to_string()
      ],
      vec!["tt:a | tt:b".to_string(), "bb t:c | bb t:d".to_string()],
      full.clone(),
      full.clone(),
      vec!["-:a | -:b".to_string(), "t:c | t:d".to_string()],
      full.clone(),
    ],
    "{xml}"
  );
  // (the `_` of a string in OT1 is the dot accent's slot, as pdflatex prints it: "outer˙text.tex")
  let main = xml_elements(&xml, "p", &[])
    .into_iter()
    .find(|p| p.contains("Main ["))
    .unwrap_or_default();
  assert_eq!(
    main.split_whitespace().collect::<Vec<_>>().join(" "),
    "<p xml:id=\"p8.1\">Main []. In [outer˙text.tex]. middle Still [outer˙text.tex]. Back []. \
     Chapter [chap˙one.tex]. Included [chap˙one.tex].</p>",
    "{xml}"
  );
}

/// Code in `file/rows.tex/after` or `file/after` runs after `\@@input` (latex.ltx:19672-19673), so TL 2025's reading
/// stands and the rule after the file is misplaced: 2 "\noalign cannot be used here" (TL 2025 pdflatex errs in both
/// tables; LaTeX before 2020-10 ran no file hooks), the hook's "[A]"/"[B]" opening a row after the file's. A hook a file
/// adds to itself runs at its end, and a per-file hook on a name with `_` runs, the name a string, as pdflatex prints
/// them. No-regression guard (the brief's edge of D-48: the old reading only where both readings give a clean table);
/// red (42b94c5d609): 3 errors, "s_x.tex". Repro alignment/input_with_an_after_hook_then_a_rule.
#[test]
fn input_with_an_after_hook_keeps_the_misplaced_rule() {
  let (log, xml) = convert_files_with(
    repro!("input_with_an_after_hook_then_a_rule.tex"),
    &files(),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert_eq!(
    log.matches("\\noalign cannot be used here").count(),
    2,
    "{log}"
  );
  assert_eq!(
    rows(&xml, "tabular"),
    vec![
      vec!["l r t:a | r t:b".to_string(), "l r:[A] | -:".to_string()],
      vec!["l r t:c | r t:d".to_string(), "l r:[B] | -:".to_string()],
    ],
    "{xml}"
  );
  let paragraphs: Vec<String> = xml_elements(&xml, "p", &[])
    .iter()
    .map(|p| {
      let text = p[p.find('>').map_or(0, |i| i + 1)..].trim_end_matches("</p>");
      text.split_whitespace().collect::<Vec<_>>().join(" ")
    })
    .filter(|text| text.starts_with("P1 ") || text.starts_with("P2 "))
    .collect();
  // (the `_` of a string in OT1 is the dot accent's slot, as pdflatex prints it: "s˙x.tex")
  assert_eq!(
    paragraphs,
    vec![
      "P1 In [addlate.tex] [LATE] next.",
      "P2 Sub [s˙x.tex] [SX] back."
    ],
    "{xml}"
  );
}

/// A misplaced `\noalign` around an `\input` stays an Error: a file opening with `\hline` (read after `\@ifnextchar`
/// opened the row) and a file ending its row without `\\` err as in pdflatex with LaTeX before 2020-10 (one "Misplaced
/// \noalign" per table). Red (42b94c5d609): 3 errors, the `\hline` after the leading file's row misplaced too, TL
/// 2025's count. Repro alignment/misplaced_noalign_around_an_input.
#[test]
fn misplaced_noalign_around_an_input_still_errs() {
  let (log, _xml) = convert_files_with(
    repro!("misplaced_noalign_around_an_input.tex"),
    &files(),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert_eq!(
    log.matches("\\noalign cannot be used here").count(),
    2,
    "{log}"
  );
}
