//! Red/green guards for batch SIUNITPRESCAT: a declared unit's presentation is kept as Tokens (Perl's representation,
//! siunitx.sty.ltxml:1347-1349), and a unit body that is not only units is typeset by siunitx's rule — v2 with every
//! unit command its unit (siunitx-v2.sty:4839-4840), v3 after the unit group, where a free unit command is `\ERROR`
//! (siunitx.sty:6668-6676), kept here as its unit with no Error (row SIUNITFREEUNITERR); the literal path maps every
//! unit (:6805-6836).

use super::perfect_kernel_batch57::assert_elements;

/// A package's `@` command as a unit body: "1 F/c", "kF/c", "F/c²" (pdflatex). Red: "1 foo", "kfoo" (the stored
/// text read again with `@` other). Distinct: the Tokens representation alone, no unit command in the body. Repro
/// package-bindings/siunitx_unit_body_package_at_command (2211.02491's `\@eVoverc` shape).
#[test]
fn batchsiunitprescat_unit_body_package_at_command() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_unit_body_package_at_command.tex"
  );
  assert_elements(tex, "ar5iv.sty", (0, 0), &[(
    "p",
    "p1.1",
    r#"<p xml:id="p1.1">a <Math mode="inline" tex="1\text{\,}\mathrm{F/c}" text="1 * foo" xml:id="p1.m1"><XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="1" role="NUMBER">1</XMTok><XMApp class="ltx_unit" meaning="foo" role="ID" xml:id="p1.m1.3"><XMTok meaning="divide" role="MULOP">/</XMTok><XMTok role="UNKNOWN">F</XMTok><XMTok role="UNKNOWN">c</XMTok></XMApp></XMApp></XMath></Math> b <Math mode="inline" tex="\mathrm{kF/c}" text="kilofoo" xml:id="p1.m2"><XMath xml:id="p1.m2.1"><XMApp class="ltx_unit" meaning="kilofoo" role="ID" xml:id="p1.m2.1.1"><XMTok meaning="divide" role="MULOP">/</XMTok><XMTok role="UNKNOWN">kF</XMTok><XMTok role="UNKNOWN">c</XMTok></XMApp></XMath></Math> c <Math mode="inline" tex="{\mathrm{F/c}}^{2}" text="power@(foo, 2)" xml:id="p1.m3"><XMath xml:id="p1.m3.1"><XMApp xml:id="p1.m3.1.1"><XMTok meaning="power" role="SUPERSCRIPTOP" scriptpos="post1"/><XMApp class="ltx_unit" meaning="foo" role="ID" xml:id="p1.m3.1.1.2"><XMTok meaning="divide" role="MULOP">/</XMTok><XMTok role="UNKNOWN">F</XMTok><XMTok role="UNKNOWN">c</XMTok></XMApp><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMath></Math></p>"#,
  )]);
}

