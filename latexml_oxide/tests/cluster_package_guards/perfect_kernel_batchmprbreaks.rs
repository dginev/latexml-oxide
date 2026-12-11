//! Guards for MPRBREAKS: mathpartir's `{mathpar}` and `{mathparpagebreakable}` are one centred paragraph of
//! display-style rules under `\MathparBindings` (mathpartir.sty:70-100), where `\and`, `\par` and `\eqno` are breakable
//! space and `\\` a forced line break, so each rule is a formula of its own and the rules wrap at the column's width;
//! `\inferrule` lets `\and` be `\qquad` (:291) and stacks the rows its empty pieces (`\\\\`) end (:196-199). Repros
//! under `tools/perfect_kernel/repros/package-bindings/` (pdflatex reference text in each header). Witnesses
//! 2210.05420 (ar5iv issue 370), 2210.00758 (ar5iv issue 372).
use latexml::util::test::{convert_with, element_count, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $name,
      ".tex"
    ))
  };
}

/// The XML of a repro, which gives no Error and only the stub's one Warning.
fn xml_of(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert_eq!(
    log
      .lines()
      .filter(|l| l.starts_with("Warning:missing_file:mathpartir.sty"))
      .count(),
    1,
    "{log}"
  );
  xml
}

/// `element` with every formula in it shown as its `tex` in brackets, and each EM SPACE (`\mpr@andcr`'s 2em, two
/// between rules) as `{em}`.
fn shown(element: &str) -> String {
  let (mut out, mut rest) = (String::new(), element);
  while let Some(i) = rest.find("<Math ") {
    out.push_str(&rest[..i]);
    let math = &rest[i..];
    let tex = math
      .split("tex=\"")
      .nth(1)
      .and_then(|t| t.split('"').next())
      .unwrap_or("");
    out.push_str(&format!("[{tex}]"));
    let end = math
      .find("</Math>")
      .map_or(math.len(), |e| e + "</Math>".len());
    rest = &math[end..];
  }
  out.push_str(rest);
  out.replace('\u{2003}', "{em}")
}

