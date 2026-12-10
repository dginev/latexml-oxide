//! Guards for OMNIJOINTAUTHOR: an unlabelled affiliation or address set after one `\author` call that names several
//! people on one line is that line's (the resolver's `call_line`, OXIDIZED_DESIGN_DIVERGENCES #1283; DG's FMWITNESS
//! ruling of 2026-11-27). Witnesses quant-ph0408146 (`\author{J. Sherson$^1$, B. Julsgaard$^2$, and E. S.
//! Polzik$^2$}` and one `\affil`, ships kapproc.cls) and astro-ph0209066 (`\author{Dany Vanbeveren and Erwin De
//! Donder}`, one `\affil`, two addresses). One guard per path: the shared affiliation (XML and HTML), the e-mail no name
//! spells (left where Perl's rule puts it), the e-mail spelling an author off the line, the address list by place, a
//! line's name a mark answers left out, the row above ending the line, an unmarked line directly under marked names
//! (IEEEtran), amsart's `\address`, an entry with marks of its own left whole; and the controls the brief names (one
//! `\author` per name, marked lines, AASTeX 5). Each repro is pdflatex-checked (0 `!`) and converts with no Error or
//! Warning.

use latexml::util::test::{convert_to_html_page, convert_with, error_count, warning_count};

use super::perfect_kernel_batch84b::creators;

const PRELOAD: &str = "ar5iv.sty";

macro_rules! kapproc {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/class-bindings/kapproc/",
      $path
    ))
  };
}

#[track_caller]
fn convert_clean(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml
}

/// The creators as `creators` reads them, from string rows.
fn want(rows: &[&[&str]]) -> Vec<Vec<String>> {
  rows
    .iter()
    .map(|row| row.iter().map(|s| (*s).to_string()).collect())
    .collect()
}

/// Every `<creator …>…</creator>` element of `xml`, whole.
fn creator_elements(xml: &str) -> Vec<&str> {
  xml
    .match_indices("<creator ")
    .map(|(at, _)| {
      &xml[at..at + xml[at..].find("</creator>").expect("closed creator") + "</creator>".len()]
    })
    .collect()
}

/// A joint `\author{A, B, and C}` followed by one `\affil`: each name it prints owns the affiliation, as the class prints
/// it under the whole line (kapproc.cls:928). Base gave it to Cy Cole alone (row OMNIJOINTAUTHOR).
#[test]
fn joint_author_shares_its_affiliation() {
  let xml = convert_clean(kapproc!("kapproc_joint_author_affil.tex"));
  assert_eq!(creator_elements(&xml), [
    "<creator role=\"author\">\n    <personname>Ann Able</personname>\n    <contact name=\"Affiliation:\u{a0}\" role=\"affiliation\">Univ X</contact>\n  </creator>",
    "<creator before=\"\u{2003}\u{2003}\" role=\"author\">\n    <personname>Bob Baker</personname>\n    <contact name=\"Affiliation:\u{a0}\" role=\"affiliation\">Univ X</contact>\n  </creator>",
    "<creator before=\"\u{2003}\u{2003}\" role=\"author\">\n    <personname>Cy Cole</personname>\n    <contact name=\"Affiliation:\u{a0}\" role=\"affiliation\">Univ X</contact>\n  </creator>",
  ]);
}

/// The same repro's HTML: each author's notes hold the affiliation.
#[test]
fn joint_author_html_shares_its_affiliation() {
  let html =
    convert_to_html_page(kapproc!("kapproc_joint_author_affil.tex")).expect("an HTML page");
  let start = html
    .find("<div class=\"ltx_authors\">")
    .expect("an authors block");
  let end = start + html[start..].find("</div>").expect("closed authors block") + "</div>".len();
  let author = |name: &str| {
    format!(
      "<span class=\"ltx_creator ltx_role_author\">\n<span class=\"ltx_personname\">{name}\n</span><span \
       class=\"ltx_author_notes\"><span class=\"ltx_author_notes_content\">\n<span class=\"ltx_contact \
       ltx_role_affiliation\"><span class=\"ltx_contact_name\">Affiliation:\u{a0}</span>Univ X\n</span></span></span></span>"
    )
  };
  let before = "\n<span class=\"ltx_author_before\">\u{2003}\u{2003}</span>";
  assert_eq!(
    &html[start..end],
    format!(
      "<div class=\"ltx_authors\">\n{}{before}{}{before}{}</div>",
      author("Ann Able"),
      author("Bob Baker"),
      author("Cy Cole")
    )
  );
}

