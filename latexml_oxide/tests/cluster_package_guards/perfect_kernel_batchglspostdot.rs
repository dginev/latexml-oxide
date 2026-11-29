//! GLSPOSTDOT: a glossary's style prints `\glspostdescription` after each entry's description (glossaries.sty:305-309,
//! a period unless `nopostdot`), which the glossary list never printed (Perl glossaries.sty.ltxml:107-123,
//! MakeIndex.pm:479-481; OXIDIZED_DESIGN_DIVERGENCES #1180). Witnesses 2311.07621 (ar5iv #419), 1401.6718, 2510.21368;
//! 2510.09447 renews it to empty, 2005.10027 passes `nopostdot`.
use latexml::util::test::{check_requirements, loads, warning_count};

use crate::perfect_kernel_batch46::{convert_html_with, error_count};

/// The `<dd>` of each listed entry, as HTML.
fn descriptions(html: &str) -> Vec<String> {
  let re = regex::Regex::new(r"(?s)<dd[^>]*>(.*?)</dd>").unwrap();
  re.captures_iter(html)
    .map(|c| c[1].trim().to_string())
    .collect()
}

/// A guard row: its name, document, descriptions, (errors, warnings) and preload.
type Row<'a> = (&'a str, String, Vec<&'a str>, (usize, usize), &'a str);

fn glossary(preamble: &str, entries: &str, body: &str) -> String {
  format!(
    "\\documentclass{{article}}\n{preamble}\n\\makeglossaries\n\
\\newglossaryentry{{cat}}{{name=cat,description={{a small animal}}}}\n\
\\newglossaryentry{{dog}}{{name=dog,description={{a loyal animal}}}}\n{entries}\n\
\\begin{{document}}\n\\gls{{cat}} and \\gls{{dog}}.\n{body}\n\\end{{document}}\n"
  )
}

