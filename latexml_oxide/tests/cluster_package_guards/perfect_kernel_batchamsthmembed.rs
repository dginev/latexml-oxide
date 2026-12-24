//! Red/green guards for batch AMSTHMEMBED: `\[` carries the `$$` latex.ltx:15716 keeps for amsthm's patch (OD
//! #1276, legacy-TL). Class copies that inline amsthm 2.20 (icmart, emsprocart, irmaems, icm2010, ws-rv975x65: 276
//! papers; math0512035, 1209.0223, 1206.1523, math0612455) patch `\[` by `\expandafter\@tempa\[\@nil` with
//! `\def\@tempa#1$#2#3\@nil` (icmart.cls:1330-1333); without a `$` the read ran to the `\par` of their `{proof}`.
//! TL 2025 pdflatex errs on the idiom too (its `\[` is robust); the oracle is pdflatex with LaTeX 2004's `\[`
//! restored. Code that edits `\[` before its `$$` (a patch, `\@gobble`) runs first and the `$$` opens the display.
//! Repros `tools/perfect_kernel/repros/class-bindings/amsthm_inlined/`.
use latexml::util::test::{
  assert_element, convert_files_with, convert_with, xml_element, xml_elements,
};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::text,
};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/class-bindings/amsthm_inlined/",
      $path
    ))
  };
}

const CLASS: &str = repro!("amsthminline.cls");

/// The idiom alone: the patch reads `\[` up to its `$$` and nothing after it. Legacy-TL oracle: "Text before. a=b
/// Text after QED. Second paragraph kept.", 0 `!`.
#[test]
fn amsthm_patch_reads_the_display_dollars() {
  let (log, xml) = convert_with(
    repro!("amsthm_patch_reads_the_display_dollars.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1">
    <p xml:id="p1.1">Text before.</p>
    <equation xml:id="S0.Ex1">
      <Math mode="display" tex="a=b" text="a = b" xml:id="S0.Ex1.m1">
        <XMath xml:id="S0.Ex1.m1.1">
          <XMApp xml:id="S0.Ex1.m1.1.1">
            <XMTok meaning="equals" role="RELOP">=</XMTok>
            <XMTok font="italic" role="UNKNOWN">a</XMTok>
            <XMTok font="italic" role="UNKNOWN">b</XMTok>
          </XMApp>
        </XMath>
      </Math>
    </equation>
    <p xml:id="p1.2">Text after QED.</p>
  </para>"#,
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p2\""],
    r#"<para xml:id="p2"><p xml:id="p2.1">Second paragraph kept.</p></para>"#,
  );
}

/// What the patch puts after the `$$` runs inside the display, local to its group: the display shows `\@currenvir`
/// as "displaymath", the text after it the enclosing "center". Legacy-TL oracle: "A displaymath B center.", 0 `!`.
#[test]
fn amsthm_patch_runs_inside_the_display() {
  let (log, xml) = convert_with(
    repro!("amsthm_patch_runs_inside_the_display.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let display = xml_element(&xml, "equation", &["xml:id=\"S0.Ex1\""]).expect("the display");
  assert_eq!(text(&display).trim(), "displaymath", "{xml}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.2\""],
    r#"<p align="center" xml:id="p1.2">B center.</p>"#,
  );
}

