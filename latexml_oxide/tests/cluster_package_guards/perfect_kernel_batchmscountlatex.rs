//! Guards for batch MSCOUNTLATEX round 3: latex.rs's format seam retracts plain's `\+` and `\mscount` only for a
//! document that is not plain TeX, and `state::remove_meaning_global` drops the name from every open group's undo
//! counts, so a LaTeX pool loaded inside a group (a braced `\input{…}`, a trigger) ends that group cleanly. The seam's
//! other shapes are guard rows (`macro-state/mscount_*`, `amstex/amstex_keeps_plain_mscount`).
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// A plain document whose braced `\input{inc}` loads the LaTeX pool inside a group: pdftex 0 `!`, every word kept
/// ("Defined.": plain's `\mscount` stays). The seam's own `\countdef` scratch once left an undo count its retraction did
/// not drop, and the group's end panicked.
#[test]
fn plain_braced_input_in_a_group_keeps_the_words() {
  let (log, xml) = convert_files_with(
    "\\catcode`\\@=11\nBefore. {\\input{inc} inside.} After group.\n\
     \\ifx\\mscount\\undefined Undefined.\\else Defined.\\fi\n\\bye\n",
    &[("inc.tex", "Included.\n")],
    Some("ar5iv.sty"),
  );
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">Before. Included. inside. After group. Defined.</p></para>"#,
  );
}

/// A plain document loading the LaTeX pool by a braced `\input{inc}` keeps plain's `\mscount` and `\+` (AutoTeX's
/// plain test, `state::plain_tex_document`): pdftex "Count 3." and the `\+` line's two cells, 0 `!`.
#[test]
fn plain_braced_input_keeps_mscount_and_tabalign() {
  let (log, xml) = convert_files_with(
    "\\input{inc}\n\\mscount=3 Count \\the\\mscount.\n\\settabs 2\\columns\n\\+ left&right\\cr\n\\bye\n",
    &[("inc.tex", "Included.\n")],
    Some("ar5iv.sty"),
  );
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &[],
    concat!(
      r#"<p xml:id="p1.1">Included. Count 3.<tabular vattach="bottom" xml:id="p1.1.1"><tr xml:id="p1.1.1.1">"#,
      r#"<td align="left" class="ltx_nopad_l ltx_nopad_r" xml:id="p1.1.1.1.1"><text width="234.9pt" "#,
      r#"xml:id="p1.1.1.1.1.1">left</text></td><td align="left" class="ltx_nopad_l ltx_nopad_r" "#,
      r#"xml:id="p1.1.1.1.2"><text xml:id="p1.1.1.1.2.1">right</text></td></tr></tabular></p>"#,
    ),
  );
}

/// With no preload, a LaTeX document whose pool loads inside a group — `\makeatletter`'s trigger, a braced `\input{x}`
/// beside a local `\def\+{\tabalign}` or inside a group holding a local `\mscount` — converts without a panic, and
/// plain's `\mscount` is gone (pdflatex 0 `!`, "Text. Undefined.").
/// The retraction of a name bound in the open group left its undo count, and the group's end panicked. The 11 errors are
/// the open row of a LaTeX pool loaded in a group losing its local definitions at the group's end (`\@@input`,
/// `\define@newfont`, the `\lx@enddocument@…` hooks), the same on the base.
#[test]
fn latex_pool_loaded_in_a_group_does_not_panic() {
  for opening in [
    "\\begingroup\\makeatletter\\endgroup",
    "{\\def\\+{\\tabalign}\\input{x}}",
    "\\begingroup\\let\\mscount\\mscount {\\input{x}}\\endgroup",
  ] {
    let (log, xml) = convert_files_with(
      &format!(
        "{opening}\n\\documentclass{{article}}\n\\begin{{document}}\nText. \\ifx\\mscount\\undefined Undefined.\\else Defined.\\fi\n\\end{{document}}\n"
      ),
      &[("x.tex", "%\n")],
      None,
    );
    assert!(!log.contains("Fatal:"), "{opening}: {log}");
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (11, 0),
      "{opening}: {log}"
    );
    assert!(xml.contains("Text. Undefined."), "{opening}: {xml}");
  }
}
