//! Red/green guards for batch IMGONEDPI: pdfTeX ignores a raster's stated resolution when the image has one inch
//! (226 px) or more per stated dot on either axis, with its Warning, and sizes it at `\pdfimageresolution`
//! (pdftex.web:34495-34505; OXIDIZED_DESIGN_DIVERGENCES #1188). The HTML hint's side is guarded in `latexml_post`
//! (`graphics::tests::a_too_small_resolution_is_read_at_72_dpi`).
use latexml::util::test::{assert_element, convert_bytes_files_then};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_bytes!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// `\sbox0{\includegraphics{…}}` on 300x150 rasters: a PNG and a JPEG stating 1 dpi are read at 72 dpi (pdflatex
/// "png1 301.12425pt." "jpg1 301.12425pt."), as is a PNG stating 0 x 300 dpi (JPEGTOOSMALL), each with one "too small
/// image resolution ignored"; a 2 dpi PNG, which pdfTeX believes (300/226 < 2), is a slip too (OD #1570), and a unit-0 JFIF
/// states none, without a Warning. The edges: 226 px at 1 dpi is ignored (226/226 = 1), a 100x300 one by its height,
/// and under `\pdfimageresolution=300` the 1 dpi PNG is read at 300 (pdftex.web:34511-34515). A file included again
/// does not warn again (pdftex.def reads it once, `\Gread@@pdftex`) unless its `interpolate` or `decodearray`
/// differs (the read's `\Gin@attr@hash`; `interpolate=False` is false, graphicx's `\Gin@boolkey`), where each
/// `\pdfximage` of it does (pdftex.rs `ximage_pages_and_box`, the same rule): 10 Warnings, as pdflatex gives, and the 2 dpi one's. Red (31b1d854284): "png1 21681.0pt." …
/// "res300 21681.0pt." with 0 warnings. Repro package-bindings/includegraphics_too_small_resolution_ignored.
#[test]
fn batchimgonedpi_too_small_resolution_is_ignored_with_its_warning() {
  let one_dpi = repro!("package-bindings/raster_1dpi_300x150.png");
  let (log, xml, ()) = convert_bytes_files_then(
    repro!("package-bindings/includegraphics_too_small_resolution_ignored.tex"),
    &[
      ("a.png", one_dpi),
      (
        "j.jpg",
        repro!("package-bindings/raster_jfif_1dpi_300x150.jpg"),
      ),
      (
        "z.png",
        repro!("package-bindings/raster_phys_x0_300dpi_300x150.png"),
      ),
      ("d.png", repro!("package-bindings/raster_2dpi_300x150.png")),
      (
        "u.jpg",
        repro!("package-bindings/raster_jfif_unit0_density1_300x150.jpg"),
      ),
      ("e.png", repro!("package-bindings/raster_1dpi_226x10.png")),
      ("t.png", repro!("package-bindings/raster_1dpi_100x300.png")),
      ("r.png", one_dpi),
      ("x.png", one_dpi),
    ],
    Some("ar5iv.sty"),
    |_, _| (),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 11), "{log}");
  let warned: Vec<&str> = log
    .lines()
    .filter_map(|line| line.split(" small image resolution ignored in ").nth(1))
    // (on Windows an `\includegraphics` path is spelled with `\`, a `\pdfximage` one with `/`)
    .map(|path| path.rsplit(['/', '\\']).next().unwrap_or(path))
    .collect();
  assert_eq!(
    warned,
    [
      "a.png", "j.jpg", "a.png", "a.png", "z.png", "d.png", "e.png", "t.png", "r.png", "x.png",
      "x.png"
    ],
    "{log}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">png1 301.125pt.\njpg1 301.125pt.\nagain 301.125pt.\ninterpF 301.125pt.\ninterp 301.125pt.\ndecode 301.125pt.\nx0 301.125pt.\npng2 301.125pt.\n\
     unit0 301.125pt.\nedge 226.8475pt.\ntall 301.125pt.\nres300 72.27pt.\nximage.</p>",
  );
}
