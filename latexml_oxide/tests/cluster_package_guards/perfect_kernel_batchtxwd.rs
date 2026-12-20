//! Red/green guards for batch TXWD (row TXWD; OXIDIZED_DESIGN_DIVERGENCES #1329): a class's declared page is its
//! `\textwidth` in one column too (`declare_panel_page`), so the line registers are the class's page wherever they are
//! read; AMS, REVTeX's type sizes, AASTeX 7.0.1 and extsizes declare theirs. Every value is pdflatex's (TL 2025,
//! `-no-shell-escape`), read from the repro's `\W{site}` probes, `[site=linewidth/columnwidth/textwidth]`.
use latexml::util::test::{assert_element, convert_files_with, convert_with};

use super::{
  perfect_kernel_batch46::{error_count, skip_without_mwe, warning_count},
  perfect_kernel_batchtwocolpage::{clean_sites, row, sites, undeclared_page_notes},
};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// `tex` with its `\documentclass` line replaced by `class_line`.
fn with_class(tex: &str, class_line: &str) -> String {
  let start = tex.find("\\documentclass").unwrap();
  let end = start + tex[start..].find('\n').unwrap();
  format!("{}{}{}", &tex[..start], class_line, &tex[end..])
}

/// The one-column matrix's sites for a page of `text` with a two-column column of `column` (`half` = half the text).
fn one_column_sites(text: &str, half: &str, column: &str) -> Vec<String> {
  vec![
    row("body", text, text, text),
    row("fig", text, text, text),
    row("figs", text, text, text),
    row("mp", half, half, half),
    row("pcell", half, text, text),
    row("fn", text, text, text),
    row("mc", column, column, text),
    row("two", column, column, text),
    row("one", text, text, text),
  ]
}

/// A one-column declared page is the registers: IEEEtran `onecolumn` sets 516pt at every site — a figure, a `figure*`,
/// a `0.5\linewidth` minipage and `p` cell, a footnote, `{multicols}` and a body `\twocolumn` halve it less the class's
/// 12pt — and a `.5\linewidth` graphic is 258pt; mnras `onecolumn` 508pt, amsart and amsbook 360pt (amsbook's page was
/// book's 345pt, amsart's the kernel's). Red (MAIN1399: 345pt everywhere, the graphic 172.5pt). Repro
/// class-bindings/one_column_declared_page_is_the_registers.
#[test]
fn a_one_column_declared_page_is_the_registers() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let tex = repro!("class-bindings/one_column_declared_page_is_the_registers.tex");
  let cases = [
    (
      r"\documentclass[onecolumn]{IEEEtran}",
      one_column_sites("516.0", "258.0", "252.0"),
      "258.0",
    ),
    (
      r"\documentclass[onecolumn]{mnras}",
      one_column_sites("508.0", "254.0", "244.0"),
      "254.0",
    ),
    (
      r"\documentclass{amsart}",
      one_column_sites("360.0", "180.0", "175.0"),
      "180.0",
    ),
    (
      r"\documentclass{amsbook}",
      one_column_sites("360.0", "180.0", "175.0"),
      "180.0",
    ),
  ];
  // (the tree's mwe directory, as `perfect_kernel_batch64qa` normalizes it)
  let texmf = regex::Regex::new(r#"candidates="[^"]*/(example-image\.pdf)""#).unwrap();
  for (class_line, expected, graphic) in cases {
    let (log, xml) = convert_with(&with_class(tex, class_line), Some(PRELOAD));
    assert_eq!(
      (
        error_count(&log),
        warning_count(&log),
        undeclared_page_notes(&log)
      ),
      (0, 0, 0),
      "{class_line}: {log}"
    );
    assert_eq!(sites(&xml), expected, "{class_line}");
    assert_element(
      &texmf.replace_all(&xml, r#"candidates="TEXMF/$1""#),
      "graphics",
      &["xml:id=\"g1\""],
      &format!(
        "<graphics candidates=\"TEXMF/example-image.pdf\" graphic=\"example-image\" \
         options=\"width={graphic}pt,keepaspectratio=true\" xml:id=\"g1\"/>"
      ),
    );
  }
}

/// REVTeX's type size sets its page (`revtex4_page`): 468pt at 11pt and 12pt (`preprint` and `aip` are 12pt), 510pt at
/// 10pt; revtex4-1 and revtex4-2 read the options as given, revtex4 in their declaration order; in two columns 229pt.
/// Red (MAIN1399: `[12pt]` 390pt, article's size file; `preprint` and `aip` 345pt). Repro
/// class-bindings/revtex_size_option_textwidth_red.
#[test]
fn a_revtex_page_follows_its_type_size() {
  let tex = repro!("class-bindings/revtex_size_option_textwidth_red.tex");
  let cases = [
    (r"\documentclass[12pt]{revtex4-2}", "468.0pt"),
    (r"\documentclass[preprint]{revtex4-2}", "468.0pt"),
    (r"\documentclass[aip]{revtex4-2}", "468.0pt"),
    (r"\documentclass[aip]{revtex4-1}", "468.0pt"),
    (r"\documentclass[preprint,10pt]{revtex4-1}", "510.0pt"),
    (r"\documentclass[10pt,preprint]{revtex4}", "510.0pt"),
    (r"\documentclass[12pt,10pt]{revtex4}", "468.0pt"),
    (r"\documentclass[twocolumn,12pt]{revtex4-2}", "468.0pt"),
  ];
  for (class_line, width) in cases {
    let (log, xml) = convert_with(&with_class(tex, class_line), Some(PRELOAD));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{class_line}: {log}"
    );
    assert_element(
      &xml,
      "p",
      &["xml:id=\"p1.1\""],
      &format!("<p xml:id=\"p1.1\">TEXTWIDTH = {width}</p>"),
    );
  }
  // (the column of a 12pt two-column page: aps12pt4-2.rtx:120's 10pt apart)
  let twelve = with_class(tex, r"\documentclass[twocolumn,12pt]{revtex4-2}").replace(
    "TEXTWIDTH = \\the\\textwidth",
    "[body=\\the\\linewidth/\\the\\columnwidth/\\the\\textwidth]",
  );
  assert_eq!(clean_sites(&twelve), vec![row(
    "body", "229.0", "229.0", "468.0"
  )]);
}

