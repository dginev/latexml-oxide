//! Batch POSTLINKS: the links the post-processor makes lead to an id of the page. A reference in a toc copy
//! (`ltx:toccaption`, `ltx:toctitle`) notes no referrer beside its rendered twin (OD 1629, KNOWN_PERL_ERRORS 1734;
//! 2609.36371), and a glossary entry's id has no whitespace and is unique in the document (2307.12187).
use latexml::util::test::{
  check_requirements, error_count, loads, normalize_markup, warning_count, xml_elements,
};

use crate::{bibref_show::convert_html_with, glossary_refs_post::convert_html_pages};

const TOC_COPY: &str = include_str!(
  "../../../tools/perfect_kernel/repros/index-bib/toc_copy_reference_notes_no_referrer.tex"
);
const TOC_COPY_BIB: &str = include_str!(
  "../../../tools/perfect_kernel/repros/index-bib/toc_copy_reference_notes_no_referrer.bib"
);
const GLOSSARY_IDS: &str = include_str!(
  "../../../tools/perfect_kernel/repros/index-bib/glossary_entry_id_has_no_whitespace.tex"
);
const GLOSSARY_USER_TARGET: &str = include_str!(
  "../../../tools/perfect_kernel/repros/index-bib/glossary_entry_id_beside_a_user_target.tex"
);

/// The value of every `name="…"` attribute of the page, in order.
fn attribute_values(html: &str, name: &str) -> Vec<String> {
  let open = format!(" {name}=\"");
  html
    .split(open.as_str())
    .skip(1)
    .filter_map(|rest| rest.split('"').next())
    .map(|value| {
      value
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
    })
    .collect()
}

/// `%XX` escapes decoded (the HTML serializer escapes an `href`).
fn percent_decoded(text: &str) -> String {
  let bytes = text.as_bytes();
  let mut out = Vec::with_capacity(bytes.len());
  let mut i = 0;
  while i < bytes.len() {
    let hex = (bytes[i] == b'%')
      .then(|| text.get(i + 1..i + 3))
      .flatten()
      .and_then(|hex| u8::from_str_radix(hex, 16).ok());
    match hex {
      Some(byte) => {
        out.push(byte);
        i += 3;
      },
      None => {
        out.push(bytes[i]);
        i += 1;
      },
    }
  }
  String::from_utf8_lossy(&out).into_owned()
}

/// Every `href="#x"` of the page has an `id="x"`, no id holds whitespace, and no id is given twice.
#[track_caller]
fn assert_links_resolve(html: &str) {
  let ids = attribute_values(html, "id");
  for id in &ids {
    assert!(
      !id.contains(char::is_whitespace),
      "an id with whitespace: {id:?}\n{html}"
    );
    assert_eq!(
      ids.iter().filter(|other| *other == id).count(),
      1,
      "the id {id:?} is given twice\n{html}"
    );
  }
  for href in attribute_values(html, "href") {
    if let Some(target) = href.strip_prefix('#') {
      let target = percent_decoded(target);
      assert!(ids.contains(&target), "a dead link to {target:?}\n{html}");
    }
  }
}

