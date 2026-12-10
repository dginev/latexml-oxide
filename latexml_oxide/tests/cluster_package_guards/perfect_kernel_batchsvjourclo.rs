//! Red/green guards for batch SVJOURCLO: a paper's svjour.cls copy reads its journal option file by
//! `\InputIfFileExists{sv\CurrentOption.clo}` (svjour.cls:87-91) and, without it, stops at "No valid journal specified
//! in option list" (:93-95), the rest of the class unread. Where TeX finds no such file, the svepj.clo, svcmp.clo and
//! svglobal.clo bindings answer, only to a class's `\DeclareOption*`; a file that exists is read as before
//! (`author_files::BOUND_WHERE_ABSENT`). Witnesses hep-lat0604004, hep-lat0606006, nucl-ex0607018, 1201.6028 (the copy
//! as journal.cls). Repros under
//! `tools/perfect_kernel/repros/stand-in-copies/journal_option_files/` (the class copy cut to its journal check).
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/stand-in-copies/journal_option_files/",
      $path
    ))
  };
}

/// Convert `tex` beside the cut svjour.cls copy and `files`: `(errors, warnings)`, its first paragraph is `p`. Returns
/// the log and the XML.
fn convert(tex: &str, files: &[(&str, &str)], counts: (usize, usize), p: &str) -> (String, String) {
  let mut all = vec![("svjour.cls", repro!("svjour.cls"))];
  all.extend_from_slice(files);
  let (log, xml) = convert_files_with(tex, &all, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), counts, "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    &format!("<p xml:id=\"p1.1\">{p}</p>"),
  );
  (log, xml)
}

/// `[epj]` without svepj.clo: the binding answers, the class reads on past its journal check (`\describelabel`,
/// svjour.cls:227), and svepj.clo's `\hugehead` is defined. Red (MAINDEC09c): 3 errors, 1 warning — the journal
/// check, `\hugehead` and `\describelabel` undefined (nucl-ex0607018's `\hugehead`).
#[test]
fn epj_without_its_option_file() {
  let (log, _) = convert(
    repro!("epj_without_its_option_file.tex"),
    &[],
    (0, 0),
    "Body.\nRead.",
  );
  assert!(log.contains("(Loading svepj.clo"), "{log}");
}

/// `[epj,nopacs]`: svepj.clo's `nopacs`, declared while the class processes its options, is the next option's
/// (`\if@nopacs` true, as pdflatex). Distinct from the `[epj]` row: an option the option file declares. Red
/// (MAINDEC09c): 2 errors, 2 warnings ("nopacs" not found, `\if@nopacs` undefined).
#[test]
fn epj_nopacs_without_its_option_file() {
  convert(
    repro!("epj_nopacs_without_its_option_file.tex"),
    &[],
    (0, 0),
    "PACS off.",
  );
}

/// `[cmp]`: svcmp.clo's `\communicated` closes the paper with "Communicated by …" (svcmp.clo:44-49; 1301.4049,
/// 1711.03503, 1808.00085). Distinct: the svcmp binding and a command that writes content. Red (MAINDEC09c): 2 errors.
#[test]
fn cmp_without_its_option_file() {
  let (_, xml) = convert(
    repro!("cmp_without_its_option_file.tex"),
    &[],
    (0, 0),
    "Body.",
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p2\""],
    "<para class=\"ltx_noindent\" xml:id=\"p2\"><p xml:id=\"p2.1\"><text fontsize=\"90%\" xml:id=\"p2.1.1\">\
     Communicated by A. Editor</text></p></para>",
  );
}

/// `[global]`: the svglobal binding, which declares nothing a document uses (its `\subclass` is sv_support's), lets
/// the class read on. Red (MAINDEC09c): 2 errors (the journal check, `\describelabel` undefined).
#[test]
fn global_without_its_option_file() {
  let (log, _) = convert(
    repro!("global_without_its_option_file.tex"),
    &[],
    (0, 0),
    "Body.\nRead.",
  );
  assert!(log.contains("(Loading svglobal.clo"), "{log}");
}

/// No-regression (the brief's control): a paper that ships svepj.clo has it read as part of the class copy, not the
/// binding — the output is MAINDEC09c's, byte for byte (the 56 census papers shipping one: hep-ph0504019, 0710.1789).
#[test]
fn epj_with_its_option_file_reads_the_file() {
  let (log, _) = convert(
    repro!("epj_with_its_option_file.tex"),
    &[("svepj.clo", repro!("svepj.clo"))],
    (0, 0),
    "Body.\nRead.",
  );
  assert!(
    !log.contains("(Loading svepj.clo")
      && log.contains("SVJour Class option: svepj.clo for The European Physical Journal"),
    "{log}"
  );
}

/// No-regression: an option no file answers keeps the class's own Error and stop (math0503642's `invmat`, 0807.0619's
/// `manmat`), as pdflatex.
#[test]
fn unknown_journal_option_keeps_the_class_error() {
  let (log, _) = convert(repro!("unknown_journal_option.tex"), &[], (1, 1), "Body.");
  assert!(
    log.contains("No valid journal specified in option list"),
    "{log}"
  );
}

