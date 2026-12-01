//! REG423A: four binding regressions of arXiv run 423. revtex3_support's `\[` pairs with the kernel's `\]` again under
//! the `amsmath` option (#929 made amsmath's `\]` an `\end{equation*}`); a control character in a natbib label's
//! full-author part, which a `\citet` never prints, is dropped with a Warning (SBX419A's `.bib` rule); manyfoot's
//! series command calls the kernel's footnote by its target, so `\let\footnote\footnoteA` no longer recurses; and
//! `\author`/`\title` are gobbled in a PDF string, as hyperref gobbles authblk's and amsart's optional-argument setters.
use latexml::util::test::convert_with;

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::{creators, text},
};

macro_rules! repro {
  ($topic:literal, $name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/",
      $topic,
      "/",
      $name,
      ".tex"
    ))
  };
}

/// The elements `<tag …>…</tag>` of `xml`, whole, in order.
fn elements<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
  let (open, bare, close) = (format!("<{tag} "), format!("<{tag}>"), format!("</{tag}>"));
  let mut found = Vec::new();
  let mut rest = xml;
  while let Some(start) = [rest.find(&open), rest.find(&bare)]
    .into_iter()
    .flatten()
    .min()
  {
    let end = rest[start..]
      .find(&close)
      .map_or(rest.len(), |e| start + e + close.len());
    found.push(&rest[start..end]);
    rest = &rest[end..];
  }
  found
}

