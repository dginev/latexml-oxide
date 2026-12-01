//! Red/green guards for batch JOVCITEBCA: a `\bibitem[\protect\citeauthoryear{…}{…}{…}]` label's reference forms under
//! a refused `\cite` — the label macros the kernel `\cite` runs (sect11.rs `label_macros_from_refused_cite`) and the
//! context an entry after its citation prints them in (`note_cite_label_macros`). Repros under
//! `tools/perfect_kernel/repros/index-bib/{jovcite,klucite}/`.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

const JOVCITE_STY: (&str, &str) = (
  "jovcite.sty",
  include_str!("../../../tools/perfect_kernel/repros/index-bib/jovcite/jovcite.sty"),
);

/// The jovcite repros' one entry, its label holding every argument (the lock's placeholder `\citeauthoryear`).
const JOVCITE_BIBLIST: &str = "<biblist><bibitem key=\"k\" xml:id=\"bib.bibx1\"><tags><tag role=\"refnum\">SmithSmith2000</tag>\
                               </tags><bibblock>\nSmith, A. (2000). A paper.\n</bibblock></bibitem></biblist>";

/// jovcite.sty (apacite-derived; 2202.08103, 1609.04757): its refused `\cite` begins with
/// `\def\citeauthoryear##1##2##3{\BCA{##1}{##2}}`, and `\BCA` exists only per key inside its own `\@@cite`. That
/// definition is not run at the kernel `\cite`, before or after the entry, so the label prints every argument (the
/// lock's placeholder) instead of an undefined `\BCA` with the year lost. RED on main 20d399a7e65: 1 error each,
/// refnum `<ERROR>\BCA</ERROR>SmithSmith`.
#[test]
fn jovcite_label_macro_calling_package_internals() {
  for source in [
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/jovcite/jovcite_label_cited_before.tex"
    ),
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/jovcite/jovcite_label_cited_after.tex"
    ),
  ] {
    let (log, xml) = convert_files_with(source, &[JOVCITE_STY], Some("ar5iv.sty"));
    assert!(!log.contains("Fatal:"), "{log}");
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_element(&xml, "biblist", &[], JOVCITE_BIBLIST);
  }
}

/// SolarPhysics.cls's `\klu@cite` (the REGFIXF shape, 1312.4435) makes `\citeauthoryear` locally over the class's aux
/// writer; with the citations in a group and a footnote before the bibliography, the entries' reference forms are
/// printed as those citations printed them, as pdflatex's `\cite` prints `\b@key` in its own context. Distinct from
/// `perfect_kernel_batchregfixf::refused_cite_redefines_a_defined_label_macro`: there the citations stand in the
/// bibliography's group. RED on main 20d399a7e65: refnum "“citeauthoryearAly1991", "“citeauthoryearLighthill1951".
#[test]
fn cite_in_a_group_sets_the_reference_forms() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/klucite/kluwer_cite_in_a_group_sets_the_labels.tex"
    ),
    &[(
      "klucite.cls",
      include_str!("../../../tools/perfect_kernel/repros/index-bib/klucite/klucite.cls"),
    )],
    Some("ar5iv.sty"),
  );
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "biblist",
    &[],
    "<biblist><bibitem key=\"a\" xml:id=\"bib.bibx1\"><tags><tag>[“citeauthoryearAly1991]</tag>\
     <tag role=\"refnum\">Aly, 1991</tag></tags><bibblock> J. Aly. A Title. 1991.\n</bibblock></bibitem>\
     <bibitem key=\"b\" xml:id=\"bib.bibx2\"><tags><tag>[“citeauthoryearLighthill1951]</tag>\
     <tag role=\"refnum\">Lighthill, 1951</tag></tags><bibblock> M. Lighthill. Another Title. 1951.\n</bibblock>\
     </bibitem></biblist>",
  );
}