/// siunitx v3: a unit body with a free unit command keeps the unit, 0 errors (pdflatex errs 3 times and drops it; row
/// SIUNITFREEUNITERR); the literal path (b) maps every unit; a document's own `\metre` is its own (e). Red: 1 error,
/// b `\ERROR`, e "m". Distinct: the v3 parsed path against the literal path. Repro
/// package-bindings/siunitx_v3_unit_body_units_after_group (2003.10405's `\cmw{\cm\,\ce{H2O}}`).
#[test]
fn batchsiunitprescat_v3_unit_body_units_after_group() {
  if !super::perfect_kernel_batchsiuraw::siunitx_is_read_itself() {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_v3_unit_body_units_after_group.tex"
  );
  assert_elements(tex, "ar5iv.sty", (0, 0), &[(
    "p",
    "p1.1",
    r#"<p xml:id="p1.1">a <Math mode="inline" tex="5\text{\,}\mathrm{\mathrm{c}M\,{}{}\mathord{\mathrm{H}}_{\mathrm{2}}\mathord{\mathrm{O}}}" text="5 * cmw" xml:id="p1.m1"><XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="5" role="NUMBER">5</XMTok><XMApp class="ltx_unit" meaning="cmw" role="ID" xml:id="p1.m1.3"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">cM</XMTok><XMWrap rule="kludge" xml:id="p1.m1.3.3"><XMApp xml:id="p1.m1.3.3.1"><XMTok role="SUBSCRIPTOP" scriptpos="post2"/><XMTok role="ID">H</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp><XMTok role="ID">O</XMTok></XMWrap></XMApp></XMApp></XMath></Math> b <Math mode="inline" tex="\mathrm{cm\,{}{}\mathord{\mathrm{H}}_{\mathrm{2}}\mathord{\mathrm{O}}\,x}" text="cm * H _ 2@O * x" xml:id="p1.m2"><XMath xml:id="p1.m2.1"><XMApp xml:id="p1.m2.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">cm</XMTok><XMWrap rpadding="1.7pt" rule="kludge" xml:id="p1.m2.1.1.3"><XMApp xml:id="p1.m2.1.1.3.1"><XMTok role="SUBSCRIPTOP" scriptpos="post2"/><XMTok role="ID">H</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp><XMTok role="ID">O</XMTok></XMWrap><XMTok role="UNKNOWN">x</XMTok></XMApp></XMath></Math> c <Math mode="inline" tex="7\text{\,}\mathrm{\mathrm{m}Jy}" text="7 * mJy" xml:id="p1.m3"><XMath xml:id="p1.m3.4"><XMApp xml:id="p1.m3.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m3.1"> </XMText><XMTok meaning="7" role="NUMBER">7</XMTok><XMTok class="ltx_unit" meaning="mJy" role="ID">mJy</XMTok></XMApp></XMath></Math> d <Math mode="inline" tex="\mathrm{\mathrm{m}Jy}\text{\,}{\mathrm{s}}^{-1}" text="mJy * power@(second, - 1)" xml:id="p1.m4"><XMath xml:id="p1.m4.4"><XMApp xml:id="p1.m4.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m4.1"> </XMText><XMTok class="ltx_unit" meaning="mJy" role="ID">mJy</XMTok><XMApp xml:id="p1.m4.3"><XMTok meaning="power" role="SUPERSCRIPTOP" scriptpos="post1"/><XMTok class="ltx_unit" meaning="second" role="ID">s</XMTok><XMApp xml:id="p1.m4.3.3"><XMTok fontsize="70%" meaning="minus" role="ADDOP">-</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMApp></XMApp></XMath></Math> e <Math mode="inline" tex="2\text{\,}\mathrm{M\,{}{}\mathord{\mathrm{H}}_{\mathrm{2}}\mathord{\mathrm{O}}}" text="2 * mw" xml:id="p1.m5"><XMath xml:id="p1.m5.4"><XMApp xml:id="p1.m5.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m5.1"> </XMText><XMTok meaning="2" role="NUMBER">2</XMTok><XMApp class="ltx_unit" meaning="mw" role="ID" xml:id="p1.m5.3"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">M</XMTok><XMWrap rule="kludge" xml:id="p1.m5.3.3"><XMApp xml:id="p1.m5.3.3.1"><XMTok role="SUBSCRIPTOP" scriptpos="post2"/><XMTok role="ID">H</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp><XMTok role="ID">O</XMTok></XMWrap></XMApp></XMApp></XMath></Math></p>"#,
  )]);
}

