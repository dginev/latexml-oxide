//! Red/green guards for batch 79g (complete breakage, user 2026-10-24: a missing image, a broken `\ref` or `\cite` is a
//! readability failure held to 100 %; the fixes are coverage gaps). Each guard converts its repro under
//! `tools/perfect_kernel/repros/`, asserts the diagnostics by count and the element whole.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// A graphic named without its directory is found under an `\input@path` entry, as pdflatex finds it (graphics.sty's
/// `\Gin@getbase` tests each name with `\IfFileExists`, which looks under every `\input@path` entry, latex.ltx:9698
/// `\@iffileonpath`). Red (int79a): "No graphic source found", an `ltx_missing_image` in the HTML — the image search
/// took `\graphicspath`, the search paths and the source directory only. Witness 1112.0840 (8 figures in `graphics/`
/// under its class's `\csdef{input@path}{{style/}{graphics/}{}}`); the box is sized from the file found. Repro
/// package-bindings/includegraphics_on_input_path.
#[test]
fn includegraphics_looks_under_the_input_path() {
  let (log, xml) = convert_files_with(
    repro!("package-bindings/includegraphics_on_input_path.tex"),
    &[(
      "figs/ip_plot.pdf",
      repro!("package-bindings/eps_as_pdf_one.pdf"),
    )],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "graphics",
    &["graphic=\"ip_plot\""],
    r#"<graphics candidates="figs/ip_plot.pdf" cssstyle="width:20.075em; height:10.037em" graphic="ip_plot" xml:id="p1.g1"/>"#,
  );
}

/// A graphic named with quotes inside it is found unquoted, as pdflatex finds it (`\IfFileExists` drops every `"` from a
/// name, `\set@curr@file`'s `\unquote@name`, latex.ltx:9654-9666). Red (int79a): no candidates, an `ltx_missing_image`
/// — the image search stripped only quotes around the whole name. Witnesses 1907.03916 (`{"Figure_2".jpg}`, 5 figures),
/// 2005.11727 (6). Repro package-bindings/includegraphics_quoted_name.
#[test]
fn includegraphics_finds_a_quoted_name_unquoted() {
  let (log, xml) = convert_files_with(
    repro!("package-bindings/includegraphics_quoted_name.tex"),
    &[("ip_plot.pdf", repro!("package-bindings/eps_as_pdf_one.pdf"))],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "graphics",
    &["xml:id=\"p1.g1\""],
    r#"<graphics candidates="ip_plot.pdf" cssstyle="width:20.075em; height:10.037em" graphic="&quot;ip_plot&quot;.pdf" xml:id="p1.g1"/>"#,
  );
}

/// The subfile `subfiles`' `\subfile` loads (subfiles.sty:120-131, by import.sty's `\subimport`) finds the figures it
/// names in its own directory, as pdflatex does. Red (int79a): no candidates — `\subfile` was `\input` (Perl's binding).
/// Witnesses 2209.05589 (`\subfile{./sub/OPA_v2.tex}`, its 11 figures in `sub/`), 2409.12749 (`\subfile{"./conclusion"}`,
/// quoted, which 79g's first cut split with the quote in both halves). Repro
/// package-bindings/subfile_figure_in_its_directory.
#[test]
fn a_subfile_finds_the_figures_in_its_directory() {
  const PART: &str = "\\documentclass[../main.tex]{subfiles}\n\\begin{document}\nPart text. \\includegraphics{sf_plot}\n\\end{document}\n";
  const PART2: &str = "\\documentclass[../main.tex]{subfiles}\n\\begin{document}\nSecond part. \\includegraphics{sf_plot2}\n\\end{document}\n";
  let (log, xml) = convert_files_with(
    repro!("package-bindings/subfile_figure_in_its_directory.tex"),
    &[
      ("sub/part.tex", PART),
      (
        "sub/sf_plot.pdf",
        repro!("package-bindings/eps_as_pdf_one.pdf"),
      ),
      ("sub/part2.tex", PART2),
      (
        "sub/sf_plot2.pdf",
        repro!("package-bindings/eps_as_pdf_one.pdf"),
      ),
    ],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "graphics",
    &["graphic=\"sf_plot\""],
    r#"<graphics candidates="sub/sf_plot.pdf" cssstyle="width:20.075em; height:10.037em" graphic="sf_plot" xml:id="p1.g1"/>"#,
  );
  // the quoted `\subfile{"sub/part2"}` (2409.12749) names the same subfile unquoted
  assert_element(
    &xml,
    "graphics",
    &["graphic=\"sf_plot2\""],
    r#"<graphics candidates="sub/sf_plot2.pdf" cssstyle="width:20.075em; height:10.037em" graphic="sf_plot2" xml:id="p1.g2"/>"#,
  );
  assert!(
    xml.contains("Part text.") && xml.contains("Second part."),
    "{xml}"
  );
}

