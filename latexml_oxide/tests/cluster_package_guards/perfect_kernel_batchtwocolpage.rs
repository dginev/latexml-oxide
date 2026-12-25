//! Red/green guards for batch TWOCOLPAGE (row QA14K3, two-column part; OXIDIZED_DESIGN_DIVERGENCES #1329): the line
//! registers are the page. `\columnwidth`, `\hsize` and `\linewidth` are set as latex.ltx sets them at
//! `\begin{document}` (:9479-9485) and at `\onecolumn`/`\twocolumn` (:20430-20434, :20456-20460); the `\twocolumn[…]`
//! header and the title block are at `\textwidth` (:20473-20474). A two-column class binding's declared page is its
//! `\textwidth` and `\columnsep` (`declare_panel_page`). Every value below is pdflatex's (TL 2025, `-no-shell-escape`),
//! read from the repro's `\W{site}` probes, `[site=linewidth/columnwidth/textwidth]`.
use latexml::util::test::{assert_element, convert_with, xml_elements};

use super::perfect_kernel_batch46::{error_count, skip_without_mwe, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// Every `[site=…]` probe of a converted repro, in document order.
pub(super) fn sites(xml: &str) -> Vec<String> {
  let mut found = Vec::new();
  let mut rest = xml;
  while let Some(at) = rest.find('[') {
    rest = &rest[at + 1..];
    if let Some(end) = rest.find(']') {
      let probe = &rest[..end];
      if probe.contains('=') && probe.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
        found.push(probe.to_string());
      }
    }
  }
  found
}

/// The `Info:page:twocolumn` lines of a log.
pub(super) fn undeclared_page_notes(log: &str) -> usize {
  log
    .lines()
    .filter(|l| l.starts_with("Info:page:twocolumn"))
    .count()
}

/// A probe line: `site=line/column/text`, each in points as `\the` prints it.
pub(super) fn row(site: &str, line: &str, column: &str, text: &str) -> String {
  format!("{site}={line}pt/{column}pt/{text}pt")
}

/// The matrix repro's sites for a class page of `text` in two columns of `column` (`half` = half the column, a
/// `0.5\linewidth` minipage and a `p{0.5\columnwidth}` cell), the title block at `title`.
fn page_sites(title: [&str; 3], text: &str, column: &str, half: &str) -> Vec<String> {
  vec![
    row("title", title[0], title[1], title[2]),
    row("head", text, column, text),
    row("body", column, column, text),
    "flag=two".to_string(),
    row("fig", column, column, text),
    row("mp", half, half, half),
    row("figs", text, column, text),
    row("pcell", half, column, text),
    row("one", text, text, text),
    row("onefig", text, text, text),
  ]
}

