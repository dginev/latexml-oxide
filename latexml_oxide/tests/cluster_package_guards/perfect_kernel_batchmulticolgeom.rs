//! Red/green guards for batch MULTICOLGEOM (row QA14K3 after TWOCOLPAGE, rows GEOMTWOCOLPIC and GEOMRESTORE;
//! OXIDIZED_DESIGN_DIVERGENCES #1329): `{multicols}` sets the column and, in a float, its panels, no more than its
//! columns, share the columns' row; geometry's and fullpage's page is the two-column flow's, `\restoregeometry`
//! restores it; a standard class's `{titlepage}` is one column, an AMS class's keeps two. Every value is pdflatex's (TL
//! 2025, `-no-shell-escape`), read from the repros' `\W{site}` probes, `[site=linewidth/columnwidth/textwidth]`, or its
//! rows.
use latexml::util::test::{assert_element, convert_with};

use super::{
  perfect_kernel_batch46::{error_count, skip_without_mwe, warning_count},
  perfect_kernel_batchtwocolpage::{clean_sites, row, sites},
};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// `{multicols}{n}` sets `\hsize`, `\linewidth` and `\columnwidth` to its column (multicol.sty:286-291): in a two-column
/// article's 229.5pt line two of 109.75pt, nested two of 49.875pt, `{multicols*}` three of 69.83333pt, three 30pt apart
/// of 56.5pt; the heading keeps the line, a footnote is at the text width (`\mult@footnotetext`); the same in a
/// one-column article. Red (MAIN1394: the page's line everywhere). Repro package-bindings/multicols_sets_the_column.
#[test]
fn multicols_sets_the_column() {
  let tex = repro!("package-bindings/multicols_sets_the_column.tex");
  let one_column = tex.replacen(
    r"\documentclass[twocolumn]{article}",
    r"\documentclass{article}",
    1,
  );
  for (name, source, line, column, note, nested, three, sep) in [
    (
      "two-column",
      tex.to_string(),
      "229.5",
      "109.75",
      "469.0",
      "49.875",
      "69.83333",
      "56.5",
    ),
    (
      "one-column",
      one_column,
      "345.0",
      "167.5",
      "345.0",
      "78.75",
      "108.33333",
      "95.0",
    ),
  ] {
    let (log, xml) = convert_with(&source, Some(PRELOAD));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}: {log}"
    );
    let text = note;
    assert_eq!(
      sites(&xml),
      vec![
        row("body", line, line, text),
        row("heading", line, line, text),
        row("two", column, column, text),
        row("note", note, note, text),
        row("nested", nested, nested, text),
        row("three", three, three, text),
        row("sep", sep, sep, text),
        row("after", line, line, text),
      ],
      "{name}"
    );
  }
}

/// In two columns geometry's page is the flow's (geometry.sty:764-765), its column halved less `\columnsep`
/// (latex.ltx:9479-9485; `\newgeometry`'s `\Gm@changelayout`, geometry.sty:1118-1128), and pictures read the flow's
/// registers: a4 at 2cm margins 236.84843pt of 483.69687pt, a figure*'s picture its line 483.69687pt and
/// `\columnwidth` the column; margin=1in 229.8775pt of 469.75502pt, geometry's `columnsep=20pt` (:569) 224.8775pt, a
/// begin-document `\newgeometry{margin=2in}` 157.6075pt of 325.21501pt, `[11pt,twocolumn]` fullpage as margin=1in. Red
/// (MAIN1394: the class's 229.5pt of 469pt in the flow, 483.69687pt all four in the figure*'s picture). Repro
/// package-bindings/geometry_twocolumn_sets_the_column.
#[test]
fn geometry_in_two_columns_sets_the_column() {
  let tex = repro!("package-bindings/geometry_twocolumn_sets_the_column.tex");
  let geometry = r"\usepackage[a4paper,margin=2cm]{geometry}";
  let with = |line: &str| tex.replacen(geometry, line, 1);
  let fullpage = with(r"\usepackage{fullpage}").replacen(
    r"\documentclass[twocolumn]{article}",
    r"\documentclass[11pt,twocolumn]{article}",
    1,
  );
  for (name, source, column, text) in [
    ("a4 2cm", tex.to_string(), "236.84843", "483.69687"),
    (
      "margin=1in",
      with(r"\usepackage[margin=1in]{geometry}"),
      "229.8775",
      "469.75502",
    ),
    (
      "columnsep",
      with(r"\usepackage[margin=1in,columnsep=20pt]{geometry}"),
      "224.8775",
      "469.75502",
    ),
    (
      "newgeometry",
      with(r"\usepackage[margin=1in]{geometry}\AtBeginDocument{\newgeometry{margin=2in}}"),
      "157.6075",
      "325.21501",
    ),
    ("fullpage", fullpage, "229.8775", "469.75502"),
  ] {
    let (log, xml) = convert_with(&source, Some(PRELOAD));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}: {log}"
    );
    assert_eq!(
      sites(&xml),
      vec![
        row("body", column, column, text),
        row("pic", column, column, text),
        row("fig", column, column, text),
        row("figs", text, column, text),
        row("figspic", text, column, text),
        row("one", text, text, text),
        row("onepic", text, text, text),
      ],
      "{name}"
    );
  }
}

