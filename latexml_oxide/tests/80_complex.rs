#[macro_use]
extern crate latexml_engine;
#[macro_use]
extern crate latexml_codegen;
extern crate latexml_package;

mod helpers;

use std::rc::Rc;

use latexml::util::test::*;
use latexml_core::common::error::*;

const DIR: &str = "tests/complex";

// Perl t/80_complex.t, without si's `env => 'CI'`: the local gates run it too.
static REQUIRES: &RequirementTable = &[
  (
    "cleveref_minimal",
    Requirements::packages(&["cleveref.sty"]),
  ),
  (
    "figure_dual_caption",
    Requirements::packages(&["graphicx.sty"]).texlive_min(2021),
  ),
  (
    "figure_mixed_content",
    Requirements::packages(&[
      "algorithm.sty",
      "algorithmic.sty",
      "graphicx.sty",
      "ifthen.sty",
      "keyval.sty",
    ])
    .texlive_min(2021),
  ),
  (
    "si",
    Requirements::packages(&["siunitx.sty"])
      .texlive_min(2015)
      .golden_variant("siunitx-3.3", "siunitx.sty", is_siunitx_3_3),
  ),
  (
    "siunitx_v3",
    Requirements::packages(&["siunitx.sty"]).golden_variant(
      "siunitx-3.3",
      "siunitx.sty",
      is_siunitx_3_3,
    ),
  ),
];

/// A siunitx that version3.rs reads itself: its own rounding, brackets and product units (pdflatex); the main golden is
/// version2.rs's, which an older siunitx keeps.
fn is_siunitx_3_3(text: &str) -> bool { text.contains(r"\__siunitx_compound_quantity_auxii:nn ") }

pub fn complex_tests_dispatch(filename: &str) -> Option<Result<()>> {
  match filename {
    "xii" | "xii.latexml" => Some(helpers::xii_tex::load_definitions()),
    "labelled.latexml" => Some(helpers::labelled_tex::load_definitions()),
    _ => None,
  }
}

fn complex(name: &str) {
  latexml_test_single(
    &format!("tests/complex/{name}.tex"),
    name,
    DIR,
    Some(REQUIRES),
    Some(Rc::new(complex_tests_dispatch)),
  );
}

#[test]
fn xii_test() { complex("xii"); }

#[test]
fn figure_dual_caption_test() { complex("figure_dual_caption"); }

#[test]
fn hyperchars_test() { complex("hyperchars"); }

#[test]
fn figure_mixed_content_test() { complex("figure_mixed_content"); }

#[test]
fn hypertest_test() { complex("hypertest"); }

#[test]
fn labelled_test() { complex("labelled"); }

#[test]
fn versioned_fallback_test() { complex("versioned_fallback"); }

#[test]
fn cleveref_minimal_test() { complex("cleveref_minimal"); }

#[test]
fn equationnest_test() { complex("equationnest"); }

// Tests that need missing packages or have significant diffs

#[test]
fn aastex631_deluxetable_test() { complex("aastex631_deluxetable"); }

#[test]
fn acm_aria_test() { complex("acm_aria"); }

#[test]
fn aastex_test_test() { complex("aastex_test"); }

#[test]
fn aliceblog_test() { complex("aliceblog"); }

#[test]
fn physics_test() { complex("physics"); }

#[test]
fn si_test() { complex("si"); }

// siunitx v3 surface layered on the v2 vocabulary (arXiv/html_feedback#6624).
// Kept apart from si_test so that fixture stays byte-comparable with the Perl
// golden LaTeXML/t/complex/si.xml, which has no v3 coverage to compare against.
#[test]
fn siunitx_v3_test() { complex("siunitx_v3"); }

#[test]
fn tcilatex_minimal_test() { complex("tcilatex_minimal"); }
