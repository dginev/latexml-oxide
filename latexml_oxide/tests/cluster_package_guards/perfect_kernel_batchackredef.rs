//! Red/green guards for batch ACKREDEF: a class that redefines revtex's `\acknowledgments` begin to a skip
//! (openjournal.cls:716-717 over revtex4-1) opens no `ltx:acknowledgements`, and the binding's end
//! (`end_acknowledgements`, latex_constructs sect04.rs) then passes silently, as revtex's `\par` end does
//! (revtex4-2.cls:6578-6588); Perl errs (KNOWN_PERL_ERRORS 1491). Repros in
//! `tools/perfect_kernel/repros/sectioning-frontmatter/acknowledgements/`.
use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

fn squash(xml: &str) -> String { xml.split_whitespace().collect::<Vec<_>>().join(" ") }

/// The squashed `<para …>…</para>` elements of the squashed XML, in document order.
fn paras(xml: &str) -> Vec<String> {
  let xml = squash(xml);
  let mut found = Vec::new();
  let mut rest = xml.as_str();
  while let Some(start) = rest.find("<para ") {
    let end = rest[start..].find("</para>").expect("closed para") + start + "</para>".len();
    found.push(rest[start..end].to_string());
    rest = &rest[end..];
  }
  found
}

fn repro(name: &str) -> String {
  std::fs::read_to_string(format!(
    "{}/../tools/perfect_kernel/repros/sectioning-frontmatter/acknowledgements/{name}.tex",
    env!("CARGO_MANIFEST_DIR")
  ))
  .expect("read repro")
}

/// revtex4-1 with the begin redefined (the openjournal.cls shape: 2605.05203, 2605.14065, 2606.04578, 2606.06270,
/// 2606.17270) and revtex4-2 with it redefined and used twice, under both spellings: no Error, no Warning, no
/// acknowledgements element, and every thanks a paragraph of section 1 after the class's skip. The text after an end
/// joins the thanks' paragraph, where pdflatex starts a new one (row ACKENDPAR).
#[test]
fn redefined_acknowledgments_begin_end_passes() {
  for (name, expected) in [
    ("revtex_redefined_begin_end_passes", vec![
      r#"<para xml:id="S1.p1"> <p>Body text.</p> </para>"#,
      r#"<para cssstyle="--ltx-skip-before:16.5pt" xml:id="S1.p2"> <p>We thank Anton for useful discussions. After the acknowledgements.</p> </para>"#,
    ]),
    ("revtex42_redefined_begin_twice", vec![
      r#"<para xml:id="S1.p1"> <p>Body text.</p> </para>"#,
      r#"<para cssstyle="--ltx-skip-before:16.5pt" xml:id="S1.p2"> <p>We thank Bea. Middle text.</p> </para>"#,
      r#"<para cssstyle="--ltx-skip-before:16.5pt" xml:id="S1.p3"> <p>We thank Cid. After both.</p> </para>"#,
    ]),
  ] {
    let (log, xml) = convert_with(&repro(name), None);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}: {log}"
    );
    assert!(!xml.contains("<acknowledgements"), "{name}: {xml}");
    assert_eq!(paras(&xml), expected, "{name}: {xml}");
  }
}
