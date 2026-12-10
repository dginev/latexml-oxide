//! Red/green guards for batch LRDISPLAY: `\[` and `$$` open a display only outside restricted horizontal mode
//! (tex.web §1138, `mode>0`; latex.ltx:15708-15719 `\[` is `$$`). In an `l`/`c`/`r` cell, an `\mbox` or an `\hbox`
//! they are an empty formula and what follows stays text (OD #1284, KNOWN_PERL_ERRORS #1432). Astronomers' `\\`
//! then `\[[O iii] & …` rows lost the label and set the rest of the paper as math (2010.14737, astro-ph9910347,
//! 1510.01342, 2301.07697: 101 errors and a Fatal; 1608.00694). Repros
//! `tools/perfect_kernel/repros/paragraph-mode/lr_display_*.tex`.
use latexml::util::test::{assert_element, convert_with, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/paragraph-mode/",
      $path
    ))
  };
}

/// The `tex` of every display formula, in document order.
fn display_texes(xml: &str) -> Vec<String> {
  xml_elements(xml, "Math", &["mode=\"display\""])
    .iter()
    .filter_map(|m| m.split("tex=\"").nth(1).and_then(|t| t.split('"').next()))
    .map(str::to_string)
    .collect()
}

/// The idiom: `\[[O iii]` starting an `l` cell and `\[[N ii]` in an `\mbox` are empty formulas, the labels text; the
/// paragraph's `\[ a = b \]` stays a display. pdflatex 0 `!`, "Species Flux [O iii] 2 [C ii] 3 Box A [N ii] B done.
/// After the table x+y and a=b Last words."
#[test]
fn bracket_row_label_in_a_cell_is_text() {
  let (log, xml) = convert_with(repro!("lr_display_row_label_in_a_cell.tex"), Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "tabular",
    &["xml:id=\"p2.1\""],
    r#"<tabular class="ltx_guessed_headers" vattach="middle" xml:id="p2.1">
      <thead>
        <tr xml:id="p2.1.1">
          <td align="left" thead="column row" xml:id="p2.1.1.1">Species</td>
          <td align="center" thead="column" xml:id="p2.1.1.2">Flux</td>
        </tr>
      </thead>
      <tbody>
        <tr xml:id="p2.1.2">
          <td align="left" thead="row" xml:id="p2.1.2.1">[O iii]</td>
          <td align="center" xml:id="p2.1.2.2">2</td>
        </tr>
        <tr xml:id="p2.1.3">
          <td align="left" thead="row" xml:id="p2.1.3.1">[C ii]</td>
          <td align="center" xml:id="p2.1.3.2">3</td>
        </tr>
      </tbody>
    </tabular>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p3.1\""],
    r#"<p xml:id="p3.1">Box <text xml:id="p3.1.1">A [N ii] B</text> done.</p>"#,
  );
  assert_eq!(display_texes(&xml), ["a=b"], "{xml}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p4.2\""],
    r#"<p xml:id="p4.2">Last words.</p>"#,
  );
}

/// The kernel `\[` in an `\hbox`, with no `\]`: an empty formula, then " z D" as text; TeX's box holds C, glue,
/// `\mathon\mathoff`, glue, z, glue, D (the space after the control symbol `\[` is kept). pdflatex 0 `!`.
#[test]
fn bracket_in_an_hbox_is_an_empty_formula() {
  let (log, xml) = convert_with(repro!("lr_display_bracket_in_an_hbox.tex"), Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r#"<p xml:id="p1.1">Before <text xml:id="p1.1.1">C  z D</text> after.</p>"#,
  );
  assert!(!xml.contains("<Math"), "{xml}");
}

