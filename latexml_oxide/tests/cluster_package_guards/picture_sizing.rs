//! An `ltx:picture` that is auto-opened (by a drawing object outside any
//! explicit picture) takes its size from the box that opened it, as Perl's tag
//! `afterClose` does (latex_constructs.pool.ltxml:4943-4950): width, and height
//! plus depth, in px, unless the picture already has them. An unsized
//! picture is drawn by a browser as a 300×150 box, flipped. Batch 56iy; repro
//! `tools/perfect_kernel/repros/graphics-tikz/pspicture_inner_box_picture_size.tex`
//! (pst-flags-doc: 517 unsized pictures; egameps: 162).
use latexml::util::test::{assert_element, check_requirements, loads};

use super::perfect_kernel_batch46::{convert, error_count, warning_count};

/// Every `<picture>` carries a width and a height; the nested one is 0×0 like
/// the `\psframe` that opened it, as Perl writes it (`width="0" height="0"`),
/// and a `\put(0,0){Hello}` in a paragraph is sized as Perl sizes it
/// (31.13×9.61 px).
#[test]
fn auto_opened_picture_is_sized_from_its_box() {
  if !check_requirements(loads::PSTRICKS) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/pspicture_inner_box_picture_size.tex"
  );
  let (stderr, xml) = convert(tex, true);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  let pictures: Vec<&str> = xml
    .match_indices("<picture")
    .map(|(i, _)| &xml[i..])
    .collect();
  assert_eq!(pictures.len(), 2, "{xml}");
  for picture in pictures {
    let open = &picture[..picture.find('>').unwrap_or(picture.len())];
    assert!(
      open.contains(" width=\"") && open.contains(" height=\""),
      "unsized: {open}\n{xml}"
    );
  }
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p1.pic1.pic1""#],
    r#"<picture height="0" width="0" xml:id="p1.pic1.pic1"><rect fill="none" height="39.37" stroke="black" stroke-width="0.8" width="39.37" x="0" y="0"/></picture>"#,
  );
  let (stderr, xml) = convert(
    "\\documentclass{article}\n\\begin{document}\n\\put(0,0){Hello}\n\\end{document}\n",
    true,
  );
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  let open = xml
    .find("<picture")
    .map(|i| &xml[i..i + xml[i..].find('>').unwrap_or(0)]);
  assert_eq!(
    open,
    Some(r#"<picture height="9.61" width="31.13" xml:id="p1.pic1""#),
    "{xml}"
  );
}

