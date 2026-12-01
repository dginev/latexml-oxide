//! Red/green guards for batch D4UNITS (FIGURE_MODEL.md batch UNITS, rulings D-45.1 and D-46): a raster graphic's box at
//! digestion is its pixels at the density the file states, else at pdfTeX's `\pdfimageresolution` = 72 dpi, with
//! graphicx's sizes applied in pt (OXIDIZED_DESIGN_DIVERGENCES #1188; Perl Util/Image.pm:37, :271 read them at 100 dpi).
//! The px hints at 96 per inch (#1189) are guarded in `latexml_post` (`graphics::tests`).
use latexml::util::test::{assert_element, convert_bytes_files_then, kpse_has};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_bytes!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// `\sbox0{\includegraphics[…]{…}}`: a densityless 200x100 px PNG is 200bp, a 300 dpi PNG and a 150 dpi JPEG are their
/// pixels at that density, and `width=`/`height=`/`scale=`/`angle=`/`trim=` act on that box in pt as pdfTeX's do
/// (pdflatex: "natural 200.7495pt 100.37474pt." … "trim 100.3745pt 100.37474pt."). An extensionless name takes the file
/// pdfTeX picks: `fig.pdf` before `fig.png`, `pic.png` before `pic.eps` (pdftex.def `\Gin@extensions`). Red (D4UNITS0):
/// "natural 144.54pt 72.27pt." "png 300dpi 433.62pt 216.81pt." "width 99.7326pt 49.8663pt." "trim 44.8074pt 72.27pt.".
/// Repro package-bindings/includegraphics_raster_box_is_its_pixels_at_their_density.
#[test]
fn batchd4units_raster_box_is_its_pixels_at_their_density() {
  let densityless = repro!("package-bindings/raster_densityless_200x100.png");
  let dpi300 = repro!("package-bindings/raster_300dpi_600x300.png");
  let (log, xml, ()) = convert_bytes_files_then(
    repro!("package-bindings/includegraphics_raster_box_is_its_pixels_at_their_density.tex"),
    &[
      ("n.png", densityless),
      ("d.png", dpi300),
      (
        "j.jpg",
        repro!("package-bindings/raster_150dpi_300x150.jpg"),
      ),
      ("fig.png", dpi300),
      ("fig.pdf", repro!("package-bindings/eps_as_pdf_one.pdf")),
      ("pic.eps", repro!("package-bindings/eps_as_pdf_two.eps")),
      ("pic.png", densityless),
    ],
    Some("ar5iv.sty"),
    |_, _| (),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">natural 200.75pt 100.375pt.\npng 300dpi 144.54pt 72.27pt.\njpeg 150dpi 144.54pt 72.27pt.\n\
     width 100.0pt 50.0pt.\nheight 50.0pt 25.0pt.\nscale 100.375pt 50.1875pt.\ninch 72.26999pt 36.135pt.\n\
     angle 100.375pt 200.75pt.\ntrim 100.375pt 100.375pt.\npdf beside png 200.75pt 100.375pt.\n\
     png beside eps 200.75pt 100.375pt.</p>",
  );
}

/// An extensionless name found in the TeX tree takes the first of `\Gin@extensions` kpathsea finds, as graphics.sty's
/// `\@for` over `\Gin@getbase` does (graphics.sty:206-209): mwe's `example-image` is its `.pdf`, 321.2pt (pdflatex
/// "A 321.19922pt 240.8994pt."), not the `.png` beside it, and a declared `.png,.pdf` takes the `.png`. Distinct from
/// the guard above, whose candidates are all in the source directory: this is the kpsewhich path
/// (util/image.rs `image_candidates_with`). Red (4dda3004add): "A 401.5pt 301.125pt." … "M 100.0pt 75.0pt.". Repro
/// package-bindings/includegraphics_texmf_name_takes_the_first_gin_extension.
#[test]
fn batchd4units_texmf_name_takes_the_first_gin_extension() {
  // mwe's images are the TeX tree's, not the repo's: a tree without them (a minimal TeX Live) skips visibly.
  let mwe = [
    "example-image.pdf",
    "example-image.png",
    "example-image-a.pdf",
    "example-image-1x1.pdf",
  ];
  if let Some(missing) = mwe.iter().find(|file| !kpse_has(file)) {
    eprintln!(
      "SKIP batchd4units_texmf_name_takes_the_first_gin_extension: {missing} is not in this TeX tree"
    );
    return;
  }
  let (log, xml, ()) = convert_bytes_files_then(
    repro!("package-bindings/includegraphics_texmf_name_takes_the_first_gin_extension.tex"),
    &[
      (
        "foo.png",
        repro!("package-bindings/raster_300dpi_600x300.png"),
      ),
      ("foo.pdf", repro!("package-bindings/eps_as_pdf_one.pdf")),
    ],
    Some("ar5iv.sty"),
    |_, _| (),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">A 321.2pt 240.9pt.\nB 321.2pt 240.9pt.\nC 200.75pt 200.75pt.\nD 401.5pt 301.125pt.\n\
     F 401.5pt 301.125pt.\nH 321.2pt 240.9pt.\nI 160.6pt 120.45pt.\nJ 200.75pt 100.375pt.\nL 321.2pt 240.9pt.\n\
     M 100.0pt 75.0pt.</p>",
  );
}

/// A JPEG's density is its first segment's, as pdfTeX's `read_jpg_info` reads it (writejpg.c): an Exif-only file's
/// 300 dpi counts, a unit-0 JFIF before that Exif states none, and a 30000 px/cm JFIF is above pdfTeX's 65535 cap
/// (pdftex.web:34488-34491), ignored with a warning each; a raster stating none is read at `\pdfimageresolution`, the
/// register at the `\includegraphics` (pdftex.web:34511-34515: 0 means 72, 70000 is 65535). Distinct from the guards
/// above: the JPEG segment reader and the register, not the PNG's density or the candidate pick. pdflatex: "exif
/// 72.2698pt." … "res70000 0.44104pt.". Red (b8358aa0b28): "exif 301.125pt." "jfif big 0.28453pt." "res300 200.75pt."
/// … with 0 warnings. Repro package-bindings/includegraphics_jpeg_density_and_pdfimageresolution.
#[test]
fn batchd4units_jpeg_density_and_pdfimageresolution() {
  let densityless = repro!("package-bindings/raster_densityless_200x100.png");
  let big = repro!("package-bindings/raster_jfif_30000dpcm_300x150.jpg");
  let (log, xml, ()) = convert_bytes_files_then(
    repro!("package-bindings/includegraphics_jpeg_density_and_pdfimageresolution.tex"),
    &[
      (
        "e.jpg",
        repro!("package-bindings/raster_exif_300dpi_300x150.jpg"),
      ),
      (
        "f.jpg",
        repro!("package-bindings/raster_jfif_unit0_exif_300dpi_300x150.jpg"),
      ),
      ("b.jpg", big),
      ("b96.jpg", big),
      ("p300.png", densityless),
      ("p0.png", densityless),
      ("p96.png", densityless),
      ("r.png", densityless),
    ],
    Some("ar5iv.sty"),
    |_, _| (),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 2), "{log}");
  assert_eq!(
    log.matches("too large image resolution ignored").count(),
    2,
    "{log}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">exif 72.27pt.\njfif0 exif 301.125pt.\njfif big 301.125pt.\nres300 48.18pt.\nres0 200.75pt.\n\
     res96 150.5625pt.\nres96 big 225.84375pt.\nres70000 0.4411pt.</p>",
  );
}
