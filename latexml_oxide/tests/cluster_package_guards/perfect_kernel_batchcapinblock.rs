//! Red/green guards for batch CAPINBLOCK: a `\noindent` paragraph beside a caption, in a minipage boxed in running text
//! (an `\hbox`, an `{adjustbox}`, a `\raisebox`, a tabular cell, a TikZ node), is placed as the same box without
//! `\noindent` is: its `ltx:para` is unwrapped into its `ltx:p`s when no route places the box with it
//! (`insert_block_as`, KNOWN_PERL_ERRORS #553, OD #447).
use latexml::util::test::assert_element;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The XML of `tex` converted under ar5iv, which must give no error and no warning.
fn convert_clean(tex: &str) -> String {
  let (log, xml) = latexml::util::test::convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  xml
}

/// The XML of `tex`, checked to be that of the same source without `\noindent` but for the class `ltx_noindent` the
/// unwrapped paragraphs keep.
fn as_without_noindent(tex: &str) -> String {
  let xml = convert_clean(tex);
  let plain = convert_clean(&tex.replace("\\noindent", ""));
  assert_eq!(
    xml
      .replace(" class=\"ltx_noindent\"", "")
      .replace(" ltx_noindent", ""),
    plain
  );
  xml
}

/// CAPINBLOCK: bioinfo's `\processtable` shape (`\hbox to \hsize{\hss` minipage: `\caption`, a tabular, `\noindent\parbox`
/// note `\hss}`, 1004.1307): the table holds its caption, the note a panel. Repro
/// captions-floats/noindent_note_beside_a_caption_in_an_hbox_minipage.
#[test]
fn noindent_note_beside_a_caption_in_an_hbox_minipage() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/noindent_note_beside_a_caption_in_an_hbox_minipage.tex"
  );
  let xml = as_without_noindent(tex);
  assert_element(
    &xml,
    "table",
    &["xml:id=\"S0.T1\""],
    "<table class=\"ltx_panels_gallery\" inlist=\"lot\" labels=\"LABEL:t1\" panelcols=\"1\" xml:id=\"S0.T1\"><tags><tag>Table 1</tag><tag role=\"refnum\">1</tag><tag role=\"typerefnum\">Table 1</tag></tags><p class=\"ltx_figure_panel\" xml:id=\"S0.T1.1\"><text width=\"345.0pt\" xml:id=\"S0.T1.1.1\"/></p><toccaption><tag close=\" \">1</tag>Cap one.</toccaption><caption><tag close=\": \">Table 1</tag>Cap one.</caption><tabular class=\"ltx_figure_panel\" vattach=\"middle\" xml:id=\"S0.T1.2\"><tbody><tr xml:id=\"S0.T1.2.1\"><td align=\"center\" xml:id=\"S0.T1.2.1.1\">cell</td></tr></tbody></tabular><break class=\"ltx_break\"/><p class=\"ltx_figure_panel ltx_noindent\" panelwidth=\"0.412\" xml:id=\"S0.T1.3\"><inline-block class=\"ltx_parbox\" vattach=\"middle\" width=\"142.3pt\" xml:id=\"S0.T1.3.1\"><p xml:id=\"S0.T1.3.1.1\">Note one.</p></inline-block></p></table>",
  );
}

