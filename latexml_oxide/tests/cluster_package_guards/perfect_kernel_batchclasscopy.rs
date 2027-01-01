//! CLASSCOPY: a class the paper ships under a name of its own, which its docstrip header says is one of our bound classes, is
//! read as that class (`latexml_core::binding::own_file`, OD #1560). Each class here is TeX Live's own file, renamed.
use latexml::util::test::{check_requirements, convert_files_with};
use latexml_core::binding::own_file::tree_text;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// TeX Live's `class`.cls under the name `name`, `header` in place of its first comment lines.
fn renamed(class: &str, name: &str, header: &str) -> String {
  let text = tree_text(&format!("{class}.cls")).expect("TeX Live's class");
  let code = text.find("\\NeedsTeXFormat").expect("its first code line");
  let declared = format!("\\ProvidesClass{{{class}}}");
  assert!(text.contains(&declared), "{class}.cls declares itself");
  format!("{header}{}", &text[code..]).replace(&declared, &format!("\\ProvidesClass{{{name}}}"))
}

/// The front matter of `xml`: from its first `<creator` to its first section, without the indentation, a no-break or em space as a space.
fn front_matter(xml: &str) -> String {
  let from = xml.find("<creator").expect("a creator");
  let to = xml.find("<section").expect("a section");
  let lines: String = xml[from..to].lines().map(str::trim).collect();
  lines.replace(['\u{a0}', '\u{2003}'], " ")
}

/// How the first citation of `xml` prints (what stands before its `<bibref`) and the number of its first subsection in a reference.
fn formats(xml: &str) -> (String, String) {
  let between = |from: &str, start: &str, end: &str| {
    let after = xml
      .split_once(from)
      .expect(from)
      .1
      .split_once(start)
      .expect(start)
      .1;
    after.split_once(end).expect(end).0.to_string()
  };
  (
    between("<cite", ">", "<bibref"),
    between("<subsection", "role=\"refnum\">", "<"),
  )
}

/// The dates and classifications of `xml`, whole.
fn stated(xml: &str) -> Vec<&str> {
  let lines = xml.lines().map(str::trim);
  lines
    .filter(|line| line.starts_with("<date") || line.starts_with("<classification"))
    .collect()
}

/// jasatex.cls (1009.5642) lists the sources REVTeX 4 shares with it, bioeng.cls (q-bio0509014) says it is revtex4.cls.
/// Read raw, each erred (`\AU@opr`), repeated the names in a third creator and lost every affiliation.
#[test]
fn a_renamed_revtex_class_keeps_its_front_matter() {
  if !check_requirements(&["revtex4.cls"]) {
    return;
  }
  let tex = r"\documentclass[aps]{jasacopy}
\begin{document}
\title{A title}
\author{Ann Able}
\affiliation{Univ One, Town}
\email{ann@one.fr}
\author{Bob Baker}
\affiliation{Univ Two, City}
\begin{abstract}
Words.
\end{abstract}
\pacs{43.60.Sx}
\maketitle
\section{One}
See \cite{fo} and \ref{s}.
\subsection{Two}\label{s}
Body.
\begin{thebibliography}{9}\bibitem{fo} L. Foldy (1945).\end{thebibliography}
\end{document}
";
  let front = concat!(
    r#"<creator role="author"><personname>Ann Able</personname>"#,
    r#"<contact name="Affiliation: " role="affiliation">Univ One, Town</contact>"#,
    r#"<contact name="Email: " role="email"><text font="typewriter" xml:id="id1">ann@one.fr</text></contact></creator>"#,
    r#"<creator before="  " role="author"><personname>Bob Baker</personname>"#,
    r#"<contact name="Affiliation: " role="affiliation">Univ Two, City</contact></creator>"#,
    r#"<abstract inlist="toc" name="Abstract" xml:id="abstract1"><p xml:id="abstract1.1">Words.</p></abstract>"#,
    r#"<classification name="PACS: " scheme="pacs">43.60.Sx</classification>"#,
  );
  for header in [
    "%%\n%% This is file `jasacopy.cls',\n%% generated with the docstrip utility.\n%%\n%% The original source files were:\n\
     %%\n%% JasaCopy.dtx  (with options: `class-pre')\n%% ltxutil.dtx  (with options: `ltxutil-krn')\n\
     %% ltxgrid.dtx  (with options: `ltxgrid-krn')\n",
    "%%\n%% This is file `revtex4.cls',\n%% generated with the docstrip utility.\n",
  ] {
    let class = renamed("revtex4", "jasacopy", header);
    let (log, xml) = convert_files_with(tex, &[("jasacopy.cls", &class)], Some("ar5iv.sty"));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{header}{log}"
    );
    assert_eq!(front_matter(&xml), front, "{header}");
    assert_eq!(formats(&xml), ("[".into(), "I\u{2009}A".into()), "{header}");
  }
}