/// A minipage in SVG keeps its TeX width — 200pt, 100pt, tcolorbox's 168.7pt `\linewidth` (pdflatex) — as ems of its
/// foreignObject's `font-size` anchor, whatever font its body ends in or its node is set in: italic, typewriter and
/// sans last boxes, a `\scriptsize` node, a `[font=\scriptsize]` picture, a `\ttfamily` tcolorbox, `fontupper=\small`.
/// Repro `graphics-tikz/svg_block_width_font_size_ems.tex` (2605.01325, 2605.07905).
#[test]
fn svg_block_width_is_in_font_size_ems() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/svg_block_width_font_size_ems.tex"
  );
  let (stderr, xml) = convert(tex, true);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p1.pic1""#],
    r##"<picture height="9.61" width="276.74" xml:id="p1.pic1"><svg:svg height="0.695em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 276.74 9.61" width="20em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,9.61) matrix(1 0 0 -1 0 0) translate(138.37,0) translate(0,4.8) matrix(1.0 0.0 0.0 1.0 -138.37 -4.8)"><svg:foreignObject height="9.61" overflow="visible" style="--ltx-fo-width:20em;--ltx-fo-height:0.69em;--ltx-fo-depth:0em;font-size:10pt;" transform="matrix(1 0 0 -1 0 9.61)" width="276.74"><inline-block class="ltx_minipage" vattach="bottom" width="20em"><p><text font="italic">What makes</text></p></inline-block></svg:foreignObject></svg:g></svg:svg></picture>"##,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p1.pic2""#],
    r##"<picture height="8.46" width="276.74" xml:id="p1.pic2"><svg:svg height="0.611em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 276.74 8.46" width="20em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,8.46) matrix(1 0 0 -1 0 0) translate(138.37,0) translate(0,4.23) matrix(1.0 0.0 0.0 1.0 -138.37 -4.23)"><svg:foreignObject height="8.46" overflow="visible" style="--ltx-fo-width:20em;--ltx-fo-height:0.61em;--ltx-fo-depth:0em;font-size:10pt;" transform="matrix(1 0 0 -1 0 8.46)" width="276.74"><inline-block class="ltx_minipage" vattach="bottom" width="20em"><p><text font="typewriter">What makes</text></p></inline-block></svg:foreignObject></svg:g></svg:svg></picture>"##,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p1.pic3""#],
    r##"<picture height="9.61" width="276.74" xml:id="p1.pic3"><svg:svg height="0.695em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 276.74 9.61" width="20em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,9.61) matrix(1 0 0 -1 0 0) translate(138.37,0) translate(0,4.8) matrix(1.0 0.0 0.0 1.0 -138.37 -4.8)"><svg:foreignObject height="9.61" overflow="visible" style="--ltx-fo-width:20em;--ltx-fo-height:0.69em;--ltx-fo-depth:0em;font-size:10pt;" transform="matrix(1 0 0 -1 0 9.61)" width="276.74"><inline-block class="ltx_minipage" vattach="bottom" width="20em"><p><text font="sansserif">What makes</text></p></inline-block></svg:foreignObject></svg:g></svg:svg></picture>"##,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p2.pic1""#],
    r##"<picture height="6.73" width="138.37" xml:id="p2.pic1"><svg:svg height="0.486em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 138.37 6.73" width="10em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,6.73) matrix(1 0 0 -1 0 0) translate(69.19,0) translate(0,3.36) matrix(1.0 0.0 0.0 1.0 -69.19 -3.36)"><svg:foreignObject height="6.73" overflow="visible" style="--ltx-fo-width:14.29em;--ltx-fo-height:0.69em;--ltx-fo-depth:0em;font-size:7pt;" transform="matrix(1 0 0 -1 0 6.73)" width="138.37"><inline-block class="ltx_minipage" vattach="top" width="14.29em"><p/><p class="ltx_align_left">What makes</p></inline-block></svg:foreignObject></svg:g></svg:svg></picture>"##,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p3.pic1""#],
    r##"<picture height="6.73" width="138.37" xml:id="p3.pic1"><svg:svg height="0.486em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 138.37 6.73" width="10em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,6.73) matrix(1 0 0 -1 0 0) translate(69.19,0) translate(0,3.36) matrix(1.0 0.0 0.0 1.0 -69.19 -3.36)"><svg:foreignObject height="6.73" overflow="visible" style="--ltx-fo-width:10em;--ltx-fo-height:0.49em;--ltx-fo-depth:0em;font-size:10pt;" transform="matrix(1 0 0 -1 0 6.73)" width="138.37"><inline-block class="ltx_minipage" vattach="top" width="10em"><p/><p class="ltx_align_left"><text fontsize="70%">What makes</text></p></inline-block></svg:foreignObject></svg:g></svg:svg></picture>"##,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p4.pic1""#],
    r##"<picture height="39.09" width="276.74" xml:id="p4.pic1"><svg:svg height="2.825em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 276.74 39.09" width="20em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,39.09) matrix(1 0 0 -1 0 0)"><svg:g fill="#404040" fill-opacity="1.0"><svg:path d="M 0 5.91 L 0 33.18 C 0 36.45 2.64 39.09 5.91 39.09 L 270.83 39.09 C 274.1 39.09 276.74 36.45 276.74 33.18 L 276.74 5.91 C 276.74 2.64 274.1 0 270.83 0 L 5.91 0 C 2.64 0 0 2.64 0 5.91 Z" style="stroke:none"/></svg:g><svg:g fill="#F2F2F2" fill-opacity="1.0"><svg:path d="M 1.97 5.91 L 1.97 33.18 C 1.97 35.36 3.73 37.12 5.91 37.12 L 270.83 37.12 C 273.01 37.12 274.77 35.36 274.77 33.18 L 274.77 5.91 C 274.77 3.73 273.01 1.97 270.83 1.97 L 5.91 1.97 C 3.73 1.97 1.97 3.73 1.97 5.91 Z" style="stroke:none"/></svg:g><svg:g fill-opacity="1.0" transform="matrix(1.0 0.0 0.0 1.0 21.65 16.85)"><svg:foreignObject height="11.53" overflow="visible" style="--ltx-fo-width:16.87em;--ltx-fo-height:0.61em;--ltx-fo-depth:0.22em;font-size:10pt;" transform="matrix(1 0 0 -1 0 8.46)" width="233.43"><inline-block class="ltx_minipage" vattach="bottom" width="16.87em"><p><text color="#000000" font="typewriter">Typewriter box.</text></p></inline-block></svg:foreignObject></svg:g></svg:g></svg:svg></picture>"##,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p5.pic1""#],
    r##"<picture height="38.63" width="276.74" xml:id="p5.pic1"><svg:svg height="2.792em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 276.74 38.63" width="20em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,38.63) matrix(1 0 0 -1 0 0)"><svg:g fill="#404040" fill-opacity="1.0"><svg:path d="M 0 5.91 L 0 32.72 C 0 35.98 2.64 38.63 5.91 38.63 L 270.83 38.63 C 274.1 38.63 276.74 35.98 276.74 32.72 L 276.74 5.91 C 276.74 2.64 274.1 0 270.83 0 L 5.91 0 C 2.64 0 0 2.64 0 5.91 Z" style="stroke:none"/></svg:g><svg:g fill="#F2F2F2" fill-opacity="1.0"><svg:path d="M 1.97 5.91 L 1.97 32.72 C 1.97 34.9 3.73 36.66 5.91 36.66 L 270.83 36.66 C 273.01 36.66 274.77 34.9 274.77 32.72 L 274.77 5.91 C 274.77 3.73 273.01 1.97 270.83 1.97 L 5.91 1.97 C 3.73 1.97 1.97 3.73 1.97 5.91 Z" style="stroke:none"/></svg:g><svg:g fill-opacity="1.0" transform="matrix(1.0 0.0 0.0 1.0 21.65 16.2)"><svg:foreignObject height="11.07" overflow="visible" style="--ltx-fo-width:16.87em;--ltx-fo-height:0.63em;--ltx-fo-depth:0.18em;font-size:10pt;" transform="matrix(1 0 0 -1 0 8.65)" width="233.43"><inline-block class="ltx_minipage" vattach="bottom" width="16.87em"><p><text color="#000000" fontsize="90%">Small body.</text></p></inline-block></svg:foreignObject></svg:g></svg:g></svg:svg></picture>"##,
  );
}

