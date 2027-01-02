//! AUTHORBOXES: boxes side by side in an author block are the columns `\and` makes (latex.ltx:17219-17222), by box and by what
//! stands between two (`observer/resolver/lines.rs` `box_columns`). The other shapes are `% row:` lines (repros
//! `sectioning-frontmatter/author_boxes_*`).
use super::{perfect_kernel_batch46::error_count, perfect_kernel_batch84b::creators};

const PEOPLE: [[&str; 3]; 4] = [
  ["Ann Able", "University of Alpha", "ann@a.edu"],
  ["Bob Baker", "University of Beta", "bob@b.edu"],
  ["Cat Cole", "University of Gamma", "cat@c.edu"],
  ["Dan Drake", "University of Delta", "dan@d.edu"],
];

/// Each box and each separator once; every address and school with the author of its own box, no other author. pdflatex: 0
/// errors, each column as written.
#[test]
fn each_box_keeps_its_own_lines() {
  let tabular = (r"\begin{tabular}[t]{c}", r"\end{tabular}");
  let minipage = (r"\begin{minipage}[t]{3.6cm}\centering ", r"\end{minipage}");
  let parbox = (r"\parbox[t]{3.6cm}{\centering ", "}");
  let makecell = (r"\makecell[t]{", "}");
  let vtop = (r"\vtop{\hsize=3.6cm\centering ", "}");
  // (the box; before the first box, between two, after the last; between the two rows of four)
  let shapes = [
    (tabular, ["", r"\hspace{1cm}", ""], None),
    (parbox, ["", r"\hfill ", ""], None),
    (minipage, ["", r"\quad ", ""], None),
    (vtop, ["", "\n", ""], None),
    (tabular, ["", r"\\[1ex] ", ""], None),
    (
      makecell,
      [r"\begin{tabular}{ccc}", " & ", r"\end{tabular}"],
      None,
    ),
    (minipage, ["", r"\hspace{1cm}", ""], Some(r"\\[2ex] ")),
    (
      parbox,
      [r"\begin{tabular}{cc}", " & ", r"\end{tabular}"],
      Some(r"\\[2ex] "),
    ),
  ];
  let mut wrong = Vec::new();
  for ((open, close), [first, between, last], rows) in shapes {
    let people = if rows.is_some() {
      &PEOPLE[..]
    } else {
      &PEOPLE[..3]
    };
    let mut block = first.to_string();
    for (n, person) in people.iter().enumerate() {
      block.push_str(match rows {
        _ if n == 0 => "",
        Some(row) if n == 2 => row,
        _ => between,
      });
      block.push_str(&format!("{open}{}{close}", person.join(r"\\ ")));
    }
    block.push_str(last);
    let tex = format!(
      "\\documentclass{{article}}\\usepackage{{makecell}}\n\\title{{T}}\n\\author{{{block}}}\n\\begin{{document}}\n\\maketitle\nText.\n\\end{{document}}\n"
    );
    let (log, xml) = latexml::util::test::convert_with(&tex, Some("ar5iv.sty"));
    let expected: Vec<Vec<String>> = people
      .iter()
      .map(|[name, school, address]| {
        vec![
          name.to_string(),
          format!("affiliation={school}"),
          format!("email={address}"),
        ]
      })
      .collect();
    let found = creators(&xml);
    if found != expected || error_count(&log) != 0 {
      wrong.push(format!("{block}\n  {found:?}"));
    }
  }
  assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
