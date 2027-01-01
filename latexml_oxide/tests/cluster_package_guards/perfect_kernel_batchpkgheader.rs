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

/// A renamed copy with the code lines of its original is not read over its binding, as the original under its own name is not. Read, calc gave 6
/// Errors ("reserves the command name `\widthof`"), amsmath 11 Warnings, mdframed 17 Errors and a stray paragraph, ngerman one.
#[test]
fn a_renamed_copy_with_the_lines_of_its_original_is_its_original() {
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
    // (its date is a macro's, as the original's: `\FMithmInfo`)
    ("theorem", "Text.", r#"<p xml:id="p1.1">Text.</p>"#, 0),
  ] {
    if !check_requirements(&[&format!("{package}.sty")]) {
      continue;
    }
    // (Windows line ends, a comment and what follows `\endinput` are no code of its own)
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
    assert!(
      log.contains(&format!("has the code lines of {package}.sty")),
      "{package}: {log}"
    );
    assert_eq!(piece(&xml, "<p ", "</p>"), text, "{package}");
  }
}

/// The text of `tree_text(file)` with the line that is `line`, trimmed, moved before the line `before`, or removed (`None`).
fn moved(text: &str, line: &str, before: Option<&str>) -> String {
  let mut lines: Vec<&str> = text.lines().collect();
  let at = |lines: &[&str], line: &str| {
    lines
      .iter()
      .position(|other| other.trim() == line)
      .unwrap_or_else(|| panic!("no line {line}"))
  };
  let from = at(&lines, line);
  let taken = lines.remove(from);
  if let Some(before) = before {
    let to = at(&lines, before);
    lines.insert(to, taken);
  }
  lines.join("\n")
}

/// The text of each line of the one listing of `xml`, its label first.
fn listing_lines(xml: &str) -> Vec<String> {
  let lines = xml.split("<listingline ").skip(1);
  let markup = |line: &str| {
    let line = line.split("</listingline>").next().unwrap_or_default();
    let (_, line) = line.split_once('>').expect("its text");
    let line = match line.split_once("<tag role=") {
      Some((label, rest)) => format!("{label}{}", rest.split_once("</tags>").expect("its tags").1),
      None => line.to_string(),
    };
    let text: String = line
      .split('<')
      .enumerate()
      .map(|(at, part)| match at {
        0 => part,
        _ => part.split_once('>').map_or("", |(_, text)| text),
      })
      .collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
  };
  lines.map(markup).collect()
}

/// A renamed algorithmic whose lines its author moved or removed, or that stands beside the paper's own changed algorithmic.sty,
/// prints its own text, as TeX does: read as TeX Live's, or as the other file, it printed "3: end if", line numbers, "falls".
#[test]
fn a_renamed_copy_with_lines_moved_or_removed_prints_its_own_text() {
  if !check_requirements(&["algorithmic.sty"]) {
    return;
  }
  let tex = r"\documentclass{article}
\usepackage{ouralgorithmic}
\begin{document}
\begin{algorithmic}[1]\REQUIRE z\IF{x}\STATE y\ENDIF\end{algorithmic}
\end{document}
";
  let copy = renamed("algorithmic", "ouralgorithmic", "");
  let original = tree_text("algorithmic.sty").expect("TeX Live's package");
  let falls = original.replace(
    r"\newcommand{\algorithmicif}{\textbf{if}}",
    r"\newcommand{\algorithmicif}{\textbf{falls}}",
  );
  assert!(falls != original);
  let foreign = "\\ProvidesPackage{algorithmic}\n\\newcommand\\mine{own}\n".to_string();
  // (the last definition of a line, without and with its "end if", changes places with the first)
  let (silent, spoken) = (
    r"\newcommand{\ENDIF}{\end{ALC@if}}",
    r"\newcommand{\ENDIF}{\end{ALC@if}\ALC@it\algorithmicendif}",
  );
  let swapped = copy
    .replace(spoken, "SPOKEN")
    .replace(silent, spoken)
    .replace("SPOKEN", silent);
  let removed = moved(
    &copy,
    r"\ifthenelse{\equal{\arabic{ALC@rem}}{#1}}{\setcounter{ALC@rem}{0}}{}%",
    None,
  );
  for (text, beside, lines) in [
    (
      &swapped,
      None,
      ["Require: z", "1: if x then", "2: y"].as_slice(),
    ),
    (&removed, None, &["Require: z", "if x then", "y", "end if"]),
    (&copy, Some(&falls), &[
      "Require: z",
      "1: if x then",
      "2: y",
      "3: end if",
    ]),
    // (a file of the author's that has the name alone: 5 Errors, the listing lost)
    (&copy, Some(&foreign), &[
      "Require: z",
      "1: if x then",
      "2: y",
      "3: end if",
    ]),
  ] {
    let mut files = vec![("ouralgorithmic.sty", text.as_str())];
    files.extend(beside.map(|text| ("algorithmic.sty", text.as_str())));
    let (log, xml) = convert_files_with(tex, &files, Some("ar5iv.sty"));
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_eq!(listing_lines(&xml), lines, "{xml}");
  }
}

