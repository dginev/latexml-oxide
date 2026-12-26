//! Guard for batch LABELWHERE: what the page prints for a reference to an unnumbered theorem and to a starred heading
//! beside a raw step (1304.7952, 2607.25933). The XML is guarded by the `% row:` lines of `cross-references/`.
use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchphantom::html_of,
};

/// `html`'s text, without its tags and its attributes.
fn printed(html: &str) -> String {
  html
    .split('<')
    .map(|piece| piece.split_once('>').map_or(piece, |(_, text)| text))
    .collect()
}

#[test]
fn labelwhere_an_unnumbered_theorem_is_referred_to_by_its_section() {
  let html = html_of(include_str!(
    "../../../tools/perfect_kernel/repros/cross-references/unnumbered_theorem_reference_prints_its_sections_number.tex"
  ));
  let text = printed(&html).replace('\u{a0}', " ");
  let refs = "See 1; section 1; Section 1; section 1; Theorem 1; supplement A.";
  assert!(text.contains(refs), "{text}");
  // (the heading prints the number the author wrote, and no tag beside it)
  let heading = "<h2 class=\"ltx_title ltx_title_section\">A. Proofs</h2>";
  assert!(html.contains(heading), "{html}");
}

/// LABELANCHOR: the number an anchor carries for references is no text of the page or of its name: `(R5).` has no
/// space in it, `\nameref` prints the section's title, `\cref` the type of the counter (1411.6363).
#[test]
fn labelanchor_the_number_of_an_anchor_is_printed_by_references_only() {
  let html = html_of(include_str!(
    "../../../tools/perfect_kernel/repros/cross-references/own_step_in_links_and_with_typed_labels.tex"
  ));
  let anchor = r#"<a name="S7.p2.1" id="S7.p2.1" class="ltx_anchor"></a>. "#;
  assert!(html.contains(anchor), "{html}");
  let text = printed(&html).replace('\u{a0}', " ");
  assert!(text.contains("rule R1, law R5, R2, Sec"), "{text}");
}

/// The XML of `source` with `--streaming=true` and every closed subtree spilled at once, with no Error or Warning.
fn spilled(source: &str) -> String {
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), source).expect("write t.tex");
  let flags = "t.tex --dest t.xml --nocomments --timeout=110 --streaming=true";
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(flags.split(' '))
    .env("LATEXML_SPILL_AT_MIB", "0")
    .env("LATEXML_SOFT_YIELD_MIN_BOXES", "1")
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  std::fs::read_to_string(workdir.path().join("t.xml")).expect("read t.xml")
}

/// LABELANCHOR: a streamed paragraph is closed for good, so a later label of its step gets an anchor of its own; an
/// anchor in a paragraph still open stays, and one between paragraphs comes first in the next one as in an eager run.
#[test]
fn labelanchor_a_spilled_anchor_is_made_again() {
  let xml = spilled(include_str!(
    "../../../tools/perfect_kernel/repros/cross-references/own_step_in_boxes_groups_and_macros.tex"
  ));
  for label in ["LABEL:g", "LABEL:h"] {
    let open = format!(r#"<anchor labels="{label}""#);
    let at = xml.find(&open).unwrap_or_else(|| panic!("{open}: {xml}"));
    let end = at + xml[at..].find("</anchor>").expect("its end");
    assert!(
      xml[at..end].contains(r#"<tag role="refnum">R3</tag>"#),
      "{label}: {xml}"
    );
  }
  let xml = spilled(include_str!(
    "../../../tools/perfect_kernel/repros/cross-references/own_step_between_paragraphs.tex"
  ));
  assert_eq!(xml.matches("<para").count(), 4, "{xml}");
}
