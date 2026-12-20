//! BLXCITEFORMS: biblatex's multicite commands keep every citation's notes and the list's own, and `\citeyear` prints
//! the year, in every style (biblatex_sty.rs `blx_multicite_labels`, `blx_read_multicite_notes`, `\citeyear`). Each
//! guard converts its repro under `tools/perfect_kernel/repros/index-bib/` (a `.bib` from `filecontents`, no biber)
//! to HTML and asserts its paragraphs whole: pdflatex+biber's text, but where a pinned row names the residual row it
//! knowingly differs by (BLXCITETMULTI, BLXAYCITEDELIM, BLXCITETITLEQUOTE). Witnesses 2511.20436 (ar5iv issue 584),
//! 1910.12966 (ar5iv issue 296), 1404.5069.
use latexml::util::test::assert_element;

use super::{
  bibref_show::convert_html_with,
  perfect_kernel_batch46::{error_count, warning_count},
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/index-bib/",
      $path
    ))
  };
}

/// Convert `tex` under ar5iv.sty: 0 errors, 0 warnings, and each `(tag, id, element)` as given.
fn assert_paragraphs(tex: &str, expected: &[(&str, &str, &str)]) {
  assert_paragraphs_warned(tex, 0, expected)
}

/// [`assert_paragraphs`] with `warnings` warnings.
fn assert_paragraphs_warned(tex: &str, warnings: usize, expected: &[(&str, &str, &str)]) {
  let (log, html) = convert_html_with(tex, &[], "--preload=ar5iv.sty");
  assert_eq!(
    (error_count(&log), warning_count(&log)),
    (0, warnings),
    "{log}"
  );
  for (tag, id, element) in expected {
    assert_element(&html, tag, &[&format!("id=\"{id}\"")], element);
  }
}

/// A numeric style's multicite commands set each citation with its own notes, apart by its `\multicitedelim` ", "
/// (numeric.cbx:6, :155-158), the list's `(multipre)(multipost)` around them (biblatex.sty:12362-12370); a prenote of
/// a single `\cite` stays; `\textcites` names each entry; `\footcites` joins its labels by ", ". Red (MAIN1368):
/// "[1, 2]" for each, the notes dropped; "(all)(end)[p. 3]alpha[Thm 2]beta"; "[1, p. 3]"; "1, p. 3; 2, Thm 2".
#[test]
fn numeric_cites_keep_every_citation_s_notes() {
  assert_paragraphs(repro!("biblatex_cites_keep_their_notes.tex"), &[
    (
      "p",
      "p1.1",
      "<p id=\"p1.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[see <a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, p.\u{a0}3, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>, Thm 2]</cite>.</p>",
    ),
    (
      "p",
      "p2.1",
      "<p id=\"p2.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, p.\u{a0}3, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>]</cite>.</p>",
    ),
    (
      "p",
      "p3.1",
      "<p id=\"p3.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>, <a href=\"#bib.bib3\" title=\"Third Things\" class=\"ltx_ref\">3</a>]</cite>.</p>",
    ),
    (
      "p",
      "p4.1",
      "<p id=\"p4.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[all <a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, p.\u{a0}3, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>, Thm 2, end]</cite>.</p>",
    ),
    (
      "p",
      "p5.1",
      "<p id=\"p5.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>, end]</cite>.</p>",
    ),
    (
      "p",
      "p6.1",
      "<p id=\"p6.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[see <a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, p.\u{a0}3]</cite>.</p>",
    ),
    // pdflatex: "Alpha [1, p. 3] and Beta [2, Thm 2]" (row BLXCITETMULTI).
    (
      "p",
      "p7.1",
      "<p id=\"p7.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_citemacro_citet\">Alpha [<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, p.\u{a0}3], Beta [<a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>, Thm 2]</cite>.</p>",
    ),
    (
      "span",
      "footnote1",
      "<span id=\"footnote1\" class=\"ltx_note ltx_role_footnote\"><sup class=\"ltx_note_mark\"><button type=\"button\" popovertarget=\"footnote1.content\" aria-label=\"Footnote 1\">1</button></sup><span class=\"ltx_note_outer\"><span class=\"ltx_note_content\" id=\"footnote1.content\" role=\"doc-footnote\" popover=\"auto\"><sup class=\"ltx_note_mark\" aria-hidden=\"true\">1</sup><span class=\"ltx_tag ltx_tag_note\">1</span><cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\"><a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, p.\u{a0}3, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>, Thm 2</cite></span></span></span>",
    ),
  ]);
}

