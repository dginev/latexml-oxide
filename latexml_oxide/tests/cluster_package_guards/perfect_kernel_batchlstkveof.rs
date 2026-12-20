//! Guards for batch LSTKVEOF that a guard row cannot state (a message's text): the key-list runaway's name. The
//! count and text rows live in `tools/perfect_kernel/repros/listings-algorithms/*cut_off_by_the_end_of*`.
use latexml::util::test::convert_files_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// `\lstinline[language=C,` last in an `\input` file: the runaway is named `\lstinline`, the user's command
/// (pdflatex names its reader `\\lstinline`; listings.sty:1941, tex.web §392), not the binding's `\lx@lstinline`; the
/// call is dropped and the text kept (pdflatex 1 `!`, "Before. Inline —a+b— after text."). Distinct: `\lstinline`
/// reads its options outside `lst_read_under_setcatcodes`, through its own `read_call_arguments_of`.
#[test]
fn lstinline_runaway_names_lstinline() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/lstinline_options_cut_off_by_the_end_of_a_file.tex"
    ),
    &[],
    None,
  );
  let diagnostics: Vec<&str> = log
    .lines()
    .filter(|l| l.starts_with("Error:") || l.starts_with("Fatal:") || l.starts_with("Warning:"))
    .collect();
  assert_eq!(
    diagnostics,
    [r"Error:expected:\par File ended while scanning use of \lstinline"],
    "{log}"
  );
  assert_eq!(error_count(&log), 1, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert!(
    xml.contains("<p>Before. Inline —a+b— after text.</p>"),
    "{xml}"
  );
}
