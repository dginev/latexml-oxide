//! Guards for batch RAWTEXBYTES: text a binding takes from the paper's own copy of a package, whose characters are
//! themselves in a UTF-8 copy and the document encoding's bytes in an 8-bit one (`raw_tex_quoting_file`,
//! OXIDIZED_DESIGN_DIVERGENCES #1649). Written here, not as `% row:` repros, for the KOI8-R bytes. Our own code is in the
//! repros `unicode-catcodes/our_code_keeps_its_characters_*`. Each pair of files is pdflatex-checked, 0 `!`.
use latexml::util::test::{assert_element, check_requirements, convert_bytes_files_then};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// "Докладчик", "Привет" and "Лемма" in KOI8-R.
const SPEAKER_KOI8R: &[u8] = b"\xe4\xcf\xcb\xcc\xc1\xc4\xde\xc9\xcb";
const HELLO_KOI8R: &[u8] = b"\xf0\xd2\xc9\xd7\xc5\xd4";
const LEMMA_KOI8R: &[u8] = b"\xec\xc5\xcd\xcd\xc1";

/// The XML of `document` with `files` beside it, 0 Errors and 0 Warnings.
fn converted(document: &str, files: &[(&str, &[u8])]) -> String {
  let (log, xml, ()) =
    convert_bytes_files_then(document.as_bytes(), files, Some("ar5iv.sty"), |_, _| ());
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml
}

/// pdflatex prints "∗ <speaker>" in a footnote.
fn speaker_note(encoding: &str, speaker: &[u8], expected: &str) {
  let document = format!(
    r"\documentclass{{article}}
{encoding}
\usepackage{{pos}}
\title{{T}}
\author*{{A. One}}
\begin{{document}}
\maketitle
Hello.
\end{{document}}
"
  );
  let before = r"\ProvidesPackage{pos}[2021/09/21 v2.2]
\newcommand{\speakerFlag}{\ast}
\RenewDocumentCommand\author{sm}{\gdef\pos@names{#2}}
\newcommand{\printAuthors}{\pos@names$^{\speakerFlag}$%
  \renewcommand\thefootnote{$\speakerFlag$}%
  \footnotetext{";
  let after = r"}%
}
\renewcommand{\maketitle}{\begin{center}\@title\par\printAuthors\end{center}}
";
  let copy = [before.as_bytes(), speaker, after.as_bytes()].concat();
  let xml = converted(&document, &[("pos.sty", &copy)]);
  assert_element(
    &xml,
    "contact",
    &["role=\"note\""],
    &format!("<contact name=\"Note:\u{a0}\" role=\"note\">{expected}</contact>"),
  );
}

/// pdflatex prints "Notice: Proceedings, <place>."
fn icml_notice(encoding: &str, place: &[u8], expected: &str) {
  let document = format!(
    r"\documentclass{{article}}
{encoding}
\usepackage[accepted]{{icml2024}}
\begin{{document}}
Notice: \csname Notice@String\endcsname
\end{{document}}
"
  );
  let before = r"\ProvidesPackage{icml2024}[2024/01/01]
\newcommand{\ICML@appearing}{Proceedings, ";
  let after = r".}
\newcommand{\Notice@String}{Preliminary work.}
\DeclareOption{accepted}{\renewcommand{\Notice@String}{\ICML@appearing}}
\ProcessOptions\relax
";
  let copy = [before.as_bytes(), place, after.as_bytes()].concat();
  let xml = converted(&document, &[("icml2024.sty", &copy)]);
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    &format!("<p xml:id=\"p1.1\">Notice: Proceedings, {expected}.</p>"),
  );
}

/// Red (4174f4c73): "Pr貥ntateur", "Montr蠬".
#[test]
fn a_utf8_copys_characters_are_themselves_under_kotex() {
  if !check_requirements(&["kotex.sty"]) {
    return;
  }
  let kotex = r"\usepackage{kotex}";
  speaker_note(kotex, "Pr\u{e9}sentateur".as_bytes(), "Pr\u{e9}sentateur");
  icml_notice(kotex, "Montr\u{e9}al".as_bytes(), "Montr\u{e9}al");
}

/// Control, green before: the copy's bytes are the document encoding's.
#[test]
fn a_koi8r_copys_bytes_are_the_documents() {
  if !check_requirements(&["t2aenc.def"]) {
    return;
  }
  let koi8r = r"\usepackage[T1,T2A]{fontenc}
\usepackage[koi8-r]{inputenc}";
  speaker_note(koi8r, SPEAKER_KOI8R, "Докладчик");
  icml_notice(koi8r, HELLO_KOI8R, "Привет");
}

/// A Springer class's theorem names are its copy's (`theorems::define_theorem_set`), here read after the paper's own
/// class has loaded the encoding; pdflatex "Лемма 1 Tx". Green on 4174f4c73, red on 56b340bc5: "ìÅÍÍÁ 1".
#[test]
fn a_koi8r_class_copys_theorem_names_are_the_documents() {
  if !check_requirements(&["t2aenc.def"]) {
    return;
  }
  let copy = [
    br"\ProvidesClass{svmult}[2007/08/10 v5.4]
\LoadClass{article}
\def\@thmcounterend{.}
\def\spnewtheorem#1#2#3#4{\newtheorem{#1}{#2}}
\spnewtheorem{theorem}{Theorem}{\bfseries}{\itshape}
\spnewtheorem{lemma}{"
      .as_slice(),
    LEMMA_KOI8R,
    br"}{\bfseries}{\itshape}
\endinput
",
  ]
  .concat();
  let own_class = br"\ProvidesClass{mycls}
\RequirePackage[T2A]{fontenc}\RequirePackage[koi8-r]{inputenc}
\LoadClass{svmult}
";
  let document = r"\documentclass{mycls}
\begin{document}
\begin{lemma}Tx\end{lemma}
\end{document}
";
  let xml = converted(document, &[("svmult.cls", &copy), ("mycls.cls", own_class)]);
  assert_element(
    &xml,
    "title",
    &["class=\"ltx_runin\""],
    "<title class=\"ltx_runin\" font=\"bold\"><tag>Лемма 1</tag>.</title>",
  );
}
