//! PSFILEHSIZE: a `\special{psfile=…}`'s bare `hsize`/`vsize` are dvips's clip window, laid at the reference point
//! before the offsets, scale and angle (special.pro `@hsize`, `@setspecial`), not a scaling `width`/`height` (Perl
//! TeX_FileIO.pool.ltxml:225-232): the figure keeps its scale, and the window is a graphicx `viewport` clip where it
//! cuts the figure's box. Oracle latex + dvips (repro `tools/perfect_kernel/repros/graphics-tikz/
//! psfile_special_hsize_window.tex`); witness astro-ph0112082 (35 figures stretched to 500 x 800 bp).

use latexml::util::test::xml_elements;

use super::perfect_kernel_batch46::{convert_files, error_count, warning_count};

/// A 144 x 72 bp box at the origin, and a 396 x 397 bp one at (108, 197) (astro-ph0112082's NGC1184.ps).
const PLAIN: &str =
  include_str!("../../../tools/perfect_kernel/repros/graphics-tikz/eps_bbox_plain.eps");
const OFFSET: &str =
  include_str!("../../../tools/perfect_kernel/repros/graphics-tikz/psfile_window_bbox.eps");

/// Asserts a clean conversion of `body`, beside both figures, whose paragraph is `expected`, whole.
#[track_caller]
fn assert_clean_paragraph(body: &str, expected: &str) {
  let tex = format!("\\documentclass{{article}}\n\\begin{{document}}\n{body}\n\\end{{document}}\n");
  let (log, xml) = convert_files(&tex, &[("plain.eps", PLAIN), ("offset.eps", OFFSET)]);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let p = xml_elements(&xml, "p", &[])
    .into_iter()
    .next()
    .unwrap_or_default();
  assert_eq!(p, expected, "{log}");
}

/// A window that cuts no ink makes no option: the witness shape (dvips draws the figure whole, 79.4 x 79.6 bp, at
/// `20 @hscale`), a window at the ink's very edge, and a missing file (no box to judge). Were `width=500,height=800`
/// (the figure stretched to 1:1.6), `width=72,height=36` and `width=50`.
#[test]
fn psfile_window_that_cuts_no_ink_makes_no_size() {
  assert_clean_paragraph(
    concat!(
      r#"W \special{hscale=20 vscale=20 hoffset=-20 voffset=50 hsize=500 vsize=800 angle=0 psfile="offset.eps"}"#,
      r" N \special{psfile=plain.eps hscale=50 vscale=50 hsize=72 vsize=36}",
      r" M \special{psfile=nosuch.eps hsize=50}"
    ),
    concat!(
      r#"<p>W <graphics candidates="offset.eps" graphic="offset.eps" options="xscale=0.2,yscale=0.2,angle=0" xml:id="p1.g1"/>"#,
      r#" N <graphics candidates="plain.eps" graphic="plain.eps" options="xscale=0.5,yscale=0.5" xml:id="p1.g2"/>"#,
      r#" M <graphics graphic="nosuch.eps" xml:id="p1.g3"/></p>"#
    ),
  );
}

/// A window that cuts ink is a `viewport` clip, measured from the box's lower-left corner (graphics.sty:407-419): a cut
/// at scale 1 (dvips draws 0..50 x 0..25.6 of the line), a box away from the origin (107.5..300 x 196.5..300), one
/// size given (the other dvips's 792 bp), a scale (the window in the figure's units). Were `width=50,height=50`,
/// `width=300,height=300`, `height=40` and `xscale=0.5,yscale=0.5,width=30,height=30`.
#[test]
fn psfile_window_that_cuts_ink_is_a_viewport_clip() {
  assert_clean_paragraph(
    concat!(
      r"X \special{psfile=plain.eps hsize=50 vsize=50} Z \special{psfile=offset.eps hsize=300 vsize=300}",
      r" V \special{psfile=plain.eps vsize=40} S \special{psfile=plain.eps hscale=50 vscale=50 hsize=30 vsize=30}"
    ),
    concat!(
      r#"<p>X <graphics candidates="plain.eps" graphic="plain.eps" options="viewport=0 0 50 50,clip=true" xml:id="p1.g1"/>"#,
      r#" Z <graphics candidates="offset.eps" graphic="offset.eps" options="viewport=0 0 192 103,clip=true" xml:id="p1.g2"/>"#,
      r#" V <graphics candidates="plain.eps" graphic="plain.eps" options="viewport=0 0 144 40,clip=true" xml:id="p1.g3"/>"#,
      r#" S <graphics candidates="plain.eps" graphic="plain.eps" options="xscale=0.5,yscale=0.5,viewport=0 0 60 60,clip=true" xml:id="p1.g4"/></p>"#
    ),
  );
}

