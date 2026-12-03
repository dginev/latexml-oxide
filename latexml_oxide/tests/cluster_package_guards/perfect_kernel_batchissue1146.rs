//! Red/green guard for user issue 1146: a lone `\vdots` keeps its size (Perl `math_common.pool.ltxml:469-477`,
//! `sizer => "\x{22EE}"`), so the alignment keeps its cell, row and column (`Core/Alignment.pm:464-477`); and
//! it starts no paragraph, as TeX's `\vbox` (fontmath.ltx:404; OD #1204).
use latexml::util::test::convert_with;
use roxmltree::{Document, Node};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The `tex` of each equation's (first) formula in the equation group of class `class`, in order.
fn group_formulas(doc: &Document, class: &str) -> Vec<String> {
  let group = doc
    .descendants()
    .find(|n| n.has_tag_name("equationgroup") && n.attribute("class") == Some(class))
    .expect("the equation group");
  group
    .children()
    .filter(|n| n.has_tag_name("equation"))
    .map(|eq| {
      eq.descendants()
        .find(|n| n.has_tag_name("Math"))
        .and_then(|m| m.attribute("tex"))
        .unwrap_or_default()
        .to_string()
    })
    .collect()
}

/// The tag (`(1)`, not the refnum) of each equation in the equation group of class `class`, in order.
fn group_tags(doc: &Document, class: &str) -> Vec<String> {
  let group = doc
    .descendants()
    .find(|n| n.has_tag_name("equationgroup") && n.attribute("class") == Some(class))
    .expect("the equation group");
  group
    .children()
    .filter(|n| n.has_tag_name("equation"))
    .filter_map(|eq| {
      eq.descendants()
        .find(|n| n.has_tag_name("tag") && n.attribute("role").is_none())
    })
    .map(text)
    .collect()
}

/// The text of `node`, whitespace-trimmed.
fn text(node: Node) -> String {
  node
    .descendants()
    .filter(|n| n.is_text())
    .filter_map(|n| n.text())
    .collect::<String>()
    .trim()
    .to_string()
}

/// Issue 1146 (1701.02835, 2004.13386): `\vdots` alone in a pmatrix cell, a gather row, an align row and an `@{}`
/// tabular cell has no padding to size its cell; with its sizer the cell is not empty, so none of them is pruned.
#[test]
fn vdots_alone_in_a_cell_keeps_its_size() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/alignment-bindings/vdots_alone_in_a_cell_keeps_its_size.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let doc = Document::parse(&xml).expect("well-formed XML");

  // the pmatrix, the gather row, and the align row's formula and its cell
  let vdots: Vec<String> = doc
    .descendants()
    .filter(|n| n.has_tag_name("XMTok") && n.attribute("name") == Some("vdots"))
    .map(text)
    .collect();
  assert_eq!(vdots, ["\u{22EE}"; 4], "{xml}");
  assert!(
    doc
      .descendants()
      .filter(|n| n.has_tag_name("XMCell"))
      .all(|cell| cell.has_children()),
    "{xml}"
  );
  let pmatrix = doc
    .descendants()
    .find(|n| n.has_tag_name("Math") && n.attribute("tex").is_some_and(|t| t.contains("pmatrix")))
    .expect("the pmatrix");
  assert_eq!(
    pmatrix.attribute("text"),
    Some("matrix@(Array[[1, vdots, 2]])"),
    "{xml}"
  );

  assert_eq!(
    doc
      .descendants()
      .filter(|n| n.has_tag_name("equation"))
      .count(),
    7,
    "{xml}"
  );
  let rows = [
    "\\displaystyle a=b",
    "\\displaystyle\\vdots",
    "\\displaystyle c=d",
  ];
  assert_eq!(group_formulas(&doc, "ltx_eqn_gather"), rows, "{xml}");
  assert_eq!(group_formulas(&doc, "ltx_eqn_align"), rows, "{xml}");
  // the gather's `\vdots` row keeps its equation number
  assert_eq!(
    group_tags(&doc, "ltx_eqn_gather"),
    ["(1)", "(2)", "(3)"],
    "{xml}"
  );
  assert_eq!(
    group_tags(&doc, "ltx_eqn_align"),
    ["(4)", "(5)", "(6)"],
    "{xml}"
  );

  // the tabular's second column, a text `\vdots`
  let tabular = doc
    .descendants()
    .find(|n| n.has_tag_name("tabular"))
    .expect("the tabular");
  let tabular_cells: Vec<String> = tabular
    .descendants()
    .filter(|n| n.has_tag_name("td"))
    .map(text)
    .collect();
  assert_eq!(tabular_cells, ["1", "\u{22EE}"], "{xml}");
}

/// Each `p`'s content, a bold `text` written `<b>…</b>`.
fn paragraphs(doc: &Document) -> Vec<String> {
  doc
    .descendants()
    .filter(|n| n.has_tag_name("p"))
    .map(|p| {
      p.children()
        .map(|c| match c.attribute("font") {
          Some("bold") if c.has_tag_name("text") => format!("<b>{}</b>", text(c)),
          _ if c.is_text() => c.text().unwrap_or_default().to_string(),
          _ => format!("<{}>", c.tag_name().name()),
        })
        .collect()
    })
    .collect()
}

/// Issue 1146, OD #1204: text `\vdots` is a `\vbox` (fontmath.ltx:404) and starts no paragraph, so it runs no
/// `\everypar`; the paragraph a following `x` starts runs it after the dots. `\dots` starts one.
#[test]
fn vdots_runs_no_everypar() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/paragraph-mode/vdots_runs_no_everypar.tex");
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let doc = Document::parse(&xml).expect("well-formed XML");
  assert_eq!(
    paragraphs(&doc),
    ["\u{22EE}", "\u{22EE}<b>G</b>x", "<b>F</b>\u{2026}"],
    "{xml}"
  );
}
