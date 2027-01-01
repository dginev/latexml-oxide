//! PKGHEADER: a package the paper ships under a name of its own, which its docstrip header says is one of our bound packages,
//! is read as that package (`latexml_core::binding::own_file`, OD #1560). Each copy is TeX Live's own file, renamed.
use latexml::util::test::{check_requirements, convert_files_with};
use latexml_core::binding::own_file::tree_text;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// TeX Live's `package`.sty declared as `name`, `own` its one added line (empty: none).
fn renamed(package: &str, name: &str, own: &str) -> String {
  let text = tree_text(&format!("{package}.sty")).expect("TeX Live's package");
  let declared = format!("\\ProvidesPackage{{{package}}}");
  let (header, code) = text.split_once(&declared).expect("it declares itself");
  assert!(header.contains(&format!("This is file `{package}.sty'")));
  format!("{header}{own}\n\\ProvidesPackage{{{name}}}{code}")
}

/// `xml` from `start` to the first `end` after it, its lines without their indentation.
fn piece(xml: &str, start: &str, end: &str) -> String {
  let from = xml
    .find(start)
    .unwrap_or_else(|| panic!("no {start}: {xml}"));
  let to = from + xml[from..].find(end).expect(end) + end.len();
  xml[from..to].lines().map(str::trim).collect()
}

/// 1501.03461's puthesis.cls loads pulongtable.sty: 63 Errors, the thesis lost after its first table.
#[test]
fn a_renamed_longtable_a_class_loads_sets_its_table() {
  if !check_requirements(&["longtable.sty"]) {
    return;
  }
  let class = "\\ProvidesClass{thesiscls}\n\\LoadClass{article}\n\\RequirePackage{thesistable}\n";
  let tex = r"\documentclass{thesiscls}
\begin{document}
\begin{longtable}{ll}
\caption{Cap}\\ H & K \\ \endfirsthead M & N \\ \endhead
c & d \\ e & f
\end{longtable}
\extra
\end{document}
";
  let copy = renamed("longtable", "thesistable", "\\newcommand\\extra{After it.}");
  let files = [("thesiscls.cls", class), ("thesistable.sty", copy.as_str())];
  let (log, xml) = convert_files_with(tex, &files, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    piece(&xml, "<table", "</table>"),
    concat!(
      r#"<table inlist="lot" xml:id="S0.T1"><tags><tag>Table 1</tag><tag role="refnum">1</tag>"#,
      r#"<tag role="typerefnum">Table 1</tag></tags><caption><tag close=": ">Table 1</tag>Cap</caption>"#,
      r#"<toccaption><tag close=" ">1</tag>Cap</toccaption><tabular xml:id="S0.T1.1"><thead><tr xml:id="S0.T1.1.1">"#,
      r#"<td align="left" thead="column" xml:id="S0.T1.1.1.1">H</td><td align="left" thead="column" xml:id="S0.T1.1.1.2">K</td>"#,
      r#"</tr></thead><tbody><tr xml:id="S0.T1.1.2"><td align="left" xml:id="S0.T1.1.2.1">c</td>"#,
      r#"<td align="left" xml:id="S0.T1.1.2.2">d</td></tr><tr xml:id="S0.T1.1.3"><td align="left" xml:id="S0.T1.1.3.1">e</td>"#,
      r#"<td align="left" xml:id="S0.T1.1.3.2">f</td></tr></tbody></tabular></table>"#,
    )
  );
  assert_eq!(
    piece(&xml, "<p xml:id=\"p1.1\"", "</p>"),
    r#"<p xml:id="p1.1">After it.</p>"#
  );
}