/// CAPINBLOCK: the same in an `{adjustbox}` (2611.39106). Repro
/// captions-floats/noindent_note_beside_a_caption_in_an_adjustbox_minipage.
#[test]
fn noindent_note_beside_a_caption_in_an_adjustbox_minipage() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/noindent_note_beside_a_caption_in_an_adjustbox_minipage.tex"
  );
  let xml = as_without_noindent(tex);
  assert_element(
    &xml,
    "table",
    &["xml:id=\"S0.T1\""],
    "<table class=\"ltx_panels_gallery\" inlist=\"lot\" labels=\"LABEL:t3\" panelcols=\"1\" xml:id=\"S0.T1\"><tags><tag>Table 1</tag><tag role=\"refnum\">1</tag><tag role=\"typerefnum\">Table 1</tag></tags><p class=\"ltx_figure_panel\" xml:id=\"S0.T1.1\"><text width=\"345.0pt\" xml:id=\"S0.T1.1.1\"><text xml:id=\"S0.T1.1.1.1\"><text xml:id=\"S0.T1.1.1.1.1\"><inline-block depth=\"20.0pt\" height=\"25.0pt\" width=\"345.0pt\" xml:id=\"S0.T1.1.1.1.1.1\" xscale=\"1\" xtranslate=\"0.0pt\" yscale=\"1\" ytranslate=\"0.0pt\"><p xml:id=\"S0.T1.1.1.1.1.1.1\"><text xml:id=\"S0.T1.1.1.1.1.1.1.1\"/></p></inline-block></text></text></text></p><toccaption><tag close=\" \">1</tag>Cap three.</toccaption><caption><tag close=\": \">Table 1</tag>Cap three.</caption><tabular class=\"ltx_figure_panel\" vattach=\"middle\" xml:id=\"S0.T1.2\"><tbody><tr xml:id=\"S0.T1.2.1\"><td align=\"center\" xml:id=\"S0.T1.2.1.1\">cell</td></tr></tbody></tabular><break class=\"ltx_break\"/><p class=\"ltx_figure_panel ltx_noindent\" panelwidth=\"1\" xml:id=\"S0.T1.3\"><inline-block class=\"ltx_parbox\" vattach=\"middle\" width=\"345.0pt\" xml:id=\"S0.T1.3.1\"><p xml:id=\"S0.T1.3.1.1\">Note three.</p></inline-block></p></table>",
  );
}

/// CAPINBLOCK: the same in a `\raisebox{..}[0pt][0pt]` after `\hspace*` (2611.31057). Repro
/// captions-floats/noindent_note_beside_a_caption_in_a_raisebox_minipage.
#[test]
fn noindent_note_beside_a_caption_in_a_raisebox_minipage() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/noindent_note_beside_a_caption_in_a_raisebox_minipage.tex"
  );
  let xml = as_without_noindent(tex);
  assert_element(
    &xml,
    "table",
    &["xml:id=\"S0.T1\""],
    "<table class=\"ltx_panels_gallery\" inlist=\"lot\" labels=\"LABEL:t4\" panelcols=\"1\" xml:id=\"S0.T1\"><tags><tag>Table 1</tag><tag role=\"refnum\">1</tag><tag role=\"typerefnum\">Table 1</tag></tags><p align=\"center\" class=\"ltx_figure_panel\" xml:id=\"S0.T1.1\"><text depth=\"0.0pt\" height=\"0.0pt\" xml:id=\"S0.T1.1.1\" yoffset=\"-28.5pt\"/></p><toccaption class=\"ltx_centering\"><tag close=\" \">1</tag>Cap four.</toccaption><caption class=\"ltx_centering\"><tag close=\": \">Table 1</tag>Cap four.</caption><inline-block align=\"center\" class=\"ltx_figure_panel\" depth=\"41.1pt\" height=\"99.8pt\" width=\"310.5pt\" xml:id=\"S0.T1.2\" xscale=\"11.7415109886305\" xtranslate=\"142.0pt\" yscale=\"11.7415109886305\" ytranslate=\"-64.4pt\"><tabular vattach=\"middle\" xml:id=\"S0.T1.2.1\"><tbody><tr xml:id=\"S0.T1.2.1.1\"><td align=\"center\" xml:id=\"S0.T1.2.1.1.1\">cell</td></tr></tbody></tabular></inline-block><break class=\"ltx_break\"/><p align=\"center\" class=\"ltx_figure_panel ltx_noindent\" panelwidth=\"0.412\" xml:id=\"S0.T1.3\"><inline-block class=\"ltx_parbox\" vattach=\"middle\" width=\"142.3pt\" xml:id=\"S0.T1.3.1\"><p xml:id=\"S0.T1.3.1.1\">Note four.</p></inline-block></p></table>",
  );
}

