//! AUTHGDEF: a `\@author` filled raw (no `\author` call) and printed by the title page names the authors (OD 767's
//! "raw `\@author`" sub-rule; ismir.sty `\multauthor`/`\twoauthors`: 2110.09127, 2205.05448, 2608.05442, 1805.11526,
//! 2211.08141; icmc2025 2503.11896; 2604.28011). One row per path, the negatives last.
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
  repro:      (&'static str, &'static str),
  /// The Warnings (none is the net's `unclaimed`).
  warnings:   usize,
  /// Each creator: its name, then each contact as `role=text`, in order.
  creators:   &'static [&'static [&'static str]],
  /// The `Info:frontmatter:class_text` lines (a class placeholder left out).
  class_text: usize,
}

const ROWS: &[Row] = &[
  // (its one Warning: the emitter's plain-text name for `\textbf{A \hspace{1cm} B}`, which the kernel `\author` gives
  // with the same value; row AUTHHSPACENAME)
  Row {
    repro:      repro!("author_gdef_without_author_call_red"),
    warnings:   1,
    class_text: 0,
    creators:   &[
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
    repro:      repro!("author_gdef_multauthor_name_affiliation_email"),
    warnings:   0,
    class_text: 0,
    creators:   &[&[
      "Beta Author",
      "affiliation=Gamma University",
      "email=beta@gamma.edu",
    ]],
  },
  Row {
    repro:      repro!("author_gdef_side_by_side_tabulars_are_and"),
    warnings:   0,
    class_text: 0,
    creators:   &[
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
    repro:      repro!("author_gdef_and_glue_and_hspace_part_tabulars"),
    warnings:   0,
    class_text: 0,
    creators:   &[
      &["Beta Author", "affiliation=Gamma University"],
      &["Delta Writer", "affiliation=Epsilon Institute"],
      &["Zeta Person", "affiliation=Eta College"],
    ],
  },
  Row {
    repro:      repro!("author_gdef_nested_tabulars_are_one_author"),
    warnings:   0,
    class_text: 0,
    creators:   &[&["Beta Author", "affiliation=Gamma University"]],
  },
  Row {
    repro:      repro!("author_gdef_after_empty_author_call"),
    warnings:   0,
    class_text: 0,
    creators:   &[&["Beta Author"]],
  },
  Row {
    repro:      repro!("author_gdef_article_title_page"),
    warnings:   0,
    class_text: 0,
    creators:   &[&["Beta Author"], &["Delta Writer"]],
  },
  Row {
    repro:      repro!("author_gdef_maketitle_twice_hands_once"),
    warnings:   0,
    class_text: 0,
    creators:   &[&["Beta Author", "affiliation=Gamma University"]],
  },
  // (a forced line break between the tabulars is lines of one block, not `\and`; glue ends at a word)
  Row {
    repro:      repro!("author_gdef_break_between_tabulars_is_a_line"),
    warnings:   0,
    class_text: 0,
    creators:   &[
      &["Beta Author", "affiliation=Gamma University Zeta City"],
      &["Delta Writer", "affiliation=Gamma University Zeta City"],
    ],
  },
  Row {
    repro:      repro!("author_gdef_hskip_glue_stops_at_a_word"),
    warnings:   0,
    class_text: 0,
    creators:   &[&[
      "Beta Author",
      "affiliation=Gamma University",
      "email=beta@gamma.edu",
    ]],
  },
  // (`\vspace` after a tabular is a `\vadjust`, latex.ltx:9361-9373: the next tabular sits beside it)
  Row {
    repro:      repro!("author_gdef_vspace_between_tabulars_is_and"),
    warnings:   0,
    class_text: 0,
    creators:   &[&["Beta Author", "affiliation=Gamma University"], &[
      "Delta Writer",
      "affiliation=Epsilon Institute",
    ]],
  },
  // (no-regression rows: the kernel's creator unchanged; a raw value the title page never prints is no author)
  Row {
    repro:      repro!("author_gdef_kernel_author_unchanged"),
    warnings:   0,
    class_text: 0,
    creators:   &[&["Beta Author", "affiliation=Gamma University"]],
  },
  Row {
    repro:      repro!("author_gdef_never_printed_is_no_author"),
    warnings:   0,
    class_text: 0,
    creators:   &[],
  },
  // (a class's own placeholder is left out, as on main, the ruling pending: also where the document writes one of its
  // words, in its body, title or abstract, since the loaded package writes each)
  Row {
    repro:      repro!("author_gdef_class_placeholder_is_not_handed"),
    warnings:   0,
    class_text: 1,
    creators:   &[],
  },
  Row {
    repro:      repro!("author_gdef_class_placeholder_word_in_body"),
    warnings:   0,
    class_text: 1,
    creators:   &[],
  },
  Row {
    repro:      repro!("author_gdef_class_placeholder_word_in_title"),
    warnings:   0,
    class_text: 1,
    creators:   &[],
  },
  Row {
    repro:      repro!("author_gdef_class_placeholder_word_in_abstract"),
    warnings:   0,
    class_text: 1,
    creators:   &[],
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
    let class_text = log.matches("Info:frontmatter:class_text").count();
    let found = creators(&xml);
    let want: Vec<Vec<String>> = row
      .creators
      .iter()
      .map(|c| c.iter().map(|s| (*s).to_string()).collect())
      .collect();
    if counts != (0, row.warnings)
      || unclaimed != 0
      || class_text != row.class_text
      || found != want
    {
      wrong.push(format!(
        "{name}: E/W {counts:?} (unclaimed {unclaimed}, class_text {class_text}), creators {found:?}\n{xml}\n{log}"
      ));
    }
  }
  assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}
