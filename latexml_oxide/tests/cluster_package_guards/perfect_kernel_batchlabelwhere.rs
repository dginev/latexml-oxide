//! Guard for batch LABELWHERE: what the page prints for a reference to an unnumbered theorem and to a starred heading
//! beside a raw step (1304.7952, 2607.25933). The XML is guarded by the `% row:` lines of `cross-references/`.
use super::perfect_kernel_batchphantom::html_of;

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
