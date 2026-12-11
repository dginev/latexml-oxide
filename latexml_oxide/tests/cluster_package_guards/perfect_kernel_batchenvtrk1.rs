//! Guards for ENVTRK1: a url.sty command (`\url`, `\path`, `\Url`, a `\DeclareUrlCommand`'d one) with a non-brace
//! delimiter ends at that delimiter as read, its catcode kept, `{`/`}` url text (url.sty:88-89 `\Url@y`,
//! `\def\@tempa##1#1`), so `\url https://….html` ends at the next LETTER `h` (2409.10828, 1503.07894); one whose
//! delimiter never comes again before its file ends errs and reads nothing, the rest of the file read as the document's
//! (OXIDIZED_DESIGN_DIVERGENCES #1287; 2103.11008's `.bbl` `\doi`). Repros under
//! `tools/perfect_kernel/repros/package-bindings/`.
use latexml::util::test::{convert_bytes_files_then, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $path
    ))
  };
}

/// The `Error:` lines of `log`, in order.
fn errors(log: &str) -> Vec<&str> { log.lines().filter(|l| l.starts_with("Error:")).collect() }

/// Every `<p …>…</p>` of `xml`, in order.
fn paragraphs(xml: &str) -> Vec<&str> {
  xml
    .match_indices("<p ")
    .map(|(i, _)| &xml[i..i + xml[i..].find("</p>").expect("a closed <p>") + 4])
    .collect()
}

/// `\url https://www.fireeye.com/rpt-report.html (2015) B.` (2409.10828's `.bbl` shape): the delimiter `h` is a
/// letter, and the url ends at the next `h`, "ttps://…/rpt-report.", then "tml (2015) B.", as pdflatex prints it. The
/// base turned `h` OTHER, never met it, and read the rest of the file as text (`\end{document}` as "“enddocument").
#[test]
fn url_letter_delimiter_ends_at_the_next_letter() {
  let (log, xml) = convert_files_with(
    repro!("url_letter_delimiter_ends_at_the_next_letter.tex"),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraphs(&xml),
    [
      r#"<p xml:id="p1.1">A <ref class="ltx_nolink ltx_url" font="typewriter" href="ttps://www.fireeye.com/rpt-report.">ttps://www.fireeye.com/rpt-report.</ref>tml (2015) B.</p>"#,
      r#"<p xml:id="p2.1">Second paragraph kept.</p>"#,
    ],
    "{xml}"
  );
}

/// `{\url www.x.org/a.pdf}` (1503.07894's bibliography shape): the second `w` ends an empty url, the rest of the
/// group is text and the group's `}` closes it. Distinct from the guard above: the url ends at once, inside a group
/// whose close must stay a close (the base left "ww.x.org/a.pdf" and read the rest of the file as text).
#[test]
fn url_letter_delimiter_in_a_group() {
  let (log, xml) = convert_files_with(
    repro!("url_letter_delimiter_in_a_group.tex"),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraphs(&xml),
    [
      r#"<p xml:id="p1.1">Available from <ref class="ltx_nolink ltx_url"/>w.x.org/a.pdf. After the group.</p>"#,
      r#"<p xml:id="p2.1">Second paragraph kept.</p>"#,
    ],
    "{xml}"
  );
}

/// Every url.sty command reading a non-brace delimiter: `\url|a b|`, `\url qa{b}cq` (a letter, braces between are
/// url text, url.sty:88 `\catcode`{11`), `\url!p{q}r!`, `\path Xq/rX`, and a `\DeclareUrlCommand`'d `\email qx@yq`
/// (pdflatex "A ab, a{b}c, p{q}r, q/r and x@y B."), then `\url|c` closed on the next line (past the current line the
/// dry run over the input finds it) and a `|` read from a macro's expansion ("C cd and ef D."). Distinct: the letter
/// delimiter on each command built on `\lx@url@url`, beside the symbol delimiters it must leave as they were.
#[test]
fn url_commands_read_any_delimiter_as_read() {
  let (log, xml) = convert_files_with(
    repro!("url_commands_read_any_delimiter_as_read.tex"),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraphs(&xml),
    [concat!(
      r#"<p xml:id="p1.1">A <ref class="ltx_nolink ltx_url" font="typewriter" href="ab">ab</ref>, "#,
      r#"<ref class="ltx_nolink ltx_url" font="typewriter" href="a{b}c">a{b}c</ref>, "#,
      r#"<ref class="ltx_nolink ltx_url" font="typewriter" href="p{q}r">p{q}r</ref>, "#,
      r#"<ref class="ltx_nolink ltx_path" font="typewriter" href="q/r">q/r</ref> and "#,
      r#"<ref class="ltx_nolink ltx_email" href="x@y">x@y</ref> B."#,
      "\nC ",
      r#"<ref class="ltx_nolink ltx_url" font="typewriter" href="cd">cd</ref> and "#,
      r#"<ref class="ltx_nolink ltx_url" font="typewriter" href="ef">ef</ref> D.</p>"#
    )],
    "{xml}"
  );
}