/// The other document's `.aux`, as xr's `\externaldocument` reads it.
const SUPP_AUX: &str = "\\relax\n\\newlabel{fig:s1}{{S1}{3}}\n\\newlabel{eq:s2}{{S2}{4}}\n";

/// xr's `\externaldocument{supp}` imports the labels of `supp.aux`: `\ref` and `\eqref` print the numbers pdflatex
/// prints ("See Fig. S1, Eq. (S2) and Section 1."), and a label of this document stays a reference post resolves. Red
/// (int79a): xr was a stub, so both references were missing labels. Witnesses 1307.3388 (40 references to its
/// supplement's labels), 1608.05314 (73). Repro package-bindings/xr_external_document_labels.
#[test]
fn xr_prints_the_other_documents_numbers() {
  let (log, xml) = convert_files_with(
    repro!("package-bindings/xr_external_document_labels.tex"),
    &[("supp.aux", SUPP_AUX)],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "ref",
    &["labelref=\"LABEL:fig:s1\""],
    r#"<ref class="ltx_ref_external" labelref="LABEL:fig:s1">S1</ref>"#,
  );
  assert_element(
    &xml,
    "ref",
    &["labelref=\"LABEL:eq:s2\""],
    r#"<ref class="ltx_ref_external" labelref="LABEL:eq:s2">S2</ref>"#,
  );
  assert_element(
    &xml,
    "ref",
    &["labelref=\"LABEL:sec:main\""],
    r#"<ref labelref="LABEL:sec:main"/>"#,
  );
}

