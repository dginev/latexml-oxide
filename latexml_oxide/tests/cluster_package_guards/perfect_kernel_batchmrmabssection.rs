//! MRMABSSECTION (row MRMABSSECTION): MRM.cls's `\abstract[2][]` (:1581-1589) sets the abstract's text under
//! `\let\section\@abssection` (:1573-1575, a run-in bold "#1:") and under its heading: the template's
//! `\abstract[Summary]{… \section{Purpose} …}` had sections nested in the abstract and the body's numbered from 5
//! (2506.14995, 2202.01479, 2409.04353, 2511.23135, 2608.27212). Each repro's pdflatex text is in its header.
use latexml::util::test::{assert_element, convert_files_with, convert_with, element_count};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The repro `$path` of `class_abstract/`.
macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/class_abstract/",
      $path
    ))
  };
}

/// Clean (0 errors, 0 warnings, no Fatal), the abstract whole, and the body's one section numbered 1.
fn assert_abstract(case: &str, log: &str, xml: &str, abstract_element: &str) {
  assert_eq!(
    (error_count(log), warning_count(log)),
    (0, 0),
    "{case}: {log}"
  );
  assert!(
    !log.lines().any(|l| l.starts_with("Fatal:")),
    "{case}: {log}"
  );
  assert_element(xml, "abstract", &[], abstract_element);
  assert_eq!(element_count(xml, "section", &[]), 1, "{case}: {xml}");
  assert_element(
    xml,
    "section",
    &[],
    "<section inlist=\"toc\" xml:id=\"S1\">
<tags>
<tag>1</tag>
<tag role=\"autoref\">section\u{a0}1<text xml:id=\"S1.1\"/></tag>
<tag role=\"refnum\">1</tag>
<tag role=\"typerefnum\">§1</tag>
</tags>
<title><tag close=\" \">1</tag>Introduction</title>
<para xml:id=\"S1.p1\">
<p xml:id=\"S1.p1.1\">Body text.</p>
</para>
</section>",
  );
}

