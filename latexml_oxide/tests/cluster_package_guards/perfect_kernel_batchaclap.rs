//! Red/green guards for batch ACLAP: one binding for the 1994-2000 ACL and COLING styles (aclap, colacl, eaclap, colap)
//! and fullname.sty, whose citations are natbib's author-year ones over the acl.bst label
//! `\protect\citename{Names}Year`. Repros under `tools/perfect_kernel/repros/package-bindings/`.
use latexml::util::test::{assert_element, convert_files_with};

use super::{
  perfect_kernel_batch46::{convert_html_with, error_count, warning_count},
  perfect_kernel_batch84b::creators,
};

/// The whole `<p …>…</p>` element of `html` whose text starts with `start`.
fn paragraph<'a>(html: &'a str, start: &str) -> &'a str {
  let at = html
    .find(start)
    .unwrap_or_else(|| panic!("no {start:?} in {html}"));
  let open = html[..at].rfind("<p ").expect("an enclosing <p>");
  let close = at + html[at..].find("</p>").expect("a closing </p>") + "</p>".len();
  &html[open..close]
}

/// The advisor's probe: `\cite`, `\shortcite`, `\newcite` and a two-key `\cite` (aclap.sty:158-160) read the `.bbl`
/// labels as authors and year (cmp-lg9504027, cmp-lg9605007, cs0008014, cmp-lg9805008), and `\And` separates the two
/// authors. RED on MAINDEC10a: 3 errors (`\shortcite`, `\newcite`, `\citename` undefined), the keys printed.
#[test]
fn aclap_citations_read_citename_labels() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/aclap_citations_read_citename_labels.tex"
  );
  let (log, html) = convert_html_with(tex, "--preload=ar5iv.sty");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraph(&html, "Plain "),
    r##"<p id="p1.1" class="ltx_p">Plain <cite class="ltx_cite ltx_citemacro_cite">(Arnold et al., <a href="#bib.bib1" title="" class="ltx_ref">1988</a>)</cite>, short <cite class="ltx_cite ltx_citemacro_citeyearpar">(<a href="#bib.bib2" title="" class="ltx_ref">1992a</a>)</cite>, new <cite class="ltx_cite ltx_citemacro_citet">Chen and Lee (<a href="#bib.bib3" title="" class="ltx_ref">1994</a>)</cite> says, two <cite class="ltx_cite ltx_citemacro_cite">(Arnold et al., <a href="#bib.bib1" title="" class="ltx_ref">1988</a>; Beaven, <a href="#bib.bib2" title="" class="ltx_ref">1992a</a>)</cite>.</p>"##
  );
  let (log, xml) = latexml::util::test::convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(creators(&xml), vec![
    vec![
      "First Author".to_string(),
      "affiliation=Dept One".to_string()
    ],
    vec![
      "Second Author".to_string(),
      "affiliation=Dept Two".to_string()
    ],
  ]);
  assert_element(
    &xml,
    "bibitem",
    &[r#"key="Arnold:Relaxed""#],
    r#"<bibitem key="Arnold:Relaxed" xml:id="bib.bib1"><tags><tag role="number">1</tag><tag role="year">1988</tag><tag role="authors">Arnold et al.</tag><tag role="refnum">Arnold et al. (1988)</tag><tag role="key">Arnold:Relaxed</tag></tags><bibblock> D. Arnold. 1988. Relaxed compositionality.
</bibblock></bibitem>"#,
  );
}