/// gr-qc0303091's mywsamsmath.sty: 24 Errors on its `{split}`s; 1306.1933's and hep-th0607027's numbers skipped without one.
#[test]
fn a_renamed_amsmath_numbers_a_split_once() {
  if !check_requirements(&["amsmath.sty"]) {
    return;
  }
  let tex = r"\documentclass{article}
\usepackage{journalmath}
\begin{document}
\begin{equation}\label{a}\begin{split}x&=y\\&+z\end{split}\end{equation}
\begin{equation}\label{b}u=v\end{equation}
See \ref{a}, \ref{b}. \extra
\end{document}
";
  // (without its lines on the accents, on which a copy warns where TeX does not: row PKGCOPYACCENT)
  let copy: String = renamed("amsmath", "journalmath", "\\newcommand\\extra{After it.}")
    .lines()
    .filter(|line| !line.trim().starts_with("\\@tempa{\\"))
    .map(|line| format!("{line}\n"))
    .collect();
  let (log, xml) = convert_files_with(tex, &[("journalmath.sty", &copy)], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    piece(&xml, "<equation ", "</tags>"),
    r#"<equation labels="LABEL:a" xml:id="S0.E1"><tags><tag>(1)</tag><tag role="refnum">1</tag></tags>"#
  );
  let second = &xml[xml.find("</equation>").expect("an equation") + 1..];
  assert_eq!(
    piece(second, "<equation ", "</tags>"),
    r#"<equation labels="LABEL:b" xml:id="S0.E2"><tags><tag>(2)</tag><tag role="refnum">2</tag></tags>"#
  );
  assert_eq!(xml.matches("<equation ").count(), 2);
  assert_eq!(
    piece(&xml, "<p xml:id=\"p1.1\"", "</p>"),
    r#"<p xml:id="p1.1">See <ref labelref="LABEL:a"/>, <ref labelref="LABEL:b"/>. After it.</p>"#
  );
}

/// 1303.0681's ctextemp_natbib.sty, a line of CTeX's before its header: every citation printed "(?)".
#[test]
fn a_renamed_natbib_cites_by_its_options() {
  if !check_requirements(&["natbib.sty"]) {
    return;
  }
  let copy = format!(
    "\\def\\CTeXPreproc{{Created by ctex v0.2.12, don't edit!}}%%\n{}",
    renamed("natbib", "ctextemp", "\\newcommand\\extra{After it.}")
  );
  let years = concat!(
    r#"<p xml:id="p1.1">Say <cite class="ltx_citemacro_citep">(<bibref bibrefs="k" separator=";" show="AuthorsPhrase1Year""#,
    r#" yyseparator=","><bibrefphrase>, </bibrefphrase></bibref>)</cite> and <cite class="ltx_citemacro_citet"><bibref"#,
    r#" bibrefs="k" separator=";" show="Authors Phrase1YearPhrase2" yyseparator=","><bibrefphrase>(</bibrefphrase>"#,
    r#"<bibrefphrase>)</bibrefphrase></bibref></cite>. After it.</p>"#,
  );
  let numbers = concat!(
    r#"<p xml:id="p1.1">Say <cite class="ltx_citemacro_citep">[<bibref bibrefs="k" separator="," show="Number" yyseparator=","/>]"#,
    r#"</cite> and <cite class="ltx_citemacro_citet"><bibref bibrefs="k" separator="," show="Authors Phrase1NumberPhrase2""#,
    r#" yyseparator=","><bibrefphrase>[</bibrefphrase><bibrefphrase>]</bibrefphrase></bibref></cite>. After it.</p>"#,
  );
  for (options, cited) in [("", years), ("[numbers,square]", numbers)] {
    let tex = format!(
      r"\documentclass{{article}}
\usepackage{options}{{ctextemp}}
\begin{{document}}
Say \citep{{k}} and \citet{{k}}. \extra
\begin{{thebibliography}}{{9}}\bibitem[Knuth(1984)]{{k}} D. Knuth.\end{{thebibliography}}
\end{{document}}
"
    );
    let (log, xml) = convert_files_with(&tex, &[("ctextemp.sty", &copy)], Some("ar5iv.sty"));
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_eq!(piece(&xml, "<p xml:id=\"p1.1\"", "</p>"), cited);
  }
}

