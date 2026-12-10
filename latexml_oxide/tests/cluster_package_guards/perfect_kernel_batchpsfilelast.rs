//! PSFILELAST: a dvips `\special{psfile=f key=value …}` is read to its last value (OD #1282, KNOWN_PERL_ERRORS #1431).
//! The special's text arrives without its braces, and the two readers ended a value only at a space or `}`, so a file
//! name last made no graphic and a key last was dropped. Oracle: latex + dvips, which includes the file with every key
//! (repros `tools/perfect_kernel/repros/graphics-tikz/psfile_special_{last_key,siblings}.tex`); pdflatex cannot judge a
//! DVI special. Witnesses astro-ph9601083, gr-qc9505014, cmp-lg9712009. One minimal document per row (DG 2026-12-09).

use latexml::util::test::xml_elements;

use super::perfect_kernel_batch46::{convert_files, convert_html, error_count, warning_count};

const EPS: &str = "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 200 100\nnewpath 0 0 moveto 200 100 lineto stroke\nshowpage\n";

/// Converts a document whose body is `body` beside `fig1.eps`, and returns its log and its first `<p>`, whole.
fn paragraph(preamble: &str, body: &str) -> (String, String) {
  let tex = format!(
    "\\documentclass{{article}}\n{preamble}\\begin{{document}}\n{body}\n\\end{{document}}\n"
  );
  let (log, xml) = convert_files(&tex, &[("fig1.eps", EPS)]);
  let p = xml_elements(&xml, "p", &[])
    .into_iter()
    .next()
    .unwrap_or_default();
  (log, p)
}

/// Asserts a clean conversion of `body` whose paragraph is `expected`, whole.
#[track_caller]
fn assert_clean_paragraph(body: &str, expected: &str) {
  let (log, p) = paragraph("", body);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(p, expected, "{log}");
}

/// Form A: the file name alone (dvips includes the figure); was no graphic and an Info.
#[test]
fn psfile_name_alone_is_a_graphic() {
  assert_clean_paragraph(
    r"A \special{psfile=fig1.eps}",
    r#"<p>A <graphics candidates="fig1.eps" graphic="fig1.eps" xml:id="p1.g1"/></p>"#,
  );
}

/// Form B: keys first, the name last (astro-ph9601083 `hscale=100 vscale=100 psfile=sketch.ps`); was no graphic.
#[test]
fn psfile_name_last_after_its_keys_is_a_graphic() {
  assert_clean_paragraph(
    r"B \special{hscale=45 vscale=45 psfile=fig1.eps}",
    r#"<p>B <graphics candidates="fig1.eps" graphic="fig1.eps" options="xscale=0.45,yscale=0.45" xml:id="p1.g1"/></p>"#,
  );
}

/// Form C (no-regression, the brief's six forms): a space before the closing brace ended every value already.
#[test]
fn psfile_keys_before_a_trailing_space_are_kept() {
  assert_clean_paragraph(
    r"C \special{psfile=fig1.eps hscale=45 vscale=45 }",
    r#"<p>C <graphics candidates="fig1.eps" graphic="fig1.eps" options="xscale=0.45,yscale=0.45" xml:id="p1.g1"/></p>"#,
  );
}

/// Form D: `angle` last (dvips `-90 @angle`); was not rotated.
#[test]
fn psfile_angle_last_rotates() {
  assert_clean_paragraph(
    r"D \special{psfile=fig1.eps angle=-90}",
    r#"<p>D <graphics candidates="fig1.eps" graphic="fig1.eps" options="angle=-90" xml:id="p1.g1"/></p>"#,
  );
}

/// Form E: `vscale` last (dvips `45 @hscale 45 @vscale`); was `xscale` only, the figure out of proportion.
#[test]
fn psfile_vscale_last_scales_both_ways() {
  assert_clean_paragraph(
    r"E \special{psfile=fig1.eps hscale=45 vscale=45}",
    r#"<p>E <graphics candidates="fig1.eps" graphic="fig1.eps" options="xscale=0.45,yscale=0.45" xml:id="p1.g1"/></p>"#,
  );
}

