//! Guards for batch FIGROWS (FIGURE_MODEL.md §7 row 4): every element whose panels stand in rows says how they do. The
//! shapes themselves are `% row:` lines of the repros under `tools/perfect_kernel/repros/captions-floats/`, whose XML
//! `guard_rows` passes through [`row_owner_misses`] too. OXIDIZED_DESIGN_DIVERGENCES #1562.
use std::path::{Path, PathBuf};

use latexml::util::test::check_requirements;

use super::perfect_kernel_batch46::{error_count, warning_count};

fn has_class(node: &roxmltree::Node, class: &str) -> bool {
  node
    .attribute("class")
    .is_some_and(|c| c.split_whitespace().any(|c| c == class))
}

/// The row owners of `xml` that break the model: an element of two or more panels (`ltx_figure_panel`) has `panelcols`,
/// no fewer than its fullest row holds unless its rows are one matrix; `panelfill` is there exactly where its line
/// (`panelline`) is and every panel of each row that states a `panelwidth` states its own, and is then the fullest such
/// row's sum (FIGSWITCH: a row of words or a table withholds none).
pub(crate) fn row_owner_misses(xml: &str) -> Vec<String> {
  let Ok(doc) = roxmltree::Document::parse(xml) else {
    return Vec::new();
  };
  let mut misses = Vec::new();
  for owner in doc.descendants().filter(roxmltree::Node::is_element) {
    let mut rows: Vec<Vec<Option<f64>>> = vec![Vec::new()];
    for child in owner.children().filter(roxmltree::Node::is_element) {
      if matches!(child.tag_name().name(), "break" | "caption") {
        rows.push(Vec::new());
      } else if has_class(&child, "ltx_figure_panel") {
        let width = child.attribute("panelwidth").and_then(|w| w.parse().ok());
        rows.last_mut().unwrap().push(width);
      }
    }
    if rows.iter().map(Vec::len).sum::<usize>() < 2 {
      continue;
    }
    let mut miss = |what: String| {
      misses.push(format!(
        "<{} class={:?} panelcols={:?} panelfill={:?}>: {what}",
        owner.tag_name().name(),
        owner.attribute("class"),
        owner.attribute("panelcols"),
        owner.attribute("panelfill"),
      ));
    };
    let fullest = rows.iter().map(Vec::len).max().unwrap_or(0);
    match owner.attribute("panelcols").map(str::parse::<usize>) {
      Some(Ok(cols))
        if cols == fullest || cols > fullest && has_class(&owner, "ltx_panels_matrix") => {},
      _ => miss(format!("its fullest row holds {fullest} panels")),
    }
    let fill = rows
      .iter()
      .filter(|row| row.iter().any(Option::is_some))
      .map(|row| row.iter().copied().sum::<Option<f64>>())
      .collect::<Option<Vec<f64>>>()
      .filter(|sums| !sums.is_empty())
      .map(|sums| sums.into_iter().fold(0.0, f64::max));
    let stated = owner
      .attribute("panelfill")
      .and_then(|f| f.parse::<f64>().ok());
    match (fill, stated) {
      (Some(sum), Some(fill)) if (sum - fill).abs() > 0.002 => {
        miss(format!("its fullest row adds up to {sum:.3}"))
      },
      (None, Some(_)) => miss("a panel of a sized row states no width".to_string()),
      (Some(sum), None) if owner.has_attribute("panelline") => miss(format!(
        "its sized rows state their widths, {sum:.3} at most"
      )),
      _ => {},
    }
  }
  misses
}

/// The golden XML files of the fixture sweeps under `dir`.
fn goldens(dir: &Path, found: &mut Vec<PathBuf>) {
  for entry in std::fs::read_dir(dir).unwrap().flatten() {
    let path = entry.path();
    if path.is_dir() {
      goldens(&path, found);
    } else if path.extension().is_some_and(|x| x == "xml") {
      found.push(path);
    }
  }
}

/// FIGURE_MODEL.md rule 4 over every figure fixture: the sweeps hold their goldens equal to the output.
#[test]
fn every_row_owner_of_the_fixtures_states_its_rows() {
  let mut files = Vec::new();
  goldens(
    &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"),
    &mut files,
  );
  let mut owners = 0;
  let mut report = Vec::new();
  for file in &files {
    let Ok(xml) = std::fs::read_to_string(file) else {
      continue;
    };
    owners += xml.matches(" panelcols=\"").count();
    report.extend(
      row_owner_misses(&xml)
        .into_iter()
        .map(|miss| format!("{}: {miss}", file.display())),
    );
  }
  assert!(owners > 20, "{owners} row owners in {} files", files.len());
  assert!(report.is_empty(), "{}", report.join("\n"));
}

/// Every start tag of `html` that sets a row or stands in one: its name, its class and the sizes its style sets.
fn row_tags(html: &str) -> Vec<String> {
  let attribute = |tag: &str, name: &str| {
    tag
      .split_once(&format!(" {name}=\""))
      .and_then(|(_, rest)| rest.split_once('"'))
      .map(|(value, _)| value.to_string())
      .unwrap_or_default()
  };
  html
    .split('<')
    .filter_map(|rest| rest.split_once('>').map(|(tag, _)| tag))
    .filter_map(|tag| {
      let class = attribute(tag, "class");
      let in_a_row = class.split(' ').any(|c| {
        c.starts_with("ltx_flex")
          || matches!(
            c,
            "ltx_minipage" | "ltx_graphics" | "ltx_break" | "ltx_framed" | "ltx_figure_panel"
          )
      });
      let kept: Vec<&str> = class
        .split(' ')
        .filter(|c| !c.contains("missing") && !c.contains("align") && *c != "ltx_centering")
        .collect();
      let style = attribute(tag, "style");
      let sizes: Vec<&str> = style
        .split(';')
        .filter(|rule| {
          ["width:", "min-width:", "margin"]
            .iter()
            .any(|p| rule.starts_with(p))
        })
        .collect();
      in_a_row.then(|| {
        let name = tag.split(' ').next().unwrap_or_default();
        format!("{name}.{} {}", kept.join(" "), sizes.join(";"))
          .trim_end()
          .to_string()
      })
    })
    .collect()
}