/// A label the other document and this one both hold is this document's, as in pdflatex, whose own `.aux`, read at
/// `\begin{document}`, redefines the `\r@sec:main` xr made: post drops the imported text and links the reference to the
/// section here, while the imported-only label stays its text with no missing-label mark.
#[test]
fn xr_yields_to_a_label_of_this_document() {
  let aux = format!("{SUPP_AUX}\\newlabel{{sec:main}}{{{{X}}{{1}}}}\n");
  let html = html_of(
    repro!("package-bindings/xr_external_document_labels.tex"),
    &[("supp.aux", &aux)],
  );
  assert!(
    html.contains(r##"<a href="#S1" title="1 Main" class="ltx_ref"><span class="ltx_text ltx_ref_tag">1</span></a>"##),
    "{html}"
  );
  assert!(
    html.contains(r#"<span class="ltx_ref ltx_ref_external ltx_ref_self">S1</span>"#),
    "{html}"
  );
  assert!(!html.contains("ltx_missing_label"), "{html}");
}

/// An empty reference to a label no element holds shows the label key and is marked `broken` (Perl
/// Post/CrossRef.pm:346-348); a resolved one beside it keeps its number. Red (main b378fde): the missing reference was
/// left empty ("See Theorem ."). Witnesses 0801.2274, math0509535, math0511748, math0605416. Repro
/// cross-references/unresolved_ref_shows_its_label (batch REFMISSINGTEXT).
#[test]
fn an_unresolved_ref_shows_its_label_key() {
  let dir = tempfile::tempdir().expect("create tempdir");
  let tex = repro!("cross-references/unresolved_ref_shows_its_label.tex");
  std::fs::write(dir.path().join("t.tex"), tex).expect("write t.tex");
  let args = "t.tex --post --dest=t.xml --nocomments --preload=ar5iv.sty --timeout=110";
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(args.split(' '))
    .current_dir(dir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  let xml = std::fs::read_to_string(dir.path().join("t.xml")).expect("read t.xml");
  let missing =
    r#"<ref labelref="LABEL:nosuch" class="ltx_missing_label" broken="1">LABEL:nosuch</ref>"#;
  assert_element(&xml, "ref", &[r#"labelref="LABEL:nosuch""#], missing);
  let resolved = r##"<ref labelref="LABEL:sec:intro" idref="S1" href="#S1" title="1 Intro"><text class="ltx_ref_tag">1</text></ref>"##;
  assert_element(&xml, "ref", &[r#"labelref="LABEL:sec:intro""#], resolved);
}

/// `tex` (and `files`) converted to HTML by the binary in a directory of their own, as a paper is (the `\ref` text is
/// the post-processor's): its HTML, the conversion free of errors and warnings.
fn html_of(tex: &str, files: &[(&str, &str)]) -> String {
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), tex).expect("write t.tex");
  for (name, content) in files {
    std::fs::write(workdir.path().join(name), content).expect("write a file");
  }
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "t.tex",
      "--dest",
      "t.html",
      "--nocomments",
      "--timeout=110",
      "--preload=ar5iv.sty",
    ])
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  std::fs::read_to_string(workdir.path().join("t.html")).expect("read t.html")
}

/// `\begin{thebibliography}` takes one token as its argument, as TeX does (revtex4.cls:5549 `[1]`): a placeholder
/// `\bibitem` that opens no entry is the widest label, and the entries after it keep their keys. Red (int79b): the
/// bibliography read only a braced argument (Perl's leniency), so the bare `\bibitem` took the next `\bibitem` as its key,
/// entry a was lost (`<ltx:bibitem> isn't allowed in <ltx:tag>`) and `\cite{a}` left without a target. A `\bibitem{x}`
/// right after `\begin{thebibliography}` still opens its entry. Witness 1203.4144 (`\bibitem` then `\bibitem{Moffatt}`).
/// Repro index-bib/thebibliography_placeholder_bibitem_is_the_width.
#[test]
fn a_placeholder_bibitem_is_the_bibliography_width() {
  let (log, xml) = convert_files_with(
    repro!("index-bib/thebibliography_placeholder_bibitem_is_the_width.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "bibitem",
    &["key=\"a\""],
    r#"<bibitem key="a" xml:id="bib.bib1"><tags><tag role="number">1</tag><tag role="refnum">[1]</tag><tag role="key">a</tag></tags><bibblock> Entry A.</bibblock></bibitem>"#,
  );
  assert_element(
    &xml,
    "bibitem",
    &["key=\"b\""],
    r#"<bibitem key="b" xml:id="bib.bib2"><tags><tag role="number">2</tag><tag role="refnum">[2]</tag><tag role="key">b</tag></tags><bibblock> Entry B.</bibblock></bibitem>"#,
  );
}

/// A `\graphicspath` or `\svgpath` entry that is absolute as this platform reads it is searched as written, not joined
/// under the source directory: Perl `graphics.sty.ltxml` L257 and `svg.sty.ltxml` L43
/// `pathname_absolute(pathname_canonical($dir), $root)`. Red on Windows only (UTILDRY F4): a `C:/…` entry does not
/// start with `/`, so it was joined under the source directory and the figure was missing. Each figure lies in its own
/// folder outside the source directory, named only by its own path command, under the target's temporary directory (a
/// runner's `%TEMP%` can hold an 8.3 `~1`); `_` and `~` are read as text. A figure is found when its `candidates` names
/// it (written relative to the source directory, so only the file name is compared).
#[test]
fn an_absolute_graphics_path_is_searched_as_written() {
  let tmp = env!("CARGO_TARGET_TMPDIR");
  std::fs::create_dir_all(tmp).unwrap();
  let (graphics, svgs) = (
    tempfile::tempdir_in(tmp).expect("tempdir"),
    tempfile::tempdir_in(tmp).expect("tempdir"),
  );
  std::fs::write(
    graphics.path().join("f4_plot.pdf"),
    repro!("package-bindings/eps_as_pdf_one.pdf"),
  )
  .unwrap();
  std::fs::write(
    svgs.path().join("f4_icon.svg"),
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"20\" height=\"10\"><rect width=\"20\" height=\"10\"/></svg>\n",
  )
  .unwrap();
  let slashed = |dir: &tempfile::TempDir| dir.path().to_string_lossy().replace('\\', "/");
  let (graphics_dir, svg_dir) = (slashed(&graphics), slashed(&svgs));
  let tex = format!(
    "\\documentclass{{article}}\n\\catcode`\\_=12 \\catcode`\\~=12\n\\usepackage{{graphicx}}\n\
     \\usepackage{{svg}}\n\\svgpath{{{{{svg_dir}/}}}}\n\\graphicspath{{{{{graphics_dir}/}}}}\n\\begin{{document}}\n\
     \\includegraphics{{f4_plot}} \\includesvg{{f4_icon}}\n\\end{{document}}\n"
  );
  let (log, xml) = convert_files_with(&tex, &[], Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for figure in ["f4_plot.pdf", "f4_icon.svg"] {
    let found = regex::Regex::new(&format!(
      r#"candidates="([^"]*[/\\])?{}""#,
      regex::escape(figure)
    ))
    .unwrap();
    assert!(found.is_match(&xml), "{figure} not found:\n{xml}");
  }
}