/// colacl.sty's forms (colacl.sty:265-267) with a note, the optional argument printed after the year (:253-258
/// `\@citex[#1]`, :284 `\@newcite`), under `\usepackage` (cs0008014, cmp-lg9805008); eaclap and colap, of which no copy
/// was found, are the same binding. RED on MAINDEC10a: 3 errors (colacl), 2 (eaclap, colap: `\citename`, `\newcite`).
#[test]
fn colacl_citation_notes() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/package-bindings/colacl_citation_notes.tex");
  for style in ["colacl", "eaclap", "colap"] {
    let tex = tex.replace("\\usepackage{colacl}", &format!("\\usepackage{{{style}}}"));
    let (log, html) = convert_html_with(&tex, "--preload=ar5iv.sty");
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{style}: {log}"
    );
    // (each `~` a no-break space)
    assert_eq!(
      paragraph(&html, "Note "),
      r##"<p id="p1.1" class="ltx_p">Note <cite class="ltx_cite ltx_citemacro_cite">(Arnold et al., <a href="#bib.bib1" title="" class="ltx_ref">1988</a>, p.~3)</cite>, short <cite class="ltx_cite ltx_citemacro_citeyearpar">(<a href="#bib.bib2" title="" class="ltx_ref">1992a</a>, ch.~2)</cite>, new <cite class="ltx_cite ltx_citemacro_citet">Chen and Lee (<a href="#bib.bib3" title="" class="ltx_ref">1994</a>, p.~5)</cite>.</p>"##
        .replace('~', "\u{a0}"),
      "{style}"
    );
  }
}

/// A paper's own aclap.sty beside it is read as a stand-in's copy, and the binding's `\newcite` holds over the copy's
/// (FIDELITY_CHARTER §5: a binding wins over a shipped copy; OXIDIZED_DESIGN_DIVERGENCES #731), which reads the `\b@key`
/// data our `\bibitem` does not write and printed "?)" (cs0102021's colacl.sty, cmp-lg9704011's aclap.sty). The
/// copy is written here, from scratch. RED on MAINDEC10a: 1 error, "New ?) says.".
#[test]
fn aclap_shipped_copy_yields_to_binding() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/aclap_shipped_copy_yields_to_binding.tex"
  );
  let copy = "\\def\\newcite#1{\\@ifundefined{b@#1}{{\\bf ?})}{\\csname b@#1\\endcsname)}}\n";
  let (log, xml) = convert_files_with(tex, &[("aclap.sty", copy)], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">New <cite class="ltx_citemacro_citet"><bibref bibrefs="Chen:BagGen" separator=";" show="Authors Phrase1YearPhrase2" yyseparator=";"><bibrefphrase>(</bibrefphrase><bibrefphrase>)</bibrefphrase></bibref></cite> says.</p></para>"#,
  );
}

/// `{thesourcebibliography}` (aclap.sty:198-211, colacl.sty:312-322) is a second bibliography, headed "Sources of
/// Attested Examples". RED on MAINDEC10a: 2 errors (`\citename`, the environment undefined).
#[test]
fn aclap_sourcebibliography() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/aclap_sourcebibliography.tex"
  );
  let (log, xml) = latexml::util::test::convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "bibliography",
    &[r#"xml:id="biba""#],
    r#"<bibliography inlist="toc" xml:id="biba"><title>Sources of Attested Examples</title><biblist><bibitem key="Times:90" xml:id="biba.bib1"><tags><tag role="number">1</tag><tag role="year">1990</tag><tag role="authors">Times</tag><tag role="refnum">Times (1990)</tag><tag role="key">Times:90</tag></tags><bibblock> The Times. 1990.
</bibblock></bibitem></biblist></bibliography>"#,
  );
}

/// fullname.sty's `\cite`, `\shortcite` and `\namecite` (fullname.sty:12-22; cmp-lg9704011), the aclap family's forms;
/// the binding was a stub. RED on MAINDEC10a: "Plain [Arnold et al.,1988], short [Beaven,1992a], name [Chen and
/// Lee,1994] says."
#[test]
fn fullname_namecite() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/package-bindings/fullname_namecite.tex");
  let (log, html) = convert_html_with(tex, "--preload=ar5iv.sty");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraph(&html, "Plain "),
    r##"<p id="p1.1" class="ltx_p">Plain <cite class="ltx_cite ltx_citemacro_cite">(Arnold et al., <a href="#bib.bib1" title="" class="ltx_ref">1988</a>)</cite>, short <cite class="ltx_cite ltx_citemacro_citeyearpar">(<a href="#bib.bib2" title="" class="ltx_ref">1992a</a>)</cite>, name <cite class="ltx_cite ltx_citemacro_citet">Chen and Lee (<a href="#bib.bib3" title="" class="ltx_ref">1994</a>)</cite> says.</p>"##
  );
}
