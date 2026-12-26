//! EBAMSNAME: a heading or a running head reads no argument where the class reads none — amsart's `\shorttitle` is
//! the text its `\title` stores (amsart.cls:457-459, KNOWN_PERL_ERRORS #1492), and a name macro a class made a field
//! setter (cimart.cls:133-143) is not read as the heading's name (`binding::content::name_reads_arguments`).

use latexml::util::test::{convert_files_with, convert_with, error_count, warning_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/",
      $name
    ))
  };
}

/// Every `<tag>` element of `xml` as its attributes (name=value, in order, `xml:id` dropped) and its text, whitespace
/// collapsed.
fn elements(xml: &str, tag: &str) -> Vec<(Vec<String>, String)> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name(tag))
    .map(|n| {
      let attrs = n
        .attributes()
        .filter(|a| a.name() != "id")
        .map(|a| format!("{}={}", a.name(), a.value()))
        .collect();
      let text = n
        .descendants()
        .filter(|d| d.is_text())
        .filter_map(|d| d.text())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
      (attrs, text)
    })
    .collect()
}

/// M1 (2605.00173, 2605.00190): `\markboth{\shorttitle}{\shorttitle}` after `\title[Short]{…}` expands the stored
/// short title (Perl's setter read the `}` after it, 6 errors); amsproc's `\@dblarg`'d `\title` stores the title when
/// no short one is given and nothing for `[]` (pdflatex "Short: Sh. Long: [Other Title]. Empty: [].").
#[test]
fn ams_shorttitle_is_the_stored_text() {
  let (log, xml) = convert_with(
    repro!("ams_shorttitle_is_stored_text_in_markboth.tex"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(elements(&xml, "toctitle"), [(vec![], "Short".to_string())]);
  assert_eq!(elements(&xml, "title"), [(
    vec![],
    "Long Title".to_string()
  )]);

  let (log, xml) = convert_with(
    repro!("ams_shorttitle_read_back_after_title.tex"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(elements(&xml, "p"), [(
    vec![],
    "Short: Sh. Long: [Other Title]. Empty: [].".to_string()
  )]);
}

/// M6 (2606.20584): a class's `\abstractname` field setter (cimart.cls:133-143, :185) is not read by the kernel's
/// abstract heading (`\lx@abstract@name`): the abstract keeps its text under the kernel's name (base: 2 errors, the
/// setter reading the `}` after it, no name).
#[test]
fn abstract_name_setter_is_not_read() {
  let (log, xml) = convert_files_with(
    repro!("name_setter/cimini_abstract_name_setter.tex"),
    &[("cimini.cls", repro!("name_setter/cimini.cls"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(elements(&xml, "abstract"), [(
    vec!["inlist=toc".to_string(), "name=Abstract".to_string()],
    "Our abstract.".to_string()
  )]);
}

/// M6 (2606.20584): a cimart copy, routed to OmniBus, makes `\acknowledgmentsname` a field setter (cimart.cls:194);
/// OmniBus's `\acknowledgments` heading (`binding::content::digest_in_group`) reads no name from it (base: 6 errors,
/// the heading named "\par").
#[test]
fn acknowledgments_name_setter_is_not_read() {
  let (log, xml) = convert_files_with(
    repro!("name_setter/cimart_acknowledgments_name_setter.tex"),
    &[("cimart.cls", repro!("name_setter/cimart.cls"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  // Pinned wrong (row ACKBODYABSORB): pdflatex sets "Body." as body text after the acknowledgements, not inside them.
  assert_eq!(elements(&xml, "acknowledgements"), [(
    vec![
      "label=Acknowledgments".to_string(),
      "role=group".to_string(),
      "inlist=toc".to_string()
    ],
    "We thank X. Body.".to_string()
  )]);
  assert_eq!(elements(&xml, "abstract"), [(
    vec!["inlist=toc".to_string(), "name=Abstract".to_string()],
    "Our abstract.".to_string()
  )]);
}

/// Review B1: a name whose arguments are all optional is read, as before (`name_reads_arguments`): pdflatex
/// "Abstrakt" and "Lit" (r1 took both for setters: name="Abstract", title "Bibliography").
#[test]
fn optional_only_name_is_read() {
  let (log, xml) = convert_with(
    repro!("name_setter/optional_only_name_is_read.tex"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(elements(&xml, "abstract"), [(
    vec!["inlist=toc".to_string(), "name=Abstrakt".to_string()],
    "Our abstract.".to_string()
  )]);
  assert_eq!(elements(&xml, "title"), [(vec![], "Lit".to_string())]);
}

/// Review B1: a delimited first argument (`\def\abstractname#1.`) is read, and errs where TeX errs (pdflatex 2 errors,
/// "Argument of \abstractname has an extra }"); r1 took it for a setter, silently.
#[test]
fn delimited_name_is_read() {
  let (log, xml) = convert_with(
    repro!("name_setter/delimited_name_is_read.tex"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert_eq!(elements(&xml, "abstract"), [(
    vec!["inlist=toc".to_string()],
    "Our abstract.".to_string()
  )]);
}
