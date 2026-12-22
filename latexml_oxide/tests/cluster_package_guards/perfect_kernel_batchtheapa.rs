//! Red/green guards for batch THEAPA: theapa.sty's citation forms (theapa_sty.rs), refused under the locked `\cite` so
//! `\cite<see e.g.,>{a,b}` read `<` as the key (2201.03916), and its `.bbl` label `\BCAY{full}{short}{year}`
//! (natbib_sty.rs `bcay_label`, 2304.11127); batch APAYEAR's nested citations. Each repro's pdflatex reference text is
//! in its header.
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

const PAREN_A: &str = r#"<bibref bibrefs="a" separator=";" show="AuthorsPhrase1{}{}Year" yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>"#;
const PAREN_B: &str = r#"<bibref bibrefs="b" separator=";" show="AuthorsPhrase1{}{}Year" yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>"#;
const AUTHOR_B: &str = r#"<cite class="ltx_citemacro_citeauthor"><bibref bibrefs="b" separator=";" show="Authors" yyseparator=","/></cite>"#;
const YEAR_B: &str = r#"<bibref bibrefs="b" separator=";" show="Year" yyseparator=","/>"#;
/// `AUTHOR_B` and `YEAR_B` as `\citeauthor` and `\citeyear` read them, their keys separated by commas.
const AUTHOR_B_COMMAS: &str = r#"<cite class="ltx_citemacro_citeauthor"><bibref bibrefs="b" separator="," show="Authors" yyseparator=","/></cite>"#;
const YEAR_B_COMMAS: &str = r#"<bibref bibrefs="b" separator="," show="Year" yyseparator=","/>"#;

