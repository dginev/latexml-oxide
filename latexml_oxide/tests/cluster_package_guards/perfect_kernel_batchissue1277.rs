//! Issue 1277: `--init=latex.ltx` failed on a tree whose glyphtounicode.tex ends with `\input glyphtounicode-cmex`.
//! `\pdftexrevision` was Perl's 19 beside a banner naming the tree's pdfTeX, so latex.ltx:22153-22166 took its
//! pre-1.40.22 branch and read the file inside an `\edef`, where LaTeX's `\input` breaks. The init's own guard is
//! `dump_gate_init::latex_ltx_init_reads_a_glyphtounicode_that_inputs_another`.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// `\pdftexrevision` is the revision `\pdftexbanner` names (pdfTeX 1.40.<rev>), and latex.ltx's test of it reads a file
/// whose last line inputs another by `\input`, as pdflatex does ("SAME INNER.", 0 `!`). Red (MAINDEC09d): 19 beside
/// the banner's 28, the `\edef` branch, 9 Errors and a Fatal (no document). Both are token bodies, as Perl's: `\meaning`
/// shows the expansion (`macro:->28` on TL 2025; the OT1 `>` is `¿`). Red (0f6cb555a41): `macro:->CODE(pdftexrevision)`,
/// "DIFFERENT DIFFERENT". Repro expansion-primitives/pdftexrevision_is_the_trees_pdftex.
#[test]
fn pdftexrevision_is_the_banners_pdftex() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/expansion-primitives/pdftexrevision_is_the_trees_pdftex.tex"
    ),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">SAME INNER.</p>"#,
  );
  // the tree's revision, as the first paragraph's banner agreement checked it
  let revision = xml
    .split_once("[macro:-¿")
    .and_then(|(_, rest)| rest.split_once(']'))
    .map_or("", |(revision, _)| revision);
  assert!(
    revision.len() == 2 && revision.bytes().all(|b| b.is_ascii_digit()),
    "{xml}"
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p2.1""#],
    &format!(r#"<p xml:id="p2.1">[macro:-¿{revision}] SAME SAME</p>"#),
  );
}
