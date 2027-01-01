//! Guards for batch SALTA2 (DG ruling D-49): a lock takes hold at the class declaration. Before `\documentclass` /
//! `\documentstyle` (backstop `\begin{document}`) a LaTeX-route document's own definition of a locked name goes
//! through, the binding kept aside and put back at the class (state.rs `lock_waits_for_class`,
//! `keep_binding_aside_before_class`, `locks_take_hold`; OXIDIZED_DESIGN_DIVERGENCES #1195). The format stays loaded
//! before line 1 under the ar5iv preload, as pdflatex has it: rows e1, a2 and r04 pin what a deferred format load lost.
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

const LOGO: &str = r#"<text class="ltx_LaTeX_logo" cssstyle="letter-spacing:-0.2em; margin-right:0.1em" xml:id="p1.1.1">L<text cssstyle="font-variant:small-caps;" yoffset="0.4ex" xml:id="p1.1.1.1">a</text>T<text cssstyle="font-variant:small-caps;font-size:120%" yoffset="-0.2ex" xml:id="p1.1.1.2">e</text>X</text>"#;

fn ar5iv(tex: &str) -> (String, String) { convert_with(tex, Some("ar5iv.sty")) }

fn lock_infos(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter(|l| l.starts_with("Info:lock:"))
    .collect()
}