/// CAPINBLOCK: captioned minipages opening with `\noindent` in a tabular's cells (2306.12670, 0802.0917, 2604.10834) are
/// two numbered figure panels, each with its own label, not one figure holding both. Repro
/// captions-floats/noindent_panels_in_tabular_cells_are_numbered_figures.
#[test]
fn noindent_panels_in_tabular_cells_are_numbered_figures() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/noindent_panels_in_tabular_cells_are_numbered_figures.tex"
  );
  let xml = as_without_noindent(tex);
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F1\""],
    "<figure class=\"ltx_figure_panel\" inlist=\"lof\" labels=\"LABEL:a\" xml:id=\"S0.F1\"><tags><tag>Figure 1</tag><tag role=\"refnum\">1</tag><tag role=\"typerefnum\">Figure 1</tag></tags><p class=\"ltx_noindent\" xml:id=\"S0.F1.1\">Panel one</p><toccaption><tag close=\" \">1</tag>Left.</toccaption><caption><tag close=\": \">Figure 1</tag>Left.</caption></figure>",
  );
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F2\""],
    "<figure class=\"ltx_figure_panel\" inlist=\"lof\" labels=\"LABEL:b\" xml:id=\"S0.F2\"><tags><tag>Figure 2</tag><tag role=\"refnum\">2</tag><tag role=\"typerefnum\">Figure 2</tag></tags><p class=\"ltx_noindent\" xml:id=\"S0.F2.1\">Panel two</p><toccaption><tag close=\" \">2</tag>Right.</toccaption><caption><tag close=\": \">Figure 2</tag>Right.</caption></figure>",
  );
}

/// CAPINBLOCK: what the unwrapped paragraph carried (`\centering`'s `align`, `ltx_noindent`) goes to its `ltx:p`. Repro
/// captions-floats/centered_noindent_note_beside_a_caption_in_an_hbox_minipage.
#[test]
fn centered_noindent_note_beside_a_caption_in_an_hbox_minipage() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/centered_noindent_note_beside_a_caption_in_an_hbox_minipage.tex"
  );
  let xml = as_without_noindent(tex);
  assert_element(
    &xml,
    "table",
    &["xml:id=\"S0.T1\""],
    "<table class=\"ltx_panels_gallery\" inlist=\"lot\" labels=\"LABEL:t1\" panelcols=\"1\" xml:id=\"S0.T1\"><tags><tag>Table 1</tag><tag role=\"refnum\">1</tag><tag role=\"typerefnum\">Table 1</tag></tags><p class=\"ltx_figure_panel\" xml:id=\"S0.T1.1\"><text width=\"345.0pt\" xml:id=\"S0.T1.1.1\"/></p><toccaption class=\"ltx_centering\"><tag close=\" \">1</tag>Cap five.</toccaption><caption class=\"ltx_centering\"><tag close=\": \">Table 1</tag>Cap five.</caption><tabular class=\"ltx_centering ltx_figure_panel\" vattach=\"middle\" xml:id=\"S0.T1.2\"><tbody><tr xml:id=\"S0.T1.2.1\"><td align=\"center\" xml:id=\"S0.T1.2.1.1\">cell</td></tr></tbody></tabular><break class=\"ltx_break\"/><p align=\"center\" class=\"ltx_figure_panel ltx_noindent\" panelwidth=\"0.412\" xml:id=\"S0.T1.3\"><inline-block class=\"ltx_parbox\" vattach=\"middle\" width=\"142.3pt\" xml:id=\"S0.T1.3.1\"><p xml:id=\"S0.T1.3.1.1\">Note five.</p></inline-block></p></table>",
  );
}