/// AASTeX 7.0.1 declares its page: 513.117pt, two columns of 242.267pt after `\twocolumngrid`; `modern` 433.62pt in two
/// of 202.518pt. Red (MAIN1399: 345pt, the AASTeX binding withdrew REVTeX's page). Repro
/// class-bindings/aastex701_page_is_the_registers.
#[test]
fn an_aastex701_page_is_the_registers() {
  let tex = repro!("class-bindings/aastex701_page_is_the_registers.tex");
  assert_eq!(clean_sites(tex), vec![
    row("body", "513.11743", "513.11743", "513.11743"),
    row("grid", "242.26653", "242.26653", "513.11743"),
  ]);
  assert_eq!(
    clean_sites(&with_class(tex, r"\documentclass[modern]{aastex701}")),
    vec![
      row("body", "433.62", "433.62", "433.62"),
      row("grid", "202.5178", "202.5178", "433.62"),
    ]
  );
}

/// AASTeX 6.x declares aastex701's page by its own options (aastex631.cls:164-181, :594-595, :6275, :6886): `[modern]`
/// 433.62pt in one column; `[modern,twocolumn]` 433.62pt in two of 202.518pt; `[preprint2]` 513.117pt in two of
/// 242.267pt; aastex61's `[twocolumn,modern]` two columns too (`twocolumn` declared after `modern`), and aastex6's
/// `[twocolumn,onecolumn]` one (its `onecolumn` clears the flag, aastex6.cls:145). pdflatex on the papers' own class
/// files gives these after the first `\section`; the column is set from the class on (as aastex701), so the body
/// reads it too. Red (TXWD r1: 513.117pt one column for every option). Repro
/// class-bindings/aastex6x_page_follows_its_options.
#[test]
fn an_aastex6x_page_follows_its_options() {
  let tex = repro!("class-bindings/aastex6x_page_follows_its_options.tex");
  let one = |text: &str| vec![row("body", text, text, text), row("sec", text, text, text)];
  let two = |column: &str, text: &str| {
    vec![
      row("body", column, column, text),
      row("sec", column, column, text),
    ]
  };
  let cases = [
    (r"\documentclass[modern]{aastex631}", one("433.62")),
    (
      r"\documentclass[modern,twocolumn]{aastex631}",
      two("202.5178", "433.62"),
    ),
    (
      r"\documentclass[preprint2]{aastex631}",
      two("242.26653", "513.11743"),
    ),
    (
      r"\documentclass[twocolumn,modern]{aastex61}",
      two("202.5178", "433.62"),
    ),
    (
      r"\documentclass[twocolumn,onecolumn]{aastex6}",
      one("513.11743"),
    ),
  ];
  for (class_line, expected) in cases {
    assert_eq!(
      clean_sites(&with_class(tex, class_line)),
      expected,
      "{class_line}"
    );
  }
}