/// No-regression rows (asked by the batch brief): natbib and the apacite binding parse a `\citeauthoryear` label at the
/// `\bibitem` (OXIDIZED_DESIGN_DIVERGENCES #738's natbib branch), a citation before and one after the entries; no
/// refused `\cite` is involved. Green on main 20d399a7e65.
#[test]
fn citeauthoryear_labels_under_natbib_and_apacite() {
  let tags = |key: &str, id: usize, year: &str, authors: &str, full: &str, text: &str| {
    format!(
      "<bibitem key=\"{key}\" xml:id=\"bib.bib{id}\"><tags><tag role=\"number\">{id}</tag><tag role=\"year\">{year}</tag>\
       <tag role=\"authors\">{authors}</tag><tag role=\"fullauthors\">{full}</tag>\
       <tag role=\"refnum\">{authors} ({year})</tag><tag role=\"key\">{key}</tag></tags><bibblock>\n{text}\n</bibblock>\
       </bibitem>"
    )
  };
  let biblist = format!(
    "<biblist>{}{}</biblist>",
    tags(
      "k",
      1,
      "2000",
      "Smith",
      "Smith and Jones",
      "Smith, A., and Jones, B. (2000). A paper."
    ),
    tags(
      "b",
      2,
      "1999",
      "Brown",
      "Brown",
      "Brown, C. (1999). Another."
    )
  );
  for source in [
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/jovcite/citeauthoryear_label_natbib.tex"
    ),
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/jovcite/citeauthoryear_label_apacite.tex"
    ),
  ] {
    let (log, xml) = convert_files_with(source, &[], Some("ar5iv.sty"));
    assert!(!log.contains("Fatal:"), "{log}");
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_element(&xml, "biblist", &[], &biblist);
  }
}

/// A refused `\cite`'s label macro whose body begins with `\relax`, `\protect` or a hook `\let` to `\relax` is run:
/// those have a meaning, and TeX's "Undefined control sequence" is a name with none (tex.web §370). RED on 4f268b80f07
/// (JOVCITEBCA round 1, which read a `\relax` meaning as undefined): refnums "LongShort2000", "OtherOth1999". A
/// `\relax`- or space-meaning hook that any definition of the run redefines is no no-op: the `…by_the_run` rows are RED
/// on a136f15a89b, the `…later_in_the_run` rows (the hook redefined after the label macro) on 74636074146.
#[test]
fn label_macro_led_by_relax_or_protect_runs() {
  let entries = |short: &str, oth: &str| {
    format!(
      "<biblist><bibitem key=\"a\" xml:id=\"bib.bibx1\"><tags><tag role=\"refnum\">{short} 2000</tag></tags>\
       <bibblock> A.\n</bibblock></bibitem><bibitem key=\"b\" xml:id=\"bib.bibx2\"><tags>\
       <tag role=\"refnum\">{oth} 1999</tag></tags><bibblock> B.\n</bibblock></bibitem></biblist>"
    )
  };
  let plain = entries("Short", "Oth");
  let year_only = "<biblist><bibitem key=\"a\" xml:id=\"bib.bibx1\"><tags><tag role=\"refnum\">2000</tag></tags>\
                   <bibblock> A.\n</bibblock></bibitem><bibitem key=\"b\" xml:id=\"bib.bibx2\"><tags>\
                   <tag role=\"refnum\">1999</tag></tags><bibblock> B.\n</bibblock></bibitem></biblist>"
    .to_string();
  let italic = entries(
    "<text font=\"italic\" xml:id=\"bib.bibx1.1\">Short</text>",
    "<text font=\"italic\" xml:id=\"bib.bibx2.1\">Oth</text>",
  );
  for (source, sty, biblist) in [
    (
      include_str!("../../../tools/perfect_kernel/repros/index-bib/labelhead/head_relax.tex"),
      (
        "lhrelax.sty",
        include_str!("../../../tools/perfect_kernel/repros/index-bib/labelhead/lhrelax.sty"),
      ),
      &plain,
    ),
    (
      include_str!("../../../tools/perfect_kernel/repros/index-bib/labelhead/head_protect.tex"),
      (
        "lhprotect.sty",
        include_str!("../../../tools/perfect_kernel/repros/index-bib/labelhead/lhprotect.sty"),
      ),
      &italic,
    ),
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/labelhead/head_let_relax_hook.tex"
      ),
      (
        "lhhook.sty",
        include_str!("../../../tools/perfect_kernel/repros/index-bib/labelhead/lhhook.sty"),
      ),
      &plain,
    ),
    // R2-B1: the hook a run redefines is not a no-op (pdflatex "[2000]", "[1999]")
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/labelhead/head_hook_redefined_by_the_run.tex"
      ),
      (
        "lhhookrun.sty",
        include_str!("../../../tools/perfect_kernel/repros/index-bib/labelhead/lhhookrun.sty"),
      ),
      &year_only,
    ),
    // and a space-meaning hook (`\@sptoken`) the run redefines (pdflatex "[2000]", "[1999]")
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/labelhead/head_space_hook_redefined_by_the_run.tex"
      ),
      (
        "lhsphookrun.sty",
        include_str!("../../../tools/perfect_kernel/repros/index-bib/labelhead/lhsphookrun.sty"),
      ),
      &year_only,
    ),
    // review B1 (rounds 3-4): the hook redefined after the label macro's definition (pdflatex "[2000]", "[1999]")
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/labelhead/head_hook_redefined_later_in_the_run.tex"
      ),
      (
        "lhhooklater.sty",
        include_str!("../../../tools/perfect_kernel/repros/index-bib/labelhead/lhhooklater.sty"),
      ),
      &year_only,
    ),
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/labelhead/head_space_hook_redefined_later_in_the_run.tex"
      ),
      (
        "lhsphooklater.sty",
        include_str!("../../../tools/perfect_kernel/repros/index-bib/labelhead/lhsphooklater.sty"),
      ),
      &year_only,
    ),
  ] {
    let (log, xml) = convert_files_with(source, &[sty], Some("ar5iv.sty"));
    assert!(!log.contains("Fatal:"), "{log}");
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_element(&xml, "biblist", &[], biblist);
  }
}

