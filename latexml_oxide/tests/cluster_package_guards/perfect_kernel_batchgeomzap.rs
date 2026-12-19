//! Red/green guards for batch GEOMZAP: option lists are stored and compared space-zapped, as latex.ltx stores them
//! (`\zap@space`, latex.ltx:18695): a repeat load's options against the first load's (`\@if@pti@ns` :18431), an option
//! passed after the load (`\@pass@ptions` :18517) and the class options a package reads (`\@classoptionslist` :18717).
//! Each guard converts its pdflatex-checked repro under `tools/perfect_kernel/repros/repeat_load_option_spaces/`.
use latexml::util::test::{assert_element, convert_files_with, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/repeat_load_option_spaces/",
      $path
    ))
  };
}

/// A repeat load whose options differ from the first load's only by spaces is no clash (geometry's `margin=1 in` after
/// `margin=1in`, 2605.07806; natbib's `sort & compress` after `sort&compress`): 0 errors, 0 warnings, and natbib keeps
/// its first load's numeric, sorted and compressed citations.
#[test]
fn a_repeat_load_compares_options_space_zapped() {
  let (log, xml) = convert_with(repro!("geometry_twice_spaced.tex"), None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "p", &[], "<p>Geometry twice.</p>");
  let (log, xml) = convert_with(repro!("natbib_twice_spaced.tex"), None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "cite",
    &[],
    r#"<cite class="ltx_citemacro_citep">[<bibref bibrefs="a,b" class="ltx_cite_sort ltx_cite_compress" separator="," show="Number" yyseparator=","/>]</cite>"#,
  );
}

/// `\PassOptionsToPackage{margin=1 in}{geometry}` after the load adds `margin=1in` to the options the clash test
/// reads, so the later `\usepackage[margin=1in]{geometry}` is no clash.
#[test]
fn an_option_passed_after_the_load_is_stored_space_zapped() {
  let (log, xml) = convert_with(repro!("pass_after_load_spaced.tex"), None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "p", &[], "<p>Passed after the load.</p>");
}

/// The class option `a4 paper` reaches a package declaring `a4paper` (`\@classoptionslist` zapped); the package is read
/// raw, under ar5iv.sty's `rawstyles`.
#[test]
fn the_class_option_list_is_space_zapped() {
  let (log, xml) = convert_files_with(
    repro!("class_option_spaced.tex"),
    &[("zpopt.sty", repro!("zpopt.sty"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "p", &[], r#"<p xml:id="p1.1">Seen: yes.</p>"#);
}
