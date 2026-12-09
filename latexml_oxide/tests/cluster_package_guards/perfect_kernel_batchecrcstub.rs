//! Guards for batch ECRCSTUB: Elsevier's ecrc.sty, in no TeX Live, has a thin binding (latexml_contrib `ecrc_sty.rs`)
//! for the papers that ship no copy (its `% row:` repros, package-bindings/ecrc_*.tex, run by
//! `guard_rows::package_bindings`). A paper's own copy is read in the binding's place, as TeX reads it (DG 2026-12-09:
//! 1207.6920, 1601.00466 ship one): this is that guard.
use super::{
  convert_files_with,
  perfect_kernel_batch46::{error_count, warning_count},
};

/// A copy that is not the binding: its `\journalname` prints, it defines no `\runauth`, and its `\copyrightyear` is a
/// store (ecrc.sty v1.2a:246), which the loader's raw-package step makes the frontmatter's copyright.
const COPY: &str = "\\ProvidesPackage{ecrc}[2009/09/21 v1.0 ecrc]\n\
                    \\def\\journalname#1{\\gdef\\@journalname{#1}JN[#1]}\n\
                    \\def\\copyrightyear#1{\\gdef\\@copyrightyear{#1}}\n";

fn document(request: &str) -> String {
  format!(
    "\\documentclass[3p]{{elsarticle}}\n\\usepackage{{{request}}}\n\\copyrightyear{{2014}}\n\\begin{{document}}\n\
     \\begin{{frontmatter}}\n\
     \\title{{A Title}}\n\\end{{frontmatter}}\n\\journalname{{Nuclear Physics A}}\n\
     [\\ifdefined\\runauth defined\\else undefined\\fi] [\\ifdefined\\dochead defined\\else undefined\\fi]\n\
     \\end{{document}}\n"
  )
}

/// The paper's ecrc.sty, beside the document or in the directory its request names (`\usepackage{sty/ecrc}`), is read
/// alone, as the loader reads a raw package: the binding's setters are not defined, and the copy's stores reach the
/// frontmatter after it as they do with no binding (`\lx@package@loaded@raw`: the copyright year was lost
/// where no later raw package rerouted it, as 1601.00466's `nupha_ecrc` and 1403.7289's `subdepth` do).
#[test]
fn a_shipped_ecrc_copy_is_read_in_the_bindings_place() {
  let paragraph = "<p xml:id=\"p1.1\">JN[Nuclear Physics A] [undefined] [undefined]</p>";
  // (the subdirectory copy declares `ecrc`, as the shipped files do: LaTeX's provides Warning, as pdflatex gives it)
  for (request, file, warnings) in [("ecrc", "ecrc.sty", 0), ("sty/ecrc", "sty/ecrc.sty", 1)] {
    let (log, xml) = convert_files_with(&document(request), &[(file, COPY)], Some("ar5iv.sty"));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, warnings),
      "{request}: {log}"
    );
    let xml = xml.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(xml.contains(paragraph), "{request}: {xml}");
    assert!(!xml.contains("<pubnote"), "{request}: {xml}");
    assert!(
      xml.contains("<date name=\"©\" role=\"copyright\">2014</date>"),
      "{request}: {xml}"
    );
  }
}
