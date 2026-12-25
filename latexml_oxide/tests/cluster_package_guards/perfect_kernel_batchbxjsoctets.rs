//! BXJSOCTETS: the bxjs classes' pdfTeX date reads a kanji's three octets, `\def\!#1#2#3{\noexpand#1…}`
//! (bxjsarticle.cls:2497); their bindings read the class with `\!` a one-character `\noexpand` (OD 1497). Repro
//! `class-bindings/bxjs_today_octet_macro_reads_one_character`; witness 2605.05056.
use super::{
  perfect_kernel_batch46::{convert, error_count, warning_count},
  perfect_kernel_batch84b::text,
};

/// The repro for `options`/`class`, dated so `\bxjs@today` is fixed: `\verdict` is `YES` when its Western
/// (seireki) date is pdflatex's token list and `SAME` when `\!` after the class is the kernel's. (Its era branch,
/// bxwareki's `\warekitoday`, is built from octets too: row BXWAREKIOCTETS.) `\NeedsTeXFormat` loads LaTeX before the
/// copy: before `\documentclass` the format is plain, whose `\!` is not robust (row PRECLASSCOPY).
fn document(options: &str, class: &str, body: &str) -> String {
  format!(
    r"\NeedsTeXFormat{{LaTeX2e}}
\year=2026 \month=12 \day=19
\let\kernelbang\!
\documentclass{options}{{{class}}}
\makeatletter
\def\expected{{2026~年~12~月~19~日}}
\def\seireki\bxjs@if@use@seireki#1#2{{\def\western{{#1}}}}
\expandafter\seireki\bxjs@today
\edef\verdict{{\ifx\western\expected YES\else NO\fi\space\ifx\kernelbang\! SAME\else DIFF\fi}}
\makeatother
\begin{{document}}
{body}
\end{{document}}
"
  )
}

/// The document's one `<Math …>…</Math>` element.
fn math(xml: &str) -> &str {
  let start = xml.find("<Math ").expect("a Math element");
  let end = start + xml[start..].find("</Math>").expect("a closed Math element") + "</Math>".len();
  &xml[start..end]
}

/// Each bxjs class (pdflatex: 0 errors, the class's one "option 'ja' is MISSING" Warning) builds `\bxjs@today` as
/// pdflatex's `\show` gives it, restores the kernel's `\!`, and `$a\!b$` is the math article gives. Before: 2
/// Errors at load, "Argument of \! has an extra }" and "Paragraph ended before \! was complete".
#[test]
fn bxjs_classes_build_today_as_pdflatex() {
  let (_, article) = convert(
    "\\documentclass{article}\\begin{document}\n$a\\!b$\n\\end{document}\n",
    false,
  );
  for class in ["bxjsarticle", "bxjsbook", "bxjsreport", "bxjsslide"] {
    if !latexml::util::test::check_requirements(&[&format!("{class}.cls")]) {
      return;
    }
    let (log, xml) = convert(&document("", class, "$a\\!b$ \\verdict"), false);
    assert_eq!(error_count(&log), 0, "{class}:\n{log}");
    assert_eq!(warning_count(&log), 1, "{class}:\n{log}");
    assert!(
      log.contains("The option 'ja' is MISSING!!"),
      "{class}:\n{log}"
    );
    let words = text(&xml);
    assert_eq!(
      words.split_whitespace().collect::<Vec<_>>(),
      ["\u{2062}", "a", "b", "YES", "SAME"],
      "{class}:\n{xml}"
    );
    assert_eq!(math(&xml), math(&article), "{class}");
  }
}

/// `[pdflatex,ja=standard]` reads bxjsja-standard.def and bxcjkjatype (the CJK package) while `\!` is held, and
/// `\today` prints the date (pdflatex: 0 errors, 0 Warnings, "SAME" then "2026 年 12 月 19 日"). Before: 2 Errors.
#[test]
fn bxjs_ja_standard_builds_today_as_pdflatex() {
  if !latexml::util::test::check_requirements(&["bxjsarticle.cls", "bxcjkjatype.sty"]) {
    return;
  }
  let body = "\\ifx\\kernelbang\\! SAME\\else DIFF\\fi\n\n\\today";
  let (log, xml) = convert(
    &document("[pdflatex,ja=standard]", "bxjsarticle", body),
    false,
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert!(xml.contains("<p>SAME</p>"), "{xml}");
  assert!(
    xml.contains("<p>2026\u{a0}年\u{a0}12\u{a0}月\u{a0}19\u{a0}日</p>"),
    "{xml}"
  );
}