/// The class copy's own block: `\qedsymbol` and `{proof}` are defined after the patch; the copy's `[1][\proofname]`
/// proof loads the amsthm binding first, whose proof it keeps (batch AMSTHMMARKUP, content.rs `route_inlined_bindings`;
/// it was a trivlist item tagged "Proof."), as Perl's OmniBus route makes it (perl: an amsthm proof) and as pdflatex
/// prints it. Legacy-TL oracle: "First a=b after. Proof. Clear: c=d done. QED Last paragraph.", 0 `!`; the end mark is
/// the binding's `\qedsymbol`, which the copy's `\providecommand` leaves. With amsmath loaded after the class,
/// amsmath's `\[` replaces the patched one (oracle "First a=b after. Proof. Clear. QED", 0 `!`).
#[test]
fn class_copy_inlining_amsthm_defines_proof() {
  let (log, xml) = convert_files_with(
    repro!("class_copy_inlining_amsthm.tex"),
    &[("amsthminline.cls", CLASS)],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "proof",
    &["xml:id=\"id1\""],
    r#"<proof xml:id="id1">
    <title class="ltx_runin" font="italic">Proof.</title>
    <para xml:id="p2">
      <p xml:id="p2.1"><text xml:id="p2.1.1">Clear:</text></p>
      <equation xml:id="S0.Ex2">
        <Math mode="display" tex="c=d" text="c = d" xml:id="S0.Ex2.m1">
          <XMath xml:id="S0.Ex2.m1.1">
            <XMApp xml:id="S0.Ex2.m1.1.1">
              <XMTok meaning="equals" role="RELOP">=</XMTok>
              <XMTok font="italic" role="UNKNOWN">c</XMTok>
              <XMTok font="italic" role="UNKNOWN">d</XMTok>
            </XMApp>
          </XMath>
        </Math>
      </equation>
      <p xml:id="p2.2"><text xml:id="p2.2.1">done. ∎</text></p>
    </para>
  </proof>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p3.1\""],
    r#"<p xml:id="p3.1">Last paragraph.</p>"#,
  );

  let (log, xml) = convert_files_with(
    repro!("class_copy_inlining_amsthm_then_amsmath.tex"),
    &[("amsthminline.cls", CLASS)],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "proof",
    &["xml:id=\"id1\""],
    r#"<proof xml:id="id1">
    <title class="ltx_runin" font="italic">Proof.</title>
    <para xml:id="p2">
      <p xml:id="p2.1"><text xml:id="p2.1.1">Clear. ∎</text></p>
    </para>
  </proof>"#,
  );
}

/// `\meaning\[` shows the `$$` amsthm reads (latex.ltx:15716; TL 2025's robust `\[` shows `\x@protect \[\protect \[ `,
/// LaTeX 2004's `\relax \ifmmode …$$\fi `; Perl `\lx@begin@display@math`, latex_constructs.pool.ltxml:2077).
#[test]
fn display_bracket_meaning_carries_the_dollars() {
  let (log, xml) = convert_with(
    "\\documentclass{article}\n\\begin{document}\nM: \\texttt{\\meaning\\[}\n\\end{document}\n",
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "text",
    &["xml:id=\"p1.1.1\""],
    r#"<text font="typewriter" xml:id="p1.1.1">macro:-&gt;\lx@begin@display@dollars $$\lx@mathdisplay@hook </text>"#,
  );
}

/// No-regression guard (the brief's): a plain `\[ a=b \]` gives the markup it gave before the `$$` (base MAINDEC09d,
/// byte-identical); pdflatex 0 `!`.
#[test]
fn display_bracket_markup_unchanged() {
  let (log, xml) = convert_with(
    "\\documentclass{article}\n\\begin{document}\nText \\[ a=b \\] more.\n\\end{document}\n",
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1">
    <p xml:id="p1.1">Text</p>
    <equation xml:id="S0.Ex1">
      <Math mode="display" tex="a=b" text="a = b" xml:id="S0.Ex1.m1">
        <XMath xml:id="S0.Ex1.m1.1">
          <XMApp xml:id="S0.Ex1.m1.1.1">
            <XMTok meaning="equals" role="RELOP">=</XMTok>
            <XMTok font="italic" role="UNKNOWN">a</XMTok>
            <XMTok font="italic" role="UNKNOWN">b</XMTok>
          </XMApp>
        </XMath>
      </Math>
    </equation>
    <p xml:id="p1.2">more.</p>
  </para>"#,
  );
}

/// The `\[ a+b \]` display between "Before." and "After.", as a plain `\[` gives it.
const BEFORE_DISPLAY_AFTER: &str = r#"<para xml:id="p1">
    <p xml:id="p1.1">Before.</p>
    <equation xml:id="S0.Ex1">
      <Math mode="display" tex="a+b" text="a + b" xml:id="S0.Ex1.m1">
        <XMath xml:id="S0.Ex1.m1.1">
          <XMApp xml:id="S0.Ex1.m1.1.1">
            <XMTok meaning="plus" role="ADDOP">+</XMTok>
            <XMTok font="italic" role="UNKNOWN">a</XMTok>
            <XMTok font="italic" role="UNKNOWN">b</XMTok>
          </XMApp>
        </XMath>
      </Math>
    </equation>
    <p xml:id="p1.2">After.</p>
  </para>"#;

