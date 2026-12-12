//! A listings class group (`\@listingGroup`) closes only its own `ltx:text` (KPE #1357; Perl listings.sty.ltxml:1508-1518
//! states the intent). An HTML/XML tag group (`tag=**[s]<>`) holding a styled string that crosses a line break had its
//! text auto-closed at `</ltx:listingline>`; its close then skipped the upright `>`'s fontswitch text and walked out of the
//! line: an Error, or under an outer `ltx:text` the listing torn there. Witness 2312.11805 (1 Error, now 0).

use latexml::util::test::{assert_all_elements, assert_element, warning_count, xml_elements};

use super::perfect_kernel_batch46::{convert, error_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $name,
      ".tex"
    ))
  };
}

/// Repro A: the tag group ends on line 2 after its text auto-closed on line 1, so it closes nothing; line 2 keeps the
/// italic `y”` and an upright `>` (MAIN1337: "Attempt to close </ltx:text>, which isn't open").
#[test]
fn a_tag_group_after_a_string_across_lines_closes_nothing() {
  let (log, xml) = convert(
    repro!("listings_tag_group_after_string_across_lines_closes_nothing"),
    false,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_all_elements(&xml, "listingline", &[], &[
    r#"<listingline xml:id="lstnumberx1"><text class="ltx_lst_tag">&lt;p<text class="ltx_lst_space"> </text><text class="ltx_lst_string" font="italic">”x</text></text></listingline>"#,
    r#"<listingline xml:id="lstnumberx2"><text font="italic">y”</text>&gt;</listingline>"#,
  ]);
}

/// Repro B: the same listing in a minipage boxed under `\textbf` stays whole, its three lines in one `ltx:listing`
/// inside the minipage (MAIN1337: 4 Errors, line 3 torn out into the bold text after the box).
#[test]
fn a_listing_in_a_box_under_a_text_stays_whole() {
  let (log, xml) = convert(repro!("listings_in_a_box_under_a_text_stays_whole"), false);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "inline-block",
    &[r#"class="ltx_minipage""#],
    concat!(
      r#"<inline-block class="ltx_minipage" vattach="middle" width="142.3pt"><listing class="ltx_lst_language_HTML ltx_lstlisting" data="PHAgIngKeSI+Cno=" dataencoding="base64" datamimetype="text/plain">"#,
      r#"<listingline xml:id="lstnumberx1"><text class="ltx_lst_tag">&lt;p<text class="ltx_lst_space"> </text><text class="ltx_lst_string" font="italic">”x</text></text></listingline>"#,
      r#"<listingline xml:id="lstnumberx2"><text font="italic">y”</text>&gt;</listingline>"#,
      r#"<listingline xml:id="lstnumberx3"><text class="ltx_lst_identifier">z</text></listingline></listing></inline-block>"#,
    ),
  );
  assert_eq!(xml_elements(&xml, "listingline", &[]).len(), 3, "{xml}");
}