/// CAPINBLOCKPR: a box holding two numbered captions and a `\noindent` note keeps Perl's verdict and its Errors (five:
/// both captions, both toccaptions and the para in the `ltx:block`): placing it would make one table holding both
/// labels ("See Tables 2 and 2"), silently (row CAPTWOINBOX, docs/rows/unreleased/2026-12-09-capinblock.md; the Panel
/// route's sibling is `two_captions_and_noindent_panels_in_a_tabular_cell_minipage`). Repro
/// captions-floats/two_captions_and_a_noindent_note_in_an_hbox_minipage (RED).
#[test]
fn two_captions_and_a_noindent_note_in_an_hbox_minipage() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/two_captions_and_a_noindent_note_in_an_hbox_minipage.tex"
  );
  let (log, xml) = latexml::util::test::convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 5, "{log}");
  assert_eq!(warning_count(&log), 1, "{log}");
  assert_element(
    &xml,
    "block",
    &["xml:id=\"S0.T2.1.1.1\""],
    "<block class=\"ltx_minipage\" vattach=\"top\" width=\"142.3pt\" xml:id=\"S0.T2.1.1.1\"><toccaption><tag close=\" \">1</tag>Cap A.</toccaption><caption><tag close=\": \">Table 1</tag>Cap A.</caption><tabular vattach=\"middle\" xml:id=\"S0.T2.1.1.1.1\"><tbody><tr xml:id=\"S0.T2.1.1.1.1.1\"><td align=\"center\" xml:id=\"S0.T2.1.1.1.1.1.1\">cell A</td></tr></tbody></tabular><toccaption><tag close=\" \">2</tag>Cap B.</toccaption><caption><tag close=\": \">Table 2</tag>Cap B.</caption><tabular vattach=\"middle\" xml:id=\"S0.T2.1.1.1.2\"><tbody><tr xml:id=\"S0.T2.1.1.1.2.1\"><td align=\"center\" xml:id=\"S0.T2.1.1.1.2.1.1\">cell B</td></tr></tbody></tabular><para class=\"ltx_noindent\" xml:id=\"S0.T2.p1\"><p xml:id=\"S0.T2.p1.1\"><inline-block class=\"ltx_parbox\" vattach=\"middle\" width=\"142.3pt\" xml:id=\"S0.T2.p1.1.1\"><p xml:id=\"S0.T2.p1.1.1.1\">Note six.</p></inline-block></p></para></block>",
  );
}

/// CAPINBLOCKPR: the Panel route's sibling — a tabular cell's minipage holding two numbered captions, each after a
/// `\noindent` panel line — declines on the same test and keeps Perl's verdict and its Errors (six, Perl's count too:
/// the captions, their toccaptions and the paras stay in the `ltx:block`); placing it would make one figure panel holding
/// both labels ("See 1 and 1"; pdflatex "See 1 and 2", 0 `!`). Repro
/// captions-floats/two_captions_and_a_noindent_note_in_a_tabular_cell_minipage (RED).
#[test]
fn two_captions_and_noindent_panels_in_a_tabular_cell_minipage() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/two_captions_and_a_noindent_note_in_a_tabular_cell_minipage.tex"
  );
  let (log, xml) = latexml::util::test::convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 6, "{log}");
  assert_eq!(warning_count(&log), 1, "{log}");
  assert_element(
    &xml,
    "block",
    &["xml:id=\"S0.F2.1.1.1.1\""],
    "<block class=\"ltx_minipage\" vattach=\"middle\" width=\"138.0pt\" xml:id=\"S0.F2.1.1.1.1\"><para class=\"ltx_noindent\" xml:id=\"S0.F2.p1\"><p xml:id=\"S0.F2.p1.1\">Panel one</p></para><toccaption><tag close=\" \">1</tag>Left.</toccaption><caption><tag close=\": \">Figure 1</tag>Left.</caption><para class=\"ltx_noindent\" xml:id=\"S0.F2.p2\"><p xml:id=\"S0.F2.p2.1\">Panel two</p></para><toccaption><tag close=\" \">2</tag>Right.</toccaption><caption><tag close=\": \">Figure 2</tag>Right.</caption></block>",
  );
}

