//! EBTITLESEC: titlesec's `\ttlf@<sec>` record, `\ttlh@<shape>{format}{label}{sep}{before}{after}`
//! (titlesec.sty:713-723), kept as titlesec.sty keeps it: at its load for `\section`…`\subparagraph` (`\ttl@extract`,
//! :1541-1635), by each `\titleformat`, and by `\titleformat*` replacing the format alone (`\ttl@format@si`, :672-683).
//! Witnesses 2605.12333, 2606.11041 read the format back with `\@secondofsix` (2 errors each where it was `\relax`).
use super::perfect_kernel_batch46::{convert, error_count, warning_count};

/// The document's `<title>` and `<p>` elements, whole and in order.
fn titles_and_paragraphs(xml: &str) -> Vec<String> {
  xml
    .lines()
    .map(str::trim)
    .filter(|line| line.starts_with("<title") || line.starts_with("<p>"))
    .map(str::to_string)
    .collect()
}

/// The witnesses' read: the load-time record's format, taken with `\@secondofsix` and handed back to `\titleformat*`
/// with `\MakeUppercase` (pdflatex 0 errors, "1 INTRO" and the run-in "INTRO"; `\quad` is U+2003). The kernel's `\section` carries no
/// style, so the record's format is empty here where pdflatex's is article.cls's `\normalfont\Large\bfseries`.
#[test]
fn titlesec_record_is_read_as_data() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/sectioning-frontmatter/titlesec_record_read_as_data_red.tex"
  );
  let (stderr, xml) = convert(tex, false);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_eq!(
    titles_and_paragraphs(&xml),
    [
      "<title>1\u{2003}INTRO</title>",
      "<p>Text.</p>",
      r#"<title class="ltx_runin">INTRO</title>"#,
      "<p>Run.</p>",
    ],
    "{xml}"
  );
}

/// The record compared with `\ifx` against titlesec's own (pdflatex: every row "y"): the load-time record of an
/// `\@startsection` definition before titlesec's load (run-in), `\titleformat*` on a load-time record, a full `[block]`
/// format with its after-code, two `\titleformat*` after it, the `numberless` key's `\ttlf@<sec>/*`; then under
/// `explicit` (the record takes `#1`) a class's own call (its style, run-in for its negative after-skip) and a full
/// format naming `#1`.
#[test]
fn titlesec_record_is_kept_as_titlesec_keeps_it() {
  for (tex, rows) in [
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/sectioning-frontmatter/titlesec_record_as_titlesec_keeps_it_red.tex"
      ),
      "yyyyy",
    ),
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/sectioning-frontmatter/titlesec_record_explicit_and_class_call_red.tex"
      ),
      "yy",
    ),
  ] {
    let (stderr, xml) = convert(tex, false);
    assert_eq!(error_count(&stderr), 0, "{stderr}");
    assert_eq!(warning_count(&stderr), 0, "{stderr}");
    assert_eq!(
      titles_and_paragraphs(&xml),
      [format!("<p>{rows}</p>")],
      "{xml}"
    );
  }
}
