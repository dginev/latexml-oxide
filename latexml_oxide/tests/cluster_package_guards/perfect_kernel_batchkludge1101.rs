//! Red/green guards for batch KLUDGE1101 (issue 1101; DG ruling 2026-12-02, a named exception to the math park): a
//! failed alignment cell (XMArg) or wrapped formula (XMWrap) gets Perl's fallback layout (`parse_kludge`,
//! MathParser.pm:373-376, :530-589): each fenced run its own row, each loose script on its base. Witness 2402.13753.
//! Each guard converts `math-parse/failed_cell_and_wrap_are_kludged.tex` (pdflatex: 0 errors), free of errors, with
//! the three unparsed-math warnings of its formulas B, E1 and E3 (Perl warns on the same three), and asserts whole
//! elements.
use latexml::util::test::{assert_element, element_count};

use super::perfect_kernel_batch46::{error_count, warning_count};

const REPRO: &str = include_str!(
  "../../../tools/perfect_kernel/repros/math-parse/failed_cell_and_wrap_are_kludged.tex"
);

/// The repro converted to `t.<ext>` in a directory of its own: 0 errors, 3 warnings.
fn convert(ext: &str) -> String {
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), REPRO).expect("write t.tex");
  let dest = format!("t.{ext}");
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "t.tex",
      "--dest",
      &dest,
      "--nocomments",
      "--timeout=110",
      "--preload=ar5iv.sty",
    ])
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 3), "{log}");
  std::fs::read_to_string(workdir.path().join(&dest)).expect("read the output")
}

fn assert_math(html: &str, id: &str, alttext: &str, display: &str, body: &str) {
  assert_element(
    html,
    "math",
    &[&format!("id=\"{id}\"")],
    &format!(
      "<math id=\"{id}\" class=\"ltx_math_unparsed\" alttext=\"{alttext}\" display=\"{display}\" \
       intent=\":literal\">{body}</math>"
    ),
  );
}

/// E1, a gathered cell that does not parse: its `[`…`]` run is an XMWrap of its own, `\hat{\lambda}_{i}` one
/// SUBSCRIPTOP application, no POSTSUBSCRIPT left in the document, and every XMRef of the gathered's content branch
/// still resolves. Red (4012815615e): the cell's items flat, `_{i}` an XMApp role="POSTSUBSCRIPT" of its own.
#[test]
fn failed_alignment_cell_is_kludged() {
  let xml = convert("xml");
  assert_element(
    &xml,
    "XMArg",
    &["xml:id=\"S0.E1.m1.8.1.2.1.1.1\""],
    "<XMArg rule=\"Anything,\" xml:id=\"S0.E1.m1.8.1.2.1.1.1\">\
     <XMApp xml:id=\"S0.E1.m1.1\"><XMTok mathstyle=\"display\" meaning=\"divide\" role=\"FRACOP\"/>\
     <XMTok font=\"italic\" role=\"UNKNOWN\">a</XMTok><XMTok font=\"italic\" role=\"UNKNOWN\">b</XMTok></XMApp>\
     <XMTok meaning=\"equals\" role=\"RELOP\" xml:id=\"S0.E1.m1.2\">=</XMTok>\
     <XMWrap xml:id=\"S0.E1.m1.8.1.2.1.1.1.1\">\
     <XMTok role=\"OPEN\" stretchy=\"true\" xml:id=\"S0.E1.m1.3\">[</XMTok>\
     <XMTok name=\"cdot\" role=\"MULOP\" xml:id=\"S0.E1.m1.4\">\u{22c5}</XMTok>\
     <XMApp xml:id=\"S0.E1.m1.8.1.2.1.1.1.1.1\">\
     <XMTok role=\"SUBSCRIPTOP\" scriptpos=\"post7\" xml:id=\"S0.E1.m1.8.1.2.1.1.1.1.1.1\"/>\
     <XMApp xml:id=\"S0.E1.m1.5\"><XMTok name=\"hat\" role=\"OVERACCENT\" stretchy=\"false\">^</XMTok>\
     <XMTok font=\"italic\" name=\"lambda\" role=\"UNKNOWN\">\u{3bb}</XMTok></XMApp>\
     <XMTok font=\"italic\" fontsize=\"70%\" role=\"UNKNOWN\" xml:id=\"S0.E1.m1.6\">i</XMTok></XMApp>\
     <XMTok role=\"CLOSE\" stretchy=\"true\" xml:id=\"S0.E1.m1.7\">]</XMTok></XMWrap></XMArg>",
  );
  assert_eq!(element_count(&xml, "XMApp", &["role=\"POSTSUBSCRIPT\""]), 0);
  let ids: Vec<&str> = xml
    .split("xml:id=\"")
    .skip(1)
    .filter_map(|rest| rest.split('"').next())
    .collect();
  let dangling: Vec<&str> = xml
    .split("idref=\"")
    .skip(1)
    .filter_map(|rest| rest.split('"').next())
    .filter(|idref| !ids.contains(idref))
    .collect();
  assert_eq!(dangling, Vec::<&str>::new());
}