/// An `\email` after the joint line whose address spells none of its names stays where Perl's rule puts it, the last
/// name's: an address is one person's, and no nameless creator is made for it (FMNAMELESS, DG 2026-11-27; row
/// JOINTEMAILNOTE). OMNIJOINTAUTHOR r0 made it a creator of its own (1110.4868, 1910.08220, 2001.07138, 2109.10467,
/// astro-ph9803258).
#[test]
fn joint_author_unspelled_email_stays_the_last_names() {
  let xml = convert_clean(kapproc!("kapproc_joint_author_affil_email.tex"));
  assert_eq!(
    creators(&xml),
    want(&[
      &["Ann Able", "affiliation=Univ X"],
      &["Bob Baker", "affiliation=Univ X"],
      &["Cy Cole", "affiliation=Univ X", "email=office@x.org"],
    ]),
    "{xml}"
  );
}

/// An `\email` after a joint line that spells an author of an earlier call is that author's (`respell_emails`, any
/// live author), kapproc and amsart; the line's own `\affil`/`\address` both its names'. OMNIJOINTAUTHOR r0 made the
/// address a creator of its own (review B2, probes r17 and r18).
#[test]
fn email_spelling_an_author_off_the_line_is_that_authors() {
  let wanted = |role: &str| {
    want(&[
      &["Ann Able", &format!("{role}=Univ X"), "email=able@x.org"],
      &["Bob Baker", &format!("{role}=Univ Y")],
      &["Cy Cole", &format!("{role}=Univ Y")],
    ])
  };
  let xml = convert_clean(kapproc!("kapproc_joint_author_email_spells_other.tex"));
  assert_eq!(creators(&xml), wanted("affiliation"), "{xml}");
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/sectioning-frontmatter/amsart_joint_author_email_spells_other.tex"
  ));
  assert_eq!(creators(&xml), wanted("address"), "{xml}");
}

/// A list of one address per name of the line, none spelling another name than its place's: each the name at its place
/// (FIDELITY_CHARTER §4's author-order step; astro-ph0209066's `dvbevere@…, ededonde@…`). Base gave both to Erwin De
/// Donder.
#[test]
fn joint_author_email_list_goes_by_place() {
  let xml = convert_clean(kapproc!("kapproc_joint_author_email_list.tex"));
  assert_eq!(
    creators(&xml),
    want(&[
      &[
        "Dany Vanbeveren",
        "affiliation=Univ X",
        "email=dvbevere@x.org"
      ],
      &[
        "Erwin De Donder",
        "affiliation=Univ X",
        "email=ededonde@x.org"
      ],
    ]),
    "{xml}"
  );
}

/// Two names joined by the word "and" in one `\author`: both own the `\affil` (base: Bob Baker alone).
#[test]
fn two_names_share_their_affiliation() {
  let xml = convert_clean(kapproc!("kapproc_two_names_and_affil.tex"));
  assert_eq!(
    creators(&xml),
    want(&[&["Ann Able", "affiliation=Univ X"], &[
      "Bob Baker",
      "affiliation=Univ X"
    ]]),
    "{xml}"
  );
}

/// The line's name whose mark an entry of the role answers takes no unmarked one (user ruling R1): `Ann Able, Bob
/// Baker$^1$`'s Univ Y after `\affil{$^1$Univ X}` is Ann's (base: Bob's).
#[test]
fn unmarked_affiliation_skips_a_name_a_mark_answers() {
  let xml = convert_clean(kapproc!("kapproc_joint_author_marked_and_unmarked.tex"));
  assert_eq!(creator_elements(&xml), [
    "<creator role=\"author\">\n    <personname>Ann Able</personname>\n    <contact name=\"Affiliation:\u{a0}\" role=\"affiliation\">Univ Y</contact>\n  </creator>",
    "<creator before=\"\u{2003}\u{2003}\" role=\"author\">\n    <personname>Bob Baker</personname>\n    <contact name=\"Affiliation:\u{a0}\" role=\"affiliation\"><sup xml:id=\"id1\">1</sup>Univ X</contact>\n  </creator>",
  ]);
}

/// A `\\` row of the `\author` under the first names ends the line: the `\affil` after it is the last row's names'
/// (base: Di Dunn's alone).
#[test]
fn affiliation_after_two_rows_is_the_last_rows() {
  let xml = convert_clean(kapproc!("kapproc_joint_author_rows.tex"));
  assert_eq!(
    creators(&xml),
    want(&[
      &["Ann Able", "affiliation=Univ A"],
      &["Bob Baker", "affiliation=Univ A"],
      &["Cy Cole", "affiliation=Univ B"],
      &["Di Dunn", "affiliation=Univ B"],
    ]),
    "{xml}"
  );
}

/// An unmarked line directly under a marked names row is every name's, marks notwithstanding (FIDELITY_CHARTER §4 R1):
/// IEEEtran's `\IEEEauthorblockA{Dept X\\ $^1$Univ A\\ $^2$Univ B}` under `Ann Able$^1$, Bob Baker$^2$` (base: Dept X Bob's
/// alone, the RED catalog repro `ieee_marked_list_unmarked_first_line_last_author_red`).
#[test]
fn ieee_unmarked_first_line_is_every_names() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/sectioning-frontmatter/ieee_marked_list_unmarked_first_line_is_every_names.tex"
  ));
  assert_eq!(
    creators(&xml),
    want(&[
      &["Ann Able", "affiliation=Dept X", "affiliation=1 Univ A"],
      &["Bob Baker", "affiliation=Dept X", "affiliation=2 Univ B"],
    ]),
    "{xml}"
  );
}

