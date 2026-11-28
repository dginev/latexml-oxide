//! Red/green guards for batch THEAPA: theapa.sty's citation forms (theapa_sty.rs), refused under the locked `\cite` so
//! `\cite<see e.g.,>{a,b}` read `<` as the key (2201.03916), and its `.bbl` label `\BCAY{full}{short}{year}`
//! (natbib_sty.rs `bcay_label`, 2304.11127). Each repro's pdflatex reference text is in its header.
use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The XML with every whitespace run collapsed to one space.
fn squash(xml: &str) -> String { xml.split_whitespace().collect::<Vec<_>>().join(" ") }

/// A clean conversion of a repro (`package-bindings/<file>`), squashed.
macro_rules! clean {
  ($file:literal) => {{
    let (log, xml) = convert_with(
      include_str!(concat!(
        "../../../tools/perfect_kernel/repros/package-bindings/",
        $file
      )),
      Some("ar5iv.sty"),
    );
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    squash(&xml)
  }};
}

const PAREN_A: &str = r#"<bibref bibrefs="a" separator=";" show="AuthorsPhrase1Year" yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>"#;
const PAREN_B: &str = r#"<bibref bibrefs="b" separator=";" show="AuthorsPhrase1Year" yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>"#;
const AUTHOR_B: &str = r#"<cite class="ltx_citemacro_citeauthor"><bibref bibrefs="b" separator=";" show="Authors" yyseparator=","/></cite>"#;
const YEAR_B: &str = r#"<bibref bibrefs="b" separator=";" show="Year" yyseparator=","/>"#;

/// Every theapa form (theapa.sty:122-410) is one `ltx:cite` over its keys, its `<pre>` the pre-note and its `[post]`
/// the post-note: `\cite`/`\fullcite`/`\shortcite` parenthetical, `\citeR` without parentheses, `\citeA` textual,
/// `\citeS` possessive, `\citeyear` the year in parentheses, `\citeyearR` without.
#[test]
fn theapa_forms_are_natbib_citations() {
  let xml = clean!("theapa_citation_forms.tex");
  let p = format!(
    concat!(
      r#"<p xml:id="p1.1">A <cite class="ltx_citemacro_cite">(see e.g., <bibref bibrefs="a,b" separator=";" "#,
      r#"show="AuthorsPhrase1Year" yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>)</cite>. "#,
      r#"B <cite class="ltx_citemacro_cite">(p {a}, q)</cite>. C <cite class="ltx_citemacro_cite">({a})</cite>. "#,
      r#"D <cite class="ltx_citemacro_citet"><bibref bibrefs="a" separator=";" show="Authors Phrase1YearPhrase2" "#,
      r#"yyseparator=","> <bibrefphrase>(</bibrefphrase> <bibrefphrase>, q)</bibrefphrase> </bibref></cite>. "#,
      r#"E <cite class="ltx_citemacro_citeyearpar">({year})</cite>. "#,
      r#"F <cite class="ltx_citemacro_cite">(<bibref bibrefs="b" separator=";" show="FullAuthorsPhrase1Year" "#,
      r#"yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>)</cite>. "#,
      r#"G <cite class="ltx_citemacro_citep">({b})</cite>. H <cite class="ltx_citemacro_citep">see {a}</cite>. "#,
      r#"I {author}’s <cite class="ltx_citemacro_citeyearpar">({year})</cite>. J {author}. "#,
      r#"K <cite class="ltx_citemacro_citeyear">{year}, q</cite>.</p>"#
    ),
    a = PAREN_A,
    b = PAREN_B,
    author = AUTHOR_B,
    year = YEAR_B,
  );
  assert!(xml.contains(&p), "{p}\n{xml}");
}

