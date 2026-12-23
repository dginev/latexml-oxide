//! Red/green guards for batch D4FRACREL (FIGURE_MODEL.md §7 row "3a FRACTION-REL"): in a float whose line is exact
//! (batch 2a's `panelline`), every sized thing — a display graphic, a box of a declared width whatever it holds, a
//! missing image of a stated width — states `panelwidth`, its width over the line of its line box (the nearest
//! sub-float owning a flex row, else the float). In a sized float without an exact line, for a picture and for what a
//! transform sets (batch 3b's), nothing is stated and the document counts the things in one Info line; a graphic beside
//! words is inline, no sized thing (3c's); a float of text or tabulars alone keeps today's rules. A row's class and `panelcols` move
//! only where `\psfig`'s declared keys set its row at a declared page's real column. Each guard converts its
//! repro under `tools/perfect_kernel/repros/captions-floats/` (pdflatex-checked), asserts the diagnostics by count and
//! every float's and sized thing's fraction attributes whole. OXIDIZED_DESIGN_DIVERGENCES #887, #1190.
use latexml::util::test::{convert_files_with, convert_with};

use super::perfect_kernel_batch46::{error_count, skip_without_mwe, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/captions-floats/",
      $path
    ))
  };
}

/// Convert `tex`: 0 errors, 0 warnings; the log and the XML.
fn convert_clean(tex: &str) -> (String, String) {
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  (log, xml)
}

/// Every float, graphic, picture and box of a declared width (`ltx_minipage`, `ltx_parbox`), and every element with a
/// panel attribute, in document order: its name, its panel attributes and its `ltx_panels_*` class, a caption's graphic
/// marked `caption>`.
fn fractions(xml: &str) -> Vec<String> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.is_element())
    .filter_map(|n| {
      let name = n.tag_name().name();
      let class = n.attribute("class").unwrap_or("");
      let boxed = class
        .split_whitespace()
        .any(|c| c == "ltx_minipage" || c == "ltx_parbox");
      let mut attrs: Vec<String> = n
        .attributes()
        .filter(|a| a.name().starts_with("panel"))
        .map(|a| format!("{}={}", a.name(), a.value()))
        .collect();
      let wanted = matches!(name, "figure" | "table" | "float" | "graphics" | "picture");
      if !wanted && !boxed && attrs.is_empty() {
        return None;
      }
      attrs.sort();
      attrs.extend(
        class
          .split_whitespace()
          .filter(|c| c.starts_with("ltx_panels_"))
          .map(str::to_string),
      );
      let captioned = n
        .ancestors()
        .any(|a| a.has_tag_name("caption") || a.has_tag_name("toccaption"));
      let name = if captioned {
        format!("caption>{name}")
      } else {
        name.to_string()
      };
      Some(
        std::iter::once(name)
          .chain(attrs)
          .collect::<Vec<_>>()
          .join(" "),
      )
    })
    .collect()
}

/// The document's `Info:figure:panelline` and `Info:figure:panelwidth` lines.
fn counted(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter(|l| l.starts_with("Info:figure:panelline") || l.starts_with("Info:figure:panelwidth"))
    .collect()
}

/// The info lines counting `floats` sized floats without an exact line and `things` sized things without an exact width
/// (none for a count of 0).
fn counted_lines(floats: usize, things: usize) -> Vec<String> {
  let mut lines = Vec::new();
  if floats > 0 {
    lines.push(format!(
      "Info:figure:panelline {floats} sized float(s) state no exact line and keep today's sizing"
    ));
  }
  if things > 0 {
    lines.push(format!(
      "Info:figure:panelwidth {things} sized thing(s) state no exact width and keep today's sizing"
    ));
  }
  lines
}

