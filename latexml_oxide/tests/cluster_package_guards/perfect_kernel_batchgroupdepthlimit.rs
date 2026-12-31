//! GROUPDEPTHLIMIT (DG 2026-12-30, OD 1622): more than `state::GROUP_DEPTH_LIMIT` open groups is an endless loop's
//! Fatal, raised at the next digestion step; what was digested before it is kept. The shapes are guard rows:
//! `boxes-groups/group_loop_*` and `index-bib/glossary_field_opening_groups_without_end`.
use latexml::util::test::convert_with_status;
use latexml_core::state::GROUP_DEPTH_LIMIT;

/// 10,000 `\begingroup`s open at once and closed again are clean; one more is the Fatal, logged once, status 3, with
/// the text before it kept. (pdflatex stops at 255: "TeX capacity exceeded, sorry [grouping levels=255]".)
#[test]
fn the_group_past_the_limit_is_the_fatal() {
  let nested = |groups: usize| {
    let (open, close) = (
      "\\begingroup\n".repeat(groups),
      "\\endgroup\n".repeat(groups),
    );
    convert_with_status(
      &format!(
        "\\documentclass{{article}}\n\\begin{{document}}\nBefore.\n\n{open}deep{close}\n\nAfter.\n\\end{{document}}\n"
      ),
      Some("ar5iv.sty"),
    )
  };
  let diagnostics = |log: &str| -> Vec<String> {
    log
      .lines()
      .filter(|l| {
        ["Fatal:", "Error:", "Warning:"]
          .iter()
          .any(|c| l.starts_with(c))
      })
      .map(str::to_string)
      .collect()
  };

  let (log, xml, _, code) = nested(GROUP_DEPTH_LIMIT);
  assert_eq!((diagnostics(&log), code), (Vec::new(), 0), "{log}");
  for text in ["Before.", "deep", "After."] {
    assert_eq!(xml.matches(text).count(), 1, "{text}: {xml}");
  }

  let (log, xml, _, code) = nested(GROUP_DEPTH_LIMIT + 1);
  assert_eq!(
    (diagnostics(&log), code),
    (
      vec![
        "Fatal:Timeout:GroupLimit Group nesting limit of 10000 exceeded, infinite loop?"
          .to_string()
      ],
      3
    ),
    "{log}"
  );
  assert_eq!(xml.matches("Before.").count(), 1, "{xml}");
  assert!(!xml.contains("deep") && !xml.contains("After."), "{xml}");
}
