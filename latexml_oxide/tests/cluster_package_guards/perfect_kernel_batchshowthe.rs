//! SHOWTHE (row SHOWTHE): `\showthe` reads its operand as `\the` does (tex.web §465 `the_toks`, §1297), shows
//! "> value." in the log, or into an open `\showstream` (pdfTeX 1.40.24), and typesets nothing.
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Two paths, one row each: the log (a count, a dimen and a `\fontdimen` operand, whose tails the one-token reader
/// typeset) and an open `\showstream` read back (a token register, an `\numexpr`, a glue register), then -1 back to
/// the log. Exact counts, the log lines, then the whole elements.
#[test]
fn batchshowthe_showthe_reads_as_the_and_typesets_nothing() {
  type Row<'a> = (
    &'a str,
    &'a str,
    &'a [&'a str],
    &'a [&'a str],
    &'a [(&'a str, &'a str, &'a str)],
  );
  const ROWS: &[Row] = &[
    // red on MAIN1239base: 1 error, "x0 y0 z2", the "w" lost
    (
      "showthe_shows_without_typesetting",
      include_str!(
        "../../../tools/perfect_kernel/repros/macro-state/showthe_shows_without_typesetting.tex"
      ),
      &["> 1.", "> 24.88pt."],
      &[],
      &[("p", "xml:id=\"p1.1\"", "<p xml:id=\"p1.1\">xyzw</p>")],
    ),
    // red on MAIN1239base: "x0 y0 z1+2w0 v0 u", the stream empty (`<verbatim xml:id="p2.1"/>`)
    (
      "showthe_writes_to_an_open_showstream",
      include_str!(
        "../../../tools/perfect_kernel/repros/macro-state/showthe_writes_to_an_open_showstream.tex"
      ),
      &["> 24.88pt."],
      &["> 1.", "> 3."],
      &[
        ("p", "xml:id=\"p1.1\"", "<p xml:id=\"p1.1\">xyzwvu</p>"),
        (
          "verbatim",
          "xml:id=\"p2.1\"",
          "<verbatim font=\"typewriter\" xml:id=\"p2.1\">&gt; 1\n\n&gt; \\foo bar ##\n\n&gt; 3\n\n&gt; 1.0pt \
           plus 2.0fil minus 3.0pt\n</verbatim>",
        ),
      ],
    ),
  ];
  for (name, tex, log_lines, not_log_lines, elements) in ROWS {
    let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
    assert_eq!(error_count(&log), 0, "{name}: errors\n{log}");
    assert_eq!(warning_count(&log), 0, "{name}: warnings\n{log}");
    for line in *log_lines {
      assert!(
        log.lines().any(|l| l == *line),
        "{name}: no log line {line:?}\n{log}"
      );
    }
    for line in *not_log_lines {
      assert!(
        !log.lines().any(|l| l == *line),
        "{name}: log line {line:?}\n{log}"
      );
    }
    for (tag, attrs, element) in *elements {
      assert_element(&xml, tag, &[attrs], element);
    }
  }
}