/// In a float whose line is exact every sized thing states its width over its line box's line (rules 2, 9, 11, 14): a
/// float of one graphic (F1 0.8; a float of one thing stated none); a graphic in a sub-figure owning no row is a
/// fraction of the float (F2: 0.9 of a 0.48 sub-figure, 0.432, as pdflatex sets it), one in a sub-figure owning a row
/// of the sub-figure (F3 0.45 of its 0.48 line); a box of words beside a graphic box (F4 0.55) and a tabular box beside
/// one (F5: a data tabular no longer withholds its float's line, Gemini PR5AUDIT.1); a caption's icon none (F6); a
/// missing image of a relative width (F7 0.5); a float of words alone is not sized, today's rows (F8 0.45 each); a
/// wrap float's line is its
/// own width (W1 0.8 of 0.5), a `{wraptable}` of a tabular states its line (T1 0.4). Red (main 31b1d854284: F1, F2's
/// graphics, F3's lone graphic, F4's and F5's graphics, F6, F7, W1 none; F5 and T1 no line).
#[test]
fn each_sized_thing_states_its_fraction_of_its_line_box() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("panel_width_of_sized_things.tex"));
  assert_eq!(fractions(&xml), vec![
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.8",
    "figure panelcols=2 panelcolumn=34.5 panelfill=0.96 panelline=1 ltx_panels_gallery",
    "figure panelwidth=0.48",
    "graphics panelwidth=0.432",
    "figure panelwidth=0.48",
    "graphics panelwidth=0.432",
    "figure panelcols=2 panelcolumn=34.5 panelfill=0.96 panelline=1 ltx_panels_gallery",
    "figure panelcols=2 panelfill=0.9 panelline=0.48 panelwidth=0.48 ltx_panels_gallery",
    "graphics panelwidth=0.45",
    "graphics panelwidth=0.45",
    "figure panelwidth=0.48",
    "graphics panelwidth=0.48",
    "figure panelcols=2 panelcolumn=34.5 panelfill=0.95 panelline=1 ltx_panels_gallery",
    "block panelwidth=0.4",
    "graphics panelwidth=0.4",
    "p panelwidth=0.55",
    "figure panelcols=2 panelcolumn=34.5 panelfill=0.9 panelline=1 ltx_panels_gallery",
    "block panelwidth=0.45",
    "graphics panelwidth=0.45",
    "tabular panelwidth=0.45",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.6",
    "caption>graphics",
    "caption>graphics",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.5",
    "figure panelcols=2 ltx_panels_gallery",
    "p panelwidth=0.45",
    "p panelwidth=0.45",
    "figure panelcolumn=34.5 panelline=0.5",
    "graphics panelwidth=0.8",
    "table panelcolumn=34.5 panelline=0.4",
  ]);
  assert!(counted(&log).is_empty(), "{log}");
}

/// A sized thing whose width is no fraction of a relative chain states one only on TeX's page (batch 2b; article's
/// 345pt, pdflatex): an absolute width (0.412), a natural size (0.931), a `\psfig` of `width=5cm` (its keys now
/// declared); an `\epsfbox` at `\epsfxsize`, measured since GFXSIZER (F4 142.26pt, 0.412; F6 0.5; before, withheld and
/// counted, the 2 and 2 of the `Info:` lines now gone); a `{picture}(100,50)` 0.29 and a `\resizebox`'s graphic 1 (batch 3b); a
/// matrix of absolute widths keeps its class and `panelcols` and loses its widths and fill; a `tabular` of panels in a sub-figure
/// states nothing. A `\psfig` of `0.5\linewidth` is exact, and one of `totalheight=0.3\linewidth` (F11 0.4; red on
/// D4FRACREL 93999eb0373, an untyped key that lost its length). Red (main 31b1d854284: F3, F4, F6 `panelline` 1, F9
/// `panelwidth` 0.33 and `panelfill` 0.66, no `Info:figure:panelwidth` line; F5's graphic none).
#[test]
fn a_sized_thing_of_no_relative_width_states_its_share_on_texs_page() {
  if skip_without_mwe(&["example-image.pdf", "example-image-a.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("panel_width_withheld_and_counted.tex"));
  assert_eq!(fractions(&xml), vec![
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.412",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.931",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.412",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.412",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.5",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.5",
    "figure panelcolumn=34.5 panelline=1",
    "picture panelwidth=0.29",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=1",
    "figure panelcols=2 panelcolumn=34.5 panelfill=0.66 panelline=1 ltx_panels_matrix",
    "graphics panelwidth=0.33",
    "graphics panelwidth=0.33",
    "graphics panelwidth=0.33",
    "graphics panelwidth=0.33",
    "figure panelcolumn=34.5 panelline=1",
    "figure panelcols=2 ltx_panels_matrix",
    "graphics",
    "graphics",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.4",
  ]);
  assert!(counted(&log).is_empty(), "{log}");
}

/// On a declared page whose column the registers are not (`[twocolumn]{article}`: 229.5pt, the registers 345pt) the
/// fractions are the real geometry's, as on any page (F1 0.8, F2's graphics 0.432, F3 0.4 and 0.55), and a sub-figure
/// owning a row states the line and fill its own markup could not, its column known only once the float evaluated its
/// widths (F4: 0.48, 0.9; `complete_row_owner`); a row of `\psfig` panels is set at the real column, its keys declared
/// (F5: `0.45\columnwidth` and 4cm, 217.1pt of 229.5pt, one row; 4cm states no line, its things counted; REV_D4FRACREL
/// B2). Red (main 31b1d854284: F1, F2's and F3's graphics, F4's lone graphic none; F4's sub-figure no line or fill; F5
/// two rows, `panelcols` 1).
#[test]
fn a_declared_page_gives_the_same_fractions() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("panel_width_on_a_declared_page.tex"));
  assert_eq!(fractions(&xml), vec![
    "figure panelcolumn=22.95 panelline=1",
    "graphics panelwidth=0.8",
    "figure panelcols=2 panelcolumn=22.95 panelfill=0.96 panelline=1 ltx_panels_gallery",
    "figure panelwidth=0.48",
    "graphics panelwidth=0.432",
    "figure panelwidth=0.48",
    "graphics panelwidth=0.432",
    "figure panelcols=2 panelcolumn=22.95 panelfill=0.95 panelline=1 ltx_panels_gallery",
    "block panelwidth=0.4",
    "graphics panelwidth=0.4",
    "p panelwidth=0.55",
    "figure panelcols=2 panelcolumn=22.95 panelfill=0.96 panelline=1 ltx_panels_gallery",
    "figure panelcols=2 panelfill=0.9 panelline=0.48 panelwidth=0.48 ltx_panels_gallery",
    "graphics panelwidth=0.45",
    "graphics panelwidth=0.45",
    "figure panelwidth=0.48",
    "graphics panelwidth=0.48",
    "figure panelcols=2 panelcolumn=22.95 panelfill=0.946 panelline=1 ltx_panels_gallery",
    "graphics panelwidth=0.45",
    "graphics panelwidth=0.496",
  ]);
  assert!(counted(&log).is_empty(), "{log}");
}