/// pgf evaluates `em`, `ex` and `width("…")` in the document's font, as `\pgfmath@selectfont` selects it, not the
/// picture's `\nullfont`: `8em` at `\footnotesize` is pdflatex's 68.00098pt, a `text width=8em` node's frame
/// pdflatex's 74.06711pt (74.06714pt before pgfmath computed on scaled points, PGFMATHSP), `4ex` at `\Large\itshape` 24.79999pt, `width("xxxx")` 17.9447 and a `minimum
/// width={width(…)}` node 36.2894pt. Repro `graphics-tikz/pgfmath_em_selectfont.tex` (row 2, a raw `8em` under
/// `\nullfont`, RED).
#[test]
fn pgfmath_em_is_the_document_fonts() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_em_selectfont.tex");
  let (stderr, xml) = convert(tex, true);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r##"<para xml:id="p1"><picture height="1" width="1" xml:id="p1.pic1"><svg:svg height="0.072em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 1 1" width="0.072em"><svg:g transform="translate(0,1) matrix(1 0 0 -1 0 0)"/></svg:svg></picture><p><text fontsize="80%">[1:68.00098pt]</text></p></para>"##,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p3""#],
    r##"<para xml:id="p3"><picture height="13.31" width="102.49" xml:id="p3.pic1"><svg:svg height="0.962em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 102.49 13.31" width="7.407em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,13.31) matrix(1 0 0 -1 0 0) translate(51.24,0) translate(0,6.66)"><svg:path d="M -50.97 -6.38 h 101.93 v 12.76 h -101.93 Z" style="fill:none"/><svg:g fill="#000000" stroke="#000000" transform="matrix(1.0 0.0 0.0 1.0 -47.05 -2.46)"><svg:foreignObject height="4.92" overflow="visible" style="--ltx-fo-width:8.5em;--ltx-fo-height:0.44em;--ltx-fo-depth:0em;font-size:8pt;" transform="matrix(1 0 0 -1 0 4.92)" width="94.09"><inline-block class="ltx_minipage" vattach="top" width="8.5em"><p/><p class="ltx_align_left"><text font="sansserif">x</text></p></inline-block></svg:foreignObject></svg:g></svg:g></svg:svg></picture><p><text font="sansserif" fontsize="80%">[3:74.06711pt]</text></p></para>"##,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p4""#],
    r##"<para xml:id="p4"><picture height="1" width="1" xml:id="p4.pic1"><svg:svg height="0.072em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 1 1" width="0.072em"><svg:g transform="translate(0,1) matrix(1 0 0 -1 0 0)"/></svg:svg></picture><p><text font="italic" fontsize="144%">[4:24.79999pt]</text></p></para>"##,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p5""#],
    r##"<para xml:id="p5"><picture height="1" width="1" xml:id="p5.pic1"><svg:svg height="0.072em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 1 1" width="0.072em"><svg:g transform="translate(0,1) matrix(1 0 0 -1 0 0)"/></svg:svg></picture><p><text fontsize="80%">[5:17.9447]</text></p></para>"##,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p6""#],
    r##"<para xml:id="p6"><picture height="8.39" width="50.21" xml:id="p6.pic1"><svg:svg height="0.606em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 50.21 8.39" width="3.629em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,8.39) matrix(1 0 0 -1 0 0) translate(25.11,0) translate(0,4.2)"><svg:path d="M -24.83 -3.92 h 49.66 v 7.84 h -49.66 Z" style="fill:none"/></svg:g></svg:svg></picture><p><text fontsize="80%">[6:36.2894pt]</text></p></para>"##,
  );
}