/// jasatex.cls:6232-6243 sets superscript citations in its document hook, `:5142` a point in the reference to a subsection (1207.5618):
/// a copy's own lines win over the binding, under its own name or the original's; the document's own come after them.
#[test]
fn a_copy_sets_the_citations_and_numbers_its_original_does_not() {
  if !check_requirements(&["revtex4.cls"]) {
    return;
  }
  let hook = "\\appdef\\class@documenthook{\\@ifxundefined\\nosuch{\\bibpunct{\\unskip}{}{,}{s}{}{,}}{\\bibpunct{<}{>}{;}{n}{,}{,}}}\n";
  // (the arabic `\thesection` stands in the original too, for an option of it: revtex4.cls:6059)
  let numbers =
    "\\AtBeginDocument{\\def\\thesection{\\arabic{section}}\\def\\p@subsection{\\thesection-}}\n";
  let round = "\\AtBeginDocument{\\setcitestyle{numbers,round}}\n";
  let sup = "<sup xml:id=\"S1.p1.1.1\">";
  // (the original's option empties `\p@subsection` in its `\AtEndOfClass` code, after the copy's own line)
  for (declared, options, own_lines, preamble, expected) in [
    ("jasacopy", "", hook, "", (sup, "I.A")),
    ("revtex4", "", hook, "", (sup, "I.A")),
    ("jasacopy", "", hook, round, ("(", "I.A")),
    ("jasacopy", "", numbers, "", ("[", "1-A")),
    ("jasacopy", "[secnumarabic]", "", "", ("[", "1.1")),
  ] {
    let header = "%%\n%% This is file `revtex4.cls',\n%% generated with the docstrip utility.\n";
    let class = renamed("revtex4", declared, header);
    let (point, thin) = (
      "{\\thesection.}",
      "\\def\\p@subsection     {\\thesection\\,}",
    );
    assert!(class.contains(thin), "revtex4's reference to a subsection");
    let class = class
      .replace(thin, &format!("\\def\\p@subsection     {point}"))
      .replace("\n\\endinput", &format!("\n{own_lines}\\endinput"));
    let tex = format!(
      "\\documentclass{options}{{jasacopy}}\n{preamble}\\begin{{document}}\n\\title{{A title}}\\author{{Ann Able}}\\maketitle\n\\section{{One}}\n\
       See \\cite{{fo}} and \\ref{{s}}.\n\\subsection{{Two}}\\label{{s}}\nBody.\n\
       \\begin{{thebibliography}}{{9}}\\bibitem{{fo}} L. Foldy (1945).\\end{{thebibliography}}\n\\end{{document}}\n"
    );
    let (log, xml) = convert_files_with(&tex, &[("jasacopy.cls", &class)], Some("ar5iv.sty"));
    assert_eq!(error_count(&log), 0, "{declared} {own_lines}: {log}");
    let (cite, number) = formats(&xml);
    assert_eq!(
      (cite.as_str(), number.as_str()),
      expected,
      "{declared} {own_lines}{preamble}"
    );
  }
}

