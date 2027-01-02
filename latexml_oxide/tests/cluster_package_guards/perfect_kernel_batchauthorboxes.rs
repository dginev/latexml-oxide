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

/// Each row's class, author block and the creators expected, in order; pdflatex: 0 errors on each row.
type Row<'a> = (&'a str, &'a str, &'a [&'a [&'a str]]);

fn wrong_rows(rows: &[Row]) -> String {
  let mut wrong = Vec::new();
  for (class, block, expected) in rows {
    let tex = format!(
      "\\documentclass{{{class}}}\\usepackage{{makecell}}\n\\title{{T}}\n\\author{{{block}}}\n\\begin{{document}}\n\\maketitle\nText.\n\\end{{document}}\n"
    );
    let (log, xml) = latexml::util::test::convert_with(&tex, Some("ar5iv.sty"));
    let found = creators(&xml);
    if found != *expected || error_count(&log) != 0 {
      wrong.push(format!("{block}\n  {found:?}"));
    }
  }
  wrong.join("\n")
}

/// Boxes below names are the names' places, whatever their words; below a line of addresses or of a school they are read
/// through, as without boxes; an address in each that spells its first line makes them people's (the last two rows).
#[test]
fn boxes_under_names() {
  let places: &[&str] = &[
    "affiliation=Google Brain Mountain View",
    "affiliation=Inria Paris Paris, France",
  ];
  let (ann, bob) = (
    [&["Ann Able"], places].concat(),
    [&["Bob Baker"], places].concat(),
  );
  let wrong = wrong_rows(&[
    (
      "article",
      r"Ann Able and Bob Baker\\ \begin{tabular}[t]{c}Google Brain\\ Mountain View\end{tabular}\quad \begin{tabular}[t]{c}Inria Paris\\ Paris, France\end{tabular}",
      &[&ann, &bob],
    ),
    (
      "llncs",
      r"Ann Able \and Bob Baker\\ \begin{minipage}{5cm}\centering Google Brain\\ Mountain View\end{minipage}\hfill \begin{minipage}{5cm}\centering Inria Paris\\ Paris, France\end{minipage}",
      &[&ann, &bob],
    ),
    // (a blank line, and a font of its own)
    (
      "article",
      r"Ann Able, Bob Baker\\ \\ \parbox[t]{5cm}{\centering \textbf{Google Brain}\\ Mountain View}\quad \parbox[t]{5cm}{\centering \textbf{Inria Paris}\\ Paris, France}",
      &[&ann, &bob],
    ),
    (
      "article",
      r"Ann Able\\ Univ X\and Bob Baker\\ \begin{tabular}[t]{c}Computer Science\\ Stanford University\end{tabular}\quad \begin{tabular}[t]{c}Applied Mathematics\\ Brown University\end{tabular}",
      &[&["Ann Able", "affiliation=Univ X"], &[
        "Bob Baker",
        "affiliation=Computer Science Stanford University",
        "affiliation=Applied Mathematics Brown University",
      ]],
    ),
    // (a person beside a company in every row)
    (
      "article",
      r"\begin{tabular}{cc}\makecell{Ann Able\\ ann@x.edu} & \makecell{Google Brain\\ Mountain View}\\ \makecell{Bob Baker\\ bob@x.edu} & \makecell{Inria Paris\\ Paris, France}\end{tabular}",
      &[
        &[
          "Ann Able",
          "email=ann@x.edu",
          "affiliation=Google Brain",
          "affiliation=Mountain View",
        ],
        &[
          "Bob Baker",
          "email=bob@x.edu",
          "affiliation=Inria Paris",
          "affiliation=Paris, France",
        ],
      ],
    ),
    // (a note is no line above the boxes)
    (
      "article",
      r"\thanks{Equal work.}\begin{tabular}[t]{c}Ann Able\\ Univ X\end{tabular}\quad \begin{tabular}[t]{c}Bob Baker\\ Univ Y\end{tabular}",
      &[&["Ann Able", "affiliation=Univ X"], &[
        "Bob Baker",
        "affiliation=Univ Y",
      ]],
    ),
    // (a lone box)
    (
      "article",
      r"\begin{tabular}{c}Ann Able\\ ann@x.edu\end{tabular}\begin{tabular}{c}Bob Baker\\ bob@x.edu\end{tabular}\\ \begin{minipage}{9cm}\centering Google Brain\\ Mountain View\end{minipage}",
      &[
        &[
          "Ann Able",
          "email=ann@x.edu",
          "affiliation=Google Brain Mountain View",
        ],
        &[
          "Bob Baker",
          "email=bob@x.edu",
          "affiliation=Google Brain Mountain View",
        ],
      ],
    ),
    (
      "article",
      r"Ann Able, Bob Baker\\ ann@x.edu, bob@y.edu\\ \begin{tabular}[t]{c}ETH Zurich\\ Switzerland\end{tabular}\quad \begin{tabular}[t]{c}Inria Paris\\ France\end{tabular}",
      &[
        &[
          "Ann Able",
          "email=ann@x.edu",
          "affiliation=ETH Zurich Switzerland Inria Paris",
          "affiliation=France",
        ],
        &[
          "Bob Baker",
          "email=bob@y.edu",
          "affiliation=ETH Zurich Switzerland Inria Paris",
          "affiliation=France",
        ],
      ],
    ),
    (
      "article",
      r"Ann Able\\ Univ X\\[1em] \begin{tabular}[t]{c}Bob Baker\\ bob@y.edu\end{tabular}\quad \begin{tabular}[t]{c}Carl Cole\\ carl@z.edu\end{tabular}",
      &[
        &["Ann Able", "affiliation=Univ X"],
        &["Bob Baker", "email=bob@y.edu"],
        &["Carl Cole", "email=carl@z.edu"],
      ],
    ),
    (
      "article",
      r"Ann Able\\ \begin{tabular}[t]{c}Bob Baker\\ bob@y.edu\end{tabular}\quad \begin{tabular}[t]{c}Carl Cole\\ carl@z.edu\end{tabular}",
      &[&["Ann Able"], &["Bob Baker", "email=bob@y.edu"], &[
        "Carl Cole",
        "email=carl@z.edu",
      ]],
    ),
  ]);
  assert!(wrong.is_empty(), "{wrong}");
}

