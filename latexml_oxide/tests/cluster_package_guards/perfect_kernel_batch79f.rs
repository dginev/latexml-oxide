//! Red/green guards for batch 79f (the panel page model; user rulings 2026-10-22/23, FIDELITY_CHARTER §2 "Float
//! panels": a float's rows are set against the class's real line, its sizes fractions of the PDF's running-text column
//! at the float): the two-column classes declare their pages (`declare_panel_page`) — article, report and book under
//! `twocolumn` (their size files' page), acmart's two-column formats, elsarticle's `5p` and two-column `3p`/`preprint`,
//! emulateapj, mn2e and mn, svjour3 `twocolumn`, svjour `epj`, ieeeconf, REVTeX 3, AASTeX 5.x, and iopart's one
//! column; `\onecolumn`/`\twocolumn` set the declared page's column setting; a declared page's separation holds only
//! while `\columnsep` is the binding's; a float held in a minipage is a fraction of the page outside it; and subfig's
//! sub-float is its body's width, the glue the body states counted; a `\parbox` reads the width its source states,
//! outside the box. Each guard converts its repro under
//! `tools/perfect_kernel/repros/captions-floats/` (pdflatex-checked: `\the\columnwidth`/`\the\textwidth` in each
//! float), asserts the diagnostics by count and the floats whole where the markup is the class's own.
//! OXIDIZED_DESIGN_DIVERGENCES #885, #887.
use latexml::util::test::{assert_element, convert_with, xml_element};