/// Form F: the only key last (dvips `60 @hscale`); was no option at all.
#[test]
fn psfile_only_key_last_is_kept() {
  assert_clean_paragraph(
    r"F \special{psfile=fig1.eps hscale=60}",
    r#"<p>F <graphics candidates="fig1.eps" graphic="fig1.eps" options="xscale=0.6" xml:id="p1.g1"/></p>"#,
  );
}

/// A quoted name last: its quotes are stripped where the graphic is made (Perl TeX_FileIO.pool.ltxml:207); was no
/// graphic.
#[test]
fn psfile_quoted_name_last_is_a_graphic() {
  assert_clean_paragraph(
    r#"G \special{psfile="fig1.eps"}"#,
    r#"<p>G <graphics candidates="fig1.eps" graphic="fig1.eps" xml:id="p1.g1"/></p>"#,
  );
}

/// A macro's `\special{psfile=#1 hscale=#2}`: the special's text is its expansion, the argument last (dvips
/// `30 @hscale`); was no option.
#[test]
fn psfile_special_in_a_macro_body_keeps_its_last_argument() {
  let (log, p) = paragraph(
    r"\newcommand{\fig}[2]{\special{psfile=#1 hscale=#2}}",
    r"H \fig{fig1.eps}{30}",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    p,
    r#"<p>H <graphics candidates="fig1.eps" graphic="fig1.eps" options="xscale=0.3" xml:id="p1.g1"/></p>"#,
    "{log}"
  );
}

/// `voffset` last: the offsets make the trim (Perl :232-238), whose bottom was 0 (dvips `10 @hoffset 20 @voffset`).
#[test]
fn psfile_voffset_last_trims_the_bottom() {
  assert_clean_paragraph(
    r"I \special{psfile=fig1.eps hoffset=10 voffset=20}",
    r#"<p>I <graphics candidates="fig1.eps" graphic="fig1.eps" options="trim=-10 -20 0 0,clip=true" xml:id="p1.g1"/></p>"#,
  );
}

/// A `psfile=` special with no file name (empty, a space, empty quotes) makes no graphic, as dvips's "No \special
/// psfile was given; figure will be blank": one counted Warning each, naming the special (was an Info).
#[test]
fn psfile_without_a_name_is_a_counted_warning() {
  let (log, p) = paragraph(
    "",
    r#"K \special{psfile=} L \special{psfile= } S \special{psfile=""}"#,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 3), "{log}");
  let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
  assert_eq!(
    warnings,
    [
      "Warning:expected:special A psfile= special without a file name makes no graphic: psfile=",
      "Warning:expected:special A psfile= special without a file name makes no graphic: psfile= ",
      r#"Warning:expected:special A psfile= special without a file name makes no graphic: psfile="""#,
    ],
    "{log}"
  );
  assert_eq!(p, r#"<p>K  L  S</p>"#, "{log}");
}

/// No-regression (the brief's row): a dvips header and a colour special stay an Info each and add nothing.
#[test]
fn other_specials_are_unchanged() {
  let (log, p) = paragraph(
    "",
    r"N \special{! /Ldensity {0.25} def} O \special{color push rgb 1 0 0}X\special{color pop}",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    log
      .lines()
      .filter(|l| l.starts_with("Info:ignored:special"))
      .count(),
    3,
    "{log}"
  );
  assert_eq!(p, r#"<p>N  O X</p>"#, "{log}");
}

/// A missing file keeps post's missing-source Warning, its name last (red: no graphic, no Warning) or first.
#[test]
fn psfile_missing_file_keeps_its_warning() {
  let (log, _html) = convert_html(
    "\\documentclass{article}\n\\begin{document}\nM \\special{psfile=nosuch.eps} \\special{psfile=nosuch2.eps hscale=50}\n\\end{document}\n",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 2), "{log}");
  let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
  assert_eq!(
    warnings,
    [
      "Warning:expected:source No graphic source found; skipping (source was 'nosuch.eps')",
      "Warning:expected:source No graphic source found; skipping (source was 'nosuch2.eps')",
    ],
    "{log}"
  );
}