/// A standard class's `{titlepage}` on a two-column page is one column, two after it (book.cls:493, :500; article.cls,
/// report.cls alike): 469pt, a `0.5\linewidth` minipage 234.5pt, the column 229.5pt after; a one-column book turned
/// two-column at `\begin{document}` sets its title page at 345pt and its column back at 167.5pt. Red (MAIN1394: the
/// column in the title page, 114.75pt for the minipage). Repro class-bindings/titlepage_in_two_columns_is_one_column.
#[test]
fn a_titlepage_in_two_columns_is_one_column() {
  let tex = repro!("class-bindings/titlepage_in_two_columns_is_one_column.tex");
  let book = r"\documentclass[twocolumn]{book}";
  let turned = tex.replacen(book, r"\documentclass{book}\AtBeginDocument{\twocolumn}", 1);
  for (name, source, text, half, column) in [
    ("book", tex.to_string(), "469.0", "234.5", "229.5"),
    (
      "article",
      tex.replacen(book, r"\documentclass[twocolumn]{article}", 1),
      "469.0",
      "234.5",
      "229.5",
    ),
    (
      "report",
      tex.replacen(book, r"\documentclass[twocolumn]{report}", 1),
      "469.0",
      "234.5",
      "229.5",
    ),
    ("turned", turned, "345.0", "172.5", "167.5"),
  ] {
    assert_eq!(
      clean_sites(&source),
      vec![
        row("title", text, text, text),
        row("mp", half, half, half),
        row("after", column, column, text),
      ],
      "{name}"
    );
  }
}

/// A count below two is two (multicol.sty:146-151, the package's Warning), and so is its column: `{multicols}{1}` in a
/// two-column article's 229.5pt line 109.75pt, in a one-column article's 345pt 167.5pt (pdflatex). Distinct from
/// `multicols_sets_the_column`: the raised count feeds the column. Red (MAIN1394: the page's line).
#[test]
fn multicols_of_one_column_are_two() {
  let tex = repro!("package-bindings/multicols_sets_the_column.tex").replacen(
    r"\end{document}",
    r"\begin{multicols}{1}\W{one}\end{multicols}\end{document}",
    1,
  );
  let one_column = tex.replacen(
    r"\documentclass[twocolumn]{article}",
    r"\documentclass{article}",
    1,
  );
  for (name, source, column, text) in [
    ("two-column", tex, "109.75", "469.0"),
    ("one-column", one_column, "167.5", "345.0"),
  ] {
    let (log, xml) = convert_with(&source, Some(PRELOAD));
    // (multicol's Warning for the count, as pdflatex's)
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 1),
      "{name}: {log}"
    );
    assert_eq!(
      sites(&xml).last(),
      Some(&row("one", column, column, text)),
      "{name}"
    );
  }
}

/// The figure's tags, `Figure n`.
fn figure_tags(n: u32) -> String {
  format!(
    "<tags><tag>Figure {n}</tag><tag role=\"refnum\">{n}</tag><tag role=\"typerefnum\">Figure {n}</tag></tags>"
  )
}

/// The figure's captions.
fn figure_captions(n: u32, text: &str) -> String {
  format!(
    "<toccaption><tag close=\" \">{n}</tag>{text}</toccaption><caption><tag close=\": \">Figure {n}</tag>{text}\
     </caption>"
  )
}

/// A `{multicols}` column marker.
fn marker(edge: &str, columns: u32) -> String {
  format!("<pagination role=\"{edge}_{columns}_columns\"/>")
}

const BREAK: &str = "<break class=\"ltx_break\"/>";

