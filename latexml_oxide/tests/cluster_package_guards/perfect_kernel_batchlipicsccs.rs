//! Red/green guards for batch LIPICSCCS: the LIPIcs and OASIcs title-block metadata read as the class prints it
//! (lipics-v2021.cls:423-462, :858-998; lipics-v2018.cls:390-432, :602, :683-710; the user's rulings 2026-12-17,
//! OXIDIZED_DESIGN_DIVERGENCES #1315).
//!
//! The ACM classification: from lipics-v2019 on one `ltx:classification` per `\ccsdesc`, its levels `A~B~C` joined by
//! " → " (every level kept, the class prints two), lipics-v2018's `\subjclass{\ccsdesc{…}}` one, both named and
//! schemed by the heading the class prints ("2012 ACM Subject Classification"; "1998 …" for lipics.cls and v2016). The
//! keywords an `ltx:keywords` named "Keywords and phrases"; the category, related version and supplement pubnotes named
//! by their headings, no dagger in the HTML, the class's placeholder under `anonymous`. OASIcs' classes are read by
//! the lipics binding. Each guard converts a repro under `tools/perfect_kernel/repros/class-bindings/` with no Error and
//! no Warning (the deprecated `\subjclass` one Warning) and asserts every element whole.
use latexml::util::test::{convert_files_with, convert_with, xml_elements};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch92g::clean_html,
};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/class-bindings/",
      $name
    ))
  };
}

/// A conversion of `tex` with `warnings` Warnings and no Error.
#[track_caller]
fn converted(tex: &str, warnings: usize) -> String {
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(
    (error_count(&log), warning_count(&log)),
    (0, warnings),
    "{log}"
  );
  xml
}

/// Every element `tag` of `xml`, whole.
fn all(xml: &str, tag: &str) -> Vec<String> { xml_elements(xml, tag, &[]) }

fn strings(items: &[&str]) -> Vec<String> { items.iter().map(|item| item.to_string()).collect() }

/// The ACM classification of a `lipics-v2021` paper with the class's heading, one entry per `\ccsdesc`, its levels
/// joined by " → " (the third kept, 2302.06420), and the keywords, category, related version and supplement named as
/// printed; the HTML headings read the class's, and the related version is no dagger note (1912.06110, ar5iv issue 75).
#[test]
fn lipics_ccsdesc_levels_keep_their_arrow_and_heading() {
  let tex = repro!("lipics_ccsdesc_arrow.tex");
  let xml = converted(tex, 0);
  let ccs = |text: &str| {
    format!(
      "<classification name=\"2012 ACM Subject Classification\u{a0}\" scheme=\"2012 ACM Subject Classification\">{text}</classification>"
    )
  };
  assert_eq!(
    all(&xml, "classification"),
    vec![
      ccs("Theory of computation → Logic"),
      ccs("Theory of computation → Finite Model Theory"),
      ccs(
        "Software and its engineering → Software notations and tools → Formal language definitions"
      ),
      ccs("Applied computing"),
    ],
    "{xml}"
  );
  assert_eq!(
    all(&xml, "keywords"),
    strings(&["<keywords name=\"Keywords and phrases\u{a0}\">word equations, spanners</keywords>"]),
    "{xml}"
  );
  assert_eq!(
    all(&xml, "pubnote"),
    strings(&[
      "<pubnote name=\"Category\u{a0}\" role=\"category\">Track A</pubnote>",
      "<pubnote name=\"Related Version\u{a0}\" role=\"relatedversion\">Full version: https://arxiv.org/abs/1912.06110</pubnote>",
      "<pubnote name=\"Supplementary Material\u{a0}\" role=\"supplement\">Code: https://example.org/code</pubnote>",
    ]),
    "{xml}"
  );
  assert!(all(&xml, "note").is_empty(), "{xml}");
  let html = clean_html(tex);
  assert_eq!(
    xml_elements(&html, "h6", &["ltx_title_classification"]),
    vec![
      r#"<h6 class="ltx_title ltx_title_classification">2012 ACM Subject Classification</h6>"#
        .to_string();
      4
    ],
    "{html}"
  );
  assert_eq!(
    xml_elements(&html, "span", &["ltx_role_relatedversion"]),
    strings(&[
      "<span class=\"ltx_pubnote ltx_role_relatedversion\"><span class=\"ltx_note_name\">Related Version\u{a0}</span>Full version: https://arxiv.org/abs/1912.06110</span>"
    ]),
    "{html}"
  );
  assert!(!html.contains("ltx_note_mark"), "{html}");
}

