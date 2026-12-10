//! Red/green guards for batch TCILATEXAMS: tcilatex.tex 2.5's last section (:719-1161, `<04 SEP 96>`) — the `\Q…`
//! fractions, `\stackunder`, `\Sb … \endSb`/`\Sp … \endSp`, `\overarrow`/`\underarrow` — is defined whatever was
//! loaded before `\input{tcilatex}` (DG 2026-12-09; OXIDIZED_DESIGN_DIVERGENCES #1278). Each guard converts its repro
//! under `tools/perfect_kernel/repros/package-bindings/` (pdflatex-checked with the shipped 2.5 copy; the amsmath-first
//! one against 0705.4556's arXiv PDF) and asserts every formula's source and reading in order.
use latexml::util::test::{convert_files_with, convert_with, element_count};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $path
    ))
  };
}

/// Convert `tex`: 0 errors, 0 warnings; the XML.
fn convert_clean(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml
}

/// Every top-level formula in document order: its `tex` and its `text` (the parser's reading).
fn formulas(xml: &str) -> Vec<(String, String)> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name("Math"))
    .map(|n| {
      (
        n.attribute("tex").unwrap_or_default().to_string(),
        n.attribute("text").unwrap_or_default().to_string(),
      )
    })
    .collect()
}

/// An element's markup without its `xml:id`/`idref` attributes: the two documents number their formulas apart.
fn without_ids(node: roxmltree::Node) -> String {
  if node.is_text() {
    return node.text().unwrap_or_default().trim().to_string();
  }
  let attrs: Vec<String> = node
    .attributes()
    .filter(|a| a.name() != "id" && a.name() != "idref")
    .map(|a| format!("{}={}", a.name(), a.value()))
    .collect();
  let children: Vec<String> = node
    .children()
    .map(without_ids)
    .filter(|c| !c.is_empty())
    .collect();
  format!(
    "<{} {}>{}</>",
    node.tag_name().name(),
    attrs.join(" "),
    children.join("")
  )
}

#[track_caller]
fn assert_formulas(xml: &str, expected: &[(&str, &str)]) {
  let found = formulas(xml);
  let found: Vec<(&str, &str)> = found
    .iter()
    .map(|(t, r)| (t.as_str(), r.as_str()))
    .collect();
  assert_eq!(found, expected, "{xml}");
}

/// Every generalized fraction in document order: its style and rule thickness, and the delimiters of the wrap around
/// it (`-` none).
fn fractions(xml: &str) -> Vec<String> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name("XMTok") && n.attribute("role") == Some("FRACOP"))
    .map(|op| {
      let app = op.parent().expect("the fraction's XMApp");
      let wrap = app.parent().filter(|w| w.has_tag_name("XMWrap"));
      let delim = |role: &str| {
        wrap
          .and_then(|w| {
            w.children()
              .find(|c| c.has_tag_name("XMTok") && c.attribute("role") == Some(role))
          })
          .and_then(|t| t.text())
          .unwrap_or("-")
          .to_string()
      };
      format!(
        "{} {} {} {}",
        op.attribute("mathstyle").unwrap_or("-"),
        op.attribute("thickness").unwrap_or("-"),
        delim("OPEN"),
        delim("CLOSE")
      )
    })
    .collect()
}

/// tcilatex.tex 2.5 :859-870, :921-937, :986 (no amsmath loaded): every `\Q…` fraction form, `\stackunder`,
/// `\overarrow`/`\underarrow`, beside the section's AMS names, which stay amsmath's (cond-mat0001144, hep-th0109212,
/// 1108.5392, 0705.4556).
#[test]
fn tcilatex_ams_section_forms() {
  let xml = convert_clean(repro!("tcilatex_ams_section_forms.tex"));
  assert_formulas(&xml, &[
    ("{a\\atop b}", "a FRACOP b"),
    ("{\\textstyle{a\\atop b}}", "a FRACOP b"),
    ("{\\displaystyle{a\\atop b}}", "a FRACOP b"),
    ("{a\\above 1.0ptb}", "a / b"),
    ("{\\textstyle{a\\above 1.0ptb}}", "a / b"),
    ("{\\displaystyle{a\\above 1.0ptb}}", "a / b"),
    ("{a\\overwithdelims( )b}", "a / b"),
    ("{\\textstyle{a\\overwithdelims[ ]b}}", "a / b"),
    ("{\\displaystyle{a\\overwithdelims\\{ \\}b}}", "a / b"),
    ("{a\\atopwithdelims( )b}", "a FRACOP b"),
    ("{\\textstyle{a\\atopwithdelims. .b}}", "a FRACOP b"),
    ("{\\displaystyle{a\\atopwithdelims| |b}}", "a FRACOP b"),
    ("{a\\abovewithdelims( ) 2.0ptb}", "a / b"),
    ("{\\textstyle{a\\abovewithdelims[ ] 2.0ptb}}", "a / b"),
    (
      "{\\displaystyle{a\\abovewithdelims\\langle \\rangle 2.0ptb}}",
      "a / b",
    ),
    ("x\\mathrel{\\mathop{=}\\limits_{k}}y", "x = _ k y"),
    ("\\overrightarrow{AB}", "overrightarrow@(A * B)"),
    ("\\underrightarrow{CD}", "underrightarrow@(C * D)"),
    ("\\projlim_{k}A_{k}", "(projective-limit _ k)@(A _ k)"),
    ("\\varinjlim B", "injective-limit@(B)"),
    ("\\varprojlim C", "projective-limit@(C)"),
    ("\\varliminf D", "limit-infimum@(D)"),
    ("\\varlimsup E", "limit-supremum@(E)"),
    ("\\injlim F", "injective-limit@(F)"),
    (
      "\\dbinom{n}{k}+\\tbinom{n}{k}",
      "binomial@(n, k) + binomial@(n, k)",
    ),
    ("\\iint f", "double-integral@(f)"),
  ]);
}