use super::perfect_kernel_batch46::{error_count, skip_without_mwe, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// Convert `tex`: 0 errors, 0 warnings.
fn convert_clean(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml
}

/// A float's tags: `Figure n`.
fn figure_tags(n: u32) -> String {
  format!(
    "<tags><tag>Figure {n}</tag><tag role=\"refnum\">{n}</tag><tag role=\"typerefnum\">Figure {n}</tag></tags>"
  )
}

/// Its captions, centred.
fn figure_captions(n: u32, text: &str) -> String {
  format!(
    "<toccaption class=\"ltx_centering\"><tag close=\" \">{n}</tag>{text}</toccaption><caption \
     class=\"ltx_centering\"><tag close=\": \">Figure {n}</tag>{text}</caption>"
  )
}

/// A centred `\rule` panel `width` wide and 1cm high, stating `panelwidth` (a float of rules alone is not sized: today's
/// row widths, rule 8, #1190).
fn rule_panel(width: &str, panelwidth: &str) -> String {
  format!(
    "<rule align=\"center\" class=\"ltx_figure_panel\" height=\"28.5pt\" panelwidth=\"{panelwidth}\" \
     width=\"{width}\"/>"
  )
}

/// A float's opening tag of a gallery of rules: its columns (rules are no sized thing, so no line or fill:
/// OXIDIZED_DESIGN_DIVERGENCES #1190).
fn gallery(id: &str, cols: u32) -> String {
  format!(
    "<figure class=\"ltx_panels_gallery\" inlist=\"lof\" panelcols=\"{cols}\" xml:id=\"{id}\">"
  )
}

/// Each class's page as pdflatex gives it (`\the\columnwidth`, `\the\textwidth` in a float; the class's own file, TL
/// 2025's or the copy papers ship): the class line put in the repro's place, the column and the text width in points,
/// observed through the rows (an absolute width states its float's line only on TeX's page, pdflatex's ratio, batch 2b,
/// OXIDIZED_DESIGN_DIVERGENCES #1190): two panels of half the column plus 3pt break, minus 3pt do not; a `figure*`'s
/// the same against the text. No-regression guard (green on main 31b1d854284, whose rows the page drives since 79f): it
/// replaces the pin of two 100pt panels' `panelwidth`, which 3a's absolute-width rule made vacuous (REV_D4FRACREL S2).
/// Witnesses: review rev79c2 finding 1 (acmart `[sigconf]` 30 papers / 90 floats, article `[twocolumn]` 21 / 84, of
/// popint70a), 2109.08525 (iopart). Repro captions-floats/declared_class_page_rows.
#[test]
fn each_class_declares_its_page() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  const PAGES: &[(&str, f64, f64)] = &[
    (r"\documentclass[twocolumn]{article}", 229.5, 469.0),
    (r"\documentclass[a4paper,twocolumn]{article}", 221.0, 452.0),
    (
      r"\documentclass[12pt,a4paper,twocolumn]{article}",
      221.0,
      452.0,
    ),
    (
      r"\documentclass[landscape,twocolumn]{article}",
      320.0,
      650.0,
    ),
    (r"\documentclass[twocolumn]{report}", 229.5, 469.0),
    (r"\documentclass[twocolumn]{book}", 229.5, 469.0),
    (r"\documentstyle[twocolumn,graphicx]{article}", 200.0, 410.0),
    (r"\documentclass[sigconf]{acmart}", 241.14749, 506.295),
    (r"\documentclass[sigplan]{acmart}", 240.94499, 505.89),
    (r"\documentclass[acmtog]{acmart}", 243.14749, 510.295),
    (r"\documentclass[5p]{elsarticle}", 252.0, 522.0),
    (r"\documentclass[3p,twocolumn]{elsarticle}", 222.0, 468.0),
    (
      r"\documentclass[preprint,twocolumn]{elsarticle}",
      229.5,
      469.0,
    ),
    (r"\documentclass{emulateapj}", 245.26653, 513.11743),
    (
      r"\documentclass[onecolumn]{emulateapj}",
      513.11743,
      513.11743,
    ),
    (r"\documentclass{mn2e}", 240.0, 504.0),
    (r"\documentclass[onecolumn]{mn2e}", 504.0, 504.0),
    (r"\documentclass{mn}", 240.0, 504.0),
    (r"\documentclass[twocolumn]{svjour3}", 238.96417, 495.0),
    (r"\documentclass[epj]{svjour}", 250.30945, 512.0),
    (r"\documentclass{iopart}", 372.0, 372.0),
    (r"\documentclass[12pt]{iopart}", 446.39996, 446.39996),
    (
      r"\documentclass[conference,a4paper]{ieeeconf}",
      245.71811,
      505.89,
    ),
    (r"\documentclass[aps,twocolumn]{revtex}", 246.0, 510.0),
    (
      r"\documentstyle[aps,preprint,twocolumn,graphicx]{revtex}",
      229.0,
      468.0,
    ),
    (r"\documentclass[preprint2]{aastex}", 216.81, 469.75499),
    (r"\documentclass[preprint]{aastex}", 469.75499, 469.75499),
  ];
  let template = repro!("captions-floats/declared_class_page_rows.tex");
  // (the repro's widths are article `[twocolumn]`'s: half its 229.5pt column and 469pt text, plus and minus 3pt)
  let widths = |column: f64, text: f64| {
    [
      column / 2.0 + 3.0,
      column / 2.0 - 3.0,
      text / 2.0 + 3.0,
      text / 2.0 - 3.0,
    ]
    .map(|w| format!("width={w:.3}pt"))
  };
  let ours = widths(229.5, 469.0);
  for (class, column, text) in PAGES {
    // (a 2.09 document loads graphicx as a style option: `\RequirePackage` before `\documentstyle` errs in LaTeX)
    let mut tex = match class.starts_with(r"\documentstyle") {
      true => template.replace("\\RequirePackage{graphicx}\n", ""),
      false => template.to_string(),
    }
    .replace(r"\documentclass[twocolumn]{article}", class);
    // acmart's two-column formats switch to two columns at `\maketitle` (acmart.cls:2464-2486, QA14K3).
    if class.contains("{acmart}") {
      tex = tex.replace("Text.\n", "\\title{T}\\author{A}\\maketitle\nText.\n");
    }
    for (from, to) in ours.iter().zip(widths(*column, *text)) {
      tex = tex.replace(from, &to);
    }
    let xml = convert_clean(&tex);
    // (`S0.F1`, or a class with chapters' `Ch0.F1`; the rows: the panels and breaks in order)
    for (id, line, rows) in [
      (".F1", column, 2),
      (".F2", column, 1),
      (".F3", text, 2),
      (".F4", text, 1),
    ] {
      let figure = xml_element(&xml, "figure", &[&format!("{id}\"")])
        .unwrap_or_else(|| panic!("{class}: no {id}\n{xml}"));
      let start = &figure[..=figure.find('>').unwrap()];
      let cols = 3 - rows;
      assert!(
        start.contains(&format!(" panelcols=\"{cols}\""))
          && figure.matches("<break ").count() == rows - 1,
        "{class} {id}: two panels of half the {line}pt line {} 3pt in {rows} row(s)\n{figure}",
        if rows == 2 { "plus" } else { "minus" }
      );
      // (batch 2b: an absolute width states its line only where the page is TeX's, and then pdflatex's ratio)
      let ratio = format!("{:.3}", line / column);
      let ratio = ratio.trim_end_matches('0').trim_end_matches('.');
      assert!(
        !start.contains(" panelline=") || start.contains(&format!(" panelline=\"{ratio}\"")),
        "{class} {id}: no line or {ratio}\n{figure}"
      );
    }
  }
}