/// A `\rule{…}{1cm}` panel `width` wide, `fraction` of its row's line.
fn rule_panel(width: &str, fraction: &str) -> String {
  format!(
    "<rule class=\"ltx_figure_panel\" height=\"28.5pt\" panelwidth=\"{fraction}\" width=\"{width}\"/>"
  )
}

/// The output without its graphics' `candidates` paths (the TeX tree's).
fn without_candidates(xml: &str) -> String {
  let mut out = String::new();
  let mut rest = xml;
  while let Some(at) = rest.find(" candidates=\"") {
    out.push_str(&rest[..at]);
    let value = &rest[at + " candidates=\"".len()..];
    rest = &value[value.find('"').map_or(value.len(), |end| end + 1)..];
  }
  out.push_str(rest);
  out
}

/// A `{multicols}` in a float sets its panels in its columns side by side, as multicol balances them: its column markers
/// are rows of their own, no panels, and a paragraph break between the panels is a column's (pdflatex: one row of two
/// `subfigure{\linewidth}`, of two `\includegraphics[width=\linewidth]\par` twice in a `figure*`, of three rules, of two
/// across `\columnbreak`; a panel before and after one are rows of their own). Red (MULTICOLGEOM r1: the markers were
/// panels, rows [start, a] [b, end]; MAIN1394: a panel a row at the line's width). Witnesses 1909.13493 Fig. 1,
/// 2111.02395 Fig. 8. Repro captions-floats/multicols_in_a_float_is_one_row.
#[test]
fn multicols_in_a_float_is_one_row() {
  if skip_without_mwe(&["example-image-a.pdf", "example-image-b.pdf"]) {
    return;
  }
  let (log, xml) = convert_with(
    repro!("captions-floats/multicols_in_a_float_is_one_row.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let xml = without_candidates(&xml);
  let subfigure = |n: u32, label: &str, text: &str| {
    format!(
      "<figure class=\"ltx_figure_panel\" inlist=\"lof\" panelwidth=\"0.478\" xml:id=\"S0.F1.sf{n}\"><tags><tag><text \
       fontsize=\"90%\" xml:id=\"S0.F1.sf{n}.1\">({label})</text></tag><tag role=\"refnum\">1{label}</tag></tags><rule \
       height=\"28.5pt\" width=\"109.8pt\"/><toccaption><tag close=\" \">{label}</tag>{text}</toccaption><caption><tag \
       close=\" \"><text fontsize=\"90%\" xml:id=\"S0.F1.sf{n}.2\">({label})</text></tag><text fontsize=\"90%\" \
       xml:id=\"S0.F1.sf{n}.3\">{text}</text></caption></figure>"
    )
  };
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F1\""],
    &format!(
      "<figure class=\"ltx_panels_gallery\" inlist=\"lof\" panelcols=\"2\" xml:id=\"S0.F1\">{}{}{BREAK}{}{}{BREAK}{}{}\
       </figure>",
      figure_tags(1),
      marker("start", 2),
      subfigure(1, "a", "A"),
      subfigure(2, "b", "B"),
      marker("end", 2),
      figure_captions(1, "Two sub-figures in two columns.")
    ),
  );
  let graphic = |n: u32, name: &str| {
    format!(
      "<graphics class=\"ltx_figure_panel\" graphic=\"example-image-{name}\" \
       options=\"width=229.5pt,keepaspectratio=true\" panelwidth=\"0.489\" xml:id=\"S0.F2.g{n}\"/>"
    )
  };
  let columns = |first: u32| {
    format!(
      "{}{BREAK}{}{}{BREAK}{}",
      marker("start", 2),
      graphic(first, "a"),
      graphic(first + 1, "b"),
      marker("end", 2)
    )
  };
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F2\""],
    &format!(
      "<figure class=\"ltx_panels_matrix\" inlist=\"lof\" panelcols=\"2\" panelcolumn=\"22.95\" panelfill=\"0.978\" panelline=\"2.044\" xml:id=\"S0.F2\">{}{}{}{}</figure>",
      figure_tags(2),
      columns(1),
      columns(3),
      figure_captions(2, "Two graphics in two columns, twice.")
    ),
  );
  let three = rule_panel("69.8pt", "0.304");
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F3\""],
    &format!(
      "<figure class=\"ltx_panels_gallery\" inlist=\"lof\" panelcols=\"3\" xml:id=\"S0.F3\">{}{}{BREAK}{three}{three}\
       {three}{BREAK}{}{}</figure>",
      figure_tags(3),
      marker("start", 3),
      marker("end", 3),
      figure_captions(3, "Three columns.")
    ),
  );
  let two = rule_panel("109.8pt", "0.478");
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F4\""],
    &format!(
      "<figure class=\"ltx_panels_gallery\" inlist=\"lof\" panelcols=\"2\" xml:id=\"S0.F4\">{}{}{BREAK}{two}{two}{BREAK}\
       {}{}</figure>",
      figure_tags(4),
      marker("start", 2),
      marker("end", 2),
      figure_captions(4, "A column break.")
    ),
  );
  let outside = rule_panel("91.8pt", "0.4");
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F5\""],
    &format!(
      "<figure class=\"ltx_panels_gallery\" inlist=\"lof\" panelcols=\"2\" xml:id=\"S0.F5\">{}{outside}{BREAK}{}{BREAK}\
       {two}{two}{BREAK}{}{BREAK}{outside}{}</figure>",
      figure_tags(5),
      marker("start", 2),
      marker("end", 2),
      figure_captions(5, "A panel before and after.")
    ),
  );
}

