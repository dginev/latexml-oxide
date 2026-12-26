//! Guards for batch FIGSWITCH (FIGURE_MODEL.md §7 row 5): what the stylesheets read of a float in the HTML. The numbers
//! in the XML are the `% row:` lines of `captions-floats/{a_row_states_its_fill_beside_an_unsized_one,
//! a_scaled_box_with_spaces_folds,a_sub_float_of_words_states_its_declared_width}.tex`; the page is
//! `cluster_cli::browser_render_figures`.
use super::perfect_kernel_batchphantom::html_of;

/// The attribute `name` of each start tag of `html` that begins with `tag`; "" for a tag without it.
fn attributes<'a>(html: &'a str, tag: &str, name: &str) -> Vec<&'a str> {
  html
    .match_indices(tag)
    .map(|(at, _)| {
      let tag = &html[at..at + html[at..].find('>').expect("an open tag")];
      tag
        .split_once(&format!(" {name}=\""))
        .and_then(|(_, value)| value.split_once('"'))
        .map_or("", |(value, _)| value)
    })
    .collect()
}

/// 1408.4134 Fig. 1: a drawing of a float has the class ar5iv.css scales it by where no line of the float is known (none
/// had it on MAIN1614); not a mark in a caption, beside words, in a cell, in a formula, or outside a float.
#[test]
fn a_float_drawing_has_its_class_whatever_its_line() {
  let html = html_of(
    r"\documentclass[11pt]{amsart}
\newcommand\D{\begin{picture}(400,40)\put(0,0){\line(1,0){400}}\end{picture}}
\newcommand\M{\begin{picture}(9,9)\put(0,0){\line(1,0){9}}\end{picture}}
\begin{document}
\begin{figure}\D\caption{A}\end{figure}
\begin{figure}\centering\D\caption{Its \M\ mark}\end{figure}
\begin{figure}\begin{center}\fbox{\D}\end{center}\caption{C}\end{figure}
\begin{figure}Words \M\ here.\par\begin{tabular}{c}\M\end{tabular}\caption{D}\end{figure}
\begin{figure}$x\M$ \begin{minipage}{.5\linewidth}\D\end{minipage}\caption{E}\end{figure}
Words \M\ here.

\M
\end{document}
",
  );
  assert_eq!(attributes(&html, "<svg", "class"), [
    "ltx_picture",
    "ltx_picture ltx_centering",
    "",
    "ltx_picture",
    "",
    "",
    "",
    "ltx_picture",
    "",
    ""
  ]);
}

/// 2208.14345, 2208.08706: a 48px licence badge alone in its row, its float without a line, states its width, which
/// ar5iv.css reads as its share of the narrowest print column; one as wide as that column, or one that states its share,
/// does not (no cell of one image did on MAIN1614).
#[test]
fn a_small_image_alone_in_its_row_states_its_width() {
  let html = html_of(
    r"\documentclass{article}
\usepackage{graphicx}
\usepackage[a5paper]{geometry}
\begin{document}
\begin{figure}[b]{\footnotesize {\includegraphics[height=0.45cm]{example-image-a.png}} \vskip -.45cm
\hskip 1.4cm A licence in some words.}\end{figure}
\begin{figure}\includegraphics[width=9cm]{example-image-a.png}\par Words under it.\caption{B}\end{figure}
\begin{figure}\includegraphics[width=.2\linewidth]{example-image-a.png}\par Words under it.\caption{C}\end{figure}
\end{document}
",
  );
  assert_eq!(attributes(&html, "<div class=\"ltx_flex_cell", "style"), [
    "--ltx-panel-weight:23;",
    "",
    "",
    "",
    "--ltx-panel-width:0.2;",
    ""
  ]);
}