/// With ids on, as the ar5iv preload sets them, each entry cited from one caption or heading has one "Cited by" item,
/// at an id of the page: the section's rendered title (base: also the dead `#S1.2` of its `ltx:toctitle`), the float
/// of a citation only in the short caption (base: the dead `#S1.F3.1`), the caption's own span (base: also the dead
/// span of the `ltx:toccaption`; for Table 2, under `\captionsetup{font=…}`, also the table). Figure 1's plain
/// caption is unchanged.
#[test]
fn a_toc_copy_notes_no_referrer() {
  if !check_requirements(&["caption.sty"]) {
    return;
  }
  let (stderr, html) = convert_html_with(
    TOC_COPY,
    &[("toc_copy_reference_notes_no_referrer.bib", TOC_COPY_BIB)],
    "--preload=[ids]latexml.sty",
  );
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_links_resolve(&html);
  let cited = |targets: &[(&str, &str, &str)]| {
    let links: Vec<String> = targets
      .iter()
      .map(|(id, title, tag)| {
        format!(
          r##"<a href="#{id}" title="{title}" class="ltx_ref"><span class="ltx_text ltx_ref_tag">{tag}</span></a>"##
        )
      })
      .collect();
    normalize_markup(&format!(
      r#"<span class="ltx_bibblock ltx_bib_cited">Cited by: {}.</span>"#,
      links.join(",")
    ))
  };
  let section = "In 1 Long l []";
  assert_eq!(
    xml_elements(&html, "span", &[r#"class="ltx_bibblock ltx_bib_cited""#]),
    [
      cited(&[("S1.1", "1 Long l []", "§1")]),
      cited(&[("S1.F3", section, "Figure 3")]),
      cited(&[("S1.F1", section, "Figure 1")]),
      cited(&[("S1.T2.2", section, "Table 2")]),
      cited(&[
        ("S1.T1.4", section, "Table 1"),
        ("S1.p1.1", "1 Long l []", "§1")
      ]),
      cited(&[("S1.T1.4", section, "Table 1")]),
      cited(&[("S1.F2.2.1", section, "Figure 2")]),
    ],
    "{html}"
  );
}

/// Keys `general relativity` and `generalrelativity` get two ids without whitespace, the second key keeping the id
/// it had; `élan` and `plain` keep theirs; every reference links to its entry, `phi` (its glossary is not printed)
/// to none, and `\glsadd` prints nothing. Base: `id="glo.main.general relativity"`.
#[test]
fn a_glossary_entry_id_has_no_whitespace() {
  if !check_requirements(loads::GLOSSARIES) {
    return;
  }
  let (stderr, pages) = convert_html_pages(GLOSSARY_IDS, &[], &["t.html"]);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_links_resolve(&pages[0]);
  let entry = |id: &str, name: &str| {
    normalize_markup(&format!(
      r#"<dt id="glo.main.{id}" class="ltx_glossaryentry ltx_list_main">{name}</dt>"#
    ))
  };
  assert_eq!(
    xml_elements(&pages[0], "dt", &[]),
    [
      entry("generalrelativitya", "general relativity"),
      entry("generalrelativity", "GR"),
      entry("plain", "plain"),
      entry("élan", "élan"),
    ],
    "{}",
    pages[0]
  );
  assert_eq!(
    xml_elements(&pages[0], "p", &[r#"class="ltx_p""#]),
    [normalize_markup(
      r##"<p class="ltx_p">Use <a href="#glo.main.generalrelativitya"><span title="theory of gravity" class="ltx_glossaryref">general relativity</span></a>, <a href="#glo.main.generalrelativity"><span title="the same, in one word" class="ltx_glossaryref">GR</span></a>, <a href="#glo.main.%C3%A9lan"><span title="vigour" class="ltx_glossaryref">élan</span></a>, <a href="#glo.main.plain"><span title="a plain key" class="ltx_glossaryref">Plain</span></a>, and <span title="The golden ratio" class="ltx_glossaryref">phi</span>.</p>"##
    )],
    "{}",
    pages[0]
  );
}

/// An author's `\hypertarget{glo.main.ledger}` beside the entry of the key `ledger`: the entry is `glo.main.ledgera`
/// and `\gls` links to it, `\hyperlink` to the author's target. Base: the page had `id="glo.main.ledger"` twice.
#[test]
fn a_glossary_entry_id_is_unique_beside_a_user_target() {
  if !check_requirements(loads::GLOSSARIES) {
    return;
  }
  let (stderr, pages) = convert_html_pages(GLOSSARY_USER_TARGET, &[], &["t.html"]);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_links_resolve(&pages[0]);
  assert_eq!(
    xml_elements(&pages[0], "dt", &[]),
    [normalize_markup(
      r#"<dt id="glo.main.ledgera" class="ltx_glossaryentry ltx_list_main">ledger</dt>"#
    )],
    "{}",
    pages[0]
  );
  assert_eq!(
    xml_elements(&pages[0], "p", &[r#"class="ltx_p""#]),
    [normalize_markup(
      r##"<p class="ltx_p"><a name="glo.main.ledger" id="glo.main.ledger" class="ltx_anchor">Target</a>. Use <a href="#glo.main.ledgera"><span title="A book of accounts" class="ltx_glossaryref">ledger</span></a>. Jump to <a href="#glo.main.ledger" title="Target" class="ltx_ref">target</a>.</p>"##
    )],
    "{}",
    pages[0]
  );
}
