//! Red/green rows for batch IFACCONF: ifacconf.cls is read raw and its author block (esl.dtx's, as elsart.cls's) goes to
//! the frontmatter, each address to the authors who name its label (1611.06249, 2004.03970). Base (MAIN1442):
//! creators with no contact, the addresses paragraphs of the body, the notes loose `footnotetext`s.
use super::{
  perfect_kernel_batch46::{convert_files_with, convert_with, error_count, warning_count},
  perfect_kernel_batch84b::{creators, text},
};

/// The stand-in for the class, with esl.dtx's `\author`, `\address` and `\thanks`.
const CLASS: &str =
  include_str!("../../../tools/perfect_kernel/repros/class-bindings/ifacconf/ifacconf.cls");

/// The converted frontmatter `body` under `class`, the paper's copy (none: `""`): its (Error, Warning) counts and XML.
fn convert(class: &str, body: &str) -> ((usize, usize), String) {
  let tex = format!(
    "\\documentclass{{ifacconf}}\n\\begin{{document}}\n\\begin{{frontmatter}}\n{body}\n\\end{{frontmatter}}\nBody text.\n\\end{{document}}\n"
  );
  let (log, xml) = if class.is_empty() {
    convert_with(&tex, Some("ar5iv.sty"))
  } else {
    convert_files_with(&tex, &[("ifacconf.cls", class)], Some("ar5iv.sty"))
  };
  ((error_count(&log), warning_count(&log)), xml)
}

/// The text after the last creator: the notes and the body.
fn after_creators(xml: &str) -> String {
  text(
    xml
      .rsplit_once("</creator>")
      .expect("a creator")
      .1
      .trim_end(),
  )
}

/// One row: what it shows, the frontmatter, the title's text, every creator, and all the text after the creators.
type Row = (
  &'static str,
  &'static str,
  &'static str,
  &'static [&'static [&'static str]],
  &'static str,
);

const ROWS: &[Row] = &[
  (
    "unlabelled: one author and address",
    r"\title{Tee}\author{Ann Able}\address{Alphauniv}",
    "Tee",
    &[&["Ann Able", "address=Alphauniv"]],
    "Body text.",
  ),
  // (ifacconf.cls:1204-1208: no mark, one line under the list; 1507.07751)
  (
    "unlabelled: one address under two authors",
    r"\title{Tee}\author{Ann Able}\author{Bob Baker}\address{Alphauniv}",
    "Tee",
    &[&["Ann Able", "address=Alphauniv"], &[
      "Bob Baker",
      "address=Alphauniv",
    ]],
    "Body text.",
  ),
  // (:1209-1213 `\address*` before the labelled ones, 2409.02408; an unlabelled one after them, 1804.02261)
  (
    "a starred and an unlabelled address among labelled ones are every author's",
    r"\title{Tee}\author[a]{Ann Able}\author[b]{Bob Baker}
\address*{School}\address[a]{Dept One}\address[b]{Dept Two}\address{Gammaville}",
    "Tee",
    &[
      &[
        "Ann Able",
        "address=School",
        "address=Dept One",
        "address=Gammaville",
      ],
      &[
        "Bob Baker",
        "address=School",
        "address=Dept Two",
        "address=Gammaville",
      ],
    ],
    "Body text.",
  ),
  // (:960-974: a note is the title's or the author's whose `\thanksref` or `\author[key]` names it, else the document's:
  // 1105.3267, 1912.06724, 2512.01876, 1703.09124)
  (
    "thanks: the title's, an author's by reference and by key, the document's",
    r"\title{Tee\thanksref{t}}\thanks[t]{Grantia}\thanks[loose]{Confer}
\author[a]{Ann Able\thanksref{n}}\author[a,k]{Bob Baker}\thanks[n]{On leave}\thanks[k]{Equal}\address[a]{Alphauniv}",
    "Tee Grantia",
    &[&["Ann Able", "thanks=On leave", "address=Alphauniv"], &[
      "Bob Baker",
      "thanks=Equal",
      "address=Alphauniv",
    ]],
    "Confer Body text.",
  ),
  // (2504.07309: the class prints it in its place, with its own mark, the second)
  (
    "a label no author names stays where the class prints it",
    r"\title{Tee}\author[a]{Ann Able}\author[c]{Bob Baker}
\address[a]{Alphauniv}\address[b]{Betauniv}\address[c]{Gammauniv}",
    "Tee",
    &[&["Ann Able", "address=Alphauniv"], &[
      "Bob Baker",
      "address=Gammauniv",
    ]],
    // (the second † is the number of the class's `\refstepcounter`, on the label's anchor, which no page prints)
    "† Betauniv † Body text.",
  ),
  (
    "an address before its authors",
    r"\title{Tee}\address[a]{Alphauniv}\author[a]{Ann Able}\author{Bob Baker}",
    "Tee",
    &[&["Ann Able", "address=Alphauniv"], &["Bob Baker"]],
    "Body text.",
  ),
];

/// Every row's title, creators with their contacts in order, and the rest of the page's text.
#[test]
fn ifacconf_author_block_is_the_frontmatter() {
  for (what, body, title, authors, rest) in ROWS {
    let (counts, xml) = convert(CLASS, body);
    assert_eq!(counts, (0, 0), "{what}: {xml}");
    let at = xml.find("<title>").expect("a title");
    let end = xml.find("</title>").expect("a closed title");
    assert_eq!(text(&xml[at..end]), *title, "{what}");
    assert_eq!(creators(&xml), *authors, "{what}: {xml}");
    assert_eq!(after_creators(&xml), *rest, "{what}: {xml}");
  }
}

const LABELS: &str = r"\title{Tee}\author[First]{Ann Able}\author[First,Second]{Bob Baker}\author[Second]{Cyr Cole}
\address[First]{Alphauniv}\address[Second]{Betauniv}";

/// The IFAC template's labels, an address of two lines with its e-mail.
#[test]
fn ifacconf_address_goes_to_the_authors_of_its_label() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/class-bindings/ifacconf/ifacconf_address_goes_to_the_authors_of_its_label.tex"
    ),
    &[("ifacconf.cls", CLASS)],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(creators(&xml), [
    vec![
      "Ann Able",
      "address=Alphauniv, Town 1",
      "email=ann@alpha.edu"
    ],
    vec![
      "Bob Baker",
      "address=Alphauniv, Town 1",
      "address=Betauniv City"
    ],
    vec!["Cyr Cole", "address=Betauniv City"],
  ]);
  assert_eq!(after_creators(&xml), "Body text.", "{xml}");
}

