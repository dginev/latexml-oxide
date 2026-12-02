//! Guards for HOISTRE: a package loaded inside a group keeps the meanings it re-binds there. OmniBus's `\bibitem` hook
//! loads natbib inside the first `thebibliography`, which had armed `\bibitem` in that frame; the package-load hoist
//! (`state::hoist_top_frame_package_load`) took only keys new to the frame, so natbib's `\let\bibitem` was popped at the
//! list's end and the next list's `\bibitem` ran the hook forever (arXiv 2006.04387, `Fatal:Timeout:Convert`;
//! OXIDIZED_DESIGN_DIVERGENCES #282, KNOWN_PERL_ERRORS #1367).

use latexml::util::test::{convert_with, error_count, warning_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/loader/",
      $name,
      ".tex"
    ))
  };
}

/// Each `<biblist>`'s bibitems, each as its key and its tags, `role=text`, in order.
fn biblists(xml: &str) -> Vec<Vec<(String, Vec<String>)>> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name("biblist"))
    .map(|list| {
      list
        .children()
        .filter(|n| n.has_tag_name("bibitem"))
        .map(|item| {
          let key = item.attribute("key").unwrap_or_default().to_string();
          let tags = item
            .descendants()
            .filter(|n| n.has_tag_name("tag"))
            .map(|tag| {
              let text: String = tag
                .descendants()
                .filter(|t| t.is_text())
                .filter_map(|t| t.text())
                .collect();
              format!("{}={}", tag.attribute("role").unwrap_or_default(), text)
            })
            .collect();
          (key, tags)
        })
        .collect()
    })
    .collect()
}

fn entry(key: &str, tags: &[&str]) -> Vec<(String, Vec<String>)> {
  vec![(
    key.to_string(),
    tags.iter().map(|t| t.to_string()).collect(),
  )]
}

/// Two lists of `[\protect\citeauthoryear…]` entries under a class that loads no natbib (kluwer[numreferences]):
/// natbib, loaded by the first list's `\bibitem`, keeps its `\bibitem` for the second; with a body citation before the
/// lists that loads nothing (2006.04387's shape, r2006/t4.tex) the same.
#[test]
fn batchhoistre_late_natbib_keeps_its_bibitem_past_the_list() {
  for (tex, cites) in [
    (repro!("late_natbib_keeps_its_bibitem_past_the_list"), 0),
    (
      repro!("late_natbib_keeps_its_bibitem_past_the_list_after_a_body_cite"),
      1,
    ),
  ] {
    let (stderr, xml) = convert_with(tex, None);
    assert_eq!(error_count(&stderr), 0, "{stderr}");
    assert_eq!(warning_count(&stderr), 0, "{stderr}");
    assert_eq!(
      xml.matches(r#"<cite class="ltx_citemacro_cite">"#).count(),
      cites,
      "{xml}"
    );
    assert_eq!(
      biblists(&xml),
      vec![
        entry("Str93", &[
          "number=1",
          "year=1993",
          "authors=Straccia",
          "fullauthors=Straccia",
          "refnum=Straccia (1993)",
          "key=Str93",
        ]),
        entry("jr", &[
          "number=1",
          "year=2010",
          "authors=Kr",
          "fullauthors=Kr",
          "refnum=Kr (2010)",
          "key=jr",
        ]),
      ],
      "{xml}"
    );
  }
}
