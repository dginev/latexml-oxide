//! Red/green guards for batch LOADFIX4: bindings that load what their package loads, or read what the engine the
//! document was written for reads. Each guard converts its repro under `tools/perfect_kernel/repros/` with no Error or
//! Warning and asserts the paragraph whole, against pdflatex (xelatex for `\babelfont`).
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

fn convert_clean(tex: &str) -> String {
  let (log, xml) = convert_files_with(tex, &[], Some(PRELOAD));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  xml
}

/// tablefootnote.sty:50-52 requires ltxcmds, letltxmacro and xifthen (and :331-332 etoolbox), so `\ifthenelse`,
/// `\equal`, `\isempty` and `\LetLtxMacro` come with tablefootnote alone. Red (MAIN1344): 7 Errors, each undefined.
/// Witness 2509.20986 (101 Errors, the TooManyErrors Fatal).
#[test]
fn tablefootnote_loads_xifthen() {
  let xml = convert_clean(repro!("package-bindings/tablefootnote_loads_xifthen.tex"));
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">Empty: yes. Equal: no. Bold: <text font="bold" xml:id="p1.1.1">B</text>.</p>"#,
  );
}

/// `\babelfont` where babel took the pdfTeX path reads its `O{}mO{}mO{}` arguments (xebabel.def:101-104) and selects
/// no font; a new family defines `\kaifamily` and `\textkai` (`\bbl@providefam`). Red (MAIN1344): 6 Errors (babel.sty:2165
/// four times, `\textkai`, `\kaifamily`) and the arguments typeset. Witnesses 2607.24782, 2607.19201, 2605.26114,
/// 2603.27356.
/// Second row: `\babelfont` loads fontspec where `\fontspec` is undefined (xebabel.def:106-109), so `\newfontfamily`
/// and `\setmonofont` follow without the paper's own `\usepackage{fontspec}`. Red (round 0, d9cbb1ae716): 3 Errors, each
/// undefined, and "TeX Gyre Heros", "TeX Gyre Cursor" typeset.
#[test]
fn babelfont_reads_its_arguments() {
  let xml = convert_clean(repro!("babel-lang/babelfont_reads_its_arguments.tex"));
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">One two. Kai: Three four. End.</p>"#,
  );
  let xml = convert_clean(repro!("babel-lang/babelfont_loads_fontspec.tex"));
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">One two <text font="typewriter" xml:id="p1.1.1">three</text>. End.</p>"#,
  );
}

/// `[utf8x]{inputenc}` requires ucs at the end of inputenc (utf8x.def:62), so `\SetUnicodeOption`, `\PrerenderUnicode`
/// (starred too) and `\PreloadUnicodePage` are ucs's, and `\unichar` takes a decimal TeX number (utf8x.def:34-45).
/// Red (MAIN1344): 4 Errors, every argument printed, "\unichar 8364". Witnesses 0706.2600, 0908.2125, 1305.0499.
/// No-regression row the row asked for: `[utf8]` loads no ucs (`\unichar` stays undefined, as pdflatex's 1 `!`).
#[test]
fn utf8x_requires_ucs() {
  let xml = convert_clean(repro!("unicode-catcodes/utf8x_requires_ucs.tex"));
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">Café: €, A, é. End.</p>"#,
  );
  let (log, _) = convert_files_with(
    "\\documentclass{article}\n\\usepackage[utf8]{inputenc}\n\\begin{document}\nX \\unichar{8364} Y\n\\end{document}\n",
    &[],
    Some(PRELOAD),
  );
  assert_eq!(error_count(&log), 1, "{log}");
  assert!(log.contains("Error:undefined:\\unichar"), "{log}");
  // utf8x.def's own `\unichar` (`\inputencoding{utf8x}` in the body, ucs not loaded): a negative code is `\char`'s "Bad
  // character code" (tex.web:8629-8635), an Error, and its recovery `\char0` ("Γ", as pdflatex). Red (round 0): no
  // Error; (round 1): nothing typeset.
  let (log, xml) = convert_files_with(
    "\\documentclass{article}\n\\usepackage[utf8]{inputenc}\n\\begin{document}\n\\inputencoding{utf8x}Neg: \\unichar{-5}. A: \\unichar{65}. End.\n\\end{document}\n",
    &[],
    Some(PRELOAD),
  );
  assert_eq!(error_count(&log), 1, "{log}");
  assert!(log.contains("Bad character code (-5)"), "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">Neg: Γ. A: A. End.</p>"#,
  );
}