/// The head tested is the first command TeX runs in the label macro's body: past its braces, spaces and
/// `\relax`-meaning no-ops, `{ \BCA…}`, `{\protect\BCA…}` and `{\relax\BCA…}` reach jovcite's `\BCA`, which has no meaning
/// at the kernel `\cite`, so the definition is not run. RED on 4f268b80f07 (the space row): 1 error,
/// refnum `<ERROR>\BCA</ERROR>SmithSmith`; the `\protect`/`\relax` rows guard the reading of a `\relax` meaning.
#[test]
fn label_macro_head_is_the_first_command_run() {
  for source in [
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/jovcite/jovcite_label_head_after_space.tex"
    ),
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/jovcite/jovcite_label_head_after_protect.tex"
    ),
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/jovcite/jovcite_label_head_after_relax.tex"
    ),
  ] {
    let (log, xml) = convert_files_with(source, &[JOVCITE_STY], Some("ar5iv.sty"));
    assert!(!log.contains("Fatal:"), "{log}");
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_element(&xml, "biblist", &[], JOVCITE_BIBLIST);
  }
}

/// `\BCA` used once in the text before the citation is TeX's one error there; the error stub it leaves is no meaning
/// TeX has, so the label definition calling `\BCA` is still not run. RED on 4f268b80f07: refnum
/// `<ERROR>\BCA</ERROR>SmithSmith`, the year lost.
#[test]
fn label_macro_head_used_before_is_not_run() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/jovcite/jovcite_label_head_used_before.tex"
    ),
    &[JOVCITE_STY],
    Some("ar5iv.sty"),
  );
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(log.contains("Error:undefined:\\BCA"), "{log}");
  assert_element(&xml, "biblist", &[], JOVCITE_BIBLIST);
}
