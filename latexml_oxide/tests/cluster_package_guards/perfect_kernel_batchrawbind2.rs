//! Guards for batch RAWBIND2 (part b): an old copernicus.cls copy (latexml_contrib `copernicus_cls.rs`) gets the
//! English section names of its own caption block when TeX Live 2025's babel loads `nil` (OD #1273). Part a's
//! tabularht guards are the `% row:` repros `package-bindings/tabularht_*.tex` (`guard_rows::package_bindings`).
use super::{
  convert_files_with,
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::text,
};

/// The class shape, synthesized (8.09 :911-914 and its caption block; 10.1.4 :1345-1398): `english` put before the
/// class options for babel, which TL 2025 does not read, and the names added to `\captionsenglish`/`\captionsngerman`.
fn class(name: &str) -> String {
  format!(
    "\\NeedsTeXFormat{{LaTeX2e}}\n\\ProvidesClass{{{name}}}[2016/01/22 8.09 shape]\n\\LoadClass{{article}}\n\
     \\let\\old@classoptionslist\\@classoptionslist\n\
     \\edef\\@classoptionslist{{english,\\old@classoptionslist}}\n\\RequirePackage{{babel}}\n\
     \\let\\@classoptionslist\\old@classoptionslist\n\
     \\def\\@tempa{{\\def\\introductionname{{Introduction}}\\def\\conclusionname{{Conclusions}}%\n\
     \\def\\competinginterestsname{{Competing interests}}}}\n\
     \\expandafter\\addto\\expandafter\\captionsenglish\\expandafter{{\\@tempa}}\n\
     \\def\\@tempa{{\\def\\introductionname{{Einleitung}}\\def\\conclusionname{{Fazit}}}}\n\
     \\expandafter\\addto\\expandafter\\captionsngerman\\expandafter{{\\@tempa}}\n\
     \\newcommand\\introduction[1][\\introductionname]{{\\section{{#1}}}}\n\
     \\newcommand\\conclusions[1][\\conclusionname]{{\\section{{#1}}}}\n\
     \\newcommand\\competinginterests[1]{{\\section*{{\\competinginterestsname}}#1}}\n"
  )
}

fn document(class: &str, preamble: &str, body: &str) -> String {
  format!(
    "\\documentclass{class}\n{preamble}\n\\begin{{document}}\n\\introduction\nText.\n\\conclusions\nMore.\n\
     {body}\n\\competinginterests{{None.}}\n\\end{{document}}\n"
  )
}

/// The text of each paragraph, in order.
fn paragraphs(xml: &str) -> Vec<String> {
  xml
    .split("<p ")
    .skip(1)
    .map(|p| {
      text(&format!(
        "<p {}",
        p.split("</p>").next().unwrap_or_default()
      ))
    })
    .collect()
}

/// The text of the converted document's section titles, in order, without their numbers (an undefined name's
/// `<ERROR>` reads as the name).
fn titles(xml: &str) -> Vec<String> {
  xml
    .split("<title>")
    .skip(1)
    .map(|t| {
      let t = t.split("</title>").next().unwrap_or_default();
      let t = t.split("</tag>").last().unwrap_or_default();
      let text: String = t
        .split('<')
        .map(|piece| piece.split_once('>').map_or(piece, |(_, text)| text))
        .collect();
      text.split_whitespace().collect::<Vec<_>>().join(" ")
    })
    .collect()
}