/// A copy whose `\address` is not esl.dtx's keeps its own (a no-regression guard: the raw read's output, each label on an anchor
/// with its step's mark).
#[test]
fn ifacconf_copy_with_another_address_stays_raw() {
  let copy = CLASS.replace(r"\proc@elem{address}{#2}%", r"\proc@elem{address}{At #2}%");
  assert_ne!(copy, CLASS);
  let (counts, xml) = convert(&copy, LABELS);
  assert_eq!(counts, (0, 0), "{xml}");
  assert_eq!(creators(&xml), [["Ann Able"], ["Bob Baker"], ["Cyr Cole"]]);
  assert_eq!(
    after_creators(&xml),
    "∗ At Alphauniv * † At Betauniv † Body text.",
    "{xml}"
  );
}

/// `\ead` and `\corauth` are elsart.cls's, not this class's: undefined, as in TeX.
#[test]
fn ifacconf_has_no_elsart_correspondence() {
  let ((errors, _), xml) = convert(
    CLASS,
    r"\title{Tee}\author[a]{Ann Able}\ead{ann@a.org}\corauth[c]{Contact}\address[a]{Alphauniv}",
  );
  assert_eq!(errors, 2, "{xml}");
}

/// A paper lacking the class (OmniBus stands in, with its Warning) links the labels too; on the base every address was the
/// last author's.
#[test]
fn ifacconf_missing_from_the_source_links_the_labels() {
  let (counts, xml) = convert("", LABELS);
  assert_eq!(counts, (0, 1), "{xml}");
  assert_eq!(creators(&xml), [
    vec!["Ann Able", "address=Alphauniv"],
    vec!["Bob Baker", "address=Alphauniv", "address=Betauniv"],
    vec!["Cyr Cole", "address=Betauniv"],
  ]);
  assert_eq!(after_creators(&xml), "Body text.", "{xml}");
}
