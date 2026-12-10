//! Red/green guards for batch AMSTHMEMBED: `\[` carries the `$$` latex.ltx:15716 keeps for amsthm's patch (OD
//! #1276, legacy-TL). Class copies that inline amsthm 2.20 (icmart, emsprocart, irmaems, icm2010, ws-rv975x65: 276
//! papers; math0512035, 1209.0223, 1206.1523, math0612455) patch `\[` by `\expandafter\@tempa\[\@nil` with
//! `\def\@tempa#1$#2#3\@nil` (icmart.cls:1330-1333); without a `$` the read ran to the `\par` of their `{proof}`.
//! TL 2025 pdflatex errs on the idiom too (its `\[` is robust); the oracle is pdflatex with LaTeX 2004's `\[`
//! restored. Code that edits `\[` before its `$$` (a patch, `\@gobble`) runs first and the `$$` opens the display.
//! Repros `tools/perfect_kernel/repros/class-bindings/amsthm_inlined/`.
use latexml::util::test::{assert_element, convert_files_with, convert_with, xml_element};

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

/// The class copy's own block: `\qedsymbol` and `{proof}` are defined after the patch, the proof a trivlist item
/// tagged "Proof." (its ltx:proof markup is row AMSTHMEMBEDMARKUP). Legacy-TL oracle: "First a=b after. Proof.
/// Clear: c=d done. QED Last paragraph.", 0 `!`. With amsmath loaded after the class, amsmath's `\[` replaces the
/// patched one (oracle "First a=b after. Proof. Clear. QED", 0 `!`).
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
    "itemize",
    &["xml:id=\"S0.I1\""],
    r#"<itemize class="ltx_trivlist" xml:id="S0.I1">
      <item xml:id="S0.I1.ix1">
        <tags>
          <tag><text font="italic" xml:id="S0.I1.ix1.1">Proof.</text></tag>
        </tags>
        <para xml:id="S0.I1.ix1.p1">
          <p xml:id="S0.I1.ix1.p1.1">Clear:</p>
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
          <p xml:id="S0.I1.ix1.p1.2">done. QED</p>
        </para>
      </item>
    </itemize>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p2.1\""],
    r#"<p xml:id="p2.1">Last paragraph.</p>"#,
  );

  let (log, xml) = convert_files_with(
    repro!("class_copy_inlining_amsthm_then_amsmath.tex"),
    &[("amsthminline.cls", CLASS)],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "item",
    &["xml:id=\"S0.I1.ix1\""],
    r#"<item xml:id="S0.I1.ix1">
        <tags>
          <tag><text font="italic" xml:id="S0.I1.ix1.1">Proof.</text></tag>
        </tags>
        <para xml:id="S0.I1.ix1.p1"><p xml:id="S0.I1.ix1.p1.1">Clear. QED</p></para>
      </item>"#,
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