/// lipics-v2018's `\ccsdesc` is text inside `\subjclass` with every `~` an arrow (`\StrSubstitute`, :602): one
/// classification, the `\subjclass`, under "2012 ACM Subject Classification", no `scheme="AMS"`; the related version
/// and the supplement ("Supplement Material", :710) pubnotes, none for the empty `\category{}` (1712.05513, 1803.04452).
#[test]
fn lipics_v2018_subjclass_holds_its_ccsdesc_levels() {
  let xml = converted(repro!("lipics_v2018_subjclass_ccsdesc.tex"), 0);
  assert_eq!(
    all(&xml, "classification"),
    strings(&[
      "<classification name=\"2012 ACM Subject Classification\u{a0}\" scheme=\"2012 ACM Subject Classification\">Theory of computation → Logic → Logic and verification; Theory of computation → Formal languages and automata theory</classification>"
    ]),
    "{xml}"
  );
  assert_eq!(
    all(&xml, "pubnote"),
    strings(&[
      "<pubnote name=\"Related Version\u{a0}\" role=\"relatedversion\">Full version: https://arxiv.org/abs/1712.05513</pubnote>",
      "<pubnote name=\"Supplement Material\u{a0}\" role=\"supplement\">Code: https://example.org/code</pubnote>",
    ]),
    "{xml}"
  );
}

/// OASIcs' classes are lipics-v2021's renamed: the lipics binding reads them, so `\ccsdesc` is a classification, not a
/// store only the class's `{abstract}` prints (2107.00761); the supplement named by the copy's own heading, oasics-v2019's
/// "Supplement Material" (1912.06300); oasics-v2021's colours named for its series (`oasicsYellow`; its copy's `\lstset`
/// takes `oasicsLightGray`, :595; 2107.00761), which oasics-v2019 does not define.
#[test]
fn oasics_classes_read_by_the_lipics_binding() {
  let tex = repro!("oasics_v2021/oasics_ccsdesc_kept.tex");
  let copy = repro!("oasics_v2021/oasics-v2021.cls");
  let v2019 = copy
    .replace("oasics-v2021", "oasics-v2019")
    .replace("Supplementary Material", "Supplement Material");
  let tex2019 = tex
    .replace("oasics-v2021", "oasics-v2019")
    .replace(r"\textcolor{oasicsYellow}{marked}", "marked");
  for (class, tex, copy, supplement) in [
    (
      "oasics-v2021",
      tex.to_string(),
      copy.to_string(),
      "Supplementary Material",
    ),
    ("oasics-v2019", tex2019, v2019, "Supplement Material"),
  ] {
    let (log, xml) = convert_files_with(
      &tex,
      &[(format!("{class}.cls").as_str(), copy.as_str())],
      Some("ar5iv.sty"),
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{class}: {log}"
    );
    assert_eq!(
      all(&xml, "classification"),
      strings(&[
        "<classification name=\"2012 ACM Subject Classification\u{a0}\" scheme=\"2012 ACM Subject Classification\">Theory of computation → Graph algorithms analysis</classification>"
      ]),
      "{class}: {xml}"
    );
    assert_eq!(
      all(&xml, "keywords"),
      strings(&["<keywords name=\"Keywords and phrases\u{a0}\">graphs</keywords>"]),
      "{class}: {xml}"
    );
    assert_eq!(
      all(&xml, "pubnote"),
      vec![format!(
        "<pubnote name=\"{supplement}\u{a0}\" role=\"supplement\">Code: https://example.org/code</pubnote>"
      )],
      "{class}: {xml}"
    );
  }
}

