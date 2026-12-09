//! Red/green guards for batch AGUKEYPOINTS (AR5IVOPEN's ar5iv #636): agujournal2019's `{keypoints}` is a frontmatter
//! note of role `highlights` (elsarticle's `{highlights}`) holding the class's heading "Key Points:" and its `itemize`
//! (agujournal2019.cls:599-601), read by `\lx@add@frontmatter@until`; `\correspondingauthor`'s note keeps the class's
//! label "Corresponding author:" (:587-590). `ltx:note` takes no `name` (LaTeXML-meta.rnc:27-36), so each label is the
//! note's first element, `<text class="ltx_note_name">`. Each guard converts its repro and asserts the exact Error and
//! Warning counts and the notes whole. The XML of the other cases of the class's user layer (items holding math, a cite
//! and a url; two corresponding authors; the key points after the abstract; the Plain Language Summary and
//! `{acronyms}` beside them) are `% row:` lines of their repros (`guard_rows::class_bindings`); their HTML is here.
use super::{
  convert_files_with,
  perfect_kernel_batch46::{convert_html_with, error_count, warning_count},
};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/class-bindings/",
      $name,
      ".tex"
    ))
  };
}

/// Converts `tex`, checks its (errors, warnings) are `counts`, and returns its XML, whitespace squashed.
#[track_caller]
fn xml_with(tex: &str, counts: (usize, usize)) -> String {
  let (log, xml) = convert_files_with(tex, &[], Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), counts, "{log}");
  xml.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The whole element of `xml` that opens with `open` (`<note role="highlights"`), up to its own closing tag.
#[track_caller]
fn element<'a>(xml: &'a str, open: &str) -> &'a str {
  let start = xml
    .find(open)
    .unwrap_or_else(|| panic!("no {open} in {xml}"));
  let name = &open[1..open.find(' ').unwrap_or(open.len())];
  let (opening, closing) = (format!("<{name}"), format!("</{name}>"));
  let mut depth = 0usize;
  let mut at = start;
  loop {
    let next_open = xml[at + 1..].find(&opening).map(|i| i + at + 1);
    let next_close = xml[at..]
      .find(&closing)
      .map(|i| i + at)
      .expect("a closed element");
    match next_open {
      Some(o) if o < next_close => {
        depth += 1;
        at = o;
      },
      _ if depth == 0 => return &xml[start..next_close + closing.len()],
      _ => {
        depth -= 1;
        at = next_close + 1;
      },
    }
  }
}

/// One item of the highlights list, `n` its number (`i<n>`) and `ord` its ordinal tag.
fn item(n: usize, ord: &str, text: &str) -> String {
  format!(
    r#"<item xml:id="S0.I1.i{n}"> <tags> <tag>•</tag> <tag role="autoref">item <text xml:id="S0.I1.i{n}.1"/></tag> <tag role="typerefnum">{ord} item</tag> </tags> <para xml:id="S0.I1.i{n}.p1"> <p xml:id="S0.I1.i{n}.p1.1">{text}</p> </para> </item>"#
  )
}

const CORRESPONDING: &str = r#"<note role="corresponding" xml:id="id3"><text class="ltx_note_name" xml:id="id3.1">Corresponding author:</text> Ann Able, ann@a.org</note>"#;

