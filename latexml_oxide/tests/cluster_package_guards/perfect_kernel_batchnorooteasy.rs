//! Red/green guard for batch NOROOTEASY: `\include` before `\begin{document}` warns as LaTeX does and inputs the name
//! as given (latex.ltx:9590-9633, `sect11.rs` `\include`; witness 2506.15424). The repro's own rows cannot read the
//! log's text, so this guard converts it and pins the warning whole; the sub-preamble sibling (silent) is a row repro,
//! `macro-state/include_in_a_subfile_preamble_is_silent.tex`.
use latexml::util::test::{convert_files_with, warning_count};

use super::perfect_kernel_batch46::error_count;

#[test]
fn include_in_the_preamble_warns_as_latex() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/macro-state/include_in_the_preamble_reads_the_name_as_given.tex"
  );
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  let warnings: Vec<&str> = log
    .lines()
    .filter(|line| line.contains("Warning:"))
    .map(str::trim)
    .collect();
  assert_eq!(
    warnings,
    [
      "Warning:latex:\\GenericWarning LaTeX Warning: \\include should only be used after \\begin{document}"
    ],
    "{log}"
  );
  let xml = xml.split_whitespace().collect::<Vec<_>>().join(" ");
  for para in [
    r#"<para xml:id="p1"> <p xml:id="p1.1">Defined in the preamble include.</p> </para>"#,
    r#"<para xml:id="p2"> <p xml:id="p2.1">Body chapter text.</p> </para>"#,
  ] {
    assert!(xml.contains(para), "{para} missing:\n{xml}");
  }
}