/// siunitx v2: a command with an optional argument defaulting to a unit, and a robust alias of units, as unit
/// bodies: "9 m", "3 s", "km"; "8 km", "mkm" (pdflatex, 0 errors). Red: `\ERROR` (the units typeset as v3's).
/// Distinct: the v2 scope (`\lx@six@literal@units`), one guard for both shapes. Repros
/// package-bindings/siunitx_v2_optional_argument_unit_default, siunitx_v2_robust_unit_alias.
#[test]
fn batchsiunitprescat_v2_unit_command_behind_command() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_v2_optional_argument_unit_default.tex"
  );
  assert_elements(tex, "ar5iv.sty", (0, 0), &[(
    "p",
    "p1.1",
    r#"<p xml:id="p1.1">i <Math mode="inline" tex="9\text{\,}\mathrm{\mathrm{m}}" text="9 * ovu" xml:id="p1.m1"><XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="9" role="NUMBER">9</XMTok><XMTok class="ltx_unit" meaning="ovu" role="ID">m</XMTok></XMApp></XMath></Math> j <Math mode="inline" tex="3\text{\,}\mathrm{s}" text="3 * ovs" xml:id="p1.m2"><XMath xml:id="p1.m2.4"><XMApp xml:id="p1.m2.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m2.1"> </XMText><XMTok meaning="3" role="NUMBER">3</XMTok><XMTok class="ltx_unit" meaning="ovs" role="ID">s</XMTok></XMApp></XMath></Math> k <Math mode="inline" tex="\mathrm{k\mathrm{m}}" text="kiloovu" xml:id="p1.m3"><XMath xml:id="p1.m3.1"><XMTok class="ltx_unit" meaning="kiloovu" role="ID">km</XMTok></XMath></Math></p>"#,
  )]);
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_v2_robust_unit_alias.tex"
  );
  assert_elements(tex, "ar5iv.sty", (0, 0), &[(
    "p",
    "p1.1",
    r#"<p xml:id="p1.1">h <Math mode="inline" tex="8\text{\,}\mathrm{\mathrm{k}\mathrm{m}}" text="8 * rku" xml:id="p1.m1"><XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="8" role="NUMBER">8</XMTok><XMTok class="ltx_unit" meaning="rku" role="ID">km</XMTok></XMApp></XMath></Math> u <Math mode="inline" tex="\mathrm{m\mathrm{k}\mathrm{m}}" text="millirku" xml:id="p1.m2"><XMath xml:id="p1.m2.1"><XMTok class="ltx_unit" meaning="millirku" role="ID">mkm</XMTok></XMath></Math></p>"#,
  )]);
}

/// The binding's built-in units read as siunitx reads its own, spaces ignored (expl3 files: siunitx.sty:50,
/// siunitx-version-1.cfg:16): "c", "eV c−1", "g-mol", "kg-mol", "lb-mol", small-caps "m" (pdflatex); a document's own
/// `\text{ x }` keeps its spaces. Red: base `\text{x}` (the stored string dropped the document's spaces); round 0
/// `\text{ - }`, `\textsc{ m }`, `\text{ $c$ }` (as Perl, KNOWN_PERL_ERRORS #1483). Distinct: the built-in
/// declarations' reading, not a unit body's typesetting. Repro package-bindings/siunitx_builtin_units_read_without_spaces.
#[test]
fn batchsiunitprescat_builtin_units_read_without_spaces() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_builtin_units_read_without_spaces.tex"
  );
  assert_elements(tex, "ar5iv.sty", (0, 0), &[(
    "p",
    "p1.1",
    r#"<p xml:id="p1.1">a <Math mode="inline" tex="\mathrm{\text{$c$}}" text="clight" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMTok class="ltx_unit" font="italic" meaning="clight" role="ID">c</XMTok></XMath></Math> b <Math mode="inline" tex="1\text{\,}\mathrm{eV}\text{\,}{\mathrm{\text{$c$}}}^{-1}" text="1 * electronvolt * power@(clight, - 1)" xml:id="p1.m2"><XMath xml:id="p1.m2.4a"><XMApp xml:id="p1.m2.4a.1"><XMText meaning="times" role="MULOP" xml:id="p1.m2.1"> </XMText><XMTok meaning="1" role="NUMBER">1</XMTok><XMApp xml:id="p1.m2.3"><XMText meaning="times" role="MULOP" xml:id="p1.m2.4"> </XMText><XMTok class="ltx_unit" meaning="electronvolt" role="ID">eV</XMTok><XMApp xml:id="p1.m2.6"><XMTok meaning="power" role="SUPERSCRIPTOP" scriptpos="post1"/><XMTok class="ltx_unit" font="italic" meaning="clight" role="ID">c</XMTok><XMApp xml:id="p1.m2.6.3"><XMTok fontsize="70%" meaning="minus" role="ADDOP">-</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMApp></XMApp></XMApp></XMath></Math> c <Math mode="inline" tex="\mathrm{g\text{-}mol}" text="gmol" xml:id="p1.m3"><XMath xml:id="p1.m3.1"><XMApp class="ltx_unit" meaning="gmol" role="ID" xml:id="p1.m3.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN">g</XMTok><XMText xml:id="p1.m3.1.1.3">-</XMText><XMTok role="UNKNOWN">mol</XMTok></XMApp></XMath></Math> <Math mode="inline" tex="\mathrm{kg\text{-}mol}" text="kgmol" xml:id="p1.m4"><XMath xml:id="p1.m4.1"><XMApp class="ltx_unit" meaning="kgmol" role="ID" xml:id="p1.m4.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN">kg</XMTok><XMText xml:id="p1.m4.1.1.3">-</XMText><XMTok role="UNKNOWN">mol</XMTok></XMApp></XMath></Math> <Math mode="inline" tex="\mathrm{lb\text{-}mol}" text="lbmol" xml:id="p1.m5"><XMath xml:id="p1.m5.1"><XMApp class="ltx_unit" meaning="lbmol" role="ID" xml:id="p1.m5.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN">lb</XMTok><XMText xml:id="p1.m5.1.1.3">-</XMText><XMTok role="UNKNOWN">mol</XMTok></XMApp></XMath></Math> d <Math mode="inline" tex="\mathrm{\textsc{m}}" text="Molar" xml:id="p1.m6"><XMath xml:id="p1.m6.1"><XMText class="ltx_unit" meaning="Molar" role="ID" xml:id="p1.m6.1.1"><text font="smallcaps" xml:id="p1.m6.1.1.1">m</text></XMText></XMath></Math> e <Math mode="inline" tex="\mathrm{\text{ x }}" text="myu" xml:id="p1.m7"><XMath xml:id="p1.m7.1"><XMText class="ltx_unit" meaning="myu" role="ID" xml:id="p1.m7.1.1"> x </XMText></XMath></Math> f</p>"#,
  )]);
}