/// amsart's `\address` after `\author{Ann Able and Bob Baker}` (ams_support's call declares no `annotate=`): each name's;
/// the e-mail the name it spells (base: the address Bob Baker's alone).
#[test]
fn amsart_joint_author_address_is_each_names() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/sectioning-frontmatter/amsart_joint_author_address_is_each_names.tex"
  ));
  assert_eq!(
    creators(&xml),
    want(&[&["Ann Able", "address=Univ X", "email=able@x.org"], &[
      "Bob Baker",
      "address=Univ X"
    ],]),
    "{xml}"
  );
}

/// An entry whose lines carry marks of their own stays whole on the last name, as before (the fail-safe of row
/// MARKEDBLOBSHARE, `lines_marked`): a superscript mark (`Univ X \\ $^*$Univ Y`, cond-mat0105187, cond-mat0502211) and a
/// hand-printed number leading a line (`(1) Univ X \\ (2) Univ Y`, astro-ph0309439). OMNIJOINTAUTHOR r0 copied each
/// to every name.
#[test]
fn an_entry_with_marks_of_its_own_is_not_shared() {
  let xml = convert_clean(kapproc!("kapproc_joint_author_marked_lines_stay_whole.tex"));
  assert_eq!(creator_elements(&xml), [
    "<creator role=\"author\">\n    <personname>Ann Able</personname>\n  </creator>",
    "<creator before=\"\u{2003}\u{2003}\" role=\"author\">\n    <personname>Bob Baker</personname>\n    <note mark=\"*\" role=\"footnotemark\" xml:id=\"id1\"/>\n  </creator>",
    "<creator before=\"\u{2003}\u{2003}\" role=\"author\">\n    <personname>Cy Cole</personname>\n    <note mark=\"*\" role=\"footnotemark\" xml:id=\"id2\"/>\n    <contact name=\"Affiliation:\u{a0}\" role=\"affiliation\">Univ X<break/><sup xml:id=\"id3\">\u{2217}</sup>Univ Y</contact>\n  </creator>",
  ]);
  let xml = convert_clean(kapproc!(
    "kapproc_joint_author_hand_numbered_lines_stay_whole.tex"
  ));
  assert_eq!(creator_elements(&xml), [
    "<creator role=\"author\">\n    <personname>Ann Able</personname>\n    <note mark=\"1\" role=\"footnotemark\" xml:id=\"id1\"/>\n  </creator>",
    "<creator before=\"\u{2003}\u{2003}\" role=\"author\">\n    <personname>Bob Baker</personname>\n    <note mark=\"2\" role=\"footnotemark\" xml:id=\"id2\"/>\n    <contact name=\"Affiliation:\u{a0}\" role=\"affiliation\">(1) Univ X<break/>(2) Univ Y</contact>\n  </creator>",
  ]);
}

/// No-regression (the brief's control): one `\author` per name, each followed by its own `\affil`, keeps it.
#[test]
fn each_author_keeps_its_own_affiliation() {
  let xml = convert_clean(kapproc!("kapproc_two_authors_own_affil.tex"));
  assert_eq!(
    creators(&xml),
    want(&[&["Ann Able", "affiliation=Univ A"], &[
      "Bob Baker",
      "affiliation=Univ B"
    ]]),
    "{xml}"
  );
}

/// No-regression (the brief's control): marked `\affil`s go by their marks.
#[test]
fn marked_affiliations_keep_their_marks() {
  let xml = convert_clean(kapproc!("kapproc_marked_authors_affil.tex"));
  assert_eq!(creator_elements(&xml), [
    "<creator role=\"author\">\n    <personname>Ann Able</personname>\n    <contact name=\"Affiliation:\u{a0}\" role=\"affiliation\"><sup xml:id=\"id1\">1</sup>Univ X</contact>\n  </creator>",
    "<creator before=\"\u{2003}\u{2003}\" role=\"author\">\n    <personname>Bob Baker</personname>\n    <contact name=\"Affiliation:\u{a0}\" role=\"affiliation\"><sup xml:id=\"id2\">2</sup>Univ Y</contact>\n  </creator>",
  ]);
}

/// No-regression (the brief's control): AASTeX 5's joint `\author` and one `\affil`, shared by its own binding's run
/// (aas_support_sty.rs `annotate=run`).
#[test]
fn aastex_joint_author_shares_its_affiliation() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/aastex5_joint_author_affil_is_each_names.tex"
  ));
  assert_eq!(
    creators(&xml),
    want(&[
      &["Ann Able", "affiliation=Univ X"],
      &["Bob Baker", "affiliation=Univ X"],
      &["Cy Cole", "affiliation=Univ X"],
    ]),
    "{xml}"
  );
}
