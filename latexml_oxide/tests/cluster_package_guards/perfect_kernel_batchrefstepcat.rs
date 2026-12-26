//! REFSTEPCAT: the counter names the kernel's steps hand on are letters, as latex.ltx passes them
//! (`ref_step_counter_planned`, `\lx@refstepcounter`, `\lx@stepcounter@within`, `step_float_counter`,
//! `\phantomsubcaption`), so a macro comparing them with `\ifx` matches: cleveref's `\cref@isinresetlist`
//! (cleveref.sty:658-685), whose prefix then holds the parents' values; a `\stepcounter` or `\@stpelt` patch; caption's
//! `\continuedfloat@captype` (caption.sty:505). Each repro's paragraphs whole, against pdflatex's; the base gave every
//! kernel step an empty prefix and no `\ifx` match.
use latexml::util::test::{convert_with, error_count, warning_count};

use super::perfect_kernel_batch84b::text;

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/cross-references/",
      $name,
      ".tex"
    ))
  };
}

/// Each `<p>` element's text, whole, in document order.
pub(super) fn paragraph_texts(xml: &str) -> Vec<String> {
  let mut out = Vec::new();
  let mut rest = xml;
  while let Some(start) = rest.find("<p") {
    let after = &rest[start + 2..];
    if !after.starts_with('>') && !after.starts_with(' ') {
      rest = after;
      continue;
    }
    let open = start + 2 + after.find('>').expect("p open tag") + 1;
    let close = open + rest[open..].find("</p>").expect("closed p");
    out.push(text(&rest[open..close]));
    rest = &rest[close..];
  }
  out
}

/// The prefix cleveref computes on a section, subsection, subsubsection, `\numberwithin` equation and `\counterwithin`
/// figure step, and on a user's `\refstepcounter` (already letters); then the `\ifx` readers of `\stepcounter`'s and
/// `\@stpelt`'s argument, a theorem's `\cref@currentlabel` and caption's `\continuedfloat@captype`; then subcaption's
/// `\phantomsubcaption` (caption_sty.rs), whose `sub` prefix to `\@captype` is letters as well.
#[test]
fn kernel_steps_pass_the_counter_name_in_letters() {
  for (name, tex, expected) in [
    (
      "cleveref_prefix_kernel_steps",
      repro!("cleveref_prefix_kernel_steps"),
      // (the two user steps' numbers, 2.1.1 and 1, are their labels' anchors': no page prints them)
      &[
        "S[]",
        "B[2]",
        "U[2,1]",
        "E[2].",
        "x",
        "F[2]. 2.1.1 O[2,1]. 1 R[].",
      ][..],
    ),
    (
      "kernel_steps_pass_counter_names_in_letters",
      repro!("kernel_steps_pass_counter_names_in_letters"),
      &[
        "Steps:[QQQQ] Stpelt:[PP].",
        "X",
        "H[2,1] L[[thm][1][2,1]2.1.1].",
        "x",
        "x",
        "Cap:[SAME].",
      ][..],
    ),
    (
      "cleveref_prefix_phantomsubcaption",
      repro!("cleveref_prefix_phantomsubcaption"),
      &["x", "A[1]", "P[1]", "See , and ."][..],
    ),
  ] {
    let (log, xml) = convert_with(tex, None);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}: {log}"
    );
    assert_eq!(paragraph_texts(&xml), expected, "{name}: {xml}");
  }
}