/// CAPINBLOCKPR: a `\caption*` beside the numbered caption is no second number (no tag, no list entry): the box holds
/// one numbered caption and is placed as without `\noindent`, the table holding both captions. Repro
/// captions-floats/caption_star_note_and_a_noindent_note_in_an_hbox_minipage.
#[test]
fn caption_star_note_and_a_noindent_note_in_an_hbox_minipage() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/caption_star_note_and_a_noindent_note_in_an_hbox_minipage.tex"
  );
  let xml = as_without_noindent(tex);
  assert_element(
    &xml,
    "table",
    &["xml:id=\"S0.T1\""],
    "<table class=\"ltx_panels_gallery\" inlist=\"lot\" labels=\"LABEL:t6\" panelcols=\"1\" xml:id=\"S0.T1\"><tags><tag>Table 1</tag><tag role=\"refnum\">1</tag><tag role=\"typerefnum\">Table 1</tag></tags><p class=\"ltx_figure_panel\" xml:id=\"S0.T1.1\"><text width=\"345.0pt\" xml:id=\"S0.T1.1.1\"/></p><toccaption><tag close=\" \">1</tag>Cap.</toccaption><caption><tag close=\": \">Table 1</tag>Cap.</caption><tabular class=\"ltx_figure_panel\" vattach=\"middle\" xml:id=\"S0.T1.2\"><tbody><tr xml:id=\"S0.T1.2.1\"><td align=\"center\" xml:id=\"S0.T1.2.1.1\">cell</td></tr></tbody></tabular><caption>Source: here.</caption><p class=\"ltx_figure_panel ltx_noindent\" xml:id=\"S0.T1.3\">Note.</p></table>",
  );
}

/// CAPINBLOCK: a captioned minipage in a TikZ node (a drawing's `svg:foreignObject`), its text opening with `\noindent`.
/// Repro captions-floats/noindent_note_beside_a_captionof_in_a_tikz_node_minipage.
#[test]
fn noindent_note_beside_a_captionof_in_a_tikz_node_minipage() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/noindent_note_beside_a_captionof_in_a_tikz_node_minipage.tex"
  );
  let xml = as_without_noindent(tex);
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F1\""],
    "<figure class=\"ltx_figure_panel\" inlist=\"lof\" labels=\"LABEL:f7\" xml:id=\"S0.F1\"><tags><tag>Figure 1</tag><tag role=\"refnum\">1</tag><tag role=\"typerefnum\">Figure 1</tag></tags><p class=\"ltx_noindent\" xml:id=\"S0.F1.1\">Seven</p><toccaption><tag close=\" \">1</tag>Cap seven.</toccaption><caption><tag close=\": \">Figure 1</tag>Cap seven.</caption></figure>",
  );
}

/// CAPINBLOCK no-regression guard (passes on the base): the same minipage between paragraphs, KNOWN_PERL_ERRORS #553's
/// path, is its table. Repro captions-floats/noindent_note_beside_a_caption_in_a_minipage_between_paragraphs.
#[test]
fn noindent_note_beside_a_caption_in_a_minipage_between_paragraphs() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/noindent_note_beside_a_caption_in_a_minipage_between_paragraphs.tex"
  );
  let xml = convert_clean(tex);
  assert_element(
    &xml,
    "table",
    &["xml:id=\"S0.T1\""],
    "<table class=\"ltx_minipage ltx_panels_gallery\" inlist=\"lot\" labels=\"LABEL:t6\" panelcols=\"1\" vattach=\"top\" width=\"142.3pt\" xml:id=\"S0.T1\"><tags><tag>Table 1</tag><tag role=\"refnum\">1</tag><tag role=\"typerefnum\">Table 1</tag></tags><toccaption><tag close=\" \">1</tag>Cap six.</toccaption><caption><tag close=\": \">Table 1</tag>Cap six.</caption><tabular class=\"ltx_figure_panel\" vattach=\"middle\" xml:id=\"S0.T1.1\"><tbody><tr xml:id=\"S0.T1.1.1\"><td align=\"center\" xml:id=\"S0.T1.1.1.1\">cell</td></tr></tbody></tabular><break class=\"ltx_break\"/><p class=\"ltx_figure_panel ltx_noindent\" xml:id=\"S0.T1.2\"><inline-block class=\"ltx_parbox\" vattach=\"middle\" width=\"142.3pt\" xml:id=\"S0.T1.2.1\"><p xml:id=\"S0.T1.2.1.1\">Note six.</p></inline-block></p></table>",
  );
}