/// An author-year multicite list's `(multipre)(multipost)` are its notes (biblatex.sty:12362-12370 `\blx@multiargs`):
/// the prenote before the citations, the postnote after `\postnotedelim`. Red (MAIN1368): the notes and the keys after
/// them as text, "(all)(end)[p. 3]alpha[Thm 2]beta.", "(end)alphabeta.".
/// pdflatex sets "Alpha 2001" where these rows pin "Alpha, 2001" (row BLXAYCITEDELIM), and "and" before a
/// `\textcites`' last name (row BLXCITETMULTI).
#[test]
fn authoryear_cites_read_the_list_s_notes() {
  assert_paragraphs(repro!("biblatex_cites_list_notes_authoryear.tex"), &[
    (
      "p",
      "p1.1",
      "<p id=\"p1.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_citemacro_cite\">all Alpha, <a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">2001</a>, p.\u{a0}3; Beta, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2002</a>, Thm 2, end</cite>.</p>",
    ),
    (
      "p",
      "p2.1",
      "<p id=\"p2.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_citemacro_citep\">(Alpha, <a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">2001</a>; Beta, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2002</a>, end)</cite>.</p>",
    ),
    (
      "p",
      "p3.1",
      "<p id=\"p3.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_citemacro_citet\">all Alpha (<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">2001</a>, p.\u{a0}3), Beta (<a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2002</a>, Thm 2), end</cite>.</p>",
    ),
  ]);
}

/// `\citeyear` (starred, with notes, several keys), `\citetitle`, `\citeyearpar` and `\citefield{…}{year}` print their
/// field in a numeric style (biblatex.def:2519-2556, blx-natbib.def:41). Red (MAIN1368): "In [1], Alpha [1] proved
/// it.", "[2], [3, p. 3], [1, 2].", "[1]; [2]; [3].".
#[test]
fn numeric_citeyear_prints_the_year() {
  assert_paragraphs(repro!("biblatex_citeyear_prints_the_year_numeric.tex"), &[
    (
      "p",
      "p1.1",
      "<p id=\"p1.1\" class=\"ltx_p\">In <cite class=\"ltx_cite ltx_citemacro_citeyear\"><a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">2001</a></cite>, <cite class=\"ltx_cite ltx_citemacro_citet\">Alpha [<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>]</cite> proved it.</p>",
    ),
    (
      "p",
      "p2.1",
      "<p id=\"p2.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_citemacro_citeyear\"><a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2002</a></cite>, <cite class=\"ltx_cite ltx_citemacro_citeyear\">see <a href=\"#bib.bib3\" title=\"Third Things\" class=\"ltx_ref\">2003</a>, p.\u{a0}3</cite>, <cite class=\"ltx_cite ltx_citemacro_citeyear\"><a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">2001</a>, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2002</a></cite>.</p>",
    ),
    // pdflatex quotes the title, "“First Things”" (row BLXCITETITLEQUOTE).
    (
      "p",
      "p3.1",
      "<p id=\"p3.1\" class=\"ltx_p\"><cite class=\"ltx_cite ltx_citemacro_citetitle\"><a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">First Things</a></cite>; <cite class=\"ltx_cite ltx_citemacro_citeyearpar\">(<a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2002</a>)</cite>; <cite class=\"ltx_cite ltx_citemacro_citefield\"><a href=\"#bib.bib3\" title=\"Third Things\" class=\"ltx_ref\">2003</a></cite>.</p>",
    ),
  ]);
}

/// A numeric style's `\supercite` ignores both notes, with biblatex's warning for each (numeric.cbx:98-107), and
/// `\supercites` every group's (biblatex.def:2655): 5 warnings, as pdflatex's log. Red (5488e9eb91a): "[see 1, p. 3]",
/// "[1, p. 3, 2, Thm 2]", 0 warnings.
#[test]
fn numeric_supercite_ignores_its_notes() {
  assert_paragraphs_warned(repro!("biblatex_supercite_ignores_its_notes.tex"), 5, &[
    (
      "p",
      "p1.1",
      "<p id=\"p1.1\" class=\"ltx_p\">A<cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>]</cite>.</p>",
    ),
    (
      "p",
      "p2.1",
      "<p id=\"p2.1\" class=\"ltx_p\">B<cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>]</cite>.</p>",
    ),
    (
      "p",
      "p3.1",
      "<p id=\"p3.1\" class=\"ltx_p\">C<cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>]</cite>.</p>",
    ),
    (
      "p",
      "p4.1",
      "<p id=\"p4.1\" class=\"ltx_p\">D<cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>]</cite>.</p>",
    ),
  ]);
}

