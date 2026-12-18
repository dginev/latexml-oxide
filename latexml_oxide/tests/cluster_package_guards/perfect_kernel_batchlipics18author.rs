//! Red/green guards for batch LIPICS18AUTHOR: a paper's lipics class copy that defines the five-part
//! `\def\author#1#2#3#4#5` has the lipics binding's five-part `\author` whatever the copy's name (lipics-v2018.cls:636,
//! lipics-v2018-adapted.cls:639, lipics_arxiv.cls:640; before, only lipics-v2019 and later by name, and the
//! affiliations, emails, ORCIDs and funding ran into the first paragraph). Each converts a repro under
//! `tools/perfect_kernel/repros/class-bindings/lipics_v2018_author/` beside its stand-in class, written for these tests.
use latexml::util::test::{convert_files_with, xml_elements};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::{creators, text},
};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/class-bindings/lipics_v2018_author/",
      $name
    ))
  };
}

fn strings(items: &[&str]) -> Vec<String> { items.iter().map(|item| item.to_string()).collect() }

/// Every start tag `<ref class="ltx_orcid" …>` of `xml`, whole.
fn orcid_links(xml: &str) -> Vec<String> {
  xml
    .match_indices(r#"<ref class="ltx_orcid""#)
    .map(|(at, _)| xml[at..at + xml[at..].find('>').expect("a start tag") + 1].to_string())
    .collect()
}

/// lipics-v2018's `\author{name}{affiliations}{email}{orcid}{funding}`: one creator per call, its affiliation, email
/// and ORCID contacts, the funding the name's footnote numbered from 1 among the authors' (:313-314, :645), the body's
/// footnote going on from them ("Body3" in pdflatex); nothing of it in the first paragraph. The same for the copy
/// renamed `lipics_arxiv` (1806.02647), which the binding answers by the name's prefix. Witnesses 1712.05513,
/// 1804.10044, 1807.08242, 1812.11119, 1901.03575, 2102.05736, 1905.06668, 1803.04452, 1806.02647.
#[test]
fn lipics_v2018_copy_author_reads_five_parts() {
  let tex = repro!("lipics_v2018_author_five_parts.tex");
  let class = repro!("lipics-v2018.cls");
  for name in ["lipics-v2018", "lipics_arxiv"] {
    let (log, xml) = convert_files_with(
      &tex.replace("{lipics-v2018}", &format!("{{{name}}}")),
      &[(
        format!("{name}.cls").as_str(),
        class
          .replace("{lipics-v2018}", &format!("{{{name}}}"))
          .as_str(),
      )],
      Some("ar5iv.sty"),
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}: {log}"
    );
    assert_eq!(
      creators(&xml),
      vec![
        strings(&[
          "Kevin Buchin",
          "mark=1",
          "affiliation=TU Eindhoven, Eindhoven, The Netherlands",
          "email=k.a.buchin@tue.nl",
          "orcid=",
        ]),
        strings(&[
          "Georg Moser",
          "affiliation=Department of CS Uni Innsbruck",
          "email=georg.moser@uibk.ac.at",
          "orcid=",
        ]),
        strings(&["Cy Cole", "mark=2", "affiliation=TU Berlin, Germany"]),
      ],
      "{name}: {xml}"
    );
    assert_eq!(
      xml_elements(&xml, "note", &[r#"role="thanks""#]),
      strings(&[
        r#"<note class="ltx_note_frontmatter ltx_thanks_funding" mark="1" role="thanks" xml:id="id1">supported by the NWO</note>"#,
        r#"<note class="ltx_note_frontmatter ltx_thanks_funding" mark="2" role="thanks" xml:id="id2">Grant C</note>"#,
      ]),
      "{name}: {xml}"
    );
    assert_eq!(
      orcid_links(&xml),
      strings(&[
        r#"<ref class="ltx_orcid" href="https://orcid.org/0000-0002-3022-7877" title="ORCID 0000-0002-3022-7877">"#,
        r#"<ref class="ltx_orcid" href="https://orcid.org/0000-0001-9240-6128" title="ORCID 0000-0001-9240-6128">"#,
      ]),
      "{name}: {xml}"
    );
    let paragraphs = xml_elements(&xml, "para", &[]);
    assert_eq!(paragraphs.len(), 1, "{name}: {xml}");
    assert!(
      paragraphs[0].starts_with(
        r#"<para xml:id="p1"><p xml:id="p1.1">Body<note mark="3" role="footnote" xml:id="footnote3">"#
      ),
      "{name}: {xml}"
    );
    assert_eq!(
      xml_elements(&paragraphs[0], "note", &[r#"role="footnote""#])
        .iter()
        .map(|note| text(note.split("</tags>").last().unwrap_or_default()))
        .collect::<Vec<_>>(),
      strings(&["A body note."]),
      "{name}: {xml}"
    );
  }
}

/// A renamed copy whose five-part `\author` gathers the funding into the class's Funding paragraph (lipics-v2019.cls
/// :618-633, 1902.11263's copy) is read by its copy as lipics-v2019 is by its name: the creator with its affiliation and
/// email, the funding the "name: funding" note; the one Warning the prefix fallback's (no binding of its own).
#[test]
fn lipics_v2019_style_copy_author_funding_note() {
  let (log, xml) = convert_files_with(
    repro!("lipics_v2019_style_copy_funding.tex"),
    &[("lipics_v2019_style.cls", repro!("lipics_v2019_style.cls"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains("Warning:missing_file:lipics_v2019_style"),
    "{log}"
  );
  assert_eq!(
    creators(&xml),
    vec![strings(&[
      "Ann Able",
      "affiliation=Uni A",
      "email=ann@x.org"
    ])],
    "{xml}"
  );
  assert_eq!(
    xml_elements(&xml, "note", &[r#"role="funding""#]),
    strings(&[
      r#"<note role="funding" xml:id="id1"><text font="italic" xml:id="id1.1">Ann Able</text>: Grant A</note>"#
    ]),
    "{xml}"
  );
  assert_eq!(
    xml_elements(&xml, "para", &[]),
    strings(&[r#"<para xml:id="p1"><p xml:id="p1.1">Body.</p></para>"#]),
    "{xml}"
  );
}

/// The same renamed copy declaring lipics-v2019's `anonymous` option (:191 `\DeclareOption{anonymous}`, 2010.09096's
/// no-lipics-v2019.cls), under `[anonymous]`: "Anonymous author" with "Anonymous affiliation", no email or funding
/// note, and the related version the class's placeholder, as lipics-v2019 by name (before, the real name and contacts).
#[test]
fn lipics_v2019_style_copy_anonymous_option() {
  let (log, xml) = convert_files_with(
    repro!("lipics_v2019_style_copy_anonymous.tex"),
    &[("lipics_v2019_style.cls", repro!("lipics_v2019_style.cls"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains("Warning:missing_file:lipics_v2019_style"),
    "{log}"
  );
  assert_eq!(
    creators(&xml),
    vec![strings(&[
      "Anonymous author",
      "affiliation=Anonymous affiliation"
    ])],
    "{xml}"
  );
  assert_eq!(
    xml_elements(&xml, "note", &[r#"role="funding""#]),
    Vec::<String>::new(),
    "{xml}"
  );
  assert_eq!(
    xml_elements(&xml, "pubnote", &[]),
    strings(&[
      r#"<pubnote name="Related Version " role="relatedversion">Anonymous related version(s)</pubnote>"#
    ]),
    "{xml}"
  );
  assert_eq!(
    xml_elements(&xml, "para", &[]),
    strings(&[r#"<para xml:id="p1"><p xml:id="p1.1">Body.</p></para>"#]),
    "{xml}"
  );
}