/// A `{multicols}` in a float of one panel, or none, is no panel grid: its column markers end no row, so no
/// `ltx:break` is left in it (pdflatex: F1 the graphic at the 109.75pt column, T1 the tabular, F3 nothing, F4 one
/// paragraph of `\\` lines balanced over the columns); F2's two paragraphs stay a grid. Distinct from
/// `multicols_in_a_float_is_one_row`: the breaks of a float that does not become a grid. Red (MULTICOLGEOM r2: two
/// `ltx:break`s in F1, T1 and F4; MAIN1394: a gallery with the markers as panels). Witnesses 2310.04687 alg1,
/// 2112.15253 S2.F1.sf2 and sf4, 2007.00596 S5.F6. Repro captions-floats/multicols_of_one_panel_in_a_float_ends_no_row.
#[test]
fn multicols_of_one_panel_in_a_float_ends_no_row() {
  if skip_without_mwe(&["example-image-a.pdf", "example-image-b.pdf"]) {
    return;
  }
  let (log, xml) = convert_with(
    repro!("captions-floats/multicols_of_one_panel_in_a_float_ends_no_row.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let xml = without_candidates(&xml);
  let (start, end) = (marker("start", 2), marker("end", 2));
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F1\""],
    &format!(
      "<figure inlist=\"lof\" panelcolumn=\"22.95\" panelline=\"1\" xml:id=\"S0.F1\">{}{start}<graphics class=\"ltx_centering\" \
       graphic=\"example-image-a\" options=\"width=109.75pt,keepaspectratio=true\" panelwidth=\"0.478\" xml:id=\"S0.F1.g1\"/>{end}{}\
       </figure>",
      figure_tags(1),
      figure_captions(1, "One panel in two columns.")
    ),
  );
  assert_element(
    &xml,
    "table",
    &["xml:id=\"S0.T1\""],
    &format!(
      "<table inlist=\"lot\" xml:id=\"S0.T1\"><tags><tag>Table 1</tag><tag role=\"refnum\">1</tag><tag \
       role=\"typerefnum\">Table 1</tag></tags><toccaption><tag close=\" \">1</tag>A table in columns.</toccaption>\
       <caption><tag close=\": \">Table 1</tag>A table in columns.</caption>{start}<tabular vattach=\"middle\" \
       xml:id=\"S0.T1.1\"><tbody><tr xml:id=\"S0.T1.1.1\"><td align=\"center\" xml:id=\"S0.T1.1.1.1\">a</td><td \
       align=\"center\" xml:id=\"S0.T1.1.1.2\">b</td></tr><tr xml:id=\"S0.T1.1.2\"><td align=\"center\" \
       xml:id=\"S0.T1.1.2.1\">c</td><td align=\"center\" xml:id=\"S0.T1.1.2.2\">d</td></tr></tbody></tabular>{end}\
       </table>"
    ),
  );
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F2\""],
    &format!(
      "<figure class=\"ltx_panels_gallery\" inlist=\"lof\" panelcols=\"1\" xml:id=\"S0.F2\">{}{start}{BREAK}<p \
       class=\"ltx_figure_panel\" xml:id=\"S0.F2.1\">First paragraph of the figure’s text.</p>{BREAK}<p \
       class=\"ltx_figure_panel\" xml:id=\"S0.F2.2\">Second paragraph of the figure’s text.</p>{BREAK}{end}{}\
       </figure>",
      figure_tags(2),
      figure_captions(2, "Text in two columns.")
    ),
  );
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F3\""],
    &format!(
      "<figure inlist=\"lof\" xml:id=\"S0.F3\">{}{start}{end}{}</figure>",
      figure_tags(3),
      figure_captions(3, "No columns’ content.")
    ),
  );
  let graphic = |n: u32, name: &str| {
    format!(
      "<graphics graphic=\"example-image-{name}\" options=\"width=82.3125pt,keepaspectratio=true\" \
       panelwidth=\"0.359\" xml:id=\"S0.F4.g{n}\"/>"
    )
  };
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F4\""],
    &format!(
      "<figure inlist=\"lof\" panelcolumn=\"22.95\" panelline=\"1\" xml:id=\"S0.F4\">{}{start}<p xml:id=\"S0.F4.1\"><text font=\"bold\" \
       xml:id=\"S0.F4.1.1\">PCA</text> <break/>{}<break/><text font=\"bold\" xml:id=\"S0.F4.1.2\">SCA</text> <break/>{}\
       </p>{end}{}</figure>",
      figure_tags(4),
      graphic(1, "a"),
      graphic(2, "b"),
      figure_captions(4, "One paragraph balanced over two columns.")
    ),
  );
}