/// A measured foreignObject's `font-size` anchor is its node font's size, and its content's `fontsize` is relative to
/// it, so a node's text renders at TeX's size: in `{\scriptsize …}` bare text at a 7pt anchor; a `font=\scriptsize`
/// node in a 10pt document `fontsize="70%"` at 10pt; a `\footnotesize` figure's nodes bare at 8pt and `font=\tiny` at
/// 63 % (62.5 % rounded); `\Large` 14.4pt bare and `font=\small` at 63 %. The em widths divide by the same anchor. Repro
/// `graphics-tikz/foreignobject_anchor_font_size.tex` (KNOWN_PERL_ERRORS #439).
#[test]
fn foreignobject_anchor_is_the_content_font() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/foreignobject_anchor_font_size.tex"
  );
  let (stderr, xml) = convert(tex, true);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r##"<para xml:id="p1"><p><text fontsize="70%">A<picture height="6.73" width="26.98" xml:id="p1.pic1"><svg:svg height="0.486em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 26.98 6.73" width="1.95em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,6.73) matrix(1 0 0 -1 0 0) translate(13.49,0) translate(0,3.36) matrix(1.0 0.0 0.0 1.0 -13.49 -3.36)"><svg:foreignObject height="6.73" overflow="visible" style="--ltx-fo-width:2.79em;--ltx-fo-height:0.69em;--ltx-fo-depth:0em;font-size:7pt;" transform="matrix(1 0 0 -1 0 6.73)" width="26.98">Small</svg:foreignObject></svg:g></svg:svg></picture></text></p></para>"##,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p2""#],
    r##"<para xml:id="p2"><picture height="6.73" width="26.98" xml:id="p2.pic1"><svg:svg height="0.486em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 26.98 6.73" width="1.95em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,6.73) matrix(1 0 0 -1 0 0) translate(13.49,0) translate(0,3.36) matrix(1.0 0.0 0.0 1.0 -13.49 -3.36)"><svg:foreignObject height="6.73" overflow="visible" style="--ltx-fo-width:1.95em;--ltx-fo-height:0.49em;--ltx-fo-depth:0em;font-size:10pt;" transform="matrix(1 0 0 -1 0 6.73)" width="26.98"><text fontsize="70%">Small</text></svg:foreignObject></svg:g></svg:svg></picture></para>"##,
  );
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="fig1""#],
    r##"<figure class="ltx_panels_gallery" panelcols="2" xml:id="fig1"><picture class="ltx_figure_panel" height="7.56" width="24.01" xml:id="pic1"><svg:svg height="0.546em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 24.01 7.56" width="1.735em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,7.56) matrix(1 0 0 -1 0 0) translate(12,0) translate(0,3.78) matrix(1.0 0.0 0.0 1.0 -12 -3.78)"><svg:foreignObject height="7.56" overflow="visible" style="--ltx-fo-width:2.17em;--ltx-fo-height:0.68em;--ltx-fo-depth:0em;font-size:8pt;" transform="matrix(1 0 0 -1 0 7.56)" width="24.01">Foot</svg:foreignObject></svg:g></svg:svg></picture><picture class="ltx_figure_panel" height="6.05" width="19.31" xml:id="pic2"><svg:svg height="0.437em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 19.31 6.05" width="1.396em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,6.05) matrix(1 0 0 -1 0 0) translate(9.66,0) translate(0,3.02) matrix(1.0 0.0 0.0 1.0 -9.66 -1.68)"><svg:foreignObject height="6.05" overflow="visible" style="--ltx-fo-width:1.77em;--ltx-fo-height:0.42em;--ltx-fo-depth:0.12em;font-size:8pt;" transform="matrix(1 0 0 -1 0 4.7)" width="19.55"><text fontsize="63%">Tiny</text></svg:foreignObject></svg:g></svg:svg></picture></figure>"##,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p3""#],
    r##"<para xml:id="p3"><picture height="17.49" width="29.61" xml:id="p3.pic1"><svg:svg height="1.264em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 29.61 17.49" width="2.14em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,17.49) matrix(1 0 0 -1 0 0) translate(14.81,0) translate(0,8.75) matrix(1.0 0.0 0.0 1.0 -14.81 -4.87)"><svg:foreignObject height="17.49" overflow="visible" style="--ltx-fo-width:1.49em;--ltx-fo-height:0.68em;--ltx-fo-depth:0.19em;font-size:14.4pt;" transform="matrix(1 0 0 -1 0 13.62)" width="29.61">Big</svg:foreignObject></svg:g></svg:svg></picture></para>"##,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p4""#],
    r##"<para xml:id="p4"><picture height="11.07" width="50.31" xml:id="p4.pic1"><svg:svg height="0.8em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 50.31 11.07" width="3.636em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,11.07) matrix(1 0 0 -1 0 0) translate(25.15,0) translate(0,5.53) matrix(1.0 0.0 0.0 1.0 -25.15 -3.11)"><svg:foreignObject height="11.07" overflow="visible" style="--ltx-fo-width:2.52em;--ltx-fo-height:0.43em;--ltx-fo-depth:0.12em;font-size:14.4pt;" transform="matrix(1 0 0 -1 0 8.65)" width="50.31"><text fontsize="63%">BigSmall</text></svg:foreignObject></svg:g></svg:svg></picture></para>"##,
  );
}

