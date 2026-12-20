//! Guards for batch P21c (Option C step P2-1c, OD #993): aa's `\author` hands its whole name list to the reading in one
//! `\lx@add@author@split` call, where it split it by spelling first (`\lx@splitting`): the contact after an earlier
//! name's `\inst` keeps its own call beside a later `{CJK*}` name. No-regression pins since CJKBOX: `{CJK*}` makes no
//! paragraph, so these rows no longer reach `events/mod.rs` `paragraph_is_no_group`'s no-group branch. The repros
//! compile clean with pdflatex (TL 2025, 2608.21138's aa.cls); the guard asserts every creator's name and contacts, in
//! order, the contact's whole element, and the exact Error and Warning counts.

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::creators,
};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/class-bindings/author_one_block/",
      $name,
      ".tex"
    ))
  };
}

/// No-regression pin: a contact after a name's `\inst`, in a block with a later `{CJK*}` name, keeps its own call
/// (2608.21138: `\corrauth` kept `name="Corresponding author: "`). Three rows: `\corrauth` (the emitter's call path),
/// aa_support's `\email` (its e-mail branch, the address's typewriter font) and the other order, the `{CJK*}` name first.
#[test]
fn a_contact_keeps_its_call_beside_a_cjk_name() {
  let rows = |rows: &[&[&str]]| -> Vec<Vec<String>> {
    rows
      .iter()
      .map(|row| row.iter().map(ToString::to_string).collect())
      .collect()
  };
  let cases = [
    (
      "corrauth before",
      repro!("aa_corrauth_beside_a_cjk_name_in_one_block"),
      rows(&[
        &[
          "Ann M. Able",
          "corresponding=ann@x.edu",
          "affiliation=University of X",
        ],
        &[
          "Bob Baker(贾彬)",
          "affiliation=University of X",
          "affiliation=University of Y",
        ],
        &["Cid Cole", "affiliation=University of Y"],
      ]),
      r#"<contact name="Corresponding author: " role="corresponding">ann@x.edu</contact>"#,
    ),
    (
      "email before",
      repro!("aa_email_beside_a_cjk_name_in_one_block"),
      rows(&[
        &[
          "Ann M. Able",
          "email=ann@x.edu",
          "affiliation=University of X",
        ],
        &[
          "Bob Baker(贾彬)",
          "affiliation=University of X",
          "affiliation=University of Y",
        ],
        &["Cid Cole", "affiliation=University of Y"],
      ]),
      r#"<contact name="Email: " role="email"><text font="typewriter" xml:id="id1">ann@x.edu</text></contact>"#,
    ),
    (
      "corrauth after",
      repro!("aa_corrauth_after_a_cjk_name_in_one_block"),
      rows(&[
        &["Ann M. Able", "affiliation=University of X"],
        &[
          "Bob Baker(贾彬)",
          "affiliation=University of X",
          "affiliation=University of Y",
        ],
        &[
          "Cid Cole",
          "corresponding=cid@y.edu",
          "affiliation=University of Y",
        ],
      ]),
      r#"<contact name="Corresponding author: " role="corresponding">cid@y.edu</contact>"#,
    ),
  ];
  for (name, tex, expected, contact) in cases {
    let (log, xml) = latexml::util::test::convert_files_with(tex, &[], Some("ar5iv.sty"));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}: {log}"
    );
    assert_eq!(creators(&xml), expected, "{name}: {xml}");
    assert_eq!(xml.matches(contact).count(), 1, "{name}: {xml}");
  }
}