/// An author's package that declares a bound name and redefines one of its texts is no copy by that: the paper's own file of the
/// name is read too. Taken for a copy by its names, it stood for that file, and `\mine` was undefined.
#[test]
fn an_authors_package_of_a_bound_name_leaves_the_papers_file_of_that_name_its_place() {
  if !check_requirements(&["algorithmic.sty"]) {
    return;
  }
  let tex = r"\documentclass{article}
\usepackage{my}
\usepackage{algorithmic}
\begin{document}
\Need z\step x\fin \mine
\end{document}
";
  let authors = r"\ProvidesPackage{algorithmic}
\newcommand\algorithmicrequire{Mine}
\newcommand\Need{\algorithmicrequire: }
\newcommand\step{\par STEP }
\newcommand\fin{FIN}
";
  let own = "\\ProvidesPackage{algorithmic}\n\\newcommand\\mine{own}\n";
  let files = [("my.sty", authors), ("algorithmic.sty", own)];
  let (log, xml) = convert_files_with(tex, &files, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 0, "{log}");
  assert!(xml.contains("Mine: z") && xml.contains("FINown"), "{xml}");
}

/// A renamed amsthm with two lines moved sets the theorem upright and the definition italic, as TeX: the binding alone did the reverse.
#[test]
fn a_renamed_amsthm_with_lines_moved_sets_its_own_fonts() {
  if !check_requirements(&["amsthm.sty"]) {
    return;
  }
  let tex = r"\documentclass{article}
\usepackage{ourthm}
\newtheorem{thm}{Theorem}
\theoremstyle{definition}\newtheorem{defn}[thm]{Definition}
\begin{document}
\begin{thm}Body words.\end{thm}\begin{defn}Def words.\end{defn}
\end{document}
";
  // (`\itshape` stands in `\th@plain` alone, before `\th@definition` and `\th@remark`)
  let copy = renamed("amsthm", "ourthm", "");
  let (upright, italic) = ("\\normalfont % body font", "\\itshape % body font");
  let (head, definition) = copy
    .split_once("\\def\\th@definition{%")
    .expect("the definition style");
  let copy = format!(
    "{}\\def\\th@definition{{%{}",
    head.replace(italic, upright),
    definition.replacen(upright, italic, 1)
  );
  let (log, xml) = convert_files_with(tex, &[("ourthm.sty", &copy)], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    piece(&xml, "<p xml:id=\"Thmthm1.p1.1\"", "</p>"),
    r#"<p xml:id="Thmthm1.p1.1">Body words.</p>"#
  );
  assert_eq!(
    piece(&xml, "<p xml:id=\"Thmthm2.p1.1\"", "</p>"),
    r#"<p xml:id="Thmthm2.p1.1"><text font="italic" xml:id="Thmthm2.p1.1.1">Def words.</text></p>"#
  );
}

/// The copy's date is its own, read or not; a line of its own has it read, and so has a declaration only its run can tell.
#[test]
fn a_renamed_copy_keeps_its_date_and_its_own_line_is_read() {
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
  let left = "thesistable.sty has the code lines of longtable.sty";
  let read = "thesistable.sty is read after the longtable.sty binding";
  for (own, date, says, extra) in [
    ("", "1997/01/02 ours", left, "Nothing."),
    (
      "\\def\\fileversion{v4}",
      "1997/01/02\\space\\fileversion",
      left,
      "Nothing.",
    ),
    (
      "",
      "\\@ifundefined{ZZ}{1997/01/02}{\\ZZ} ours",
      read,
      "Nothing.",
    ),
    (
      "\\newcommand\\extra{After it.}",
      "1997/01/02 ours",
      read,
      "After it.",
    ),
  ] {
    let copy = renamed("longtable", "thesistable", own);
    let (declared, code) = copy
      .split_once("\\ProvidesPackage{thesistable}")
      .expect("its declaration");
    let (_, code) = code.split_once(']').expect("its date");
    let copy = format!("{declared}\\ProvidesPackage{{thesistable}}[{date}]{code}");
    let (log, xml) = convert_files_with(tex, &[("thesistable.sty", &copy)], Some("ar5iv.sty"));
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert!(log.contains(says), "{date}: {log}");
    assert_eq!(
      piece(&xml, "<p ", "</p>"),
      format!(r#"<p xml:id="p1.1">Later, older. {extra}</p>"#)
    );
  }
}
