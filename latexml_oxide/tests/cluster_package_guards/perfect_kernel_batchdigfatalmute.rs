//! Guards for batch DIGFATALMUTE: after any Fatal, later Errors are ignored as Perl ignores them (`Fatal` sets
//! `$LaTeXML::IGNORE_ERRORS = 1`, Common/Error.pm:315; `Error` returns at :362), not only after a resource Fatal.
use super::perfect_kernel_batch46::convert;

/// A `Stomach:Recursion` Fatal (an amsthm head that recurses into its own theorem, 1702.08816) was followed by 97
/// group-closer Errors from the unwinding; Perl prints none. An Error before the Fatal still prints and counts. The
/// salvaged text before the remark stays.
#[test]
fn any_fatal_mutes_the_errors_after_it() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/loader/fatal_mutes_later_errors.tex");
  let before = tex.replace("Before the remark.", "Before \\undefinedbefore the remark.");
  let rows = [
    (
      "after only",
      tex.to_string(),
      0,
      "<p>Before the remark.</p>",
    ),
    (
      "one before",
      before,
      1,
      r#"<p>Before <ERROR class="undefined">\undefinedbefore</ERROR>the remark.</p>"#,
    ),
  ];
  for (name, tex, want_errors, para) in rows {
    let (log, xml) = convert(&tex, false);
    let fatals: Vec<&str> = log.lines().filter(|l| l.starts_with("Fatal:")).collect();
    let errors: Vec<&str> = log.lines().filter(|l| l.starts_with("Error:")).collect();
    assert!(
      fatals.len() == 1
        && fatals[0].starts_with("Fatal:Stomach:Recursion")
        && errors.len() == want_errors
        && errors
          .iter()
          .all(|e| e.starts_with("Error:undefined:\\undefinedbefore"))
        && xml.contains(para),
      "{name}: fatals {fatals:#?}, errors {errors:#?} (want {want_errors}), want {para}\n{xml}"
    );
  }
}

/// An Error a hold deferred before the Fatal (an `\autoref` name's, a glossary description's) replays after the build,
/// so after the Fatal: it still prints and counts, with its undefined-macro tally, as TeX raises it before the Fatal.
/// The mute drops only the closers after it.
#[test]
fn a_deferred_error_raised_before_the_fatal_still_reports() {
  let rows = [
    (
      "autoref name",
      include_str!("../../../tools/perfect_kernel/repros/loader/deferred_error_before_fatal.tex"),
      "\\undefinedname",
    ),
    (
      "glossary description",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/deferred_glossary_error_before_fatal.tex"
      ),
      "\\undefinedglo",
    ),
  ];
  for (name, tex, macro_name) in rows {
    let (log, _, status, _) = super::perfect_kernel_batch46::convert_with_status(tex, None);
    let fatals: Vec<&str> = log.lines().filter(|l| l.starts_with("Fatal:")).collect();
    let errors: Vec<&str> = log.lines().filter(|l| l.starts_with("Error:")).collect();
    let undefined = format!("Error:undefined:{macro_name} ");
    assert!(
      fatals.len() == 1
        && fatals[0].starts_with("Fatal:Stomach:Recursion")
        && errors.len() == 1
        && errors[0].starts_with(&undefined)
        && status == format!("1 error; 1 fatal error; 1 undefined macro[{macro_name}]"),
      "{name}: fatals {fatals:#?}, errors {errors:#?}, status {status:?}"
    );
  }
}
