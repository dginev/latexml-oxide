//! Red/green guards for batch EQUALHATAMS: amsmath's accents are robust (amsmath.sty:777 then :754-758
//! `\MakeRobust`, OXIDIZED_DESIGN_DIVERGENCES #1310), so a bare `\hat` survives ifthen's `\equal` and
//! `\protected@edef` (2509.20986), and accents.sty's `\underaccent` still takes it for an accent.
use latexml::util::test::{assert_element, element_count};

use super::perfect_kernel_batch46::{error_count, warning_count};

fn convert_counted(tex: &str) -> (String, String) {
  latexml::util::test::convert_with(tex, Some("ar5iv.sty"))
}

fn fatal_count(log: &str) -> usize { log.lines().filter(|l| l.starts_with("Fatal:")).count() }

/// `\feat[\hat]` and `\feat[\Tilde]` (`\Tilde` bound to amsmath's `\tilde`) through ifthen's `\equal{#1}{}`, bare
/// `\bar`/`\check` in an `\equal` in and out of math, and `\protected@edef\x{\hat}` then `$\x{F}$`: pdflatex 0 errors,
/// "F̂l F̃l N N F̂"; before, each `\equal` read `}` as `\hat#1`'s argument (12 Errors) and the `\protected@edef` row lost
/// its accent.
#[test]
fn amsmath_accent_robust_survives_equal() {
  let (log, xml) = convert_counted(include_str!(
    "../../../tools/perfect_kernel/repros/ams-internals/amsmath_accent_robust_survives_equal.tex"
  ));
  assert_eq!(
    (error_count(&log), fatal_count(&log), warning_count(&log)),
    (0, 0, 0),
    "{log}"
  );
  assert_eq!(element_count(&xml, "Math", &[]), 4, "{xml}");
  for (m, expected) in (1..).zip([
    r#"<Math mode="inline" tex="\hat{F}_{l}" text="(hat@(F)) _ l" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok role="SUBSCRIPTOP" scriptpos="post1"/><XMApp xml:id="p1.m1.1.1.2"><XMTok name="hat" role="OVERACCENT" stretchy="false">^</XMTok><XMTok font="italic" role="UNKNOWN">F</XMTok></XMApp><XMTok font="italic" fontsize="70%" role="UNKNOWN">l</XMTok></XMApp></XMath></Math>"#,
    r#"<Math mode="inline" tex="\tilde{F}_{l}" text="(tilde@(F)) _ l" xml:id="p1.m2"><XMath xml:id="p1.m2.1"><XMApp xml:id="p1.m2.1.1"><XMTok role="SUBSCRIPTOP" scriptpos="post1"/><XMApp xml:id="p1.m2.1.1.2"><XMTok name="tilde" role="OVERACCENT" stretchy="false">~</XMTok><XMTok font="italic" role="UNKNOWN">F</XMTok></XMApp><XMTok font="italic" fontsize="70%" role="UNKNOWN">l</XMTok></XMApp></XMath></Math>"#,
    r#"<Math mode="inline" tex="N" text="N" xml:id="p1.m3"><XMath xml:id="p1.m3.1"><XMTok font="italic" role="UNKNOWN">N</XMTok></XMath></Math>"#,
    r#"<Math mode="inline" tex="\hat{F}" text="hat@(F)" xml:id="p1.m4"><XMath xml:id="p1.m4.1"><XMApp xml:id="p1.m4.1.1"><XMTok name="hat" role="OVERACCENT" stretchy="false">^</XMTok><XMTok font="italic" role="UNKNOWN">F</XMTok></XMApp></XMath></Math>"#,
  ]) {
    assert_element(&xml, "Math", &[&format!(r#"xml:id="p1.m{m}""#)], expected);
  }
}

/// accents.sty's `\underaccent{\hat}{x}` under amsmath: `\lx@if@isaccent` reads the robust `\hat`'s argument count
/// through its `\protect \hat␣`, so the hat stays an UNDERACCENT of x, as in Perl (accents.sty.ltxml:39-47) and
/// pdflatex, not an accent over an empty nucleus; a `.` is no accent (`\lx@underaccentset`). A no-regression guard for
/// the `\lx@if@isaccent` co-change (red with amsmath's accents robust and the test unchanged).
#[test]
fn accents_underaccent_takes_robust_ams_accent() {
  let (log, xml) = convert_counted(include_str!(
    "../../../tools/perfect_kernel/repros/ams-internals/accents_underaccent_robust_ams_accent.tex"
  ));
  assert_eq!(
    (error_count(&log), fatal_count(&log), warning_count(&log)),
    (0, 0, 0),
    "{log}"
  );
  for (m, expected) in (1..).zip([
    r#"<Math mode="inline" tex="\underaccent{\hat}{x}" text="hat@(x)" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok name="hat" role="UNDERACCENT" stretchy="false">^</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok></XMApp></XMath></Math>"#,
    r#"<Math mode="inline" tex="\underaccent{\tilde}{y}" text="tilde@(y)" xml:id="p1.m2"><XMath xml:id="p1.m2.1"><XMApp xml:id="p1.m2.1.1"><XMTok name="tilde" role="UNDERACCENT" stretchy="false">~</XMTok><XMTok font="italic" role="UNKNOWN">y</XMTok></XMApp></XMath></Math>"#,
    r#"<Math mode="inline" tex="\underaccent{.}{z}" text=".@(z)" xml:id="p1.m3"><XMath xml:id="p1.m3.1"><XMApp xml:id="p1.m3.1.1"><XMTok fontsize="70%" role="UNDERACCENT">.</XMTok><XMTok font="italic" role="UNKNOWN">z</XMTok></XMApp></XMath></Math>"#,
  ]) {
    assert_element(&xml, "Math", &[&format!(r#"xml:id="p1.m{m}""#)], expected);
  }
}

/// An accent of amsmath in text inside a `.bib` title, which the post-processor's run reads: a Warning as in the document,
/// no Error (OXIDIZED_DESIGN_DIVERGENCES #1310; 2512.08917), and the accent on the page. Binary-driven, for the `.bib`.
#[test]
fn an_accent_in_a_bib_title_warns() {
  let dir = tempfile::tempdir().expect("create tempdir");
  let name = "accent_in_text_warns_as_the_kernels";
  for (ext, text) in [
    (
      "tex",
      include_str!(
        "../../../tools/perfect_kernel/repros/ams-internals/accent_in_text_warns_as_the_kernels.tex"
      ),
    ),
    (
      "bib",
      include_str!(
        "../../../tools/perfect_kernel/repros/ams-internals/accent_in_text_warns_as_the_kernels.bib"
      ),
    ),
  ] {
    std::fs::write(dir.path().join(format!("{name}.{ext}")), text).expect("write the repro");
  }
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "--preload=ar5iv.sty",
      "--nocomments",
      "--timeout=110",
      "--dest=t.html",
    ])
    .arg(format!("{name}.tex"))
    .current_dir(dir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr);
  // 10 in the document (the repro's row), 1 in the title
  assert_eq!(
    (error_count(&log), fatal_count(&log), warning_count(&log)),
    (0, 0, 11),
    "{log}"
  );
  let page = std::fs::read_to_string(dir.path().join("t.html")).expect("read the page");
  assert!(
    page.contains(
      r#"<span class="ltx_text ltx_bib_title">B <math id="bib.bib1.m1" class="ltx_Math" display="inline" intent=":literal"><mover accent="true"><mtext>b</mtext><mo>˘</mo></mover></math></span>"#
    ),
    "{page}"
  );
}