/// `\[ q \]` in amstext's `\text` within math: the `\[` an empty formula, the `\]` outside math latex.ltx's
/// `\@badmath`, one Error as pdflatex's one `!`; "in q out" stays the `\text`'s text.
#[test]
fn bracket_pair_in_text_in_math_errs_once() {
  let (log, xml) = convert_with(
    repro!("lr_display_bracket_in_text_in_math.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(
    log.contains("Error:unexpected:\\lx@end@display@math Attempt to end mode display_math"),
    "{log}"
  );
  assert_element(
    &xml,
    "XMText",
    &["xml:id=\"p1.m1.1.1.3\""],
    r#"<XMText xml:id="p1.m1.1.1.3">in  q  out</XMText>"#,
  );
  assert!(display_texes(&xml).is_empty(), "{xml}");
}

/// 2010.14737's table reduced (aastex62, `{deluxetable*}`, `\startdata`): every row label in the first column as
/// text, the paper after it kept. pdflatex 0 `!` with the paper's own aastex62.cls.
#[test]
fn deluxetable_row_label_is_text() {
  let (log, xml) = convert_with(
    repro!("lr_display_deluxetable_row_label.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "tbody",
    &[],
    r#"<tbody>
      <tr xml:id="S0.T1.2.2">
        <td align="center" border="t" xml:id="S0.T1.2.2.1">[O <text font="smallcaps" xml:id="S0.T1.2.2.1.1">i</text>]</td>
        <td align="center" border="t" xml:id="S0.T1.2.2.2">63.18</td>
        <td align="center" border="t" xml:id="S0.T1.2.2.3">1.06</td>
      </tr>
      <tr xml:id="S0.T1.2.3">
        <td align="center" xml:id="S0.T1.2.3.1">[O <text font="smallcaps" xml:id="S0.T1.2.3.1.1">iii</text>]</td>
        <td align="center" xml:id="S0.T1.2.3.2">88.36</td>
        <td align="center" xml:id="S0.T1.2.3.3">1.85</td>
      </tr>
      <tr xml:id="S0.T1.2.4">
        <td align="center" border="b" xml:id="S0.T1.2.4.1">[C <text font="smallcaps" xml:id="S0.T1.2.4.1.1">ii</text>]</td>
        <td align="center" border="b" xml:id="S0.T1.2.4.2">157.74</td>
        <td align="center" border="b" xml:id="S0.T1.2.4.3">2.03</td>
      </tr>
    </tbody>"#,
  );
  assert!(display_texes(&xml).is_empty(), "{xml}");
  assert!(xml.contains("After the table "), "{xml}");
}

/// No-regression guard (the brief's cases b and g; green before LRDISPLAY): the primitive `$$` in an `\mbox` and at
/// the start of an `l` cell is an empty formula, as TeX_Math.pool.ltxml:63 has it. pdflatex 0 `!`, "A x B", "x y".
#[test]
fn dollars_in_restricted_horizontal_mode_are_empty_formulas() {
  let (log, xml) = convert_with(repro!("lr_display_dollars_in_an_mbox.tex"), Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r#"<p xml:id="p1.1">Before <text xml:id="p1.1.1">A x B</text> after.</p>"#,
  );
  let (log, xml) = convert_with(
    repro!("lr_display_dollars_at_cell_start.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "td",
    &["xml:id=\"p1.1.1.1\""],
    r#"<td align="left" xml:id="p1.1.1.1">x y</td>"#,
  );
  assert!(!xml.contains("<Math"), "{xml}");
}

/// No-regression guard (the brief's case d; green before LRDISPLAY): where TeX is in a vertical mode when the `\[`
/// comes — a paragraph, a `p{}` cell, `\parbox`, `minipage`, a footnote, `\vbox`, `\fbox{\parbox…}` — the display
/// stays (pdflatex: seven displays, 0 `!`). A `\caption` keeps its display too (and its toc copy's); pdflatex's
/// `\@makecaption` sets a short caption in an `\sbox` first, where the `\]` errs once. Issue #972's
/// `display_rows_in_a_p_cell_972.tex` (amsmath's displays in tabular and longtable `p{}` cells, a `\parbox`, a
/// footnote, a minipage in an `\mbox`) keeps its 14.
#[test]
fn displays_outside_restricted_horizontal_mode_stay() {
  let (log, xml) = convert_with(
    repro!("lr_display_controls_stay_displays.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    display_texes(&xml),
    ["a=b", "c=d", "e=f", "g=h", "k=l", "m=n", "o=p"],
    "{xml}"
  );
  let (log, xml) = convert_with(repro!("lr_display_in_a_caption.tex"), Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(display_texes(&xml), ["i=j", "i=j"], "{xml}");
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/block-model/display_rows_in_a_p_cell_972.tex"
    ),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(display_texes(&xml).len(), 14, "{xml}");
}