/// The paper's copy beside it (a stand-in of its abstract code): its `\@abssection` labels, its heading the name; a
/// `\section*` gives the class's "*:" (the star read as the argument). Red on MAIN1242base: 3 Errors
/// (malformed:ltx:section), "Introduction" section 5; the starred one a section in the abstract. The label's `\ ` and
/// the source's space after `\section{…}` are both kept, as TeX sets both. The copy's `\let` in TeX's other spellings
/// (`\let \section \@abssection`, `\let\section=\@abssection`) is the same line: red on 52bb424827b, 3 Errors. A
/// copy the loader does not read (it declares `mrmlocal`) leaves the binding the class's `\@abssection`: red on
/// 52bb424827b, 1 Error (undefined:\section). Those are the class's at load, so global (a grouped `\abstract`; red on
/// 3b401df0ef5, 2 Errors undefined:\section, \abssection) and each its own (a paper's `\@abssection` stays, the class's
/// `\abssection` comes; red on 3b401df0ef5, 1 Error undefined:\abssection); a comment line inside the copy's `\let` is
/// skipped as TeX skips it (red on 3b401df0ef5, 3 Errors).
#[test]
fn batchmrmabssection_abstract_section_is_a_run_in_label() {
  let four = r#"<abstract inlist="toc" name="Summary" xml:id="abstract1">
<p xml:id="abstract1.1">Lead words.</p>
<p xml:id="abstract1.2"><text font="bold" xml:id="abstract1.2.1">Purpose:</text>  To test.</p>
<p xml:id="abstract1.3"><text font="bold" xml:id="abstract1.3.1">Methods:</text>  We probe.</p>
<p xml:id="abstract1.4"><text font="bold" xml:id="abstract1.4.1">Results:</text>  It works.</p>
<p xml:id="abstract1.5"><text font="bold" xml:id="abstract1.5.1">Conclusion:</text>  Done.</p>
</abstract>"#;
  let rows: [(&str, &str, &str, &str); 7] = [
    (
      "mrm_abstract_section_is_a_run_in_label",
      repro!("mrm_abstract_section_is_a_run_in_label.tex"),
      repro!("MRM.cls"),
      four,
    ),
    (
      "mrm_abstract_starred_section_is_the_class_reading",
      repro!("mrm_abstract_starred_section_is_the_class_reading.tex"),
      repro!("MRM.cls"),
      r#"<abstract inlist="toc" name="Summary" xml:id="abstract1">
<p xml:id="abstract1.1">Lead.</p>
<p xml:id="abstract1.2"><text font="bold" xml:id="abstract1.2.1">*:</text> Purpose To test.</p>
</abstract>"#,
    ),
    (
      "mrm_abstract_section_let_spaced",
      repro!("mrm_let_spaced/mrm_abstract_section_let_spaced.tex"),
      repro!("mrm_let_spaced/MRM.cls"),
      four,
    ),
    (
      "mrm_abstract_section_let_equals",
      repro!("mrm_let_equals/mrm_abstract_section_let_equals.tex"),
      repro!("mrm_let_equals/MRM.cls"),
      four,
    ),
    (
      "mrm_abstract_section_refused_copy",
      repro!("mrm_refused_copy/mrm_abstract_section_refused_copy.tex"),
      repro!("mrm_refused_copy/MRM.cls"),
      four,
    ),
    (
      "mrm_abstract_grouped",
      repro!("mrm_grouped_abstract/mrm_abstract_grouped.tex"),
      repro!("mrm_grouped_abstract/MRM.cls"),
      four,
    ),
    (
      "mrm_abstract_paper_abssection",
      repro!("mrm_paper_abssection/mrm_abstract_paper_abssection.tex"),
      repro!("mrm_paper_abssection/MRM.cls"),
      r#"<abstract inlist="toc" name="Summary" xml:id="abstract1">
<p xml:id="abstract1.1">Lead words.</p>
<p xml:id="abstract1.2"><text font="italic" xml:id="abstract1.2.1">Purpose.</text>  To test.</p>
<p xml:id="abstract1.3"><text font="italic" xml:id="abstract1.3.1">Methods.</text>  We probe.</p>
<p xml:id="abstract1.4"><text font="bold" xml:id="abstract1.4.1">Results:</text>  It works.</p>
<p xml:id="abstract1.5"><text font="italic" xml:id="abstract1.5.1">Conclusion.</text>  Done.</p>
</abstract>"#,
    ),
  ];
  for (case, tex, class, abstract_element) in rows {
    let (log, xml) = convert_files_with(tex, &[("MRM.cls", class)], Some("ar5iv.sty"));
    assert_abstract(case, &log, &xml, abstract_element);
  }
}

/// No copy (2202.01479 ships `mrm.cls`, which `\documentclass{MRM}` does not find): the class as distributed, so the
/// binding defines `\abssection` and its `\@abssection`. Red on MAIN1242base: 1 Error (undefined:\abssection),
/// "Purpose" a section in the abstract.
#[test]
fn batchmrmabssection_abstract_section_without_a_copy() {
  let (log, xml) = convert_with(
    repro!("mrm_no_copy/mrm_abstract_section_without_a_copy.tex"),
    Some("ar5iv.sty"),
  );
  assert_abstract(
    "mrm_abstract_section_without_a_copy",
    &log,
    &xml,
    r#"<abstract inlist="toc" name="Summary" xml:id="abstract1">
<p xml:id="abstract1.1">Lead.</p>
<p xml:id="abstract1.2"><text font="bold" xml:id="abstract1.2.1">Purpose:</text>  To test.</p>
<p xml:id="abstract1.3"><text font="bold" xml:id="abstract1.3.1">Methods:</text>  We probe.</p>
<p xml:id="abstract1.4"><text font="bold" xml:id="abstract1.4.1">Note:</text>  Starred.</p>
</abstract>"#,
  );
}
