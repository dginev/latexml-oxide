//! Red/green guards for batch OASICSAUTHOR (DG ruling 2026-12-19): the lipics binding's five-part `\author` (oasics-v2019
//! and the lipics classes) is one person per call; a first argument written as a comma list of names is several
//! creators, each with the call's affiliations, its email and ORCID on the first name only. Each converts a repro under
//! `tools/perfect_kernel/repros/class-bindings/oasics_author_name_list/` beside its stand-in class. Witness 1912.06300.
use latexml::util::test::{convert_files_with, xml_elements};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::creators,
};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/class-bindings/oasics_author_name_list/",
      $name
    ))
  };
}

fn strings(items: &[&str]) -> Vec<String> { items.iter().map(|item| item.to_string()).collect() }

/// `\author{Ann Able, Bob Baker, Cy Cole, Di Dee, Eve Ess}{Uni A}{ann@x.org}{orcid}{Grant A}`: five creators, each with
/// the affiliation, the email and ORCID the first's; the funding one note under the list as the class prints it. Red
/// (MAIN1403): one creator holding the five names, `Error:frontmatter:merged_creators`.
#[test]
fn oasics_author_comma_list_is_one_creator_per_name() {
  let (log, xml) = convert_files_with(
    repro!("oasics_author_name_list.tex"),
    &[("oasics-v2019.cls", repro!("oasics-v2019.cls"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    creators(&xml),
    vec![
      strings(&["Ann Able", "affiliation=Uni A", "email=ann@x.org", "orcid="]),
      strings(&["Bob Baker", "affiliation=Uni A"]),
      strings(&["Cy Cole", "affiliation=Uni A"]),
      strings(&["Di Dee", "affiliation=Uni A"]),
      strings(&["Eve Ess", "affiliation=Uni A"]),
      strings(&["Dan Dole", "affiliation=Uni B"]),
    ],
    "{xml}"
  );
  assert_eq!(
    xml_elements(&xml, "note", &[r#"role="funding""#]),
    strings(&[
      r#"<note role="funding" xml:id="id1"><text font="italic" xml:id="id1.1">Ann Able, Bob Baker, Cy Cole, Di Dee, Eve Ess </text>: Grant A</note>"#
    ]),
    "{xml}"
  );
}

/// The name list's meaning gate: a name and its suffix, a team beside a name, a brace-grouped `{Able, Ann}` and a name
/// without a comma stay one creator each, as written; an Oxford-comma list `Fay Fox, Gil Gray, and Hal Hart` is three.
/// Red (MAIN1403): the Oxford list one creator, `Error:frontmatter:merged_creators`.
#[test]
fn oasics_author_one_person_stays_whole() {
  let (log, xml) = convert_files_with(
    repro!("oasics_author_name_list_one_person.tex"),
    &[("oasics-v2019.cls", repro!("oasics-v2019.cls"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    creators(&xml),
    vec![
      strings(&["Ann Able, Jr.", "affiliation=Uni A"]),
      strings(&["The Kilo Collaboration, Bob Baker", "affiliation=Uni B"]),
      strings(&["Able, Ann", "affiliation=Uni B"]),
      strings(&["Ian Ivy", "affiliation=Uni B"]),
      strings(&["Fay Fox", "affiliation=Uni C"]),
      strings(&["Gil Gray", "affiliation=Uni C"]),
      strings(&["Hal Hart", "affiliation=Uni C"]),
    ],
    "{xml}"
  );
}
