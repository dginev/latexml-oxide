//! NOTELISTS: nested lists add each inner list counter to `\cl@…` once (KPE #1700), and `relocate_footnote` pairs
//! marks and texts through `Document`'s per-document note index rather than a whole-document XPath walk per note
//! (KPE #1701).
use latexml::util::test::{convert_with, convert_with_then};
use latexml_engine::latex_constructs::footnote_partner_checks;

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";
const RESET_LIST_PRINTED: &str =
  include_str!("../../../tools/perfect_kernel/repros/macro-state/reset_list_printed.tex");
const PATCHED_STPELT: &str = include_str!(
  "../../../tools/perfect_kernel/repros/macro-state/raw_step_with_a_patched_stpelt.tex"
);
const APOSTROPHE_MARK: &str =
  include_str!("../../../tools/perfect_kernel/repros/cross-references/mark_with_an_apostrophe.tex");

#[test]
fn nested_list_counter_enters_reset_list_once() {
  let (log, xml) = convert_with(RESET_LIST_PRINTED, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(xml.matches(r"\@elt {foo}").count(), 1, "{xml}");
  assert_eq!(xml.matches(r"\@elt {@itemizeii}").count(), 1, "{xml}");

  let (log, xml) = convert_with(PATCHED_STPELT, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(xml.matches("(@itemizeii)").count(), 1, "{xml}");
  assert!(xml.contains("<tag>3.</tag>"), "{xml}");
}

#[test]
fn footnote_index_pairs_marks_linearly_and_in_document_order() {
  // Red-first: apostrophe mark breaks the old single-quoted XPath literal.
  let (log, xml) = convert_with(APOSTROPHE_MARK, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(xml.contains("Prime text.</note> end."), "{xml}");
  assert!(!xml.contains(r#"role="footnotetext""#), "{xml}");

  // Work-count guard: 30 separated marks + texts take O(N) partner checks, not O(N^2).
  let separated = r"\documentclass{article}
\newcount\n
\begin{document}
\loop\advance\n 1 W\footnotemark[\the\n] \ifnum\n<30 \repeat
\par
\n=0 \loop\advance\n 1 \footnotetext[\the\n]{Sep \the\n.} \ifnum\n<30 \repeat
\end{document}";
  let before = footnote_partner_checks();
  let (log, xml, after) =
    convert_with_then(separated, Some(PRELOAD), |_| footnote_partner_checks());
  let checks = after - before;
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(!xml.contains(r#"role="footnotetext""#), "{xml}");
  assert!(xml.contains("Sep 30.</note>"), "{xml}");
  assert!(
    checks <= 60,
    "expected O(N) partner checks for 30 pairs, got {checks}"
  );

  // Document-order guard: a title mark built after a body mark precedes it in the DOM (m1a, m1, m1b).
  let out_of_order = r"\documentclass{article}
\renewcommand\thefootnote{\fnsymbol{footnote}}
\begin{document}
\section{Early}Body one\footnotemark[1] first.
\title{Title\footnotemark[1]}\author{Ann}\maketitle
Body two\footnotemark[1] last.
\footnotetext[1]{Shared $a+b$ text.}
\end{document}";
  let (log, xml) = convert_with(out_of_order, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let flat = xml.split_whitespace().collect::<Vec<_>>().join(" ");
  for want in [
    r#"xml:id="footnotex2"><tags> <tag>*</tag> <tag role="refnum">*</tag> <tag role="typerefnum">footnote *</tag> </tags>Shared <Math mode="inline" tex="a+b" text="a + b" xml:id="footnotex4.m1a">"#,
    r#"xml:id="footnotex1"><tags> <tag>*</tag> <tag role="refnum">*</tag> <tag role="typerefnum">footnote *</tag> </tags>Shared <Math mode="inline" tex="a+b" text="a + b" xml:id="footnotex4.m1">"#,
    r#"xml:id="footnotex3"><tags> <tag>*</tag> <tag role="refnum">*</tag> <tag role="typerefnum">footnote *</tag> </tags>Shared <Math mode="inline" tex="a+b" text="a + b" xml:id="footnotex4.m1b">"#,
  ] {
    assert!(flat.contains(want), "missing `{want}` in:\n{flat}");
  }
}
