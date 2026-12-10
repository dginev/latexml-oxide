//! Red/green guards for batch IFSTUBRUNOFF: an undefined `\ifX` is Perl's `\newif` stub (`\let\ifX\iffalse`) only
//! where the input it stands in closes it; otherwise it is TeX's undefined control sequence, and the rest of its file
//! is kept (`state::stubs_as_conditional`, `gullet::input_closes_conditional`; OD #1269). The single-file cases are
//! rows of `guard_rows::parameter_conditional` (`undefined_if_unclosed_in_the_preamble`, `…_in_the_body`,
//! `…_in_a_cell`, `…_in_a_frontmatter_field`, `undefined_if_name_swallows_the_rest_red`,
//! `undefined_if_closed_in_a_balanced_text`); these need a second file or a class not every TeX Live has.
use latexml::util::test::{convert_with, kpse_has};

use super::perfect_kernel_batch46::{convert_files_with, error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/parameter-conditional/undefined_if_unclosed_in_a_sub_file/",
      $path
    ))
  };
}

/// An undefined `\ifb` in an `\input` file that nothing in that file closes: the lookahead stops at the file's end, as
/// the skip does (tex.web §336), and reads under the catcodes at the stub, so the verbatim's `% \fi` is a comment to
/// it, as to the skip. Before: 2 Errors and 1 Warning, the sub-file's text after `\ifb`, the verbatim and "Sub end."
/// lost; Perl the same (KNOWN_PERL_ERRORS #1422). pdflatex keeps every line.
#[test]
fn an_undefined_if_its_sub_file_leaves_open_is_an_undefined_control_sequence() {
  let (log, xml) = convert_files_with(
    repro!("main.tex"),
    &[("sub.tex", repro!("sub.tex"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(
    log.contains("Error:undefined:\\ifb The token T_CS[\\ifb] is not defined."),
    "{log}"
  );
  let body = xml
    .split_once("<document xmlns=\"http://dlmf.nist.gov/LaTeXML\">")
    .and_then(|(_, rest)| rest.split_once("</document>"))
    .map(|(body, _)| body.split_whitespace().collect::<Vec<_>>().join(" "))
    .unwrap_or_default();
  assert_eq!(
    body,
    "<para xml:id=\"p1\"> <p xml:id=\"p1.1\">Start. Sub start. <ERROR class=\"undefined\" xml:id=\"p1.1.1\">\\ifb</ERROR>Sub \
     rest words.</p> <verbatim font=\"typewriter\" xml:id=\"p1.2\"> a_b % \\fi not a comment </verbatim> <p \
     xml:id=\"p1.3\">Sub end. After the sub file: kept.</p> </para>",
    "{xml}"
  );
}

/// tudscrbook's geometry code run where geometry's `\ifGm@includemp`, `\ifGm@pass`… are undefined (our binding defines
/// only `\ifGm@lset`… `\ifGm@thset`): each name is first met in an `\edef` whose text closes it (tudscrbook.cls:4887
/// `\edef\tud@cdgeometry@hmargin{… \ifGm@includemp includemp=true,\else includemp=false,\fi…}`), so it is the
/// `\iffalse` stub read again there, and no `\else`/`\fi` of it is a stray at any later use. Round 0 made every such
/// name `<ltx:ERROR/>`: 101 Errors and the TooManyErrors Fatal here, 2105.10246 E 17 -> 128. Base: 8
/// stray-`\else`/`\fi` Errors.
#[test]
fn tudscrbook_geometry_names_closed_in_their_edef_text_leave_no_strays() {
  if !kpse_has("tudscrbook.cls") {
    eprintln!(
      "SKIP tudscrbook_geometry_names_closed_in_their_edef_text_leave_no_strays: tudscrbook.cls is not in this TeX Live"
    );
    return;
  }
  let (log, xml) = convert_with(
    "\\documentclass[cdgeometry=no]{tudscrbook}\n\\begin{document}\nHello world.\n\\end{document}\n",
    Some("ar5iv.sty"),
  );
  let strays = log
    .lines()
    .filter(|line| {
      line.starts_with("Error:unexpected:fi ") || line.starts_with("Error:unexpected:\\else ")
    })
    .count();
  assert_eq!(strays, 0, "{log}");
  assert!(!log.lines().any(|line| line.starts_with("Fatal:")), "{log}");
  assert!(
    xml.contains(
      "<p xml:id=\"p1.1\"><text font=\"sansserif\" xml:id=\"p1.1.1\">Hello world.</text></p>"
    ),
    "{xml}"
  );
}
