//! BBWINDOW: a bounding box given with a clip is the window a graphic shows, in its size and in the options it hands
//! on (latex + dvips: `repros/graphics-post/{bb_of_eps_with_clip,bb_of_old_commands}.tex`). The pixels are guarded by
//! `latexml_post`'s `graphics::postscript::tests`, the rule by `latexml_core`'s `util::image::window::tests`.

use latexml::util::test::xml_elements;

use super::perfect_kernel_batch46::{convert_files, error_count, warning_count};

const EPS: &str = "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 50 150 250 250\nnewpath 50 150 moveto 250 250 lineto stroke\nshowpage\n";

/// The graphics of `body` beside `a.eps`, from a clean conversion.
#[track_caller]
fn graphics(package: &str, body: &str) -> Vec<String> {
  let tex = format!(
    "\\documentclass{{article}}\n\\usepackage{{{package}}}\n\\begin{{document}}\n{body}\n\\end{{document}}\n"
  );
  let (log, xml) = convert_files(&tex, &[("a.eps", EPS)]);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml_elements(&xml, "graphics", &[])
}

/// graphicx: the `em` box is the window's with `clip` (100.375pt x 50.1875pt in latex), turned after it is cut; without
/// `clip` the whole drawing stays, at its own size.
#[test]
fn a_clipped_bounding_box_sizes_the_figure() {
  assert_eq!(
    graphics(
      "graphicx",
      r"\includegraphics[bb=50 150 150 200,clip]{a.eps}
\includegraphics[bb=50 150 150 200]{a.eps}
\includegraphics[bb=0 150 150 200,clip,angle=90]{a.eps}"
    ),
    [
      r#"<graphics candidates="a.eps" cssstyle="width:10.037em; height:5.019em" graphic="a.eps" options="bb=50 150 150 200,clip=true" xml:id="p1.g1"/>"#,
      r#"<graphics candidates="a.eps" cssstyle="width:20.075em; height:10.037em" graphic="a.eps" options="bb=50 150 150 200" xml:id="p1.g2"/>"#,
      r#"<graphics candidates="a.eps" cssstyle="width:5.019em; height:15.056em" graphic="a.eps" options="bb=0 150 150 200,clip=true,angle=90" xml:id="p1.g3"/>"#,
    ]
  );
}

/// graphics.sty: `*` clips to the corners in brackets, `[urx,ury]` alone from 0,0 (`\Gin@iii`); without the star, and
/// for the star alone, the whole drawing stays. The corners were lost before.
#[test]
fn starred_corners_are_a_clipped_bounding_box() {
  assert_eq!(
    graphics(
      "graphics",
      r"\includegraphics*[50,150][150,200]{a.eps}
\includegraphics*[150,200]{a.eps}
\includegraphics[50,150][150,200]{a.eps}
\includegraphics*{a.eps}"
    ),
    [
      r#"<graphics candidates="a.eps" graphic="a.eps" options="bb=50 150 150 200, clip" xml:id="p1.g1"/>"#,
      r#"<graphics candidates="a.eps" graphic="a.eps" options="bb=0 0 150 200, clip" xml:id="p1.g2"/>"#,
      r#"<graphics candidates="a.eps" graphic="a.eps" xml:id="p1.g3"/>"#,
      r#"<graphics candidates="a.eps" graphic="a.eps" xml:id="p1.g4"/>"#,
    ]
  );
}

/// epsf: `\epsfbox[…]` gives the box in the file's coordinates, and `\epsfclipon` clips to it (hep-ph0701164). It was
/// handed over as a `viewport`, which counts from the file's own corner.
#[test]
fn epsfbox_clips_to_its_box_in_the_files_coordinates() {
  assert_eq!(
    graphics(
      "epsf",
      r"\epsfclipon\epsfbox[50 150 150 200]{a.eps}
\epsfclipoff\epsfbox[50 150 150 200]{a.eps}"
    ),
    [
      r#"<graphics candidates="a.eps" graphic="a.eps" options="bb=50 150 150 200, clip" xml:id="p1.g1"/>"#,
      r#"<graphics candidates="a.eps" graphic="a.eps" xml:id="p1.g2"/>"#,
    ]
  );
}