/// The Colli/Gilardi/Sprekels header (1307.1572, 0902.4741, 1103.4585; run 423: 41 papers, 40 TooManyErrors):
/// `\def\LaTeX{\let\Begin\begin\let\End\end\let\salta\relax}\LaTeX` before `\documentclass`. Base: 3 Errors
/// (`\salta`, `\Begin`, `\End` undefined). pdflatex: "Hi there. centered After the end.".
#[test]
fn a_document_definition_before_the_class_goes_through() {
  let (log, xml) = ar5iv(include_str!(
    "../../../tools/perfect_kernel/repros/macro-state/preclass_lock_yields_to_the_document_header.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    lock_infos(&log),
    [
      r"Info:lock:\LaTeX \LaTeX is locked from the class declaration on: the document's definition before it holds until then"
    ],
    "{log}"
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">Hi there.</p><p align="center" xml:id="p1.2">centered</p><p xml:id="p1.3">After the end.</p></para>"#,
  );
}

/// The class seam on its other paths, each red on base (1 Error, `\salta` undefined; pdflatex 0 errors, the text):
/// r08 a package loaded before the document's definition (its own definitions keep the lock); r13 `\documentstyle`
/// (tex_job.rs `\lx@documentstyle@impl`); r14 the definition run twice, the binding kept aside once and printed in
/// the body; b1 no class at all, the backstop at `\begin{document}` (pdflatex: invalid input, no class).
#[test]
fn the_class_seam_on_each_path() {
  let rows: [(&str, &str, String); 4] = [
    (
      "r08",
      "\\RequirePackage{amsmath}\n\\def\\LaTeX{\\let\\salta\\relax}\n\\LaTeX\n\\salta\n\\documentclass{article}\n\\begin{document}\n\\salta Text $\\text{a}$.\n\\end{document}\n",
      r#"<p xml:id="p1.1">Text <text class="ltx_markedasmath" xml:id="p1.1.1">a</text>.</p>"#
        .to_string(),
    ),
    (
      "r13",
      "\\def\\LaTeX{\\let\\salta\\relax}\n\\LaTeX\n\\salta\n\\documentstyle{article}\n\\begin{document}\n\\salta Hi.\n\\end{document}\n",
      r#"<p xml:id="p1.1">Hi.</p>"#.to_string(),
    ),
    (
      "r14",
      "\\def\\LaTeX{\\let\\salta\\relax}\n\\LaTeX\\LaTeX\n\\salta\n\\documentclass{article}\n\\begin{document}\n\\LaTeX\\ \\salta Hi.\n\\end{document}\n",
      format!(r#"<p xml:id="p1.1">{LOGO} Hi.</p>"#),
    ),
    (
      "b1",
      "\\def\\LaTeX{\\let\\salta\\relax}\n\\LaTeX\n\\salta\n\\begin{document}\n\\salta Hi. Logo: \\LaTeX.\n\\end{document}\n",
      format!(r#"<p xml:id="p1.1">Hi. Logo: {LOGO}.</p>"#),
    ),
  ];
  for (row, tex, p) in rows {
    let (log, xml) = ar5iv(tex);
    assert_eq!(
      (row, error_count(&log), warning_count(&log)),
      (row, 0, 0),
      "{log}"
    );
    assert_eq!((row, lock_infos(&log).len()), (row, 1), "{log}");
    assert_element(
      &xml,
      "para",
      &[r#"xml:id="p1""#],
      &format!(r#"<para xml:id="p1">{p}</para>"#),
    );
  }
}

/// `\renewcommand` before the class and a group-local `\def` go through like a top-level `\def` (the verdict is
/// `install_definition`'s); plain's locked `\TeX` yields the same way. Base: 2 Errors (`\salta`, `\saltb` undefined),
/// "Later." lost. pdflatex: "Hi. Later. Logos: and ." (the author's logos; ours are the bindings, back at the class).
#[test]
fn renewcommand_and_group_local_definitions_before_the_class() {
  let (log, xml) = ar5iv(include_str!(
    "../../../tools/perfect_kernel/repros/macro-state/preclass_lock_renewcommand_and_group_local.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(lock_infos(&log).len(), 2, "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    &format!(
      r#"<para xml:id="p1"><p xml:id="p1.1">Hi. Later. Logos: {LOGO} and <text class="ltx_TeX_logo" cssstyle="letter-spacing:-0.2em; margin-right:0.2em" xml:id="p1.1.2">T<text cssstyle="font-variant:small-caps;font-size:120%;" yoffset="-0.2ex" xml:id="p1.1.2.1">e</text>X</text>.</p></para>"#
    ),
  );
}

/// What comes back at the class: the binding a clearing `\let` had set aside (`\LaTeX:locked@cleared`), and a
/// `\renewenvironment`'s end half with its begin half (`\endabstract` is locked against files only). Base: 1 Error
/// (`\salta`); with the end half left out, "Body: the document's.". pdflatex (2 errors from article.cls): the class's
/// `\endabstract`.
#[test]
fn a_cleared_binding_and_an_environment_end_come_back() {
  let (log, xml) = ar5iv(include_str!(
    "../../../tools/perfect_kernel/repros/macro-state/preclass_lock_cleared_binding_and_environment_end.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    &format!(
      r#"<para xml:id="p1"><p xml:id="p1.1">Hi. Logo: {LOGO}. Body: the class’s.</p></para>"#
    ),
  );
}

/// r02: the author's pre-class `\LaTeX` used in the body prints the binding, back at the class — Perl's result;
/// pdflatex prints "MINE" (the residual DG D-49 accepts, OXIDIZED_DESIGN_DIVERGENCES #1195). No-regression row (base
/// refused the definition: the same output).
#[test]
fn the_binding_is_back_at_the_class() {
  let (log, xml) = ar5iv(include_str!(
    "../../../tools/perfect_kernel/repros/macro-state/preclass_lock_binding_is_back_at_the_class.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    &format!(r#"<para xml:id="p1"><p xml:id="p1.1">Logo: {LOGO}.</p></para>"#),
  );
}

/// No-regression rows (the brief's): the format before line 1 keeps what a deferred load lost — e1 a pre-class
/// `\let\End\end` (deferred: "Before. x", the rest gone), a2 pre-class `\let` copies of `\item`, `\footnote` and the
/// format's name (deferred: "Format plain.", the note lost), r04 plain registers allocated before the class
/// (deferred: values lost); f3 a pre-class kern `\LaTeX` gives way to the CSS logo; f2 a pre-class `\title` and
/// `\section` setter keep the title and a real `<section>`. pdflatex: e1/a2/r04/f3 0 errors, f2 1 (article.cls).
#[test]
fn the_format_before_line_one_keeps_its_rows() {
  let rows: [(&str, &str, &str, String); 5] = [
    (
      "e1",
      "\\let\\End\\end\n\\documentclass{article}\n\\begin{document}\nBefore. \\begin{center}x\\End{center} After the end.\n\\end{document}\n",
      "para",
      r#"<para xml:id="p1"><p xml:id="p1.1">Before.</p><p align="center" xml:id="p1.2">x</p><p xml:id="p1.3">After the end.</p></para>"#.to_string(),
    ),
    (
      "a2",
      "\\let\\myitem\\item \\let\\myfootnote\\footnote \\let\\myline\\line \\edef\\fmt{\\fmtname}\n\\documentclass{article}\n\\begin{document}\nFormat \\fmt.\n\\begin{itemize}\\myitem one\\end{itemize}\nNote\\myfootnote{a note}. After.\n\\end{document}\n",
      "para",
      r#"<para xml:id="p1"><p xml:id="p1.1">Format LaTeX2e.</p><itemize xml:id="S0.I1"><item xml:id="S0.I1.i1"><tags><tag>•</tag><tag role="typerefnum">1st item</tag></tags><para xml:id="S0.I1.i1.p1"><p xml:id="S0.I1.i1.p1.1">one</p></para></item></itemize><p xml:id="p1.2">Note<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>a note</note>. After.</p></para>"#.to_string(),
    ),
    (
      "r04",
      "\\newcount\\foo \\foo=7\n\\newdimen\\bar \\bar=3pt\n\\documentclass{article}\n\\newcount\\baz \\baz=5\n\\begin{document}\nCount \\the\\foo, dimen \\the\\bar, baz \\the\\baz.\n\\end{document}\n",
      "para",
      r#"<para xml:id="p1"><p xml:id="p1.1">Count 7, dimen 3.0pt, baz 5.</p></para>"#.to_string(),
    ),
    (
      "f3",
      "\\def\\LaTeX{L\\kern-.36em\\raise.3ex\\hbox{\\scriptsize A}\\kern-.15em T\\kern-.1667em\\lower.7ex\\hbox{E}\\kern-.125emX}\n\\documentclass{article}\n\\begin{document}\nLogo: \\LaTeX.\n\\end{document}\n",
      "para",
      format!(r#"<para xml:id="p1"><p xml:id="p1.1">Logo: {LOGO}.</p></para>"#),
    ),
    (
      "f2",
      "\\makeatletter\n\\def\\title#1{\\gdef\\@title{#1}}\n\\def\\section#1{\\par\\textbf{#1}\\par}\n\\makeatother\n\\documentclass{article}\n\\title{The Title}\n\\author{Ann Author}\n\\begin{document}\n\\maketitle\n\\section{Intro}\nBody text.\n\\end{document}\n",
      "section",
      r#"<section inlist="toc" xml:id="S1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">§1</tag></tags><title><tag close=" ">1</tag>Intro</title><para xml:id="S1.p1"><p xml:id="S1.p1.1">Body text.</p></para></section>"#.to_string(),
    ),
  ];
  for (row, tex, tag, expected) in rows {
    let (log, xml) = ar5iv(tex);
    assert_eq!(
      (row, error_count(&log), warning_count(&log)),
      (row, 0, 0),
      "{log}"
    );
    let attr = if tag == "section" {
      assert_element(&xml, "title", &[], "<title>The Title</title>");
      r#"xml:id="S1""#
    } else {
      r#"xml:id="p1""#
    };
    assert_element(&xml, tag, &[attr], &expected);
  }
}

/// Outside the rule's scope, unchanged (no-regression rows): r03 a plain TeX document's own `\LaTeX` (no format;
/// pdftex "Hello world."), and r12 a preamble `\def\LaTeX{…}` after the class, still refused (our logo; `\salta` has the
/// `\relax` the refused body would give it, no Error, as pdflatex: KNOWNCAUSEA; pdflatex takes the definition: an open row, repro preclass_lock_preamble_definition_stays_refused_red.tex).
#[test]
fn a_preamble_definition_after_the_class_stays_refused() {
  let (log, xml) =
    ar5iv("\\def\\LaTeX{\\let\\salta\\relax}\n\\LaTeX\n\\salta Hello world.\n\\bye\n");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(lock_infos(&log).is_empty(), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="id1""#],
    r#"<para xml:id="id1"><p xml:id="id1.1">Hello world.</p></para>"#,
  );
  let (log, xml) = ar5iv(include_str!(
    "../../../tools/perfect_kernel/repros/macro-state/preclass_lock_preamble_definition_stays_refused_red.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(lock_infos(&log).is_empty(), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    &format!(r#"<para xml:id="p1"><p xml:id="p1.1">{LOGO}Hi.</p></para>"#),
  );
}

/// A value the document defines before the class for a binding that owns its calls keeps OXIDIZED_DESIGN #500's
/// path, not the yield: it stands past the class (`state::defines_owned_value`; 1704.01336's `\def\date{4.4.2017}`).
/// pdflatex: "Value: On Widgets. Date: 4.4.2017.". No-regression row: base prints the same, a restore at the class
/// lost both values.
#[test]
fn a_value_definition_before_the_class_keeps_its_value() {
  let (log, xml) = ar5iv(
    "\\def\\title{On Widgets}\n\\def\\date{4.4.2017}\n\\documentclass{article}\n\\begin{document}\nValue: \\title. Date: \\date.\n\\end{document}\n",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">Value: On Widgets. Date: 4.4.2017.</p></para>"#,
  );
}

/// The bindings come back before the class file loads, so the class's own binding replaces a pre-class definition:
/// amsart's `\maketitle` over `\def\maketitle{AUTHOR-MK}`. pdflatex: amsart's title, "Body.". Base: "AUTHOR-MK"
/// printed beside the title, 1 Warning.
#[test]
fn the_class_binding_replaces_a_definition_before_the_class() {
  let (log, xml) = ar5iv(
    "\\def\\maketitle{AUTHOR-MK}\n\\documentclass{amsart}\n\\title{The Title}\n\\author{Ann Author}\n\\begin{document}\n\\maketitle\nBody.\n\\end{document}\n",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "title", &[], "<title>The Title</title>");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">Body.</p></para>"#,
  );
}

/// Review revSALTA2 B1: the value test reads the binding the definition displaces, the one a clearing `\let` set aside
/// (`\let\title\undefined`, `\let\date\relax`, the robust `\cite`) or a yield kept aside (`\def\author#1{…}`), so the
/// value stands past the class as OXIDIZED_DESIGN #500 has it. Round 1: `<title>.</title>` (the body's "." read as
/// the restored binding's argument), the values lost, 0 Errors. pdflatex 0 errors, the text below. The reviewer's
/// probes clear_value.tex and setter_then_value.tex are the second and third rows; the fourth is a setter after a
/// value (the aside is the binding, not the value's override).
#[test]
fn a_value_after_a_clearing_let_or_a_yield_keeps_its_value() {
  let rows: [(&str, String, &str); 4] = [
    (
      "repro",
      include_str!(
        "../../../tools/perfect_kernel/repros/macro-state/preclass_lock_value_after_a_clearing_let_or_a_yield.tex"
      )
      .to_string(),
      "Value: On Widgets. By Ann Author. Date: 4.4.2017. See CITE.",
    ),
    (
      "clear_value",
      "\\let\\title\\undefined\n\\def\\title{On Widgets}\n\\let\\date\\relax\n\\newcommand\\date{4.4.2017}\n\\documentclass{article}\n\\begin{document}\nValue: \\title. Date: \\date.\n\\end{document}\n".to_string(),
      "Value: On Widgets. Date: 4.4.2017.",
    ),
    (
      "setter_then_value",
      "\\def\\title#1{\\gdef\\mytitle{#1}}\n\\def\\title{On Widgets}\n\\documentclass{article}\n\\begin{document}\nValue: \\title.\n\\end{document}\n".to_string(),
      "Value: On Widgets.",
    ),
    // (the converse: a value, then a setter, which replaces the value; what comes back at the class is the binding,
    // not the value's override. Round 1 and 2a: "SAME". pdflatex: "DIFF")
    (
      "value_then_setter",
      "\\def\\ow{On Widgets}\n\\def\\title{On Widgets}\n\\def\\title#1{\\gdef\\mytitle{#1}}\n\\documentclass{article}\n\\begin{document}\n\\ifx\\title\\ow SAME\\else DIFF\\fi.\n\\end{document}\n".to_string(),
      "DIFF.",
    ),
  ];
  for (row, tex, text) in rows {
    let (log, xml) = ar5iv(&tex);
    assert_eq!(
      (row, error_count(&log), warning_count(&log)),
      (row, 0, 0),
      "{log}"
    );
    assert!(!xml.contains("<title"), "{row}: {xml}");
    assert_element(
      &xml,
      "para",
      &[r#"xml:id="p1""#],
      &format!(r#"<para xml:id="p1"><p xml:id="p1.1">{text}</p></para>"#),
    );
  }
}

/// Review revSALTA2 S1: a definition local to a group keeps no binding aside, since the group's end undoes it
/// (`\begingroup\let\LaTeX\mylogo\def\LaTeX{X}\endgroup`); a global one keeps the meaning outside every open group, by
/// `\gdef` or by the `\global` prefix (`state::meaning_outside_groups`). Round 1: "MYLOGO" for each, the innermost
/// meaning put back globally. pdflatex: the `\LaTeX` logo and "Y"/"Z" (the global definitions stand; ours are the
/// bindings, back at the class).
#[test]
fn a_group_local_definition_keeps_nothing_aside() {
  let (log, xml) = ar5iv(include_str!(
    "../../../tools/perfect_kernel/repros/macro-state/preclass_lock_group_local_definition_keeps_nothing_aside.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    lock_infos(&log),
    [
      r"Info:lock:\TeX \TeX is locked from the class declaration on: the document's definition before it holds until then"
    ],
    "{log}"
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    &format!(
      r#"<para xml:id="p1"><p xml:id="p1.1">Logos: [{LOGO}] and [<text class="ltx_TeX_logo" cssstyle="letter-spacing:-0.2em; margin-right:0.2em" xml:id="p1.1.2">T<text cssstyle="font-variant:small-caps;font-size:120%;" yoffset="-0.2ex" xml:id="p1.1.2.1">e</text>X</text>].</p></para>"#
    ),
  );
  let (log, xml) = ar5iv(
    "\\def\\mylogo{MYLOGO}\n\\begingroup\\let\\LaTeX\\mylogo\\global\\def\\LaTeX{Z}\\endgroup\n\\documentclass{article}\n\\begin{document}\nLogo: [\\LaTeX].\n\\end{document}\n",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    &format!(r#"<para xml:id="p1"><p xml:id="p1.1">Logo: [{LOGO}].</p></para>"#),
  );
  // (`\renewenvironment`'s end half, kept aside beside its begin half, follows the same rule: round 1 put the
  // group-local `\let\endabstract\myend` back at the class. pdflatex: "OK", 1 error, no `{abstract}` before the class)
  let (log, xml) = ar5iv(
    "\\def\\myend{MYEND}\n\\begingroup\\let\\endabstract\\myend\\renewenvironment{abstract}{}{}\\endgroup\n\\documentclass{article}\n\\begin{document}\nEnd half: \\ifx\\endabstract\\myend LEAK\\else OK\\fi.\n\\end{document}\n",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">End half: OK.</p></para>"#,
  );
}

/// Review revSALTA2 S1's sibling: a document's `\let` before the class stands, as with no definition before it
/// (`state::let_takes_binding_from_aside`): `\def\LaTeX{A}\let\LaTeX\mylogo` prints "MYLOGO" and `\def\TeX{B}
/// \let\TeX\relax` nothing, as pdflatex and base do; after the clearing `\let`, the next definition finds the binding
/// (`\LaTeXe`: the binding, back at the class; pdflatex "D"). Round 1: the three logos, the `\let`s undone at the class.
#[test]
fn a_let_before_the_class_stands() {
  let (log, xml) = ar5iv(include_str!(
    "../../../tools/perfect_kernel/repros/macro-state/preclass_lock_let_before_the_class_stands.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    lock_infos(&log),
    [
      r"Info:lock:\LaTeX \LaTeX is locked from the class declaration on: the document's definition before it holds until then",
      r"Info:lock:\TeX \TeX is locked from the class declaration on: the document's definition before it holds until then",
      r"Info:lock:\LaTeXe \LaTeXe is locked from the class declaration on: the document's definition before it holds until then"
    ],
    "{log}"
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">Logos: [MYLOGO] [] [<text class="ltx_LaTeX_logo" cssstyle="letter-spacing:-0.2em; margin-right:0.1em" xml:id="p1.1.1">L<text cssstyle="font-variant:small-caps;" yoffset="0.4ex" xml:id="p1.1.1.1">a</text>T<text cssstyle="font-variant:small-caps;font-size:120%" yoffset="-0.2ex" xml:id="p1.1.1.2">e</text>X 2<text cssstyle="font-style:italic" yoffset="-0.3ex" xml:id="p1.1.1.3">ε</text></text>].</p></para>"#,
  );
}

/// Review revSALTA2 S2 (main-session decision): a LaTeX-route document with neither a class declaration nor
/// `\begin{document}` (a plain paper routed to LaTeX by a bare cue) never reaches the seam, so its own `\section` stands
/// to the end, as plain TeX runs it. pdftex: "SEC: One. Plain text.". No-regression row against round 1 (base gave
/// the binding's `<section>`).
#[test]
fn a_document_with_no_class_declaration_keeps_its_definitions() {
  let (log, xml) = ar5iv(include_str!(
    "../../../tools/perfect_kernel/repros/macro-state/preclass_lock_no_class_declaration_keeps_its_definitions.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(!xml.contains("<section"), "{xml}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">SEC: One. Plain text.</p></para>"#,
  );
}
