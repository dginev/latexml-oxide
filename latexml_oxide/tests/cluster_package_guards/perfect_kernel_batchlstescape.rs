//! Red/green rows for batch LSTESCAPE: a listings escape is read by a mouth of its own (LaTeXML's mechanism) that holds
//! the catcodes listings has around the listing (mouth.rs `Mouth::excerpt`): `^^M` active (listings.sty:2206, :2118), in
//! an environment `@` a letter and `=` other (:404). OXIDIZED_DESIGN_DIVERGENCES #1320.
use latexml::util::test::convert_with;

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchlstescapeleak::lines_and_paragraphs,
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/",
      $path
    ))
  };
}

/// Converts `tex` and asserts 0 Errors, 0 Warnings and every listing line and paragraph.
fn assert_lines(tex: &str, expected: &[&str]) {
  let (stderr, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert!(!stderr.contains("Fatal:"), "{stderr}");
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  let lines = lines_and_paragraphs(&xml);
  let lines: Vec<&str> = (lines.iter())
    .map(|line| line.split_once(": ").map_or("", |(_, text)| text))
    .collect();
  assert_eq!(lines, expected, "{xml}");
}

/// Each kind of listing, and each way an escape meets a line's end. Before, a command that reads to one never found it: a
/// fancyvrb environment asked for ever (Fatal; 2410.12375, 2501.08120), `ea` printed "<>rest ofq".
#[test]
fn line_ends_in_every_listing() {
  assert_lines(repro!("listings_escape_line_ends_in_every_listing.tex"), &[
    "da = pq ;",
    "db = pq ;",
    "dc = pq ;",
    "dd = pq ;",
    "de = pq ;",
    "df = p ;",
    "dg = p ;",
    "dh = p m qr ;",
    "ea = &lt;rest of&gt;q ;",
    "eb = &lt;rest of&gt;q ;",
    "ec = [][x]y ;",
    "ed = [3em]p ;",
    "ee = pq ;",
    "ef = pq ;",
    "eg = r ;",
    "later=p",
    "q;",
    "fa = p_1 r ;",
    "fb = p_1 ;",
    "fc = p_1 r ;",
    "fd = p_1 q ;",
    "ga = p ; //gb= pq ;",
    "ha = p ; hb= qr ;",
    "ia = &lt;p&gt;q ;",
    "ib = &lt;p&gt;q. ;",
    "ja = pq ;",
    "jb = &lt;rest&gt;q ;",
    "ka = &lt;rest&gt;q ;",
    "la = &lt;rest&gt;q ;",
    "ma = &lt;rest&gt;q ;",
    "oa = q ;",
    "p_1 ob=r;",
    "na=13; nb=5; nc=p q;",
  ]);
}

/// `@` in the escape of a listing environment (1803.10228), against an input file, `\lstinline` and the text. Before,
/// `\my@cs` was `\my` and "@cs", and after `\lstMakeShortInline@` an `@` began an inline listing (6 Errors).
#[test]
fn at_is_a_letter_in_an_environments_escape() {
  assert_lines(repro!("listings_escape_reads_at_as_a_letter.tex"), &[
    "aa = MYCS ;",
    "ab = p@x ;",
    "ac = [q] ;",
    "ad = p@x ;",
    "ba = MYCS ;",
    "bb = MYCS ;",
    "bc = p ; //bd=MYCS;",
    "ca = n@m ;",
    "cb= n@m ; cc=n@m;",
    "ea = @c ;",
    "eb = @cps[Unit] ;",
    "ec = p@x ;",
    "ed = MYCS ;",
    "ee = @c ;",
    "ef = pq ;",
    "eg = @p ;",
    "Short eh = x_y ; here.",
  ]);
}