/// amsmath loaded before `\input{tcilatex}` (0705.4556: amsmath at line 6, `\QATOP{n}{2}` at 667, typeset in its
/// arXiv PDF, eq. (2.3)): the section's names are defined as without amsmath, where 2.5's guard :709-718 ends the
/// file; `\dfrac`, `\tfrac`, `\binom`, `\dbinom` stay amsmath's, the formula the same as amsmath alone makes.
#[test]
fn tcilatex_ams_section_after_amsmath() {
  let xml = convert_clean(repro!("tcilatex_ams_section_after_amsmath.tex"));
  assert_formulas(&xml, &[
    ("(-1)^{\\left({n\\atop 2}\\right)}", "(- 1) ^ (n FRACOP 2)"),
    (
      "a\\mathrel{\\mathop{\\longrightarrow}\\limits_{k}}b",
      "a longrightarrow _ k b",
    ),
    (
      "\\dfrac{a}{b}+\\tfrac{c}{d}+\\binom{n}{k}+\\dbinom{n}{k}",
      "a / b + c / d + binomial@(n, k) + binomial@(n, k)",
    ),
    (
      "\\sum_{\\begin{subarray}{c}i<n\\\\\nj<m\\end{subarray}}x_{ij}",
      "(sum _ (list@(Array[[i < n], [j < m]])))@(x _ (i * j))",
    ),
  ]);
  let alone = convert_clean(
    "\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n\
     fractions $\\dfrac{a}{b}+\\tfrac{c}{d}+\\binom{n}{k}+\\dbinom{n}{k}$,\n\\end{document}\n",
  );
  let fraction = |xml: &str| {
    let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
    let math = doc
      .descendants()
      .find(|n| {
        n.has_tag_name("Math") && n.attribute("tex").is_some_and(|t| t.starts_with("\\dfrac"))
      })
      .expect("the fractions' formula");
    without_ids(math)
  };
  assert_eq!(fraction(&xml), fraction(&alone));
}

/// :830-840 `\Sb … \endSb` / `\Sp … \endSp`: amstex.tex's `\multilimits@`, a `{subarray}{c}` script — one row, two
/// rows, in a display, in a denominator, in an eqnarray cell whose `\\` ends the script's row and leaves the
/// eqnarray's two rows (hep-th0109212's `\sum\Sb j=1 \\ j\neq i \endSb ^{\ell}`).
#[test]
fn tcilatex_sb_endsb_scripts() {
  let xml = convert_clean(repro!("tcilatex_sb_endsb_scripts.tex"));
  let sb = "\\begin{subarray}{c}j=1\\\\\nj\\neq i\\end{subarray}";
  let reading = "list@(Array[[j = 1], [j not-equals i]])";
  let eqn_cell = format!("\\displaystyle\\sum_{{{sb}}}y_{{j}}");
  let eqn_row = format!("\\displaystyle x=\\sum_{{{sb}}}y_{{j}}");
  let text_sb = format!("\\sum_{{{sb}}}^{{\\ell}}a_{{j}}");
  assert_formulas(&xml, &[
    (&text_sb, &format!("((sum _ ({reading})) ^ ell)@(a _ j)")),
    (
      "\\prod^{\\begin{subarray}{c}k\\\\\nm\\end{subarray}}b",
      "(product ^ (list@(Array[[k], [m]])))@(b)",
    ),
    (
      "\\sum_{\\begin{subarray}{c}i\\end{subarray}}c_{i}",
      "(sum _ (list@(Array[[i]])))@(c _ i)",
    ),
    (
      "\\sum_{\\begin{subarray}{c}0\\leq i\\leq m\\\\\n0<j<n\\end{subarray}}P(i,j)=\\frac{1}{\\sum_{\\begin{subarray}{c}k\\\\\nl\\end{subarray}}Q}",
      "(sum _ (list@(Array[[0 <= i <= m], [0 < j < n]])))@(P@(vector@(i, j))) = 1 / (sum _ (list@(Array[[k], [l]])))@(Q)",
    ),
    (&eqn_row, &format!("x = (sum _ ({reading}))@(y _ j)")),
    ("\\displaystyle x", "x"),
    ("\\displaystyle=", "="),
    (&eqn_cell, &format!("(sum _ ({reading}))@(y _ j)")),
    ("\\displaystyle z=w", "z = w"),
    ("\\displaystyle z", "z"),
    ("\\displaystyle=", "="),
    ("\\displaystyle w", "w"),
  ]);
  assert_eq!(element_count(&xml, "equationgroup", &[]), 1, "{xml}");
  assert_eq!(element_count(&xml, "equation", &[]), 3, "{xml}");
}