/// siunitx v3: a free unit command in a unit body is kept as its unit wherever the unit is printed (`\SIlist` three
/// times, `\SIrange` twice, `\per` too), 0 errors; pdflatex errs 12 times and drops them (row SIUNITFREEUNITERR).
/// No-regression guard (base prints the same); it pins the fail-safe after the false Errors of 2305.00635 and
/// 2510.24199. Distinct: the unit printed once per number. Repro
/// package-bindings/siunitx_v3_free_unit_kept_per_printed_unit (2003.10405's shape).
#[test]
fn batchsiunitprescat_v3_free_unit_kept_per_printed_unit() {
  if !super::perfect_kernel_batchsiuraw::siunitx_is_read_itself() {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_v3_free_unit_kept_per_printed_unit.tex"
  );
  assert_elements(tex, "ar5iv.sty", (0, 0), &[(
    "p",
    "p1.1",
    r#"<p xml:id="p1.1">a <Math mode="inline" tex="1\text{\,}\mathrm{\mathrm{c}\mathrm{m}\,\text{H2O}}\text{, }2\text{\,}\mathrm{\mathrm{c}\mathrm{m}\,\text{H2O}}\text{ and }3\text{\,}\mathrm{\mathrm{c}\mathrm{m}\,\text{H2O}}" text="list@(1 * cmw, 2 * cmw, 3 * cmw)" xml:id="p1.m1"><XMath xml:id="p1.m1.4a"><XMDual xml:id="p1.m1.4a.1"><XMApp xml:id="p1.m1.4a.1.1"><XMTok meaning="list"/><XMRef idref="p1.m1.1" xml:id="p1.m1.4a.1.1.2"/><XMRef idref="p1.m1.5" xml:id="p1.m1.4a.1.1.3"/><XMRef idref="p1.m1.9" xml:id="p1.m1.4a.1.1.4"/></XMApp><XMWrap xml:id="p1.m1.4a.1.2"><XMApp xml:id="p1.m1.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.2"> </XMText><XMTok meaning="1" role="NUMBER">1</XMTok><XMApp class="ltx_unit" meaning="cmw" role="ID" xml:id="p1.m1.4"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">cm</XMTok><XMText xml:id="p1.m1.4.3">H2O</XMText></XMApp></XMApp><XMText role="PUNCT" rpadding="0pt" xml:id="p1.m1.4a.1.2.1">, </XMText><XMApp xml:id="p1.m1.5"><XMText meaning="times" role="MULOP" xml:id="p1.m1.6"> </XMText><XMTok meaning="2" role="NUMBER">2</XMTok><XMApp class="ltx_unit" meaning="cmw" role="ID" xml:id="p1.m1.8"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">cm</XMTok><XMText xml:id="p1.m1.8.3">H2O</XMText></XMApp></XMApp><XMText role="PUNCT" rpadding="0pt" xml:id="p1.m1.4a.1.2.2"> and </XMText><XMApp xml:id="p1.m1.9"><XMText meaning="times" role="MULOP" xml:id="p1.m1.10"> </XMText><XMTok meaning="3" role="NUMBER">3</XMTok><XMApp class="ltx_unit" meaning="cmw" role="ID" xml:id="p1.m1.12"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">cm</XMTok><XMText xml:id="p1.m1.12.3">H2O</XMText></XMApp></XMApp></XMWrap></XMDual></XMath></Math> b <Math mode="inline" tex="1\text{\,}\mathrm{\mathrm{c}\mathrm{m}\,\text{H2O}}\text{ to }2\text{\,}\mathrm{\mathrm{c}\mathrm{m}\,\text{H2O}}" text="range@(1 * cmw, 2 * cmw)" xml:id="p1.m2"><XMath xml:id="p1.m2.3"><XMDual xml:id="p1.m2.3.1"><XMApp xml:id="p1.m2.3.1.1"><XMTok meaning="range"/><XMRef idref="p1.m2.1" xml:id="p1.m2.3.1.1.2"/><XMRef idref="p1.m2.5" xml:id="p1.m2.3.1.1.3"/></XMApp><XMWrap xml:id="p1.m2.3.1.2"><XMApp xml:id="p1.m2.1"><XMText meaning="times" role="MULOP" xml:id="p1.m2.2"> </XMText><XMTok meaning="1" role="NUMBER">1</XMTok><XMApp class="ltx_unit" meaning="cmw" role="ID" xml:id="p1.m2.4"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">cm</XMTok><XMText xml:id="p1.m2.4.3">H2O</XMText></XMApp></XMApp><XMText role="PUNCT" rpadding="0pt" xml:id="p1.m2.3.1.2.1"> to </XMText><XMApp xml:id="p1.m2.5"><XMText meaning="times" role="MULOP" xml:id="p1.m2.6"> </XMText><XMTok meaning="2" role="NUMBER">2</XMTok><XMApp class="ltx_unit" meaning="cmw" role="ID" xml:id="p1.m2.8"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">cm</XMTok><XMText xml:id="p1.m2.8.3">H2O</XMText></XMApp></XMApp></XMWrap></XMDual></XMath></Math> c <Math mode="inline" tex="1\text{\,}\mathrm{/\mathrm{m}\,x}" text="1 * pbar" xml:id="p1.m3"><XMath xml:id="p1.m3.4"><XMApp xml:id="p1.m3.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m3.1"> </XMText><XMTok meaning="1" role="NUMBER">1</XMTok><XMApp class="ltx_unit" meaning="pbar" role="ID" xml:id="p1.m3.3"><XMTok meaning="divide" role="MULOP">/</XMTok><XMTok meaning="absent"/><XMApp xml:id="p1.m3.3.3"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">m</XMTok><XMTok role="UNKNOWN">x</XMTok></XMApp></XMApp></XMApp></XMath></Math> d</p>"#,
  )]);
}

