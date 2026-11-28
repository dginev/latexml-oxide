//! SBX419A: melba.cls:267's pure `\affiliations` store, on the displaced-setter route since `affiliations` is a table
//! setter (aaai25.sty:72), is printed by its `\@maketitle` inside a group that alone defines the entries' markup,
//! melba.cls:289-290 `\noindent{\def\num{\bf}\def\addr{\reset@font}\@affiliations…}`. A control sequence of the argument
//! that a title-page reader of the store defines before it reads the store is the class's own entry markup unless its
//! new meaning says otherwise (`frontmatter_stores::ClassReaders::markup_defined_anew`, `presentation_only`), so the call
//! stays the class's text, as 0.8.0 kept it
//! (2605.12753, 2601.00416, 2606.03214); with siunitx `\num` is defined outside that group too and the test is the same
//! (2601.02447). Before: 2 Errors, the whole block with ERROR spans one contact of each author.
use latexml::util::test::convert_with;

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::creators,
};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/",
      $name,
      ".tex"
    ))
  };
}

/// Both repros: 0 Errors, the names with their marks and no contact, and the class's paragraph whole, each number bold
/// before its lab. The 2 Warnings are the content check's, the names' `\aff` marks (`A1 B2`), as on 0.8.0.
#[test]
fn melba_entry_markup_stays_the_classs() {
  let mut wrong = Vec::new();
  for (name, tex) in [
    (
      "melba_entry_markup_defined_by_the_title_page_stays_the_classs",
      repro!("melba_entry_markup_defined_by_the_title_page_stays_the_classs"),
    ),
    (
      "melba_entry_markup_defined_by_the_title_page_siunitx_num",
      repro!("melba_entry_markup_defined_by_the_title_page_siunitx_num"),
    ),
  ] {
    let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
    let counts = (error_count(&log), warning_count(&log));
    let found = creators(&xml);
    let plain = xml
      .split(" xml:id=\"")
      .enumerate()
      .map(|(i, part)| {
        if i == 0 {
          part
        } else {
          part.split_once('"').map_or(part, |(_, rest)| rest)
        }
      })
      .collect::<String>();
    let paragraph = "<p><text font=\"bold\">1 </text>Lab One, City <break/><text font=\"bold\">2 </text>Lab Two, \
                     Town</p>";
    if counts != (0, 2)
      || found != [vec!["Ann A", "mark=1"], vec!["Bob B", "mark=2"]]
      || !plain.contains(paragraph)
      || xml.contains("<contact")
      || xml.contains("ERROR")
    {
      wrong.push(format!(
        "{name}: E/W {counts:?}, creators {found:?}\n{xml}\n{log}"
      ));
    }
  }
  assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// A title page's definition before it prints the store is the class's entry markup only by its new meaning
/// (`frontmatter_stores::presentation_only`, review REV_SBX419A SF1 and Gemini SBX419.6 (1)): a line break rebound to a
/// line break, a size rebound to a size, a link stripped for the print, a `*` after the definer and an active `~` it
/// defines leave the displaced `\affiliations` call routed, one affiliation per author as on int. Each is its own branch:
/// the line-break test, the font rule, the pass-through rule, the star skip, the control-sequence-only target. All but
/// the link were red on round 0 (both contacts lost). A definition whose body only passes on its parameters
/// (`\def\href##1##2{##2}`, read back as `#` and its digit) and `\let\protect\noexpand` (review r1 B1, S1) were red on
/// round 1; `\let\url\nolinkurl` reformats, so it counts by design (no row).
#[test]
fn a_rebinding_that_is_no_entry_markup_routes() {
  let mut wrong = Vec::new();
  for (name, tex, first) in [
    (
      "line break",
      repro!("title_page_line_break_rebound_stays_a_separator"),
      "1 Lab One, City",
    ),
    (
      "size",
      repro!("title_page_size_rebound_to_a_size_routes"),
      "1 Lab One, City",
    ),
    (
      "star",
      repro!("title_page_starred_definition_writes_its_command"),
      "* Lab One, City",
    ),
    (
      "tilde",
      repro!("title_page_active_tilde_defined_routes"),
      "1 Lab One, City",
    ),
    (
      "link",
      repro!("title_page_link_stripped_routes"),
      "1 Lab One , City",
    ),
    (
      "link by definition",
      repro!("title_page_parameter_passing_definition_routes"),
      "1 Lab One , City",
    ),
    (
      "protect",
      repro!("title_page_protect_let_to_noexpand_routes"),
      "1 Lab One, City",
    ),
  ] {
    let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
    let counts = (error_count(&log), warning_count(&log));
    let found = creators(&xml);
    let want = [
      vec!["Ann A".to_string(), format!("affiliation={first}")],
      vec![
        "Bob B".to_string(),
        "affiliation=2 Lab Two, Town".to_string(),
      ],
    ];
    let link = !name.starts_with("link") || xml.contains("href=\"https://one.example.org\"");
    if counts != (0, 0) || found != want || !link {
      wrong.push(format!(
        "{name}: E/W {counts:?}, creators {found:?}\n{xml}\n{log}"
      ));
    }
  }
  assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// The star skip's negative (review r1 S2): a title page's `\renewcommand*{\num}{\bfseries}` gives the class's empty
/// `\num` a font switch it did not mean before, so `\num` — not `*` — is the class's entry markup and the displaced call
/// stays the class's text: the names with their marks and no contact, the labs bold in the class's paragraph.
/// 0 Errors, 0 Warnings.
#[test]
fn a_starred_font_definition_stays_the_classs() {
  let (log, xml) = convert_with(
    repro!("title_page_starred_font_definition_stays_the_classs"),
    Some("ar5iv.sty"),
  );
  let counts = (error_count(&log), warning_count(&log));
  let found = creators(&xml);
  assert!(
    counts == (0, 0)
      && found == [vec!["Ann A", "mark=1"], vec!["Bob B", "mark=2"]]
      && !xml.contains("<contact")
      && xml.contains("Lab One, City<break/>")
      && xml.contains("Lab Two, Town</text>")
      && xml.contains("font=\"bold\""),
    "E/W {counts:?}, creators {found:?}\n{xml}\n{log}"
  );
}