/// `\url|abc def B.` whose `|` never comes again: TeX's "File ended while scanning use of \@tempa" consumes the rest
/// of the file (pdflatex's emergency stop); here one Error naming what stopped the search, nothing read, the `|` used
/// up as `\Url@y` uses it, and the text after it is the paragraph's (OD #1287). The same in an `\input` file, whose end
/// bounds the search as it bounds TeX's scan: the main file's text after `\input` stays. The base: 0 Errors, the rest
/// of the file as text in both. In an argument, `\fbox{\url|abc} B. Later \url|x| C.`: the argument's `}` ends the
/// search, TeX's "Argument of \@tempa has an extra }" (tex.web §395), so the later `|` is not taken; the box closes
/// and the later url is whole. The base read across the `}` to the later `|`: the url "abc\lx@empty}B.Later\url",
/// 2 Errors. The search's dry run decodes the input again, quietly: a line not valid UTF-8 after the url is logged
/// once.
#[test]
fn url_delimiter_never_closed_errs_and_keeps_the_text() {
  let missing = r"Error:expected:| File ended while scanning use of \url: no closing '|'";
  let (log, xml) = convert_files_with(
    repro!("url_delimiter_never_closed_errs_and_keeps_the_text.tex"),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(errors(&log), [missing], "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(
    paragraphs(&xml),
    [
      r#"<p xml:id="p1.1">A abc def B.</p>"#,
      r#"<p xml:id="p2.1">Second paragraph kept.</p>"#,
    ],
    "{xml}"
  );

  let (log, xml) = convert_files_with(
    "\\documentclass{article}\\usepackage{url}\\begin{document}\nBefore. \\input{part}\nMain text kept after \
     the input.\n\\end{document}\n",
    &[(
      "part.tex",
      "First \\url|abc in the included file.\n\nMore included text.\n",
    )],
    Some("ar5iv.sty"),
  );
  assert_eq!(errors(&log), [missing], "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(
    paragraphs(&xml),
    [
      r#"<p xml:id="p1.1">Before. First abc in the included file.</p>"#,
      "<p xml:id=\"p2.1\">More included text.\n\nMain text kept after the input.</p>",
    ],
    "{xml}"
  );

  let (log, xml) = convert_files_with(
    "\\documentclass{article}\\usepackage{url}\\begin{document}\nA \\fbox{\\url|abc} B. Later \\url|x| C.\n\n\
     Second paragraph kept.\n\\end{document}\n",
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(
    errors(&log),
    [r"Error:expected:| Argument of \url has an extra }: no closing '|' before it"],
    "{log}"
  );
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(
    paragraphs(&xml),
    [
      concat!(
        r##"<p xml:id="p1.1">A <text cssstyle="padding:3.0pt" framecolor="#000000" framed="rectangle" "##,
        r#"xml:id="p1.1.1">abc</text> B. Later "#,
        r#"<ref class="ltx_nolink ltx_url" font="typewriter" href="x">x</ref> C.</p>"#
      ),
      r#"<p xml:id="p2.1">Second paragraph kept.</p>"#,
    ],
    "{xml}"
  );

  let (log, _, ()) = convert_bytes_files_then(
    b"\\documentclass{article}\\usepackage{url}\\begin{document}\nA \\url|abc\nnext line\nbad \xe9\xe8 byte line\n\\end{document}\n",
    &[],
    Some("ar5iv.sty"),
    |_, _| (),
  );
  assert_eq!(errors(&log), [missing], "{log}");
  assert_eq!(
    log
      .lines()
      .filter(|l| l.starts_with("Info:misdefined"))
      .count(),
    1,
    "{log}"
  );
}

/// 2103.11008's `.bbl` `\doi` = `\textsf{…\begingroup\urlstyle{rm}\Url}` (taken where `\urlstyle` is defined, as the
/// ar5iv preload's provide-only url defines it, OD #588): inside `\textsf`'s argument `\Url` reads a token that never
/// comes again. Each bibitem its own, its DOI kept as text, the text after the bibliography kept. The base gave one
/// bibitem with the rest of the file as text. Distinct: a delimiter from an expansion, not the source. One Warning per
/// `\doi`, not an Error (URLDOIPROVB, DG ruling 2026-12-10): url.sty is here only because the preload supplied it, and
/// arXiv's AutoTeX rebuilt without hyperref on this error; with the paper's url or hyperref it is an Error
/// (`perfect_kernel_batchurldoiprovb`).
#[test]
fn url_doi_bbl_without_a_delimiter() {
  let (log, xml) = convert_files_with(
    repro!("url_doi_bbl_without_a_delimiter.tex"),
    &[],
    Some("ar5iv.sty"),
  );
  let missing = r"Warning:expected:\expandafter File ended while scanning use of \Url: no closing '\expandafter'; the ar5iv preload supplied url.sty, which arXiv's build dropped on error";
  assert_eq!(error_count(&log), 0, "{log}");
  let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
  assert_eq!(warnings, [missing, missing], "{log}");
  assert!(
    xml.contains("<p xml:id=\"p2.1\">After the bibliography.</p>"),
    "{xml}"
  );
  let blocks: Vec<&str> = xml
    .match_indices("<bibblock>")
    .map(|(i, _)| &xml[i..i + xml[i..].find("</bibblock>").expect("a closed bibblock") + 11])
    .collect();
  assert_eq!(
    blocks,
    [
      "<bibblock> A. Author, Title, <text font=\"sansserif\" fontsize=\"90%\" xml:id=\"bib.bib1.1\">DOI:</text>10.1007/s10664-018-9628-3.\n</bibblock>",
      "<bibblock> B. Author, Other, <text font=\"sansserif\" fontsize=\"90%\" xml:id=\"bib.bib2.1\">DOI:</text>10.1109/TSE.2014.2312942.\n</bibblock>",
    ],
    "{xml}"
  );
}