/// CAPINBLOCKPR: the last unwrap declines where the route home would take the box's other content out of the frame
/// that shows it (an `\fbox` left empty, the table and note after it, unframed): Perl's verdict stands, its three
/// Errors and the content in the framed block (row CAPFRAMEEMPTY). Repro
/// captions-floats/noindent_note_beside_a_caption_in_an_fbox_minipage (RED).
#[test]
fn noindent_note_beside_a_caption_in_an_fbox_minipage() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/noindent_note_beside_a_caption_in_an_fbox_minipage.tex"
  );
  let (log, xml) = latexml::util::test::convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 3, "{log}");
  assert_eq!(warning_count(&log), 1, "{log}");
  assert_element(
    &xml,
    "table",
    &["xml:id=\"S0.T1\""],
    "<table inlist=\"lot\" labels=\"LABEL:fb\" xml:id=\"S0.T1\"><tags><tag>Table 1</tag><tag role=\"refnum\">1</tag><tag role=\"typerefnum\">Table 1</tag></tags><p xml:id=\"S0.T1.1\"><block class=\"ltx_minipage\" framed=\"rectangle\" vattach=\"middle\" width=\"142.3pt\" xml:id=\"S0.T1.1.1\"><toccaption><tag close=\" \">1</tag>Framed.</toccaption><caption><tag close=\": \">Table 1</tag>Framed.</caption><tabular vattach=\"middle\" xml:id=\"S0.T1.1.1.1\"><tbody><tr xml:id=\"S0.T1.1.1.1.1\"><td align=\"center\" xml:id=\"S0.T1.1.1.1.1.1\">c</td></tr></tbody></tabular><para class=\"ltx_noindent\" xml:id=\"S0.T1.p1\"><p xml:id=\"S0.T1.p1.1\">Note fb.</p></para></block></p></table>",
  );
}

/// CAPINBLOCKPR: the same in a drawing: a TikZ node's minipage opening with its caption keeps its text in the node's
/// `svg:foreignObject` (Perl's verdict, three Errors) rather than the route home moving it after the picture (row
/// CAPTIKZLEAVE). Repro captions-floats/caption_first_noindent_text_in_a_tikz_node_minipage (RED).
#[test]
fn caption_first_noindent_text_in_a_tikz_node_minipage() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/caption_first_noindent_text_in_a_tikz_node_minipage.tex"
  );
  let (log, xml) = latexml::util::test::convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 3, "{log}");
  assert_eq!(warning_count(&log), 1, "{log}");
  assert_element(
    &xml,
    "svg:foreignObject",
    &[],
    "<svg:foreignObject height=\"42.66\" overflow=\"visible\" style=\"--ltx-fo-width:8.54em;--ltx-fo-height:1.79em;--ltx-fo-depth:1.29em;font-size:10pt;\" transform=\"matrix(1 0 0 -1 0 24.79)\" width=\"118.17\"><block class=\"ltx_minipage\" vattach=\"middle\" width=\"8.54em\" xml:id=\"pic1.1\"><toccaption><tag close=\" \">1</tag>Cap q.</toccaption><caption><tag close=\": \">Figure 1</tag>Cap q.</caption><para class=\"ltx_noindent\" xml:id=\"pic1.p1\"><p xml:id=\"pic1.p1.1\">Inside text.</p></para></block></svg:foreignObject>",
  );
}