/// A field citation of an entry without the field keeps the label citation "[3]" (post `field_label_show`); an entry
/// with no name shows its title; a nameless `\textcite` keeps its brackets. Red (5488e9eb91a): "3", "", "1, 3",
/// "Dated [1], 3". pdflatex prints nothing for a missing field and "Web Page [3]" for the nameless `\textcite`
/// (OXIDIZED_DESIGN_DIVERGENCES #786), "and" in `\textcites` (row BLXCITETMULTI).
#[test]
fn numeric_field_cite_without_the_field_keeps_the_label() {
  assert_paragraphs(repro!("biblatex_field_cite_without_the_field.tex"), &[
    (
      "p",
      "p1.1",
      "<p id=\"p1.1\" class=\"ltx_p\">A <cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_citeyear\">[<a href=\"#bib.bib3\" title=\"Web Page\" class=\"ltx_ref\">3</a>]</cite>; <cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_citeyear\">[<a href=\"#bib.bib2\" title=\"Timeless\" class=\"ltx_ref\">2</a>]</cite>; <cite class=\"ltx_cite ltx_citemacro_citeyear\"><a href=\"#bib.bib1\" title=\"Dated Thing\" class=\"ltx_ref\">2005</a>, [<a href=\"#bib.bib3\" title=\"Web Page\" class=\"ltx_ref\">3</a>]</cite>.</p>",
    ),
    (
      "p",
      "p2.1",
      "<p id=\"p2.1\" class=\"ltx_p\">B <cite class=\"ltx_cite ltx_citemacro_citetitle\"><a href=\"#bib.bib3\" title=\"Web Page\" class=\"ltx_ref\">Web Page</a></cite>; <cite class=\"ltx_cite ltx_citemacro_citetitle\"><a href=\"#bib.bib2\" title=\"Timeless\" class=\"ltx_ref\">Timeless</a></cite>.</p>",
    ),
    (
      "p",
      "p3.1",
      "<p id=\"p3.1\" class=\"ltx_p\">C <cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_citet\">[<a href=\"#bib.bib3\" title=\"Web Page\" class=\"ltx_ref\">3</a>]</cite>; <cite class=\"ltx_cite ltx_citemacro_citet\">Dated [<a href=\"#bib.bib1\" title=\"Dated Thing\" class=\"ltx_ref\">1</a>], [<a href=\"#bib.bib3\" title=\"Web Page\" class=\"ltx_ref\">3</a>]</cite>.</p>",
    ),
  ]);
}

/// A multicite list followed by a space keeps it (1404.5069), as pdflatex; spaces between its groups are skipped.
/// Red (5488e9eb91a): "[1, 2]and more", "[see 1, 2, end]x".
#[test]
fn numeric_multicite_keeps_the_space_after() {
  assert_paragraphs(repro!("biblatex_multicite_keeps_the_space_after.tex"), &[
    (
      "p",
      "p1.1",
      "<p id=\"p1.1\" class=\"ltx_p\">A <cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>]</cite> and more.</p>",
    ),
    (
      "p",
      "p2.1",
      "<p id=\"p2.1\" class=\"ltx_p\">B <cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, p.\u{a0}3, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>, Thm 2]</cite> and more.</p>",
    ),
    (
      "p",
      "p3.1",
      "<p id=\"p3.1\" class=\"ltx_p\">C <cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>]</cite> and more.</p>",
    ),
    (
      "p",
      "p4.1",
      "<p id=\"p4.1\" class=\"ltx_p\">D <cite class=\"ltx_cite ltx_citemacro_citet\">Alpha [<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>], Beta [<a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>]</cite> and more.</p>",
    ),
    (
      "p",
      "p5.1",
      "<p id=\"p5.1\" class=\"ltx_p\">E <cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>]</cite>\nand more.</p>",
    ),
    (
      "p",
      "p6.1",
      "<p id=\"p6.1\" class=\"ltx_p\">F <cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[<a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>]</cite>. G <cite class=\"ltx_cite ltx_cite_numeric ltx_citemacro_cite\">[see <a href=\"#bib.bib1\" title=\"First Things\" class=\"ltx_ref\">1</a>, <a href=\"#bib.bib2\" title=\"Second Things\" class=\"ltx_ref\">2</a>, end]</cite> x.</p>",
    ),
  ]);
}
