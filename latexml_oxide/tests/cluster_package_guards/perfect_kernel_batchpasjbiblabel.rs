//! Red/green guards for batch PASJBIBLABEL: a class whose `\@lbibitem` never typesets the `\bibitem`'s label (the PASJ
//! classes) digests it as the entry's data, under the `.bib` field leniency; the kernel's typeset label keeps TeX's
//! errors. Repros under `tools/perfect_kernel/repros/index-bib/`.
use latexml::util::test::{assert_element, convert_files_with, warning_count};

use super::perfect_kernel_batch46::error_count;

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// pasj01.cls:1620-1645 parses the label for the `.aux` and calls `\item[]`: pdflatex 0 errors on `{M{\u}ller}`, an
/// accent whose argument is the `}` (2311.01721). The label stays the entry's tag; the `}` is one Warning naming the
/// entry. Red (MAIN1403): 2 Errors ("Argument of \lxaccentu has an extra }", "Paragraph ended before \lxaccentu was
/// complete"). Repro index-bib/pasj_lbibitem/pasj_bibitem_label_is_data, with the stand-in class beside.
#[test]
fn pasj_bibitem_label_is_data() {
  let (log, xml) = convert_files_with(
    repro!("index-bib/pasj_lbibitem/pasj_bibitem_label_is_data.tex"),
    &[("pasj01.cls", repro!("index-bib/pasj_lbibitem/pasj01.cls"))],
    None,
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 1, "{log}");
  assert!(
    log.contains(
      "Argument of \\lxaccentu has an extra } in a field of bibliography entry 'Endres16'; the } is taken as the argument"
    ),
    "{log}"
  );
  assert_element(
    &xml,
    "bibitem",
    &["key=\"Endres16\""],
    "<bibitem key=\"Endres16\" xml:id=\"bib.bibx1\"><tags><tag>[Endres et\u{a0}al.(2016)Endres, &amp; M\u{2d8}ller]</tag></tags><bibblock> Endres, C.\u{a0}P., 2016, J.</bibblock></bibitem>",
  );
}

