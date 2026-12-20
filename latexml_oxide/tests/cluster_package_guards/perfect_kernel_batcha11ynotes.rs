//! A11YNOTES: a note is accessible on Perl's note scaffold without script, for every document: its mark's button opens
//! it as a native popover (OXIDIZED_DESIGN_DIVERGENCES #1327, DG 2026-12-18, 2026-12-19). The XSLT-level rows (no
//! `@fragid`, a note in a link, a mark-only note, an id collision, a marginpar) are
//! `latexml_post::integration::note_marks_open_their_content_as_a_popover`.
use std::process::Command;

use latexml::util::test::assert_element;

use crate::perfect_kernel_batch46::{error_count, warning_count};

/// A converted page's note, its mark's button opening the content (`footnoteN.content`, `doc-footnote`) as a popover;
/// `body` is the content after its hidden mark.
fn note(n: &str, body: &str) -> String {
  format!(
    r#"<span id="footnote{n}" class="ltx_note ltx_role_footnote"><sup class="ltx_note_mark"><button type="button" popovertarget="footnote{n}.content" aria-label="Footnote {n}">{n}</button></sup><span class="ltx_note_outer"><span class="ltx_note_content" id="footnote{n}.content" role="doc-footnote" popover="auto"><sup class="ltx_note_mark" aria-hidden="true">{n}</sup>{body}</span></span></span>"#
  )
}