/// Code that edits `\[` before its `$$` runs first; the `$$` then opens the display as a primitive `$$` does
/// (tex_math.rs), the markup a plain `\[` gives. xpatch: TL 2025 pdflatex 0 `!`, "PATCH OK"; etoolbox `\patchcmd` and
/// `\expandafter\@gobble\[`: legacy-TL oracle 0 `!` (TL 2025's robust `\[`: "PATCH FAILED", and 1 `!` for the gobble).
/// The "number every display" recipe converts cleanly; its numbering is row AMSTHMEMBEDPATCH-END (our `\]` has no
/// `\dollardollar@end`).
#[test]
fn display_dollars_after_an_edit_open_the_display() {
  let doc = |preamble: &str, display: &str| {
    format!(
      "\\documentclass{{article}}\n{preamble}\n\\begin{{document}}\nBefore.\n{display}\nAfter.\n\\end{{document}}\n"
    )
  };
  let cases = [
    repro!("display_dollars_after_a_patch.tex").to_string(),
    doc(
      "\\usepackage{etoolbox}\n\\patchcmd{\\[}{$$}{\\relax$$}{}{\\ERROR}",
      "\\[ a+b \\]",
    ),
    doc("\\makeatletter", "\\expandafter\\@gobble\\[ a+b \\]"),
  ];
  for (case, source) in cases.iter().enumerate() {
    let (log, xml) = convert_with(source, Some(PRELOAD));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "case {case}: {log}"
    );
    assert_element(&xml, "para", &["xml:id=\"p1\""], BEFORE_DISPLAY_AFTER);
  }

  let (log, xml) = convert_with(repro!("display_numbered_by_a_patch.tex"), Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r#"<p xml:id="p1.1">Before.</p>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.2\""],
    r#"<p xml:id="p1.2">After.</p>"#,
  );
  // The display itself is the plain `\[`'s, whatever number row AMSTHMEMBEDPATCH-END later gives it: ids aside.
  let display =
    |xml: &str| xml_element(xml, "Math", &["mode=\"display\""]).map(|math| without_ids(&math));
  assert_eq!(
    display(&xml),
    display(BEFORE_DISPLAY_AFTER),
    "the a+b display of the numbering recipe"
  );
}

/// `markup` without its `xml:id` attributes, so an element compares whatever its number.
fn without_ids(markup: &str) -> String {
  let mut parts = markup.split(" xml:id=\"");
  let mut out = parts.next().unwrap_or_default().to_string();
  for part in parts {
    out.push_str(part.split_once('"').map_or(part, |(_, rest)| rest));
  }
  out
}

/// A cell's `\aftergroup` list is digested with the alignment unborrowed (`alignment::AlignmentSteps`): its `\hbox{\vbox
/// {\hrule}}` asks `\hrule`'s between-rows test, which read the alignment `end_column` held, and panicked ("RefCell
/// already mutably borrowed"; math0511271's `\openbox`). The rule is the box's material, no border; the cells stay
/// whole. Each box ends its own cell (FATENG2). pdflatex: "Before.
/// a c b d After.", 0 `!`. Repro `kernel-alignment/aftergroup_box_rule_after_a_cell.tex`.
#[test]
fn box_rule_after_a_cell() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/kernel-alignment/aftergroup_box_rule_after_a_cell.tex"
    ),
    Some(PRELOAD),
  );
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      log.matches("Fatal:").count()
    ),
    (0, 0, 0),
    "{log}"
  );
  assert_element(
    &xml,
    "tabular",
    &[],
    r#"<tabular vattach="middle" xml:id="p1.1.1">
        <tbody>
          <tr xml:id="p1.1.1.1">
            <td align="center" xml:id="p1.1.1.1.1">a<text xml:id="p1.1.1.1.1.1"><rule height="1px" vattach="bottom" width="10.0pt"/></text></td>
            <td align="center" xml:id="p1.1.1.1.2">b</td>
          </tr>
          <tr xml:id="p1.1.1.2">
            <td align="center" xml:id="p1.1.1.2.1">c</td>
            <td align="center" xml:id="p1.1.1.2.2">d<text xml:id="p1.1.1.2.2.1"><rule height="1px" vattach="bottom" width="10.0pt"/></text></td>
          </tr>
        </tbody>
      </tabular>"#,
  );
  // each `\x` once, its rule the box's own
  assert_eq!(
    xml_elements(&xml, "rule", &[]),
    vec![r#"<rule height="1px" vattach="bottom" width="10.0pt"/>"#; 2],
    "{xml}"
  );
}

