//! Red/green guards for batch TACTHMNUM: tac.cls's theorems are its sectioning headings (tac.cls:153-204, `\state` a
//! `\subsection`), so they number with the sections the level switches name, and the sections after them count them.
//! Each guard asserts the diagnostics by count and every `<tags>` element in document order.
use latexml::util::test::{convert_with, xml_elements};

use super::perfect_kernel_batch46::{convert_html_with, error_count, warning_count};

/// tac.cls:153-163 and :177-188: at the default level a theorem steps the subsection counter ("1.2. Definition.",
/// the next subsection "1.4"), `\newtheorem{thm}[theorem]{Theorem}[section]` drops both counters, and
/// `\thirdleveltheorems` in the body re-declares the class's and the paper's theorems on the subsubsection counter
/// ("1.5.1. Lemma."). The `\cref` text is cleveref's type and that number (pdflatex "Lemma 1.5.1, Theorem 1.5.2").
/// Witnesses 2202.12012, 2407.21129, 0708.1921. Repro class-bindings/tac_theorems_number_as_sections.
#[test]
fn tac_theorems_number_as_sections() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/tac_theorems_number_as_sections.tex"
  );
  let (stderr, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_eq!(xml_elements(&xml, "tags", &[]), vec![
    r#"<tags><tag>1</tag><tag role="autoref">section 1<text xml:id="S1.1"/></tag><tag role="creftype">Section</tag><tag role="creftypecap">Section</tag><tag role="creftypeplural">Sections</tag><tag role="creftypepluralcap">Sections</tag><tag role="refnum">1</tag><tag role="typerefnum">§1</tag></tags>"#,
    r#"<tags><tag>1.1</tag><tag role="autoref">subsection 1.1<text xml:id="S1.SS1.1"/></tag><tag role="creftype">Section</tag><tag role="creftypecap">Section</tag><tag role="creftypeplural">Sections</tag><tag role="creftypepluralcap">Sections</tag><tag role="refnum">1.1</tag><tag role="typerefnum">§1.1</tag></tags>"#,
    r#"<tags><tag>Definition 1.2</tag><tag role="autoref">subsection 1.2<text xml:id="S1.SS2.1"/></tag><tag role="creftype">Definition</tag><tag role="creftypecap">Definition</tag><tag role="creftypeplural">Definitions</tag><tag role="creftypepluralcap">Definitions</tag><tag role="refnum">1.2</tag><tag role="typerefnum">Definition 1.2</tag></tags>"#,
    r#"<tags><tag>Remark 1.3</tag><tag role="autoref">subsection 1.3<text xml:id="S1.SS3.1"/></tag><tag role="creftype">Remark</tag><tag role="creftypecap">Remark</tag><tag role="refnum">1.3</tag><tag role="typerefnum">Remark 1.3</tag></tags>"#,
    r#"<tags><tag>1.4</tag><tag role="autoref">subsection 1.4<text xml:id="S1.SS4.1"/></tag><tag role="creftype">Section</tag><tag role="creftypecap">Section</tag><tag role="creftypeplural">Sections</tag><tag role="creftypepluralcap">Sections</tag><tag role="refnum">1.4</tag><tag role="typerefnum">§1.4</tag></tags>"#,
    r#"<tags><tag>Theorem 1.5</tag><tag role="autoref">subsection 1.5<text xml:id="S1.SS5.1"/></tag><tag role="creftype">Theorem</tag><tag role="creftypecap">Theorem</tag><tag role="refnum">1.5</tag><tag role="typerefnum">Theorem 1.5</tag></tags>"#,
    r#"<tags><tag>Lemma 1.5.1</tag><tag role="autoref">subsubsection 1.5.1<text xml:id="S1.SS5.SSS1.1"/></tag><tag role="creftype">Lemma</tag><tag role="creftypecap">Lemma</tag><tag role="creftypeplural">Lemmas</tag><tag role="creftypepluralcap">Lemmas</tag><tag role="refnum">1.5.1</tag><tag role="typerefnum">Lemma 1.5.1</tag></tags>"#,
    r#"<tags><tag>Theorem 1.5.2</tag><tag role="autoref">subsubsection 1.5.2<text xml:id="S1.SS5.SSS2.1"/></tag><tag role="creftype">Theorem</tag><tag role="creftypecap">Theorem</tag><tag role="refnum">1.5.2</tag><tag role="typerefnum">Theorem 1.5.2</tag><tag role="creftypeplural">Theorems</tag><tag role="creftypepluralcap">Theorems</tag></tags>"#,
    r#"<tags><tag>1.5.3</tag><tag role="autoref">subsubsection 1.5.3<text xml:id="S1.SS5.SSS3.1"/></tag><tag role="creftype">Section</tag><tag role="creftypecap">Section</tag><tag role="creftypeplural">Sections</tag><tag role="creftypepluralcap">Sections</tag><tag role="refnum">1.5.3</tag><tag role="typerefnum">§1.5.3</tag></tags>"#,
  ]);
  let (stderr, html) = convert_html_with(tex, "--preload=ar5iv.sty");
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_eq!(xml_elements(&html, "p", &["id=\"S1.SS5.SSS3.p1.1\""]), [
    r##"<p class="ltx_p" id="S1.SS5.SSS3.p1.1">See <a class="ltx_ref" href="#S1.SS2" title="1.2. Definition. ‣ 1.1 Sub ‣ 1 One"><span class="ltx_text ltx_ref_tag">1.2</span></a>, <a class="ltx_ref" href="#S1.SS3" title="1.3. Remark. ‣ 1.1 Sub ‣ 1 One"><span class="ltx_text ltx_ref_tag">1.3</span></a>, <a class="ltx_ref" href="#S1.SS4" title="1.4 Next ‣ 1 One"><span class="ltx_text ltx_ref_tag">1.4</span></a>, <a class="ltx_ref" href="#S1.SS5" title="1.5. Theorem. ‣ 1.4 Next ‣ 1 One"><span class="ltx_text ltx_ref_tag">1.5</span></a>, <a class="ltx_ref" href="#S1.SS5.SSS1" title="1.5.1. Lemma. ‣ 1.4 Next ‣ 1 One"><span class="ltx_text ltx_ref_tag">Lemma</span> <span class="ltx_text ltx_ref_tag">1.5.1</span></a>, <a class="ltx_ref" href="#S1.SS5.SSS2" title="1.5.2. Theorem. ‣ 1.4 Next ‣ 1 One"><span class="ltx_text ltx_ref_tag">Theorem</span> <span class="ltx_text ltx_ref_tag">1.5.2</span></a> and <a class="ltx_ref" href="#S1.SS5.SSS3" title="1.5.3 After ‣ 1.4 Next ‣ 1 One"><span class="ltx_text ltx_ref_tag">1.5.3</span></a>.</p>"##
  ]);
}