const ROWS_IN_BOXES: &str = r"\documentclass{article}
\usepackage{graphicx,subcaption}
\begin{document}
\begin{figure}
\begin{minipage}{\linewidth}
\includegraphics[width=.4\linewidth]{example-image-a.pdf} \includegraphics[width=.4\linewidth]{example-image-b.pdf}
\end{minipage}
\caption{Images}
\end{figure}
\begin{figure}
\begin{minipage}{\linewidth}
\begin{minipage}{.4\linewidth}\includegraphics[width=\linewidth]{example-image-a.pdf}\end{minipage}
\begin{minipage}{.4\linewidth}\includegraphics[width=\linewidth]{example-image-b.pdf}\end{minipage}
\end{minipage}
\caption{Boxes}
\end{figure}
\begin{figure}
\fbox{\includegraphics[width=.4\linewidth]{example-image-a.pdf} \includegraphics[width=.4\linewidth]{example-image-b.pdf}}
\caption{Frame}
\end{figure}
\begin{figure}
\begin{minipage}{\linewidth}
\includegraphics[width=.3\linewidth]{example-image-a.pdf} \includegraphics[width=.6\linewidth]{example-image-b.pdf}
\end{minipage}
\caption{Unequal images}
\end{figure}
\begin{figure}
\begin{minipage}{.3\linewidth}\includegraphics[width=\linewidth]{example-image-a.pdf}\end{minipage}
\begin{minipage}{.6\linewidth}
\begin{subfigure}{.4\linewidth}\includegraphics[width=\linewidth]{example-image-a.pdf}\end{subfigure}
\begin{subfigure}{.4\linewidth}\includegraphics[width=\linewidth]{example-image-b.pdf}\end{subfigure}
\end{minipage}
\caption{A box of sub-figures beside another}
\end{figure}
\end{document}
";

/// The HTML of a box's row: equal images are cells, boxes of a declared width stand at it, a frame stays inline, unequal
/// images stay as they were, a box of sub-figures is one panel of its float (2107.09731, 2111.05508, 1106.0319,
/// 2007.15568).
#[test]
fn a_row_in_a_box_keeps_the_scale_of_its_panels_in_the_html() {
  if !check_requirements(&[
    "graphicx.sty",
    "subcaption.sty",
    "example-image-a.pdf",
    "example-image-b.pdf",
  ]) {
    return;
  }
  let (log, xml) = latexml::util::test::convert_with(ROWS_IN_BOXES, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(row_owner_misses(&xml), Vec::<String>::new());
  if let Some(errors) = latexml::util::test::rng_error_count(&xml) {
    assert_eq!(errors, 0, "{xml}");
  }
  let html = super::svg_nested_picture::post_html(&xml);
  assert_eq!(row_tags(&html), ROW_TAGS, "{html}");
}

/// The figures in order: images, boxes, frame, unequal images, a box of sub-figures.
const ROW_TAGS: &[&str] = &[
  "div.ltx_block ltx_minipage ltx_panels_gallery width:100%",
  "div.ltx_flex_figure",
  "div.ltx_flex_cell ltx_flex_size_2",
  "img.ltx_graphics ltx_figure_panel min-width:110.4pt",
  "div.ltx_flex_cell ltx_flex_size_2",
  "img.ltx_graphics ltx_figure_panel min-width:110.4pt",
  "div.ltx_block ltx_minipage ltx_panels_gallery",
  "div.ltx_flex_figure",
  "div.ltx_block ltx_figure_panel ltx_minipage",
  "img.ltx_graphics min-width:110.4pt",
  "div.ltx_block ltx_figure_panel ltx_minipage",
  "img.ltx_graphics min-width:110.4pt",
  "span.ltx_text ltx_panels_gallery ltx_framed ltx_framed_rectangle",
  "img.ltx_graphics ltx_figure_panel",
  "img.ltx_graphics ltx_figure_panel",
  "div.ltx_block ltx_minipage",
  "img.ltx_graphics",
  "img.ltx_graphics",
  "div.ltx_flex_figure",
  "div.ltx_flex_cell ltx_flex_size_2",
  "div.ltx_block ltx_figure_panel ltx_minipage",
  "img.ltx_graphics",
  "div.ltx_flex_cell ltx_flex_size_2",
  "figure.ltx_figure ltx_figure_panel ltx_minipage ltx_panels_gallery",
  "div.ltx_flex_figure",
  "div.ltx_flex_cell ltx_flex_size_2",
  "figure.ltx_figure ltx_figure_panel margin-inline:7.8pt",
  "img.ltx_graphics min-width:66.2pt",
  "div.ltx_flex_cell ltx_flex_size_2",
  "figure.ltx_figure ltx_figure_panel margin-inline:7.8pt",
  "img.ltx_graphics min-width:66.2pt",
];