/// An extsizes class sets its size file's page (`declare_extsizes_page`): extarticle `12pt` 390pt, `17pt` the paper's
/// 469pt, `[twocolumn,12pt]` 469pt in two of 229.5pt (no `Info:page:twocolumn` line now); extreport `14pt` 430pt,
/// extbook `[a4paper,twocolumn]` 452pt in two of 221pt. Red (MAIN1399: 345pt at every size, two-column undeclared).
/// Repro class-bindings/extsizes_class_page_is_its_size_files.
#[test]
fn an_extsizes_class_page_is_its_size_files() {
  let tex = repro!("class-bindings/extsizes_class_page_is_its_size_files.tex");
  let cases = [
    (
      r"\documentclass[12pt]{extarticle}",
      row("body", "390.0", "390.0", "390.0"),
    ),
    (
      r"\documentclass[17pt]{extarticle}",
      row("body", "469.0", "469.0", "469.0"),
    ),
    (
      r"\documentclass[twocolumn,12pt]{extarticle}",
      row("body", "229.5", "229.5", "469.0"),
    ),
    (
      r"\documentclass[14pt]{extreport}",
      row("body", "430.0", "430.0", "430.0"),
    ),
    (
      r"\documentclass[a4paper,twocolumn]{extbook}",
      row("body", "221.0", "221.0", "452.0"),
    ),
  ];
  for (class_line, expected) in cases {
    let (log, xml) = convert_with(&with_class(tex, class_line), Some(PRELOAD));
    assert_eq!(
      (
        error_count(&log),
        warning_count(&log),
        undeclared_page_notes(&log)
      ),
      (0, 0, 0),
      "{class_line}: {log}"
    );
    assert_eq!(sites(&xml), vec![expected], "{class_line}");
  }
}

/// No-regression guard (the brief's negatives): a class that declares no page keeps its own (article at 10/11/12pt,
/// llncs's 347.12354pt, an article under `geometry`), and two-column declared pages keep TWOCOLPAGE's (IEEEtran 516pt
/// in two of 252pt, revtex4-2 `reprint` 510pt in two of 246pt). pdflatex gives every value but the geometry row's
/// 469.75502pt, where the one-column flow keeps the class's page (OXIDIZED_DESIGN_DIVERGENCES #99).
#[test]
fn pages_without_a_one_column_declaration_keep_their_widths() {
  let tex = repro!("class-bindings/extsizes_class_page_is_its_size_files.tex");
  let cases = [
    (
      r"\documentclass{article}",
      row("body", "345.0", "345.0", "345.0"),
    ),
    (
      r"\documentclass[11pt]{article}",
      row("body", "360.0", "360.0", "360.0"),
    ),
    (
      r"\documentclass[12pt]{article}",
      row("body", "390.0", "390.0", "390.0"),
    ),
    (
      r"\documentclass{llncs}",
      row("body", "347.12354", "347.12354", "347.12354"),
    ),
    (
      "\\documentclass{article}\n\\usepackage[margin=1in]{geometry}",
      row("body", "345.0", "345.0", "345.0"),
    ),
    (
      r"\documentclass{IEEEtran}",
      row("body", "252.0", "252.0", "516.0"),
    ),
    (
      r"\documentclass[reprint]{revtex4-2}",
      row("body", "246.0", "246.0", "510.0"),
    ),
  ];
  for (class_line, expected) in cases {
    assert_eq!(
      clean_sites(&with_class(tex, class_line)),
      vec![expected],
      "{class_line}"
    );
  }
}

/// A 6+ AASTeX class a paper ships as `aastex.cls` declares its page by the class it declares itself: `aastex63`
/// `[twocolumn]` two columns of 242.267pt in 513.117pt (2103.01741), `aastex62` `[modern]` 433.62pt one column
/// (2010.06977), `aastex` (aastex6.cls:85) the aastex6 list, so `[twocolumn,onecolumn]` one column of 513.117pt. pdflatex
/// on the papers' full copies. Red (62432f501aa: 345pt everywhere, the page withdrawn). Repro
/// class-bindings/aastex_shipped_6x.
#[test]
fn a_shipped_aastex6x_page_follows_its_declared_class() {
  let tex = repro!("class-bindings/aastex_shipped_6x/aastex_shipped_6x.tex");
  let class = repro!("class-bindings/aastex_shipped_6x/aastex.cls");
  let cases = [
    (
      "aastex63",
      r"\documentclass[twocolumn]{aastex}",
      ("242.26653", "513.11743"),
    ),
    (
      "aastex62",
      r"\documentclass[modern]{aastex}",
      ("433.62", "433.62"),
    ),
    (
      "aastex",
      r"\documentclass[twocolumn,onecolumn]{aastex}",
      ("513.11743", "513.11743"),
    ),
  ];
  for (declared, class_line, (column, text)) in cases {
    let copy = class.replace(
      r"\ProvidesClass{aastex63}",
      &format!(r"\ProvidesClass{{{declared}}}"),
    );
    let (log, xml) = convert_files_with(
      &with_class(tex, class_line),
      &[("aastex.cls", &copy)],
      Some(PRELOAD),
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{declared} {class_line}: {log}"
    );
    assert_eq!(
      sites(&xml),
      vec![
        row("body", column, column, text),
        row("sec", column, column, text)
      ],
      "{declared} {class_line}"
    );
  }
}