/// A name below boxes that reads as one in plain lines is a further author where any line comes after it (a department, a
/// street, a school of any words, an `\and`); right below the boxes, one over nothing stays the line of all (last row).
#[test]
fn a_further_author_below_the_boxes() {
  let two = r"\begin{tabular}[t]{c}Ann Able\\ Univ X\end{tabular}\quad \begin{tabular}[t]{c}Bob Baker\\ Univ Y\end{tabular}\\ ";
  let (ann, bob): (&[&str], &[&str]) = (&["Ann Able", "affiliation=Univ X"], &[
    "Bob Baker",
    "affiliation=Univ Y",
  ]);
  let carl: &[&str] = &["Carl Cole", "affiliation=Univ Z"];
  let below = |line: &str| format!("{two}{line}");
  let carl_cs: &[&str] = &[
    "Carl Cole",
    "affiliation=Computer Science",
    "affiliation=Univ Z",
  ];
  let wrong = wrong_rows(&[
    ("article", &below(r"\\ Carl Cole\\ Univ Z"), &[
      ann, bob, carl,
    ]),
    ("llncs", &below(r"Carl Cole\\ Univ Z"), &[ann, bob, carl]),
    (
      "article",
      &below(r"\textsc{Carl Cole}\\ Univ Z\\ {\large Dan Drake}\\ Univ W"),
      &[ann, bob, carl, &["Dan Drake", "affiliation=Univ W"]],
    ),
    ("article", &below(r"\textbf{Carl Cole}\\ carl@z.edu"), &[
      ann,
      bob,
      &["Carl Cole", "email=carl@z.edu"],
    ]),
    (
      "article",
      &below(r"\textbf{Carl Cole}\\ Computer Science\\ Univ Z"),
      &[ann, bob, carl_cs],
    ),
    (
      "article",
      &below(r"\\ Carl Cole\\ Computer Science\\ Univ Z"),
      &[ann, bob, carl_cs],
    ),
    (
      "llncs",
      &below(r"\textbf{Carl Cole}\\ Computer Science\\ Univ Z"),
      &[ann, bob, carl_cs],
    ),
    (
      "IEEEtran",
      &below(r"\textbf{Carl Cole}\\ Computer Science\\ Univ Z"),
      &[ann, bob, carl_cs],
    ),
    (
      "article",
      &below(r"\textsc{Carl Cole}\\ 12 High Street\\ Univ Z"),
      &[ann, bob, &[
        "Carl Cole",
        "affiliation=12 High Street",
        "affiliation=Univ Z",
      ]],
    ),
    // (schools no word tells, in the boxes and below them)
    (
      "article",
      r"\begin{tabular}[t]{c}Ann Able\\ MIT\end{tabular}\quad \begin{tabular}[t]{c}Bob Baker\\ KAIST\end{tabular}\\ \textbf{Carl Cole}\\ ETH Zurich\\ \textbf{Dan Drake}\\ EPFL",
      &[
        &["Ann Able", "affiliation=MIT"],
        &["Bob Baker", "affiliation=KAIST"],
        &["Carl Cole", "affiliation=ETH Zurich"],
        &["Dan Drake", "affiliation=EPFL"],
      ],
    ),
    // (an `\and` after him; below a school all share; over the same line again; below boxes of addresses alone)
    ("llncs", &below(r"Carl Cole \and Dan Drake\\ Univ Z"), &[
      ann,
      bob,
      carl,
      &["Dan Drake", "affiliation=Univ Z"],
    ]),
    (
      "article",
      &below(r"\textbf{Carl Cole} \and \textbf{Dan Drake}\\ Univ W"),
      &[ann, bob, &["Carl Cole"], &[
        "Dan Drake",
        "affiliation=Univ W",
      ]],
    ),
    (
      "article",
      &below(r"\textbf{Carl Cole, Dan Drake}\\ Univ Z\\ \textbf{Carl Cole, Dan Drake}\\ Univ W"),
      &[
        ann,
        bob,
        carl,
        &["Dan Drake", "affiliation=Univ Z"],
        &["Carl Cole", "affiliation=Univ W"],
        &["Dan Drake", "affiliation=Univ W"],
      ],
    ),
    (
      "article",
      r"\begin{tabular}[t]{c}Ann Able\\ ann@x.edu\end{tabular}\quad \begin{tabular}[t]{c}Bob Baker\\ bob@y.edu\end{tabular}\\ Univ X\\ \textbf{Carl Cole}\\ Univ Z",
      &[
        &["Ann Able", "email=ann@x.edu", "affiliation=Univ X"],
        &["Bob Baker", "email=bob@y.edu", "affiliation=Univ X"],
        carl,
      ],
    ),
    (
      "article",
      r"\begin{tabular}[t]{c}Ann Able\\ ann@x.edu\end{tabular}\quad \begin{tabular}[t]{c}Bob Baker\\ bob@y.edu\end{tabular}\\ \textbf{Carl Cole}\\ Univ Z",
      &[
        &["Ann Able", "email=ann@x.edu"],
        &["Bob Baker", "email=bob@y.edu"],
        carl,
      ],
    ),
    // (a blank line further down opens an author, as in plain lines)
    ("article", &below(r"School of Alpha\\ \\ Dan Drake"), &[
      &[
        "Ann Able",
        "affiliation=Univ X",
        "affiliation=School of Alpha",
      ],
      &[
        "Bob Baker",
        "affiliation=Univ Y",
        "affiliation=School of Alpha",
      ],
      &["Dan Drake"],
    ]),
    ("article", &below(r"\\ \textbf{Google Brain}"), &[
      &["Ann Able", "affiliation=Univ X", "affiliation=Google Brain"],
      &[
        "Bob Baker",
        "affiliation=Univ Y",
        "affiliation=Google Brain",
      ],
    ]),
  ]);
  assert!(wrong.is_empty(), "{wrong}");
}