/// E1 and E2 (the issue's example, a failed `\scalebox` formula in a gathered cell): the `<mo>[</mo>` heads an
/// `<mrow>` of its own, apart from the `<mfrac>` and the tall `<munder>` that MathML Core stretched it to. Red
/// (4012815615e): the brackets siblings of those in one `<mrow>` or `<mpadded>`, the script `<msub><mrow></mrow>…`.
#[test]
fn failed_cell_and_wrap_fence_their_brackets() {
  let html = convert("html");
  assert_math(
    &html,
    "S0.E1.m1",
    r"\begin{gathered}\frac{a}{b}=\left[\cdot\hat{\lambda}_{i}\right]\end{gathered}",
    "block",
    "<mtable displaystyle=\"true\"><mtr><mtd><mrow><mfrac><mi>a</mi><mi>b</mi></mfrac><mo>=</mo><mrow><mo>[</mo>\
     <mo lspace=\"0em\" rspace=\"0em\">\u{22c5}</mo><msub><mover accent=\"true\"><mi>\u{3bb}</mi><mo>^</mo></mover>\
     <mi>i</mi></msub><mo>]</mo></mrow></mrow></mtd></mtr></mtable>",
  );
  assert_math(
    &html,
    "S0.E2.m1",
    "\\begin{gathered}\\scalebox{1.0}{$\\underset{\\begin{subarray}{l}91\\\\\n78\\\\\n13\\end{subarray}}{676767}=\
     {\\left[\\cdot 67\\right]}$}\\end{gathered}",
    "block",
    // The box stacks `\underset` (tex_math::limits_sizer, OXIDIZED_DESIGN_DIVERGENCES #1328): pdflatex 61.67pt wide,
    // 7.5pt high, 18.59pt deep; the depth is larger here as our subarray measures 28.5pt tall where TeX's is 15.93pt.
    "<mtable displaystyle=\"true\"><mtr><mtd><mpadded style=\"width:58.3pt;height:38.7pt;vertical-align:-31.2pt;\" \
     depth=\"31.2pt\" height=\"7.5pt\" width=\"58.3pt\"><munder accentunder=\"true\"><mn>676767</mn>\
     <mtable class=\"ltx_scriptstyle_array\" displaystyle=\"true\"><mtr><mtd class=\"ltx_align_left\" columnalign=\"left\"><mn mathsize=\"0.700em\">91\
     </mn></mtd></mtr><mtr><mtd class=\"ltx_align_left\" columnalign=\"left\"><mn mathsize=\"0.700em\">78</mn></mtd>\
     </mtr><mtr><mtd class=\"ltx_align_left\" columnalign=\"left\"><mn mathsize=\"0.700em\">13</mn></mtd></mtr>\
     </mtable></munder><mo>=</mo><mrow><mo>[</mo><mo lspace=\"0em\" rspace=\"0em\">\u{22c5}</mo><mn>67</mn><mo>]</mo>\
     </mrow></mpadded></mtd></mtr></mtable>",
  );
}

/// A, a failed `\scalebox` formula in a formula that parses: the parse copies the XMWrap, which is kludged after it.
/// Red (4012815615e): `<mo>[</mo>` a sibling of `x` and `=` in the `<mpadded>`.
#[test]
fn failed_wrap_in_a_parsed_formula_is_kludged() {
  let html = convert("html");
  assert_math(
    &html,
    "p1.m1",
    r"y+\scalebox{1.0}{$x=\left[\cdot 67\right]$}",
    "inline",
    "<mrow><mi>y</mi><mo>+</mo><mpadded style=\"width:36.8pt;height:10pt;vertical-align:-2.5pt;\" depth=\"2.5pt\" \
     height=\"7.5pt\" width=\"36.8pt\"><mi>x</mi><mo>=</mo><mrow><mo>[</mo><mo lspace=\"0em\" rspace=\"0em\">\u{22c5}\
     </mo><mn>67</mn><mo>]</mo></mrow></mpadded></mrow>",
  );
}

/// B, a failed formula whose last item, after an unmatched `\bigr)`, is an author's XMWrap (`\scalebox`): the kludge
/// unwraps only the wrappers it made (MathParser.pm:559-562). Red (4012815615e): the `<mpadded>` dissolved into the
/// row.
#[test]
fn kludge_keeps_an_authors_wrap() {
  let html = convert("html");
  assert_math(
    &html,
    "p2.m1",
    r"\cdot\cdot\bigr)\scalebox{1.0}{$x=\left[\cdot 67\right]$}",
    "inline",
    "<mrow><mo rspace=\"0em\">\u{22c5}</mo><mo lspace=\"0em\" rspace=\"0em\">\u{22c5}</mo>\
     <mo maxsize=\"1.200em\" minsize=\"1.200em\">)</mo>\
     <mpadded style=\"width:36.8pt;height:10pt;vertical-align:-2.5pt;\" depth=\"2.5pt\" height=\"7.5pt\" \
     width=\"36.8pt\"><mi>x</mi><mo>=</mo><mrow><mo>[</mo>\
     <mo lspace=\"0em\" rspace=\"0em\">\u{22c5}</mo><mn>67</mn><mo>]</mo></mrow></mpadded></mrow>",
  );
}

/// E3, a floating superscript and a subscript before a fenced run in a failed cell: both are prescripts of the run
/// (NewScript's `$pos`, MathParser.pm:575-576, :1622). Red (4012815615e): the cell flat, each script on an empty base.
#[test]
fn kludge_puts_both_floating_scripts_before_their_base() {
  let html = convert("html");
  assert_math(
    &html,
    "S0.E3.m1",
    r"\begin{gathered}{}^{a}_{b}\left[\cdot\text{é}\right]\end{gathered}",
    "block",
    "<mtable displaystyle=\"true\"><mtr><mtd><mmultiscripts><mrow><mo>[</mo><mo lspace=\"0em\" rspace=\"0em\">\u{22c5}\
     </mo><mtext>é</mtext><mo>]</mo></mrow><mprescripts></mprescripts><mi>b</mi><mi>a</mi></mmultiscripts></mtd></mtr>\
     </mtable>",
  );
}