/// article `[twocolumn]` sets its rows against its size file's page (`standard_class_twocolumn_page`): two 120pt
/// panels and 4pt of glue are two rows of the 229.5pt column, two 200pt ones one row of the 469pt text, its `figure*`
/// 2.044 of the column (pdflatex). Red (int75a: one row each, the registers' 345pt line as the column and twice it as
/// the text, `panelline` 2). Repro captions-floats/standard_class_twocolumn_rows.
#[test]
fn a_twocolumn_article_sets_its_rows_against_its_page() {
  let xml = convert_clean(repro!("captions-floats/standard_class_twocolumn_rows.tex"));
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F1\""],
    &format!(
      "{}{}{}<break class=\"ltx_break\"/>{}{}</figure>",
      gallery("S0.F1", 1),
      figure_tags(1),
      rule_panel("120.0pt", "0.523"),
      rule_panel("120.0pt", "0.523"),
      figure_captions(1, "Two 120pt panels in a column.")
    ),
  );
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F2\""],
    &format!(
      "{}{}{}{}{}</figure>",
      gallery("S0.F2", 2),
      figure_tags(2),
      rule_panel("200.0pt", "0.426"),
      rule_panel("200.0pt", "0.426"),
      figure_captions(2, "Two 200pt panels across the page.")
    ),
  );
}

/// `\onecolumn` in a `[twocolumn]` article sets its floats against the text (latex.ltx:20430-20437
/// `\columnwidth\textwidth`): the figure after it is one row of two 120pt panels, 0.256 of the 469pt line, which is
/// the running-text column there (pdflatex). Red (int75a: `panelwidth` 0.348 of the registers' 345pt). Repro
/// captions-floats/onecolumn_in_a_twocolumn_article.
#[test]
fn onecolumn_sets_the_declared_page_in_one_column() {
  let xml = convert_clean(repro!(
    "captions-floats/onecolumn_in_a_twocolumn_article.tex"
  ));
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F1\""],
    &format!(
      "{}{}{}<break class=\"ltx_break\"/>{}{}</figure>",
      gallery("S0.F1", 1),
      figure_tags(1),
      rule_panel("120.0pt", "0.523"),
      rule_panel("120.0pt", "0.523"),
      figure_captions(1, "Two 120pt panels in a column.")
    ),
  );
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F2\""],
    &format!(
      "{}{}{}{}{}</figure>",
      gallery("S0.F2", 2),
      figure_tags(2),
      rule_panel("120.0pt", "0.256"),
      rule_panel("120.0pt", "0.256"),
      figure_captions(2, "Two 120pt panels in one column.")
    ),
  );
}

/// A style that sets its own page over a declared one (2008.06630's 3dv.sty over `[twocolumn]{article}`: `\textwidth
/// 6.875in`, `\columnsep 0.3125in`) sets its separation too: two 117pt panels and 4pt of glue are two rows of its
/// 237.136pt column (pdflatex), not one of 243.4pt, the declared page's 10pt separation. Green before (int75a, no page
/// declared); guards the declared page. Repro captions-floats/a_style_sets_its_own_columns.
#[test]
fn a_style_sets_its_own_column_separation() {
  let xml = convert_clean(repro!("captions-floats/a_style_sets_its_own_columns.tex"));
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F1\""],
    &format!(
      "{}{}{}<break class=\"ltx_break\"/>{}{}</figure>",
      gallery("S0.F1", 1),
      figure_tags(1),
      rule_panel("117.0pt", "0.493"),
      rule_panel("117.0pt", "0.493"),
      figure_captions(1, "Two 117pt panels in a column.")
    ),
  );
}