/// The class × site matrix: every two-column class's page at the body, a `figure`, a `figure*`, a minipage in a figure,
/// a `p` cell, the `\twocolumn[…]` header, the title and after `\onecolumn`, against pdflatex. Bound classes declare
/// their page (article, book, IEEEtran, elsarticle `5p`, amsart, mnras); raw-loaded ones (scrartcl, memoir) and a page
/// a style sets over article (cvpr.sty's 6.875in, 0.3125in apart) are halved by latex.ltx's rule. mnras's `\if@twocolumn`
/// is true, as mnras.cls:46 sets it. One divergence is kept: book's title page (`\onecolumn` in `{titlepage}`) leaves
/// `\columnwidth` the column (pdflatex 469/469/469). A `\rule{\linewidth}` is the column. Repro
/// class-bindings/twocolumn_register_matrix.
#[test]
fn every_two_column_class_sets_its_line_registers_to_its_page() {
  let tex = repro!("class-bindings/twocolumn_register_matrix.tex");
  let article = r"\documentclass[twocolumn]{article}";
  let rawpage = format!(
    "{article}\n\\setlength{{\\textwidth}}{{6.875in}}\\setlength{{\\columnsep}}{{0.3125in}}"
  );
  let cases: [(&str, String, Vec<String>, &str, usize); 9] = [
    (
      "article",
      article.to_string(),
      page_sites(["469.0", "229.5", "469.0"], "469.0", "229.5", "114.75"),
      "229.5pt",
      0,
    ),
    (
      "book",
      r"\documentclass[twocolumn]{book}".to_string(),
      page_sites(["469.0", "229.5", "469.0"], "469.0", "229.5", "114.75"),
      "229.5pt",
      0,
    ),
    (
      "IEEEtran",
      r"\documentclass[journal]{IEEEtran}".to_string(),
      page_sites(["516.0", "252.0", "516.0"], "516.0", "252.0", "126.0"),
      "252.0pt",
      0,
    ),
    (
      "elsarticle",
      r"\documentclass[5p]{elsarticle}".to_string(),
      page_sites(["522.0", "252.0", "522.0"], "522.0", "252.0", "126.0"),
      "252.0pt",
      0,
    ),
    (
      "amsart",
      r"\documentclass[twocolumn]{amsart}".to_string(),
      page_sites(["360.0", "175.0", "360.0"], "360.0", "175.0", "87.5"),
      "175.0pt",
      0,
    ),
    (
      "cvpr-style page",
      rawpage,
      page_sites(
        ["496.85625", "237.13594", "496.85625"],
        "496.85625",
        "237.13594",
        "118.56796",
      ),
      "237.1pt",
      0,
    ),
    (
      "scrartcl",
      r"\documentclass[twocolumn]{scrartcl}".to_string(),
      page_sites(
        ["418.25555", "204.12778", "418.25555"],
        "418.25555",
        "204.12778",
        "102.06389",
      ),
      "204.1pt",
      0,
    ),
    // (memoir's one Warning is its `\@iffirstamp` "misdefined" conditional, raised on the base too)
    (
      "memoir",
      r"\documentclass[twocolumn]{memoir}".to_string(),
      page_sites(["469.0", "229.5", "469.0"], "469.0", "229.5", "114.75"),
      "229.5pt",
      1,
    ),
    (
      "mnras",
      r"\documentclass{mnras}".to_string(),
      page_sites(["508.0", "244.0", "508.0"], "508.0", "244.0", "122.0"),
      "244.0pt",
      0,
    ),
  ];
  for (name, class_line, expected, rule, warnings) in cases {
    let (log, xml) = convert_with(&tex.replacen(article, &class_line, 1), Some(PRELOAD));
    assert_eq!(
      (
        error_count(&log),
        warning_count(&log),
        undeclared_page_notes(&log)
      ),
      (0, warnings, 0),
      "{name}: {log}"
    );
    assert_eq!(sites(&xml), expected, "{name}");
    // (the block rule has no id: the one 1pt rule, whole)
    assert_eq!(
      xml_elements(&xml, "rule", &["height=\"1.0pt\""]),
      vec![format!("<rule height=\"1.0pt\" width=\"{rule}\"/>")],
      "{name}"
    );
  }
}

/// `\resizebox{\columnwidth}{!}` scales to the column (229.5pt of a 100pt rule, 2.295), not the kernel's 345pt (3.45).
/// Repro class-bindings/twocolumn_register_matrix.
#[test]
fn a_resizebox_to_the_column_is_the_column_wide() {
  let (log, xml) = convert_with(
    repro!("class-bindings/twocolumn_register_matrix.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "inline-block",
    &["xml:id=\"p4.1\""],
    "<inline-block depth=\"0.0pt\" height=\"23.0pt\" width=\"229.5pt\" xscale=\"2.295\" xtranslate=\"64.8pt\" \
     yscale=\"2.295\" ytranslate=\"-6.5pt\" xml:id=\"p4.1\"><rule height=\"10.0pt\" width=\"100.0pt\"/></inline-block>",
  );
}

/// `\twocolumn` in a one-column article halves its 345pt less article.cls:627's 10pt separation (167.5pt), the header
/// at the text width; `\onecolumn` puts the text width back. Repro class-bindings/twocolumn_in_a_one_column_article.
#[test]
fn twocolumn_in_a_one_column_article_halves_its_text_width() {
  let (log, xml) = convert_with(
    repro!("class-bindings/twocolumn_in_a_one_column_article.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(sites(&xml), vec![
    row("body", "345.0", "345.0", "345.0"),
    row("head", "345.0", "167.5", "345.0"),
    row("two", "167.5", "167.5", "345.0"),
    row("fig", "167.5", "167.5", "345.0"),
    row("one", "345.0", "345.0", "345.0"),
  ]);
}

/// A two-column bound class that declares no page keeps the 345pt text width as its line (cas-dc's: pdflatex
/// 494.50888pt in two of 238.25444pt), and says so once. quantumarticle, the repro's class until GEOMRAW, passes its
/// geometry's page;
/// extarticle, the repro's class until TXWD, declares its page (`perfect_kernel_batchtxwd`). Repro
/// class-bindings/twocolumn_undeclared_class_keeps_its_width.
#[test]
fn an_undeclared_two_column_class_keeps_its_width_and_says_so() {
  let (log, xml) = convert_with(
    repro!("class-bindings/twocolumn_undeclared_class_keeps_its_width.tex"),
    Some(PRELOAD),
  );
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      undeclared_page_notes(&log)
    ),
    (0, 0, 1),
    "{log}"
  );
  assert!(log.contains(
    "Info:page:twocolumn the two-column class cas-dc declares no page: the line registers keep its 345pt text \
     width"
  ));
  assert_eq!(sites(&xml), vec![row("body", "345.0", "345.0", "345.0")]);
}

