//! MARKKEY round 1 (brief 2026-11-16_brief_MARKKEY; DG's rulings of 2026-11-16): frontmatter marks keyed by the footnote
//! number TeX pairs them by, note identity across per-carrier copies, and the page's mark rules. Code paths, one test each:
//! a block's `\footnotetext[n]` given to the names whose `\footnotemark[n]` shows n (`resolver::answer_note_texts`,
//! `Event::number`) and a name's `\footnotemark[n]` filled with the block's note of number n (`insert::link_marked_notes`,
//! `_fnvalue`) — OD #1058; a mark glued past a name's comma measured from the comma (`resolver::mark_ledger`, COMMAMARK);
//! IEEEtran's unmarked `\thanks` kept at the block's level (`resolver::keep_note`); one note's copies marked as one
//! (`relocate::one_note` at `relocate_annotations`, the kernel's `relocate_footnote` and the Link step), and on the page
//! a shared unmarked note under a generated `[a]` and every unlinked name mark shown (`LaTeXML-meta-xhtml.xsl`) — OD
//! #1059. Rows assert the pdflatex oracle in the FMRG suite's two layers
//! (`perfect_kernel_batchfmmarks::Row`). Witnesses 2407.04435, 1111.1979, 2006.10886, 1510.02728, 1108.5155,
//! 2508.05506, 2012.13912, 1503.07953.
use latexml::util::test::{convert_with_setup_then, error_count, warning_count};

use super::perfect_kernel_batchfmmarks::{Row, assert_green, creator_lines, page_lines, page_of};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/",
      $name,
      ".tex"
    ))
  };
}

/// Each copy of a note that names another as its first (`idref`): `(its creator's name, the name of the creator holding
/// the note its idref names)`, in document order.
fn copies(tex: &str) -> Vec<(String, String)> {
  let (_, xml, ()) = convert_with_setup_then(tex, Some("ar5iv.sty"), || {}, |_| {});
  let attribute = |tag: &str, name: &str| {
    tag
      .split(&format!(" {name}=\""))
      .nth(1)
      .and_then(|value| value.split('"').next())
      .map(ToString::to_string)
  };
  // (per creator its name, then each note's start tag)
  let creators: Vec<(String, Vec<&str>)> = xml
    .match_indices("<creator ")
    .map(|(start, _)| {
      let creator = &xml[start..start + xml[start..].find("</creator>").expect("closed creator")];
      let name = creator.find("<personname>").map_or(String::new(), |at| {
        let from = at + "<personname>".len();
        creator[from..from + creator[from..].find("</personname>").expect("closed")].to_string()
      });
      let notes = creator
        .match_indices("<note ")
        .map(|(at, _)| &creator[at..at + creator[at..].find('>').expect("start tag")])
        .collect();
      (name, notes)
    })
    .collect();
  let holder = |id: &str| {
    creators
      .iter()
      .find(|(_, notes)| {
        notes
          .iter()
          .any(|tag| attribute(tag, "xml:id").as_deref() == Some(id))
      })
      .map_or_else(|| "(no element)".to_string(), |(name, _)| name.clone())
  };
  creators
    .iter()
    .flat_map(|(name, notes)| {
      notes
        .iter()
        .filter_map(|tag| attribute(tag, "idref"))
        .map(|id| (name.clone(), holder(&id)))
    })
    .collect()
}

fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
  rows
    .iter()
    .map(|(a, b)| ((*a).to_string(), (*b).to_string()))
    .collect()
}

