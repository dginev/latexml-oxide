//! GLSPOSTDOT: a glossary's style prints `\glspostdescription` after each entry's description (glossaries.sty:305-309,
//! a period unless `nopostdot`), which the glossary list never printed (Perl glossaries.sty.ltxml:107-123,
//! MakeIndex.pm:479-481; OXIDIZED_DESIGN_DIVERGENCES #1180). Witnesses 2311.07621 (ar5iv #419), 1401.6718, 2510.21368;
//! 2510.09447 renews it to empty, 2005.10027 passes `nopostdot`.
use latexml::util::test::{check_requirements, loads, warning_count};

use crate::perfect_kernel_batch46::{convert_html, error_count};

/// The `<dd>` of each listed entry, as HTML.
fn descriptions(html: &str) -> Vec<String> {
  let re = regex::Regex::new(r"(?s)<dd[^>]*>(.*?)</dd>").unwrap();
  re.captures_iter(html)
    .map(|c| c[1].trim().to_string())
    .collect()
}

fn glossary(preamble: &str, entries: &str, body: &str) -> String {
  format!(
    "\\documentclass{{article}}\n{preamble}\n\\makeglossaries\n\
\\newglossaryentry{{cat}}{{name=cat,description={{a small animal}}}}\n\
\\newglossaryentry{{dog}}{{name=dog,description={{a loyal animal}}}}\n{entries}\n\
\\begin{{document}}\n\\gls{{cat}} and \\gls{{dog}}.\n{body}\n\\end{{document}}\n"
  )
}

/// The post-description follows each description as pdflatex + makeglossaries prints it (each row checked there,
/// 0 errors but the erring style's one): the package's and the call's `nopostdot`, glossaries-extra's default
/// (`nopostdot`) and `postdot`, a renewal (empty, `;`), the list's style (`long3col` prints none; one that errs is no
/// answer), `\nopostdesc` and `\glsxtrnopostpunc` in one entry, and the font the list is printed in, which the
/// descriptions do not carry. An empty description keeps no lone period (pdflatex prints one). nomencl's list, the
/// other list MakeIndex builds, is unchanged.
#[test]
fn glossary_descriptions_end_with_the_post_description() {
  if !check_requirements(loads::GLOSSARIES_EXTRA) {
    return;
  }
  let dots = ["a small animal.", "a loyal animal."];
  let none = ["a small animal", "a loyal animal"];
  let plain = r"\usepackage{glossaries}";
  let rows: Vec<(&str, String, Vec<&str>)> = vec![
    ("default", glossary(plain, "", r"\printglossaries"), dots.to_vec()),
    ("package nopostdot", glossary(r"\usepackage[nopostdot]{glossaries}", "", r"\printglossaries"), none.to_vec()),
    ("call nopostdot", glossary(plain, "", r"\printglossary[nopostdot]"), none.to_vec()),
    (
      "call nopostdot=false",
      glossary(r"\usepackage[nopostdot]{glossaries}", "", r"\printglossary[nopostdot=false]"),
      dots.to_vec(),
    ),
    ("glossaries-extra", glossary(r"\usepackage{glossaries-extra}", "", r"\printglossaries"), none.to_vec()),
    (
      "glossaries-extra postdot",
      glossary(r"\usepackage[postdot]{glossaries-extra}", "", r"\printglossaries"),
      dots.to_vec(),
    ),
    (
      "renewed empty",
      glossary(plain, "", r"\renewcommand*{\glspostdescription}{}\printglossaries"),
      none.to_vec(),
    ),
    (
      "renewed semicolon",
      glossary(plain, "", r"\renewcommand*{\glspostdescription}{;}\printglossaries"),
      vec!["a small animal;", "a loyal animal;"],
    ),
    ("style long3col", glossary(plain, "", r"\printglossary[style=long3col]"), none.to_vec()),
    // the list is not set in its style: one that errs (pdflatex: `\glossarystyle` undefined, 1409.6985) raises
    // nothing here, as before, and keeps the period
    (
      "erring style",
      glossary(plain, r"\newglossarystyle{two}{\glossarystyle{list}}", r"\printglossary[style=two]"),
      dots.to_vec(),
    ),
    (
      "nopostdesc",
      glossary(plain, r"\newglossaryentry{eel}{name=eel,description={a long fish\nopostdesc}}", r"\gls{eel}\printglossaries"),
      vec!["a small animal.", "a loyal animal.", "a long fish"],
    ),
    (
      "glsxtrnopostpunc",
      glossary(
        r"\usepackage[postdot]{glossaries-extra}",
        r"\newglossaryentry{eel}{name=eel,description={a long fish\glsxtrnopostpunc}}",
        r"\gls{eel}\printglossaries",
      ),
      vec!["a small animal.", "a loyal animal.", "a long fish"],
    ),
    (
      "empty description",
      glossary(plain, r"\newglossaryentry{yak}{name=yak,description={}}", r"\gls{yak}\printglossaries"),
      vec!["a small animal.", "a loyal animal.", ""],
    ),
    ("list font", glossary(plain, "", r"{\small\sffamily\printglossaries}"), dots.to_vec()),
    (
      "nomencl",
      "\\documentclass{article}\n\\usepackage{nomencl}\n\\makenomenclature\n\\begin{document}\n\
Text \\nomenclature{$c$}{speed of light}\\nomenclature{$h$}{Planck constant}.\n\\printnomenclature\n\\end{document}\n"
        .to_string(),
      vec!["speed of light", "Planck constant"],
    ),
  ];
  for (name, tex, expected) in rows {
    let (stderr, html) = convert_html(&tex);
    assert_eq!(
      (error_count(&stderr), warning_count(&stderr)),
      (0, 0),
      "{name}: {stderr}"
    );
    assert_eq!(descriptions(&html), expected, "{name}: {html}");
    assert!(
      !html.contains("postdescription"),
      "{name}: the carrier is removed: {html}"
    );
  }
}