/// Under lipics-v2021's `anonymous` option the class prints its placeholder for the related versions and the
/// supplements (:449-453), once each: no URL of the paper's.
#[test]
fn lipics_anonymous_hides_related_version_and_supplement() {
  let xml = converted(repro!("lipics_anonymous_related_version.tex"), 0);
  assert_eq!(
    all(&xml, "pubnote"),
    strings(&[
      "<pubnote name=\"Related Version\u{a0}\" role=\"relatedversion\">Anonymous related version(s)</pubnote>",
      "<pubnote name=\"Supplementary Material\u{a0}\" role=\"supplement\">Anonymous supplementary material</pubnote>",
    ]),
    "{xml}"
  );
  assert!(!xml.contains("https://"), "{xml}");
}

/// `\subjclass` by the class's version: lipics-v2016's "1998 ACM Subject Classification" (lipics-v2016.cls:656;
/// 1508.00510), and from lipics-v2019 on the class's Error (lipics-v2021.cls:893-896) — its text kept under the 2012
/// heading, with a Warning.
#[test]
fn lipics_subjclass_by_class_version() {
  let xml = converted(repro!("lipics_subjclass_heading_by_version.tex"), 0);
  assert_eq!(
    all(&xml, "classification"),
    strings(&[
      "<classification name=\"1998 ACM Subject Classification\u{a0}\" scheme=\"1998 ACM Subject Classification\">F.4.1 Mathematical Logic</classification>"
    ]),
    "{xml}"
  );
  assert_eq!(
    all(&xml, "keywords"),
    strings(&["<keywords name=\"Keywords and phrases\u{a0}\">logic</keywords>"]),
    "{xml}"
  );
  let xml = converted(repro!("lipics_v2021_subjclass_warns.tex"), 1);
  let ccs = |text: &str| {
    format!(
      "<classification name=\"2012 ACM Subject Classification\u{a0}\" scheme=\"2012 ACM Subject Classification\">{text}</classification>"
    )
  };
  assert_eq!(
    all(&xml, "classification"),
    vec![ccs("F.4.1"), ccs("Theory of computation → Logic")],
    "{xml}"
  );
}

/// Under the `autoref` option lipics-v2021 names the sectioning levels for English capitalised, through babel's
/// `\extras<language>` (v3.1.3:1129-1152), and the algorithm float (:1107-1108): "Section 1", not hyperref's
/// "section 1" (2102.12842, 2604.23171, 2606.28066).
#[test]
fn lipics_autoref_names_are_the_classs() {
  let xml = converted(repro!("lipics_autoref_names.tex"), 0);
  // the name and the number joined by hyperref's `\autoref` tie, U+00A0
  let tag = |name: &str, number: &str, id: &str| {
    format!("<tag role=\"autoref\">{name}\u{a0}{number}<text xml:id=\"{id}\"/></tag>")
  };
  assert_eq!(
    xml_elements(&xml, "tag", &[r#"role="autoref""#]),
    vec![
      tag("Section", "1", "S1.1"),
      tag("Subsection", "1.1", "S1.SS1.1"),
      tag("Subsubsection", "1.1.1", "S1.SS1.SSS1.1"),
      tag("Algorithm", "1", "algorithm1.2"),
    ],
    "{xml}"
  );
}

/// Every lipics version loads amsmath with `fleqn` (lipics-v2021.cls v3.1.3:562): the displays flush left, and an
/// author's `$` in `\[…\]` text in the display's box (amsmath.sty:2794-2812), not a math error.
#[test]
fn lipics_displays_are_flush_left() {
  let xml = converted(repro!("lipics_displays_flush_left.tex"), 0);
  let document = xml
    .find("<document")
    .map(|at| &xml[at..at + xml[at..].find('>').unwrap() + 1]);
  assert_eq!(
    document,
    Some(
      r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" class="ltx_authors_1line ltx_fleqn" xml:lang="en-GB">"#
    ),
    "{xml}"
  );
  assert_eq!(
    all(&xml, "XMText"),
    strings(&[r#"<XMText xml:id="S0.Ex1.m1.1.1.3.3"> for all </XMText>"#]),
    "{xml}"
  );
}
