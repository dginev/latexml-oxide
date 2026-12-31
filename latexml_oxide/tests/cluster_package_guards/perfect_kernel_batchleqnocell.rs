//! LEQNOCELL: an untagged row of a leqno equation table keeps an empty left tag cell (OXIDIZED_DESIGN_DIVERGENCES
//! #1297), so its cells stay under the numbered rows' columns, as in TeX's leqno layout. Witness 1403.1525 (ar5iv issue
//! 227: its `\nonumber` row's long right side landed in the left-hand column and the page scrolled sideways).
use libxml::{parser::Parser, tree::Node};

use super::perfect_kernel_batch46::{convert_html, error_count, warning_count};

fn has_class(node: &Node, class: &str) -> bool {
  node
    .get_attribute("class")
    .is_some_and(|c| c.split_whitespace().any(|x| x == class))
}

/// Each row of `table`, not of a table nested in one of its cells: its cells' classes, `rowspan`/`colspan`, and an
/// eqno cell's text in brackets.
fn rows_of(table: &Node, rows: &mut Vec<String>) {
  for child in table.get_child_elements() {
    if has_class(&child, "ltx_eqn_table") {
      continue;
    }
    if has_class(&child, "ltx_eqn_row") {
      let cells: Vec<String> = child
        .get_child_elements()
        .iter()
        .filter(|c| has_class(c, "ltx_eqn_cell"))
        .map(|c| {
          let mut cell = c.get_attribute("class").unwrap_or_default();
          for span in ["rowspan", "colspan"] {
            if let Some(n) = c.get_attribute(span) {
              cell.push_str(&format!(" {span}={n}"));
            }
          }
          if has_class(c, "ltx_eqn_eqno") {
            cell.push_str(&format!(" [{}]", c.get_content().trim()));
          }
          cell
        })
        .collect();
      rows.push(cells.join(" | "));
    } else {
      rows_of(&child, rows);
    }
  }
}

/// Every equation table of the page, in document order, as `id: row / row / …` ([`rows_of`]).
fn eqn_tables(html: &str) -> Vec<String> {
  let doc = Parser::default_html()
    .parse_string(html)
    .expect("the page parses");
  let mut tables = Vec::new();
  let mut stack = vec![doc.get_root_element().expect("a root")];
  while let Some(node) = stack.pop() {
    if has_class(&node, "ltx_eqn_table") {
      let mut rows = Vec::new();
      rows_of(&node, &mut rows);
      tables.push(format!(
        "{}: {}",
        node.get_attribute("id").unwrap_or_default(),
        rows.join(" / ")
      ));
    }
    let mut children = node.get_child_elements();
    children.reverse();
    stack.extend(children);
  }
  tables
}

const NOTAG: &str = "ltx_eqn_cell ltx_eqn_eqno ltx_align_middle ltx_align_left []";
const PADL: &str = "ltx_eqn_cell ltx_eqn_center_padleft";
const PADR: &str = "ltx_eqn_cell ltx_eqn_center_padright";
const R: &str = "ltx_td ltx_align_right ltx_eqn_cell";
const L: &str = "ltx_td ltx_align_left ltx_eqn_cell";
const C: &str = "ltx_td ltx_align_center ltx_eqn_cell";
const E: &str = "ltx_td ltx_eqn_cell";
const G: &str = "ltx_eqn_cell ltx_align_center";

/// A numbered row's left tag cell.
fn tag(number: &str) -> String {
  format!("ltx_eqn_cell ltx_eqn_eqno ltx_align_middle ltx_align_left rowspan=1 [{number}]")
}

/// A table as [`eqn_tables`] prints it.
fn table(id: &str, rows: &[&[&str]]) -> String {
  let rows: Vec<String> = rows.iter().map(|cells| cells.join(" | ")).collect();
  format!("{id}: {}", rows.join(" / "))
}

