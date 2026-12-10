//! Red/green guards for batch LRDISPLAY: `\[` and `$$` open a display only outside restricted horizontal mode
//! (tex.web §1138, `mode>0`; latex.ltx:15708-15719 `\[` is `$$`). In an `l`/`c`/`r` cell, an `\mbox` or an `\hbox`
//! they are an empty formula and what follows stays text (OD #1284, KNOWN_PERL_ERRORS #1432). Astronomers' `\\`
//! then `\[[O iii] & …` rows lost the label and set the rest of the paper as math (2010.14737, astro-ph9910347,
//! 1510.01342, 2301.07697: 101 errors and a Fatal; 1608.00694). A binding environment with no `mode` has no mode of
//! its own in TeX: `\[` and `$$` there read the mode it was begun in (setspace's `{onehalfspace}`, 2004.04426). Repros
//! `tools/perfect_kernel/repros/paragraph-mode/lr_display_*.tex`.
use latexml::util::test::{assert_element, convert_with, markup_text, xml_element, xml_elements};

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
/// `\@badmath`, one Error as pdflatex's one `!`; "in q out" stays the `\text`'s text (whitespace collapsed: ours keeps
/// the space after the `\]` that latex.ltx:15730's `\ignorespaces` eats).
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
  let text = xml_element(&xml, "XMText", &["xml:id=\"p1.m1.1.1.3\""]).unwrap_or_default();
  assert_eq!(markup_text(&text), "in q out", "{xml}");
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
/// the start of an `l` cell is an empty formula, as TeX_Math.pool.ltxml:65 has it. pdflatex 0 `!`, "A x B", "x y".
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
/// stays (pdflatex: seven displays, 0 `!`). Issue #972's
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
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/block-model/display_rows_in_a_p_cell_972.tex"
    ),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(display_texes(&xml).len(), 14, "{xml}");
}

/// The text of the `<p>` with `id`, whitespace collapsed: a failed `\]` keeps the space after it (latex.ltx:15730's
/// `\ignorespaces` residual).
fn p_text(xml: &str, id: &str) -> String {
  markup_text(&xml_element(xml, "p", &[&format!("xml:id=\"{id}\"")]).unwrap_or_default())
}

/// 2004.04426 reduced: setspace's `{onehalfspace}` has no mode of its own in TeX, so its body is the paragraph and
/// both `\[` and the primitive `$$` open a display there (pdflatex 0 `!`, two displays; MAINDEC10c's `$$` an empty
/// formula, round 1's `\[` too).
#[test]
fn bracket_and_dollars_in_onehalfspace_are_displays() {
  let (log, xml) = convert_with(repro!("lr_display_in_onehalfspace.tex"), Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(display_texes(&xml), ["x_{1}=1", "y_{2}=2"], "{xml}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r#"<p xml:id="p1.1">The folding</p>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.2\""],
    r#"<p xml:id="p1.2">of proteins and</p>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.3\""],
    r#"<p xml:id="p1.3">of coils.</p>"#,
  );
}

/// A class binding's mode-less environment (mn2e's `{proof}`, mn2e_support_sty.rs): `\[` and `$$` open displays (with
/// mnras.cls, whose `{proof}` is a paragraph too, pdflatex 0 `!`, two displays; mn2e.cls is not in TL 2025).
#[test]
fn bracket_and_dollars_in_a_mn2e_proof_are_displays() {
  let (log, xml) = convert_with(repro!("lr_display_in_mn2e_proof.tex"), Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(display_texes(&xml), ["x=1", "y=2"], "{xml}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.2\""],
    r#"<p xml:id="p1.2">and</p>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.3\""],
    r#"<p xml:id="p1.3">more.</p>"#,
  );
}

/// The look-through is read in the frame that binds the mode: an `\mbox` in `{doublespace}` keeps its own restricted
/// horizontal mode, so its `\[` is an empty formula and its `\]` errs, while the paragraph's `\[` is a display
/// (pdflatex 1 `!`, one display).
#[test]
fn bracket_in_an_mbox_in_doublespace_is_an_empty_formula() {
  let (log, xml) = convert_with(
    repro!("lr_display_bracket_in_an_mbox_in_doublespace.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(
    log.contains("Error:unexpected:\\lx@end@display@math Attempt to end mode display_math"),
    "{log}"
  );
  assert_eq!(display_texes(&xml), ["d=e"], "{xml}");
  assert_eq!(p_text(&xml, "p1.1"), "Text a b c then", "{xml}");
  assert_element(
    &xml,
    "text",
    &["xml:id=\"p1.1.1\""],
    r#"<text xml:id="p1.1.1">a  b  c</text>"#,
  );
}

/// Binding environments whose TeX body is an `\hbox` (`{sideways}`, `{turn}`, `{rotate}`, `{Sbox}`, `{rotatebox}`,
/// `{measuredfigure}`) declare restricted horizontal mode, so they do not look through: each `\[` an empty formula,
/// each `\]` an Error (pdflatex 6 `!`, no display).
#[test]
fn bracket_in_lr_bodied_environments_is_an_empty_formula() {
  let (log, xml) = convert_with(
    repro!("lr_display_in_lr_bodied_environments.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (6, 0), "{log}");
  assert!(display_texes(&xml).is_empty(), "{xml}");
  for (id, n) in [
    ("p1.1.1.1", 1),
    ("p2.1.1.1", 2),
    ("p3.1.1.1", 3),
    ("p4.1", 4),
    ("p5.1.1.1", 5),
    ("p6.1", 6),
  ] {
    assert_eq!(p_text(&xml, id), format!("x a{n} y"), "{xml}");
  }
}

/// A begin hook's open group (`\AtBeginEnvironment{proof}{\begin{samepage}}`, 2001.02707's shape) puts the mode-less
/// environment's mode in its own frame below the hook's: the record of the enclosing mode goes there too, so `\[` and
/// `$$` are displays and the `\mbox`'s `\[` is not (pdflatex 1 `!`, two displays).
#[test]
fn bracket_in_a_modeless_environment_under_a_begin_hook() {
  let (log, xml) = convert_with(
    repro!("lr_display_in_a_modeless_environment_under_a_begin_hook.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_eq!(display_texes(&xml), ["b", "c"], "{xml}");
  assert_eq!(p_text(&xml, "p1.3"), "after d e f.", "{xml}");
}

/// Mode-less package environments whose TeX body is a paragraph keep their displays (`{landscape}`,
/// `{threeparttable}`, `{alltt}`, `{epigraphs}`; pdflatex 0 `!`, four displays; round 1 four Errors, none).
#[test]
fn bracket_in_modeless_package_environments_is_a_display() {
  let (log, xml) = convert_with(
    repro!("lr_display_in_a_modeless_binding_environment.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(display_texes(&xml), ["a=b", "c=d", "e=f", "g=h"], "{xml}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p2.2\""],
    r#"<p xml:id="p2.2">tail</p>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p6.1\""],
    r#"<p xml:id="p6.1">Last.</p>"#,
  );
}