/// amsart.cls:690, :711's placeholder copyright and codes, which it prints for no paper without a `\publname`, are not the paper's
/// (0907.1858, 1806.05309, 1608.04963; declared amsart: 0706.3729); a journal's own copyright, or the document's, is.
#[test]
fn a_copys_placeholders_are_not_the_papers() {
  let header = "%%\n%% This is file `amsart.cls',\n%% generated with the docstrip utility.\n";
  let journal = "\\def\\publname{JOURNAL OF COPIES}\n\\copyrightinfo{2010}{The Copy Society}\n";
  let codes = "\\copyrightinfo{2011}{Ann Able}\\PII{S 12}\n";
  for (declared, own_lines, document, expected) in [
    ("kepcopy", "", "", vec![]),
    ("amsart", "", "", vec![]),
    ("kepcopy", journal, "", vec![
      "<date name=\"©\" role=\"copyright\">2010, The Copy Society</date>",
    ]),
    ("kepcopy", "", codes, vec![
      "<date name=\"©\" role=\"copyright\">2011, Ann Able</date>",
      "<classification name=\"Classification:\u{a0}\" scheme=\"PII\">S 12</classification>",
    ]),
  ] {
    // (one of the codes changed, as 0907.1858's kepart2010.cls has it)
    let class = renamed("amsart", declared, header);
    let (code, end) = (
      "\\PII{S \\ISSN(XX)0000-0}",
      "\\if@compatibility \\else\\endinput\\fi",
    );
    assert!(
      class.contains(code) && class.contains(end),
      "amsart's lines"
    );
    let class = class
      .replace(code, "\\PII{S XXXX-XXXX(XX)0000-0}")
      .replace(end, &format!("{own_lines}{end}"));
    let tex = format!(
      "\\documentclass{{kepcopy}}\n\\begin{{document}}\n\\title{{A title}}\\author{{Ann Able}}\n{document}\\maketitle\n\\section{{One}}\nBody.\n\\end{{document}}\n"
    );
    let (log, xml) = convert_files_with(&tex, &[("kepcopy.cls", &class)], Some("ar5iv.sty"));
    assert_eq!(error_count(&log), 0, "{declared} {own_lines}: {log}");
    assert_eq!(stated(&xml), expected, "{declared} {own_lines}{document}");
  }
}

/// amsart under another name (0907.1858, 1608.04963) keeps its subject classes, also under a name that begins with another
/// bound class's (1605.04053's articlestyle.cls); with a title page of its own (0905.0819) it is read as itself, its words kept.
#[test]
fn a_class_is_the_one_its_header_names_unless_it_sets_its_own_title_page() {
  let header = "%%\n%% This is file `amsart.cls',\n%% generated with the docstrip utility.\n";
  let subjects = "<classification name=\"2020 Mathematics Subject Classification:\u{a0}\" scheme=\"2020 Mathematics Subject Classification\">11A41</classification>";
  let own_line = "\\def\\@maketitle{%\n  \\noindent Journal of Copies\\par";
  for (name, own_title_page) in [
    ("kepcopy", false),
    ("articlecopy", false),
    ("kepcopy", true),
  ] {
    let mut class = renamed("amsart", name, header);
    if own_title_page {
      assert!(class.contains("\\def\\@maketitle{%"), "amsart's title page");
      class = class.replace("\\def\\@maketitle{%", own_line);
    }
    let tex = format!(
      "\\documentclass{{{name}}}\n\\begin{{document}}\n\\title{{A title}}\n\\author{{Ann Able}}\n\\address{{Univ One, Town}}\n\
       \\subjclass[2020]{{11A41}}\n\\maketitle\n\\section{{One}}\nBody.\n\\end{{document}}\n"
    );
    let file = format!("{name}.cls");
    let (log, xml) = convert_files_with(&tex, &[(&file, &class)], Some("ar5iv.sty"));
    assert_eq!(error_count(&log), 0, "{name} {own_title_page}: {log}");
    assert_eq!(
      (xml.contains(subjects), xml.contains("Journal of Copies")),
      (!own_title_page, own_title_page),
      "{name} {own_title_page}: {xml}"
    );
    assert!(xml.contains("<personname>Ann Able</personname>"), "{xml}");
  }
}

/// acmart.cls:3376's document hook loops over `\@tempa`, where manyfoot (:797-801) leaves a `\thefootnote…`: read for the formats the
/// copy states, and it states none, it costs a renamed acmart neither its page (2606.30338) nor a false Warning (2609.02106).
#[test]
fn a_renamed_acmart_keeps_its_page() {
  if !check_requirements(&["acmart.cls", "manyfoot.sty"]) {
    return;
  }
  let header = "%%\n%% This is file `acmart.cls',\n%% generated with the docstrip utility.\n";
  let class = renamed("acmart", "acmcopy", header);
  let tex = r"\documentclass[sigconf]{acmcopy}
\begin{document}
\title{A title}\author{Ann Able}\affiliation{\institution{Univ One}\country{Town}}
\maketitle
\section{One}
Words.
\end{document}
";
  let (log, xml) = convert_files_with(tex, &[("acmcopy.cls", &class)], Some("ar5iv.sty"));
  assert_eq!(
    (error_count(&log), log.contains("open groups")),
    (0, false),
    "{log}"
  );
  assert_eq!(
    (
      xml.matches("<creator ").count(),
      xml.contains("<personname>Ann Able</personname>"),
      xml.contains(">Words.</p>")
    ),
    (1, true, true),
    "{xml}"
  );
}