/// Every theapa form (theapa.sty:122-410) is one `ltx:cite` over its keys, its `<pre>` the pre-note and its `[post]`
/// the post-note: `\cite`/`\fullcite`/`\shortcite` parenthetical, `\citeR` without parentheses, `\citeA` textual,
/// `\citeS` possessive, `\citeyear` the year in parentheses, `\citeyearR` without.
#[test]
fn theapa_forms_are_natbib_citations() {
  let xml = clean!("theapa_citation_forms.tex");
  let p = format!(
    concat!(
      r#"<p xml:id="p1.1">A <cite class="ltx_citemacro_cite">(see e.g., <bibref bibrefs="a,b" separator=";" "#,
      r#"show="AuthorsPhrase1{{}}{{}}Year" yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>)</cite>. "#,
      r#"B <cite class="ltx_citemacro_cite">(p {a}, q)</cite>. C <cite class="ltx_citemacro_cite">({a})</cite>. "#,
      r#"D <cite class="ltx_citemacro_citet"><bibref bibrefs="a" separator="," show="Authors Phrase1{{}}{{}}YearPhrase2" "#,
      r#"yyseparator=","> <bibrefphrase>(</bibrefphrase> <bibrefphrase>, q)</bibrefphrase> </bibref></cite>. "#,
      r#"E <cite class="ltx_citemacro_citeyearpar">({year_commas})</cite>. "#,
      r#"F <cite class="ltx_citemacro_cite">(<bibref bibrefs="b" separator=";" show="FullAuthorsPhrase1{{}}{{}}Year" "#,
      r#"yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>)</cite>. "#,
      r#"G <cite class="ltx_citemacro_cite">({b})</cite>. H <cite class="ltx_citemacro_citep">see {a}</cite>. "#,
      r#"I {author}’s <cite class="ltx_citemacro_citeyearpar">({year})</cite>. J {author_commas}. "#,
      r#"K <cite class="ltx_citemacro_citeyear">{year_commas}, q</cite>.</p>"#
    ),
    a = PAREN_A,
    b = PAREN_B,
    author = AUTHOR_B,
    year = YEAR_B,
    author_commas = AUTHOR_B_COMMAS,
    year_commas = YEAR_B_COMMAS,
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
    r#"<bibitem key="a" xml:id="bib.bib1"> <tags> <tag role="number">1</tag> <tag role="year">2001</tag> <tag role="authors">Smith et al.</tag> <tag role="fullauthors">Smith, Jones, &amp; Doe</tag> <tag role="refnum">Smith et al. (2001)</tag> <tag role="key">a</tag> </tags> <bibblock> Smith, A., Jones, B., &amp; Doe, C. (2001). </bibblock> <bibblock>A title.</bibblock> <bibblock><text font="italic" xml:id="bib.bib1.1">Journal</text>, <text font="italic" xml:id="bib.bib1.2">3</text>. </bibblock> </bibitem>"#,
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
      r#"C <cite class="ltx_citemacro_citet"><bibref bibrefs="a" separator="," show="FullAuthors Phrase1{{}}{{}}YearPhrase2" "#,
      r#"yyseparator=","> <bibrefphrase>(</bibrefphrase> <bibrefphrase>)</bibrefphrase> </bibref></cite>. "#,
      r#"D <cite class="ltx_citemacro_citeauthor"><bibref bibrefs="b,a" separator="," show="Authors" yyseparator=","/></cite>. "#,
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

/// theapa's textual and year forms separate their keys with ", " (theapa.sty:258 `\BBCP,\ `, :346, :377, :407 `{,\ }`),
/// its parenthetical ones with `\BBC`, "; " (:154, :207): `\citeA{a,b}` is "Smith et al. (2001), Roe (1999)", not
/// natbib's "…; Roe (1999)"; two keys of one author print one name, as natbib merges them.
#[test]
fn theapa_list_separators() {
  let xml = clean!("theapa_citation_lists.tex");
  let textual = |keys: &str| {
    format!(
      r#"<cite class="ltx_citemacro_citet"><bibref bibrefs="{keys}" separator="," show="Authors Phrase1{{}}{{}}YearPhrase2" yyseparator=","> <bibrefphrase>(</bibrefphrase> <bibrefphrase>)</bibrefphrase> </bibref></cite>"#
    )
  };
  let years =
    |keys: &str| format!(r#"<bibref bibrefs="{keys}" separator="," show="Year" yyseparator=","/>"#);
  let paren = |keys: &str| {
    format!(
      r#"<bibref bibrefs="{keys}" separator=";" show="AuthorsPhrase1{{}}{{}}Year" yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>"#
    )
  };
  let p = format!(
    concat!(
      r#"<p xml:id="p1.1">A {ab_t}. B <cite class="ltx_citemacro_citeyearpar">({ab_y})</cite>. "#,
      r#"C <cite class="ltx_citemacro_citeyear">{ab_y}</cite>. "#,
      r#"D <cite class="ltx_citemacro_citeauthor"><bibref bibrefs="a,b" separator="," show="Authors" yyseparator=","/></cite>. "#,
      r#"E <cite class="ltx_citemacro_citeyearpar">({ab_y}, q)</cite>. F <cite class="ltx_citemacro_cite">({ab_p})</cite>. "#,
      r#"G <cite class="ltx_citemacro_citep">{ab_p}</cite>. H {c_t}. I <cite class="ltx_citemacro_cite">({ac_p})</cite>.</p>"#
    ),
    ab_t = textual("a,b"),
    ab_y = years("a,b"),
    ab_p = paren("a,b"),
    c_t = textual("c"),
    ac_p = paren("a,c"),
  );
  assert!(xml.contains(&p), "{p}\n{xml}");
}

/// A citation in another's note separates its keys as its own form does (APAYEAR, THEAPANEST): a `\cite` in a
/// textual or year form's post-note with `\BBC` "; " (theapa.sty:154), not the enclosing form's ", " (:258, :377); a
/// year form in a `\cite`'s note with ", "; a footnote's `\cite` after `\citeauthor` with "; ". `\citepunct`'s fifth
/// argument, `\BBC` (:53-58), is the separator of `\cite` and `\citeR` (H, I), not of `\citeA` (J).
#[test]
fn theapa_nested_citations_keep_their_separators() {
  let xml = clean!("theapa_nested_citations.tex");
  let paren = |keys: &str, sep: &str| {
    format!(
      r#"<bibref bibrefs="{keys}" separator="{sep}" show="AuthorsPhrase1{{}}{{}}Year" yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>"#
    )
  };
  let cite = |keys: &str| {
    format!(
      r#"<cite class="ltx_citemacro_cite">({})</cite>"#,
      paren(keys, ";")
    )
  };
  let textual = |note: &str| {
    format!(
      r#"<cite class="ltx_citemacro_citet"><bibref bibrefs="c" separator="," show="Authors Phrase1{{}}{{}}YearPhrase2" yyseparator=","> <bibrefphrase>(</bibrefphrase> <bibrefphrase>{note})</bibrefphrase> </bibref></cite>"#
    )
  };
  let years =
    |keys: &str| format!(r#"<bibref bibrefs="{keys}" separator="," show="Year" yyseparator=","/>"#);
  let ab_years = format!(
    r#"<cite class="ltx_citemacro_citeyearpar">({})</cite>"#,
    years("a,b")
  );
  let p = format!(
    concat!(
      r#"<p xml:id="p1.1">A {a}. B <cite class="ltx_citemacro_citeyearpar">({c_y}, {ab})</cite>. "#,
      r#"C <cite class="ltx_citemacro_citeyear">{c_y}, {ab}</cite>. "#,
      r#"D <cite class="ltx_citemacro_citeauthor"><bibref bibrefs="a,b" separator="," show="Authors" yyseparator=","/></cite>"#,
      r#"<note mark="1" role="footnote" xml:id="footnote1"><tags> <tag>1</tag> <tag role="refnum">1</tag> "#,
      r#"<tag role="typerefnum">footnote 1</tag> </tags>E {ab}.</note> "#,
      r#"F <cite class="ltx_citemacro_cite">({c_p}, {ab_years})</cite>. G {g}. "#,
      r#"H <cite class="ltx_citemacro_cite">({ab_colon})</cite>. I <cite class="ltx_citemacro_citep">{ab_colon}</cite>. "#,
      r#"J <cite class="ltx_citemacro_citet"><bibref bibrefs="a,b" separator="," show="Authors Phrase1{{}}{{}}YearPhrase2" "#,
      r#"yyseparator=","> <bibrefphrase>(</bibrefphrase> <bibrefphrase>)</bibrefphrase> </bibref></cite>.</p>"#
    ),
    a = textual(&format!(", see also {}", cite("a,b"))),
    ab = cite("a,b"),
    c_y = years("c"),
    c_p = paren("c", ";"),
    ab_years = ab_years,
    g = textual(&format!(", {ab_years}")),
    ab_colon = paren("a,b", ":"),
  );
  assert!(xml.contains(&p), "{p}\n{xml}");
  // K-N: the forms are robust (theapa.sty:122-410 `\DeclareRobustCommand`), so `\protected@edef` stores the call: K
  // keeps no space before its parenthesis, L's nested `\cite` stays whole in its note (3 Errors and raw text when the
  // edef expanded it), M reads the `\citepunct` in force where it is used, and N, stored inside such a group and used
  // after it, the default.
  let k = format!(r#"<p xml:id="p2.1">K [{}].</p>"#, cite("a,b"));
  assert!(xml.contains(&k), "{k}\n{xml}");
  let lmn = format!(
    r#"<p xml:id="p3.1">L [{l}]. M [<cite class="ltx_citemacro_cite">({m})</cite>]. N [{n}].</p>"#,
    l = textual(&format!(", see {}", cite("a,b"))),
    m = paren("a,b", ":"),
    n = cite("a,b"),
  );
  assert!(xml.contains(&lmn), "{lmn}\n{xml}");
}

/// A paper ships theapa.sty (the jair.sty template's papers do), read after the binding (OXIDIZED_DESIGN_DIVERGENCES
/// #731): its `\DeclareRobustCommand{\cite}`, `{\citeA}`, `\@lbibitem` and `\bibcite` (theapa.sty:100-109, 122-164,
/// 227-263) change neither the citations nor the bibliography; the document converts as it does without the copy.
#[test]
fn theapa_shipped_copy_changes_nothing() {
  let with_copy =
    include_str!("../../../tools/perfect_kernel/repros/package-bindings/theapa_shipped_copy.tex");
  let start = with_copy.find(r"\begin{filecontents*}").unwrap();
  let end = with_copy.find(r"\usepackage{theapa}").unwrap();
  let without_copy = [&with_copy[..start], &with_copy[end..]].concat();
  let body = |source: &str| {
    let (log, xml) = convert_with(source, Some("ar5iv.sty"));
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    let xml = squash(&xml);
    let from = xml.find(r#"<p xml:id="p1.1">"#).unwrap();
    let to = xml.find("</bibliography>").unwrap();
    (log, xml[from..to].to_string())
  };
  let (log, ours) = body(with_copy);
  assert!(
    log.contains("Info:provide:theapa.sty"),
    "the copy was not read\n{log}"
  );
  assert_eq!(ours, body(&without_copy).1);
  let p = concat!(
    r#"<p xml:id="p1.1">A <cite class="ltx_citemacro_cite">(see e.g., <bibref bibrefs="a,b" separator=";" "#,
    r#"show="AuthorsPhrase1{}{}Year" yyseparator=","> <bibrefphrase>, </bibrefphrase> </bibref>)</cite>. "#,
    r#"B <cite class="ltx_citemacro_citet"><bibref bibrefs="a" separator="," show="Authors Phrase1{}{}YearPhrase2" "#,
    r#"yyseparator=","> <bibrefphrase>(</bibrefphrase> <bibrefphrase>, q)</bibrefphrase> </bibref></cite>. "#,
    r#"C <cite class="ltx_citemacro_citet"><bibref bibrefs="a,b" separator="," show="Authors Phrase1{}{}YearPhrase2" "#,
    r#"yyseparator=","> <bibrefphrase>(</bibrefphrase> <bibrefphrase>)</bibrefphrase> </bibref></cite>.</p>"#
  );
  assert!(ours.starts_with(p), "{p}\n{ours}");
  for entry in [
    r#"<tag role="year">2001</tag> <tag role="authors">Smith et al.</tag> <tag role="fullauthors">Smith, Jones, &amp; Doe</tag>"#,
    r#"<tag role="year">1999</tag> <tag role="authors">Roe</tag> <tag role="fullauthors">Roe</tag>"#,
  ] {
    assert!(ours.contains(entry), "{entry}\n{ours}");
  }
}