/// A footnote mark answers its note by the number it shows, as TeX pairs them (latex.ltx `\@xfootnotemark`,
/// `\@xfootnotenext`) and Perl's `relocateFootnote` fills them: a `\footnotetext[n]` written inside `\author` is a copy
/// on each name whose `\footnotemark[n]` shows n, marked with the glyph that mark prints (2407.04435's lni block, every
/// text on the last name before; Cat's mark after `\textsuperscript{,}`, lost before with a Warning, is the comma's name's);
/// a `\footnotemark[1]` beside another name's `\thanks` is filled with it by number where no binding knows the glyph
/// scrartcl prints, the shared unmarked note printed once under a generated `[a]` (the advisor's ADVGEN I-3 probe:
/// Bob kept a mark-only "1", no copy); a `\footnotemark[2]` naming the date's `\thanks` by number is that note's mark,
/// shown though the date's publication note prints none (`ltx_mark_titlenote`; revMARKKEY1 B2: hidden before).
/// Distinct paths: the reading's footnote-text pairing, the Link step's number pairing and its title-note number.
#[test]
fn a_numbered_mark_answers_its_note_by_number() {
  assert_green(&[
    Row {
      repro:      "markkey_footnotetext_in_the_block_answers_its_names_by_number",
      tex:        repro!("markkey_footnotetext_in_the_block_answers_its_names_by_number"),
      warnings:   0,
      creators:   &[
        "Ann Able ; thanks[*]=Univ A, Town A",
        "Bob Baker ; thanks[*]=Univ A, Town A",
        "Cat Cole ; thanks[*]=Univ A, Town A ; thanks[†]=Univ B, Town B",
        "Dan Dorn ; thanks[‡]=Univ C, Town C",
      ],
      moves:      "",
      page:       &[
        "Ann Able ; *→note",
        "Bob Baker ; *→note",
        "Cat Cole ; *→note ; † plain",
        "Dan Dorn ; ‡ plain",
        "margin: Univ A, Town A ; Univ B, Town B ; Univ C, Town C",
      ],
      page_moves: "",
    },
    Row {
      repro:      "markkey_footnotemark_names_the_dates_thanks",
      tex:        repro!("markkey_footnotemark_names_the_dates_thanks"),
      warnings:   0,
      creators:   &[
        "Ann Able ; footnotemark[†]=",
        "Bob Baker ; thanks[*]=Univ B.",
      ],
      moves:      "",
      page:       &[
        "Ann Able ; † plain",
        "Bob Baker ; * plain",
        "margin: Univ B.",
      ],
      page_moves: "",
    },
    Row {
      repro:      "markkey_footnotemark_shares_a_thanks_by_number_unbound_class",
      tex:        repro!("markkey_footnotemark_shares_a_thanks_by_number_unbound_class"),
      warnings:   0,
      creators:   &[
        "Ann Able ; thanks[]=Equal contribution.",
        "Bob Baker ; thanks[]=Equal contribution.",
      ],
      moves:      "",
      page:       &[
        "Ann Able ; [a]→note",
        "Bob Baker ; [a]→note",
        "margin: Equal contribution.",
      ],
      page_moves: "",
    },
  ]);
  assert_eq!(
    copies(repro!(
      "markkey_footnotetext_in_the_block_answers_its_names_by_number"
    )),
    pairs(&[("Bob Baker", "Ann Able"), ("Cat Cole", "Ann Able")])
  );
  assert_eq!(
    copies(repro!(
      "markkey_footnotemark_shares_a_thanks_by_number_unbound_class"
    )),
    pairs(&[("Bob Baker", "Ann Able")])
  );
}

/// A mark glued past a name's comma and labels is measured from the comma's ink, the nearer name by the glue printed
/// (DG 2026-11-16, COMMAMARK): 1111.1979's `Igor Pikovski,$^{1, 2 }$\footnotemark $\, \,$ Michael`, every mark its left
/// name's (DG from the PDF), the body's `\footnotetext[n]` filling Igor's and Kim's marks. Before: no name's, both lost
/// with a Warning. A mark set off from the comma by a space stays undecided (llncs's `Ann Able,\n\inst{1}…\thanks{…}`,
/// `perfect_kernel_batch78f`).
#[test]
fn a_mark_after_a_names_comma_is_the_nearer_names() {
  assert_green(&[Row {
    repro:      "markkey_mark_after_a_names_comma_and_labels_is_its",
    tex:        repro!("markkey_mark_after_a_names_comma_and_labels_is_its"),
    warnings:   0,
    creators:   &[
      "Igor Pikovski ; footnote[*]=Electronic address: igor@x.org | affiliation=Univ A ; affiliation=Univ B",
      "Michael R. Vanner | affiliation=Univ A ; affiliation=Univ B",
      "Markus Aspelmeyer | affiliation=Univ A ; affiliation=Univ B",
      "M. S. Kim ; footnote[†]=Electronic address: kim@x.org | affiliation=Univ C",
      "Caslav Brukner | affiliation=Univ B ; affiliation=Univ D.",
    ],
    moves:      "",
    page:       &[
      "Igor Pikovski | under: Electronic address: igor@x.org",
      "Michael R. Vanner",
      "Markus Aspelmeyer",
      "M. S. Kim | under: Electronic address: kim@x.org",
      "Caslav Brukner",
    ],
    page_moves: "",
  }]);
}

