//! AUTHGDEF: LaTeX's `\author{X}` is `\gdef\@author{X}` (latex.ltx:17213), so a `\@author` a class or the document
//! fills itself, with no `\author` call, names the authors its title page prints (ismir.sty:213-260 `\multauthor`,
//! `\twoauthors`: 2110.09127, 2205.05448, 2608.05442, 1805.11526, 2211.08141; icmc2025 2503.11896; 2604.28011). At
//! `\maketitle`, before the title-page deposit, `frontmatter_stores::note_raw_author` keeps it when no creator has a
//! name, no kernel `\author` stamped it, it is neither blank nor LaTeX's default and the title-page reading prints it;
//! `hand_offtable_stores` hands it to `\lx@add@authors@adaptive`, two top-level tabulars only horizontal space parts read
//! as LaTeX's `\and` (latex.ltx:17219-17222). One row per path: the RED repro, the ismir `\multauthor` shape, the
//! `\twoauthors` shape, `\and`'s own glue and `\hspace` gaps, tabulars nested in the author's (no split), a kernel
//! `\author{}` before the raw value, article's own title page, a second `\maketitle`; and the two negatives: a kernel
//! `\author` (unchanged) and a raw value the title page never prints (no creator). Perl empties `\@author` unread
//! (latex_constructs.pool.ltxml:1106-1112).
use latexml::util::test::convert_with;

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::creators,
};

macro_rules! repro {
  ($name:literal) => {
    (
      $name,
      include_str!(concat!(
        "../../../tools/perfect_kernel/repros/sectioning-frontmatter/",
        $name,
        ".tex"
      )),
    )
  };
}

struct Row {
  repro:    (&'static str, &'static str),
  /// The Warnings (none is the net's `unclaimed`).
  warnings: usize,
  /// Each creator: its name, then each contact as `role=text`, in order.
  creators: &'static [&'static [&'static str]],
}

const ROWS: &[Row] = &[
  // (its one Warning: the emitter's plain-text name for `\textbf{A \hspace{1cm} B}`, which the kernel `\author` gives
  // with the same value; row AUTHHSPACENAME)
  Row {
    repro:    repro!("author_gdef_without_author_call_red"),
    warnings: 1,
    creators: &[
      &[
        "Yisu Zong",
        "affiliation=Centre for Digital Music, Queen Mary",
        "email=y.zong@qmul.ac.uk",
      ],
      &[
        "Jinjie Shi",
        "affiliation=Centre for Digital Music, Queen Mary",
      ],
    ],
  },
  Row {
    repro:    repro!("author_gdef_multauthor_name_affiliation_email"),
    warnings: 0,
    creators: &[&[
      "Beta Author",
      "affiliation=Gamma University",
      "email=beta@gamma.edu",
    ]],
  },
  Row {
    repro:    repro!("author_gdef_side_by_side_tabulars_are_and"),
    warnings: 0,
    creators: &[
      &[
        "Beta Author",
        "affiliation=Gamma University",
        "email=beta@gamma.edu",
      ],
      &[
        "Delta Writer",
        "affiliation=Epsilon Institute",
        "email=delta@epsilon.org",
      ],
    ],
  },
  Row {
    repro:    repro!("author_gdef_and_glue_and_hspace_part_tabulars"),
    warnings: 0,
    creators: &[
      &["Beta Author", "affiliation=Gamma University"],
      &["Delta Writer", "affiliation=Epsilon Institute"],
      &["Zeta Person", "affiliation=Eta College"],
    ],
  },
  Row {
    repro:    repro!("author_gdef_nested_tabulars_are_one_author"),
    warnings: 0,
    creators: &[&["Beta Author", "affiliation=Gamma University"]],
  },
  Row {
    repro:    repro!("author_gdef_after_empty_author_call"),
    warnings: 0,
    creators: &[&["Beta Author"]],
  },
  Row {
    repro:    repro!("author_gdef_article_title_page"),
    warnings: 0,
    creators: &[&["Beta Author"], &["Delta Writer"]],
  },
  Row {
    repro:    repro!("author_gdef_maketitle_twice_hands_once"),
    warnings: 0,
    creators: &[&["Beta Author", "affiliation=Gamma University"]],
  },
  // (no-regression rows: the kernel's creator unchanged; a raw value the title page never prints is no author)
  Row {
    repro:    repro!("author_gdef_kernel_author_unchanged"),
    warnings: 0,
    creators: &[&["Beta Author", "affiliation=Gamma University"]],
  },
  Row {
    repro:    repro!("author_gdef_never_printed_is_no_author"),
    warnings: 0,
    creators: &[],
  },
];

#[test]
fn raw_author_rows() {
  let mut wrong = Vec::new();
  for row in ROWS {
    let (name, tex) = row.repro;
    let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
    let counts = (error_count(&log), warning_count(&log));
    let unclaimed = log.matches("Warning:frontmatter:unclaimed").count();
    let found = creators(&xml);
    let want: Vec<Vec<String>> = row
      .creators
      .iter()
      .map(|c| c.iter().map(|s| (*s).to_string()).collect())
      .collect();
    if counts != (0, row.warnings) || unclaimed != 0 || found != want {
      wrong.push(format!(
        "{name}: E/W {counts:?} (unclaimed {unclaimed}), creators {found:?}\n{xml}\n{log}"
      ));
    }
  }
  assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}