/// No-regression (the brief's row): with no class copy the svjour binding alone serves `[epj]`; no option file is read.
#[test]
fn epj_without_a_class_copy_is_the_binding_alone() {
  let (log, xml) = convert_files_with(
    "\\documentclass[epj]{svjour}\n\\begin{document}\nBody.\n\\end{document}\n",
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(!log.contains("(Loading svepj.clo"), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">Body.</p>",
  );
}

/// Convert `tex` with `files` beside it (no svjour copy): `(errors, warnings)`; returns the log and the XML.
fn convert_alone(tex: &str, files: &[(&str, &str)], counts: (usize, usize)) -> (String, String) {
  let (log, xml) = convert_files_with(tex, files, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), counts, "{log}");
  (log, xml)
}

/// A `.clo` no binding names keeps base's route: a class's `\makeatother\input{optcatcodes.clo}` reads the file under
/// the class's catcodes, `\x@z` being `\x` then `@z` (pdflatex "Result: X@z."). Distinct: the definitions-mode `\input`
/// route (`content::takes_the_binding_route`). Red (round 0): 1 error, `\x@z` undefined.
#[test]
fn unbound_option_file_keeps_its_catcodes() {
  let (_, xml) = convert_alone(
    repro!("unbound_option_file_keeps_its_catcodes.tex"),
    &[
      ("optcatcodes.cls", repro!("optcatcodes.cls")),
      ("optcatcodes.clo", repro!("optcatcodes.clo")),
    ],
    (0, 0),
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">Result: X@z.</p>",
  );
}

/// A missing `.clo` whose version-stripped name is bound (`svcmp2.clo`, `svcmp.clo`) is missing under its own name, and
/// no binding answers it. Distinct: the binding ladder's fallback for an unbound name. Red (round 0): the Warning
/// `missing_file:svcmp2`.
#[test]
fn missing_option_file_keeps_its_name() {
  let (log, xml) = convert_alone(
    repro!("missing_option_file_keeps_its_name.tex"),
    &[("optmissing.cls", repro!("optmissing.cls"))],
    (0, 1),
  );
  assert!(log.contains("Warning:missing_file:svcmp2.clo "), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">Unbound.</p>",
  );
}

/// Outside a class copy's read, the svepj.clo and svcmp.clo bindings are no file to `\IfFileExists` and
/// `\InputIfFileExists` (pdflatex "Not found. Missing."). Distinct: the existence test
/// (`author_files::bound_only_for_a_copy`). Red (round 0): "Found. Loaded.Bound.".
#[test]
fn option_file_binding_is_no_file_in_a_document() {
  let (_, xml) = convert_alone(
    repro!("option_file_binding_is_no_file_in_a_document.tex"),
    &[],
    (0, 0),
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">Not found.\nMissing.\nUnbound.</p>",
  );
}

/// Outside a class copy's read, `\input{svcmp.clo}` (a class's: the definitions route) and `\input{svepj.clo}` (the
/// document's: the content route) find no file and no binding, as pdflatex ("File `svcmp.clo' not found."). Distinct
/// from the existence test: the `\input` route (`content::takes_the_binding_route`). Red (6ad0a6679fe): 0 errors,
/// "Bound.Bound.".
#[test]
fn option_file_binding_is_not_input_outside_the_class() {
  let (log, xml) = convert_alone(
    repro!("option_file_binding_is_not_input_outside_the_class.tex"),
    &[("optbound.cls", repro!("optbound.cls"))],
    (1, 1),
  );
  assert!(
    log.contains("Warning:missing_file:svcmp.clo ")
      && log.contains("Error:missing_file:svepj.clo "),
    "{log}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">Unbound.Unbound.</p>",
  );
}

/// A svjour.cls copy under another name (`\ProvidesClass{myjournal}`; 1201.6028 ships v1.11 as journal.cls) is no
/// stand-in copy, but its `\DeclareOption*` asks for `svglobal.clo` all the same, and the binding answers
/// (`author_files::bound_only_for_a_copy`: a class's default option). Distinct: the class's name plays no part. Red
/// (MAINDEC09c and round 1): 2 errors, 1 warning.
#[test]
fn global_in_a_renamed_class_copy() {
  let (log, xml) = convert_alone(
    repro!("global_in_a_renamed_class_copy.tex"),
    &[("myjournal.cls", repro!("myjournal.cls"))],
    (0, 0),
  );
  assert!(log.contains("(Loading svglobal.clo"), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">Body.\nRead.</p>",
  );
}

/// The copy's `\AtEndOfClass{\IfFileExists{svcmp.clo}…}`, outside its `\DeclareOption*`, finds no file (pdflatex "Not
/// found."), though the epj binding answered the option. Distinct: where the binding's scope ends. Red (round 1):
/// "Found.".
#[test]
fn option_file_binding_is_no_file_after_the_class_option() {
  let (_, xml) = convert_alone(
    repro!("at_end_of_class/option_file_binding_is_no_file_after_the_class_option.tex"),
    &[("svjour.cls", repro!("at_end_of_class/svjour.cls"))],
    (0, 0),
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">Body. Not found.</p>",
  );
}