/// IEEEtran's `\maketitle` empties `\thefootnote` and `\footnotemark` (IEEEtran.cls:4756-4758): a `\thanks` prints no
/// mark and names no author, so an unmarked `\thanks` is the paper's note, kept at the block's level — here the title's
/// publication note — not under the name it follows, where Perl and the base hung it and it read as that author's
/// affiliation (DG 2026-11-16; 1510.02728). A divergence from Perl's placement.
#[test]
fn an_ieee_unmarked_thanks_is_the_blocks() {
  let tex = repro!("markkey_ieee_unmarked_thanks_is_the_blocks");
  assert_green(&[Row {
    repro: "markkey_ieee_unmarked_thanks_is_the_blocks",
    tex,
    warnings: 0,
    creators: &[
      "Ann Able | membership=Member, IEEE",
      "Bob Baker | membership=Fellow, IEEE",
    ],
    moves: "",
    page: &["Ann Able", "Bob Baker"],
    page_moves: "",
  }]);
  let (_, xml, ()) = convert_with_setup_then(tex, Some("ar5iv.sty"), || {}, |_| {});
  assert!(
    xml.contains(
      "<pubnote role=\"thanks\">Manuscript received May 1, 2026. This work was supported by the NSF.</pubnote>"
    ),
    "{xml}"
  );
}

/// A name's mark that links to no note always shows (MARKKEY1d's fail-safe, OD #1059; DG 2026-11-16, "hide only when
/// certain"): the XML cannot prove a glyph prints once, its legend often where the frontmatter does not see it — a body
/// line's `$\dagger$ Corresponding author.`, which pdflatex prints with Ann's † (revMARKKEY1c h1; the `\date`, a cell,
/// a plain-text `*` alike). Each row hid a mark before, its glyph found nowhere else: Bob's 3 past Ann's run `$^{1,2}$`
/// (1304.5040), Ann's 1 and Bob's 3 over numbered sections (revMARKKEY1 S1), Bob's † beside Ann's recurring ∗
/// (2006.10886, its geophysics `\address{\footnotemark[1]{…}}` printed nowhere in `paper` mode). The XML keeps every
/// mark-only note.
#[test]
fn an_unlinked_mark_always_shows() {
  assert_green(&[Row {
    repro:      "markkey_unlinked_mark_run_shows_where_a_piece_recurs",
    tex:        repro!("markkey_unlinked_mark_run_shows_where_a_piece_recurs"),
    warnings:   0,
    creators:   &[
      "Ann Able ; footnotemark[1,2]=",
      "Bob Baker ; footnotemark[3]=",
    ],
    moves:      "",
    page:       &["Ann Able ; 1,2 plain", "Bob Baker ; 3 plain"],
    page_moves: "",
  }]);
  assert_green(&[Row {
    repro:      "markkey_section_numbers_are_no_name_marks",
    tex:        repro!("markkey_section_numbers_are_no_name_marks"),
    warnings:   0,
    creators:   &[
      "Ann Able ; footnotemark[1]=",
      "Bob Baker ; footnotemark[3]=",
    ],
    moves:      "",
    page:       &["Ann Able ; 1 plain", "Bob Baker ; 3 plain"],
    page_moves: "",
  }]);
  assert_green(&[Row {
    repro:      "markkey_unlinked_name_mark_always_shows",
    tex:        repro!("markkey_unlinked_name_mark_always_shows"),
    warnings:   0,
    creators:   &[
      "Ann Able ; footnotemark[*]=",
      "Bob Baker ; footnotemark[†]=",
    ],
    moves:      "",
    page:       &["Ann Able ; * plain", "Bob Baker ; † plain"],
    page_moves: "",
  }]);
  assert_green(&[Row {
    repro:      "markkey_unlinked_mark_legend_on_a_body_line_shows",
    tex:        repro!("markkey_unlinked_mark_legend_on_a_body_line_shows"),
    warnings:   0,
    creators:   &["Ann Able ; footnotemark[†]=", "Bob Baker"],
    moves:      "",
    page:       &["Ann Able ; † plain", "Bob Baker"],
    page_moves: "",
  }]);
}