/// A picture inside a TikZ `align=` node's text closes only its own scope group: in SVG (a nested picture) and in the
/// text's foreignObject alike, the line's matrix column stays open around it and the text after it (KNOWN_PERL_ERRORS
/// #440; codeanatomy.usage, causets_example2, mercatormap). Repro `graphics-tikz/nested_picture_in_aligned_node.tex`.
#[test]
fn nested_picture_in_aligned_node() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/nested_picture_in_aligned_node.tex"
  );
  let (stderr, xml) = convert(tex, true);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert!(
    !xml.contains("_CaptureBlock_"),
    "a capture block left in the output:\n{xml}"
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p1.pic1""#],
    r##"<picture height="59.99" width="49.15" xml:id="p1.pic1"><svg:svg height="4.336em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 49.15 59.99" width="3.552em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,59.99) matrix(1 0 0 -1 0 0) translate(24.57,0) translate(0,29.99) matrix(1.0 0.0 0.0 1.0 -19.96 -25.38)"><svg:g class="ltx_tikzmatrix" transform="matrix(1 0 0 -1 0 50.76)"><svg:g class="ltx_tikzmatrix_row" transform="matrix(1 0 0 1 0 9.46)"><svg:g class="ltx_tikzmatrix_col ltx_nopad_l ltx_nopad_r" transform="matrix(1 0 0 -1 0 0)"><svg:foreignObject height="9.46" overflow="visible" style="--ltx-fo-width:0.75em;--ltx-fo-height:0.68em;--ltx-fo-depth:0em;font-size:10pt;" transform="matrix(1 0 0 -1 0 9.46)" width="10.38">A</svg:foreignObject></svg:g></svg:g><svg:g class="ltx_tikzmatrix_row" transform="matrix(1 0 0 1 0 50.76)"><svg:g class="ltx_tikzmatrix_col ltx_nopad_l ltx_nopad_r" transform="matrix(1 0 0 -1 0 0)"><svg:g class="ltx_nestedsvg" fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="matrix(1 0 0 1 0 0) translate(0.28,0) translate(0,0.28)"><svg:path d="M 0 0 L 39.37 39.37" style="fill:none"/></svg:g></svg:g></svg:g></svg:g></svg:g></svg:svg></picture>"##,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="p2.pic1""#],
    r##"<picture height="51.89" width="51.75" xml:id="p2.pic1"><svg:svg height="3.75em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 51.75 51.89" width="3.74em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,51.89) matrix(1 0 0 -1 0 0) translate(25.88,0) translate(0,25.94) matrix(1.0 0.0 0.0 1.0 -21.26 -21.33)"><svg:g class="ltx_tikzmatrix" transform="matrix(1 0 0 -1 0 42.66)"><svg:g class="ltx_tikzmatrix_row" transform="matrix(1 0 0 1 0 26.06)"><svg:g class="ltx_tikzmatrix_col ltx_nopad_l ltx_nopad_r" transform="matrix(1 0 0 -1 0 0)"><svg:g class="ltx_tikzmatrix" transform="matrix(1 0 0 -1 0 26.06)"><svg:g class="ltx_tikzmatrix_row" transform="matrix(1 0 0 1 0 9.46)"><svg:g class="ltx_tikzmatrix_col ltx_nopad_l ltx_nopad_r" transform="matrix(1 0 0 -1 9.54 0)"><svg:foreignObject height="12.15" overflow="visible" style="--ltx-fo-width:1.78em;--ltx-fo-height:0.68em;--ltx-fo-depth:0.19em;font-size:10pt;" transform="matrix(1 0 0 -1 0 9.46)" width="24.6">Top</svg:foreignObject></svg:g></svg:g><svg:g class="ltx_tikzmatrix_row" transform="matrix(1 0 0 1 0 26.06)"><svg:g class="ltx_tikzmatrix_col ltx_nopad_l ltx_nopad_r" transform="matrix(1 0 0 -1 0 0)"><svg:g class="ltx_nestedsvg" fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="matrix(1 0 0 1 0 0) translate(2.77,0) translate(0,2.77)"><svg:path d="M 0 0 M 2.77 0 C 2.77 1.53 1.53 2.77 0 2.77 C -1.53 2.77 -2.77 1.53 -2.77 0 C -2.77 -1.53 -1.53 -2.77 0 -2.77 C 1.53 -2.77 2.77 -1.53 2.77 0 Z M 0 0" style="stroke:none"/></svg:g><svg:foreignObject height="9.61" overflow="visible" style="--ltx-fo-width:2.34em;--ltx-fo-height:0.69em;--ltx-fo-depth:0em;font-size:10pt;" transform="matrix(1 0 0 -1 0 9.61)" width="32.38">mid <picture height="4.7" width="4.7" xml:id="p2.pic1.pic1"><svg:svg height="4.7" overflow="visible" version="1.1" viewBox="0 0 4.7 4.7" width="4.7"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,4.7) matrix(1 0 0 -1 0 0) translate(0.28,0) translate(0,0.28)"><svg:path d="M 0 0 M 0 0 L 0 4.15 L 4.15 4.15 L 4.15 0 Z M 4.15 4.15" style="fill:none"/></svg:g></svg:svg></picture></svg:foreignObject></svg:g></svg:g></svg:g></svg:g></svg:g><svg:g class="ltx_tikzmatrix_row" transform="matrix(1 0 0 1 0 42.67)"><svg:g class="ltx_tikzmatrix_col ltx_nopad_l ltx_nopad_r" transform="matrix(1 0 0 -1 8.87 0)"><svg:foreignObject height="9.61" overflow="visible" style="--ltx-fo-width:1.79em;--ltx-fo-height:0.69em;--ltx-fo-depth:0em;font-size:10pt;" transform="matrix(1 0 0 -1 0 9.61)" width="24.79">End</svg:foreignObject></svg:g></svg:g></svg:g></svg:g></svg:svg></picture>"##,
  );
}

