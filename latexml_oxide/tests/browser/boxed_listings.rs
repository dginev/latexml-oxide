//! Batch ALGOPEN: under LaTeXML.css a listing in a box set in a line, whose lines are spans, has a row per line, as one
//! in the running text (2411.06018). Opt-in as the other browser guards (`browser_harness`).

const DOC: &str = r"\documentclass{article}
\usepackage{listings,lstlinebgrd,algpseudocode}
\usepackage[most]{tcolorbox}
\begin{document}
\begin{lstlisting}
one
two
\end{lstlisting}
\begin{tcolorbox}
\begin{lstlisting}[linebackgroundcolor={\ifnum\value{lstnumber}=2\color{green!20}\fi}]
one
  two

four
\end{lstlisting}
\begin{lstlisting}[breaklines=true]
one
two
\end{lstlisting}
\end{tcolorbox}
\fbox{\parbox{5cm}{\begin{algorithmic}[1]
\State one
\State two
\end{algorithmic}}}
\end{document}
";

#[test]
fn a_listing_in_a_box_has_a_row_per_line() {
  let measured =
    super::browser_harness::render_and_measure("ALGOPEN", DOC, "measure_listing_rows.js");
  let Some(stdout) = measured else { return };
  let page: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  assert_eq!(
    page["lines"],
    serde_json::json!([2, 4, 2, 2]),
    "lines per listing: {stdout}"
  );
  assert_eq!(page["rows"], page["lines"], "rows per listing: {stdout}");
  assert_eq!(page["spans"], 8, "the boxed lines are spans: {stdout}");
  assert_eq!(
    page["colour_short"], 0,
    "the coloured line spans its listing: {stdout}"
  );
  let tallest = page["tallest"].as_f64().expect("a line height");
  assert!(tallest < 1.9, "no blank row in a line: {stdout}");
}

const PARAGRAPHS: &str = r"\documentclass{article}
\usepackage{algpseudocode}
\newcommand\words{one two three four five six seven eight nine ten eleven twelve }
\begin{document}
\begin{center}
\begin{algorithmic}[1]
\textbf{Input:} \words\words\words\words\words\words\words\words\words\words
\hrule
Phase one
\State a
\end{algorithmic}
\end{center}
\end{document}
";

/// The text before an algorithm's first line is a paragraph and wraps (2012.07283, 2508.07067, 2405.06963).
#[test]
fn an_algorithms_paragraph_wraps() {
  let measured = super::browser_harness::render_and_measure(
    "ALGOPENparagraphs",
    PARAGRAPHS,
    "measure_listing_rows.js",
  );
  let Some(stdout) = measured else { return };
  let page: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  assert_eq!(page["lines"], serde_json::json!([4]), "lines: {stdout}");
  assert_eq!(
    page["paragraphs"],
    serde_json::json!([[true, 0], [false, 0], [false, 0]]),
    "the long text wraps; it, the rule and the text after it stay in the listing: {stdout}"
  );
}