/// An unlinked name mark shows beside its legend printed elsewhere (revMARKKEY1 B1; OD #1059), each hidden before the
/// fail-safe (`an_unlinked_mark_always_shows`) where the glyph key missed it: a body footnote opening with a formula of
/// the glyph alone (2508.05506's `\blfootnote{$\dagger$ …}`); a formula of the glyph alone inside a note, past its
/// opening (2012.13912's acmart `\authornote{… \\ $\dagger$ … is the corresponding author}`); a note with no known mark
/// on the name, whose glyph it may be (1503.07953's `\altaffiltext{*}{Corresponding author}`); and a piece of another
/// name's mark run (2110.12052). Since DATELEG (OD #1071) a legend printed bracketed in the `\date` the class prints
/// under the names (2302.11378's `$^{(2)}$`) is their affiliation, the marks consumed; the first stays (the legend-note
/// rescue cut in DATELEGb, 2508.05506 open in row R).
#[test]
fn an_unlinked_mark_shows_beside_its_legend() {
  assert_green(&[
    Row {
      repro:      "markkey_blfootnote_dagger_legend_shows_its_names_mark",
      tex:        repro!("markkey_blfootnote_dagger_legend_shows_its_names_mark"),
      warnings:   0,
      creators:   &["Ann Able", "Bob Baker ; footnotemark[†]="],
      moves:      "",
      page:       &["Ann Able", "Bob Baker ; † plain"],
      page_moves: "",
    },
    Row {
      repro:      "markkey_authornote_mid_text_legend_shows_its_names_mark",
      tex:        repro!("markkey_authornote_mid_text_legend_shows_its_names_mark"),
      warnings:   0,
      creators:   &[
        "Ann Able ; footnotemark[*]= | affiliation=Univ A , Land",
        "Bob Baker ; footnotemark[*]= | affiliation=Univ A , Land",
        "Cat Cole ; footnotemark[†]= ; thanks[*]=Ann Able and Bob Baker contributed equally. † Cat Cole is the \
         corresponding author. | affiliation=Univ A , Land",
      ],
      moves:      "",
      page:       &[
        "Ann Able ; *→note",
        "Bob Baker ; *→note",
        "Cat Cole ; † plain ; *→note",
        "margin: Ann Able and Bob Baker contributed equally. † Cat Cole is the corresponding author.",
      ],
      page_moves: "",
    },
    Row {
      repro:      "markkey_altaffiltext_star_shows_its_names_mark",
      tex:        repro!("markkey_altaffiltext_star_shows_its_names_mark"),
      warnings:   0,
      creators:   &[
        "Ann Able | affiliation=Univ A, Town A",
        "Bob Baker ; footnotemark[*]= ; thanks[]=Corresponding author | affiliation=Univ A, Town A ; \
         email=bob@a.edu",
      ],
      moves:      "",
      page:       &[
        "Ann Able",
        "Bob Baker ; * plain | under: Corresponding author",
      ],
      page_moves: "",
    },
    Row {
      repro:      "markkey_bracketed_legend_shows_its_names_mark",
      tex:        repro!("markkey_bracketed_legend_shows_its_names_mark"),
      warnings:   0,
      creators:   &[
        "Ann Able | affiliation=Univ A, Town A",
        "Bob Baker | affiliation=Univ B, Town B",
      ],
      moves:      "",
      page:       &["Ann Able", "Bob Baker"],
      page_moves: "",
    },
    Row {
      repro:      "markkey_mark_in_another_names_run_shows",
      tex:        repro!("markkey_mark_in_another_names_run_shows"),
      warnings:   0,
      creators:   &[
        "Ann Able ; footnotemark[1,3]=",
        "Bob Baker ; footnotemark[1]=",
      ],
      moves:      "",
      page:       &["Ann Able ; 1,3 plain", "Bob Baker ; 1 plain"],
      page_moves: "",
    },
  ]);
}