/// tac.cls:166-173 `\firstleveltheorems`: `\state` is a `\section` and `\staterm` (the class's `\newtheoremrm` set) a
/// `\subsubsection`, so "2. Theorem.", "2.0.1. Remark." and the next section "3" (pdflatex). The one switch whose two
/// levels differ. Repro class-bindings/tac_firstleveltheorems_split_the_levels.
#[test]
fn tac_firstleveltheorems_split_the_levels() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/tac_firstleveltheorems_split_the_levels.tex"
  );
  let (stderr, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_eq!(xml_elements(&xml, "tags", &[]), vec![
    r#"<tags><tag>1</tag><tag role="autoref">section 1<text xml:id="S1.1"/></tag><tag role="refnum">1</tag><tag role="typerefnum">§1</tag></tags>"#,
    r#"<tags><tag>Theorem 2</tag><tag role="autoref">Theorem 2<text xml:id="S2.1"/></tag><tag role="refnum">2</tag><tag role="typerefnum">Theorem 2</tag></tags>"#,
    r#"<tags><tag>Remark 2.0.1</tag><tag role="autoref">subsubsection 2.0.1<text xml:id="S2.SS0.SSS1.1"/></tag><tag role="refnum">2.0.1</tag><tag role="typerefnum">Remark 2.0.1</tag></tags>"#,
    r#"<tags><tag>3</tag><tag role="autoref">section 3<text xml:id="S3.1"/></tag><tag role="refnum">3</tag><tag role="typerefnum">§3</tag></tags>"#,
  ]);
}
