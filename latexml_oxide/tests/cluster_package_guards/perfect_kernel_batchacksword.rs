//! Guard for batch ACKSWORD: a block of acknowledgements without a printed heading keeps its entry in the contents.
//! (The headings themselves: the `% row:` lines of the repros under `class-bindings/`.)
use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchcliwire::run_in,
};

/// REVTeX's `prl` prints no heading and writes "Acknowledgments" to the contents (revtex4-2.cls:6584). Red: the entry
/// was "Acknowledgements", as was a heading.
#[test]
fn a_block_without_a_heading_is_in_the_contents() {
  let dir = tempfile::tempdir().expect("tempdir");
  let page = tempfile::tempdir().expect("tempdir");
  let dest = page.path().join("t.html");
  std::fs::write(
    dir.path().join("t.tex"),
    include_str!(
      "../../../tools/perfect_kernel/repros/class-bindings/revtex_prl_block_is_labelled.tex"
    ),
  )
  .expect("write t.tex");
  let dest_arg = dest.to_string_lossy().into_owned();
  let run = run_in(
    dir,
    &["t.tex", "--dest", &dest_arg, "--navigationtoc=context"],
    &[],
  );
  assert_eq!(
    (error_count(&run.stderr), warning_count(&run.stderr)),
    (0, 0),
    "{}",
    run.stderr
  );
  let html = std::fs::read_to_string(dest).expect("read t.html");
  assert_eq!(
    html
      .matches(r#"<span class="ltx_text ltx_ref_title">Acknowledgments</span>"#)
      .count(),
    1,
    "{html}"
  );
  assert!(!html.contains("Acknowledgements"), "{html}");
}
