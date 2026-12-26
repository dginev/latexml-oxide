//! PAGEREGS: a standard class's page registers are its size file's (article.cls:113 `\input{size1\@ptsize.clo}`,
//! `latex_constructs/size_file.rs`). Every expected value is pdflatex's (TL 2025). The other shapes (an extsizes class,
//! a class over article, a copy, a page package) are the `size_file_*` rows of the repro corpus.

use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// 10, 11 and 12pt, one and two columns, two-sided, A4, the three classes, and the size file's 2.09 branches. Red
/// (MAIN1623B): `TH=550.0pt` and 0.0pt for the head, the foot and the side margins in every row.
#[test]
fn a_standard_class_page_is_its_size_files() {
  let registers = [
    ("TH", r"\textheight"),
    ("HS", r"\headsep"),
    ("FS", r"\footskip"),
    ("TM", r"\topmargin"),
    ("OD", r"\oddsidemargin"),
    ("EV", r"\evensidemargin"),
    ("MW", r"\marginparwidth"),
    ("MP", r"\marginparpush"),
    ("PI", r"\parindent"),
  ];
  let show: Vec<String> = registers
    .iter()
    .map(|(key, register)| format!(r"{key}=\the{register}"))
    .collect();
  for (class, want) in [
    (
      r"\documentclass{article}",
      "TH=550.0pt HS=25.0pt FS=30.0pt TM=16.0pt OD=62.0pt EV=62.0pt MW=65.0pt MP=5.0pt PI=15.0pt",
    ),
    (
      r"\documentclass[12pt,a4paper,twocolumn]{article}",
      "TH=592.0pt HS=25.0pt FS=30.0pt TM=20.0pt OD=0.0pt EV=0.0pt MW=4.0pt MP=7.0pt PI=11.74988pt",
    ),
    (
      r"\documentclass[11pt,twoside]{report}",
      "TH=541.40024pt HS=25.0pt FS=30.0pt TM=21.0pt OD=29.0pt EV=80.0pt MW=113.0pt MP=5.0pt PI=17.0pt",
    ),
    (
      r"\documentclass{book}",
      "TH=550.0pt HS=18.06749pt FS=25.29494pt TM=22.0pt OD=35.0pt EV=89.0pt MW=125.0pt MP=5.0pt PI=15.0pt",
    ),
    (
      r"\documentstyle[12pt,twocolumn]{article}",
      "TH=534.0pt HS=25.0pt FS=30.0pt TM=27.0pt OD=30.0pt EV=30.0pt MW=48.0pt MP=7.0pt PI=11.74988pt",
    ),
  ] {
    let source = format!(
      "{class}\n\\begin{{document}}\n{}\n\\end{{document}}\n",
      show.join("\\ ")
    );
    let (log, xml) = convert_with(&source, Some("ar5iv.sty"));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{class}: {log}"
    );
    let text = xml
      .split_once("<p xml:id=\"p1.1\">")
      .and_then(|(_, rest)| rest.split_once("</p>"))
      .map(|(text, _)| text.replace('\u{a0}', " "));
    assert_eq!(text.as_deref(), Some(want), "{class}");
  }
}