/// `\documentstyle[aps,amsmath]{revtex}`: each `\[ … \]` is revtex3_support's `ltx:equation`, closed by the kernel's
/// `\]`, and amsmath's own `{equation*}` stays whole. Witnesses hep-ph9902257, cond-mat0011495.
#[test]
fn revtex3_display_brackets_pair_under_amsmath() {
  let (log, xml) = convert_with(
    repro!("package-bindings", "revtex3_amsmath_display_brackets"),
    Some("ar5iv.sty"),
  );
  let equations = elements(&xml, "equation");
  let displays: Vec<usize> = equations
    .iter()
    .map(|e| e.matches("<Math mode=\"display\"").count())
    .collect();
  let texts: Vec<&str> = equations
    .iter()
    .filter_map(|e| {
      e.split_once(" tex=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
    })
    .map(|(tex, _)| tex)
    .collect();
  assert!(
    (error_count(&log), warning_count(&log)) == (0, 0)
      && displays == [1, 1, 1]
      && texts == ["a=b", "c=d", "e=f"],
    "E/W ({}, {}), displays {displays:?}, texts {texts:?}\n{xml}\n{log}",
    error_count(&log),
    warning_count(&log)
  );
}

/// A control character in natbib's full-author part (2405.13505's U+000B) is dropped with one Warning; one the
/// document declared (`\DeclareUnicodeCharacter`) keeps its meaning, and one in the short part, which pdflatex prints
/// at the `\citet`, still errs. The drop judges the meaning: the bytes 0x80-0x9F of the pdfTeX byte mouth (CJKutf8)
/// and cp1252's `Š` are letters, kept; native `[utf8]` with the same names is the control row (green on round 0).
#[test]
fn natbib_full_author_control_character_dropped() {
  let tex = repro!("unicode-catcodes", "natbib_fullauthors_control_character");
  let full = |xml: &str| -> Vec<String> {
    elements(xml, "tag")
      .into_iter()
      .filter(|t| t.contains("role=\"fullauthors\""))
      .map(text)
      .collect()
  };
  let mut wrong = Vec::new();
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  let dropped = "Warning:unexpected:U+000B The full-author part of the label of the bibliography entry k holds the \
                 control character U+000B, dropped";
  if (error_count(&log), warning_count(&log)) != (0, 1)
    || !log.contains(dropped)
    || full(&xml) != ["Smith, Sumak, &amp; Jones"]
  {
    wrong.push(format!("repro: fullauthors {:?}\n{xml}\n{log}", full(&xml)));
  }
  let declared = tex.replace(
    "\\usepackage{natbib}",
    "\\usepackage{natbib}\n\\DeclareUnicodeCharacter{000B}{X}",
  );
  let (log, xml) = convert_with(&declared, Some("ar5iv.sty"));
  if (error_count(&log), warning_count(&log)) != (0, 0)
    || full(&xml) != ["Smith, XSumak, &amp; Jones"]
  {
    wrong.push(format!(
      "declared: fullauthors {:?}\n{xml}\n{log}",
      full(&xml)
    ));
  }
  let short = tex
    .replace("{^^K{S}}umak", "{\\v{S}}umak")
    .replace("{{Smith} {et~al.}(2020)", "{{Sm^^Kith} {et~al.}(2020)");
  let (log, _) = convert_with(&short, Some("ar5iv.sty"));
  if (error_count(&log), warning_count(&log)) != (2, 0)
    || !log.contains("Error:latex:\\GenericError LaTeX Error: Unicode character ^^K (U+000B)")
  {
    wrong.push(format!("short part: {log}"));
  }
  let byte_mouth = repro!("unicode-catcodes", "natbib_fullauthors_byte_mouth");
  let polish = byte_mouth.replace(
    "{王 et~al.(2020)王, 张, and 李}",
    "{Kowalski et~al.(2020)Kowalski, Łukasz, and Ćwik}",
  );
  let native = polish
    .replace("\\usepackage{CJKutf8}", "\\usepackage[utf8]{inputenc}")
    .replace("\\begin{CJK}{UTF8}{gbsn}\n", "")
    .replace("\\end{CJK}\n", "")
    .replace("见 ", "See ")
    .replace(" 和 ", " and ")
    .replace("王, 张, 李, 标题", "Title");
  for (row, tex, names) in [
    ("CJKutf8", byte_mouth, "王, 张, and 李"),
    ("CJKutf8 Polish", &polish, "Kowalski, Łukasz, and Ćwik"),
    (
      "cp1252",
      repro!("unicode-catcodes", "natbib_fullauthors_cp1252"),
      "Smith, Šumak, and Jones",
    ),
    ("native utf8 Polish", &native, "Kowalski, Łukasz, and Ćwik"),
  ] {
    let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
    if (error_count(&log), warning_count(&log)) != (0, 0) || full(&xml) != [names] {
      wrong.push(format!("{row}: fullauthors {:?}\n{xml}\n{log}", full(&xml)));
    }
  }
  assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// `\let\footnote\footnoteA`: series A's note and series B's (`\footnoteR`), each once, no recursion. Witnesses
/// 2208.12850, 2003.03900.
#[test]
fn manyfoot_series_survives_footnote_let() {
  let (log, xml) = convert_with(
    repro!("package-bindings", "manyfoot_footnote_let_to_series"),
    Some("ar5iv.sty"),
  );
  // (each note's mark and its text after its tags)
  let notes: Vec<(String, String)> = elements(&xml, "note")
    .into_iter()
    .map(|n| {
      let mark = n
        .split_once(" mark=\"")
        .and_then(|(_, r)| r.split_once('"'))
        .map(|(m, _)| m);
      let body = n.split_once("</tags>").map_or(n, |(_, b)| b);
      (mark.unwrap_or_default().to_string(), text(body))
    })
    .collect();
  let expected = [("1", "A note."), ("1", "Remark.")].map(|(m, t)| (m.to_string(), t.to_string()));
  assert!(
    (error_count(&log), warning_count(&log)) == (0, 0) && notes == expected,
    "notes {notes:?}\n{xml}\n{log}"
  );
}

/// `\hypersetup{pdfauthor={\author}}` under authblk, and amsart's `pdftitle={\title}`: the setter is gobbled in the PDF
/// string, the frontmatter untouched. Witnesses 2106.01149, 2407.09052, 1904.11039.
#[test]
fn pdf_string_gobbles_frontmatter_setters() {
  let mut wrong = Vec::new();
  let (log, xml) = convert_with(
    repro!("package-bindings", "hyperref_pdfauthor_frontmatter_setter"),
    Some("ar5iv.sty"),
  );
  let found = creators(&xml);
  if (error_count(&log), warning_count(&log)) != (0, 0)
    || found != [vec!["Ann Smith", "affiliation=Univ X"]]
  {
    wrong.push(format!("authblk: creators {found:?}\n{xml}\n{log}"));
  }
  // The lock is back once the PDF string is made: a document's later `\renewcommand\author` is refused as before.
  let renewed = repro!("package-bindings", "hyperref_pdfauthor_frontmatter_setter").replace(
    "\\hypersetup{pdfauthor={\\author}}\n",
    "\\hypersetup{pdfauthor={\\author}}\n\\renewcommand{\\author}[2][]{HIJACK}\n",
  );
  let (log, xml) = convert_with(&renewed, Some("ar5iv.sty"));
  let found = creators(&xml);
  let refused = log
    .matches("Info:ignore:\\author Ignoring redefinition of \\author")
    .count();
  if (error_count(&log), warning_count(&log), refused) != (0, 0, 1)
    || found != [vec!["Ann Smith", "affiliation=Univ X"]]
  {
    wrong.push(format!(
      "renewed after the PDF string: refusals {refused}, creators {found:?}\n{xml}\n{log}"
    ));
  }
  let amsart = r"\documentclass{amsart}
\usepackage{hyperref}
\title{The Title}
\author{Ann Smith}
\hypersetup{pdftitle={\title},pdfauthor={\author}}
\begin{document}
\maketitle
Text.
\end{document}";
  let (log, xml) = convert_with(amsart, Some("ar5iv.sty"));
  let titles: Vec<String> = elements(&xml, "title").into_iter().map(text).collect();
  let found = creators(&xml);
  if (error_count(&log), warning_count(&log)) != (0, 0)
    || titles != ["The Title"]
    || found != [vec!["Ann Smith"]]
  {
    wrong.push(format!(
      "amsart: titles {titles:?}, creators {found:?}\n{xml}\n{log}"
    ));
  }
  assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}