/// The post-description follows each description as pdflatex + makeglossaries prints it (each row checked there, with
/// its `!` count): the package's and the call's `nopostdot`, glossaries-extra's default (`nopostdot`) and `postdot`, a
/// renewal (empty, `;`, one with its own font, one with a leading space), `\nopostdesc` and `\glsxtrnopostpunc` in one
/// entry, an empty description (a lone period, as pdflatex), and the font the list is printed in, which the
/// descriptions do not carry. The list's style decides: one whose `\glossentry` calls it, directly (`super`) or
/// through a helper (`tree*`, a user `\mydesc`, glossaries-extra's stylemods `list` and glossary-longextra's
/// `long-name-desc`), prints it; `long3col`, `long4col`, `altlong4col`, `super3col` and `listdotted` print none;
/// a style that errs while applied (an undefined one, 1409.6985's `\glossarystyle`) raises pdflatex's Error and
/// leaves the list in its style, while one that only warns is still read. nomencl's list, the other list MakeIndex
/// builds, is unchanged.
#[test]
fn glossary_descriptions_end_with_the_post_description() {
  if !check_requirements(loads::GLOSSARIES_EXTRA) {
    return;
  }
  let dots = ["a small animal.", "a loyal animal."];
  let none = ["a small animal", "a loyal animal"];
  let plain = r"\usepackage{glossaries}";
  let raw = "--preload=[rawstyles,rawclasses]latexml.sty";
  let rows: Vec<Row> = vec![
    ("default", glossary(plain, "", r"\printglossaries"), dots.to_vec(), (0, 0), raw),
    (
      "package nopostdot",
      glossary(r"\usepackage[nopostdot]{glossaries}", "", r"\printglossaries"),
      none.to_vec(),
      (0, 0),
      raw,
    ),
    ("call nopostdot", glossary(plain, "", r"\printglossary[nopostdot]"), none.to_vec(), (0, 0), raw),
    (
      "call nopostdot=false",
      glossary(r"\usepackage[nopostdot]{glossaries}", "", r"\printglossary[nopostdot=false]"),
      dots.to_vec(),
      (0, 0),
      raw,
    ),
    ("glossaries-extra", glossary(r"\usepackage{glossaries-extra}", "", r"\printglossaries"), none.to_vec(), (0, 0), raw),
    (
      "glossaries-extra postdot",
      glossary(r"\usepackage[postdot]{glossaries-extra}", "", r"\printglossaries"),
      dots.to_vec(),
      (0, 0),
      raw,
    ),
    (
      "renewed empty",
      glossary(plain, "", r"\renewcommand*{\glspostdescription}{}\printglossaries"),
      none.to_vec(),
      (0, 0),
      raw,
    ),
    (
      "renewed semicolon",
      glossary(plain, "", r"\renewcommand*{\glspostdescription}{;}\printglossaries"),
      vec!["a small animal;", "a loyal animal;"],
      (0, 0),
      raw,
    ),
    // a renewal's own font and its leading space are kept; under ar5iv's preload the carrier's ids are not
    (
      "renewed with markup",
      glossary(
        plain,
        "",
        "\\renewcommand*{\\glspostdescription}{\\textbf{!}}\\printglossary[title=A]\n\
\\renewcommand*{\\glspostdescription}{\\ \\textit{(cf.)}}\\printglossary[title=B]",
      ),
      vec![
        r#"a small animal<span class="ltx_text ltx_font_bold">!</span>"#,
        r#"a loyal animal<span class="ltx_text ltx_font_bold">!</span>"#,
        r#"a small animal <span class="ltx_text ltx_font_italic">(cf.)</span>"#,
        r#"a loyal animal <span class="ltx_text ltx_font_italic">(cf.)</span>"#,
      ],
      (0, 0),
      "--preload=ar5iv.sty",
    ),
    (
      "styles printing none",
      glossary(
        plain,
        "",
        "\\printglossary[style=long3col,title=A]\n\\printglossary[style=long4col,title=B]\n\
\\printglossary[style=altlong4col,title=C]\n\\printglossary[style=super3col,title=D]\n\
\\printglossary[style=listdotted,title=E]",
      ),
      none.repeat(5),
      (0, 0),
      raw,
    ),
    (
      "styles printing it, directly or through a helper",
      glossary(
        plain,
        "\\newcommand{\\mydesc}[1]{\\glossentrydesc{#1}\\glspostdescription}\n\
\\newglossarystyle{mine}{\\setglossarystyle{list}\
\\renewcommand*{\\glossentry}[2]{\\item[\\glossentryname{##1}] \\mydesc{##1}\\space ##2}}",
        "\\printglossary[style=super,title=A]\n\\printglossary[style=tree*,title=B]\n\
\\printglossary[style=mine,title=C]",
      ),
      dots.repeat(3),
      (0, 0),
      raw,
    ),
    (
      "stylemods list",
      glossary(r"\usepackage[stylemods,postdot]{glossaries-extra}", "", r"\printglossaries"),
      dots.to_vec(),
      (0, 0),
      raw,
    ),
    (
      "longextra long-name-desc",
      glossary(
        "\\usepackage[postdot]{glossaries-extra}\n\\usepackage{glossary-longextra}",
        "",
        r"\printglossary[style=long-name-desc]",
      ),
      dots.to_vec(),
      (0, 0),
      raw,
    ),
    // pdflatex: `! Undefined control sequence` (`\glossarystyle`) and `! Package glossaries Error: Glossary style
    // `mcolindex' undefined`; the lists keep the period
    (
      "erring styles",
      glossary(
        plain,
        r"\newglossarystyle{two}{\glossarystyle{list}}",
        "\\printglossary[style=two,title=A]\n\\printglossary[style=mcolindex,title=B]",
      ),
      dots.repeat(2),
      (2, 0),
      raw,
    ),
    // pdflatex: `! Package glossaries Error: Glossary style `nosuch' undefined`; the list stays in the current style,
    // `long3col`, which prints no period
    (
      "erring style over long3col",
      glossary(plain, r"\setglossarystyle{long3col}", r"\printglossary[style=nosuch]"),
      none.to_vec(),
      (1, 0),
      raw,
    ),
    // a style that only warns while applied (pdflatex: the one Warning) is read: `long3col` prints none
    (
      "warning style",
      glossary(
        plain,
        r"\newglossarystyle{quiet}{\setglossarystyle{long3col}\PackageWarning{mine}{a warning}}",
        r"\printglossary[style=quiet]",
      ),
      none.to_vec(),
      (0, 1),
      raw,
    ),
    (
      "nopostdesc",
      glossary(plain, r"\newglossaryentry{eel}{name=eel,description={a long fish\nopostdesc}}", r"\gls{eel}\printglossaries"),
      vec!["a small animal.", "a loyal animal.", "a long fish"],
      (0, 0),
      raw,
    ),
    (
      "glsxtrnopostpunc",
      glossary(
        r"\usepackage[postdot]{glossaries-extra}",
        r"\newglossaryentry{eel}{name=eel,description={a long fish\glsxtrnopostpunc}}",
        r"\gls{eel}\printglossaries",
      ),
      vec!["a small animal.", "a loyal animal.", "a long fish"],
      (0, 0),
      raw,
    ),
    (
      "empty description",
      glossary(plain, r"\newglossaryentry{yak}{name=yak,description={}}", r"\gls{yak}\printglossaries"),
      vec!["a small animal.", "a loyal animal.", "."],
      (0, 0),
      raw,
    ),
    ("list font", glossary(plain, "", r"{\small\sffamily\printglossaries}"), dots.to_vec(), (0, 0), raw),
    (
      "nomencl",
      "\\documentclass{article}\n\\usepackage{nomencl}\n\\makenomenclature\n\\begin{document}\n\
Text \\nomenclature{$c$}{speed of light}\\nomenclature{$h$}{Planck constant}.\n\\printnomenclature\n\\end{document}\n"
        .to_string(),
      vec!["speed of light", "Planck constant"],
      (0, 0),
      raw,
    ),
  ];
  let ids = regex::Regex::new(r#"id="glo\.(?:main|acronym)[a-z]*\.[0-9]"#).unwrap();
  for (name, tex, expected, counts, preload) in rows {
    let (stderr, html) = convert_html_with(&tex, preload);
    assert_eq!(
      (error_count(&stderr), warning_count(&stderr)),
      counts,
      "{name}: {stderr}"
    );
    assert_eq!(descriptions(&html), expected, "{name}: {html}");
    assert!(
      !html.contains("postdescription"),
      "{name}: the carrier is removed: {html}"
    );
    // nor do its ids (`glo.main.1.1` under ar5iv's preload) come back with the copies
    assert_eq!(ids.captures_iter(&html).count(), 0, "{name}: {html}");
  }
}