/// The TXWD reds: the standard classes' and elsarticle's two-column `\textwidth`, and IEEEtran's journal page, are
/// pdflatex's, and a `0.5\textwidth` graphic is 258pt wide on IEEEtran's 516pt page. Repros
/// class-bindings/{standard_class_twocolumn,elsarticle_twocolumn,ieeetran}_textwidth_red.
#[test]
fn two_column_class_text_widths_are_the_class_pages() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let standard = convert_with(
    repro!("class-bindings/standard_class_twocolumn_textwidth_red.tex"),
    Some(PRELOAD),
  );
  let elsarticle = convert_with(
    repro!("class-bindings/elsarticle_twocolumn_textwidth_red.tex"),
    Some(PRELOAD),
  );
  let ieeetran = convert_with(
    repro!("class-bindings/ieeetran_textwidth_red.tex"),
    Some(PRELOAD),
  );
  for (log, _) in [&standard, &elsarticle, &ieeetran] {
    assert_eq!((error_count(log), warning_count(log)), (0, 0), "{log}");
  }
  let para = |xml: &str, text: &str| {
    assert_element(
      xml,
      "p",
      &["xml:id=\"p1.1\""],
      &format!("<p xml:id=\"p1.1\">{text}</p>"),
    );
  };
  para(&standard.1, "TEXTWIDTH = 469.0pt, COLUMNWIDTH = 229.5pt");
  para(&elsarticle.1, "TEXTWIDTH = 522.0pt, PTSIZE = 2");
  para(&ieeetran.1, "Text: 516.0pt/252.0pt/252.0pt.");
  // (the tree's mwe directory, as `perfect_kernel_batch64qa` normalizes it)
  let texmf = regex::Regex::new(r#"candidates="[^"]*/(example-image\.pdf)""#).unwrap();
  assert_element(
    &texmf.replace_all(&ieeetran.1, r#"candidates="TEXMF/$1""#),
    "graphics",
    &["xml:id=\"S0.F1.g1\""],
    "<graphics candidates=\"TEXMF/example-image.pdf\" class=\"ltx_centering\" graphic=\"example-image\" options=\"height=142.26378pt,width=258.0pt\" \
     panelwidth=\"1.024\" xml:id=\"S0.F1.g1\"/>",
  );
}

/// A clean conversion's `[site=…]` probes (0 errors, 0 warnings).
pub(super) fn clean_sites(tex: &str) -> Vec<String> {
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  sites(&xml)
}

/// cuted's `{strip}` is set at the text width, `\columnwidth` left the column (cuted.sty:219-220 `\hsize\textwidth
/// \@parboxrestore`): a minipage and a list in it are against 469pt; in one column it is the 345pt text. Red (TWOCOLPAGE
/// r1: the column, 229.5pt). Repro class-bindings/strip_is_set_at_the_text_width.
#[test]
fn a_strip_is_set_at_the_text_width() {
  let tex = repro!("class-bindings/strip_is_set_at_the_text_width.tex");
  assert_eq!(clean_sites(tex), vec![
    row("body", "229.5", "229.5", "469.0"),
    row("strip", "469.0", "229.5", "469.0"),
    row("mp", "234.5", "234.5", "234.5"),
    row("item", "448.99997", "229.5", "469.0"),
    row("after", "229.5", "229.5", "469.0"),
    row("strip2", "469.0", "229.5", "469.0"),
  ]);
  let one = tex.replacen(
    r"\documentclass[twocolumn]{article}",
    r"\documentclass{article}",
    1,
  );
  assert_eq!(clean_sites(&one), vec![
    row("body", "345.0", "345.0", "345.0"),
    row("strip", "345.0", "345.0", "345.0"),
    row("mp", "172.5", "172.5", "172.5"),
    row("item", "319.99997", "345.0", "345.0"),
    row("after", "345.0", "345.0", "345.0"),
    row("strip2", "345.0", "345.0", "345.0"),
  ]);
}

/// widetext.sty's `{widetext}` and its `{strip}` are set at the text width, as cuted's strip. Red (TWOCOLPAGE r1: the
/// column). Repro class-bindings/widetext_is_set_at_the_text_width.
#[test]
fn widetext_sty_is_set_at_the_text_width() {
  assert_eq!(
    clean_sites(repro!(
      "class-bindings/widetext_is_set_at_the_text_width.tex"
    )),
    vec![
      row("body", "229.5", "229.5", "469.0"),
      row("widetext", "469.0", "229.5", "469.0"),
      row("strip", "469.0", "229.5", "469.0"),
    ]
  );
}

/// `\onecolumn` and `\twocolumn` in an `\AtBeginDocument` hook set the line registers (the hooks run after
/// `\begin{document}` set them, latex.ltx:9479-9485): a `[twocolumn]` article turned one-column is 469pt wide, a
/// one-column article turned two-column 167.5pt. Red (TWOCOLPAGE r1: 229.5pt on the one-column page; 345pt).
/// Repro class-bindings/twocolumn_in_a_begin_document_hook.
#[test]
fn a_begin_document_hook_sets_the_column_registers() {
  let tex = repro!("class-bindings/twocolumn_in_a_begin_document_hook.tex");
  assert_eq!(clean_sites(tex), vec![
    row("body", "469.0", "469.0", "469.0"),
    row("figs", "469.0", "469.0", "469.0"),
  ]);
  let two = tex
    .replacen(
      r"\documentclass[twocolumn]{article}",
      r"\documentclass{article}",
      1,
    )
    .replacen(
      r"\AtBeginDocument{\onecolumn}",
      r"\AtBeginDocument{\twocolumn}",
      1,
    );
  assert_eq!(clean_sites(&two), vec![
    row("body", "167.5", "167.5", "345.0"),
    row("figs", "345.0", "167.5", "345.0"),
  ]);
}

/// REVTeX's abstract is set across the page in its title block (revtex4-2.cls:2551-2553 `\columnwidth\textwidth
/// \hsize\columnwidth`), the body in the 246pt column. Red (TWOCOLPAGE r1: the abstract at 246pt). Repro
/// class-bindings/revtex_abstract_is_set_at_the_text_width.
#[test]
fn a_revtex_abstract_is_set_at_the_text_width() {
  assert_eq!(
    clean_sites(repro!(
      "class-bindings/revtex_abstract_is_set_at_the_text_width.tex"
    )),
    vec![
      row("abstract", "510.0", "510.0", "510.0"),
      row("body", "246.0", "246.0", "510.0"),
    ]
  );
}

/// acmart's teasers are set as `\maketitle` prints them, before the page turns two-column (acmart.cls:2238
/// `\hsize=\textwidth`): 506.295pt in sigconf, the body in the 241.14749pt column. Red (TWOCOLPAGE r1: the teaser at
/// the column). Repro class-bindings/acmart_teaser_is_set_at_the_text_width.
#[test]
fn an_acmart_teaser_is_set_at_the_text_width() {
  assert_eq!(
    clean_sites(repro!(
      "class-bindings/acmart_teaser_is_set_at_the_text_width.tex"
    )),
    vec![
      row("teaser", "506.295", "506.295", "506.295"),
      row("body", "241.14749", "241.14749", "506.295"),
    ]
  );
}

/// A class built on article keeps article.cls:627's 10pt `\columnsep`: extarticle at a 7in `\textwidth` is two columns
/// of 247.94499pt (pdflatex; a raw `\LoadClass[twocolumn]{article}` class gives the same). Red (TWOCOLPAGE r1:
/// 252.94499pt, `\columnsep` 0). Repro class-bindings/twocolumn_columnsep_of_a_class_over_article.
#[test]
fn a_class_over_article_keeps_its_column_separation() {
  assert_eq!(
    clean_sites(repro!(
      "class-bindings/twocolumn_columnsep_of_a_class_over_article.tex"
    )),
    vec![row("body", "247.94499", "247.94499", "505.89")]
  );
}