/// A TikZ matrix puts its LAST row's baseline at the matrix origin: Perl `openTikzAlignment`
/// (pgfsys-latexml.def.ltxml L952-975) sets `y = (h + d) - rowdepths[-1]`, from the row depths
/// Alignment.pm passes to `openContainer` (L321-323). Without the last row's depth, every
/// tikz-cd cell sat that depth above its arrows (issue 785). So each matrix translation equals
/// its last row's offset, under raw loading and the bindings alike, at the Perl oracle's values
/// -- including the issue's own example (a rotated last-row cell; a `\large` last row). Repro
/// `graphics-tikz/tikzcd_matrix_last_row_baseline.tex`.
#[test]
fn tikz_matrix_places_last_row_baseline_at_origin() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/tikzcd_matrix_last_row_baseline.tex"
  );
  for raw in [true, false] {
    let (stderr, xml) = convert(tex, raw);
    assert_eq!(error_count(&stderr), 0, "raw={raw}: {stderr}");
    assert_eq!(warning_count(&stderr), 0, "raw={raw}: {stderr}");
    // The matrix and row groups' transforms, in document order (columns excluded).
    let transforms: Vec<&str> = xml
      .match_indices("<svg:g class=\"ltx_tikzmatrix")
      .filter_map(|(i, _)| {
        let tag = &xml[i..i + xml[i..].find('>')?];
        if tag.contains("ltx_tikzmatrix_col") {
          return None;
        }
        let t = tag.find("transform=\"")? + "transform=\"".len();
        Some(&tag[t..t + tag[t..].find('"')?])
      })
      .collect();
    assert_eq!(
      transforms,
      [
        "matrix(1 0 0 -1 0 59.01)",
        "matrix(1 0 0 1 0 14.52)",
        "matrix(1 0 0 1 0 59.01)",
        "matrix(1 0 0 -1 0 11.02)",
        "matrix(1 0 0 1 0 11.02)",
        "matrix(1 0 0 -1 0 61.59)",
        "matrix(1 0 0 1 0 14.52)",
        "matrix(1 0 0 1 0 61.59)",
        "matrix(1 0 0 -1 0 16.41)",
        "matrix(1 0 0 1 0 16.41)",
      ],
      "raw={raw}: matrix, then row transforms:\n{xml}"
    );
  }
}
