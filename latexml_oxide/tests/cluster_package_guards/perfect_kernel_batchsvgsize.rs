//! Red/green guards for batch SVGSIZE: a PDF drawn as an SVG is shown at the size TeX sets it, 96 px to the inch, and a
//! page other than the first has its own box. Each guard converts its repro under
//! `tools/perfect_kernel/repros/graphics-post/` to HTML.
use std::process::Command;

use super::perfect_kernel_batchpostimg::{Page, page_of};

/// Whether a vector converter is installed; without one, the skip is printed.
pub(super) fn draws_a_pdf_as_svg() -> bool {
  let installed = |tool: &&str| Command::new(tool).arg("--version").output().is_ok();
  let any = ["mutool", "pdftocairo"].iter().any(installed);
  if !any {
    assert!(
      std::env::var_os("LATEXML_SVG_TESTS").is_none(),
      "LATEXML_SVG_TESTS is set but neither mutool nor pdftocairo is on PATH"
    );
    latexml::util::test::skip_this("neither mutool nor pdftocairo on PATH");
  }
  any
}

/// The sizes the page states for its images, `width height`; `None` where no vector converter is installed (macOS CI): the
/// PDF is then drawn as pixels, with a Warning, and its size is that of whole pixels.
fn image_sizes(page: &Page) -> Option<Vec<&str>> {
  assert_eq!(page.counts.0, 0, "{}", page.log);
  if !draws_a_pdf_as_svg() {
    return None;
  }
  assert_eq!(page.counts.1, 0, "{}", page.log);
  (page.images.iter())
    .map(|image| image.split_once(' ').map(|(_, size)| size))
    .collect()
}

/// With `scale=`, cut, in a cell, a subfigure or `{overpic}`, and with no option at all, the size stated is pdflatex's box:
/// mutool's root in bare bp made it 3/4 of that. A small page scaled up is not rounded first (35bp x 19.1bp, five times).
/// Witnesses 2001.10058, 1705.01641, 1906.06138, 2410.21246, 2309.15240.
#[test]
fn a_scaled_pdf_is_drawn_at_texs_size() {
  let page = page_of("scaled_pdf_is_drawn_at_texs_size.tex");
  let Some(sizes) = image_sizes(&page) else {
    return;
  };
  assert_eq!(sizes, [
    "107 80", "107 80", "54 40", "213 160", "213 160", "107 80", "107 80", "234 128"
  ]);
}

/// `page=2` of another size than page 1, for the box, the page and `\pdfximagebbox`; a page laid on its side by `/Rotate`.
/// Witnesses 1802.07175, 2209.07381, 1805.03313, 2109.01892, 2403.20315, 2401.05892, 2603.08537.
#[test]
fn another_page_of_a_pdf_has_its_own_box() {
  let page = page_of("another_page_of_a_pdf_has_its_own_box.tex");
  assert_eq!(page.sizes, [
    "W=80.3pt",
    "H=284.52756pt",
    "W=80.3pt",
    "H=200.75pt"
  ]);
  if let Some(sizes) = image_sizes(&page) {
    assert_eq!(sizes, ["107 267", "80 107"]);
  }
}