/// ucs's own `\unichar` is decimal (ucs.sty:627, :254-256 `\number#1`) and `\PrerenderUnicode` takes a star
/// (:591-592); ucs loaded before `[utf8x]`. Red (MAIN1344): the binding read hex, "Euro 荤, , e. End." and 1 Error,
/// with "ȳ" from the star. A distinct path: the contrib ucs binding, not utf8x.def's definition.
/// Second row: an ASCII code maps through uni-0.def (`{60}` `\textless`, `{94}` `\textasciicircum`), not `\char`'s OT1
/// slot. Red (round 0, d9cbb1ae716): "Lt: ¡. Gt: ¿. Bs: “. Br: –˝. Bar: —." Third row: a control, negative or
/// out-of-range code is ucs.sty:553's "Unknown Unicode character" Error naming `uni-<code/256>.def` (:541-542), a repeat
/// of it :558's "appeared again" Warning, the `[U+…]` placeholder each time (pdflatex 3 `!` and the Warning). Red (round
/// 0): no Error, "Γ", "Π"; (round 1): 4 Errors, "a uni-*.def". Fourth row: `{94}` in math is `\textasciicircum`, no
/// superscript. Red (round 1): `tex="^x"`. pdflatex errs there (3 `!`, "\textasciicircum invalid in math mode"), as
/// Perl's and our `\textasciicircum` do not: row UCSMATHTEXT.
#[test]
fn ucs_unichar_is_decimal() {
  let xml = convert_clean(repro!("unicode-catcodes/ucs_unichar_is_decimal.tex"));
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">Euro €, é, A. End.</p>"#,
  );
  let xml = convert_clean(repro!("unicode-catcodes/ucs_unichar_ascii.tex"));
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    "<p xml:id=\"p1.1\">Lt: &lt;. Gt: &gt;. Bs: \\. Br: {}. Bar: |.\nQ: ’. Ex: !. Sp: x. Ci: ^. Ti: ~. End.</p>",
  );
  let (log, xml) = convert_files_with(
    "\\documentclass{article}\n\\usepackage{ucs}\n\\usepackage[utf8x]{inputenc}\n\\begin{document}\nFive: \\unichar{5}. Again: \\unichar{5}. Neg: \\unichar{-5}. Big: \\unichar{1114112}. End.\n\\end{document}\n",
    &[],
    Some(PRELOAD),
  );
  assert_eq!(error_count(&log), 3, "{log}");
  assert_eq!(warning_count(&log), 1, "{log}");
  for message in [
    "Unknown Unicode character 5 = U+0005, possibly declared in uni-0.def.",
    "Unknown character 5 = 0x0005 appeared again.",
    "Unknown Unicode character -5 = U+, possibly declared in uni-0.def.",
    "Unknown Unicode character 1114112 = U+110000, possibly declared in uni-4352.def.",
  ] {
    assert_eq!(log.matches(message).count(), 1, "{message}\n{log}");
  }
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">Five: <text font="typewriter" xml:id="p1.1.1">[U+0005]</text>. Again: <text font="typewriter" xml:id="p1.1.2">[U+0005]</text>. Neg: <text font="typewriter" xml:id="p1.1.3">[U+]</text>. Big: <text font="typewriter" xml:id="p1.1.4">[U+110000]</text>. End.</p>"#,
  );
  let (log, xml) = convert_files_with(
    "\\documentclass{article}\n\\usepackage{ucs}\n\\usepackage[utf8x]{inputenc}\n\\begin{document}\nA: $\\unichar{94}x$. End.\n\\end{document}\n",
    &[],
    Some(PRELOAD),
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "Math",
    &[r#"xml:id="p1.m1""#],
    r#"<Math mode="inline" tex="\textasciicircum x" text="^ * x" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN">^</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok></XMApp></XMath></Math>"#,
  );
}
