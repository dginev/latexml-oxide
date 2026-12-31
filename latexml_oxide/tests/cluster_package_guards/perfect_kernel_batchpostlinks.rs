//! Batch POSTLINKS: the links the post-processor makes lead to an id of the page. A reference in a toc copy
//! (`ltx:toccaption`, `ltx:toctitle`) notes no referrer beside its rendered twin (OD 1629, KNOWN_PERL_ERRORS 1734;
//! 2609.36371).
use latexml::util::test::{
  check_requirements, error_count, normalize_markup, warning_count, xml_elements,
};

use crate::bibref_show::convert_html_with;

const TOC_COPY: &str = include_str!(
  "../../../tools/perfect_kernel/repros/index-bib/toc_copy_reference_notes_no_referrer.tex"
);
const TOC_COPY_BIB: &str = include_str!(
  "../../../tools/perfect_kernel/repros/index-bib/toc_copy_reference_notes_no_referrer.bib"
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