/// Footnotes in text, in bold, in a tabular cell, in a section title and in an equation, split one section per page:
/// every mark's button opens its note's content, on its own page, each id once per page (repro
/// split-navigation/note_marks_described_on_each_page; PR #1354's review probe).
#[test]
fn batcha11ynotes_split_pages_describe_every_note_mark() {
  let dir = tempfile::tempdir().unwrap();
  std::fs::write(
    dir.path().join("index.tex"),
    include_str!(
      "../../../tools/perfect_kernel/repros/split-navigation/note_marks_described_on_each_page.tex"
    ),
  )
  .unwrap();
  let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "--split",
      "--splitat=section",
      "--dest=index.html",
      "--nocomments",
      "--timeout=110",
      "index.tex",
    ])
    .current_dir(dir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let page = |name: &str| {
    std::fs::read_to_string(dir.path().join(name)).unwrap_or_else(|e| panic!("{name}: {e}\n{log}"))
  };
  for (name, notes) in [
    ("S1.html", vec![
      (
        "1",
        r#"<span class="ltx_tag ltx_tag_note">1</span>First note."#,
      ),
      (
        "2",
        r#"<span class="ltx_tag ltx_tag_note"><span class="ltx_text ltx_font_medium">2</span></span><span class="ltx_text ltx_font_medium">In bold.</span>"#,
      ),
      (
        "3",
        r#"<span class="ltx_tag ltx_tag_note">3</span>In a cell."#,
      ),
    ]),
    ("S2.html", vec![
      (
        "4",
        r#"<span class="ltx_tag ltx_tag_note">4</span>In a title."#,
      ),
      (
        "5",
        r#"<span class="ltx_tag ltx_tag_note">5</span>In an equation."#,
      ),
    ]),
  ] {
    let html = page(name);
    for (n, body) in notes {
      assert_element(
        &html,
        "span",
        &[&format!(r#"id="footnote{n}""#), "ltx_role_footnote"],
        &note(n, body),
      );
      for id in [
        format!(r#" id="footnote{n}""#),
        format!(r#" id="footnote{n}.content""#),
      ] {
        assert_eq!(html.matches(&id).count(), 1, "{name}: {id}");
      }
    }
  }
}

/// A note inside another note's content gets no button and no popover (DG 2026-12-19: each inner note became its own
/// popover, its content hidden by the UA's `[popover]` rule, a click stacking a popover in a popover); its mark is
/// Perl's plain `sup`, its text inside the outer content, which LaTeXML.css runs inline in the open note. Two paths
/// to the nesting: a `\footnotetext` (and a `\footnote` below it) in a `\footnote`, and A&A's `\tablefoot` (a footnote,
/// Perl aa_support.sty.ltxml:228-230) holding `\tablefoottext`s (repros split-navigation/note_in_a_note_is_no_popover,
/// note_in_an_aa_tablefoot_is_no_popover; aa.cls is no TeX Live file, the binding runs without it). A markless note
/// (OD #1063: before `\maketitle`, in the abstract) has no content box, so a footnote inside it is a popover of its own
/// (repro split-navigation/note_in_an_unmarked_note_is_a_popover; review A11YPOP r3+4 finding 2).
#[test]
fn batcha11ynotes_a_note_in_a_note_is_no_popover() {
  let convert = |tex: &str| {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.tex"), tex).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "--dest=index.html",
        "--nocomments",
        "--timeout=110",
        "index.tex",
      ])
      .current_dir(dir.path())
      .output()
      .expect("spawn latexml_oxide");
    let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    std::fs::read_to_string(dir.path().join("index.html"))
      .unwrap_or_else(|e| panic!("index.html: {e}\n{log}"))
  };
  let inner = |id: &str, mark: &str, role: &str, label: &str, body: &str| {
    format!(
      r#"<span id="{id}" class="ltx_note ltx_role_{role}"><sup class="ltx_note_mark">{mark}</sup><span class="ltx_note_outer"><span class="ltx_note_content" id="{id}.content" role="doc-footnote"><sup class="ltx_note_mark" aria-hidden="true">{mark}</sup>{label}{body}</span></span></span>"#
    )
  };
  let footnotetext = r#"<span class="ltx_note_type">footnotetext: </span>"#;
  let html = convert(include_str!(
    "../../../tools/perfect_kernel/repros/split-navigation/note_in_a_note_is_no_popover.tex"
  ));
  let deeper = inner(
    "footnote1",
    "1",
    "footnote",
    "",
    r#"<span class="ltx_tag ltx_tag_note">1</span>Deeper."#,
  );
  assert_element(
    &html,
    "span",
    &[r#"id="footnote2""#],
    &note(
      "2",
      &format!(
        r#"<span class="ltx_tag ltx_tag_note">2</span><span class="ltx_text ltx_font_bold">Notes.</span> {}"#,
        inner(
          "footnotex1",
          "1",
          "footnotetext",
          footnotetext,
          &format!("Inner text{deeper}")
        )
      ),
    ),
  );
  let html = convert(include_str!(
    "../../../tools/perfect_kernel/repros/split-navigation/note_in_an_aa_tablefoot_is_no_popover.tex"
  ));
  assert_element(
    &html,
    "span",
    &[r#"id="footnote1""#],
    &note(
      "1",
      &format!(
        "<span class=\"ltx_tag ltx_tag_note\">1</span><span class=\"ltx_text ltx_font_bold\">Notes.</span> {}\n{}",
        inner(
          "footnotex1",
          "a",
          "footnotetext",
          footnotetext,
          "Sky frames."
        ),
        inner("footnotex2", "b", "footnotetext", footnotetext, "Mode.")
      ),
    ),
  );
  assert_eq!(html.matches("popover=\"auto\"").count(), 1, "{html}");
  let html = convert(include_str!(
    "../../../tools/perfect_kernel/repros/split-navigation/note_in_an_unmarked_note_is_a_popover.tex"
  ));
  for (id, element, text, n, body) in [
    ("footnotex1", "div", "Notice", "1", "In the notice."),
    (
      "footnotex2",
      "span",
      "Unmarked",
      "2",
      "In the unmarked note.",
    ),
  ] {
    assert_element(
      &html,
      element,
      &[&format!(r#"id="{id}""#)],
      &format!(
        r#"<{element} id="{id}" class="ltx_note ltx_role_footnotetext ltx_note_unmarked">{text}{}</{element}>"#,
        note(
          n,
          &format!(r#"<span class="ltx_tag ltx_tag_note">{n}</span>{body}"#)
        )
      ),
    );
  }
  assert_eq!(html.matches("popover=\"auto\"").count(), 3, "{html}");
}