/// A `{multicols}` in a float with more panels than columns keeps the source's paragraph breaks, a panel a row in the
/// source's order: multicol fills its columns top to bottom (pdflatex F1 "(a) A (c) C" over "(b) B (d) D", F2 "(a) A
/// (c) C" over "(b) B"), which rows in reading order cannot show. A nested `{multicols}` is one panel of its outer one
/// (F3: four in two, its rows the source's); in an outer one whose panels share a row its markers end no row (F4: one
/// row of a rule, two half rules and a rule, as pdflatex). Distinct from `multicols_in_a_float_is_one_row`: the
/// count against the columns. Red (MULTICOLGEOM r2: F1 rows [a b] [c d], F2 [a b] [c], F4 three rows; MAIN1394: the
/// markers panels, the panels at the line). Repro captions-floats/multicols_of_more_panels_than_columns_keeps_their_order.
#[test]
fn multicols_of_more_panels_than_columns_keeps_their_order() {
  let (log, xml) = convert_with(
    repro!("captions-floats/multicols_of_more_panels_than_columns_keeps_their_order.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let subfigure = |float: u32, n: u32, label: &str, text: &str| {
    format!(
      "<figure class=\"ltx_figure_panel\" inlist=\"lof\" panelwidth=\"0.478\" xml:id=\"S0.F{float}.sf{n}\"><tags><tag>\
       <text fontsize=\"90%\" xml:id=\"S0.F{float}.sf{n}.1\">({label})</text></tag><tag role=\"refnum\">{float}{label}\
       </tag></tags><rule height=\"28.5pt\" width=\"109.8pt\"/><toccaption><tag close=\" \">{label}</tag>{text}\
       </toccaption><caption><tag close=\" \"><text fontsize=\"90%\" xml:id=\"S0.F{float}.sf{n}.2\">({label})</text>\
       </tag><text fontsize=\"90%\" xml:id=\"S0.F{float}.sf{n}.3\">{text}</text></caption></figure>"
    )
  };
  let (start, end) = (marker("start", 2), marker("end", 2));
  let one_a_row = |float: u32, labels: &[(&str, &str)]| {
    let rows = labels
      .iter()
      .zip(1..)
      .map(|((label, text), n)| subfigure(float, n, label, text))
      .collect::<Vec<_>>()
      .join(BREAK);
    format!(
      "<figure class=\"ltx_panels_gallery\" inlist=\"lof\" panelcols=\"1\" xml:id=\"S0.F{float}\">{}{start}{BREAK}\
       {rows}{BREAK}{end}{}</figure>",
      figure_tags(float),
      figure_captions(
        float,
        if labels.len() == 4 {
          "Four sub-figures in two columns."
        } else {
          "Three sub-figures in two columns."
        }
      )
    )
  };
  let four = [("a", "A"), ("b", "B"), ("c", "C"), ("d", "D")];
  assert_element(&xml, "figure", &["xml:id=\"S0.F1\""], &one_a_row(1, &four));
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F2\""],
    &one_a_row(2, &four[..3]),
  );
  let outer = rule_panel("109.8pt", "0.478");
  let inner = rule_panel("49.9pt", "0.217");
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F3\""],
    &format!(
      "<figure class=\"ltx_panels_gallery\" inlist=\"lof\" panelcols=\"2\" xml:id=\"S0.F3\">{}{start}{BREAK}{outer}\
       {BREAK}{start}{BREAK}{inner}{inner}{BREAK}{end}{BREAK}{outer}{BREAK}{outer}{BREAK}{end}{}</figure>",
      figure_tags(3),
      figure_captions(3, "Nested.")
    ),
  );
  let (third, sixth) = (rule_panel("69.8pt", "0.304"), rule_panel("29.9pt", "0.13"));
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F4\""],
    &format!(
      "<figure class=\"ltx_panels_gallery\" inlist=\"lof\" panelcols=\"4\" xml:id=\"S0.F4\">{}{}{BREAK}{third}{start}\
       {sixth}{sixth}{end}{third}{BREAK}{}{}</figure>",
      figure_tags(4),
      marker("start", 3),
      marker("end", 3),
      figure_captions(4, "Nested, as many as columns.")
    ),
  );
}

