//! Red/green guards for batch RUNAWAY395 round 3, binding defects the faithful tex.web §395 exposes: a paper's own old
//! `pgfrcs.code.tex` under TeX Live's pgf. Repros under `tools/perfect_kernel/repros/`; the row-shaped ones are guard
//! rows (`guard_rows.rs`).
use latexml::util::test::{assert_element, convert_files_with, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// pgfrcs.code.tex:54-131 (TL 2025) takes `\Provides…RCS{name}`, `$Header…$` and `[…] $Header…$`; a paper's own pgf
/// 2.10 copy takes only the `$` forms, so every TL pgf file's `\ProvidesFileRCS{…}` raised "Argument of \next has an
/// extra }" and tikz never loaded (1301.4975; pdflatex with the copy: 101 `!`, no PDF). The binding redefines the
/// three macros in TL's form after the copy. Repro tikz-pgf/old_pgfrcs (its stand-in copy beside it).
#[test]
fn old_pgfrcs_copy_takes_tl_call_forms() {
  let (log, xml) = convert_files_with(
    include_str!("../../../tools/perfect_kernel/repros/tikz-pgf/old_pgfrcs/old_pgfrcs.tex"),
    &[(
      "pgfrcs.code.tex",
      include_str!("../../../tools/perfect_kernel/repros/tikz-pgf/old_pgfrcs/pgfrcs.code.tex"),
    )],
    None,
  );
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p>First paragraph.</p></para>"#,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p3""#],
    r#"<para xml:id="p3"><p>Last paragraph.</p></para>"#,
  );
  let objects = xml_elements(&xml, "svg:foreignObject", &[]);
  assert_eq!(objects.len(), 1, "{xml}");
  assert!(
    objects[0].ends_with(">Node text</svg:foreignObject>"),
    "{xml}"
  );
}
