//! Guards for MPRBREAKS: mathpartir's `{mathpar}` and `{mathparpagebreakable}` are one centred paragraph of
//! display-style rules under `\MathparBindings` (mathpartir.sty:70-100), where `\and`, `\par` and `\eqno` are breakable
//! space and `\\` a forced line break, so each rule is a formula of its own and the rules wrap at the column's width;
//! `\inferrule` lets `\and` be `\qquad` (:291) and stacks the rows its empty pieces (`\\\\`) end (:196-199). Repros
//! under `tools/perfect_kernel/repros/package-bindings/` (pdflatex reference text in each header). Witnesses
//! 2210.05420 (ar5iv issue 370), 2210.00758 (ar5iv issue 372). The body is one formula and one group (round 1):
//! 2609.16389, 1811.02440.
use latexml::util::test::{convert_with, element_count, xml_elements};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::{creators, text},
};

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
    r"[\displaystyle\frac{\begin{array}[]{c}\displaystyle AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\\&#10;",
    r"\displaystyle BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB\\&#10;\displaystyle CCCC\end{array}}{\displaystyle D}]",
    "{em}{em}",
    r"[\displaystyle\frac{\displaystyle EEEEEEEEEEEEEEEEEEEEEEEEEEEEEE}{\displaystyle F}]",
    "{em}{em}",
    r"[\displaystyle\frac{\displaystyle GGGGGGGGGGGGGGGGGGGGGGGGGGGGGG}{\displaystyle H}]</p>"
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
/// one of breaks only, sets nothing (2210.05420 paper.tex:812-855); `\par` in a brace group is space in it.
#[test]
fn mathpar_breaks_set_no_empty_formula() {
  let xml = xml_of(repro!("mathpartir_mathpar_breaks"));
  assert_eq!(rule_lines(&xml), [
    concat!(
      r#"<p align="center" xml:id="p1.1">[\displaystyle\frac{\displaystyle a}{\displaystyle b}]{em}{em}[\displaystyle\frac{\displaystyle c}{\displaystyle d}]<break/>"#,
      r"[\displaystyle\frac{\displaystyle e}{\displaystyle f}]{em}{em}[\displaystyle\frac{\displaystyle g}{\displaystyle h}]<break/>[\displaystyle\frac{\displaystyle i}{\displaystyle j}]</p>"
    ),
    concat!(
      r#"<p align="center" xml:id="p2.1">[\displaystyle\frac{\displaystyle k}{\displaystyle l}]{em}{em}[\displaystyle\frac{\displaystyle m}{\displaystyle n}]<break/>"#,
      r"[\displaystyle\frac{\displaystyle o}{\displaystyle p}]{em}{em}[\displaystyle\frac{\displaystyle q}{\displaystyle r}]</p>"
    ),
    concat!(
      r#"<p align="center" xml:id="p3.1">[\displaystyle\frac{\displaystyle s}{\displaystyle t}]{em}{em}[\displaystyle\frac{\displaystyle u}{\displaystyle v}]{em}{em}"#,
      r"[\displaystyle(1)]</p>"
    ),
    r#"<p align="center" xml:id="p4.1">[\displaystyle\frac{\displaystyle w}{\displaystyle x}]{em}{em}[\displaystyle\frac{\displaystyle y}{\displaystyle z}]</p>"#,
    r#"<p align="center" xml:id="p5.1">[\displaystyle\frac{\displaystyle a}{\displaystyle b}]<break/>[\displaystyle{u\qquad v}]</p>"#,
  ]);
  assert_eq!(element_count(&xml, "equation", &[]), 0, "{xml}");
}

