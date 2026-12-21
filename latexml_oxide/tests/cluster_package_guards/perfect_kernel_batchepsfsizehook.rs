//! EPSFSIZEHOOK: `\epsfbox` calls the document's `\epsfsize` hook with the natural size, as epsf.tex `\epsfsetsize`
//! (:512-522) and epsfig.sty `\epsf@box` (:69-98) do (KNOWN_PERL_ERRORS #1117). The repros
//! (`tools/perfect_kernel/repros/package-bindings/epsf*_calls_the_epsfsize_hook*.tex`) read `epsfsize_hook.eps`
//! (`%%BoundingBox: 0 0 100 50`) beside them, so the guards are tests rather than rows.

use latexml::util::test::convert_bytes_files_then;

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $path
    ))
  };
}

/// The repro converted with `epsfsize_hook.eps` beside it: (log, every `<graphics>` element, every `<p>` element).
fn convert(tex: &str) -> (String, Vec<String>, Vec<String>) {
  let eps = repro!("epsfsize_hook.eps").as_bytes();
  let (log, xml, ()) = convert_bytes_files_then(
    tex.as_bytes(),
    &[("epsfsize_hook.eps", eps)],
    Some("ar5iv.sty"),
    |_, _| (),
  );
  let all = |pattern: &str| {
    let re = regex::Regex::new(pattern).unwrap();
    re.find_iter(&xml)
      .map(|m| m.as_str().to_string())
      .collect::<Vec<_>>()
  };
  (log, all(r"<graphics [^>]*/>"), all(r"<p [^>]*>[^<]*</p>"))
}

/// epsf.tex: the hook runs at the current level on the file's `%%BoundingBox` (`#1` = 100bp, 6578100sp) and on a
/// `[bb]` (0.5 of 200bp), so a global count it sets and a local `\def` both stay (pdftex: "OLDMAG=1587 X=0",
/// "FLAG=inside", the second graphic 100.37pt). Red (MAIN1425): 1 Error (`\divide` by 0), "OLDMAG=0 X=1000",
/// "FLAG=before", no width on the second graphic. Witness math-ph0303049 (101 Errors, Fatal TooManyErrors).
#[test]
fn epsfbox_calls_the_epsfsize_hook() {
  let (log, graphics, paragraphs) = convert(repro!("epsfbox_calls_the_epsfsize_hook.tex"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(graphics, [
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=42.7pt" xml:id="g1"/>"#,
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=100.4pt" xml:id="g2"/>"#,
  ]);
  assert_eq!(paragraphs, [
    r#"<p xml:id="id1.1">OLDMAG=1587 X=0</p>"#,
    r#"<p xml:id="id2.1">FLAG=inside</p>"#
  ]);
}

/// epsfig.sty: the hook runs in `\epsf@box`'s group on `\Gin@nat@width`, so its global count stays and its local
/// `\def` ends with the graphic (latex: "FLAG=before OLDMAG=1587", the graphic 50.19pt). Red (MAIN1425): "FLAG=before
/// OLDMAG=0", no width. Witness physics0209046 (`\def\epsfsize#1#2{0.5#1}\epsffile{…}` at full width).
#[test]
fn epsfig_epsfbox_calls_the_epsfsize_hook_in_its_group() {
  let (log, graphics, paragraphs) = convert(repro!(
    "epsfig_epsfbox_calls_the_epsfsize_hook_in_its_group.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(graphics, [
    r#"<graphics candidates="epsfsize_hook.eps" graphic="epsfsize_hook.eps" options="width=50.2pt" xml:id="p1.g1"/>"#
  ]);
  assert_eq!(paragraphs, [
    r#"<p xml:id="p1.1">FLAG=before OLDMAG=1587</p>"#
  ]);
}