/// `\restoregeometry` restores the page as of `\begin{document}`, `\loadgeometry` the one `\savegeometry` saved
/// (geometry.sty:1106-1107 `\Gm@restore@pkg`, :1141-1157), re-issued as the flow's in two columns and a picture's in
/// one: margin=1in's 229.8775pt of 469.75502pt back after `\newgeometry{margin=0.5in}` (266.0125pt) and after a
/// `\newgeometry{margin=2in}` saved, which `\loadgeometry` brings back (157.6075pt); in one column the flow keeps the
/// class's 345pt (OXIDIZED_DESIGN #99) and a picture has the loaded 469.75502pt (pdflatex). Red (MULTICOLGEOM r1:
/// `\newgeometry`'s page kept, `\loadgeometry` nothing; MAIN1394: 229.5pt throughout, the picture 325.21501pt). Row
/// GEOMRESTORE. Repro package-bindings/restoregeometry_restores_the_page.
#[test]
fn restoregeometry_restores_the_page() {
  let tex = repro!("package-bindings/restoregeometry_restores_the_page.tex");
  let one_column = tex.replacen(
    r"\documentclass[twocolumn]{article}",
    r"\documentclass{article}",
    1,
  );
  let page = row("", "229.8775", "229.8775", "469.75502");
  let at = |site: &str, line: &str, text: &str| row(site, line, line, text);
  assert_eq!(clean_sites(tex), vec![
    format!("body{page}"),
    at("new", "266.0125", "542.02501"),
    format!("restored{page}"),
    format!("again{page}"),
    at("loaded", "157.6075", "325.21501"),
    format!("first{page}"),
    format!("pic{page}"),
  ]);
  let class = |site: &str| at(site, "345.0", "345.0");
  assert_eq!(clean_sites(&one_column), vec![
    class("body"),
    class("new"),
    class("restored"),
    class("again"),
    class("loaded"),
    class("first"),
    at("pic", "469.75502", "469.75502"),
  ]);
}

/// An AMS class's `{titlepage}` keeps the page's columns (amsart.cls:866-868, amsproc.cls:803-805: `\clearpage`
/// only): amsart's and amsproc's 175pt of 360pt in it, a `0.5\linewidth` minipage 87.5pt; under margin=1in geometry
/// 229.8775pt of 469.75502pt (pdflatex). Distinct from `a_titlepage_in_two_columns_is_one_column`: the class decides.
/// Red (MULTICOLGEOM r1: one column, 360pt and 469.75502pt).
#[test]
fn an_ams_titlepage_keeps_two_columns() {
  let tex = repro!("class-bindings/titlepage_in_two_columns_is_one_column.tex");
  let book = r"\documentclass[twocolumn]{book}";
  let geometry = tex.replacen(
    book,
    r"\documentclass[twocolumn]{amsart}\usepackage[margin=1in]{geometry}",
    1,
  );
  for (name, source, column, text, half) in [
    (
      "amsart",
      tex.replacen(book, r"\documentclass[twocolumn]{amsart}", 1),
      "175.0",
      "360.0",
      "87.5",
    ),
    (
      "amsproc",
      tex.replacen(book, r"\documentclass[twocolumn]{amsproc}", 1),
      "175.0",
      "360.0",
      "87.5",
    ),
    ("geometry", geometry, "229.8775", "469.75502", "114.93875"),
  ] {
    assert_eq!(
      clean_sites(&source),
      vec![
        row("title", column, column, text),
        row("mp", half, half, half),
        row("after", column, column, text),
      ],
      "{name}"
    );
  }
}