/// What a transform sets states no fraction, nor anything in it, each sized thing counted (§3.3): T3 a `\resizebox` of a
/// `\linewidth` minipage, T4 a `\rotatebox` (0.375), T7 a `\reflectbox`, T12 a `{turn}`. A scaled box of a graphic
/// alone folds (R11): T1 `\scalebox{0.5}` of a `0.8\linewidth` one 0.4, T2 a `\resizebox` to `0.3\linewidth` 0.3, T5 a
/// panel 0.45 (fill 0.9), T10 one in a sub-figure 0.216, T11 0.45 (fill 0.9). A graphic's own `angle=` keeps its box's 0.375
/// (T6); a resized tabular keeps today's (T8 beside a graphic, T13 alone). Every float's line stays. Red (D4FRACREL
/// 93999eb0373: the inner graphics' widths before the transform, T1 0.8, T2 1, T3 1 and 1, T4 0.5, T5 0.9 in a 0.45
/// panel with fill 0.9, T7 0.5, T10 0.432, T11 0.9 and fill 0.9, T12 0.5; counted 0).
#[test]
fn what_a_transform_sets_states_no_fraction_and_is_counted() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("panel_width_under_a_transform.tex"));
  assert_eq!(fractions(&xml), vec![
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.4",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.3",
    "figure panelcolumn=34.5 panelline=1",
    "block",
    "graphics",
    "figure panelcolumn=34.5 panelline=1",
    "graphics",
    "figure panelcols=2 panelcolumn=34.5 panelfill=0.9 panelline=1 ltx_panels_gallery",
    "graphics panelwidth=0.45",
    "graphics panelwidth=0.45",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.375",
    "figure panelcolumn=34.5 panelline=1",
    "graphics",
    "figure panelcols=2 panelcolumn=34.5 panelline=1 ltx_panels_gallery",
    "graphics panelwidth=0.5",
    "figure panelcols=2 panelcolumn=34.5 panelfill=0.96 panelline=1 ltx_panels_gallery",
    "figure panelwidth=0.48",
    "graphics panelwidth=0.216",
    "figure panelwidth=0.48",
    "graphics panelwidth=0.432",
    "figure panelcolumn=34.5 panelline=1",
    "figure panelcols=2 panelfill=0.9 panelline=0.6 panelwidth=0.6 ltx_panels_gallery",
    "graphics panelwidth=0.45",
    "graphics panelwidth=0.45",
    "figure panelcolumn=34.5 panelline=1",
    "graphics",
    "figure panelcols=2 ltx_panels_gallery",
  ]);
  assert_eq!(counted(&log), counted_lines(0, 5), "{log}");
}

