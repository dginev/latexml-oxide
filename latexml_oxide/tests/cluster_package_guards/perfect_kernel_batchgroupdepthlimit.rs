//! GROUPDEPTHLIMIT (DG 2026-12-30, OD 1622): more than `state::GROUP_DEPTH_LIMIT` open groups is an endless loop's
//! Fatal, raised at the next digestion step; what was digested before it is kept. The shapes are guard rows:
//! `boxes-groups/group_loop_*` and `index-bib/glossary_field_opening_groups_without_end`.
use latexml::util::test::convert_with_status;
use latexml_core::state::GROUP_DEPTH_LIMIT;

const FATAL: &str =
  "Fatal:Timeout:GroupLimit Group nesting limit of 10000 exceeded, infinite loop?";

fn diagnostics(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter(|l| {
      ["Fatal:", "Error:", "Warning:"]
        .iter()
        .any(|c| l.starts_with(c))
    })
    .collect()
}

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
  let (log, xml, _, code) = nested(GROUP_DEPTH_LIMIT);
  assert_eq!((diagnostics(&log), code), (Vec::new(), 0), "{log}");
  for text in ["Before.", "deep", "After."] {
    assert_eq!(xml.matches(text).count(), 1, "{text}: {xml}");
  }

  let (log, xml, _, code) = nested(GROUP_DEPTH_LIMIT + 1);
  assert_eq!((diagnostics(&log), code), (vec![FATAL], 3), "{log}");
  assert_eq!(xml.matches("Before.").count(), 1, "{xml}");
  assert!(!xml.contains("deep") && !xml.contains("After."), "{xml}");
}

/// `\loop\begingroup\iftrue\repeat` repeats a window of 7 tokens too: the group limit comes first and keeps the text,
/// where the cycle guard's `Timeout:Recursion` came after 2.7 million open groups.
#[test]
fn the_loop_macros_group_loop_is_the_group_limits_fatal() {
  let (log, xml, _, code) = convert_with_status(
    include_str!(
      "../../../tools/perfect_kernel/repros/boxes-groups/group_loop_of_the_loop_macro.tex"
    ),
    Some("ar5iv.sty"),
  );
  assert_eq!((diagnostics(&log), code), (vec![FATAL], 3), "{log}");
  assert_eq!(xml.matches("Before.").count(), 1, "{xml}");
}
