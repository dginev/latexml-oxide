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
Body.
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
