//! Guards for LTERRAA: A&A's (aa.cls) long tables are set in one column and the class is two-column, AASTeX 5.x's
//! `preprint2` is two-column with a one-column appendix, as the classes set `\if@twocolumn`, which longtable's column
//! check reads (OD #1197).

use latexml::util::test::{error_count, warning_count};

use super::perfect_kernel_batchz4::run;

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// Each `<p>` element's text, whole, in document order.
fn paragraphs(xml: &str) -> Vec<String> {
  xml
    .match_indices("<p ")
    .map(|(start, _)| {
      let open = start + xml[start..].find('>').expect("p open tag") + 1;
      let close = open + xml[open..].find("</p>").expect("closed p");
      xml[open..close].to_string()
    })
    .collect()
}

/// Each `<td>` element's text, whole, in document order.
fn cells(xml: &str) -> Vec<String> {
  xml
    .match_indices("<td ")
    .map(|(start, _)| {
      let open = start + xml[start..].find('>').expect("td open tag") + 1;
      let close = open + xml[open..].find("</td>").expect("closed td");
      xml[open..close].to_string()
    })
    .collect()
}

/// Each table's `(xml:id, caption)`, the caption's text without its tag, in document order.
fn tables(xml: &str) -> Vec<(String, String)> {
  xml
    .match_indices("<table ")
    .map(|(start, _)| {
      let body = &xml[start..start + xml[start..].find("</table>").expect("closed table")];
      let id = body
        .split("xml:id=\"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .unwrap_or_default();
      let caption = body
        .split("<caption>")
        .nth(1)
        .and_then(|s| s.split("</caption>").next())
        .map(|s| s.rsplit("</tag>").next().unwrap_or(s))
        .unwrap_or_default();
      (id.to_string(), caption.to_string())
    })
    .collect()
}

fn longtable_messages(log: &str) -> usize {
  log
    .lines()
    .filter(|line| line.contains("longtable not in 1-column mode"))
    .count()
}

/// aa.cls is two-column, and sets each long table in one column, `\onecolumn#2\twocolumn`, whatever the version: v7's
/// `\longtab{N}{…}`, `\longtabL{N}{…}` in place, `\onllongtab{N}{…}`, `\onllongtabL{N}{…}` at the document's end (v7.0
/// :958-965, 1402.5526's copy); v8.1's `{longtab}` environment and `\onllongtab{…}` (1403.1122's :1372-1414); v9.1's
/// `\longtab[…]{…}` (2509.20613's :1280-1299). pdflatex with v7.0's copy: 0 errors, the flag "two" outside the tables
/// and "one" in them, each table numbered as before. v8.1's and v9.1's rows rest on the class source too: under TL ≥
/// 2020 pdflatex sets v8.x's deferred tables at `\end{thebibliography}` and drops v9.0-v9.1's (their `\enddocument`
/// runs the legacy `\@enddocumenthook`); the binding keeps them, content first. After v5-v7's in-place table a
/// `onecolumn` document is two-column, so a raw longtable then errs (pdflatex 1 error, "After: two."; ours too, an
/// Info before LTCHECKFREE). Red (base 43afa9d7560): "Before: one." and the cells "one" everywhere, the binding left
/// the class's flag false; with the copy the cells read "two", 4 Infos.
#[test]
fn aa_long_tables_set_in_one_column() {
  let (log, xml) = run(repro!(
    "class-bindings/aa_long_tables_set_in_one_column.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(longtable_messages(&log), 0, "{log}");
  assert_eq!(
    paragraphs(&xml),
    [
      "Before: two.",
      "After longtab: two.",
      "After longtabL: two.",
      "End: two."
    ],
    "{xml}"
  );
  assert_eq!(
    cells(&xml),
    ["a", "one", "b", "one", "c", "one", "d", "one"],
    "{xml}"
  );
  assert_eq!(
    tables(&xml),
    [
      ("S0.T1".into(), "First.".into()),
      ("S0.T2".into(), "Second.".into()),
      ("S0.T3".into(), "Third.".into()),
      ("S0.T4".into(), "Fourth.".into())
    ],
    "{xml}"
  );
  // v8.1's and v9.1's forms, and a body table numbered after the deferred one
  let (log, xml) = run(
    r"\documentclass{aa}
\usepackage{longtable}
\makeatletter\newcommand\colflag{\if@twocolumn two\else one\fi}\makeatother
\begin{document}
Before: \colflag.

\begin{longtab}
\begin{longtable}{cc}
a & \colflag \\
\end{longtable}
\end{longtab}

\onllongtab{\begin{longtable}{cc}
\caption{Online.}\\
b & \colflag \\
\end{longtable}}

\begin{table}\caption{Body.}c\end{table}

\longtab[1]{\begin{longtable}{cc}
d & \colflag \\
\end{longtable}}

After: \colflag.
\end{document}
",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(longtable_messages(&log), 0, "{log}");
  assert_eq!(
    paragraphs(&xml),
    ["Before: two.", "c", "After: two."],
    "{xml}"
  );
  assert_eq!(cells(&xml), ["a", "one", "d", "one", "b", "one"], "{xml}");
  // (the deferred table keeps the number reserved where it is called, v8.1's `\onlfloat`, :1375-1388)
  assert_eq!(
    tables(&xml),
    [
      ("S0.T1".into(), String::new()),
      ("S0.T3".into(), "Body.".into()),
      ("S0.T4".into(), String::new()),
      ("S0.T2".into(), "Online.".into())
    ],
    "{xml}"
  );
  // a `onecolumn` document is two-column after v5-v7's in-place long table
  let (log, xml) = run(
    r"\documentclass[onecolumn]{aa}
\usepackage{longtable}
\makeatletter\newcommand\colflag{\if@twocolumn two\else one\fi}\makeatother
\begin{document}
Before: \colflag.

\longtab{1}{\begin{longtable}{cc}
a & \colflag \\
\end{longtable}}

After: \colflag.

\begin{longtable}{cc}
b & \colflag \\
\end{longtable}
\end{document}
",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_eq!(longtable_messages(&log), 1, "{log}");
  assert_eq!(paragraphs(&xml), ["Before: one.", "After: two."], "{xml}");
  assert_eq!(cells(&xml), ["a", "one", "b", "two"], "{xml}");
}

/// The tables aa.cls defers, v8.1's `{longtab}` (to the references) and v9.1's `\longtab[…]{…}`/`\longtab{…}`, are
/// set in place here and put back the columns they found: the flag and the panel page (`\lx@aa@deferred@begin`). A
/// `onecolumn` or `referee` document stays one-column after them (pdflatex with 2509.20613's v9.1 and 1403.1122's
/// v8.1, after `\maketitle`, no bibliography: 0 errors, "After: one."), and a figure's
/// three panels after one stay in a row of three. Red (LTERRAA r1 6cb6d604d46): "After: two.", 1 longtable Info, the
/// raw table's cell "two"; one panel per row. Review REV_LTERRAA B1.
#[test]
fn aa_deferred_long_tables_restore_the_columns() {
  let tex = repro!("class-bindings/aa_deferred_long_tables_restore_the_columns.tex");
  let table = "\\longtab[1]{\\begin{longtable}{cc}\n\\caption{First.}\\\\\na & \\colflag \\\\\n\\end{longtable}}\n";
  let environment = "\\begin{longtab}\n\\begin{longtable}{cc}\n\\caption{First.}\\\\\na & \\colflag \\\\\n\
    \\end{longtable}\n\\end{longtab}\n";
  for option in ["onecolumn", "referee"] {
    for form in [
      table.to_string(),
      table.replace("\\longtab[1]{", "\\longtab{"),
      environment.to_string(),
    ] {
      let row = tex
        .replace("[onecolumn]", &format!("[{option}]"))
        .replace(table, &form);
      let (log, xml) = run(&row);
      assert_eq!(
        (error_count(&log), warning_count(&log)),
        (0, 0),
        "{option} {form}: {log}"
      );
      assert_eq!(longtable_messages(&log), 0, "{option} {form}: {log}");
      assert_eq!(
        paragraphs(&xml),
        ["Before: one.", "After: one."],
        "{option} {form}: {xml}"
      );
      assert_eq!(
        cells(&xml),
        ["a", "one", "b", "one"],
        "{option} {form}: {xml}"
      );
      assert_eq!(
        tables(&xml),
        [
          ("S0.T1".into(), "First.".into()),
          ("S0.T2".into(), String::new())
        ],
        "{xml}"
      );
    }
  }
  // a figure's panels after the table are set against the page the document has, one column 523pt wide
  let (log, xml) = run(
    r"\documentclass[onecolumn]{aa}
\usepackage{longtable,graphicx,subcaption}
\begin{document}
Text.

\longtab{\begin{longtable}{cc}
a & b \\
\end{longtable}}

\begin{figure}\centering
\begin{subfigure}{150pt}\rule{140pt}{1cm}\caption{a}\end{subfigure}
\begin{subfigure}{150pt}\rule{140pt}{1cm}\caption{b}\end{subfigure}
\begin{subfigure}{150pt}\rule{140pt}{1cm}\caption{c}\end{subfigure}
\caption{Panels.}\end{figure}
\end{document}
",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let figure = xml
    .find("<figure ")
    .map(|at| &xml[at..at + xml[at..].find('>').unwrap() + 1]);
  assert_eq!(
    figure,
    Some(r#"<figure class="ltx_panels_gallery" inlist="lof" panelcols="3" xml:id="S0.F1">"#),
    "{xml}"
  );
}

/// A paper's aa.cls of v9 or later (its `\fileversion`) reads `\longtab{1}{…}` as v9.1 does (2509.20613's :1280-1299):
/// the `1` is the deferred table's body, reserving a number, and the `{…}` after it a group set in place, in two
/// columns: pdflatex with the v9.1 copy (and with the repro's cut) 2 errors, longtable's message on both tables, the
/// group's table "Table 2". Without a copy the number is v5-v7's and the table is set in one column (above). Red
/// (LTERRAA r1 6cb6d604d46): the group's cell "one", 1 Info, "Table 1". Review REV_LTERRAA S2.
#[test]
fn aa_v9_copy_reads_a_number_as_the_body() {
  let (log, xml) = run(repro!(
    "class-bindings/aa_v9_copy_reads_a_number_as_the_body.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert_eq!(longtable_messages(&log), 2, "{log}");
  assert_eq!(paragraphs(&xml), ["Before: two.", "After: two."], "{xml}");
  assert_eq!(cells(&xml), ["a", "two", "b", "two"], "{xml}");
  assert_eq!(
    tables(&xml),
    [
      ("S0.T2".into(), "First.".into()),
      ("S0.T3".into(), String::new())
    ],
    "{xml}"
  );
}

/// AASTeX 5.x's `preprint2` (and `aas2pp4`) sets `\@twocolumntrue` (aastex.cls 5.2:104, :2024-2028; 0908.0069's
/// copy), and its `\appendix` is one-column (:1096-1098): pdflatex errs on the body's longtable only, "Flag: two.",
/// "App: one."; `preprint` is one-column. Red (base 43afa9d7560): "Flag: one.", no longtable message.
#[test]
fn aastex5_preprint2_is_two_column() {
  let tex = repro!("class-bindings/aastex5_preprint2_is_two_column.tex");
  for (options, flag, messages) in [
    ("preprint2", "two", 1),
    ("aas2pp4", "two", 1),
    ("preprint2,manuscript", "two", 1),
    ("preprint", "one", 0),
  ] {
    let (log, xml) = run(&tex.replace("[preprint2]", &format!("[{options}]")));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (messages, 0),
      "{options}: {log}"
    );
    assert_eq!(longtable_messages(&log), messages, "{options}: {log}");
    assert_eq!(
      paragraphs(&xml)
        .into_iter()
        .filter(|p| p.contains(':'))
        .collect::<Vec<_>>(),
      [format!("Flag: {flag}."), "App: one.".to_string()],
      "{options}: {xml}"
    );
    assert_eq!(cells(&xml), ["a", flag, "b", "one"], "{options}: {xml}");
  }
}