/// pdflatex (TL 2025) prints the three headings empty with 5 `!`. Each name the class's English block defines and the
/// document left undefined is the block's (1606.08123, 1810.09239, 2306.03614), one a `\csname` made `\relax` too
/// (the class's availability labels; pdflatex an empty heading, 0 `!`); a name the document defines stays its own
/// (pdflatex: "Overview", 3 `!`). No-regression rows: a language the class options name is babel's (pdflatex
/// "Einleitung", "Fazit", 1 `!`: the German block has no `\competinginterestsname`), and the same shape in another
/// class keeps TL 2025's undefined names (5 `!`).
#[test]
fn an_old_copernicus_copy_gets_its_english_section_names() {
  let interests = "\\competinginterestsname";
  for (cls, options, preamble, errors, expected) in [
    ("copernicus", "", "", 0, [
      "Introduction",
      "Conclusions",
      "Competing interests",
    ]),
    (
      "copernicus",
      "",
      "\\newcommand\\introductionname{Overview}",
      0,
      ["Overview", "Conclusions", "Competing interests"],
    ),
    (
      "copernicus",
      "",
      "\\expandafter\\let\\expandafter\\x\\csname competinginterestsname\\endcsname",
      0,
      ["Introduction", "Conclusions", "Competing interests"],
    ),
    ("copernicus", "[ngerman]", "", 1, [
      "Einleitung",
      "Fazit",
      interests,
    ]),
    ("egu", "", "", 3, [
      "\\introductionname",
      "\\conclusionname",
      interests,
    ]),
  ] {
    let tex = document(&format!("{options}{{{cls}}}"), preamble, "");
    let file = format!("{cls}.cls");
    let (log, xml) = convert_files_with(&tex, &[(&file, &class(cls))], Some("ar5iv.sty"));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (errors, 0),
      "{cls}{options} {preamble}: {log}"
    );
    let titles = titles(&xml);
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    assert_eq!(titles, expected, "{cls}{options} {preamble}: {xml}");
    assert_eq!(
      paragraphs(&xml),
      ["Text.", "More.", "None."],
      "{cls}{options} {preamble}: {xml}"
    );
  }
  // What else a document adds to `\captionsenglish` (none on arXiv): each path of the gate's `\def`, every row 0 `!`
  // under real TeX running the binding's gate code appended to the class (pdflatex TL 2025, which never runs the block:
  // 5 `!`, the headings empty, the same paragraphs). A `\def` with parameters is the real one, local to the group (the
  // document's `\myname` stays its own), `\long` too; a `\csname` name is provided; a later `\def` of a name the
  // block provided wins; a prefix goes to the skipped definition of a name the document defined, not the next command.
  let english = ["Introduction", "Conclusions", "Competing interests"];
  for (preamble, body, expected, more) in [
    (
      "\\addto\\captionsenglish{\\def\\myname#1{N#1}}\\newcommand\\myname[1]{M#1}",
      "X \\myname{x} Y.",
      english,
      "More. X Mx Y.",
    ),
    (
      "\\addto\\captionsenglish{\\long\\def\\myname#1{N#1}}\\newcommand\\myname[1]{M#1}",
      "X \\myname{x} Y.",
      english,
      "More. X Mx Y.",
    ),
    (
      "\\addto\\captionsenglish{\\expandafter\\def\\csname myname\\endcsname{C}}",
      "X \\myname\\ Y.",
      english,
      "More. X C Y.",
    ),
    (
      "\\addto\\captionsenglish{\\def\\introductionname{Overview}}",
      "",
      ["Overview", "Conclusions", "Competing interests"],
      "More.",
    ),
    (
      "\\addto\\captionsenglish{\\long\\def\\zz{Z}\\let\\yy\\relax}\\newcommand\\zz{W}",
      "X \\zz\\ Y.",
      english,
      "More. X W Y.",
    ),
  ] {
    let tex = document("{copernicus}", preamble, body);
    let (log, xml) = convert_files_with(
      &tex,
      &[("copernicus.cls", &class("copernicus"))],
      Some("ar5iv.sty"),
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{preamble}: {log}"
    );
    let titles = titles(&xml);
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    assert_eq!(titles, expected, "{preamble}: {xml}");
    assert_eq!(
      paragraphs(&xml),
      ["Text.", more, "None."],
      "{preamble}: {xml}"
    );
  }
}