/// `referee` sets the page one column and narrower: mnras 468pt (mnras.cls:83-86, :616-617), two 224pt columns where a
/// `twocolumn` is given with it (geometry reads it, :117); mnras `landscape` 682pt in two of 331pt; aa 392.648pt, where a
/// v8+ aa.cls (or none) with a last `twocolumn` is two columns of 190.633pt (v8.3 :160-180, :193) and a v7 one stays one
/// column (v7.0 :1334-1338). Red (62432f501aa: mnras 508pt in two of 244pt, aa 523.531pt in two of 256.075pt; e96d238feae:
/// aa `[referee,twocolumn]` one column of 392.648pt). Repro class-bindings/referee_page_is_one_column.
#[test]
fn a_referee_page_is_one_column() {
  let tex = repro!("class-bindings/referee_page_is_one_column.tex");
  let cases = [
    (r"\documentclass[referee]{mnras}", ("468.0", "468.0")),
    (
      r"\documentclass[twocolumn,referee]{mnras}",
      ("224.0", "468.0"),
    ),
    (r"\documentclass[landscape]{mnras}", ("331.0", "682.0")),
    (r"\documentclass[referee]{aa}", ("392.64803", "392.64803")),
    (
      r"\documentclass[referee,twocolumn]{aa}",
      ("190.63347", "392.64803"),
    ),
  ];
  for (class_line, (column, text)) in cases {
    assert_eq!(
      clean_sites(&with_class(tex, class_line)),
      vec![
        row("body", column, column, text),
        row("sec", column, column, text)
      ],
      "{class_line}"
    );
  }
  // A shipped aa.cls decides by its version: v8+ names the flag `\ifaa@referee`, v5-v7 `\if@referee` (abridged
  // copies; pdflatex on 1201.4282's v7.0, 1510.07016's v8.3 and 2609.02726's v9.4).
  let copy = |flag: &str| {
    format!(
      "\\NeedsTeXFormat{{LaTeX2e}}\n\\ProvidesClass{{aa}}\n\\newif\\if{flag}\n\\DeclareOption{{referee}}{{\\{flag}true}}\n\
       \\DeclareOption{{twocolumn}}{{}}\n\\DeclareOption{{onecolumn}}{{}}\n\\ProcessOptions\n\\LoadClass{{article}}\n"
    )
  };
  for (flag, class_line, (column, text)) in [
    (
      "@referee",
      r"\documentclass[referee,twocolumn]{aa}",
      ("392.64803", "392.64803"),
    ),
    (
      "aa@referee",
      r"\documentclass[twocolumn,referee]{aa}",
      ("190.63347", "392.64803"),
    ),
  ] {
    let (log, xml) = convert_files_with(
      &with_class(tex, class_line),
      &[("aa.cls", &copy(flag))],
      Some(PRELOAD),
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{flag} {class_line}: {log}"
    );
    assert_eq!(
      sites(&xml),
      vec![
        row("body", column, column, text),
        row("sec", column, column, text)
      ],
      "{flag} {class_line}"
    );
  }
}

/// AASTeX 5.x passes a `twocolumn` to article after its `onecolumn` (aastex.cls 5.2:115-116, 0908.0069's copy): two
/// columns of 229.877pt (article's 10pt `\columnsep`) in 469.755pt, in either order; `preprint2` keeps its 216.81pt
/// (:2035 `\columnsep{0.5in}`). A shipped 5.x copy (abridged, no `\gridline`); pdflatex on the paper's. Red
/// (e96d238feae: one column of 469.755pt).
#[test]
fn an_aastex5_twocolumn_page_is_two_columns() {
  let tex = repro!("class-bindings/referee_page_is_one_column.tex");
  let copy = "\\NeedsTeXFormat{LaTeX2e}\n\\ProvidesClass{aastex}\n\\DeclareOption{preprint2}{\\@twocolumntrue}\n\
              \\DeclareOption*{\\PassOptionsToClass{\\CurrentOption}{article}}\n\\ProcessOptions\\relax\n\
              \\LoadClass{article}\n";
  for (class_line, column) in [
    (r"\documentclass[onecolumn,twocolumn]{aastex}", "229.87749"),
    (r"\documentclass[twocolumn,preprint2]{aastex}", "216.81"),
  ] {
    let (log, xml) = convert_files_with(
      &with_class(tex, class_line),
      &[("aastex.cls", copy)],
      Some(PRELOAD),
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{class_line}: {log}"
    );
    assert_eq!(
      sites(&xml),
      vec![
        row("body", column, column, "469.75499"),
        row("sec", column, column, "469.75499")
      ],
      "{class_line}"
    );
  }
}