/// siunitx's symbolic unit commands `\per`, `\of`, `\tothe`, `\highlight`, defined by the document in the preamble,
/// keep its meaning outside a unit and in a unit body typeset after its unit group (v3: 0 errors, the free `\metre`
/// kept, where pdflatex errs twice; "a 1 PER x b 2 OF y c PER d OFz e Tw"), and a v2 unit body still reads them as
/// units ("1 /m x b PER c Hz", 0 errors), as pdflatex: siunitx defines only a free one, at `\begin{document}`
/// (siunitx.sty:8369-8378). Red: base "/m x", "/", "(z)" (the binding's meanings defined at load); round 1 4 errors
/// (`\per`, `\of` called free). Distinct: the document's meaning of a symbolic command, not a unit command. Repros
/// package-bindings/siunitx_v3_symbolic_command_document_meaning, siunitx_v2_symbolic_command_document_meaning.
#[test]
fn batchsiunitprescat_symbolic_command_document_meaning() {
  if !super::perfect_kernel_batchsiuraw::siunitx_is_read_itself() {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_v3_symbolic_command_document_meaning.tex"
  );
  assert_elements(tex, "ar5iv.sty", (0, 0), &[(
    "p",
    "p1.1",
    r#"<p xml:id="p1.1">a <Math mode="inline" tex="1\text{\,}\mathrm{PER\mathrm{m}\,x}" text="1 * pbar" xml:id="p1.m1"><XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="1" role="NUMBER">1</XMTok><XMApp class="ltx_unit" meaning="pbar" role="ID" xml:id="p1.m1.3"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">PERm</XMTok><XMTok role="UNKNOWN">x</XMTok></XMApp></XMApp></XMath></Math> b <Math mode="inline" tex="2\text{\,}\mathrm{OF\mathrm{m}\,y}" text="2 * obar" xml:id="p1.m2"><XMath xml:id="p1.m2.4"><XMApp xml:id="p1.m2.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m2.1"> </XMText><XMTok meaning="2" role="NUMBER">2</XMTok><XMApp class="ltx_unit" meaning="obar" role="ID" xml:id="p1.m2.3"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">OFm</XMTok><XMTok role="UNKNOWN">y</XMTok></XMApp></XMApp></XMath></Math> c PER d OFz e Tw f <Math mode="inline" tex="3\text{\,}{\mathrm{m}}^{2}" text="3 * power@(meter, 2)" xml:id="p1.m3"><XMath xml:id="p1.m3.4"><XMApp xml:id="p1.m3.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m3.1"> </XMText><XMTok meaning="3" role="NUMBER">3</XMTok><XMApp xml:id="p1.m3.3"><XMTok meaning="power" role="SUPERSCRIPTOP" scriptpos="post1"/><XMTok class="ltx_unit" meaning="meter" role="ID">m</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMApp></XMath></Math> g <Math mode="inline" tex="4\text{\,}\mathrm{m}\text{\,}{\mathrm{s}}^{-1}" text="4 * meter * power@(second, - 1)" xml:id="p1.m4"><XMath xml:id="p1.m4.4a"><XMApp xml:id="p1.m4.4a.1"><XMText meaning="times" role="MULOP" xml:id="p1.m4.1"> </XMText><XMTok meaning="4" role="NUMBER">4</XMTok><XMApp xml:id="p1.m4.3"><XMText meaning="times" role="MULOP" xml:id="p1.m4.4"> </XMText><XMTok class="ltx_unit" meaning="meter" role="ID">m</XMTok><XMApp xml:id="p1.m4.6"><XMTok meaning="power" role="SUPERSCRIPTOP" scriptpos="post1"/><XMTok class="ltx_unit" meaning="second" role="ID">s</XMTok><XMApp xml:id="p1.m4.6.3"><XMTok fontsize="70%" meaning="minus" role="ADDOP">-</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMApp></XMApp></XMApp></XMath></Math> h</p>"#,
  )]);
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_v2_symbolic_command_document_meaning.tex"
  );
  assert_elements(tex, "ar5iv.sty", (0, 0), &[(
    "p",
    "p1.1",
    r#"<p xml:id="p1.1">a <Math mode="inline" tex="1\text{\,}\mathrm{/m\,x}" text="1 * pbar" xml:id="p1.m1"><XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="1" role="NUMBER">1</XMTok><XMApp class="ltx_unit" meaning="pbar" role="ID" xml:id="p1.m1.3"><XMTok meaning="divide" role="MULOP">/</XMTok><XMTok meaning="absent"/><XMApp xml:id="p1.m1.3.3"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN" rpadding="1.7pt">m</XMTok><XMTok role="UNKNOWN">x</XMTok></XMApp></XMApp></XMApp></XMath></Math> b PER c Hz d <Math mode="inline" tex="3\text{\,}\mathrm{m}\text{\,}{\mathrm{s}}^{-1}" text="3 * meter * power@(second, - 1)" xml:id="p1.m2"><XMath xml:id="p1.m2.4a"><XMApp xml:id="p1.m2.4a.1"><XMText meaning="times" role="MULOP" xml:id="p1.m2.1"> </XMText><XMTok meaning="3" role="NUMBER">3</XMTok><XMApp xml:id="p1.m2.3"><XMText meaning="times" role="MULOP" xml:id="p1.m2.4"> </XMText><XMTok class="ltx_unit" meaning="meter" role="ID">m</XMTok><XMApp xml:id="p1.m2.6"><XMTok meaning="power" role="SUPERSCRIPTOP" scriptpos="post1"/><XMTok class="ltx_unit" meaning="second" role="ID">s</XMTok><XMApp xml:id="p1.m2.6.3"><XMTok fontsize="70%" meaning="minus" role="ADDOP">-</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMApp></XMApp></XMApp></XMath></Math> e</p>"#,
  )]);
}
