//! Red/green guards for batch TIPA2896: LaTeXML PR 2896's tipa, extraipa and T3 bindings in our tipa family —
//! extraipa's diacritics as combining marks (extraipa_sty.rs), `\textipa` as phonetic text (tipa_sty.rs), the T3 slots
//! and made letters xunicode.sty maps (t3_fontmap.rs, t3enc_def.rs). Each guard asserts the diagnostics by count and
//! the authored content in its element.
use latexml::util::test::check_requirements;

use super::perfect_kernel_batch57::{RAW, assert_elements};

/// extraipa with the files it reads (tipa, tipx, t3enc.def).
const EXTRAIPA: &[&str] = &["extraipa.sty", "tipx.sty", "tipa.sty", "t3enc.def"];
/// tipa and its T3 encoding.
const TIPA: &[&str] = &["tipa.sty", "t3enc.def"];

/// extraipa.sty:20-61, :92-96: each extIPA diacritic the combining mark(s) of xunicode.sty's table (`\dottedtilde` n͋
/// U+034B, xunicode.sty:628), two stacked (`\bibridge` t̪͆) through the kernel accent's mark string; on a T3 letter in
/// `\textipa` (ʃ͍); an empty argument the standalone mark (˰). Red (MAINDEC09c): 7 Warnings, "s t͆ t̪͆ t̠̠ t ˌ t s ꜛ sh
/// ñ .. ñ ñ̃ a a". Repro fonts-nfss/extraipa_diacritics_combine.
#[test]
fn extraipa_diacritics_combine() {
  if !check_requirements(EXTRAIPA) {
    return;
  }
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/fonts-nfss/extraipa_diacritics_combine.tex");
  assert_elements(tex, RAW, (0, 0), &[
    (
      "para",
      "p1",
      r##"<para xml:id="p1"><p>s͍ t͆ t̪͆ t̳ t͈ t͉ s͎
s͢h n͊ n͋ n͌ a͔ a͕</p></para>"##,
    ),
    (
      "para",
      "p2",
      r##"<para xml:id="p2"><p>IPA <text class="ltx_tipa" xml:lang="und-fonipa">ʃ͍a</text> and mark ˰.</p></para>"##,
    ),
  ]);
}

/// extraipa.sty:64-90: partial (de)voicing is the ring or wedge below between the subscript parentheses ₍ ₎ (both,
/// `ini` the opening, `fin` the closing); in `\textipa` on the T3 letter; a formula's `\partvoice{$b$}` an `\hbox`
/// whose inner formula carries the mark, as pdflatex sets it under the `b` (FATTEXTMATH; it stood after it). Red
/// (MAINDEC09c): the box's TeX source in the text ("\̥vtop{\hbox{z}…"). Repro fonts-nfss/extraipa_partvoice_parentheses.
#[test]
fn extraipa_partvoice_parentheses() {
  if !check_requirements(EXTRAIPA) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/extraipa_partvoice_parentheses.tex"
  );
  assert_elements(tex, RAW, (0, 0), &[
    (
      "para",
      "p1",
      r##"<para xml:id="p1"><p>₍z̥₎ ₍z̥ z̥₎ ₍s̬₎ ₍s̬ s̬₎</p></para>"##,
    ),
    (
      "para",
      "p2",
      r##"<para xml:id="p2"><p>IPA <text class="ltx_tipa" xml:lang="und-fonipa">₍ʒ̥₎</text> and <Math mode="inline" tex="x\hbox{₍$\hbox{\partvoice{$b$}}$₎}" text="x * [₍b̬₎]" xml:id="p2.m1"><XMath><XMApp><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok><XMText>₍<Math mode="inline" tex="\hbox{\partvoice{$b$}}" text="b̬" xml:id="p2.m1.m1"><XMath><XMTok font="italic" role="UNKNOWN">b̬</XMTok></XMath></Math>₎</XMText></XMApp></XMath></Math>.</p></para>"##,
    ),
  ]);
}

/// tipa.sty:75 `\textipa`: one `ltx_tipa` text tagged und-fonipa per call (PR 2896), bold kept outside, the encoding
/// back after it (`S`), an empty call empty; in a formula the XMText carries the class and the tex is the printed
/// characters (`\text{ʃ}`). Red (MAINDEC09c): no element, `tex="\text{{S}}"`. Repro
/// fonts-nfss/tipa_textipa_phonetic_text.
#[test]
fn tipa_textipa_phonetic_text() {
  if !check_requirements(TIPA) {
    return;
  }
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/fonts-nfss/tipa_textipa_phonetic_text.tex");
  assert_elements(tex, RAW, (0, 0), &[
    (
      "para",
      "p1",
      r##"<para xml:id="p1"><p>Say <text class="ltx_tipa" xml:lang="und-fonipa">ˈfɔnɪks</text> S <text class="ltx_tipa" font="bold" xml:lang="und-fonipa">θəŋ</text> and <text class="ltx_tipa" xml:lang="und-fonipa"/>.</p></para>"##,
    ),
    (
      "para",
      "p2",
      r##"<para xml:id="p2"><p>In math <Math mode="inline" tex="\text{ʃ}_{2}" text="[ʃ] _ 2" xml:id="p2.m1"><XMath><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post1"/><XMText class="ltx_tipa">ʃ</XMText><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMath></Math>.</p></para>"##,
    ),
  ]);
}

/// The T3 slots and made letters xunicode.sty maps (PR 2896): ɿ ʅ ʮ ʯ (166, 167, 182, 183), ʹ (32), the hooktop U+0309
/// on the letter before it (35), `\textoverw` U+1DD3, `\textdotbreve` U+0310, ꞓ ǥ ≠ ʅ and ʄ̵. Red (MAINDEC09c): 7
/// Warnings, the slots dropped, ă̇, c̵ ɡ̵ =/ overlays. Repro fonts-nfss/t3_xunicode_slots_and_letters.
#[test]
fn t3_xunicode_slots_and_letters() {
  if !check_requirements(TIPA) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/t3_xunicode_slots_and_letters.tex"
  );
  assert_elements(tex, RAW, (0, 0), &[(
    "para",
    "p1",
    r##"<para xml:id="p1"><p>ɿʅʮʯ <text class="ltx_tipa" xml:lang="und-fonipa">ʹ</text> <text class="ltx_tipa" xml:lang="und-fonipa">t̉</text>
aᷓ a̐;
<text class="ltx_tipa" xml:lang="und-fonipa">ꞓ</text> <text class="ltx_tipa" xml:lang="und-fonipa">ǥ</text> <text class="ltx_tipa" xml:lang="und-fonipa">≠</text> <text class="ltx_tipa" xml:lang="und-fonipa">ʅ</text><text class="ltx_tipa" xml:lang="und-fonipa">ʄ̵</text></p></para>"##,
  )]);
}

/// T3 slot 39 is the IPA ejective ʼ U+02BC (`\textipa{p'a}` pʼa; tipa10.tfm has no `''` ligature); outside T3 the
/// apostrophe stays ’. Red (MAINDEC09c): p’a. Repro fonts-nfss/t3_apostrophe_ejective.
#[test]
fn t3_apostrophe_ejective() {
  if !check_requirements(TIPA) {
    return;
  }
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/fonts-nfss/t3_apostrophe_ejective.tex");
  assert_elements(tex, RAW, (0, 0), &[(
    "para",
    "p1",
    r##"<para xml:id="p1"><p><text class="ltx_tipa" xml:lang="und-fonipa">pʼa kʼʼ</text> it’s</p></para>"##,
  )]);
}
