//! INTERTEXT: the page of an `\intertext` that holds more than words (issue 1670): a list is a list of the page, in a cell
//! across the display, and a `flushright` paragraph keeps its side. The words, in XML and on the page, are guard rows
//! (`package-bindings/amsmath_intertext_*.tex`). Witness 1402.0606 (16 lists in `\intertext`s).
use libxml::{parser::Parser, tree::Node};

use super::perfect_kernel_batch46::{convert_html_with, error_count, warning_count};

/// `side: element(words) …` of every cell of the page that holds text between rows.
fn text_rows(node: &Node, found: &mut Vec<String>) {
  let class = node.get_attribute("class").unwrap_or_default();
  let is_text_cell = node.get_name() == "td"
    && node
      .get_attribute("style")
      .is_some_and(|style| style.contains("white-space:normal"));
  if is_text_cell {
    let side = class
      .split_whitespace()
      .find_map(|name| name.strip_prefix("ltx_align_"))
      .unwrap_or("-");
    let parts: Vec<String> = node
      .get_child_nodes()
      .iter()
      .map(|part| {
        let words = part.get_content();
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        (part.get_name(), words)
      })
      .filter(|(_, words)| !words.is_empty())
      .map(|(name, words)| format!("{name}({words})"))
      .collect();
    found.push(format!("{side}: {}", parts.join(" ")));
    return;
  }
  for child in node.get_child_elements() {
    text_rows(&child, found);
  }
}

#[test]
fn a_list_in_an_intertext_is_a_list_of_the_page() {
  let tex = r"\documentclass{article}
\usepackage{amsmath}
\begin{document}
\begin{align} a &= b \intertext{Aa \begin{itemize}\item Ab \end{itemize} Ac} c &= d
\intertext{\begin{flushright}Ad\end{flushright}} e &= f \intertext{Ae\endgraf Af} g &= h \end{align}
\begin{gather} a = b \intertext{\begin{enumerate}\item Ba \end{enumerate}} c = d \end{gather}
\end{document}";
  let (stderr, html) = convert_html_with(tex, "--preload=ar5iv.sty");
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  let page = Parser::default_html()
    .parse_string(&html)
    .expect("the page parses");
  let mut found = Vec::new();
  text_rows(&page.get_root_element().expect("a root"), &mut found);
  assert_eq!(
    found,
    [
      "left: p(Aa) ul(• Ab) p(Ac)",
      "right: text(Ad)",
      "left: text(Ae)",
      "left: text(Af)",
      "left: ol(1. Ba)",
    ],
    "{html}"
  );
}
