//! RESTATEOPT: two rc2 regressions where a binding read less than TeX does. thm-restate begins a stored theorem with
//! `\ifx\@nx#1\@nx\else[{#1}]\fi` (thm-restate.sty:153): the option braced, so a `]` inside it stays inside it, and
//! none when empty (KNOWN_PERL_ERRORS 1490; 2605.07031, 2605.09006, 2606.30405). collcell's `\futurelet` scan reads on
//! past the end of an `\input` file (collcell.sty:91-93, tex.web §362; 2606.22518). Repros under
//! `tools/perfect_kernel/repros/`.
use latexml::util::test::{assert_element, convert_with, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($dir:literal, $name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/",
      $dir,
      "/",
      $name
    ))
  };
}

/// The XML of `tex` under ar5iv, which must convert with no error and no warning.
fn convert_clean(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(!log.contains("Fatal:"), "{log}");
  xml
}

/// The run-in title of every theorem, whole, in document order.
fn theorem_titles(xml: &str) -> Vec<String> {
  xml_elements(xml, "title", &[r#"class="ltx_runin""#])
}

/// A `{restatable}` title: `Lemma <n>`, the note `(…)` if any, and the period, under `Thmlemma<id>`.
fn lemma_title(id: &str, number: &str, note: &str) -> String {
  let tag = if number.starts_with('<') {
    format!(r#"<text font="bold" xml:id="Thm{id}.1">Lemma </text>{number}"#)
  } else {
    format!(r#"<text font="bold" xml:id="Thm{id}.1">Lemma {number}</text>"#)
  };
  let (note, period) = if note.is_empty() {
    (String::new(), 2)
  } else {
    (
      format!(r#"<text font="bold" xml:id="Thm{id}.2"> </text>({note})"#),
      3,
    )
  };
  format!(
    r#"<title class="ltx_runin"><tag>{tag}</tag>{note}<text font="bold" xml:id="Thm{id}.{period}">.</text></title>"#
  )
}

fn cite(note: &str) -> String {
  format!(
    r#"<cite class="ltx_citemacro_cite">[<bibref bibrefs="k" separator="," yyseparator=","/>, {note}]</cite>"#
  )
}

/// `[{\cite[Theorem 13]{k}}]` on `{restatable}` and `{restatable*}`, `[]`, no option, `[Named \label{n}]`, and the
/// restatements `\lemA`, `\lemA*`, `\lemB`, `\lemC*`, `\lemD*`, `\lemE*`: every note as pdflatex prints it ("Lemma 1
/// ([1, Theorem 13]).", "Lemma 6 ([1, Lemma 2]).", "Lemma 2.", …), none for `[]`. Red (MAIN1399): 10 errors,
/// "Argument of \cite  has an extra }", the cited notes lost.
#[test]
fn restatable_option_keeps_its_braces() {
  let xml = convert_clean(repro!(
    "package-bindings",
    "restatable_option_keeps_its_braces.tex"
  ));
  let star_ref = r#"<ref font="bold" labelref="LABEL:restatable:lemB"/>"#;
  assert_eq!(theorem_titles(&xml), [
    lemma_title("lemma1", "1", &cite("Theorem 13")),
    lemma_title("lemmax1", star_ref, &cite("Lemma 2")),
    lemma_title("lemma2", "2", ""),
    lemma_title("lemma3", "3", ""),
    lemma_title("lemma4", "4", "Named "),
    lemma_title("lemma5", "5", &cite("Theorem 13")),
    lemma_title("lemmax2", "5", &cite("Theorem 13")),
    lemma_title("lemma6", "6", &cite("Lemma 2")),
    lemma_title("lemmax3", "2", ""),
    lemma_title("lemmax4", "3", ""),
    lemma_title("lemmax5", "4", "Named "),
  ]);
}

/// The option reaches every kind of theorem as thm-restate passes it: `[]` on a kernel `\newtheorem` (no note), a `]`
/// in `[{see [x]}]` on a thmtools `\declaretheorem` theorem, and the `restate=` key's other keys under cleveref
/// (pdflatex "Plain 1 Empty plain." / "Theorem 1 (see [x]) Declared." / "Theorem 2 (Keyed) Keyed.", restated alike).
/// Red (MAIN1399): the note "(see [x)".
#[test]
fn restatable_option_theorem_kinds() {
  let xml = convert_clean(repro!(
    "package-bindings",
    "restatable_option_theorem_kinds.tex"
  ));
  let title = |id: &str, head: &str, note: &str| {
    let note = if note.is_empty() {
      String::new()
    } else {
      format!(r#"<text font="bold" xml:id="Thm{id}.2"> ({note})</text>"#)
    };
    format!(
      r#"<title class="ltx_runin"><tag><text font="bold" xml:id="Thm{id}.1">{head}</text></tag>{note}</title>"#
    )
  };
  assert_eq!(theorem_titles(&xml), [
    title("plainthm1", "Plain 1", ""),
    title("theorem1", "Theorem 1", "see [x]"),
    title("theorem2", "Theorem 2", "Keyed"),
    title("plainthmx1", "Plain 1", ""),
    title("theoremx1", "Theorem 1", "see [x]"),
    title("theoremx2", "Theorem 2", "Keyed"),
  ]);
}

/// A collcell column's last cell cut by the end of an `\input` file goes on in the file that input it: the cut
/// file closed by `\\`, by the next `& 4 \\` mid-row, and by `\end{tabular}` (pdflatex "A [1] [2] / B [3] [4]" three
/// times). Red (MAIN1399): 3 × Error:expected:\endcollectcell, the cut cells lost.
#[test]
fn collcell_cell_cut_by_the_end_of_an_input_file() {
  let xml = convert_clean(repro!(
    "alignment",
    "collcell_cell_cut_by_the_end_of_an_input_file.tex"
  ));
  let cells: Vec<String> = xml_elements(&xml, "td", &[])
    .iter()
    .map(|td| td[td.find('>').unwrap() + 1..td.rfind('<').unwrap()].to_string())
    .collect();
  assert_eq!(cells, ["A", "[1]", "[2]", "B", "[3]", "[4]"].repeat(3));
  assert_element(
    &xml,
    "tabular",
    &[r#"xml:id="p1.1""#],
    r#"<tabular class="ltx_guessed_headers" vattach="middle" xml:id="p1.1">
      <tbody>
        <tr xml:id="p1.1.1">
          <td align="left" thead="row" xml:id="p1.1.1.1">A</td>
          <td align="right" xml:id="p1.1.1.2">[1]</td>
          <td align="right" xml:id="p1.1.1.3">[2]</td>
        </tr>
        <tr xml:id="p1.1.2">
          <td align="left" thead="row" xml:id="p1.1.2.1">B</td>
          <td align="right" xml:id="p1.1.2.2">[3]</td>
          <td align="right" xml:id="p1.1.2.3">[4]</td>
        </tr>
      </tbody>
    </tabular>"#,
  );
}
