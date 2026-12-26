//! Batch ALGSTEPS, the *rendered* half: a long step of an algorithm wraps under LaTeXML.css at any width of the window,
//! under its own start, its number beside its first row. Opt-in as the other browser guards (`browser_harness`), in
//! Chrome and, with LATEXML_FIREFOX, in Firefox; the XML is guarded by `listings-algorithms/a_step_*`.

/// Steps nested twice, a flushed remark, a box as wide as the text (2012.03618, 2212.04612, 1606.01289).
const ALGPSEUDOCODE: &str = r"\documentclass{article}
\usepackage{algorithm,algpseudocode}
\begin{document}
\begin{algorithm}\caption{Steps}\begin{algorithmic}[1]
\Require a long requirement that a narrow window cannot hold in a single row of its text
\For{every element of the collection that has not been visited}
\State a nested step whose words take more room than a telephone has beside its number
\If{the element is new}
\State a deeper step whose words take more room than a telephone has \Comment{and a remark}
\EndIf
\State \parbox[t]{.95\linewidth}{a box as wide as the text, which holds a sentence of some length, set in rows}
\EndFor
\end{algorithmic}\end{algorithm}
\end{document}
";

/// algorithm2e's numbers and bars (2103.04546, 2106.10254).
const ALGORITHM2E: &str = r"\documentclass{article}
\usepackage[ruled,vlined,linesnumbered]{algorithm2e}
\begin{document}
\begin{algorithm}\caption{Steps}
\KwIn{a long input that a narrow window cannot hold in a single row of its text}
\For{every element of the collection}{
a nested step whose words take more room than a telephone has beside its number\;
\If{the element is new}{
a deeper step whose words take more room than a telephone has beside its number\;
}
}
\end{algorithm}
\end{document}
";

/// The numbers' margin, 2em, in px.
const MARGIN: f64 = 32.0;

fn assert_steps_wrap(doc: &str, steps: usize, wrapped_on_a_phone: usize) {
  let measured =
    super::browser_harness::render_and_measure("ALGSTEPS", doc, "measure_algorithm_steps.js");
  let Some(stdout) = measured else { return };
  let engines: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse the measures");
  for (engine, windows) in engines.as_object().expect("an object") {
    for (window, lines) in windows.as_object().expect("windows") {
      let lines = lines.as_array().expect("steps");
      assert_eq!(lines.len(), steps, "{engine} {window}: {stdout}");
      let px = |line: &serde_json::Value, key: &str| line[key].as_f64();
      for line in lines {
        let place = format!("{engine} {window}: {line}");
        let start = px(line, "start").expect("a start");
        assert!(
          px(line, "end") <= px(line, "width").map(|w| w + 1.0),
          "{place}"
        );
        let number = line["number"].as_array();
        let number = number.map(|edges| (edges[0].as_f64(), edges[1].as_f64()));
        assert!(
          number.is_none_or(|(left, right)| left >= Some(0.0) && right <= Some(start)),
          "{place}"
        );
        // a label wider than the numbers' margin (`Require:`) pushes its first row on, as in TeX
        let pushed = number.is_some_and(|(_, right)| right > Some(MARGIN));
        let hang = if pushed { MARGIN } else { start };
        assert!(
          px(line, "later").is_none_or(|later| later >= hang - 4.0),
          "{place}"
        );
        assert_eq!(line["beside"], true, "{place}");
        let bars = line["bars"].as_array().expect("bars").iter();
        assert!(
          bars
            .filter_map(serde_json::Value::as_f64)
            .all(|less| less <= 1.0),
          "{place}"
        );
      }
      if window == "390" {
        let wrapped = lines.iter().filter(|line| !line["later"].is_null()).count();
        assert!(
          wrapped >= wrapped_on_a_phone,
          "{engine}: {wrapped} wrapped: {stdout}"
        );
      }
    }
  }
}

#[test]
fn a_long_step_goes_on_under_its_start() { assert_steps_wrap(ALGPSEUDOCODE, 8, 4); }

#[test]
fn a_long_step_goes_on_beside_its_bars() { assert_steps_wrap(ALGORITHM2E, 5, 3); }
