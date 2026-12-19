//! Red/green guards for batch GUESSOPTOUT (issue 1393, OXIDIZED_DESIGN_DIVERGENCES 1334): latexml.sty's
//! `guesstabularheaders` / `noguesstabularheaders` take effect on a repeat load, the document's `\usepackage[…]{latexml}`
//! after a preload has loaded latexml.sty (`\lx@repeat@latexml@<opt>`), and only then: after the document's own first
//! load its options stand; a repeat option whose handler `\ProcessOptions` consumed is logged as an option clash, not as
//! applied. Each guard converts its pdflatex-checked repro under `tools/perfect_kernel/repros/alignment-bindings/`.
use latexml::util::test::{assert_element, convert_files_with, convert_with, xml_elements};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch92e::without_ids,
};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/",
      $path
    ))
  };
}

/// The repros' one tabular, its headers unguessed.
const UNGUESSED: &str = r#"<tabular vattach="middle" xml:id="p1.1">
  <tr xml:id="p1.1.1">
    <td align="left" xml:id="p1.1.1.1">Method</td>
    <td align="right" xml:id="p1.1.1.2">Precision</td>
    <td align="right" xml:id="p1.1.1.3">Recall</td>
  </tr>
  <tr xml:id="p1.1.2">
    <td align="left" border="t" xml:id="p1.1.2.1">Baseline</td>
    <td align="right" border="t" xml:id="p1.1.2.2">0.71</td>
    <td align="right" border="t" xml:id="p1.1.2.3">0.65</td>
  </tr>
  <tr xml:id="p1.1.3">
    <td align="left" xml:id="p1.1.3.1">Ours</td>
    <td align="right" xml:id="p1.1.3.2">0.83</td>
    <td align="right" xml:id="p1.1.3.3">0.79</td>
  </tr>
</tabular>"#;

/// The same tabular with its headers guessed (Perl Alignment.pm:390 `guess_alignment_headers`).
const GUESSED: &str = r#"<tabular class="ltx_guessed_headers" vattach="middle" xml:id="p1.1">
  <thead>
    <tr xml:id="p1.1.1">
      <td align="left" thead="column row" xml:id="p1.1.1.1">Method</td>
      <td align="right" thead="column" xml:id="p1.1.1.2">Precision</td>
      <td align="right" thead="column" xml:id="p1.1.1.3">Recall</td>
    </tr>
  </thead>
  <tbody>
    <tr xml:id="p1.1.2">
      <td align="left" border="t" thead="row" xml:id="p1.1.2.1">Baseline</td>
      <td align="right" border="t" xml:id="p1.1.2.2">0.71</td>
      <td align="right" border="t" xml:id="p1.1.2.3">0.65</td>
    </tr>
    <tr xml:id="p1.1.3">
      <td align="left" thead="row" xml:id="p1.1.3.1">Ours</td>
      <td align="right" xml:id="p1.1.3.2">0.83</td>
      <td align="right" xml:id="p1.1.3.3">0.79</td>
    </tr>
  </tbody>
</tabular>"#;

/// `tex` converted under the preload, without it and under `--preload=latexml.sty` (a first load no binding requested),
/// each with 0 errors and 0 warnings, has `expected` as its one tabular (ids only under ar5iv.sty, whose `ids` option
/// numbers the elements).
fn tabular_in_all_modes(tex: &str, expected: &str) {
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "tabular", &[], expected);
  for preload in [None, Some("latexml.sty")] {
    let (log, xml) = convert_with(tex, preload);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{preload:?}: {log}"
    );
    assert_eq!(
      xml_elements(&xml, "tabular", &[]),
      [without_ids(&xml_elements(expected, "tabular", &[])[0])],
      "{preload:?}: {xml}"
    );
  }
}

/// `\usepackage[noguesstabularheaders]{latexml}` turns the guess off under the preload as it does without it: the
/// repeat load digests `\lx@repeat@latexml@noguesstabularheaders`, where the classic `\ds@noguesstabularheaders` is
/// `\relax` after the preload's `\ProcessOptions` (latex.ltx:18594). Red (MAIN1394, preload): the guessed `<thead>`.
/// Repro alignment-bindings/noguesstabularheaders_after_a_preload.
#[test]
fn noguesstabularheaders_holds_after_a_preload() {
  tabular_in_all_modes(
    repro!("noguesstabularheaders_after_a_preload.tex"),
    UNGUESSED,
  );
}

/// `\usepackage[guesstabularheaders]{latexml}` after makecell (makecell_sty.rs sets the guess off) turns it back on,
/// under the preload as without it; a distinct path from the opt-out: the repeat sets the value back to true after a
/// binding's global false. Red (MAIN1394, preload): no `<thead>`. Repro
/// alignment-bindings/guesstabularheaders_after_makecell_after_a_preload.
#[test]
fn guesstabularheaders_after_makecell_restores_the_guess() {
  tabular_in_all_modes(
    repro!("guesstabularheaders_after_makecell_after_a_preload.tex"),
    GUESSED,
  );
}

/// The document's own `\usepackage{latexml}` then `\usepackage[noguesstabularheaders]{latexml}` keeps the first load's
/// options, as LaTeX does (pdflatex: "Option clash for package latexml") and Perl: the repeat handler applies only after
/// a first load TeX never saw (`latexml.sty_repeat_only_after_unseen_load`), and the document's first load after a
/// preload's is the one TeX sees. Distinct from the two above: the handler is withheld. Green on main; it guards
/// against running the repeat handler after the document's own first load.
/// Repro alignment-bindings/noguesstabularheaders_on_a_second_load_keeps_the_first.
#[test]
fn a_documents_own_second_load_keeps_the_first_options() {
  tabular_in_all_modes(
    repro!("noguesstabularheaders_on_a_second_load_keeps_the_first.tex"),
    GUESSED,
  );
}

/// A repeat load's option whose handler `\ProcessOptions` consumed (`\relax`: latexml.sty's `mathparserspeculate`, a
/// document package's `alpha`) or which has none (`foobarbaz`) applies nothing and is logged once per load with an Info
/// of ours, in Perl's wording; Perl logs it only after a first load with options (Package.pm:2586-2590, :2629: with
/// `--preload=[ids]latexml.sty`, "Option clash for file latexml.sty with options 'mathparserspeculate'"; silent for
/// relaxpkg's). The first load's options stand ("Val: none.", as pdflatex prints after its "Option clash for package
/// relaxpkg" error). Red (MAIN1394): "Applying option 'mathparserspeculate' …"
/// and "Applying option 'alpha' …", no Info for foobarbaz. Repro
/// alignment-bindings/repeat_load_consumed_options_are_not_applied.
#[test]
fn a_consumed_repeat_option_is_not_applied() {
  let (log, xml) = convert_files_with(
    repro!("repeat_load_consumed_options_are_not_applied.tex"),
    &[("relaxpkg.sty", repro!("repeat_load_relaxpkg.sty"))],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let infos: Vec<&str> = log
    .lines()
    .filter(|line| line.starts_with("Info:unexpected:options"))
    .collect();
  assert_eq!(
    infos,
    [
      "Info:unexpected:options Option clash for file latexml.sty with options 'mathparserspeculate,foobarbaz': the \
       options of its first load are kept",
      "Info:unexpected:options Option clash for file relaxpkg.sty with options 'alpha': the options of its first \
       load are kept",
    ],
    "{log}"
  );
  assert_eq!(
    xml_elements(&xml, "p", &[]),
    [r#"<p xml:id="p1.1">Val: none.</p>"#],
    "{xml}"
  );
}