/// A class a class of the paper loads goes by its header too, as the document's own does (`load_class`): read raw, it lost the
/// affiliation (1 Error, `\revsymb@inithook`).
#[test]
fn a_renamed_class_a_class_loads_keeps_its_affiliation() {
  if !check_requirements(&["revtex4.cls"]) {
    return;
  }
  let text = tree_text("revtex4.cls").expect("TeX Live's class");
  let copy = text.replace("\\ProvidesClass{revtex4}", "\\ProvidesClass{jasacopy}");
  assert!(copy != text && copy.contains("This is file `revtex4.cls'"));
  let class = "\\ProvidesClass{wrapcls}\n\\LoadClassWithOptions{jasacopy}\n";
  let tex = r"\documentclass[aps]{wrapcls}
\begin{document}
\title{A title}
\author{Ann Able}
\affiliation{Univ One, Town}
\maketitle
Body.
\end{document}
";
  let files = [("wrapcls.cls", class), ("jasacopy.cls", copy.as_str())];
  let (log, xml) = convert_files_with(tex, &files, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    piece(&xml, "<creator", "</creator>"),
    concat!(
      r#"<creator role="author"><personname>Ann Able</personname>"#,
      "<contact name=\"Affiliation:\u{a0}\" role=\"affiliation\">Univ One, Town</contact></creator>",
    )
  );
}

/// A renamed copy with no line of its own is not read over its binding, as its original under its own name is not. Read, calc gave 6
/// Errors ("reserves the command name `\widthof`"), amsmath 11 Warnings, mdframed 17 Errors and a stray paragraph, ngerman one.
#[test]
fn a_renamed_copy_without_a_line_of_its_own_is_its_original() {
  // (mdframed's binding warns that it is a stub, under either name)
  for (package, shown, text, warnings) in [
    (
      "calc",
      r"\setlength\parskip{1pt+2pt}\the\parskip",
      r#"<p xml:id="p1.1">3.0pt</p>"#,
      0,
    ),
    ("amsmath", "Text.", r#"<p xml:id="p1.1">Text.</p>"#, 0),
    ("mdframed", "Text.", r#"<p xml:id="p1.1">Text.</p>"#, 1),
    ("ngerman", "Text.", r#"<p xml:id="p1.1">Text.</p>"#, 0),
  ] {
    if !check_requirements(&[&format!("{package}.sty")]) {
      continue;
    }
    // (Windows line ends, a comment and what follows `\endinput` are no lines of its own)
    let copy = renamed(package, "journalcopy", "% ours")
      .lines()
      .map(|line| format!("{line} \r\n"))
      .collect::<String>()
      + "\\endinput\r\nNot read.\r\n";
    let tex = format!(
      "\\documentclass{{article}}\n\\usepackage{{journalcopy}}\n\\begin{{document}}\n{shown}\n\\end{{document}}\n"
    );
    let (log, xml) = convert_files_with(&tex, &[("journalcopy.sty", &copy)], Some("ar5iv.sty"));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, warnings),
      "{package}: {log}"
    );
    assert_eq!(piece(&xml, "<p ", "</p>"), text, "{package}");
  }
}

/// The copy's date is its own, read or not, and a line of its own has it read.
#[test]
fn a_renamed_copy_with_a_line_of_its_own_is_read() {
  if !check_requirements(&["longtable.sty"]) {
    return;
  }
  let tex = r"\documentclass{article}
\usepackage{thesistable}
\makeatletter
\providecommand\extra{Nothing.}
\begin{document}
\@ifpackagelater{thesistable}{1997/01/02}{Later,}{Older,} \@ifpackagelater{thesistable}{1997/01/03}{later.}{older.} \extra
\end{document}
";
  for (own, says, extra) in [
    (
      "",
      "thesistable.sty adds no line to longtable.sty",
      "Nothing.",
    ),
    (
      "\\newcommand\\extra{After it.}",
      "thesistable.sty is read after the longtable.sty binding",
      "After it.",
    ),
  ] {
    let copy = renamed("longtable", "thesistable", own);
    let (declared, code) = copy
      .split_once("\\ProvidesPackage{thesistable}")
      .expect("its declaration");
    let (_, code) = code.split_once(']').expect("its date");
    let copy = format!("{declared}\\ProvidesPackage{{thesistable}}[1997/01/02 ours]{code}");
    let (log, xml) = convert_files_with(tex, &[("thesistable.sty", &copy)], Some("ar5iv.sty"));
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert!(log.contains(says), "{log}");
    assert_eq!(
      piece(&xml, "<p ", "</p>"),
      format!(r#"<p xml:id="p1.1">Later, older. {extra}</p>"#)
    );
  }
}
