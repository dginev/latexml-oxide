//! Batch 56ci: one asset included many times, as hwemoji's manual includes its 3,677-page `hwemoji-assets.pdf` ~7,800
//! times (`\hwemoji@insert`, hwemoji.sty:11): it resolves (divergence #230), each inclusion a graphic, without an Error.
//! That a conversion reads each page's box and size once is shown by `latexml_core`'s `util::image` tests `*_is_read_once`.
use latexml::util::test::check_requirements;

#[test]
fn repeated_inclusions_of_one_asset_all_show_it() {
  if !check_requirements(&["hwemoji-assets.pdf"]) {
    return; // no such asset on this TeX Live
  }
  let body: String = (1..=50)
    .map(|page| format!("\\includegraphics[page={page},height=1em]{{hwemoji-assets.pdf}}"))
    .collect();
  let tex = format!(
    "\\documentclass{{article}}\n\\usepackage{{graphicx}}\n\\begin{{document}}\n{body}\n\\end{{document}}\n"
  );
  let (stderr, xml) = super::perfect_kernel_batch46::convert_args(&tex, &[]);
  assert_eq!(super::error_count(&stderr), 0, "{stderr}");
  assert!(!stderr.contains("Fatal:"), "{stderr}");
  let graphics = latexml::util::test::xml_elements(&xml, "graphics", &[]);
  assert_eq!(graphics.len(), 50, "{xml}");
  let resolved = regex::Regex::new(r#"candidates="[^"]*/hwemoji-assets\.pdf""#).unwrap();
  for (graphic, page) in graphics.iter().zip(1..) {
    assert!(
      resolved.is_match(graphic) && graphic.contains(&format!("page={page},")),
      "page {page}: {graphic}"
    );
  }
}