/// An unlinked name mark shows beside a legend whose glyph the XML lost (row R MARKGLYPHLOST: 2311.11099, 2402.05011,
/// 1302.0490 …), each hidden before the fail-safe (`an_unlinked_mark_always_shows`; OD #1059): an author-line contact
/// whose label the block consumed (1302.0490's `E.Mail :$^1$sidd…`, astro-ph0703204), a `\footnotetext` whose `mark`
/// is the string `$\star$` (2412.05831), IEEEtran's journal `\thanks` at the block (1409.7582).
#[test]
fn an_unlinked_mark_shows_beside_a_legend_that_lost_its_glyph() {
  assert_green(&[
    Row {
      repro:      "markkey_author_line_label_shows_its_names_mark",
      tex:        repro!("markkey_author_line_label_shows_its_names_mark"),
      warnings:   2,
      creators:   &[
        "Ann Able ; footnotemark[1]= | affiliation=Department of Physics Univ A, Town A ; email=ann@a.edu",
        "Bob Baker ; footnotemark[2]= | affiliation=Department of Physics Univ A, Town A ; email=bob@a.edu",
        "Cat Cole ; footnotemark[3]= | affiliation=Department of Physics Univ A, Town A ; email=cat@a.edu",
      ],
      moves:      "NEITHER (the e-mail line's label E.Mail kept in the affiliation, the line written as plain text with 2 Warnings; pre-existing)",
      page:       &[
        "Ann Able ; 1 plain",
        "Bob Baker ; 2 plain",
        "Cat Cole ; 3 plain",
      ],
      page_moves: "",
    },
    Row {
      repro:      "markkey_footnotetext_legend_keeps_its_names_mark",
      tex:        repro!("markkey_footnotetext_legend_keeps_its_names_mark"),
      warnings:   0,
      creators:   &["Ann Able ; footnotemark[⋆]=", "Bob Baker"],
      moves:      "",
      page:       &["Ann Able ; ⋆ plain", "Bob Baker"],
      page_moves: "",
    },
    Row {
      repro:      "markkey_pubnote_keeps_its_names_mark",
      tex:        repro!("markkey_pubnote_keeps_its_names_mark"),
      warnings:   0,
      creators:   &["Ann Able", "Bob Baker ; footnotemark[*]=", "Cat Cole"],
      moves:      "",
      page:       &["Ann Able", "Bob Baker ; * plain", "Cat Cole"],
      page_moves: "",
    },
  ]);
}