/// A graphic whose paragraph holds words or math is inline (rule 11), the words bare or in an element: S1
/// `\textbf{(a)}`, S2 `$\alpha$`, S5 words beside an `\fbox` of it, S7 words in its minipage, S8 a nested label, S10
/// words around it — each states nothing (batch 3c's em size) and is no sized thing: not counted, and its float, holding
/// no other, is not sized (no line); S13 words beside an `\emph` of it (an `ltx:emph` wrapper climbed). No-break spaces
/// are no words (S3 0.4), nor a frame alone (S4 0.5), a box of words beside it (S6 0.4, the box 0.55), empty boxes (S11
/// 0.4), a phantom (S12 0.4) or an `\emph` of it alone (S14 0.4). Red (D4FRACREL 93999eb0373: S1, S2, S8 0.4, S5 0.5,
/// every one of these floats `panelline` 1; 3b5119331ae: S13 0.4, `panelline` 1).
#[test]
fn a_graphic_beside_words_or_math_is_inline() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("panel_width_in_running_text.tex"));
  assert_eq!(fractions(&xml), vec![
    "figure",
    "graphics",
    "figure",
    "graphics",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.4",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.5",
    "figure",
    "graphics",
    "figure panelcols=2 panelcolumn=34.5 panelfill=0.95 panelline=1 ltx_panels_gallery",
    "graphics panelwidth=0.4",
    "p panelwidth=0.55",
    "figure",
    "p",
    "graphics",
    "figure",
    "graphics",
    "figure panelcols=2 panelcolumn=34.5 panelfill=0.8 panelline=1 ltx_panels_gallery",
    "graphics panelwidth=0.4",
    "graphics panelwidth=0.4",
    "figure",
    "graphics",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.4",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.4",
    "figure",
    "graphics",
    "figure panelcolumn=34.5 panelline=1",
    "graphics panelwidth=0.4",
  ]);
  assert!(counted(&log).is_empty(), "{log}");
}

/// A minipage or `\parbox` whose only content is a transform is one element with it (`insert_block`): TeX's box is its
/// declared width whatever it holds, so it states that fraction and its row its fill; what the transform holds states
/// nothing and is counted (§3.3). B1 a minipage of a `\rotatebox`, B2 a `\parbox` of one, B3 of a `\scalebox`, B4 of a
/// `\resizebox`, each 0.45 beside a 0.45 graphic (fill 0.9); B5 alone 0.5; the graphics of B3, B4, B5 and B7 fold (R11)
/// to 0.18, 0.405, 0.2 and 0.2; B6 such a box inside a rotation states
/// nothing (counted); B7 three merged boxes the outer's 0.5 (fill 0.95); B8 the outer minipage 0.6 of a resized
/// minipage, which states nothing (counted). Red (D4FRACREL 3b5119331ae: every merged box nothing and counted, no fill;
/// Info 17).
#[test]
fn a_box_holding_only_a_transform_states_its_declared_width() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (log, xml) = convert_clean(repro!("panel_width_of_a_box_holding_a_transform.tex"));
  let row = |graphic: &str, fill: &str, merged: &str| {
    vec![
      format!(
        "figure panelcols=2 panelcolumn=34.5 panelfill={fill} panelline=1 ltx_panels_gallery"
      ),
      format!("graphics panelwidth={graphic}"),
      format!("inline-block panelwidth={merged}"),
    ]
  };
  let mut expected = Vec::new();
  for folded in [
    "graphics",
    "graphics",
    "graphics panelwidth=0.18",
    "graphics panelwidth=0.405",
  ] {
    expected.extend(row("0.45", "0.9", "0.45"));
    expected.push(folded.to_string());
  }
  expected.extend(
    [
      "figure panelcolumn=34.5 panelline=1",
      "inline-block panelwidth=0.5",
      "graphics panelwidth=0.2",
    ]
    .map(String::from),
  );
  expected.extend(
    [
      "figure panelcolumn=34.5 panelline=1",
      "inline-block",
      "graphics",
    ]
    .map(String::from),
  );
  expected.extend(row("0.45", "0.95", "0.5"));
  expected.push("graphics panelwidth=0.2".to_string());
  expected.extend(row("0.35", "0.95", "0.6"));
  expected.extend(["block", "graphics"].map(String::from));
  assert_eq!(fractions(&xml), expected);
  assert_eq!(counted(&log), counted_lines(0, 6), "{log}");
}