/// The sibling reader `\if@in@firstcolumn` (sect07.rs `in_first_column`), reached by `\lefteqn` from an array cell's
/// `\aftergroup` list, panicked the same way. The array keeps its two cells; the `z` is kept once, in the
/// first. pdflatex: "Before az b after.", 0 `!`. Repro
/// `kernel-alignment/aftergroup_lefteqn_after_an_array_cell.tex`.
#[test]
fn lefteqn_after_an_array_cell() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/kernel-alignment/aftergroup_lefteqn_after_an_array_cell.tex"
    ),
    Some(PRELOAD),
  );
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      log.matches("Fatal:").count()
    ),
    (0, 0, 0),
    "{log}"
  );
  assert_element(
    &xml,
    "XMArray",
    &[],
    r#"<XMArray role="ARRAY" vattach="middle" xml:id="p1.m1.1.1">
              <XMRow xml:id="p1.m1.1.1.1">
                <XMCell align="center" xml:id="p1.m1.1.1.1.1">
                  <XMApp xml:id="p1.m1.1.1.1.1.1">
                    <XMTok meaning="times" role="MULOP">⁢</XMTok>
                    <XMTok font="italic" role="UNKNOWN">a</XMTok>
                    <XMTok font="italic" role="UNKNOWN" width="0.0pt">z</XMTok>
                  </XMApp>
                </XMCell>
                <XMCell align="center" xml:id="p1.m1.1.1.1.2">
                  <XMTok font="italic" role="UNKNOWN">b</XMTok>
                </XMCell>
              </XMRow>
            </XMArray>"#,
  );
  assert_eq!(
    xml_elements(&xml, "XMTok", &["width=\"0.0pt\""]),
    vec![r#"<XMTok font="italic" role="UNKNOWN" width="0.0pt">z</XMTok>"#],
    "{xml}"
  );
}

/// math0511271's shape: irmaems.cls inlines amsthm 2.20 and amsmath comes after it, so `\qedhere` in an `align*` row
/// puts `\displaymath@qed` after the row's group, and its `\aftergroup` sets `\openbox` (a `\vbox` of `\hrule`s) from
/// the cell's own list: the panic of `box_rule_after_a_cell`, paper Fatal with 0 words. The rows stay whole and the box
/// ends the second one, in the formula and in its cell. pdflatex: "Proof. Clear: a=b = c. Last paragraph.", 0 `!`.
#[test]
fn qedhere_in_an_align_row_after_a_cell() {
  let (log, xml) = convert_files_with(
    repro!("qedhere_in_an_align_row.tex"),
    &[("amsthmqed.cls", repro!("amsthmqed.cls"))],
    Some(PRELOAD),
  );
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      log.matches("Fatal:").count()
    ),
    (0, 0, 0),
    "{log}"
  );
  let tex = |id: &str| {
    xml_element(&xml, "Math", &[&format!("xml:id=\"{id}\"")]).and_then(|math| {
      math
        .split("tex=\"")
        .nth(1)?
        .split('"')
        .next()
        .map(str::to_string)
    })
  };
  assert_eq!(
    (
      tex("S0.Ex1.m1"),
      tex("S0.Ex1.m2"),
      tex("S0.Ex2.m1"),
      xml_elements(&xml, "equation", &[]).len()
    ),
    (
      Some(r"\displaystyle a".to_string()),
      Some(r"\displaystyle=b".to_string()),
      Some(r"\displaystyle=c.".to_string()),
      2
    ),
    "{xml}"
  );
  assert_eq!(
    xml_elements(&xml, "inline-block", &[]),
    // (the row's formula and its cell, as every `align` cell stands in both)
    vec![
      r#"<inline-block vattach="bottom" xml:id="S0.Ex2.m2.2.1"><rule height="1px" width="6.0pt"/><rule height="1px" width="100%"/></inline-block>"#,
      r#"<inline-block vattach="bottom" xml:id="S0.Ex2.2.1.1"><rule height="1px" width="6.0pt"/><rule height="1px" width="100%"/></inline-block>"#,
    ],
    "{xml}"
  );
}
