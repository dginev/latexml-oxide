//! Batch ISSUE1253 (issue 1253): a reference to a target whose own tag has no letter or digit prints that tag alone,
//! as `\ref` prints `\@currentlabel`: `\tag{+}` gives "+", where Perl's `checkRefContent` (CrossRef.pm:720-727) sent
//! the walk up to the parent and printed "+ ‣ 1" (KNOWN_PERL_ERRORS #1420, OXIDIZED_DESIGN_DIVERGENCES #1267). Repro
//! `cross-references/symbol_reference_prints_its_tag_alone`; an itemize item keeps the walk however its label is given
//! (`itemize_label_reference_keeps_the_enclosing_number`); the contents and split navigation take the title alone
//! (`symbol_title_in_the_contents_and_navigation`).
use latexml::util::test::{error_count, normalize_markup, warning_count, xml_element};

use super::perfect_kernel_batch78j::html_of;
use crate::glossary_refs_post::convert_html_pages;

const REPRO: &str = include_str!(
  "../../../tools/perfect_kernel/repros/cross-references/symbol_reference_prints_its_tag_alone.tex"
);
const ITEMIZE_REPRO: &str = include_str!(
  "../../../tools/perfect_kernel/repros/cross-references/itemize_label_reference_keeps_the_enclosing_number.tex"
);
const CONTENTS_REPRO: &str = include_str!(
  "../../../tools/perfect_kernel/repros/cross-references/symbol_title_in_the_contents_and_navigation.tex"
);

/// The space cleveref's and hyperref's reference names are joined to the number with.
const NBSP: char = '\u{a0}';

/// A `<math>` of one operator, as a reference to a tag's math prints it.
fn math(tex: &str, op: &str) -> String {
  format!(
    r#"<math class="ltx_Math" alttext="{tex}" display="inline" intent=":literal"><mo>{op}</mo></math>"#
  )
}