/// Every start tag of a float, flex cell or image, and every one with a panel width, in document order: its element,
/// its class and its whole style.
fn sized_tags(html: &str) -> Vec<String> {
  let attribute = |tag: &str, name: &str| {
    tag
      .split_once(&format!(" {name}=\""))
      .and_then(|(_, rest)| rest.split_once('"'))
      .map(|(value, _)| value.to_string())
      .unwrap_or_default()
  };
  html
    .split('<')
    .skip(1)
    .filter_map(|rest| rest.split_once('>').map(|(tag, _)| tag))
    .filter(|tag| {
      tag.contains("--ltx-panel-width")
        || ["ltx_figure", "ltx_table", "ltx_flex_cell", "ltx_graphics"]
          .iter()
          .any(|class| attribute(tag, "class").split(' ').any(|c| c == *class))
    })
    .map(|tag| {
      let name = tag.split([' ', '/']).next().unwrap_or_default();
      format!(
        "{name}.{} {}",
        attribute(tag, "class"),
        attribute(tag, "style")
      )
    })
    .collect()
}

/// SOLEFIG: the HTML states each sized thing's fraction on its own element, once, beside its flex cell's, from which
/// LaTeXML.css sizes an image set directly in an outermost, not wrapped float (2401.16124, 2604.24457, 2205.11795).
/// Red (MAIN1435): the property on the flex cells only.
#[test]
fn an_image_set_directly_in_a_float_states_its_width_in_the_html() {
  if skip_without_mwe(&["example-image.pdf"]) {
    return;
  }
  let (_, xml) = convert_clean(repro!(
    "an_image_set_directly_in_a_float_states_its_width.tex"
  ));
  let html = super::svg_nested_picture::post_html(&xml);
  assert_eq!(sized_tags(&html), SIZED_TAGS, "{html}");
}

/// The repro's floats, flex cells and images in order: half, 2cm, the pair, the tabular's, the resized, the table, the
/// sub-floats, beside words, the natural size, the minipage, the wrap float. (No image is converted here, so each has
/// the class of a missing one and no pixel size.)
const SIZED_TAGS: &[&str] = &[
  "figure.ltx_figure --ltx-panel-line:1;--ltx-panel-column:34.5;",
  "img.ltx_graphics ltx_centering ltx_missing ltx_missing_image --ltx-panel-width:0.5;",
  "figure.ltx_figure --ltx-panel-line:1;--ltx-panel-column:34.5;",
  "img.ltx_graphics ltx_centering ltx_missing ltx_missing_image --ltx-panel-width:0.165;",
  "figure.ltx_figure ltx_panels_gallery --ltx-panel-cols:2;--ltx-panel-line:1;--ltx-panel-column:34.5;--ltx-panel-fill:0.6;",
  "div.ltx_flex_cell ltx_flex_size_2 --ltx-panel-width:0.3;",
  "img.ltx_graphics ltx_centering ltx_figure_panel ltx_missing ltx_missing_image --ltx-panel-width:0.3;",
  "div.ltx_flex_cell ltx_flex_size_2 --ltx-panel-width:0.3;",
  "img.ltx_graphics ltx_centering ltx_figure_panel ltx_missing ltx_missing_image --ltx-panel-width:0.3;",
  "figure.ltx_figure ",
  "img.ltx_graphics ltx_missing ltx_missing_image ",
  "figure.ltx_figure --ltx-panel-line:1;--ltx-panel-column:34.5;",
  "img.ltx_graphics ltx_centering ltx_missing ltx_missing_image --ltx-panel-width:0.5;width:17.25em; height:12.9375em;",
  "figure.ltx_table --ltx-panel-line:1;--ltx-panel-column:34.5;",
  "img.ltx_graphics ltx_centering ltx_missing ltx_missing_image --ltx-panel-width:0.4;",
  "figure.ltx_figure ltx_panels_gallery --ltx-panel-cols:2;--ltx-panel-line:1;--ltx-panel-column:34.5;--ltx-panel-fill:0.9;",
  "div.ltx_flex_cell ltx_flex_size_2 --ltx-panel-width:0.45;",
  "figure.ltx_figure ltx_figure_panel ltx_align_center --ltx-panel-width:0.45;",
  "img.ltx_graphics ltx_missing ltx_missing_image --ltx-panel-width:0.36;",
  "div.ltx_flex_cell ltx_flex_size_2 --ltx-panel-width:0.45;",
  "figure.ltx_figure ltx_figure_panel ltx_align_center --ltx-panel-width:0.45;",
  "img.ltx_graphics ltx_missing ltx_missing_image --ltx-panel-width:0.36;",
  "figure.ltx_figure ",
  "img.ltx_graphics ltx_missing ltx_missing_image ",
  "figure.ltx_figure --ltx-panel-line:1;--ltx-panel-column:34.5;",
  "img.ltx_graphics ltx_centering ltx_missing ltx_missing_image --ltx-panel-width:0.931;width:32.120em; height:24.090em;",
  "figure.ltx_figure ltx_minipage ltx_align_center ltx_align_middle --ltx-box-width:172.5pt;--ltx-panel-line:1;--ltx-panel-column:34.5;",
  "img.ltx_graphics ltx_missing ltx_missing_image --ltx-panel-width:0.5;",
  "figure.ltx_figure ltx_align_floatright --ltx-box-width:39%;--ltx-panel-line:0.4;--ltx-panel-column:34.5;",
  "img.ltx_graphics ltx_missing ltx_missing_image --ltx-panel-width:1;",
];

