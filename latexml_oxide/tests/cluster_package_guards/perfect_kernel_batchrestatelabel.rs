//! RESTATELABEL: thmtools' `label=` key in a theorem's optional argument (thm-kv.sty:485-487) labels the theorem
//! through the literal `\label{<key>}` the package writes, read by the current `\label`. Under cleveref that `\label`
//! takes `[type]` first (cleveref.sty:68-82); an `Invocation` of it put the key in the type, so the theorem got an empty
//! label and a key with `_` a math error (KNOWN_PERL_ERRORS #285, #857; 1912.06110, 2012.14823, 2601.18602).
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The tags of the `n`-th theorem under cleveref.
fn theorem_tags(n: &str) -> String {
  format!(
    r#"<tags>
      <tag>Theorem {n}</tag>
      <tag role="creftype">theorem</tag>
      <tag role="creftypecap">Theorem</tag>
      <tag role="creftypeplural">theorems</tag>
      <tag role="creftypepluralcap">Theorems</tag>
      <tag role="refnum">{n}</tag>
      <tag role="typerefnum">Theorem {n}</tag>
    </tags>"#
  )
}

/// `[label=a,restate=b]` and `[name={Partly linear},label={ex:a_b}]` under cleveref: each theorem carries its key's
/// label and its creftype tags, the `\b*` restatement none (thm-restate.sty:135, :179-183), and every reference resolves
/// (pdflatex "See 1, theorem 1, 2.").
#[test]
fn thmtools_label_key_under_cleveref_labels_the_theorem() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/thmtools_label_key_under_cleveref.tex"
    ),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(
    !xml.contains(r#"labels="LABEL:""#) && !xml.contains("LABEL: "),
    "{xml}"
  );
  assert_element(
    &xml,
    "theorem",
    &[r#"xml:id="Thmtheorem1""#],
    &format!(
      r#"<theorem class="ltx_theorem_theorem" inlist="thm theorem:theorem" labels="LABEL:a LABEL:restatable:b" xml:id="Thmtheorem1">
    {}
    <title class="ltx_runin"><tag><text font="bold" xml:id="Thmtheorem1.1">Theorem 1</text></tag><text font="bold" xml:id="Thmtheorem1.2">.</text></title>
    <para xml:id="Thmtheorem1.p1">
      <p xml:id="Thmtheorem1.p1.1"><text font="italic" xml:id="Thmtheorem1.p1.1.1">A.</text></p>
    </para>
  </theorem>"#,
      theorem_tags("1")
    ),
  );
  assert_element(
    &xml,
    "theorem",
    &[r#"xml:id="Thmtheorem2""#],
    &format!(
      r#"<theorem class="ltx_theorem_theorem" inlist="thm theorem:theorem" labels="LABEL:ex:a_b" xml:id="Thmtheorem2">
    {}
    <title class="ltx_runin"><tag><text font="bold" xml:id="Thmtheorem2.1">Theorem 2</text></tag><text font="bold" xml:id="Thmtheorem2.2"> </text>(Partly linear)<text font="bold" xml:id="Thmtheorem2.3">.</text></title>
    <para xml:id="Thmtheorem2.p1">
      <p xml:id="Thmtheorem2.p1.1"><text font="italic" xml:id="Thmtheorem2.p1.1.1">B.</text></p>
    </para>
  </theorem>"#,
      theorem_tags("2")
    ),
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">See <ref labelref="LABEL:a"/>, <ref labelref="LABEL:a" show="creftype~creflabel"/>, <ref labelref="LABEL:ex:a_b"/>.</p>"#,
  );
  assert_element(
    &xml,
    "theorem",
    &[r#"xml:id="Thmtheoremx1""#],
    &format!(
      r#"<theorem class="ltx_theorem_theorem" inlist="thm theorem:theorem" xml:id="Thmtheoremx1">
    {}
    <title class="ltx_runin"><tag><text font="bold" xml:id="Thmtheoremx1.1">Theorem 1</text></tag><text font="bold" xml:id="Thmtheoremx1.2">.</text></title>
    <para xml:id="Thmtheoremx1.p1">
      <p xml:id="Thmtheoremx1.p1.1"><text font="italic" xml:id="Thmtheoremx1.p1.1.1">A.</text></p>
    </para>
  </theorem>"#,
      theorem_tags("1")
    ),
  );
}
