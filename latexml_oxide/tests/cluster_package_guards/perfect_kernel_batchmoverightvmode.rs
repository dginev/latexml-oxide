//! Red/green guards for batch MOVERIGHTVMODE: `\moveleft`/`\moveright` are vertical-mode commands (tex.web §1073,
//! §1076: the box is appended to the vertical list, shifted, and starts no paragraph; §1048: forbidden in horizontal
//! and math mode). Perl's `enterHorizontal => 1` (TeX_Kern.pool.ltxml:122-131) made a `\vbox` holding one a paragraph
//! `\hsize` wide. Where our mode is not TeX's (the main vertical list, after a heading, an `\insert` body) the command
//! keeps Perl's markup and errs nowhere (OD #1291). Each guard converts its repro under
//! `tools/perfect_kernel/repros/boxes-groups/` (pdflatex or pdftex: the oracle line of its header).
use latexml::util::test::{assert_element, convert_files_with, xml_elements};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchxymeasure::{assert_pt, pictures, texts},
};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/boxes-groups/",
      $path
    ))
  };
}

/// The texts of the `ltx:p` elements of `xml`, each a `\setbox`'s `\the` reading.
fn paragraphs(xml: &str) -> Vec<String> {
  xml_elements(xml, "p", &[])
    .iter()
    .map(|p| super::perfect_kernel_batch84b::text(p))
    .collect()
}