/// A float held in a `{minipage}{0.5\textwidth}` is set against the minipage's line, half the running-text column
/// outside it: `panelline` 0.5, two `0.45\linewidth` panels 0.45 of it (pdflatex: `\hsize` = `\textwidth` =
/// `\columnwidth` = 172.5pt inside, the page's column 345pt). Red (79c r2: `panelline` 1, the minipage's `\textwidth`
/// taken as the page; review rev79c2 finding 2). Repro captions-floats/panel_line_of_a_float_in_a_minipage.
#[test]
fn a_float_in_a_minipage_is_a_fraction_of_the_page_outside_it() {
  let xml = convert_clean(repro!(
    "captions-floats/panel_line_of_a_float_in_a_minipage.tex"
  ));
  let panel = "<rule align=\"center\" class=\"ltx_figure_panel\" height=\"28.5pt\" panelwidth=\"0.45\" \
               width=\"77.6pt\"/>";
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F1\""],
    &format!(
      "<figure class=\"ltx_minipage ltx_panels_gallery\" inlist=\"lof\" panelcols=\"2\" placement=\"H\" vattach=\"middle\" width=\"172.5pt\" xml:id=\"S0.F1\">{}{panel}{panel}{}</figure>",
      figure_tags(1),
      figure_captions(1, "Two panels in a half-width minipage.")
    ),
  );
}

/// subfig's `\subfloat` is its body's width with the glue the body states (subfig.sty:375-376 measures the body's
/// `\hbox`; :424 `\ignorespaces` leaves no glue between sub-floats): three `\rule{120pt}{1cm}\hspace{-8pt}` bodies,
/// 112pt each, are one row of the 345pt line, each 0.325 of it (pdflatex). Red (int75a: three rows, each sub-float its
/// box, which takes the line; no `panelwidth`). Witness 2008.06630 Figs 1, 7. Repro
/// captions-floats/a_subfig_body_states_its_glue.
#[test]
fn a_subfig_body_states_its_glue() {
  let xml = convert_clean(repro!("captions-floats/a_subfig_body_states_its_glue.tex"));
  let sub = |n: u32, letter: char| {
    format!(
      "<figure align=\"center\" class=\"ltx_figure_panel\" panelwidth=\"0.325\" xml:id=\"S0.F1.sf{n}\"><tags><tag>\
       ({letter})</tag><tag role=\"refnum\">1{letter}</tag></tags><rule height=\"28.5pt\" width=\"120.0pt\"/></figure>"
    )
  };
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F1\""],
    &format!(
      "{}{}{}{}{}{}</figure>",
      gallery("S0.F1", 3),
      figure_tags(1),
      sub(1, 'a'),
      sub(2, 'b'),
      sub(3, 'c'),
      figure_captions(1, "Three sub-floats.")
    ),
  );
}

/// A `\parbox` is set at the width the source states, read where latex.ltx:16252 reads it (`\setlength\@tempdima{#4}`,
/// outside the box): against a two-column page a one-column table's `\parbox{\linewidth}` note is a whole column and
/// `\parbox{0.5\columnwidth}` half of it (pdflatex: 229.5pt and 114.75pt in the letter page's 229.5pt column). Red
/// (int78a: 1.503 and 0.752, the macro handing `\lx@parbox` the value of Perl's 345pt registers, no tokens to read at
/// the declared page). Repro captions-floats/a_parbox_states_its_width_against_the_page.
#[test]
fn a_parbox_states_its_width_against_the_page() {
  let xml = convert_clean(repro!(
    "captions-floats/a_parbox_states_its_width_against_the_page.tex"
  ));
  for (id, panelwidth, width, text) in [
    ("S0.T1", "1", "229.5pt", "A note across the column."),
    ("S0.T2", "0.5", "114.8pt", "Half."),
  ] {
    assert_element(
      &xml,
      "p",
      &[&format!("xml:id=\"{id}.2\"")],
      &format!(
        "<p class=\"ltx_figure_panel ltx_parbox\" panelwidth=\"{panelwidth}\" vattach=\"middle\" width=\"{width}\" \
         xml:id=\"{id}.2\">{text}</p>"
      ),
    );
  }
}