/// The window is laid at the reference point before the offsets move the figure and the angle turns it (`@setspecial`:
/// clip, then `ho vo TR … ang rotate`): offsets (dvips 0..51 x 34.4..60) and `angle=-90` (0..50 x 42.9..144). Were
/// `width=100,height=60` and `width=50,height=144,angle=-90`.
#[test]
fn psfile_window_is_laid_before_the_offset_and_the_angle() {
  assert_clean_paragraph(
    concat!(
      r"Y \special{psfile=plain.eps hoffset=-30 voffset=20 hsize=100 vsize=60}",
      r" A \special{psfile=plain.eps angle=-90 voffset=144 hsize=50 vsize=144}"
    ),
    concat!(
      r#"<p>Y <graphics candidates="plain.eps" graphic="plain.eps" options="viewport=30 0 130 40,clip=true" xml:id="p1.g1"/>"#,
      r#" A <graphics candidates="plain.eps" graphic="plain.eps" options="angle=-90,viewport=0 0 144 50,clip=true" xml:id="p1.g2"/></p>"#
    ),
  );
}

/// dvips's `CLIP` is the last of `hsize`/`vsize` (the window) and `clip` (the special's `llx`..`ury` box): a `clip`
/// after the window clips to the box (C, the figure whole; B, cut to 36..108), a window after `clip` is the window (K).
/// Were `width=50,height=50`, none and `width=50,height=50`; round 0 cut C to the window.
#[test]
fn psfile_clip_key_after_the_window_clips_to_the_special_box() {
  assert_clean_paragraph(
    concat!(
      r"C \special{psfile=plain.eps hsize=50 vsize=50 llx=0 lly=0 urx=144 ury=72 clip}",
      r" B \special{psfile=plain.eps llx=36 lly=0 urx=108 ury=72 clip} K \special{psfile=plain.eps clip hsize=50 vsize=50}"
    ),
    concat!(
      r#"<p>C <graphics candidates="plain.eps" graphic="plain.eps" xml:id="p1.g1"/>"#,
      r#" B <graphics candidates="plain.eps" graphic="plain.eps" options="viewport=36 0 108 72,clip=true" xml:id="p1.g2"/>"#,
      r#" K <graphics candidates="plain.eps" graphic="plain.eps" options="viewport=0 0 50 50,clip=true" xml:id="p1.g3"/></p>"#
    ),
  );
}

/// `rwi`/`rhi` fit the special's box to a width/height in tenths of bp, then `llx neg lly neg TR`, before the window
/// (`@setspecial`): a fit the window does not cut (R, dvips 198 x 198.5 bp), one it cuts (G, 0..36 x 0..18.3) and `rwi`
/// with `rhi` (H, 72 x 144 cut at 100). Were `width=300,height=300`, `width=36`, `height=100`.
#[test]
fn psfile_rwi_rhi_fit_the_figure_before_the_window() {
  assert_clean_paragraph(
    concat!(
      r"R \special{psfile=offset.eps llx=108 lly=197 urx=504 ury=594 rwi=1980 hsize=300 vsize=300}",
      r" G \special{psfile=plain.eps llx=0 lly=0 urx=144 ury=72 rwi=720 hsize=36}",
      r" H \special{psfile=plain.eps llx=0 lly=0 urx=144 ury=72 rwi=720 rhi=1440 vsize=100}"
    ),
    concat!(
      r#"<p>R <graphics candidates="offset.eps" graphic="offset.eps" options="xscale=0.5,yscale=0.5" xml:id="p1.g1"/>"#,
      r#" G <graphics candidates="plain.eps" graphic="plain.eps" options="xscale=0.5,yscale=0.5,viewport=0 0 72 72,clip=true" xml:id="p1.g2"/>"#,
      r#" H <graphics candidates="plain.eps" graphic="plain.eps" options="xscale=0.5,yscale=2,viewport=0 0 144 50,clip=true" xml:id="p1.g3"/></p>"#
    ),
  );
}
