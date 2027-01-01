//! Red/green rows for batch LSTESCAPELEAK: a listings escape's text is read by a mouth of its own with no line ends
//! (mouth.rs `Mouth::without_endlinechar`), not under a local `\endlinechar=-1` whose restore could land inside a group
//! the escape left open — the group's unwind brought -1 back for the rest of the document: line ends made no spaces,
//! blank lines no `\par`, and a later minted `\begin` line read its body's first line as its own tail (2303.07142).
//! Perl tokenizes the escape's string (listings.sty.ltxml:1399) and never touches the register.
use latexml::util::test::convert_with;

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::text,
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/",
      $path
    ))
  };
}

/// Each `<p>` and `<listingline>` of `xml`, in document order, as `tag: text` (markup aside, whitespace collapsed).
pub(super) fn lines_and_paragraphs(xml: &str) -> Vec<String> {
  let mut out = Vec::new();
  let mut rest = xml;
  while let Some(start) = ["<p>", "<p ", "<listingline"]
    .iter()
    .filter_map(|open| rest.find(open))
    .min()
  {
    let tag = if rest[start..].starts_with("<p") {
      "p"
    } else {
      "listingline"
    };
    let close = format!("</{tag}>");
    let end = rest[start..]
      .find(&close)
      .map_or(rest.len(), |at| start + at + close.len());
    out.push(format!("{tag}: {}", text(&rest[start..end])));
    rest = &rest[end..];
  }
  out
}

/// Converts `tex` (ar5iv.sty preloaded) and asserts its (Error, Warning) counts and every paragraph and listing line.
fn assert_lines(tex: &str, (errors, warnings): (usize, usize), expected: &[&str]) {
  let (stderr, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(error_count(&stderr), errors, "{stderr}");
  assert_eq!(warning_count(&stderr), warnings, "{stderr}");
  assert_eq!(lines_and_paragraphs(&xml), expected, "{xml}");
}

/// minted (the escape read through the listings path): an escape with an odd number of csquotes `"` leaves a group
/// open; the second listing keeps "For the given job:", `\endlinechar` is 13 after it, and the paragraphs keep their
/// spaces and their break. The 6 Errors are the open group's (csquotes `"` is active in our minted escapes, where
/// csquotes.sty:2451-2452 makes it print itself in fancyvrb's: row MINTEDESCVERBQUOTES); base had 6 Errors and
/// listings' "Text dropped after begin of listing". pdflatex: minted's own errors only (no Pygments, a harness limit).
#[test]
fn minted_escape_open_quote_keeps_the_line_ends() {
  assert_lines(
    repro!("minted_escape_open_quote_keeps_the_line_ends_red.tex"),
    (6, 2),
    &[
      "listingline: a = “x",
      "listingline: For the given job :",
      "listingline: Answer : x",
      "p: After one two [13].",
      "p: Next.",
    ],
  );
}

/// listings' own `{lstlisting}`: an escape `|\begingroup|` (invalid TeX, as pdflatex says; the mechanism only) leaves
/// `\endlinechar` at 13, as TeX does, and "Next one two." its own paragraph; base printed `B[-1]Next onetwo.`.
/// The sixth Error is the end of the group LaTeX's `\begin{lstlisting}` opens (pdflatex: 100 of the kind, no PDF).
#[test]
fn listings_escape_open_group_keeps_the_line_ends() {
  assert_lines(
    repro!("listings_escape_open_group_keeps_the_line_ends_red.tex"),
    (6, 1),
    &[
      "p: A[13]",
      "listingline: x y",
      "p: B[13]",
      "p: Next one two.",
      "listingline: first",
      "listingline: second",
    ],
  );
}