/// `\and` in a rule's premises (in or out of a `{mathpar}`) and in a group of a `{mathpar}` is a `\qquad` in that
/// formula, space between the pieces it parses as fragments; between authors it stays the kernel's.
#[test]
fn inferrule_and_is_qquad() {
  let xml = xml_of(repro!("mathpartir_inferrule_and_qquad"));
  assert_eq!(rule_lines(&xml), [concat!(
    r#"<p align="center" xml:id="p1.1">[\displaystyle\frac{\displaystyle a\qquad b}{\displaystyle c}]{em}{em}[\displaystyle{x\qquad y}]{em}{em}"#,
    r"[\displaystyle\frac{\displaystyle p}{\displaystyle q}]</p>"
  )]);
  let inline = xml_elements(&xml, "p", &[r#"xml:id="p2.1""#]);
  assert_eq!(inline.len(), 1, "{xml}");
  assert_eq!(text(&inline[0]), "Inline m n o rule.");
  // the parser's reading: m and n two fragments, the hint between them no operand
  let math = xml_elements(&inline[0], "Math", &[]);
  assert_eq!(math.len(), 1, "{xml}");
  let reading = math[0]
    .split(" text=\"")
    .nth(1)
    .and_then(|t| t.split('"').next());
  assert_eq!(reading, Some("fragments@(m, n) / o"), "{xml}");
  assert_eq!(creators(&xml), [vec!["Ann".to_string()], vec![
    "Bob".to_string()
  ]]);
  assert!(!xml.contains(" and "), "{xml}");
}

/// `\\\\` stacks a rule's premises or conclusion as a one-column array; `\\ \\` stays one row; a leading or trailing
/// `\\\\` adds no row; nested and starred rules stack too.
#[test]
fn inferrule_empty_piece_stacks_rows() {
  let xml = xml_of(repro!("mathpartir_stacked_premise_rows"));
  assert_eq!(rule_lines(&xml), [concat!(
    r#"<p align="center" xml:id="p1.1">"#,
    r"[\displaystyle\begin{array}[b]{@{}l@{}}\hbox{\small\small{Lab}}\\&#10;\displaystyle\frac{\begin{array}[]{c}",
    r"\displaystyle a\\&#10;\displaystyle b\qquad c\end{array}}{\begin{array}[]{c}\displaystyle d\\&#10;\displaystyle e",
    r"\end{array}}\end{array}]{em}{em}[\displaystyle\frac{\displaystyle p\qquad\qquad q}{\displaystyle r}]{em}{em}",
    r"[\displaystyle\frac{\displaystyle s}{\displaystyle t}]{em}{em}",
    r"[\displaystyle\frac{\displaystyle\frac{\begin{array}[]{c}\displaystyle a\\&#10;\displaystyle b\end{array}}",
    r"{\displaystyle c}\qquad d}{\displaystyle e}]{em}{em}",
    r"[\displaystyle\frac{\begin{array}[]{c}\displaystyle d\\&#10;\displaystyle e\end{array}}{\displaystyle f}",
    r"\quad\hbox{\small\small{R}}]{em}{em}",
    r"[\displaystyle\hbox{\small\small{L}}\quad\frac{\displaystyle g}{\begin{array}[]{c}\displaystyle h\\&#10;",
    r"\displaystyle i\end{array}}]</p>"
  )]);
}

/// The body is one formula, so one group (mathpartir.sty:80-85): a `\newcommand` between two rules (2609.16389), a
/// `\def` and a `\let` hold in the rules after them and not after `\end{mathpar}`; a math style and a font switch
/// carry to the next formulas (z bold), while a rule is display style wherever it stands (mathpartir.sty:244-245: c/d
/// at full size in pdflatex; MPRLAYOUT).
#[test]
fn mathpar_body_is_one_group() {
  let xml = xml_of(repro!("mathpartir_mathpar_one_group"));
  assert_eq!(rule_lines(&xml), [
    concat!(
      r#"<p align="center" xml:id="p1.1">[\displaystyle\frac{\displaystyle a}{\displaystyle b}]{em}{em}"#,
      r"[\displaystyle\frac{\displaystyle g_{s}}{\displaystyle c}\quad\hbox{\small\small{Fence}}]{em}{em}",
      r"[\displaystyle\frac{\displaystyle y_{1}}{\displaystyle g_{s}}]</p>"
    ),
    concat!(
      r#"<p align="center" xml:id="p2.2">[\displaystyle\scriptstyle\displaystyle\frac{\displaystyle a}{\displaystyle b}]"#,
      r"{em}{em}[\scriptstyle\displaystyle\frac{\displaystyle c}{\displaystyle d}]<break/>",
      r"[\scriptstyle\textstyle\displaystyle\frac{\displaystyle e}{\displaystyle f}]</p>"
    ),
    concat!(
      r#"<p align="center" xml:id="p2.3">[\displaystyle\mathbf{x}]{em}{em}[\displaystyle\bf y]{em}{em}"#,
      r"[\displaystyle z]</p>"
    ),
  ]);
  assert_eq!(xml_elements(&xml, "p", &[r#"xml:id="p2.1""#]), [
    r#"<p xml:id="p2.1">After: undefined.</p>"#
  ]);
  assert_eq!(xml_elements(&xml, "XMApp", &[r#"xml:id="p2.m2.1.1""#]), [
    concat!(
      r#"<XMApp xml:id="p2.m2.1.1"><XMTok mathstyle="display" meaning="divide" role="FRACOP"/>"#,
      r#"<XMTok font="italic" role="UNKNOWN">c</XMTok>"#,
      r#"<XMTok font="italic" role="UNKNOWN">d</XMTok></XMApp>"#
    )
  ]);
  assert_eq!(xml_elements(&xml, "XMath", &[r#"xml:id="p2.m6.1""#]), [
    r#"<XMath xml:id="p2.m6.1"><XMTok font="bold" role="UNKNOWN">z</XMTok></XMath>"#
  ]);
}

/// `\par` is `\mpr@andcr` in the whole formula: a blank line in an environment of the body (a `\NewEnviron`'s, as
/// 1811.02440's `{longonly}`) and `\and` there are space between rules, the environment no group of the formula;
/// `\and` in an array cell is space in its rule; `\par` in an `\mbox` and `\and` in a `\boxed` (an argument of the
/// formula, which the split leaves whole) are space in the box.
#[test]
fn mathpar_par_in_groups_is_space() {
  let xml = xml_of(repro!("mathpartir_mathpar_par_in_groups"));
  assert_eq!(rule_lines(&xml), [
    concat!(
      r#"<p align="center" xml:id="p1.1">[\displaystyle\frac{\displaystyle a}{\displaystyle b}\frac{\displaystyle g}{\displaystyle h}]{em}{em}"#,
      r"[\displaystyle\frac{\displaystyle i}{\displaystyle j}\frac{\displaystyle k}{\displaystyle l}]</p>"
    ),
    concat!(
      r#"<p align="center" xml:id="p2.1">[\displaystyle 1\leq b]{em}{em}[\displaystyle A+A\leq b]<break/>"#,
      r"[\displaystyle\frac{}{\displaystyle\Gamma\vdash t:b}\quad\hbox{\small\small{I}}]{em}{em}",
      r"[\displaystyle\frac{\displaystyle\Gamma\vdash V:b\qquad\Gamma\vdash E:T}{\displaystyle\Gamma\vdash V:T}\quad\hbox{\small\small{E}}]<break/>",
      r"[\displaystyle x\leq y]{em}{em}[\displaystyle y\leq z]<break/>[\displaystyle\frac{\displaystyle m}{\displaystyle n}]</p>"
    ),
    concat!(
      r#"<p align="center" xml:id="p3.1">[\displaystyle\frac{\displaystyle a}{\displaystyle b}]{em}{em}"#,
      r"[\displaystyle\begin{array}[]{c}p\\&#10;q\qquad r\end{array}]</p>"
    ),
    concat!(
      r#"<p align="center" xml:id="p4.1">[\displaystyle\frac{\displaystyle s}{\displaystyle t}]{em}{em}"#,
      r#"<text class="ltx_markedasmath" xml:id="p4.1.1">p{em}{em}q</text>{em}{em}[\displaystyle\boxed{x\qquad y}]</p>"#
    ),
  ]);
}

/// A tabular or a paragraph box in a rule restores `\par` (`\@array`'s, latex.ltx:16577; `\@arrayparboxrestore`'s and
/// `\@parboxrestore`'s `\@@par`, :16272-16288): nothing in a tabular cell and in an `\mbox` of a cell or of a parbox's
/// or minipage's paragraph, a paragraph end in a p cell and a parbox; a `{mathpar}` in such a box rebinds it (space).
#[test]
fn mathpar_par_restored_in_tabular_and_parbox() {
  let xml = xml_of(repro!("mathpartir_mathpar_par_restored"));
  assert_eq!(xml_elements(&xml, "text", &[]), [
    r#"<text xml:id="p1.1.1.1.1.1">aabb</text>"#,
    r#"<text xml:id="p1.1.1.2.1.1">cc</text>"#,
    r#"<text xml:id="p2.1.1.1.1.1">ffgg</text>"#,
    r#"<text xml:id="p2.1.2.1.1">iijj</text>"#,
    r#"<text xml:id="p3.1.1.1.1">nnoo</text>"#,
    "<text class=\"ltx_markedasmath\" xml:id=\"p4.1.1.1.1.1.1\">pp\u{2003}\u{2003}qq</text>",
  ]);
  assert_eq!(
    xml_elements(&xml, "inline-block", &[r#"width="56.9pt""#]),
    [
      r#"<inline-block vattach="top" width="56.9pt" xml:id="p1.1.2.1.1.1"><p xml:id="p1.1.2.1.1.1.1">dd</p><p xml:id="p1.1.2.1.1.1.2">ee</p></inline-block>"#
    ]
  );
  assert_eq!(
    xml_elements(&xml, "inline-block", &[r#"width="85.4pt""#]),
    [
      r#"<inline-block class="ltx_markedasmath ltx_parbox" vattach="middle" width="85.4pt" xml:id="p2.1.2"><p xml:id="p2.1.2.1">hh <text xml:id="p2.1.2.1.1">iijj</text> kk</p><p xml:id="p2.1.2.2">ll</p></inline-block>"#,
      r#"<inline-block class="ltx_markedasmath ltx_minipage" vattach="middle" width="85.4pt" xml:id="p3.1.1"><p xml:id="p3.1.1.1">mm <text xml:id="p3.1.1.1.1">nnoo</text></p></inline-block>"#,
    ]
  );
  assert_eq!(element_count(&xml, "Math", &[]), 4, "{xml}");
}

/// mathpartir's `\\` reads no `[dim]` (mathpartir.sty:133-146), so a piece starting with `[` after `\\ ` or `\\\\ `,
/// or a premise or conclusion starting with it, keeps its brackets; the stacked rows' `\\` takes none of them as its
/// spacing (2010.14166 `\\\\ [x : A, …]`, 2604.22210 `\\\\ [N_{…}(ret)]^{…}_{…}`). Every bracketed text, in order.
#[test]
fn inferrule_rows_keep_bracketed_text() {
  let xml = xml_of(repro!("mathpartir_stacked_rows_bracket_text"));
  let tokens: Vec<String> = xml_elements(&xml, "XMTok", &[])
    .iter()
    .map(|t| text(t))
    .filter(|t| !t.is_empty())
    .collect();
  let mut bracketed = Vec::new();
  let mut tokens = tokens.iter();
  while tokens.any(|t| t == "[") {
    let inside: Vec<&str> = tokens
      .by_ref()
      .take_while(|t| *t != "]")
      .map(String::as_str)
      .collect();
    bracketed.push(inside.join(" "));
  }
  assert_eq!(
    bracketed,
    ["a", "b", "c", "d", "e", "f", "g", "\u{2062} N 1 ( r )"],
    "{xml}"
  );
}