/// :927-937 the delimiters are the two tokens after the name (`\{ .` hep-th0109212's cases brace with a null right
/// one, `( )`, `[ ]`, `\langle\rangle`, `||`, `..`), the rule thickness a braced dimen (`\QDABOVE{1pt}`,
/// `\QABOVED(){0pt}`).
#[test]
fn tcilatex_delimited_fraction_forms() {
  let xml = convert_clean(repro!("tcilatex_delimited_fraction_forms.tex"));
  assert_formulas(&xml, &[
    (
      "F={0\\atopwithdelims\\{ .-1/2}\\qquad G={a\\overwithdelims( )b}\\qquad H={\\displaystyle{a\\above 1.0ptb}}",
      "formulae@(F = 0 FRACOP (- 1 / 2), G = a / b, H = a / b)",
    ),
    (
      "{\\textstyle{n\\overwithdelims[ ]k}}+{\\displaystyle{x\\atopwithdelims\\langle \\rangle y}}+{u\\abovewithdelims( ) 0.0ptv}+{\\textstyle{p\\abovewithdelims. . 2.0ptq}}",
      "n / k + x FRACOP y + u / v + p / q",
    ),
    ("{1\\atopwithdelims\\{ .2}", "1 FRACOP 2"),
    ("{\\displaystyle{r\\overwithdelims| |s}}", "r / s"),
  ]);
  assert_eq!(fractions(&xml), [
    "display 0pt { -",
    "display - ( )",
    "display 1.0pt - -",
    "text - [ ]",
    "display 0pt \u{27E8} \u{27E9}",
    "display 0.0pt ( )",
    "text 2.0pt - -",
    "text 0pt { -",
    "display - | |",
  ]);
}

/// A paper that ships its tcilatex.tex (1108.5392's 2.5): the copy is read after the binding (a stand-in's copy,
/// OXIDIZED_DESIGN_DIVERGENCES #731; this cut declares itself, 2.5's copies pass by their command set) and stops at its
/// own guard (:709-718, the binding's amsmath loaded), so the section's names are the binding's. The copy's
/// `\endinput` inside its `\else` leaves the `\ifx` open: one Warning, where pdflatex with the copy alone has none
/// (row TCISHIPIFX, pre-existing).
#[test]
fn tcilatex_shipped_copy_keeps_section() {
  let copy = "\\ProvidesFile{tcilatex.tex}\n\\typeout{TCILATEX Macros for Scientific Word 2.5 <04 SEP 96>.}\n\\makeatletter\n\
              \\def\\FILENAME#1{#1}%\n\
              \\ifx\\ds@amstex\\relax\n   \\message{amstex already loaded}\\makeatother\\endinput\n\\else\n\
              \\@ifpackageloaded{amstex}%\n      {\\message{amstex already loaded}\\makeatother\\endinput}\n      {}\n\
              \\@ifpackageloaded{amsgen}%\n      {\\message{amsgen already loaded}\\makeatother\\endinput}\n      {}\n\
              \\fi\n\
              \\def\\QATOP#1#2{{#1 \\atop #2}}%\n\
              \\def\\stackunder#1#2{\\mathrel{\\mathop{#2}\\limits_{#1}}}%\n\
              \\makeatother\n\\endinput\n";
  let tex = "\\documentclass{article}\n\\input{tcilatex}\n\\begin{document}\n\
             Ships $\\QATOP{a}{b}$, $x\\stackunder{k}{=}y$ and \\FILENAME{f}.\n\\end{document}\n";
  let (log, xml) = convert_files_with(tex, &[("tcilatex.tex", copy)], Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains("Conditional \\ifx started tcilatex.tex"),
    "{log}"
  );
  assert_formulas(&xml, &[
    ("{a\\atop b}", "a FRACOP b"),
    ("x\\mathrel{\\mathop{=}\\limits_{k}}y", "x = _ k y"),
  ]);
}
