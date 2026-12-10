//! Red/green guards for batch TCILATEXAMS: tcilatex.tex's `\Q…` fractions are defined whatever was loaded before
//! `\input{tcilatex}` (3.0 and later define them before the AMS guard); its AMS section — `\stackunder`, `\Sb … \endSb`/
//! `\Sp … \endSp`, `\overarrow`/`\underarrow` — only when the guard lets the file continue: no `\ds@amstex` set to
//! `\relax`, no amsmath, amstex or amsgen loaded (OXIDIZED_DESIGN_DIVERGENCES #1278). Each guard converts its repro
//! under `tools/perfect_kernel/repros/package-bindings/` (pdflatex-checked with the shipped 2.5 and 3.0 copies; the
//! amsmath-first fraction against 0705.4556's arXiv PDF) and asserts every formula's source and reading in order.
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
/// arXiv PDF, eq. (2.3)): the `\Q…` fractions precede the AMS guard in 3.0 and later (3.0 :691, guard :758), so
/// `\QATOP` is defined; `\dfrac`, `\tfrac`, `\binom`, `\dbinom` stay amsmath's, the formula the same as amsmath alone
/// makes.
#[test]
fn tcilatex_ams_section_after_amsmath() {
  let xml = convert_clean(repro!("tcilatex_ams_section_after_amsmath.tex"));
  assert_formulas(&xml, &[
    ("(-1)^{\\left({n\\atop 2}\\right)}", "(- 1) ^ (n FRACOP 2)"),
    (
      "\\dfrac{a}{b}+\\tfrac{c}{d}+\\binom{n}{k}+\\dbinom{n}{k}",
      "a / b + c / d + binomial@(n, k) + binomial@(n, k)",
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
/// OXIDIZED_DESIGN_DIVERGENCES #731; this cut declares itself, 2.5's copies pass by their command set). This cut is a
/// synthetic hybrid, 2.5's `\typeout` and amsgen leg with 5.0's guard (:854-870, `\aftergroup\ExitTCILatex` after
/// `\fi`): no AMS package loaded in TeX, so its guard lets it continue to its end; `\QATOP` and `\stackunder` keep the
/// binding's definitions, the copy's for its own code only (an `Info:provide` each).
#[test]
fn tcilatex_shipped_copy_keeps_section() {
  let copy = "\\ProvidesFile{tcilatex.tex}\n\\typeout{TCILATEX Macros for Scientific Word 2.5 <04 SEP 96>.}\n\\makeatletter\n\
              \\def\\FILENAME#1{#1}%\n\
              \\def\\ExitTCILatex{\\makeatother\\endinput}\n\
              \\bgroup\n\\ifx\\ds@amstex\\relax\n   \\message{amstex already loaded}\\aftergroup\\ExitTCILatex\n\\else\n\
              \\@ifpackageloaded{amstex}%\n      {\\message{amstex already loaded}\\aftergroup\\ExitTCILatex}\n      {}\n\
              \\@ifpackageloaded{amsgen}%\n      {\\message{amsgen already loaded}\\aftergroup\\ExitTCILatex}\n      {}\n\
              \\fi\n\\egroup\n\
              \\def\\QATOP#1#2{{#1 \\atop #2}}%\n\
              \\def\\stackunder#1#2{\\mathrel{\\mathop{#2}\\limits_{#1}}}%\n\
              \\makeatother\n\\endinput\n";
  let tex = "\\documentclass{article}\n\\input{tcilatex}\n\\begin{document}\n\
             Ships $\\QATOP{a}{b}$, $x\\stackunder{k}{=}y$ and \\FILENAME{f}.\n\\end{document}\n";
  let (log, xml) = convert_files_with(tex, &[("tcilatex.tex", copy)], Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_formulas(&xml, &[
    ("{a\\atop b}", "a FRACOP b"),
    ("x\\mathrel{\\mathop{=}\\limits_{k}}y", "x = _ k y"),
  ]);
}

/// A paper's own 2.5 or 3.0 copy with no AMS package before `\input{tcilatex}`: its guard (2.5 :709-718, 3.0 :758-770)
/// falls through its `\else` and the copy reads to its end, its `\ifx` closed (1108.5392; the 3.0 cut is from 1305.1383's copy), as pdflatex 0 `!`
/// and no "incomplete \ifx", `\QATOP` and `\stackunder` the binding's (repro `tcilatex_shipped_copy_ifx/`); 3.0's
/// `{multiline}` (:1013-1015; amsmath has `{multline}`), which the binding does not define, is the copy's verbatim
/// note, as pdflatex prints it, its spaces `\@vobeyspaces`'s no-break spaces (repro `tcilatex_shipped_copy_multiline/`).
#[test]
fn tcilatex_shipped_copy_reads_to_its_end() {
  let (log, xml) = convert_files_with(
    repro!("tcilatex_shipped_copy_ifx/tcilatex_shipped_copy_open_ifx.tex"),
    &[(
      "tcilatex.tex",
      repro!("tcilatex_shipped_copy_ifx/tcilatex.tex"),
    )],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_formulas(&xml, &[
    ("{a\\atop b}", "a FRACOP b"),
    ("x\\mathrel{\\mathop{=}\\limits_{k}}y", "x = _ k y"),
  ]);
  assert_eq!(paragraphs(&xml), [[
    "Ships",
    "${a\\atop b}$",
    ",",
    "$x\\mathrel{\\mathop{=}\\limits_{k}}y$",
    "and f."
  ]]);
  let (log, xml) = convert_files_with(
    repro!("tcilatex_shipped_copy_multiline/tcilatex_shipped_copy_multiline.tex"),
    &[(
      "tcilatex.tex",
      repro!("tcilatex_shipped_copy_multiline/tcilatex.tex"),
    )],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(paragraphs(&xml), [["Before f."], ["End."]]);
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  let verbatims: Vec<String> = doc
    .descendants()
    .filter(|n| n.has_tag_name("verbatim"))
    .map(without_ids)
    .collect();
  assert_eq!(verbatims, [
    "<verbatim font=typewriter>You are using the \"multiline\" environment in a style in which it is not defined.\np\u{a0}=\u{a0}q</>"
  ]);
}

/// Every paragraph in document order: its text pieces, a formula as `$tex$`.
fn paragraphs(xml: &str) -> Vec<Vec<String>> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name("p"))
    .map(|p| {
      p.children()
        .filter_map(|c| {
          if c.is_text() {
            Some(c.text().unwrap_or_default().trim().to_string()).filter(|t| !t.is_empty())
          } else if c.has_tag_name("Math") {
            Some(format!("${}$", c.attribute("tex").unwrap_or_default()))
          } else {
            Some(format!("<{}>", c.tag_name().name()))
          }
        })
        .collect()
    })
    .collect()
}

/// The `Error:` lines' `category:object` heads, in order.
fn errors(log: &str) -> Vec<String> {
  log
    .lines()
    .filter_map(|l| l.strip_prefix("Error:"))
    .map(|l| l.split_whitespace().next().unwrap_or_default().to_string())
    .collect()
}

/// amsmath before `\input{tcilatex}`: the guard ends the file (3.0 :761 "amsmath already loaded", 2.5 :715 through
/// amsgen), `\Sp` and `\Sb` stay undefined and the author's `\newcommand`s define them — the paragraph whole.
#[test]
fn tcilatex_ams_first_author_newcommand() {
  let xml = convert_clean(repro!("tcilatex_ams_first_author_newcommand.tex"));
  assert_eq!(paragraphs(&xml), [[
    "The group",
    "$\\mathrm{Sp}(2n)$",
    "acts on",
    "$\\mathrm{Sb}$",
    "here. After text."
  ]]);
}

/// amsgen alone before `\input{tcilatex}` (1305.1383: iopams.sty's `\RequirePackage{amsgen}`): the guard's amsgen leg
/// (2.5 :715, 3.0 :767) ends the file, and the author's later `\newcommand{\stackunder}[1]{\underset{#1}}` is the one
/// read.
#[test]
fn tcilatex_amsgen_first_author_stackunder() {
  let xml = convert_clean(repro!("tcilatex_amsgen_first_author_stackunder.tex"));
  assert_formulas(&xml, &[("x\\underset{k}{=}y", "x * k@(=) * y")]);
}

/// The guard stops the AMS section, `\QATOP` defined before it: amsmath first (3.0 :761) and `\documentstyle[amstex]`
/// (2.09 compatibility loads amstex.sty: 2.5 :712, 3.0 :764) leave `\stackunder` undefined — one Error each, as
/// pdflatex's "Undefined control sequence".
#[test]
fn tcilatex_guard_stops_ams_section() {
  for tex in [
    repro!("tcilatex_ams_first_stackunder_undefined.tex"),
    repro!("tcilatex_documentstyle_amstex_stops.tex"),
  ] {
    let (log, xml) = convert_with(tex, Some(PRELOAD));
    assert_eq!(errors(&log), ["undefined:\\stackunder"], "{log}");
    assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
    assert_formulas(&xml, &[
      ("{a\\atop b}", "a FRACOP b"),
      ("x\\stackunder{k}{=}y", "x * [\\stackunder] * k = y"),
    ]);
  }
}

/// A class whose binding loads amsmath beyond the original (an old aa.cls assumed, `aa_cls.rs`, row TCIAAOLD) leaves
/// amsgen not loaded (`amsmath_sty::amsmath_loaded_beyond_original`); TeX loaded no AMS package there, so the guard
/// lets the section in.
#[test]
fn tcilatex_old_aa_class_keeps_section() {
  let xml = convert_clean(repro!("tcilatex_old_aa_class_keeps_section.tex"));
  assert_formulas(&xml, &[
    ("x\\mathrel{\\mathop{=}\\limits_{k}}y", "x = _ k y"),
    (
      "\\sum_{\\begin{subarray}{c}i\\\\\nj\\end{subarray}}c",
      "(sum _ (list@(Array[[i], [j]])))@(c)",
    ),
  ]);
}

/// A paper's copy that loads amsmath itself before its guard (5.0 <13 Feb 2003> :851, 4.0 <12 Mar 2002> :822, in
/// LaTeX2e; this cut keeps 5.0's lines) stops its AMS section: `\stackunder` undefined, one Error as pdflatex's
/// "Undefined control sequence"; in 2.09 compatibility (`\documentstyle`) the copy loads no amsmath and defines it.
/// 4.0 <27 Sept 2001> (1103.1316) loads amsmath unconditionally and ends there (:822-824), under `\documentstyle`
/// too: `\stackunder` undefined (pdflatex 1 "Undefined control sequence" beside amsmath's own errors in 2.09).
#[test]
fn tcilatex_copy_loading_amsmath_stops_ams_section() {
  let copy = "\\ProvidesFile{tcilatex.tex}\n\\typeout{TCILATEX Macros for Scientific Word 5.0 <13 Feb 2003>.}\n\
              \\makeatletter\n\\def\\FILENAME#1{#1}%\n\\def\\QATOP#1#2{{#1 \\atop #2}}%\n\
              \\if@compatibility\\else\n  \\RequirePackage{amsmath}\n\\fi\n\
              \\def\\ExitTCILatex{\\makeatother\\endinput}\n\
              \\bgroup\n\\ifx\\ds@amstex\\relax\n   \\message{amstex already loaded}\\aftergroup\\ExitTCILatex\n\\else\n\
              \\@ifpackageloaded{amsmath}%\n      {\\if@compatibility\\message{amsmath already loaded}\\fi\
              \\aftergroup\\ExitTCILatex}\n      {}\n\\fi\n\\egroup\n\
              \\def\\stackunder#1#2{\\mathrel{\\mathop{#2}\\limits_{#1}}}%\n\
              \\makeatother\n\\endinput\n";
  let body = "\\input{tcilatex}\n\\begin{document}\n\
              Ships $\\QATOP{a}{b}$, $x\\stackunder{k}{=}y$ and \\FILENAME{f}.\n\\end{document}\n";
  let (log, xml) = convert_files_with(
    &format!("\\documentclass{{article}}\n{body}"),
    &[("tcilatex.tex", copy)],
    Some(PRELOAD),
  );
  assert_eq!(errors(&log), ["undefined:\\stackunder"], "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_formulas(&xml, &[
    ("{a\\atop b}", "a FRACOP b"),
    ("x\\stackunder{k}{=}y", "x * [\\stackunder] * k = y"),
  ]);
  let (log, xml) = convert_files_with(
    &format!("\\documentstyle{{article}}\n{body}"),
    &[("tcilatex.tex", copy)],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_formulas(&xml, &[
    ("{a\\atop b}", "a FRACOP b"),
    ("x\\mathrel{\\mathop{=}\\limits_{k}}y", "x = _ k y"),
  ]);
  let sept_2001 = "\\ProvidesFile{tcilatex.tex}\n\\typeout{TCILATEX Macros for Scientific Word 4.0 <27 Sept 2001>.}\n\
                   \\makeatletter\n\\def\\FILENAME#1{#1}%\n\\def\\QATOP#1#2{{#1 \\atop #2}}%\n\n\
                   \\RequirePackage{amsmath}\n\\makeatother\n\\endinput\n";
  let (log, xml) = convert_files_with(
    &format!("\\documentstyle{{article}}\n{body}"),
    &[("tcilatex.tex", sept_2001)],
    Some(PRELOAD),
  );
  assert_eq!(errors(&log), ["undefined:\\stackunder"], "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_formulas(&xml, &[
    ("{a\\atop b}", "a FRACOP b"),
    ("x\\stackunder{k}{=}y", "x * [\\stackunder] * k = y"),
  ]);
}

/// A class binding that loads amsmath beyond its original (spie.cls's; ~20 such bindings and OmniBus,
/// `amsmath_sty::require_amsmath_beyond_original`) leaves amsgen not loaded, as TeX Live's spie.cls does: the
/// document's own amsbsy then loads it and tcilatex.tex's guard (3.0 :767) ends the file. `\stackunder`, `\Sb`,
/// `\endSb` undefined, as pdflatex's 3 "Undefined control sequence", `\QATOP` the file's; the author's later
/// `\newcommand{\stackunder}[1]{\underset{#1}}` is the one read (repro
/// `tcilatex_beyond_original_then_amsbsy_author_stackunder.tex`).
#[test]
fn tcilatex_after_beyond_original_amsmath_reads_documents_amsgen() {
  let (log, xml) = convert_with(
    repro!("tcilatex_beyond_original_then_amsbsy_stops.tex"),
    Some(PRELOAD),
  );
  assert_eq!(
    errors(&log),
    [
      "undefined:\\stackunder",
      "undefined:\\Sb",
      "undefined:\\endSb"
    ],
    "{log}"
  );
  assert_eq!((error_count(&log), warning_count(&log)), (3, 0), "{log}");
  assert_formulas(&xml, &[
    ("x\\stackunder{k}{=}y", "x * [\\stackunder] * k = y"),
    (
      "\\sum\\Sb i\\\\\nj\\endSb c",
      "sum@([\\Sb] * i * j * [\\endSb] * c)",
    ),
    ("{a\\atop b}", "a FRACOP b"),
  ]);
  let xml = convert_clean(repro!(
    "tcilatex_beyond_original_then_amsbsy_author_stackunder.tex"
  ));
  assert_formulas(&xml, &[("x\\underset{k}{=}y", "x * k@(=) * y")]);
}

/// The packages amsmath loads (amstext, amsbsy, amsopn, amsgen) count as not loaded after a binding's amsmath beyond
/// its original (spie.cls's, `amsmath_sty::amsmath_loaded_beyond_original`) until the document loads one:
/// `\@ifpackageloaded` as pdflatex prints it with TeX Live's spie.cls, "amstext=Y amsgen=Y amsmath=N amsbsy=N" after
/// `\usepackage{amstext}`, all four N without it.
#[test]
fn beyond_original_amsmath_packages_count_as_not_loaded() {
  let loaded = |xml: &str| paragraphs(xml).concat().join(" ");
  let tex = repro!("amsmath_beyond_original_packages_not_loaded.tex");
  let xml = convert_clean(tex);
  assert_eq!(loaded(&xml), "L: amstext=Y amsgen=Y amsmath=N amsbsy=N .");
  let xml = convert_clean(&tex.replace("\\usepackage{amstext}\n", ""));
  assert_eq!(loaded(&xml), "L: amstext=N amsgen=N amsmath=N amsbsy=N .");
}

/// A binding that loads one of amsmath's packages where its original does not — amsthm's amsgen (amsthm.sty loads
/// nothing), llncs's amsbsy, xy's amstext (`amsmath_sty::require_ams_package_beyond_original`) — leaves it not loaded,
/// so tcilatex.tex's guard lets the AMS section in: pdflatex 0 `!` with the 3.0 copy.
#[test]
fn tcilatex_after_binding_loaded_ams_package_keeps_section() {
  for preamble in [
    "\\documentclass{article}\n\\usepackage{amsthm}",
    "\\documentclass{llncs}",
    "\\documentclass{article}\n\\usepackage[all]{xy}",
  ] {
    let xml = convert_clean(&format!(
      "{preamble}\n\\input{{tcilatex}}\n\\begin{{document}}\nA $x\\stackunder{{k}}{{=}}y$ B $\\sum\\Sb i\\\\ j\\endSb c$. \
       After text.\n\\end{{document}}\n"
    ));
    assert_formulas(&xml, &[
      ("x\\mathrel{\\mathop{=}\\limits_{k}}y", "x = _ k y"),
      (
        "\\sum_{\\begin{subarray}{c}i\\\\\nj\\end{subarray}}c",
        "(sum _ (list@(Array[[i], [j]])))@(c)",
      ),
    ]);
  }
}

/// A document's `\usepackage{amsmath}` after a class binding that loaded amsmath's packages beyond the original loads
/// them as TeX's first load does, over what came between: llncs's amsbsy, then bm, then amsmath — amsbsy.sty:28's
/// `\boldsymbol` replaces bm.sty:468's `\let\boldsymbol\bm` (pdflatex `\protect \boldsymbol`); spie's amsmath, then
/// `\renewcommand{\log}`, then amsmath — amsopn.sty:79's `\log` replaces the author's (pdflatex prints "log").
#[test]
fn amsmath_after_class_binding_loads_its_packages_again() {
  let xml = convert_clean(repro!("amsmath_after_bm_rereads_amsbsy.tex"));
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  let maths: Vec<String> = doc
    .descendants()
    .filter(|n| n.has_tag_name("Math"))
    .map(without_ids)
    .collect();
  assert_eq!(maths, [
    "<Math mode=inline tex=\\boldsymbol{x}+\\boldsymbol{\\alpha}+\\bm{y} text=x + alpha + y><XMath ><XMApp \
     ><XMTok meaning=plus role=ADDOP>+</><XMTok font=bold italic role=UNKNOWN>x</><XMTok font=bold italic \
     name=alpha role=UNKNOWN>\u{3B1}</><XMTok font=bold italic role=UNKNOWN>y</></></></>"
  ]);
  let xml = convert_clean(repro!("amsmath_after_renewed_log_rereads_amsopn.tex"));
  assert_formulas(&xml, &[("\\log x+\\sin y", "logarithm@(x) + sine@(y)")]);
}