/// agujournal2019.cls:599-601, :587-590 (2003.03231, 1810.04324, 1903.07205, 2003.03010): the key points a highlights
/// note under "Key Points:", three items; the corresponding note led by its label; in the XML and the HTML.
#[test]
fn agu_keypoints_are_a_highlights_note_under_their_heading() {
  let tex = repro!("agujournal2019_keypoints_is_a_highlights_note");
  let xml = xml_with(tex, (0, 0));
  assert_eq!(
    element(&xml, r#"<note role="highlights""#),
    format!(
      r#"<note role="highlights" xml:id="id1"><text class="ltx_note_name" xml:id="id1.1">Key Points:</text><itemize xml:id="S0.I1"> {} {} {} </itemize></note>"#,
      item(1, "1st", "First key point."),
      item(2, "2nd", "Second key point."),
      item(3, "3rd", "Third key point.")
    )
  );
  assert_eq!(
    element(&xml, r#"<note role="corresponding""#),
    CORRESPONDING
  );
  assert!(!xml.contains("<classification"), "{xml}");
  assert_eq!(xml.matches(">Key Points:</text>").count(), 1, "{xml}");

  let (log, html) = convert_html_with(tex, "--preload=ar5iv.sty");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let html = html.split_whitespace().collect::<Vec<_>>().join(" ");
  assert_eq!(html.matches(">Key Points:</span>").count(), 1, "{html}");
  let html_item = |n: usize, text: &str| {
    format!(
      r#"<span id="S0.I1.i{n}" class="ltx_item" style="list-style-type:none;"><span class="ltx_tag ltx_tag_item">•</span> <span id="S0.I1.i{n}.p1" class="ltx_para"> <span id="S0.I1.i{n}.p1.1" class="ltx_p">{text}</span> </span></span>"#
    )
  };
  assert_eq!(
    element(&html, r#"<div id="id1""#),
    format!(
      r#"<div id="id1" class="ltx_note ltx_role_highlights ltx_note_unmarked"><span id="id1.1" class="ltx_text ltx_note_name">Key Points:</span> <span id="S0.I1" class="ltx_itemize"> {} {} {} </span></div>"#,
      html_item(1, "First key point."),
      html_item(2, "Second key point."),
      html_item(3, "Third key point.")
    )
  );
  assert_eq!(
    element(&html, r#"<div id="id3""#),
    r#"<div id="id3" class="ltx_note ltx_role_corresponding ltx_note_unmarked"><span id="id3.1" class="ltx_text ltx_note_name">Corresponding author:</span> Ann Able, ann@a.org</div>"#
  );
}

/// The body's terminal met inside a group an item opened (`\item First {\bfseries …` never closed; pdflatex: 1 `!`):
/// `until_terminal_inside_group` closes the group with a Warning, and the note keeps both items.
#[test]
fn agu_keypoints_ended_inside_a_group_keep_their_items() {
  let xml = xml_with(
    repro!("agujournal2019_keypoints_ended_inside_a_group"),
    (1, 1),
  );
  assert_eq!(
    element(&xml, r#"<note role="highlights""#),
    format!(
      r#"<note role="highlights" xml:id="id1"><text class="ltx_note_name" xml:id="id1.1">Key Points:</text><itemize xml:id="S0.I1"> {} {} </itemize></note>"#,
      item(
        1,
        "1st",
        r#"First <text font="bold" xml:id="S0.I1.i1.p1.1.1">key point.</text>"#
      ),
      item(
        2,
        "2nd",
        r#"<text font="bold" xml:id="S0.I1.i2.p1.1.1">Second key point.</text>"#
      )
    )
  );
  assert_eq!(
    element(&xml, r#"<note role="corresponding""#),
    CORRESPONDING
  );
}

/// A document's own `\renewenvironment{keypoints}` is the one used, as under pdflatex: its heading over its list.
#[test]
fn agu_keypoints_renewed_by_the_document_are_the_documents() {
  let xml = xml_with(
    repro!("agujournal2019_keypoints_renewed_by_the_document"),
    (0, 0),
  );
  assert!(!xml.contains(r#"role="highlights""#), "{xml}");
  assert!(!xml.contains("<classification"), "{xml}");
  let item = |n: usize, text: &str| {
    format!(
      r#"<item xml:id="Sx1.I1.i{n}"> <tags> <tag>{n}.</tag> <tag role="autoref">item {n}<text xml:id="Sx1.I1.i{n}.1"/></tag> <tag role="refnum">{n}</tag> <tag role="typerefnum">item {n}</tag> </tags> <para xml:id="Sx1.I1.i{n}.p1"> <p xml:id="Sx1.I1.i{n}.p1.1">{text}</p> </para> </item>"#
    )
  };
  assert_eq!(
    element(&xml, r#"<section xml:id="Sx1""#),
    format!(
      r#"<section xml:id="Sx1"> <title>My Points</title> <para xml:id="Sx1.p1"> <enumerate xml:id="Sx1.I1"> {} {} </enumerate> </para> </section>"#,
      item(1, "First key point."),
      item(2, "Second key point.")
    )
  );
}

/// The HTML of two row-guarded repros: an item's MathML, apacite cite and url link inside the highlights note, and a
/// second corresponding note whose address is a `mailto:` link (agujournal2019.cls:587-590, :599-601).
#[test]
fn agu_notes_keep_math_cite_url_and_links_in_html() {
  let html_of = |tex: &str| {
    let (log, html) = convert_html_with(tex, "--preload=ar5iv.sty");
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    html.split_whitespace().collect::<Vec<_>>().join(" ")
  };
  let html = html_of(repro!("agujournal2019_keypoints_items_hold_math_cite_url"));
  let item = |n: usize, text: &str| {
    format!(
      r#"<span id="S0.I1.i{n}" class="ltx_item" style="list-style-type:none;"><span class="ltx_tag ltx_tag_item">•</span> <span id="S0.I1.i{n}.p1" class="ltx_para"> <span id="S0.I1.i{n}.p1.1" class="ltx_p">{text}</span> </span></span>"#
    )
  };
  assert_eq!(
    element(&html, r#"<div id="id1""#),
    format!(
      r#"<div id="id1" class="ltx_note ltx_role_highlights ltx_note_unmarked"><span id="id1.1" class="ltx_text ltx_note_name">Key Points:</span> <span id="S0.I1" class="ltx_itemize"> {} {} {} </span></div>"#,
      item(
        1,
        r#"Energy <math id="S0.I1.i1.p1.m1" class="ltx_Math" alttext="E=mc^{2}" display="inline" intent=":literal"><mrow><mi>E</mi><mo>=</mo><mrow><mi>m</mi><mo>⁢</mo><msup><mi>c</mi><mn>2</mn></msup></mrow></mrow></math> is kept."#
      ),
      item(
        2,
        r##"As shown by <cite class="ltx_cite ltx_citemacro_cite">(Able, <a href="#bib.bib1" title="" class="ltx_ref">2020</a>)</cite>."##
      ),
      item(
        3,
        r#"Data at <a href="http://a.org/x" title="" class="ltx_ref ltx_url ltx_font_typewriter">http://a.org/x</a>."#
      )
    )
  );
  let html = html_of(repro!(
    "agujournal2019_corresponding_author_twice_with_a_mailto_link"
  ));
  assert_eq!(
    element(&html, r#"<div id="id4""#),
    r#"<div id="id4" class="ltx_note ltx_role_corresponding ltx_note_unmarked"><span id="id4.1" class="ltx_text ltx_note_name">Corresponding author:</span> Bob Baker, <a href="mailto:bob@b.org" title="" class="ltx_ref ltx_href">bob@b.org</a></div>"#
  );
}
