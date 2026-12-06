//! Guards for batch QA47RA (row QA47R, the environment hooks' frame): `\begin` records `\@currenvir` and
//! `\@currenvline` in its group before `env/<name>/begin` runs (latex.ltx:15349-15352), on both of LaTeXML's paths — a
//! DefEnvironment's constructor (dialect.rs `def_environment`) and a `\newenvironment`'s macros (`\lx@setcurrenvir`).
//! `\inputlineno`, read by `\on@line`, is the input level's line (gullet.rs `get_input_locator`). Each row's oracle
//! (pdflatex, Perl, base) is in its repro header; the RED shape stays a catalog repro
//! (`label_hook_sets_the_reference_text_red`); `environment_begin_hook_leaves_a_group_open` is a guard row (QA47RE).
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// `(name, source, the whole paragraph pdflatex prints)`, each converted error- and warning-free.
const ROWS: &[(&str, &str, &str)] = &[
  // A DefEnvironment's begin hooks (the kernel's and etoolbox's) read its own name, as a `\newenvironment`'s do
  // (red: "[[center](quote)+center+[foo]].").
  (
    "environment_begin_hook_reads_its_environment",
    include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/environment_begin_hook_reads_its_environment.tex"
    ),
    r#"<p xml:id="p2.1">[[quote](quote)+itemize+[foo]].</p>"#,
  ),
  // A DefEnvironment's `\@currenvline`, the kernel's `\on@line` built directly by `set_currenvir` (its leading
  // space) (red: "[].").
  (
    "currenvline_is_set_by_begin",
    include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/currenvline_is_set_by_begin.tex"
    ),
    r#"<p xml:id="p1.2">[ on input line 16].</p>"#,
  ),
  // The macro path's `\@currenvline` (`\lx@setcurrenvir`), local to the group: an inner environment's ends with it
  // (red: "Hits: [][][][]().").
  (
    "currenvline_restored_after_an_inner_environment",
    include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/currenvline_restored_after_an_inner_environment.tex"
    ),
    r#"<p xml:id="p1.4">Hits: [ on input line 19][ on input line 22][ on input line 25][ on input line 26]( on input line 25).</p>"#,
  ),
  // A document's own `\on@line`, expanded at `\begin` with the source's `\inputlineno` (red: "[]").
  (
    "currenvline_follows_a_redefined_on_line",
    include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/currenvline_follows_a_redefined_on_line.tex"
    ),
    r#"<p xml:id="p1.1.1">[ at line 13]</p>"#,
  ),
];

#[test]
fn batchqa47ra_begin_records_its_environment_before_the_hooks() {
  for (name, tex, paragraph) in ROWS {
    let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
    assert_eq!(error_count(&log), 0, "{name}: errors\n{log}");
    assert_eq!(warning_count(&log), 0, "{name}: warnings\n{log}");
    let id = paragraph.split('"').nth(1).unwrap_or_default();
    assert_element(&xml, "p", &[&format!("xml:id=\"{id}\"")], paragraph);
  }
}

/// `(tag, its xml:id or other start-tag fragment, the whole element pdflatex prints)`.
type Element = (&'static str, &'static str, &'static str);
/// `(name, source, its elements)`, each converted error- and warning-free.
const INPUT_LINE_ROWS: &[(&str, &str, &[Element])] = &[
  // Past the token mouth a digest opens: a document hook, a begin hook, a footnote's and a caption's argument
  // (red: "[D0]A [Q0]", "[F0]", "[K0]").
  (
    "inputlineno_in_hooks_notes_and_captions",
    include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/inputlineno_in_hooks_notes_and_captions.tex"
    ),
    &[
      (
        "p",
        r#"xml:id="p1.1""#,
        "<p xml:id=\"p1.1\">[D14]A\n[Q16]</p>",
      ),
      (
        "note",
        r#"xml:id="footnote1""#,
        r#"<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>[F17]</note>"#,
      ),
      (
        "caption",
        "",
        r#"<caption><tag close=": ">Figure 1</tag>[K18]</caption>"#,
      ),
    ],
  ),
  // `\scantokens`' pseudo-file counts its own lines, for a macro, a footnote and `\begin`'s `\@currenvline` read
  // inside it; the document's line returns after it (red in QA47RA r0: "[S19] [T19] [U20] [M21] [N22] [O22]",
  // "[F23]", "( on input line 25)").
  (
    "inputlineno_in_scantokens_is_the_pseudo_files",
    include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/inputlineno_in_scantokens_is_the_pseudo_files.tex"
    ),
    &[
      (
        "p",
        r#"xml:id="p1.1""#,
        r#"<p xml:id="p1.1">A
[S1] [T1]

[U20]
[M1]
[N1]
[O2]
<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>[F1]</note></p>"#,
      ),
      (
        "p",
        r#"xml:id="p2.2""#,
        r#"<p xml:id="p2.2">( on input line 1).</p>"#,
      ),
    ],
  ),
];

#[test]
fn batchqa47ra_inputlineno_reads_the_input_level() {
  for (name, tex, elements) in INPUT_LINE_ROWS {
    let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
    assert_eq!(error_count(&log), 0, "{name}: errors\n{log}");
    assert_eq!(warning_count(&log), 0, "{name}: warnings\n{log}");
    for (tag, attr, element) in *elements {
      let attrs: &[&str] = if attr.is_empty() { &[] } else { &[attr] };
      assert_element(&xml, tag, attrs, element);
    }
  }
}