/// Each centred paragraph of `xml` whole, [`shown`].
fn rule_lines(xml: &str) -> Vec<String> {
  xml_elements(xml, "p", &[r#"align="center""#])
    .iter()
    .map(|p| shown(p))
    .collect()
}

/// Three rules, the first with three `\\\\`-stacked premises: one centred paragraph of three formulas, the stacked
/// premises a one-column array of three rows over D, and no " and " (2210.05420 S4, 2210.00758 Fig. 1); five rules
/// (2210.05420 S4.Ex3 shape) are five formulas of that paragraph.
#[test]
fn mathpar_rules_are_formulas_of_one_paragraph() {
  let xml = xml_of(repro!("mathpartir_mathpar_rules_wrap"));
  assert_eq!(rule_lines(&xml), [concat!(
    r#"<p align="center" xml:id="p1.1">"#,
    r"[\displaystyle\frac{\begin{array}[]{c}AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\\&#10;",
    r"BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB\\&#10;CCCC\end{array}}{D}]",
    "{em}{em}",
    r"[\displaystyle\frac{EEEEEEEEEEEEEEEEEEEEEEEEEEEEEE}{F}]",
    "{em}{em}",
    r"[\displaystyle\frac{GGGGGGGGGGGGGGGGGGGGGGGGGGGGGG}{H}]</p>"
  )]);
  assert_eq!(element_count(&xml, "XMRow", &[]), 3, "{xml}");
  assert!(!xml.contains(" and "), "{xml}");
  let xml = xml_of(repro!("mathpartir_mathpar_five_rules_wrap"));
  let lines = rule_lines(&xml);
  assert_eq!(lines.len(), 1, "{xml}");
  assert_eq!(lines[0].matches("]{em}{em}[").count(), 4, "{xml}");
  assert_eq!(element_count(&xml, "Math", &[]), 5, "{xml}");
}

/// A break first, last or doubled sets no empty formula; `\\` is a line break, a blank line and `\eqno` are space;
/// `{mathparpagebreakable}` and an environment wrapping `{mathpar}` take the same bindings; an empty `{mathpar}`, or
/// one of breaks only, sets nothing (2210.05420 paper.tex:812-855).
#[test]
fn mathpar_breaks_set_no_empty_formula() {
  let xml = xml_of(repro!("mathpartir_mathpar_breaks"));
  assert_eq!(rule_lines(&xml), [
    concat!(
      r#"<p align="center" xml:id="p1.1">[\displaystyle\frac{a}{b}]{em}{em}[\displaystyle\frac{c}{d}]<break/>"#,
      r"[\displaystyle\frac{e}{f}]{em}{em}[\displaystyle\frac{g}{h}]<break/>[\displaystyle\frac{i}{j}]</p>"
    ),
    concat!(
      r#"<p align="center" xml:id="p2.1">[\displaystyle\frac{k}{l}]{em}{em}[\displaystyle\frac{m}{n}]<break/>"#,
      r"[\displaystyle\frac{o}{p}]{em}{em}[\displaystyle\frac{q}{r}]</p>"
    ),
    concat!(
      r#"<p align="center" xml:id="p3.1">[\displaystyle\frac{s}{t}]{em}{em}[\displaystyle\frac{u}{v}]{em}{em}"#,
      r"[\displaystyle(1)]</p>"
    ),
    r#"<p align="center" xml:id="p4.1">[\displaystyle\frac{w}{x}]{em}{em}[\displaystyle\frac{y}{z}]</p>"#,
  ]);
  assert_eq!(element_count(&xml, "equation", &[]), 0, "{xml}");
}

/// `\and` in a rule's premises (in or out of a `{mathpar}`) and in a group of a `{mathpar}` is a `\qquad` in that
/// formula; between authors it stays the kernel's.
#[test]
fn inferrule_and_is_qquad() {
  let xml = xml_of(repro!("mathpartir_inferrule_and_qquad"));
  assert_eq!(rule_lines(&xml), [concat!(
    r#"<p align="center" xml:id="p1.1">[\displaystyle\frac{a\qquad b}{c}]{em}{em}[\displaystyle{x\qquad y}]{em}{em}"#,
    r"[\displaystyle\frac{p}{q}]</p>"
  )]);
  let inline: Vec<String> = xml_elements(&xml, "p", &[r#"xml:id="p2.1""#])
    .iter()
    .map(|p| shown(p))
    .collect();
  // (in text style `\qquad` is the 16.4pt of the script font's 2em)
  assert_eq!(inline, [
    r#"<p xml:id="p2.1">Inline [\frac{m\hskip 16.38895ptn}{o}] rule.</p>"#
  ]);
  assert_eq!(
    element_count(&xml, "creator", &[r#"role="author""#]),
    2,
    "{xml}"
  );
  assert!(!xml.contains(" and "), "{xml}");
}

/// `\\\\` stacks a rule's premises or conclusion as a one-column array; `\\ \\` stays one row; a leading or trailing
/// `\\\\` adds no row; nested and starred rules stack too.
#[test]
fn inferrule_empty_piece_stacks_rows() {
  let xml = xml_of(repro!("mathpartir_stacked_premise_rows"));
  assert_eq!(rule_lines(&xml), [concat!(
    r#"<p align="center" xml:id="p1.1">"#,
    r"[\displaystyle\frac{\begin{array}[]{c}a\\&#10;b\quad c\end{array}}{\begin{array}[]{c}d\\&#10;e\end{array}}",
    r"\quad\textsc{Lab}]{em}{em}[\displaystyle\frac{p\quad\quad q}{r}]{em}{em}[\displaystyle\frac{s}{t}]{em}{em}",
    r"[\displaystyle\frac{\frac{\begin{array}[]{c}a\\&#10;b\end{array}}{c}\quad d}{e}]{em}{em}",
    r"[\displaystyle\frac{\begin{array}[]{c}d\\&#10;e\end{array}}{f}\quad\textsc{R}]{em}{em}",
    r"[\displaystyle\textsc{L}\quad\frac{g}{\begin{array}[]{c}h\\&#10;i\end{array}}]</p>"
  )]);
}