/// The leqno shapes (amsart): an untagged row first, in the middle (the witness's `\nonumber` row) and last, in
/// `{align}`, `{gather}`, `{eqnarray}`, `{alignat}`, an `{align*}` with one `\tag`, past an `\intertext`, in
/// `{subequations}` and in a minipage (the span form): each row has as many cells as a numbered row, its first an
/// empty tag cell. A table no row of which shows a tag (`{align*}`, `{subequations}` around `{align*}`, whose group
/// tag is never shown) gains no column, nor does a display in a `\parbox` in a numbered `{align}` (its own table),
/// nor a row inside a tagged group with no tagged descendant (`{subequations}` around `{equation*}` and `{align*}`),
/// whether or not the group's rowspan reaches it (S0.E12 pins the invented group tag, row SUBEQGROUPTAG).
/// Red (MAIN1317): an untagged row lacks the left cell; red (751e80fa5e7): the rows inside the group gained one.
/// Repros alignment/leqno_untagged_row_keeps_its_tag_cell, alignment/leqno_group_rowspan_rows_gain_no_tag_cell.
#[test]
fn leqno_untagged_rows_keep_the_tag_column() {
  let tex = r"\documentclass{amsart}
\begin{document}
\begin{align} P &= B - x, \\ &\quad\text{where } B = 1 \nonumber \\ Q &= y \end{align}
\begin{align} a &= 1 \nonumber \\ e &= 2 \\ f &= 3 \notag \end{align}
\begin{gather} a = 1 \\ b = 2 \nonumber \end{gather}
\begin{eqnarray} a &=& 1 \\ b &=& 2 \nonumber \end{eqnarray}
\begin{alignat}{2} a &= 1 &\quad b &= 2 \\ c &= 3 \nonumber &\quad d &= 4 \end{alignat}
\begin{align*} a &= 1 \tag{T} \\ e &= 2 \end{align*}
\begin{align} a &= 1 \\ e &= 2 \nonumber \intertext{and} f &= 3 \nonumber \end{align}
\begin{subequations}\begin{align} a &= 1 \\ e &= 2 \nonumber \end{align}\end{subequations}
\begin{minipage}{8cm}\begin{align} a &= 1 \\ e &= 2 \nonumber \end{align}\end{minipage}
\begin{align*} a &= 1 \\ e &= 2 \end{align*}
\begin{subequations}\begin{align*} a &= 1 \\ e &= 2 \end{align*}\end{subequations}
\begin{align} a &= 1 \\ b &= \parbox{3cm}{\begin{equation*} x \end{equation*}} \end{align}
\begin{subequations}\begin{equation*} x = 1 \end{equation*}\begin{align*} a &= 1 \\ e &= 2 \end{align*}\end{subequations}
\end{document}
";
  let (stderr, html) = convert_html(tex);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  let expected = vec![
    // The witness's shape: the `\nonumber` row's "where" clause sits in the right-hand column.
    table("S0.EGx1", &[
      &[&tag("(1)"), PADL, R, L, PADR],
      &[NOTAG, PADL, E, L, PADR],
      &[&tag("(2)"), PADL, R, L, PADR],
    ]),
    table("S0.EGx2", &[
      &[NOTAG, PADL, R, L, PADR],
      &[&tag("(3)"), PADL, R, L, PADR],
      &[NOTAG, PADL, R, L, PADR],
    ]),
    table("S0.EGx3", &[&[&tag("(4)"), PADL, G, PADR], &[
      NOTAG, PADL, G, PADR,
    ]]),
    table("S0.EGx4", &[&[&tag("(5)"), PADL, R, C, L, PADR], &[
      NOTAG, PADL, R, C, L, PADR,
    ]]),
    table("S0.EGx5", &[&[&tag("(6)"), PADL, R, L, R, L, PADR], &[
      NOTAG, PADL, R, L, R, L, PADR,
    ]]),
    table("S0.EGx6", &[&[&tag("(T)"), PADL, R, L, PADR], &[
      NOTAG, PADL, R, L, PADR,
    ]]),
    table("S0.EGx7", &[
      &[&tag("(7)"), PADL, R, L, PADR],
      &[NOTAG, PADL, R, L, PADR],
      &["ltx_eqn_cell ltx_align_left colspan=5"],
      &[NOTAG, PADL, R, L, PADR],
    ]),
    table("S0.E8", &[
      &["ltx_eqn_cell colspan=5"],
      &[&tag("(8a)"), PADL, R, L, PADR],
      &[NOTAG, PADL, R, L, PADR],
    ]),
    // The minipage's (span form: a span cell takes no rowspan).
    table("S0.EGx9", &[
      &[&tag("(9)").replace(" rowspan=1", ""), PADL, R, L, PADR],
      &[NOTAG, PADL, R, L, PADR],
    ]),
    // No tag shown: no tag column.
    table("S0.EGx10", &[&[PADL, R, L, PADR], &[PADL, R, L, PADR]]),
    table("S0.E10", &[
      &["ltx_eqn_cell colspan=5"],
      &[PADL, R, L, PADR],
      &[PADL, R, L, PADR],
    ]),
    // The `\parbox`'s display (the table after it) is its own, untagged table.
    table("S0.EGx12", &[&[&tag("(11)"), PADL, R, L, PADR], &[
      NOTAG, PADL, R, L, PADR,
    ]]),
    table("S0.Ex4b.m2.1", &[&[PADL, G, PADR]]),
    // A group tag with no tagged row rowspans its rows (eqnumtd's first branch): rows under it gain no cell, as before.
    // pdflatex prints no tag here, and the rowspan of 3 stops short of the last row: row SUBEQGROUPTAG.
    table("S0.E12", &[
      &[
        "ltx_eqn_cell ltx_eqn_eqno ltx_align_middle ltx_align_left rowspan=3 [(12)]",
        PADL,
        "ltx_eqn_cell ltx_align_center colspan=2",
        PADR,
      ],
      &["ltx_eqn_cell colspan=5"],
      &[PADL, R, L, PADR],
      &[PADL, R, L, PADR],
    ]),
  ];
  assert_eq!(eqn_tables(&html), expected, "{html}");
}