/// A reference link to `#{href}`, its tooltip `title`, its content the `ltx_ref_tag` spans of `tags` joined by " ‣ ".
fn link(href: &str, title: &str, tags: &[&str]) -> String {
  let spans: Vec<String> = tags
    .iter()
    .map(|tag| format!(r#"<span class="ltx_text ltx_ref_tag">{tag}</span>"#))
    .collect();
  format!(
    r##"<a href="#{href}" title="{title}" class="ltx_ref">{}</a>"##,
    spans.join(" ‣ ")
  )
}

/// Each row's element (its tag and an attribute naming it) in its page, compared in whole with the expected markup;
/// fails once, naming every row that differs.
fn assert_rows(rows: &[(&str, &str, &str, String)]) {
  let failed: Vec<String> = rows
    .iter()
    .filter_map(|(page, tag, attr, expected)| {
      let found = xml_element(page, tag, &[attr]);
      let want = normalize_markup(expected);
      (found.as_deref() != Some(want.as_str()))
        .then(|| format!("<{tag} {attr}>\n--- found:\n{found:?}\n--- expected:\n{want}"))
    })
    .collect();
  assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

/// Each form one row, compared in whole against pdflatex's text (the repro's `% oracle:`): the issue's `\tag{+}`,
/// `\tag{$+$}`, `\tag{$\ast$}` in an `align*` in a theorem (A, red "(+ ‣ 1)"), a `\tag*{$\dagger$}` (C, red "† ‣ 1"),
/// an `\fnsymbol` footnote (D, red "* ‣ 1") and a `\textbullet`/`$\star$` enumerate item (E, red "• ‣ 1") stand alone.
/// Controls, the output of the base: tags with a letter or digit (B), a `\nameref` to a `$\ast$` title (G), `\autoref`
/// and cleveref's `\cref` (H). F keeps Perl's walk for a target whose only tag is the one it shows (an itemize item's
/// "•", an `\item[+]`, which step no counter): pdflatex prints the section's "1", row SHOWNREFNUM.
#[test]
fn batchissue1253_symbol_reference_prints_its_tag_alone() {
  let html = html_of(REPRO);
  let in_theorem = |tag: &str| format!("Equation {tag} ‣ Theorem 1. ‣ 1 Intro");
  let both = |href: &str, title: &str, tag: &str| {
    let one = link(href, title, &[tag]);
    format!("({one}) ({one})")
  };
  let (plus, ast) = (math("+", "+"), math(r"\ast", "∗"));
  let rows: [(&str, &str, String); 8] = [
    (
      "p",
      r#"id="S1.p1.1""#,
      format!(
        r#"<p id="S1.p1.1" class="ltx_p">A {} {} {}.</p>"#,
        both("S1.Ex3", &in_theorem("+"), "+"),
        both("S1.Ex4", &in_theorem("+"), &plus),
        both("S1.Ex5", &in_theorem("∗"), &ast),
      ),
    ),
    (
      "p",
      r#"id="S1.p2.1""#,
      format!(
        r#"<p id="S1.p2.1" class="ltx_p">B {} {}.</p>"#,
        both("S1.Ex1", &in_theorem("X"), "X"),
        both("S1.Ex2", &in_theorem("67"), "67"),
      ),
    ),
    ("p", r#"id="S1.p2.2""#, {
      let dagger = link("S1.Ex6", "Equation † ‣ 1 Intro", &[&math(
        r"\dagger", "†",
      )]);
      format!(r#"<p id="S1.p2.2" class="ltx_p">C {dagger} ({dagger}).</p>"#)
    }),
    (
      "a",
      r##"href="#footnote1""##,
      link("footnote1", "Footnote * ‣ 1 Intro", &["*"]),
    ),
    (
      "p",
      r#"id="S1.p4.1""#,
      format!(
        r#"<p id="S1.p4.1" class="ltx_p">E {} {}.</p>"#,
        link("S1.I1.i1", "Item • ‣ 1 Intro", &["•"]),
        link("S1.I2.i1", "Item ⋆ ‣ 1 Intro", &[&math(r"\star", "⋆")]),
      ),
    ),
    (
      "p",
      r#"id="S1.p4.2""#,
      format!(
        r#"<p id="S1.p4.2" class="ltx_p">F {} {}.</p>"#,
        link("S1.I3.i1", "1st item ‣ 1 Intro", &["•", "1"]),
        link("S1.I3.ix1", "item + ‣ 1 Intro", &["+", "1"]),
      ),
    ),
    (
      "p",
      r#"id="S2.p1.1""#,
      format!(
        concat!(
          r##"<p id="S2.p1.1" class="ltx_p">G "##,
          r##"<a href="#S2" title="" class="ltx_ref ltx_refmacro_nameref">"##,
          r##"<span class="ltx_text ltx_ref_title">{ast}</span></a> "##,
          r##"<a href="#S1" title="" class="ltx_ref ltx_refmacro_nameref">"##,
          r##"<span class="ltx_text ltx_ref_title">Intro</span></a>.</p>"##,
        ),
        ast = ast,
      ),
    ),
    (
      "p",
      r#"id="S2.p2.1""#,
      format!(
        concat!(
          r##"<p id="S2.p2.1" class="ltx_p">H "##,
          r##"<a href="#S1.Ex3" title="{}" class="ltx_ref ltx_refmacro_autoref">"##,
          r##"<span class="ltx_text ltx_ref_tag">Equation{NBSP}+</span></a> "##,
          r##"<a href="#S1.Ex3" title="In Theorem 1. ‣ 1 Intro" class="ltx_ref">"##,
          r##"<span class="ltx_text ltx_ref_tag">eq.</span>{NBSP}"##,
          r##"<span class="ltx_text ltx_ref_tag">(+)</span></a>.</p>"##,
        ),
        in_theorem("+"),
        NBSP = NBSP,
      ),
    ),
  ];
  let rows: Vec<_> = rows
    .into_iter()
    .map(|(tag, attr, expected)| (html.as_str(), tag, attr, expected))
    .collect();
  assert_rows(&rows);
}

/// An itemize's item steps no counter however its label is given, so a `\ref` to it keeps Perl's walk to the enclosing
/// number ("⋄ ‣ 1"; pdflatex "1", row SHOWNREFNUM): enumitem's `[label=$\diamond$]` (A), `itemize*` (B), a
/// `\newlist{…}{itemize}` (C) and `\setlist[itemize]{label=$\star$}` (D) give a `role="refnum"` tag (its `\the@itemi`),
/// which Scan marks `refnum:shown` by the item's list, not the tag's role. Red (r0 of this batch): "⋄", "∗", "∘", "⋆".
/// enumitem's enumerate label is what `\ref` prints (E, "∗ †"; red on the base: "∗ ‣ 1 † ‣ 1").
#[test]
fn batchissue1253_itemize_label_reference_keeps_the_enclosing_number() {
  let html = html_of(ITEMIZE_REPRO);
  let item =
    |href: &str, title: &str, alt: &str, op: &str| link(href, title, &[&math(alt, op), "1"]);
  let first = "1st item ‣ 1 Intro";
  let rows = [
    ("A", "S1.p1.1", item("S1.I1.i1", first, r"\diamond", "⋄")),
    ("B", "S1.p2.1", item("S1.I2.i1", first, r"\ast", "∗")),
    (
      "C",
      "S1.p3.1",
      item("S1.I3.i1", "In 1 Intro", r"\circ", "∘"),
    ),
    ("D", "S1.p4.1", item("S1.I6.i1", first, r"\star", "⋆")),
    (
      "E",
      "S1.p5.1",
      format!(
        "{} {}",
        link("S1.I4.i1", "item ∗ ‣ 1 Intro", &[&math(r"\ast", "∗")]),
        link("S1.I5.i1", "item † ‣ 1 Intro", &[&math(
          r"\dagger", "†"
        )]),
      ),
    ),
  ];
  let ids: Vec<String> = rows
    .iter()
    .map(|(_, id, _)| format!(r#"id="{id}""#))
    .collect();
  let rows: Vec<_> = rows
    .iter()
    .zip(&ids)
    .map(|((row, id, refs), attr)| {
      let p = format!(r#"<p id="{id}" class="ltx_p">{row} {refs}.</p>"#);
      (html.as_str(), "p", attr.as_str(), p)
    })
    .collect();
  assert_rows(&rows);
}

/// Every `ltx:ref` CrossRef fills takes the target's own title: the contents entry of an `\addcontentsline`d unnumbered
/// `$\dagger$` subsection prints "†", as pdflatex's contents do; a split page's next and previous links print "†" (no
/// TeX counterpart; the tooltip "In 2 +" keeps the context, row NAVREFTEXT); `\nameref` prints "†", as pdflatex.
/// Red (the base, and Perl): "† ‣ 2 +" in the contents and the links, "† ‣ +" from `\nameref`.
#[test]
fn batchissue1253_symbol_title_in_the_contents_and_navigation() {
  let (log, pages) = convert_html_pages(
    CONTENTS_REPRO,
    &["--preload=ar5iv.sty", "--splitat=subsection"],
    &["t.html", "S2.html", "S3.html"],
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let dagger = concat!(
    r#"<span class="ltx_text ltx_ref_title"><math class="ltx_Math" alttext="\dagger" display="inline" "#,
    r#"intent=":literal"><mo>†</mo></math></span>"#,
  );
  let to_subsection = |extra: &str| {
    format!(r#"<a href="S2.SSx1.html" title="In 2 +" class="ltx_ref"{extra}>{dagger}</a>"#)
  };
  let nameref = |href: &str, title: &str, inner: &str| {
    format!(r#"<a href="{href}" title="{title}" class="ltx_ref ltx_refmacro_nameref">{inner}</a>"#)
  };
  let plus = concat!(
    r#"<span class="ltx_text ltx_ref_title"><math class="ltx_Math" alttext="+" display="inline" "#,
    r#"intent=":literal"><mo>+</mo></math></span>"#,
  );
  let contents_entry = format!(
    r#"<li class="ltx_tocentry ltx_tocentry_subsection">{}</li>"#,
    to_subsection("")
  );
  let paragraph = format!(
    r#"<p id="p1.1" class="ltx_p">N {} {}.</p>"#,
    nameref("S2.SSx1.html", "In 2 +", dagger),
    nameref("S2.html", "", plus),
  );
  let class = r#"class="ltx_tocentry ltx_tocentry_subsection""#;
  assert_rows(&[
    (pages[0].as_str(), "li", class, contents_entry),
    (
      pages[1].as_str(),
      "a",
      r#"rel="next""#,
      to_subsection(r#" rel="next""#),
    ),
    (
      pages[2].as_str(),
      "a",
      r#"rel="prev""#,
      to_subsection(r#" rel="prev""#),
    ),
    (pages[2].as_str(), "p", r#"id="p1.1""#, paragraph),
  ]);
}