/// AASTeX's `\plotone` is set at 0.85 of the line (aastex701.cls:8178-8183, emulateapj.cls:1040-1045): two plots in an
/// emulateapj figure are two rows of one column, not 2.09 of it (int78b: the binding's `\textwidth`, Perl's, read at
/// emulateapj's declared page). Witnesses 1408.6903 Fig 3, astro-ph0609442
/// Fig 1.
#[test]
fn an_aastex_plot_is_set_at_the_line() {
  let xml = convert_clean(
    "\\documentclass{emulateapj}\n\\begin{document}\n\\begin{figure}\n\\plotone{a.png}\n\\plotone{b.png}\n\
     \\caption{Two plots.}\n\\end{figure}\n\\end{document}\n",
  );
  assert!(
    xml.contains(
      "<figure class=\"ltx_panels_gallery\" inlist=\"lof\" panelcols=\"1\" panelcolumn=\"24.527\" \
       panelfill=\"0.85\" panelline=\"1\" xml:id=\"S0.F1\">"
    ),
    "two rows of one column: {xml}"
  );
  // (the first `\centering` is in force at the second plot, as the macro's body written out by hand)
  for (n, name, class) in [(1, "a.png", ""), (2, "b.png", "ltx_centering ")] {
    assert_element(
      &xml,
      "graphics",
      &[&format!("xml:id=\"S0.F1.g{n}\"")],
      &format!(
        "<graphics class=\"{class}ltx_figure_panel\" graphic=\"{name}\" options=\"width=208.47804pt,keepaspectratio=true\" \
         panelwidth=\"0.85\" xml:id=\"S0.F1.g{n}\"/>"
      ),
    );
  }
}

/// acmart's two-column formats (`sigconf`, `sigplan`, `acmtog`) stay one-column until `\maketitle`
/// (`acmart.cls:2464-2486` `\twocolumn[\box\mktitle@bx]`), while `{abstract}` is printed in the column (`:2331`
/// `\@mkabstract`), `{teaserfigure}` across the page (`:2238`), and `figure*` at `\textwidth` with `\columnwidth`
/// keeping the column. Control: one-column `acmsmall`. Row QA14K3; repro
/// class-bindings/acmart_one_column_until_maketitle.
#[test]
fn acmart_is_one_column_until_maketitle() {
  let template = repro!("class-bindings/acmart_one_column_until_maketitle.tex");
  for (fmt, col, text) in [
    ("sigconf", "241.14749pt", "506.295pt"),
    ("sigplan", "240.94499pt", "505.89pt"),
    ("acmtog", "243.14749pt", "510.295pt"),
    // One-column formats keep amsart's 360pt registers and never switch to two columns at `\maketitle`.
    ("acmsmall", "360.0pt", "360.0pt"),
  ] {
    let tex = template.replace("[sigconf]", &format!("[{fmt}]"));
    let xml = convert_clean(&tex);
    for (label, lw, cw) in [
      ("hook", text, text),
      ("abs", col, col),
      ("teaser", text, text),
      ("before", text, text),
      ("body", col, col),
      ("figs", text, col),
    ] {
      let expected = format!("[{label}={lw}/{cw}/{text}]");
      assert!(
        xml.contains(&expected),
        "acmart[{fmt}] expected {expected} in:\n{xml}"
      );
    }
  }
  // Preamble `\geometry{margin=1in}` settles `\textwidth` (469.75502pt) for `{abstract}` and post-`\maketitle`
  // body alike (222.8775pt column), and `\onecolumn` after `\maketitle` restores 469.75502pt (pdflatex).
  let geo_xml = convert_clean(
    r"\documentclass[sigconf]{acmart}
\geometry{margin=1in}
\newcommand\W[1]{[#1=\the\linewidth/\the\columnwidth/\the\textwidth]}
\begin{document}
\title{T}\author{A}
\begin{abstract}Abstract \W{abs}\end{abstract}
\maketitle
Body \W{body}
\onecolumn
One \W{one}
\end{document}
",
  );
  for expected in [
    "[abs=222.8775pt/222.8775pt/469.75502pt]",
    "[body=222.8775pt/222.8775pt/469.75502pt]",
    "[one=469.75502pt/469.75502pt/469.75502pt]",
  ] {
    assert!(
      geo_xml.contains(expected),
      "acmart[sigconf]+geometry expected {expected} in:\n{geo_xml}"
    );
  }
}