/// A number a name's mark reads off the title block's footnote counter (`\samethanks`' `[\value{footnote}]`) keys a note
/// and prints a glyph only where that counter is TeX's here (`latex_constructs::title_numbers_faithful`: article's
/// family, a binding declaring its title's marks or its counter): aa's `\thanks` steps no counter here (llncs's did
/// before its binding, OD #1060: now the PDF's shared ⋆), so
/// `\samethanks` read 0 and wrote the mark "0" (2606.31244, 2306.03360). A given number names an author's `\thanks` by
/// the reading's count unless an uncounted title or date note came first (llncs's `\title{T\thanks{…}}`: Cat's `[2]` took
/// Bob's note where llncs prints Ann's). The fail-safe, not the PDF (its shared ⋆ / ⋆⋆ waits on row R MARKNUMKEY): no
/// number, no glyph, the mark lost and counted by one Warning, the note under its own author; or no link. Distinct
/// paths: a number read off the counter (`FootnoteNumber::from_counter`) and one given as such
/// (`insert::link_marked_notes`).
#[test]
fn a_number_the_title_counter_cannot_give_keys_nothing() {
  {
    let (tex, creators, page) = (
      repro!("markkey_samethanks_under_aa_names_no_number"),
      [
        "Ann Able ; thanks[]=Corresponding authors | affiliation=Univ A, Town A",
        "Bob Baker | affiliation=Univ B, Town B",
        "Cat Cole | affiliation=Univ A, Town A",
      ]
      .as_slice(),
      [
        "Ann Able | under: Corresponding authors",
        "Bob Baker",
        "Cat Cole",
      ]
      .as_slice(),
    );
    let (log, xml, ()) = convert_with_setup_then(tex, Some("ar5iv.sty"), || {}, |_| {});
    assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
    assert_eq!(creator_lines(&xml), creators);
    assert_eq!(
      page_lines(&page_of(&xml)),
      (page.iter().map(ToString::to_string).collect(), Vec::new())
    );
  }
  // (llncs, merged with its binding (OD #1060): the class declares its title marks and its `\thanks` steps the counter
  // here, so `\samethanks`' `\value{footnote}` is TeX's 1 and Bob's mark is a copy of Ann's note, the PDF's
  // "Ann Able⋆ , Bob Baker⋆", where the fail-safe wrote no glyph; 2306.03360)
  let (log, xml, ()) = convert_with_setup_then(
    repro!("markkey_samethanks_under_llncs_names_no_number"),
    Some("ar5iv.sty"),
    || {},
    |_| {},
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(creator_lines(&xml), [
    "Ann Able ; thanks[⋆]=Equal contribution. | affiliation=Univ A, Town A",
    "Bob Baker ; thanks[⋆]=Equal contribution. | affiliation=Univ A, Town A",
    "Cat Cole | affiliation=Univ A, Town A",
  ]);
  assert_eq!(
    page_lines(&page_of(&xml)),
    (
      vec![
        "Ann Able ; ⋆→note".to_string(),
        "Bob Baker ; ⋆→note".to_string(),
        "Cat Cole".to_string(),
        "margin: Equal contribution.".to_string(),
      ],
      Vec::new()
    )
  );
  // (llncs's title `\thanks` counts first (⋆), so Cat's `[2]` is Ann's ⋆⋆: merged with llncs's binding (OD #1060) the
  // counter is TeX's and the PDF's "Ann Able⋆⋆ , Bob Baker⋆⋆⋆ , and Cat Cole⋆⋆" is written, Cat's mark a copy of Ann's
  // note — where MARKKEY1 alone linked none and showed "2")
  let (log, xml, ()) = convert_with_setup_then(
    repro!("markkey_given_number_past_llncs_title_thanks_takes_no_note"),
    Some("ar5iv.sty"),
    || {},
    |_| {},
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(creator_lines(&xml), [
    "Ann Able ; thanks[⋆⋆]=Univ A. | affiliation=Univ A, Town A",
    "Bob Baker ; thanks[⋆⋆⋆]=Univ B. | affiliation=Univ A, Town A",
    "Cat Cole ; thanks[⋆⋆]=Univ A. | affiliation=Univ A, Town A",
  ]);
  assert_eq!(
    page_lines(&page_of(&xml)),
    (
      vec![
        "Ann Able ; ⋆⋆→note".to_string(),
        "Bob Baker ; ⋆⋆⋆ plain".to_string(),
        "Cat Cole ; ⋆⋆→note".to_string(),
        "margin: Univ A. ; Univ B.".to_string(),
      ],
      Vec::new()
    )
  );
}

/// One `\footnotetext[1]` the kernel's `relocate_footnote` fills into two names' `\footnotemark[1]` (Perl's
/// `relocateFootnote`, cloning the text into each mark) is one note: the second copy's `idref` names the first
/// (1108.5155, 1404.2124's shape). Distinct from the reading's copies: the kernel's clone site.
#[test]
fn a_note_several_names_carry_is_one_note() {
  let tex = repro!("markkey_body_footnotetext_two_names_share_is_one_note");
  assert_green(&[Row {
    repro: "markkey_body_footnotetext_two_names_share_is_one_note",
    tex,
    warnings: 0,
    creators: &[
      "Ann Able ; footnote[*]=Univ A, Town A",
      "Bob Baker ; footnote[*]=Univ A, Town A",
      "Cat Cole ; footnote[†]=Univ B, Town B",
    ],
    moves: "",
    page: &[
      "Ann Able ; *→note",
      "Bob Baker ; *→note",
      "Cat Cole ; † plain",
      "margin: Univ A, Town A ; Univ B, Town B",
    ],
    page_moves: "",
  }]);
  assert_eq!(copies(tex), pairs(&[("Bob Baker", "Ann Able")]));
  // (the copy first in document order holds the id, the paired note later: revMARKKEY1 NIT, Ann's copy named Bob's)
  assert_eq!(
    copies(repro!("markkey_mark_before_its_note_is_the_first_copy")),
    pairs(&[("Bob Baker", "Ann Able")])
  );
}

/// The source files of `dir` (relative to the workspace), recursively, with their text up to a `#[cfg(test)]` and no line
/// comments.
fn code_of(dir: &str) -> Vec<(String, String)> {
  fn walk(path: &std::path::Path, out: &mut Vec<(String, String)>) {
    let mut entries: Vec<_> = std::fs::read_dir(path)
      .expect("a source directory")
      .flatten()
      .map(|e| e.path())
      .collect();
    entries.sort();
    for entry in entries {
      if entry.is_dir() {
        walk(&entry, out);
      } else if entry.extension().is_some_and(|x| x == "rs") {
        let text = std::fs::read_to_string(&entry).expect("a source file");
        let text = text.split("#[cfg(test)]").next().unwrap_or_default();
        let code: Vec<&str> = text
          .lines()
          .filter(|l| !l.trim_start().starts_with("//"))
          .collect();
        out.push((entry.display().to_string(), code.join("\n")));
      }
    }
  }
  let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("..")
    .join(dir);
  let mut out = Vec::new();
  walk(&root, &mut out);
  out
}

/// The mark components may only shrink (ADVARCH, 2026-11-16; MARKKEY K5 retires the glyph joins): the call sites of
/// `mark_form(` (the glyph key every glyph-equality join reads), the `_mark…`/`_refmark…` attribute names, the number
/// keys' `_fn…` attribute names, the state keys of marks and notes (`lx_…mark…`, `lx_…note…`), and the vectors of the
/// reading's `RCreator` and `Resolver` whose name says `mark`, or `note`, `thanks` or `fn_` (the number keys' stores,
/// MARKKEY round 1: `numbered_notes`, `block_thanks`). A raised count is a new join or a new store: the batch states why
/// and the review reads it; a fallen one lowers its pin.
#[test]
fn the_mark_components_only_shrink() {
  // (MARKKEY R2a 30 -> 28: PURE's `refmark_glyphs`, its two `mark_form(` keys of `_refmarkshown`, deleted)
  const MARK_FORM_CALLS: usize = 28;
  const MARK_ATTRIBUTES: &[&str] = &[
    "_mark",
    "_markfromcounter",
    "_markintext",
    "_markpiece",
    "_markread",
    "_marks",
    "_markshown",
    "_markunknown",
    "_refmark",
  ];
  const FOOTNOTE_NUMBER_ATTRIBUTES: &[&str] = &[
    "_fncounted",
    "_fngiven",
    "_fnmark",
    "_fnpart",
    // (MANYFOOT2, OD #851: a manyfoot series' text pairs only with its series' notes, never a main mark of its number)
    "_fnseries",
    "_fntext",
    "_fnvalue",
  ];
  const MARK_STATE_KEYS: &[&str] = &[
    // (PRESBXb: AAAI's `\equalcontrib` mark once per name digested again, group-local; sect05.rs `aaai_note`)
    "lx_aaai_marked",
    "lx_acm_author_notes",
    "lx_acm_title_notes",
    "lx_address_mark",
    "lx_affiliation_mark_shown",
    "lx_affiliation_mark_shown_with_names",
    "lx_fm_footnote_marks",
    "lx_fm_list_note_",
    "lx_fm_list_notes",
    "lx_fm_mark_led_names_counted",
    "lx_frontmatter_entry_mark",
    "lx_frontmatter_requested_marks",
    "lx_late_abstract_mark_pending",
    "lx_late_abstract_marks",
    // (FATENG: a note's mark reached `\@ctrerr`; set and cleared while the one mark is made, `note_step::one_mark`)
    "lx_note_mark_past_the_table",
    // (MANYFOOT2: the series a note begins in, spent by the next note, latex_constructs `take_note_series`)
    "lx_note_series",
    "lx_store_label_noted_",
    "lx_title_counts_footnotes",
    "lx_title_footnote_given_marks_only",
    "lx_title_footnote_own_marks",
    "lx_title_note_values",
    // (MARKBIND, OD #1060: a class binding's title block resets the footnote counter)
    "lx_title_resets_footnotes",
    // (MARKKEY R2a, SEPb's observer side folded into the mark record, OD #1062: elsarticle prints a name's marks as
    // one list; article's title marks take no width, a mark glued on one prints over it)
    "lx_frontmatter_marks_listed",
    // (MTREDUCEE, accepted by DG 2026-11-17 for the release, row R RATCHET-MTRE: the kernel's \maketitle read once —
    // `end_title_marks_read` — and the marks it declared; to fold into one record)
    "lx_title_marks_read_closed",
    "lx_title_marks_read_declared",
    "lx_title_marks_zero_width",
  ];
  // (MARKKEY R2a: `whole_marks` folded into `marks`, the one record, OD #1062; R2Ab: `thenote_requests` a view of it,
  // `RCreator::thenote_requests`)
  const RCREATOR_MARK_VECTORS: &[&str] = &["marks", "notes"];
  const RESOLVER_MARK_VECTORS: &[&str] = &[
    "title_fn_marks",
    "block_markers",
    "by_mark",
    "marked_entries",
    "note_links",
    "note_legends",
    "note_texts",
    "numbered_notes",
    "block_thanks",
  ];
  let sources: Vec<(String, String)> = code_of("latexml_engine/src")
    .into_iter()
    .chain(code_of("latexml_package/src"))
    .collect();
  let calls: usize = sources
    .iter()
    .map(|(_, code)| code.matches("mark_form(").count() - code.matches("fn mark_form(").count())
    .sum();
  assert!(
    calls <= MARK_FORM_CALLS,
    "`mark_form(` call sites rose: {calls} > {MARK_FORM_CALLS} (a new glyph-equality join)"
  );
  let mut attributes: Vec<String> = sources
    .iter()
    .flat_map(|(_, code)| code.split("\"_").skip(1))
    .map(|rest| {
      rest
        .chars()
        .take_while(|c| c.is_ascii_lowercase() || *c == '_')
        .collect::<String>()
    })
    .filter(|name| name.starts_with("mark") || name.starts_with("refmark"))
    .map(|name| format!("_{name}"))
    .collect();
  attributes.sort();
  attributes.dedup();
  let new: Vec<&String> = attributes
    .iter()
    .filter(|a| !MARK_ATTRIBUTES.contains(&a.as_str()))
    .collect();
  assert!(new.is_empty(), "new `_mark…` attributes: {new:?}");
  // (the number keys' attributes, `"_fn…"`, and the state keys of marks and notes, `"lx_…"`)
  let names = |prefix: &str, keep: &dyn Fn(&str) -> bool| -> Vec<String> {
    let quoted = format!("\"{prefix}");
    let mut names: Vec<String> = sources
      .iter()
      .flat_map(|(_, code)| code.split(quoted.as_str()).skip(1))
      .map(|rest| {
        rest
          .chars()
          .take_while(|c| c.is_ascii_lowercase() || *c == '_')
          .collect::<String>()
      })
      .filter(|name| !name.is_empty() && keep(name))
      .map(|name| format!("{prefix}{name}"))
      .collect();
    names.sort();
    names.dedup();
    names
  };
  let new: Vec<String> = names("_fn", &|_| true)
    .into_iter()
    .filter(|a| !FOOTNOTE_NUMBER_ATTRIBUTES.contains(&a.as_str()))
    .collect();
  assert!(new.is_empty(), "new `_fn…` attributes: {new:?}");
  let new: Vec<String> = names("lx_", &|name| {
    name.contains("mark") || name.contains("note")
  })
  .into_iter()
  .filter(|key| !MARK_STATE_KEYS.contains(&key.as_str()))
  .collect();
  assert!(new.is_empty(), "new state keys of marks or notes: {new:?}");
  let resolver = std::fs::read_to_string(
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../latexml_engine/src/base_utilities/frontmatter/observer/resolver/mod.rs"),
  )
  .expect("the resolver");
  let mark_vectors = |name: &str| -> Vec<String> {
    let start = resolver
      .find(&format!("struct {name} {{"))
      .expect("the struct");
    let body = &resolver[start..start + resolver[start..].find("\n}").expect("its end")];
    body
      .lines()
      .filter_map(|line| {
        let (field, ty) = line.trim().trim_start_matches("pub ").split_once(':')?;
        let field = field.trim();
        (["mark", "note", "thanks", "fn_"]
          .iter()
          .any(|word| field.contains(word))
          && ty.contains("Vec"))
        .then(|| field.to_string())
      })
      .collect()
  };
  for (name, pinned) in [
    ("RCreator", RCREATOR_MARK_VECTORS),
    ("Resolver", RESOLVER_MARK_VECTORS),
  ] {
    let new: Vec<String> = mark_vectors(name)
      .into_iter()
      .filter(|field| !pinned.contains(&field.as_str()))
      .collect();
    assert!(new.is_empty(), "new mark vectors on `{name}`: {new:?}");
  }
}