/// The `.bbl` label `\BCAY{full}{short}{year}` (theapa.sty:107-109) is natbib's three-argument `\citeauthoryear`: each
/// entry carries its year, authors and full authors, which the citations print (it carried neither year nor full
/// authors, so a citation printed "(Smith et al.)").
#[test]
fn theapa_bcay_label_is_citeauthoryear() {
  let xml = clean!("theapa_citation_forms.tex");
  for tags in [
    r#"<bibitem key="a" xml:id="bib.bib1"> <tags> <tag role="number">1</tag> <tag role="year">2001</tag> <tag role="authors">Smith et al.</tag> <tag role="fullauthors">Smith, Jones, &amp; Doe</tag> <tag role="refnum">Smith et al. (2001)</tag> <tag role="key">a</tag> </tags> <bibblock> Smith, A., Jones, B., &amp; Doe, C. (2001). </bibblock> <bibblock>A title.. </bibblock> <bibblock><text font="italic" xml:id="bib.bib1.1">Journal</text>, <text font="italic" xml:id="bib.bib1.2">3</text>. </bibblock> </bibitem>"#,
    r#"<bibitem key="b" xml:id="bib.bib2"> <tags> <tag role="number">2</tag> <tag role="year">1999</tag> <tag role="authors">Roe</tag> <tag role="fullauthors">Roe</tag> <tag role="refnum">Roe (1999)</tag> <tag role="key">b</tag> </tags> <bibblock> Roe, R. (1999). </bibblock> <bibblock><text font="italic" xml:id="bib.bib2.1">A book</text>. </bibblock> </bibitem>"#,
  ] {
    assert!(xml.contains(tags), "{tags}\n{xml}");
  }
}

/// The siblings: an empty `<>` gives no pre-note; `\citeS` over two keys is two possessives, the post-note on the last;
/// `\fullciteA` lists every author; the angled form in a footnote, a table cell and a caption is one `ltx:cite` each.
#[test]
fn theapa_citation_shapes() {
  let xml = clean!("theapa_citation_shapes.tex");
  let p = format!(
    concat!(
      r#"<p xml:id="p1.1">A <cite class="ltx_citemacro_cite">({b})</cite>. "#,
      r#"B {author}’s <cite class="ltx_citemacro_citeyearpar">({year})</cite>, "#,
      r#"<cite class="ltx_citemacro_citeauthor"><bibref bibrefs="a" separator=";" show="Authors" yyseparator=","/></cite>’s "#,
      r#"<cite class="ltx_citemacro_citeyearpar">(<bibref bibrefs="a" separator=";" show="Year" yyseparator=","/>, p. 3)</cite>. "#,
      r#"C <cite class="ltx_citemacro_citet"><bibref bibrefs="a" separator=";" show="FullAuthors Phrase1YearPhrase2" "#,
      r#"yyseparator=","> <bibrefphrase>(</bibrefphrase> <bibrefphrase>)</bibrefphrase> </bibref></cite>. "#,
      r#"D <cite class="ltx_citemacro_citeauthor"><bibref bibrefs="b,a" separator=";" show="Authors" yyseparator=","/></cite>. "#,
      r#"E <cite class="ltx_citemacro_cite">(cf. {b})</cite><note mark="1" role="footnote" xml:id="footnote1"><tags> "#,
      r#"<tag>1</tag> <tag role="refnum">1</tag> <tag role="typerefnum">footnote 1</tag> </tags>"#,
      r#"<cite class="ltx_citemacro_cite">(see {a})</cite></note> "#
    ),
    a = PAREN_A,
    b = PAREN_B,
    author = AUTHOR_B,
    year = YEAR_B,
  );
  let cell = format!(
    r#"<td align="left" xml:id="p1.1.1.1.1">F <cite class="ltx_citemacro_cite">({PAREN_B})</cite></td>"#
  );
  let caption = format!(
    r#"<caption><tag close=": ">Table 1</tag>G <cite class="ltx_citemacro_cite">(cf. {PAREN_B})</cite></caption>"#
  );
  for part in [&p, &cell, &caption] {
    assert!(xml.contains(part.as_str()), "{part}\n{xml}");
  }
}