/// A `\vbox` holding a box moved right is the box's width plus the shift, its height and depth the box's (tex.web §670
/// `vpack`), for a `\box` register operand too, and youngtab's skew tableau is as wide as pdflatex sets it. Red
/// (main cbb4cba440f): `A:345.0pt,6.94444pt,0.0pt.`, `C:345.0pt.`, `G:345.0pt.` (the `\hsize` of a paragraph). Witnesses
/// 1007.4105, 1307.8289. Repro boxes-groups/moveright_vbox_width_is_box_plus_shift.
#[test]
fn moveright_vbox_width_is_box_plus_shift() {
  let (log, xml) = convert_files_with(
    repro!("moveright_vbox_width_is_box_plus_shift.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraphs(&xml),
    [
      "A:15.55559pt,6.94444pt,0.0pt.",
      "C:34.00002pt.",
      "G:15.55559pt."
    ],
    "{xml}"
  );
}

/// A box moved left counts its width less the shift, so the longer line after it sets the `\vbox` width, and a box
/// moved past the left edge counts 0pt (tex.web §670: `w` starts at 0); starting no paragraph in a `\vbox`, it fires no
/// `\everypar` (LONG_TAIL MOVELEFTEVERYPAR). Red (main cbb4cba440f): `B:345.0pt.`, `E:345.0pt.`, `Z:345.0pt.`, and a bold "E"
/// before "a".
/// Repro boxes-groups/moveleft_vbox_width_is_the_widest_line.
#[test]
fn moveleft_vbox_width_is_the_widest_line() {
  let (log, xml) = convert_files_with(
    repro!("moveleft_vbox_width_is_the_widest_line.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraphs(&xml),
    ["B:28.3334pt.", "E:5.55559pt.", "Z:0.0pt.", "a"],
    "{xml}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p4.1\""],
    r#"<p xml:id="p4.1"><text xoffset="-1.0pt" xml:id="p4.1.1">a</text></p>"#,
  );
}

/// In a box (restricted horizontal), math and display math the command is TeX's "You can't use" (tex.web §1048-1050),
/// one Error each, and is ignored: the dimen is typeset and the box set where it stands, as pdflatex's "x2ptyz a3ptbc
/// a2ptyb". Red (main cbb4cba440f): 0 errors, "xyz" (the box shifted). Repro
/// boxes-groups/moveright_in_a_box_or_math_is_an_error.
#[test]
fn moveright_in_a_box_or_math_is_an_error() {
  let (log, xml) = convert_files_with(
    repro!("moveright_in_a_box_or_math_is_an_error.tex"),
    &[],
    Some(PRELOAD),
  );
  let errors: Vec<&str> = log.lines().filter(|l| l.starts_with("Error:")).collect();
  assert_eq!(
    errors,
    [
      "Error:unexpected:\\moveright You can't use `\\moveright' in restricted horizontal mode",
      "Error:unexpected:\\moveleft You can't use `\\moveleft' in math mode",
      "Error:unexpected:\\moveright You can't use `\\moveright' in display math mode",
    ],
    "{log}"
  );
  assert_eq!((error_count(&log), warning_count(&log)), (3, 0), "{log}");
  assert_element(
    &xml,
    "text",
    &["xml:id=\"p1.1.1\""],
    r#"<text xml:id="p1.1.1">x2pt<text xml:id="p1.1.1.1">y</text>z</text>"#,
  );
  for (id, tex, text, digit, letters, boxed) in [
    (
      "p1.m1",
      r"a3pt\hbox{b}c",
      "a * 3 * p * t * [b] * c",
      "3",
      ["a", "c"],
      "b",
    ),
    (
      "S0.Ex1.m1",
      r"a2pt\hbox{y}b",
      "a * 2 * p * t * [y] * b",
      "2",
      ["a", "b"],
      "y",
    ),
  ] {
    let mode = if id == "p1.m1" { "inline" } else { "display" };
    let [first, last] = letters;
    let it = '\u{2062}';
    assert_element(
      &xml,
      "Math",
      &[&format!("xml:id=\"{id}\"")],
      &format!(
        r#"<Math mode="{mode}" tex="{tex}" text="{text}" xml:id="{id}"><XMath xml:id="{id}.1"><XMApp xml:id="{id}.1.1"><XMTok meaning="times" role="MULOP">{it}</XMTok><XMTok font="italic" role="UNKNOWN">{first}</XMTok><XMTok meaning="{digit}" role="NUMBER">{digit}</XMTok><XMTok font="italic" role="UNKNOWN">p</XMTok><XMTok font="italic" role="UNKNOWN">t</XMTok><XMText xml:id="{id}.1.1.6">{boxed}</XMText><XMTok font="italic" role="UNKNOWN">{last}</XMTok></XMApp></XMath></Math>"#
      ),
    );
  }
}

/// Plain TeX's indented display: each `\moveright` in the `\vbox` is a line of its own (as an `\hbox` in a vertical
/// box is), the box `width(p)+s` wide (pdftex `W:44.44449pt.`). Red (main cbb4cba440f): `W:469.75499pt.` (plain's `\hsize`)
/// and both lines in one `ltx:p`. Repro boxes-groups/moveright_plain_vbox_indents_its_lines.
#[test]
fn moveright_plain_vbox_indents_its_lines() {
  let (log, xml) = convert_files_with(
    repro!("moveright_plain_vbox_indents_its_lines.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"id1.1\""],
    r#"<p xml:id="id1.1">W:44.44449pt. <inline-block vattach="bottom" xml:id="id1.1.1">
        <p xml:id="id1.1.1.1"><text xoffset="10.0pt" xml:id="id1.1.1.1.1">line one</text></p>
        <p xml:id="id1.1.1.2"><text xoffset="10.0pt" xml:id="id1.1.1.2.1">line two</text></p>
      </inline-block></p>"#,
  );
}

/// No-regression guard (the brief's (c)): youngtab's skew rows stay one line each — one `ltx:p` holding one
/// `ltx:text xoffset` — as when Perl set each as a paragraph; staying in vertical mode without the line element put
/// both rows of a tableau side by side in one `ltx:p`. Witness 1007.4105. Repro
/// boxes-groups/youngtab_skew_tableau_rows_stay_lines.
#[test]
fn youngtab_skew_tableau_rows_stay_lines() {
  let (log, xml) = convert_files_with(
    repro!("youngtab_skew_tableau_rows_stay_lines.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  // each row: `<p><text xoffset><inline-block>` (the row's `\vbox` of ruled cells) and nothing else
  for (id, shift, cells) in [
    (
      "p1.1.2.1",
      "11.23334pt",
      &[("1", "p1.m1"), ("2", "p1.m2")][..],
    ),
    ("p1.1.2.2", "0.0pt", &[("3", "p1.m3"), ("4", "p1.m4")]),
    ("p1.1.4.1", "11.23334pt", &[("1", "p1.m5.m1")]),
    ("p1.1.4.2", "0.0pt", &[("2", "p1.m5.m2"), ("3", "p1.m5.m3")]),
  ] {
    let vrule = r#"<rule depth="2.2pt" height="8.7pt" width="0.3pt"/>"#;
    let hrule = r#"<rule height="0.3pt" width="100%"/>"#;
    let cells: String = cells
      .iter()
      .enumerate()
      .map(|(k, (n, m))| {
        format!(
          r#"{vrule}<text width="10.9pt" xml:id="{id}.1.1.1.{}"> <Math mode="inline" tex="{n}" text="{n}" xml:id="{m}"><XMath xml:id="{m}.1"><XMTok meaning="{n}" role="NUMBER">{n}</XMTok></XMath></Math> </text>"#,
          k + 1
        )
      })
      .collect();
    assert_element(
      &xml,
      "p",
      &[&format!("xml:id=\"{id}\"")],
      &format!(
        r#"<p xml:id="{id}"><text xoffset="{shift}" xml:id="{id}.1"><inline-block vattach="bottom" xml:id="{id}.1.1">{hrule}<p xml:id="{id}.1.1.1">{cells}{vrule}</p>{hrule}</inline-block></text></p>"#
      ),
    );
  }
  for tableau in ["p1.1.2", "p1.1.4"] {
    assert!(
      xml_elements(&xml, "p", &[&format!("xml:id=\"{tableau}.3\"")]).is_empty(),
      "{xml}"
    );
  }
}

/// The 1007.4105 diagram's entries (`\young(i)\otimes\young(j)` under `enableskew`, braced: the paper's `*+{…}`
/// hides the overflow behind a separate xy measuring defect, row XYSTARMEASURE) no longer take xymatrix's column halves
/// past 163.8pt, where `\pre@emit@i`'s cotangent step (×100, xymatrix.tex:201) overflowed. Red (main cbb4cba440f): 4 ×
/// `Error:expected:<dimen> Dimension too large.`. Witnesses 1007.4105 (4 errors), 1307.8289 (60), 1802.09253 (8) and
/// ten more. Repro boxes-groups/youngtab_skew_tensor_xymatrix_in_range.
#[test]
fn youngtab_skew_tensor_xymatrix_in_range() {
  let (log, xml) = convert_files_with(
    repro!("youngtab_skew_tensor_xymatrix_in_range.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let pictures = pictures(&xml);
  assert_eq!(pictures.len(), 1, "{xml}");
  assert_eq!(
    texts(&pictures[0]),
    [
      "⊗11", "⊗21", "⊗31", "⊗12", "⊗22", "⊗32", "⊗13", "⊗23", "⊗33"
    ],
    "{:#?}",
    pictures[0]
  );
}

/// A skew tableau now as wide as TeX makes it (34.00002pt), xymatrix's columns stand as pdflatex sets them: 34pt + 2 ×
/// 3pt object margin + 2pc = 64.0pt (the PDF's "1" glyphs 63.761bp apart). Red (main cbb4cba440f): 4 errors, the columns
/// 375pt apart. Witnesses 1007.4105, 1307.8289. Repro boxes-groups/youngtab_skew_xymatrix_columns_as_tex.
#[test]
fn youngtab_skew_xymatrix_columns_as_tex() {
  let (log, xml) = convert_files_with(
    repro!("youngtab_skew_xymatrix_columns_as_tex.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let pictures = pictures(&xml);
  assert_eq!(pictures.len(), 1, "{xml}");
  let nodes = &pictures[0];
  assert_eq!(texts(nodes), ["1234"; 9], "{nodes:#?}");
  for row in nodes.chunks(3) {
    assert_pt(row[1].x - row[0].x, 64.0, "column pitch 1-2", nodes);
    assert_pt(row[2].x - row[1].x, 64.0, "column pitch 2-3", nodes);
  }
}

/// Converts `tex` (its repro), expecting no Error or Warning, and each `(xml:id, ltx:p)` whole.
fn assert_paragraphs(tex: &str, paragraphs: &[(&str, &str)]) -> String {
  let (log, xml) = convert_files_with(tex, &[], Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for (id, p) in paragraphs {
    assert_element(&xml, "p", &[&format!("xml:id=\"{id}\"")], p);
  }
  xml
}

/// After `\section` our mode is the paragraph's where TeX's is vertical (row HEADINGMODE), so the command keeps Perl's
/// markup: no Error and no "5pt" (pdflatex 0 errors). Red (MOVERIGHTVMODE round 0): 1 error,
/// `<p>5pt<text>SE</text></p>`.
/// Repro boxes-groups/moveright_after_section_is_set_in_place.
#[test]
fn moveright_after_section_is_set_in_place() {
  assert_paragraphs(repro!("moveright_after_section_is_set_in_place.tex"), &[(
    "S1.p1.1",
    r#"<p xml:id="S1.p1.1"><text xoffset="5.0pt" xml:id="S1.p1.1.1">SE</text></p>"#,
  )]);
}

/// After the run-in heading `\paragraph`, as after `\section` (row HEADINGMODE). Red (MOVERIGHTVMODE round 0): 1 error
/// and "5pt". Repro boxes-groups/moveright_after_paragraph_heading_is_set_in_place.
#[test]
fn moveright_after_paragraph_heading_is_set_in_place() {
  assert_paragraphs(
    repro!("moveright_after_paragraph_heading_is_set_in_place.tex"),
    &[(
      "S0.SS0.SSS0.Px1.p1.1",
      r#"<p xml:id="S0.SS0.SSS0.Px1.p1.1"><text xoffset="5.0pt" xml:id="S0.SS0.SSS0.Px1.p1.1.1">PG</text></p>"#,
    )],
  );
}

/// No-regression guard (the brief's LaTeX vertical contexts): in `{center}`, the main vertical list, Perl's markup.
/// Repro boxes-groups/moveright_in_center_is_set_in_place.
#[test]
fn moveright_in_center_is_set_in_place() {
  assert_paragraphs(repro!("moveright_in_center_is_set_in_place.tex"), &[(
    "p1.1",
    r#"<p align="center" xml:id="p1.1"><text xoffset="5.0pt" xml:id="p1.1.1">CE</text></p>"#,
  )]);
}

/// No-regression guard: after `\item[L]` (TeX vertical until the text starts, pdflatex 0 errors), the item's paragraph
/// as Perl's. Repro boxes-groups/moveright_after_item_is_set_in_place.
#[test]
fn moveright_after_item_is_set_in_place() {
  assert_paragraphs(repro!("moveright_after_item_is_set_in_place.tex"), &[(
    "S0.I1.ix1.p1.1",
    r#"<p xml:id="S0.I1.ix1.p1.1"><text xoffset="5.0pt" xml:id="S0.I1.ix1.p1.1.1">DE</text></p>"#,
  )]);
}

/// No-regression guard: after `\vspace`, in the main vertical list, Perl's markup, the skip on its para. Repro
/// boxes-groups/moveright_after_vspace_is_set_in_place.
#[test]
fn moveright_after_vspace_is_set_in_place() {
  let xml = assert_paragraphs(repro!("moveright_after_vspace_is_set_in_place.tex"), &[]);
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p2\""],
    r#"<para cssstyle="--ltx-skip-before:5.0pt" xml:id="p2"><p xml:id="p2.1"><text xoffset="5.0pt" xml:id="p2.1.1">VS</text></p></para>"#,
  );
}

/// TeX reads an `\insert` body in internal vertical mode (tex.web §1099, pdflatex 0 errors); ours reads it as a group of
/// the paragraph (row INSERTMODE), so the command keeps Perl's markup. Red (MOVERIGHTVMODE round 0): 1 error and "5pt".
/// Repro boxes-groups/moveright_in_insert_is_set_in_place.
#[test]
fn moveright_in_insert_is_set_in_place() {
  assert_paragraphs(repro!("moveright_in_insert_is_set_in_place.tex"), &[(
    "p1.1",
    r#"<p xml:id="p1.1">Text<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>x</note> <text xoffset="5.0pt" xml:id="p1.1.1">IN</text> more.</p>"#,
  )]);
}

/// A minipage is a vertical box: each moved box is a line of its own and the text after it a new paragraph, as
/// pdflatex's lines "M1", "M2", "more". Red (main cbb4cba440f): "M1 M2 more" in one `ltx:p`. Repro
/// boxes-groups/moveright_in_minipage_stacks_its_lines.
#[test]
fn moveright_in_minipage_stacks_its_lines() {
  assert_paragraphs(repro!("moveright_in_minipage_stacks_its_lines.tex"), &[(
    "p1.1",
    r#"<p xml:id="p1.1"><inline-block class="ltx_minipage" vattach="middle" width="85.4pt" xml:id="p1.1.1">
        <p xml:id="p1.1.1.1"><text xoffset="5.0pt" xml:id="p1.1.1.1.1">M1</text></p>
        <p xml:id="p1.1.1.2"><text xoffset="5.0pt" xml:id="p1.1.1.2.1">M2</text></p>
        <p xml:id="p1.1.1.3">more</p>
      </inline-block></p>"#,
  )]);
}

/// In the main vertical list the moved box opens Perl's paragraph, so the space before the text after it and the line
/// end between two moved boxes stay: the words apart, as main cbb4cba440f and Perl set them. Red (MOVERIGHTVMODE round 0):
/// "cdmore text here." and "AB". Repro boxes-groups/moveright_in_main_list_keeps_the_following_space.
#[test]
fn moveright_in_main_list_keeps_the_following_space() {
  let xml = assert_paragraphs(
    repro!("moveright_in_main_list_keeps_the_following_space.tex"),
    &[
      (
        "p2.1",
        r#"<p xml:id="p2.1"><text xoffset="5.0pt" xml:id="p2.1.1">cd</text> more text here.</p>"#,
      ),
      (
        "p3.1",
        r#"<p xml:id="p3.1"><text xoffset="5.0pt" xml:id="p3.1.1">A</text><text xoffset="5.0pt" xml:id="p3.1.2">B</text></p>"#,
      ),
    ],
  );
  // the markup comparison drops a line end between tags; the text nodes keep it
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  let words: Vec<String> = doc
    .descendants()
    .filter(|node| node.has_tag_name("p"))
    .map(|p| {
      p.descendants()
        .filter(|node| node.is_text())
        .filter_map(|node| node.text())
        .collect()
    })
    .collect();
  assert_eq!(words, ["Para.", "cd more text here.", "A\nB"], "{xml}");
}

/// `\raise`, `\lower`, `\moveleft` and `\moveright` read their box through `get_size` so assigned `\wd`, `\ht`, `\dp`
/// (including `0pt` and assignments after an earlier measurement) and explicit `to` specifications are kept in the
/// shifted extent (tex.web §653 `hpack`, §670 `vpack`; Perl `raisedSizer` `TeX_Kern.pool.ltxml:88`; OD #1291 for
/// `\moveleft`/`\moveright`). Repro boxes-groups/raise_move_assigned_dimensions.
#[test]
fn raise_and_move_keep_assigned_box_dimensions() {
  let (log, xml) = convert_files_with(
    repro!("raise_move_assigned_dimensions.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paragraphs(&xml),
    [
      "RWD:50.0pt,11.94444pt,0.0pt.",
      "RHD:15.27782pt,25.0pt,5.0pt.",
      "LHD:15.27782pt,15.0pt,15.0pt.",
      "MRW:60.0pt,6.94444pt,0.0pt.",
      "MLW:40.0pt,6.94444pt,0.0pt.",
      "ML0:0.0pt,6.94444pt,0.0pt.",
      "MLH:10.27782pt,20.0pt,0.0pt.",
      "MRD:20.27782pt,6.94444pt,15.0pt.",
      "RZ0:0.0pt,11.94444pt,0.0pt.",
      "RAM:50.0pt,11.94444pt,0.0pt.",
      "RTO:50.0pt,11.94444pt,0.0pt.",
      "RSP:35.27782pt,11.94444pt,0.0pt.",
      "RVT:15.27782pt,35.0pt,0.0pt.",
      "RVP:15.27782pt,11.94444pt,18.05556pt.",
      "MTO:60.0pt,6.94444pt,0.0pt.",
      "RNW:-10.0pt,11.94444pt,0.0pt.",
      "RNH1:15.27782pt,0.0pt,8.0pt.",
      "RNH2:15.27782pt,3.0pt,2.0pt.",
      "MND:25.27782pt,6.94444pt,-5.0pt.",
      "HCTX:60.5556pt,25.0pt,5.0pt.",
      "VCTX1:60.0pt,25.30554pt,10.0pt.",
      "VCTX2:5.2778pt,25.30554pt,10.0pt.",
      "NEST:50.0pt,4.0pt,3.0pt.",
      "RB1:50.0pt,11.94444pt,0.0pt.",
      "RB2:50.0pt,12.0pt,4.0pt.",
      "MATHR:50.0pt,25.0pt,5.0pt.",
    ],
    "{xml}"
  );
}
