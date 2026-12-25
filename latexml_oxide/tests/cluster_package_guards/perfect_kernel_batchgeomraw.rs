//! Guards for batch GEOMRAW (OXIDIZED_DESIGN_DIVERGENCES #1586) that a `% row:` line cannot state: TeX's page itself
//! (`\lx@page@open … \lx@page@close`) under the classes whose bindings load geometry with the class's own keys. The
//! floats' lines and columns are rows of `tools/perfect_kernel/repros/captions-floats/geometry_*.tex`.
use latexml::util::test::{check_requirements, convert_files_with, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: Option<&str> = Some("ar5iv.sty");

/// TeX's page under `preamble` as the document begins: the text width and the column, in points to a thousandth.
fn page(preamble: &str, files: &[(&str, &str)]) -> (f64, f64) {
  let tex = format!(
    "{preamble}\n\\begin{{document}}\n\\makeatletter\\lx@page@open\n\
     PAGE\\the\\textwidth/\\the\\columnwidth END\\lx@page@close\n\\end{{document}}\n"
  );
  let (log, xml) = if files.is_empty() {
    convert_with(&tex, PRELOAD)
  } else {
    convert_files_with(&tex, files, PRELOAD)
  };
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  // (a style's `\newgeometry` in the begin-document hook breaks no page: tex.web §1000)
  assert!(!xml.contains("<pagination"), "{xml}");
  let points = |width: &str| {
    let width = width
      .trim()
      .strip_suffix("pt")
      .and_then(|w| w.parse::<f64>().ok());
    (width.unwrap_or_else(|| panic!("no width: {xml}")) * 1000.0).round() / 1000.0
  };
  let page = xml
    .split("PAGE")
    .nth(1)
    .and_then(|page| page.split("END").next());
  let (text, column) = page
    .and_then(|page| page.split_once('/'))
    .unwrap_or_else(|| panic!("no page: {xml}"));
  (points(text), points(column))
}

/// Each class's page is the one its own keys give (pdflatex TL 2025's figures; quantumarticle's behind its own hook
/// error). Red on MAIN1586, whose emulation had the paper alone (acmsmall 360pt) or nothing (ejpecp 345pt).
#[test]
fn a_class_passes_its_own_keys_to_geometry() {
  for (class, requires, expected) in [
    ("[acmsmall]{acmart}", "acmart.cls", (395.823, 395.823)),
    ("{ejpecp}", "geometry.sty", (398.339, 398.339)),
    (
      "[widemargins]{ut-thesis}",
      "geometry.sty",
      (397.485, 397.485),
    ),
    (
      "[aspectratio=169]{beamer}",
      "geometry.sty",
      (398.339, 398.339),
    ),
    (
      "[a4paper,noarxiv]{quantumarticle}",
      "geometry.sty",
      (483.697, 231.848),
    ),
    (
      "[a4paper,noarxiv,onecolumn]{quantumarticle}",
      "geometry.sty",
      (426.791, 426.791),
    ),
    ("{mnras}", "geometry.sty", (508.0, 244.0)),
    ("{sn-jnl}", "geometry.sty", (372.0, 372.0)),
    ("[iicol]{sn-jnl}", "geometry.sty", (455.244, 216.241)),
  ] {
    if check_requirements(&[requires]) {
      assert_eq!(
        page(&format!("\\documentclass{class}"), &[]),
        expected,
        "{class}"
      );
    }
  }
}

/// A paper's own copy decides: its load for the layout asked for (sn-jnl.cls:261-270 of 2103.04081's copy, 119mm), a
/// style's `\newgeometry` as the document begins (neurips_2023.sty's of 2106.10820, 6.2in). Red on MAIN1586 (345pt).
#[test]
fn the_papers_copy_gives_its_own_page() {
  if !check_requirements(&["geometry.sty"]) {
    return;
  }
  let class = "\\ProvidesClass{sn-jnl}\\newif\\if@iicol\\LoadClass{article}\n\\if@iicol\n\
               \\RequirePackage[text={160mm,216mm},\n  footskip=10.13mm,twocolumn]{geometry}%\n\\else\n\
               \\RequirePackage[paperwidth=155mm,paperheight=235mm,\ntext={119mm,194.25mm},footskip=10mm]{geometry}\n\
               \\fi\n";
  assert_eq!(
    page("\\documentclass{sn-jnl}", &[("sn-jnl.cls", class)]),
    (338.588, 338.588)
  );
  let style = "\\ProvidesPackage{neurips_2023}\n\\RequirePackage[verbose=true,letterpaper]{geometry}\n\
               \\AtBeginDocument{\n  \\newgeometry{\n    textheight=9in, % (theirs)\n    textwidth=6.2in,\n    \
               top=1in}}\n";
  assert_eq!(
    page("\\documentclass{article}\\usepackage{neurips_2023}", &[(
      "neurips_2023.sty",
      style
    )]),
    (448.074, 448.074)
  );
}

/// The class's page read from the paper's copy is TeX's, so a two-column paper states its panels' shares: three
/// `0.2\textwidth` subfigures of 455.244pt in a 216.241pt column, two and one in the PDF, all equal (2602.18130,
/// Figure 3). Red on round 0 of the batch, which stated none (the last panel took the line).
#[test]
fn a_two_column_copys_page_states_the_panels_shares() {
  if !check_requirements(&["geometry.sty", "subcaption.sty"]) {
    return;
  }
  let class = "\\ProvidesClass{sn-jnl}\\newif\\if@iicol\\DeclareOption{iicol}{\\@iicoltrue}\\ProcessOptions\n\
               \\LoadClass{article}\n\\if@iicol\\setlength\\columnsep{8mm}\n\
               \\RequirePackage[paperwidth=210mm,paperheight=297mm,text={160mm,216mm},twocolumn]{geometry}\n\\fi\n";
  let panel = "\\begin{subfigure}{0.2\\textwidth}\\includegraphics[width=\\textwidth]{example-image}\
               \\caption{P}\\end{subfigure}\n";
  let tex = format!(
    "\\documentclass[iicol]{{sn-jnl}}\n\\usepackage{{graphicx,subcaption}}\n\\begin{{document}}\nWords.\n\
     \\begin{{figure}}\\centering\n{panel}{panel}{panel}\\caption{{Three.}}\\end{{figure}}\n\\end{{document}}\n"
  );
  let (log, xml) = convert_files_with(&tex, &[("sn-jnl.cls", class)], PRELOAD);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(
    xml.contains(r#"panelcols="2" panelfill="0.842" panelline="1" xml:id="S0.F1""#),
    "{xml}"
  );
  // (each panel and its picture)
  assert_eq!(xml.matches(r#"panelwidth="0.421""#).count(), 6, "{xml}");
}

/// One-column sn-jnl sets `{table}` in 8bp (sn-jnl.cls:1342-1344), so two 154pt tables stand beside each other in the
/// 338.59pt line (2001.09969 Table 1); its caption, `{table*}` and an author's own size are not that font's. Red on
/// round 1 of the batch: four rows of 170.56pt tables.
#[test]
fn sn_jnl_sets_its_tables_in_the_table_font() {
  if !check_requirements(&["geometry.sty", "subfig.sty"]) {
    return;
  }
  let class = |rule: &str| {
    format!(
      "\\ProvidesClass{{sn-jnl}}\\LoadClass{{article}}\n\\RequirePackage[paperwidth=155mm,paperheight=235mm,\
       text={{119mm,194.25mm}}]{{geometry}}\n\\def\\tablebodyfont{{\\reset@font\\fontsize{{8bp}}{{9.5bp}}\\selectfont}}%\n\
       \\let\\tableorg\\table%\n\\let\\endtableorg\\endtable%\n{rule}"
    )
  };
  let rule = "\\renewenvironment{table}[1][]%\n{\\begin{tableorg}[#1]%\n\\tablebodyfont%\n}{\\end{tableorg}}\n";
  let row = "\\\\ 12 & 2.000 & 1.940 & 2.000 & 1.959";
  let tabular = format!(
    "\\begin{{tabular}}{{lcccc}}n & bound & $\\mu_c^{{-1}}$ & bound & $\\mu_c^{{-1}}$ {row}{row}\\end{{tabular}}"
  );
  let panel = format!("\\subfloat[P]{{{tabular}}}");
  let tex = format!(
    "\\documentclass{{sn-jnl}}\n\\usepackage{{subfig}}\n\\begin{{document}}\nWords.\n\\begin{{table}}[htbp]\\centering\
     \\caption{{Four.}}\n{panel}\\hfil\n{panel}\\\\\n{panel}\\hfil\n{panel}\n\\end{{table}}\n\
     \\begin{{table}}\\small\\caption{{Own.}}\\begin{{tabular}}{{l}}own\\end{{tabular}}\\end{{table}}\n\
     \\begin{{table*}}\\caption{{Star.}}\\begin{{tabular}}{{l}}star\\end{{tabular}}\\end{{table*}}\n\\end{{document}}\n"
  );
  let xml = |class: String| {
    let (log, xml) = convert_files_with(&tex, &[("sn-jnl.cls", &class)], PRELOAD);
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    xml
  };
  let set = xml(class(rule));
  assert!(
    set.contains(r#"panelcols="2" placement="htbp" xml:id="S0.T1""#),
    "{set}"
  );
  // (each word, number and symbol of the four tables; `\small`'s 9pt; neither the captions nor `{table*}`)
  assert_eq!(set.matches(r#"fontsize="80%""#).count(), 4 * 15, "{set}");
  for kept in [
    r#"<caption class="ltx_centering"><tag close=": ">Table 1</tag>Four.</caption>"#,
    r#"xml:id="S0.T2.2.1.1"><text fontsize="90%" xml:id="S0.T2.2.1.1.1">own</text></td>"#,
    r#"xml:id="S0.T3.2.1.1">star</td>"#,
  ] {
    assert!(set.contains(kept), "{kept}\n{set}");
  }
  // A copy without the rule, or with it commented out, keeps the body's size.
  let commented = rule.lines().map(|line| format!("% {line}\n")).collect();
  for rule in [String::new(), commented] {
    let kept = xml(class(&rule));
    assert!(
      kept.contains(r#"panelcols="1" placement="htbp" xml:id="S0.T1""#),
      "{kept}"
    );
    assert_eq!(kept.matches(r#"fontsize="80%""#).count(), 0, "{kept}");
  }
}

/// A style's begin-document `\newgeometry` runs after geometry's own hook, as in TeX (arxiv.sty:10-18): its
/// `\Gm@restore@org` keeps the leading the style set, 10.95pt (1906.10497). Red on rounds 0 and 1 of the batch, 12pt.
#[test]
fn a_styles_newgeometry_runs_after_geometrys_own_hook() {
  if !check_requirements(&["geometry.sty"]) {
    return;
  }
  let style = "\\ProvidesPackage{arxiv}\n\\RequirePackage[verbose=true,letterpaper]{geometry}\n\
               \\AtBeginDocument{\\newgeometry{textheight=9in,textwidth=6.5in,top=1in}}\n\
               \\renewcommand{\\normalsize}{\\@setfontsize\\normalsize\\@xpt\\@xipt}\n\\normalsize\n";
  let tex = "\\documentclass{article}\\usepackage{arxiv}\n\\begin{document}\nLEADING\\the\\baselineskip END\n\
             \\end{document}\n";
  let (log, xml) = convert_files_with(tex, &[("arxiv.sty", style)], PRELOAD);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(xml.contains("LEADING10.95ptEND"), "{xml}");
}