/// The fraction is pdflatex's `\wd` over the 345pt line for a PDF page that is rotated, or that is not the first box in
/// the file (2602.04609 Figs. 1, 2): the stylesheet draws the image from it. The natural sizes in em, of the same box.
/// Red (34eb8520372): 0.165, 0.291, 0.582, 0.475, 0.524, 1.047.
#[test]
fn an_image_width_reads_the_page_of_its_pdf() {
  let (log, xml) = convert_files_with(
    repro!("an_image_width_reads_the_page_of_its_pdf.tex"),
    &[
      ("page_box_rotated.pdf", repro!("page_box_rotated.pdf")),
      (
        "page_box_of_page_one.pdf",
        repro!("page_box_of_page_one.pdf"),
      ),
    ],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  let stated: Vec<(String, &str)> = doc
    .descendants()
    .filter(|n| n.tag_name().name() == "graphics")
    .map(|n| {
      let fraction = n.attribute("panelwidth").unwrap_or_default();
      (
        fraction.to_string(),
        n.attribute("cssstyle").unwrap_or_default(),
      )
    })
    .collect();
  let natural = "width:40.150em; height:20.075em";
  let pdflatex = [(227.62596, ""), (200.7495, ""), (401.49901, natural)];
  let expected: Vec<(String, &str)> = pdflatex
    .iter()
    .chain(&pdflatex)
    .map(|(width, style)| {
      (
        ((width / 345.0_f64 * 1000.0).round() / 1000.0).to_string(),
        *style,
      )
    })
    .collect();
  assert_eq!(stated, expected, "{xml}");
}

/// LaTeXML.css applies that width under its own conditions only: the float's line and column stated, no float around it
/// and no wrap float, no box width of its own (a float that is a `{0.5\linewidth}` minipage: a fraction of the line, not of
/// the box), a screen wider than 40rem (a phone and paper keep today's sizes); all of it in `:where`, so a reader's own
/// `!important` width wins.
#[test]
fn the_stylesheet_sizes_an_image_set_directly_in_a_float() {
  let css = include_str!("../../../latexml_post/resources/CSS/LaTeXML.css");
  let block = css
    .split_once("@supports (width: min(1%, 1rem)) {\n")
    .and_then(|(_, rest)| rest.split_once("\n}\n"))
    .map(|(block, _)| block);
  assert_eq!(block, Some(SOLE_IMAGE_RULE));
}

const SOLE_IMAGE_RULE: &str = r#"  @media screen and (width > 40rem) {
    :where(:is(.ltx_figure, .ltx_table, .ltx_float)[style*="--ltx-panel-line:"][style*="--ltx-panel-column:"]:not(:is(.ltx_figure, .ltx_table, .ltx_float) *):not(.ltx_align_floatleft, .ltx_align_floatright, [style*="--ltx-box-width:"])
      > .ltx_graphics[style*="--ltx-panel-width:"]) {
      width: min(var(--ltx-panel-width) * 100%,
        var(--ltx-zoom, 1.5) * var(--ltx-panel-width) * var(--ltx-panel-line, 1) * var(--ltx-panel-column, 34.5) * var(--ltx-em, 1rem)) !important;
      height: auto !important;
      max-width: 100%;
      max-height: none;
      min-width: 0;
      min-height: 0;
      box-sizing: border-box;
    }
  }"#;