/// The kernel's `\@lbibitem` typesets the label (`\item[\@biblabel{#1}\hfill]`, latex.ltx:17746): the same label
/// keeps pdflatex's 2 errors and no Warning. A no-regression row (green on MAIN1403), the false side of the class
/// flag. Repro index-bib/article_bibitem_label_typeset_errs.
#[test]
fn article_bibitem_label_typeset_errs() {
  let (log, _xml) = convert_files_with(
    repro!("index-bib/article_bibitem_label_typeset_errs.tex"),
    &[],
    None,
  );
  assert_eq!(error_count(&log), 2, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert!(
    log.contains("Argument of \\lxaccentu has an extra }"),
    "{log}"
  );
}

/// A `\cite` printed before the entry: its form of the label is typeset (the kernel's `\cite` prints `\b@key`, which
/// the class's `\bibcite{key}{{author}{year}}` holds), so it keeps TeX's errors while the entry's own label stays data:
/// pdflatex 2 errors with the stand-in class, as with the `\cite` after the bibliography. Red (MAIN1403): 4 Errors.
/// Repro index-bib/pasj_lbibitem/pasj_bibitem_label_cited_before.
#[test]
fn pasj_bibitem_label_cited_before_keeps_the_cite_errors() {
  let (log, _xml) = convert_files_with(
    repro!("index-bib/pasj_lbibitem/pasj_bibitem_label_cited_before.tex"),
    &[("pasj01.cls", repro!("index-bib/pasj_lbibitem/pasj01.cls"))],
    None,
  );
  assert_eq!(error_count(&log), 2, "{log}");
  assert_eq!(warning_count(&log), 1, "{log}");
  assert_eq!(
    accent_diagnostics(&log),
    [
      "Warning:malformed:} Argument of \\lxaccentu has an extra } in a field of bibliography entry 'a'; the } is taken as the argument",
      "Error:unexpected:} Argument of \\lxaccentu has an extra }",
      "Error:unexpected:\\par Paragraph ended before \\lxaccentu was complete",
    ],
    "{log}"
  );
}

/// The log's Error and Warning lines about the malformed accent `{M{\u}ller}`, in order.
fn accent_diagnostics(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter(|line| {
      (line.starts_with("Error:") || line.starts_with("Warning:")) && line.contains("\\lxaccentu")
    })
    .collect()
}

/// A label whose data leaves a group open (`\begingroup`, never run by TeX): the leniency still ends with the label, so
/// the body's `{M{\u}ller}` keeps pdflatex's 2 errors. Red (RC2T3H): the binding stayed in the frame under the open
/// group, the body's accent one Warning naming entry 'a' (7 Errors, 2 Warnings). The label's own 6 Errors are its
/// `\begingroup` digested (row PASJLABELGDEF). Repro index-bib/pasj_lbibitem/pasj_bibitem_label_open_group_ends_data.
#[test]
fn pasj_bibitem_label_open_group_ends_data() {
  let (log, _xml) = convert_files_with(
    repro!("index-bib/pasj_lbibitem/pasj_bibitem_label_open_group_ends_data.tex"),
    &[("pasj01.cls", repro!("index-bib/pasj_lbibitem/pasj01.cls"))],
    None,
  );
  assert_eq!(error_count(&log), 8, "{log}");
  assert_eq!(warning_count(&log), 1, "{log}");
  assert_eq!(
    accent_diagnostics(&log),
    [
      "Error:unexpected:} Argument of \\lxaccentu has an extra }",
      "Error:unexpected:\\par Paragraph ended before \\lxaccentu was complete",
    ],
    "{log}"
  );
}

/// Labels that open and close groups, then a malformed accent in a third label and in the body: each later label is
/// its own entry's data (the binding taken back under the frames the first label left open), the body is text. Red
/// (RC2T3H): the body's accent a Warning naming entry 'a', and an Error from the binding's own group. Distinct from
/// the single-entry guard: the binding is restored at the right depth entry after entry. Repro
/// index-bib/pasj_lbibitem/pasj_bibitem_labels_open_and_close_groups.
#[test]
fn pasj_bibitem_labels_open_and_close_groups() {
  let (log, _xml) = convert_files_with(
    repro!("index-bib/pasj_lbibitem/pasj_bibitem_labels_open_and_close_groups.tex"),
    &[("pasj01.cls", repro!("index-bib/pasj_lbibitem/pasj01.cls"))],
    None,
  );
  assert_eq!(error_count(&log), 9, "{log}");
  assert_eq!(warning_count(&log), 2, "{log}");
  assert_eq!(
    accent_diagnostics(&log),
    [
      "Warning:malformed:} Argument of \\lxaccentu has an extra } in a field of bibliography entry 'c'; the } is taken as the argument",
      "Error:unexpected:} Argument of \\lxaccentu has an extra }",
      "Error:unexpected:\\par Paragraph ended before \\lxaccentu was complete",
    ],
    "{log}"
  );
  assert!(!log.contains("\\lx@bibitem Attempt"), "{log}");
}

/// hyperref.sty:7439-7473 replaces the class's `\@lbibitem` at load (`\NAT@parse`, `\hyper@nopatch@bib` undefined) by
/// one that typesets `\@BIBLABEL{#1}`: the label is text again, with pdflatex's 2 errors at the `\bibitem`. Red
/// (RC2T3H): 0 Errors, 1 Warning. Repro index-bib/pasj_lbibitem/pasj_hyperref_bibitem_label_typeset.
#[test]
fn pasj_hyperref_bibitem_label_typeset() {
  let (log, _xml) = convert_files_with(
    repro!("index-bib/pasj_lbibitem/pasj_hyperref_bibitem_label_typeset.tex"),
    &[("pasj01.cls", repro!("index-bib/pasj_lbibitem/pasj01.cls"))],
    None,
  );
  assert_eq!(error_count(&log), 2, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(
    accent_diagnostics(&log),
    [
      "Error:unexpected:} Argument of \\lxaccentu has an extra }",
      "Error:unexpected:\\par Paragraph ended before \\lxaccentu was complete",
    ],
    "{log}"
  );
}
