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
/// labels as authors and year (cmp-lg9504027, cmp-lg9605007, cs0008014, cmp-lg9805008), a three-author name list whole,
/// and `\And` separates the two authors. RED on MAINDEC10a: 3 errors (`\shortcite`, `\newcite`, `\citename`
/// undefined), the keys printed; on c2305594c00 "(Marcus, Santorini)" and "Marcus (Santorini)".
#[test]
fn aclap_citations_read_citename_labels() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/aclap_citations_read_citename_labels.tex"
  );
  let (log, html) = convert_html_with(tex, "--preload=ar5iv.sty");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraph(&html, "Plain "),
    r##"<p id="p1.1" class="ltx_p">Plain <cite class="ltx_cite ltx_citemacro_cite">(Arnold et al., <a href="#bib.bib1" title="" class="ltx_ref">1988</a>)</cite>, short <cite class="ltx_cite ltx_citemacro_citeyearpar">(<a href="#bib.bib2" title="" class="ltx_ref">1992a</a>)</cite>, new <cite class="ltx_cite ltx_citemacro_citet">Chen and Lee (<a href="#bib.bib3" title="" class="ltx_ref">1994</a>)</cite> says, two <cite class="ltx_cite ltx_citemacro_cite">(Arnold et al., <a href="#bib.bib1" title="" class="ltx_ref">1988</a>; Beaven, <a href="#bib.bib2" title="" class="ltx_ref">1992a</a>)</cite>, three <cite class="ltx_cite ltx_citemacro_cite">(Marcus, Santorini, and Marcinkiewicz, <a href="#bib.bib4" title="" class="ltx_ref">1993</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citet">Marcus, Santorini, and Marcinkiewicz (<a href="#bib.bib4" title="" class="ltx_ref">1993</a>)</cite>.</p>"##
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
  // The names whole, commas and all (aclap.sty:158 `\def\citename##1{##1, }`), not natbib's split at the first ", "
  // (cs0008014, cmp-lg9704011, cs0106039).
  assert_element(
    &xml,
    "bibitem",
    &[r#"key="Marcus:Penn""#],
    r#"<bibitem key="Marcus:Penn" xml:id="bib.bib4"><tags><tag role="number">4</tag><tag role="year">1993</tag><tag role="authors">Marcus, Santorini, and Marcinkiewicz</tag><tag role="refnum">Marcus, Santorini, and Marcinkiewicz (1993)</tag><tag role="key">Marcus:Penn</tag></tags><bibblock> M. Marcus et al. 1993. Penn.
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
/// copy, written here, is aclap.sty:159-160 and its `\@citexb` (two of the binding's public names, so it is read).
/// RED on MAINDEC10a: 0 errors, 1 Warning (Citation undefined), "New ?) says.".
#[test]
fn aclap_shipped_copy_yields_to_binding() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/aclap_shipped_copy_yields_to_binding.tex"
  );
  let copy = r"\def\shortcite{\def\citename##1{}\@internalcite}
\def\newcite{\leavevmode\def\citename##1{{##1} (}\@internalciteb}
\def\@internalciteb{\@ifnextchar [{\@tempswatrue\@citexb}{\@tempswafalse\@citexb[]}}
\def\@citexb[#1]#2{\@ifundefined{b@#2}{{\bf ?})\@warning{Citation `#2' on page \thepage \space undefined}}%
  {\csname b@#2\endcsname)}}
";
  let (log, xml) = convert_files_with(tex, &[("aclap.sty", copy)], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(
    log.contains(
      "The paper's aclap.sty defines 2 of the 8 public names its binding defines (3 names of its own): read as the \
       file its binding stands in for"
    ),
    "{log}"
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">New <cite class="ltx_citemacro_citet"><bibref bibrefs="Chen:BagGen" separator=";" show="Authors Phrase1{}{}{}YearPhrase2" yyseparator=";"><bibrefphrase>(</bibrefphrase><bibrefphrase>)</bibrefphrase></bibref></cite> says.</p></para>"#,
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
/// the binding was a stub; a three-author name list whole, a braced comma kept. RED on MAINDEC10a: "Plain [Arnold et
/// al.,1988], short [Beaven,1992a], name [Chen and Lee,1994] says, …"; on c2305594c00 "(Marcus, Santorini)".
#[test]
fn fullname_namecite() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/package-bindings/fullname_namecite.tex");
  let (log, html) = convert_html_with(tex, "--preload=ar5iv.sty");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraph(&html, "Plain "),
    r##"<p id="p1.1" class="ltx_p">Plain <cite class="ltx_cite ltx_citemacro_cite">(Arnold et al., <a href="#bib.bib1" title="" class="ltx_ref">1988</a>)</cite>, short <cite class="ltx_cite ltx_citemacro_citeyearpar">(<a href="#bib.bib2" title="" class="ltx_ref">1992a</a>)</cite>, name <cite class="ltx_cite ltx_citemacro_citet">Chen and Lee (<a href="#bib.bib3" title="" class="ltx_ref">1994</a>)</cite> says, three <cite class="ltx_cite ltx_citemacro_cite">(Marcus, Santorini, and Marcinkiewicz, <a href="#bib.bib4" title="" class="ltx_ref">1993</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citet">Marcus, Santorini, and Marcinkiewicz (<a href="#bib.bib4" title="" class="ltx_ref">1993</a>)</cite>, braced <cite class="ltx_cite ltx_citemacro_citet">Siegel and Castellan, Jr. (<a href="#bib.bib5" title="" class="ltx_ref">1988</a>)</cite>.</p>"##
  );
  // fullname.sty:35's `\citename##1{##1, }`: the names whole.
  let (log, xml) = latexml::util::test::convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "bibitem",
    &[r#"key="Marcus:Penn""#],
    r#"<bibitem key="Marcus:Penn" xml:id="bib.bib4"><tags><tag role="number">4</tag><tag role="year">1993</tag><tag role="authors">Marcus, Santorini, and Marcinkiewicz</tag><tag role="refnum">Marcus, Santorini, and Marcinkiewicz (1993)</tag><tag role="key">Marcus:Penn</tag></tags><bibblock> M. Marcus et al. 1993. Penn.
</bibblock></bibitem>"#,
  );
}

/// A blank key list cites nothing, where the forms through LaTeX's own `\cite` (aclap.sty:157-159) print "(?)" and warn
/// "Citation ` ' undefined": one Warning each for `\cite{}`, `\shortcite{}` and `\cite{ }` (the binding's
/// `acl_internal_citation`); `\newcite{}`, the style's own `\@citexb`, warns in neither. RED on c2305594c00: 0 warnings.
#[test]
fn aclap_empty_cite_warns() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/aclap_empty_cite_warns.tex"
  );
  let (log, html) = convert_html_with(tex, "--preload=ar5iv.sty");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 3), "{log}");
  assert_eq!(
    log
      .matches("Citation ` ' undefined: a blank key cites nothing")
      .count(),
    3,
    "{log}"
  );
  assert_eq!(
    paragraph(&html, "A  B  C"),
    r##"<p id="p1.1" class="ltx_p">A  B  C  D  E.</p>"##
  );
}
