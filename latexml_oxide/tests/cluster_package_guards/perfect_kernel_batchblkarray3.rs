//! Red/green guards for batch BLKARRAY3 (`blkarray_sty.rs`): a blockarray's own preamble delimiters fence its rows, in
//! math and in text, with the glyph `\left` draws; a fence every row of its block spans stands beside the spanning cell
//! with its label; `\BAenum` numbers the rows, rule rows too. Each asserts the whole formula or table, and the document
//! is schema-valid.
use super::perfect_kernel_batch57::{RAW, assert_elements_with};

/// blkarray.sty:203-237, :1998-2003: `\begin{blockarray}{(cc)}`'s delimiters fence the rows no inner `block` takes, as
/// an outermost block's; a nested `block` splits them (`{\{ccc\}}` around a `c(cc)` block). A text blockarray's cells
/// are text (:1125-1131), its fences formulas of their own. Repro
/// alignment-bindings/blkarray_blockarray_preamble_delimiters.
#[test]
fn blkarray_blockarray_preamble_delimiters_fence_its_rows() {
  let xml = assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_blockarray_preamble_delimiters.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[
      (
        "Math",
        "S0.Ex1.m1",
        r##"<Math mode="display" tex="\begin{array}[]{(cc)}1&amp;2\\&#10;3&amp;4\\&#10;\end{array}" text="Array[[(@ , 1, 2, )@ ], [3, 4]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.Ex2.m1",
        r##"<Math mode="display" tex="\begin{array}[]{\{ccc\}}1&amp;2&amp;3\\&#10;4&amp;5&amp;6\\&#10;7&amp;8&amp;9\\&#10;10&amp;11&amp;12\\&#10;\end{array}" text="Array[[{@ , 1, , 2, 3, }@ ], [, 4, (@ , 5, 6, )@ ], [, 7, 8, 9], [{@ , 10, , 11, 12, }@ ]]" xml:id="S0.Ex2.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">{</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">}</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="5" role="NUMBER">5</XMTok></XMCell><XMCell align="center"><XMTok meaning="6" role="NUMBER">6</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok meaning="7" role="NUMBER">7</XMTok></XMCell><XMCell align="center"><XMTok meaning="8" role="NUMBER">8</XMTok></XMCell><XMCell align="center"><XMTok meaning="9" role="NUMBER">9</XMTok></XMCell></XMRow><XMRow><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">{</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="10" role="NUMBER">10</XMTok></XMCell><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok meaning="11" role="NUMBER">11</XMTok></XMCell><XMCell align="center"><XMTok meaning="12" role="NUMBER">12</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">}</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
    ],
  );
  // the text blockarray, its paragraph's
  latexml::util::test::assert_element(
    &xml,
    "p",
    &[],
    r##"<p>Text <tabular vattach="middle"><tbody><tr><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\left[" text="[@ " xml:id="p1.m1"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">[</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td><td align="center" border="r">a</td><td align="center">b</td><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\right]" text="]@ " xml:id="p1.m2"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">]</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td></tr><tr><td align="center" border="r">c</td><td align="center">d</td></tr></tbody></tabular> after.</p>"##,
  );
}

/// blkarray.sty:1556-1566: where every row of a block spans a fence's gap (`\BAmulticolumn`), TeX draws the fence and
/// its label over the spanning cell; they stand beside it, before an open fence, after a close one. A block with a row
/// free of the span keeps its fence from that row down. Repro alignment-bindings/blkarray_spanned_fence_keeps_its_label.
#[test]
fn blkarray_spanned_fence_keeps_its_label() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_spanned_fence_keeps_its_label.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[
      (
        "Math",
        "S0.Ex1.m1",
        r##"<Math mode="display" tex="\begin{array}[]{ccc}\lx@intercol\hfil wide\hfil\lx@intercol\\&#10;\end{array}" text="Array[[[Lbl], w * i * d * e, )@ ]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"><XMText>Lbl</XMText><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center" colspan="3"><XMApp><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok font="italic" role="UNKNOWN">w</XMTok><XMTok font="italic" role="UNKNOWN">i</XMTok><XMTok font="italic" role="UNKNOWN">d</XMTok><XMTok font="italic" role="UNKNOWN">e</XMTok></XMApp></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.Ex2.m1",
        r##"<Math mode="display" tex="\begin{array}[]{ccc}\lx@intercol\hfil all\hfil\lx@intercol\\&#10;\lx@intercol\hfil xy\hfil\lx@intercol&amp;z\\&#10;\end{array}" text="Array[[(@ , a * l * l, )@ ], [x * y, z]]" xml:id="S0.Ex2.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center" colspan="3"><XMApp><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok font="italic" role="UNKNOWN">a</XMTok><XMTok font="italic" role="UNKNOWN">l</XMTok><XMTok font="italic" role="UNKNOWN">l</XMTok></XMApp></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap><XMText>Rbl</XMText></XMCell></XMRow><XMRow><XMCell align="center" colspan="2"><XMApp><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok><XMTok font="italic" role="UNKNOWN">y</XMTok></XMApp></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">z</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.Ex3.m1",
        r##"<Math mode="display" tex="\begin{array}[]{ccc}\lx@intercol\hfil wide\hfil\lx@intercol&amp;z\\&#10;x&amp;1&amp;2\\&#10;\end{array}" text="Array[[w * i * d * e, z, )@ ], [x, [Lbl], 1, 2]]" xml:id="S0.Ex3.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell align="center" colspan="3"><XMApp><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok font="italic" role="UNKNOWN">w</XMTok><XMTok font="italic" role="UNKNOWN">i</XMTok><XMTok font="italic" role="UNKNOWN">d</XMTok><XMTok font="italic" role="UNKNOWN">e</XMTok></XMApp></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">z</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMCell><XMCell class="ltx_nopad"><XMText>Lbl</XMText><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
    ],
  );
}

/// blkarray.sty:2007-2012: `\BAenum` is a `!` column's text, the row's number in a 2em box; every row of the
/// blockarray counts, a block's too (`\BA@row`, :1140-1141), in math and in text. Repro
/// alignment-bindings/blkarray_baenum_numbers_the_rows.
#[test]
fn blkarray_baenum_numbers_the_rows() {
  let xml = assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_baenum_numbers_the_rows.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[
      (
        "Math",
        "S0.Ex1.m1",
        r##"<Math mode="display" tex="\begin{array}[]{\BAenum!{.\quad}cc}{}\hbox to20.00003pt{\hfil 1}.\quad\lx@intercol\hfil a&amp;b\\&#10;{}\hbox to20.00003pt{\hfil 2}.\quad\lx@intercol\hfil c&amp;d\\&#10;\end{array}" text="Array[[fragments@([ 1], a), b], [fragments@([ 2], c), d]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell align="center"><XMDual><XMApp><XMTok meaning="fragments"/><XMRef idref="S0.Ex1.m1.1"/><XMRef idref="S0.Ex1.m1.3"/></XMApp><XMWrap><XMDual xml:id="S0.Ex1.m1.1"><XMRef idref="S0.Ex1.m1.2"/><XMWrap><XMText width="20.0pt" xml:id="S0.Ex1.m1.2"> 1</XMText><XMTok role="PERIOD">.</XMTok></XMWrap></XMDual><XMHint name="quad" role="PUNCT" width="10pt"/><XMTok font="italic" role="UNKNOWN" xml:id="S0.Ex1.m1.3">a</XMTok></XMWrap></XMDual></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">b</XMTok></XMCell></XMRow><XMRow><XMCell align="center"><XMDual><XMApp><XMTok meaning="fragments"/><XMRef idref="S0.Ex1.m1.4"/><XMRef idref="S0.Ex1.m1.6"/></XMApp><XMWrap><XMDual xml:id="S0.Ex1.m1.4"><XMRef idref="S0.Ex1.m1.5"/><XMWrap><XMText width="20.0pt" xml:id="S0.Ex1.m1.5"> 2</XMText><XMTok role="PERIOD">.</XMTok></XMWrap></XMDual><XMHint name="quad" role="PUNCT" width="10pt"/><XMTok font="italic" role="UNKNOWN" xml:id="S0.Ex1.m1.6">c</XMTok></XMWrap></XMDual></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">d</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.Ex2.m1",
        r##"<Math mode="display" tex="\begin{array}[]{\BAenum!{.\quad}cc}{}\hbox to20.00003pt{\hfil 1}.\quad\lx@intercol\hfil a&amp;b\\&#10;{}\hbox to20.00003pt{\hfil 2}.\quad\lx@intercol\hfil c&amp;d\\&#10;{}\hbox to20.00003pt{\hfil 3}.\quad\lx@intercol\hfil e&amp;f\\&#10;{}\hbox to20.00003pt{\hfil 4}.\quad\lx@intercol\hfil g&amp;h\\&#10;\end{array}" text="Array[[, fragments@([ 1], a), b, ], [(@ , fragments@([ 2], c), d, )@ ], [fragments@([ 3], e), f], [, fragments@([ 4], g), h, ]]" xml:id="S0.Ex2.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMDual><XMApp><XMTok meaning="fragments"/><XMRef idref="S0.Ex2.m1.1"/><XMRef idref="S0.Ex2.m1.3"/></XMApp><XMWrap><XMDual xml:id="S0.Ex2.m1.1"><XMRef idref="S0.Ex2.m1.2"/><XMWrap><XMText width="20.0pt" xml:id="S0.Ex2.m1.2"> 1</XMText><XMTok role="PERIOD">.</XMTok></XMWrap></XMDual><XMHint name="quad" role="PUNCT" width="10pt"/><XMTok font="italic" role="UNKNOWN" xml:id="S0.Ex2.m1.3">a</XMTok></XMWrap></XMDual></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">b</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMDual><XMApp><XMTok meaning="fragments"/><XMRef idref="S0.Ex2.m1.4"/><XMRef idref="S0.Ex2.m1.6"/></XMApp><XMWrap><XMDual xml:id="S0.Ex2.m1.4"><XMRef idref="S0.Ex2.m1.5"/><XMWrap><XMText width="20.0pt" xml:id="S0.Ex2.m1.5"> 2</XMText><XMTok role="PERIOD">.</XMTok></XMWrap></XMDual><XMHint name="quad" role="PUNCT" width="10pt"/><XMTok font="italic" role="UNKNOWN" xml:id="S0.Ex2.m1.6">c</XMTok></XMWrap></XMDual></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">d</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMDual><XMApp><XMTok meaning="fragments"/><XMRef idref="S0.Ex2.m1.7"/><XMRef idref="S0.Ex2.m1.9"/></XMApp><XMWrap><XMDual xml:id="S0.Ex2.m1.7"><XMRef idref="S0.Ex2.m1.8"/><XMWrap><XMText width="20.0pt" xml:id="S0.Ex2.m1.8"> 3</XMText><XMTok role="PERIOD">.</XMTok></XMWrap></XMDual><XMHint name="quad" role="PUNCT" width="10pt"/><XMTok font="italic" role="UNKNOWN" xml:id="S0.Ex2.m1.9">e</XMTok></XMWrap></XMDual></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">f</XMTok></XMCell></XMRow><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMDual><XMApp><XMTok meaning="fragments"/><XMRef idref="S0.Ex2.m1.10"/><XMRef idref="S0.Ex2.m1.12"/></XMApp><XMWrap><XMDual xml:id="S0.Ex2.m1.10"><XMRef idref="S0.Ex2.m1.11"/><XMWrap><XMText width="20.0pt" xml:id="S0.Ex2.m1.11"> 4</XMText><XMTok role="PERIOD">.</XMTok></XMWrap></XMDual><XMHint name="quad" role="PUNCT" width="10pt"/><XMTok font="italic" role="UNKNOWN" xml:id="S0.Ex2.m1.12">g</XMTok></XMWrap></XMDual></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">h</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow></XMArray></XMath></Math>"##,
      ),
    ],
  );
  // the text blockarray, its paragraph's
  latexml::util::test::assert_element(
    &xml,
    "p",
    &[],
    r##"<p>Text <tabular class="ltx_guessed_headers" vattach="middle"><tbody><tr><td align="center" class="ltx_nopad_l" thead="row"><text width="20.0pt">1</text>:  a</td><td align="center">b</td></tr><tr><td align="center" class="ltx_nopad_l" thead="row"><text width="20.0pt">2</text>:  c</td><td align="center">d</td></tr></tbody></tabular> after.</p>"##,
  );
}

/// blkarray.sty:704, :1140-1141, :2057-2091: `\BAenum`'s number is blkarray's row count, which every `\cr` advances:
/// the `\omit…\cr` row of a `\BAhline` (a `\BAhline\BAhline` pair is one) or `\BAhhline` (`~` columns too) counts, an
/// `\hline` or `\BAnoalign` does not; a nested blockarray counts its own, the enclosing count restored after it
/// (:1160-1161, :1270); a `\BAhline` in a `tabular` nested in a cell counts in neither (G). Each paragraph and the
/// display are one case. Repro
/// alignment-bindings/blkarray_baenum_counts_rule_rows.
#[test]
fn blkarray_baenum_counts_rule_rows() {
  let xml = assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_baenum_counts_rule_rows.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[(
      "Math",
      "S0.Ex1.m1",
      r##"<Math mode="display" tex="\begin{array}[]{\BAenum!{.\quad}cc}{}\hbox to20.00003pt{\hfil 1}.\quad\lx@intercol\hfil a&amp;b\\&#10;c&amp;d\\&#10;\hline\cr e&amp;f\\&#10;{}\hbox to20.00003pt{\hfil 5}.\quad\lx@intercol\hfil g&amp;h\end{array}" text="Array[[, fragments@([ 1], a), b, ], [(@ , c, d, )@ ], [, ], [e, f], [, fragments@([ 5], g), h, ]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMDual><XMApp><XMTok meaning="fragments"/><XMRef idref="S0.Ex1.m1.1"/><XMRef idref="S0.Ex1.m1.3"/></XMApp><XMWrap><XMDual xml:id="S0.Ex1.m1.1"><XMRef idref="S0.Ex1.m1.2"/><XMWrap><XMText width="20.0pt" xml:id="S0.Ex1.m1.2"> 1</XMText><XMTok role="PERIOD">.</XMTok></XMWrap></XMDual><XMHint name="quad" role="PUNCT" width="10pt"/><XMTok font="italic" role="UNKNOWN" xml:id="S0.Ex1.m1.3">a</XMTok></XMWrap></XMDual></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">b</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell class="ltx_nopad" rowspan="3"><XMWrap height="8.4pt" yoffset="-9.6pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="18.0pt" height="18.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">c</XMTok></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">d</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="3"><XMWrap height="8.4pt" yoffset="-9.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="18.0pt" height="18.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell border="t"/><XMCell border="t"/></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">e</XMTok></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">f</XMTok></XMCell></XMRow><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMDual><XMApp><XMTok meaning="fragments"/><XMRef idref="S0.Ex1.m1.4"/><XMRef idref="S0.Ex1.m1.6"/></XMApp><XMWrap><XMDual xml:id="S0.Ex1.m1.4"><XMRef idref="S0.Ex1.m1.5"/><XMWrap><XMText width="20.0pt" xml:id="S0.Ex1.m1.5"> 5</XMText><XMTok role="PERIOD">.</XMTok></XMWrap></XMDual><XMHint name="quad" role="PUNCT" width="10pt"/><XMTok font="italic" role="UNKNOWN" xml:id="S0.Ex1.m1.6">g</XMTok></XMWrap></XMDual></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">h</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow></XMArray></XMath></Math>"##,
    )],
  );
  let paragraphs = latexml::util::test::xml_elements(&xml, "p", &[]);
  let expected: Vec<String> = [
    r##"<p>A <tabular class="ltx_guessed_headers" vattach="middle"><thead><tr><td align="left" class="ltx_nopad_l" thead="column row"><text width="20.0pt">1</text>.   a1</td><td align="left" thead="column">x</td></tr></thead><tbody><tr><td align="left" border="t" class="ltx_nopad_l" thead="row"><text width="20.0pt">3</text>.   a2</td><td align="left" border="t">x</td></tr><tr><td align="left" class="ltx_nopad_l" colspan="2" thead="row">middle words</td></tr><tr><td align="left" class="ltx_nopad_l" thead="row"><text width="20.0pt">4</text>.   a3</td><td align="left">x</td></tr></tbody></tabular></p>"##,
    r##"<p>B <tabular class="ltx_guessed_headers" vattach="middle"><thead><tr><td align="left" class="ltx_nopad_l" thead="column"><text width="20.0pt">1</text>.   b1</td><td align="left" thead="column">x</td></tr></thead><tbody><tr><td align="left" border="t" class="ltx_nopad_l"><text width="20.0pt">2</text>.   b2</td><td align="left" border="t">x</td></tr><tr><td align="left" border="t" class="ltx_nopad_l" cssstyle="padding-bottom: 4.0pt"><text width="20.0pt">4</text>.   b3</td><td align="left" border="t" cssstyle="padding-bottom: 4.0pt">x</td></tr><tr><td align="left" class="ltx_nopad_l"><text width="20.0pt">5</text>.   b4</td><td align="left">x</td></tr></tbody></tabular></p>"##,
    r##"<p>C <tabular class="ltx_guessed_headers" vattach="middle"><thead><tr><td align="left" class="ltx_nopad_l" thead="column"><text width="20.0pt">1</text>.   c1</td><td align="left" thead="column">x</td></tr></thead><tbody><tr><td align="left" border="tt" class="ltx_nopad_l"><text width="20.0pt">3</text>.   c2</td><td align="left" border="tt">x</td></tr><tr><td align="left" border="ttt" class="ltx_nopad_l"><text width="20.0pt">6</text>.   c3</td><td align="left" border="ttt">x</td></tr><tr><td align="left" border="tt" class="ltx_nopad_l"><text width="20.0pt">7</text>.   c4</td><td align="left" border="tt">x</td></tr></tbody></tabular></p>"##,
    r##"<p>D <tabular class="ltx_guessed_headers" vattach="middle"><thead><tr><td align="left" class="ltx_nopad_l" thead="column"><text width="20.0pt">1</text>.   d1</td><td align="left" thead="column">x</td></tr></thead><tbody><tr><td align="left" class="ltx_nopad_l"><text width="20.0pt">3</text>.   d2</td><td align="left" border="t">x</td></tr><tr><td align="left" class="ltx_nopad_l"><text width="20.0pt">5</text>.   d3</td><td align="left">x</td></tr></tbody></tabular></p>"##,
    r##"<p>E <tabular vattach="middle"><tbody><tr><td align="left" border="t" class="ltx_nopad_l"><text width="20.0pt">2</text>.   e1</td><td align="left" border="t">x</td></tr><tr><td align="left" border="b" class="ltx_nopad_l"><text width="20.0pt">3</text>.   e2</td><td align="left" border="b">x</td></tr></tbody></tabular></p>"##,
    r##"<p>F <tabular vattach="middle"><tbody><tr><td align="left" class="ltx_nopad_l"><text width="20.0pt">1</text>.   f1</td><td align="left"><tabular vattach="middle"><tr><td align="left">y</td><td align="left">y</td></tr><tr><td align="left" border="t">y</td><td align="left" border="t">y</td></tr></tabular></td></tr><tr><td align="left" class="ltx_nopad_l"><text width="20.0pt">2</text>.   f2</td><td align="left">x</td></tr></tbody></tabular> after, 0.</p>"##,
    r##"<p>G <tabular class="ltx_guessed_headers" vattach="middle"><thead><tr><td align="left" class="ltx_nopad_l" thead="column row"><text width="20.0pt">1</text>.   g1</td><td align="left" thead="column"><tabular vattach="middle"><tr><td align="left">t</td><td align="left">t</td></tr><tr><td align="left" border="t">u</td><td align="left" border="t">u</td></tr></tabular></td></tr></thead><tbody><tr><td align="left" class="ltx_nopad_l" thead="row"><text width="20.0pt">2</text>.   g2</td><td align="left">x</td></tr><tr><td align="left" class="ltx_nopad_l" thead="row"><text width="20.0pt">3</text>.   g3</td><td align="left">x</td></tr></tbody></tabular></p>"##,
  ]
    .into_iter()
    .map(latexml::util::test::normalize_markup)
    .collect();
  assert!(
    paragraphs == expected,
    "--- found:\n{}\n--- expected:\n{}",
    paragraphs.join("\n"),
    expected.join("\n")
  );
}

/// blkarray.sty:2057-2091: a document that makes `\hline` blkarray's `\BAhline` (`\let`: `\hline\hline` is the pair;
/// `\renewcommand`: two rule rows) or `\cline` its `\BAhhline` still gets its rules and numbers, the rules drawn with the
/// kernel's `\hline`/`\cline` as copied at load. Distinct from `blkarray_baenum_counts_rule_rows`: there the rule
/// commands are the package's own; here the document rebinds the kernel's names to them (round 1: a self-call, Fatal).
/// Repro alignment-bindings/blkarray_bahline_as_hline.
#[test]
fn blkarray_bahline_as_hline() {
  let xml = assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_bahline_as_hline.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[],
  );
  let paragraphs = latexml::util::test::xml_elements(&xml, "p", &[]);
  let expected: Vec<String> = [
    r##"<p>A <tabular class="ltx_guessed_headers" vattach="middle"><thead><tr><td align="left" class="ltx_nopad_l" thead="column"><text width="20.0pt">1</text>.   a1</td><td align="left" thead="column">x</td></tr></thead><tbody><tr><td align="left" border="tt" class="ltx_nopad_l"><text width="20.0pt">3</text>.   a2</td><td align="left" border="tt">x</td></tr><tr><td align="left" class="ltx_nopad_l"><text width="20.0pt">4</text>.   a3</td><td align="left">x</td></tr></tbody></tabular></p>"##,
    r##"<p>B <tabular class="ltx_guessed_headers" vattach="middle"><thead><tr><td align="left" class="ltx_nopad_l" thead="column"><text width="20.0pt">1</text>.   b1</td><td align="left" thead="column">x</td></tr></thead><tbody><tr><td align="left" border="tt" class="ltx_nopad_l"><text width="20.0pt">4</text>.   b2</td><td align="left" border="tt">x</td></tr><tr><td align="left" class="ltx_nopad_l"><text width="20.0pt">5</text>.   b3</td><td align="left">x</td></tr></tbody></tabular></p>"##,
    r##"<p>C <tabular class="ltx_guessed_headers" vattach="middle"><thead><tr><td align="left" class="ltx_nopad_l" thead="column"><text width="20.0pt">1</text>.   c1</td><td align="left" thead="column">x</td></tr></thead><tbody><tr><td align="left" border="t" class="ltx_nopad_l"><text width="20.0pt">3</text>.   c2</td><td align="left">x</td></tr><tr><td align="left" class="ltx_nopad_l"><text width="20.0pt">4</text>.   c3</td><td align="left">x</td></tr></tbody></tabular></p>"##,
  ]
    .into_iter()
    .map(latexml::util::test::normalize_markup)
    .collect();
  assert!(
    paragraphs == expected,
    "--- found:\n{}\n--- expected:\n{}",
    paragraphs.join("\n"),
    expected.join("\n")
  );
}

/// blkarray.sty:1558, :1564: a fence is `$\left#2…$`, drawn in math in a text blockarray too, so its glyph is the one
/// `\left` draws (`tex_math::left_delimiter_glyph`): `|` a bar, `<`/`>` angle brackets, `\lgroup`, `\rmoustache`; in
/// text and in math. Repro alignment-bindings/blkarray_fence_glyph_is_lefts.
#[test]
fn blkarray_fence_glyph_is_lefts() {
  let xml = assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_fence_glyph_is_lefts.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[],
  );
  let paragraphs = latexml::util::test::xml_elements(&xml, "p", &[]);
  let expected: Vec<String> = [
    r##"<p>Text <tabular vattach="middle"><tbody><tr><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\left|" text="|@ " xml:id="p1.m1"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">|</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td><td align="center">a</td><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\right|" text="|@ " xml:id="p1.m2"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">|</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td></tr><tr><td align="center">c</td></tr></tbody></tabular><tabular vattach="middle"><tbody><tr><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\left&lt;" text="⟨@ " xml:id="p1.m3"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">⟨</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td><td align="center">a</td><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\right&gt;" text="⟩@ " xml:id="p1.m4"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">⟩</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td></tr><tr><td align="center">c</td></tr></tbody></tabular><tabular vattach="middle"><tbody><tr><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\left\backslash" text="\@ " xml:id="p1.m5"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">\</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td><td align="center">a</td><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\right/" text="/@ " xml:id="p1.m6"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">/</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td></tr><tr><td align="center">c</td></tr></tbody></tabular><tabular vattach="middle"><tbody><tr><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\left\lgroup" text="⟮@ " xml:id="p1.m7"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">⟮</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td><td align="center">a</td><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\right\rmoustache" text="⎱@ " xml:id="p1.m8"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">⎱</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td></tr><tr><td align="center">c</td></tr></tbody></tabular><tabular vattach="middle"><tbody><tr><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\left\{" text="{@ " xml:id="p1.m9"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">{</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td><td align="center">a</td><td class="ltx_nopad" rowspan="2"><Math mode="inline" tex="\right(" text="(@ " xml:id="p1.m10"><XMath><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">(</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMath></Math></td></tr><tr><td align="center">c</td></tr></tbody></tabular></p>"##,
    r##"<p>Math <Math mode="inline" tex="\begin{array}[]{\Left{}{|}c\Right{|}{}}a\\&#10;c\end{array}" text="Array[[|@ , a, |@ ], [c]]" xml:id="p2.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">|</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">|</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">c</XMTok></XMCell></XMRow></XMArray></XMath></Math><Math mode="inline" tex="\begin{array}[]{\Left{}{&lt;}c\Right{&gt;}{}}a\\&#10;c\end{array}" text="Array[[⟨@ , a, ⟩@ ], [c]]" xml:id="p2.m2"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">⟨</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">⟩</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">c</XMTok></XMCell></XMRow></XMArray></XMath></Math><Math mode="inline" tex="\begin{array}[]{\Left{}{\backslash}c\Right{/}{}}a\\&#10;c\end{array}" text="Array[[\@ , a, /@ ], [c]]" xml:id="p2.m3"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">\</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">/</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">c</XMTok></XMCell></XMRow></XMArray></XMath></Math><Math mode="inline" tex="\begin{array}[]{\Left{}{\lgroup}c\Right{\rmoustache}{}}a\\&#10;c\end{array}" text="Array[[⟮@ , a, ⎱@ ], [c]]" xml:id="p2.m4"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">⟮</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">⎱</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">c</XMTok></XMCell></XMRow></XMArray></XMath></Math><Math mode="inline" tex="\begin{array}[]{\Left{}{\{}c\Right{(}{}}a\\&#10;c\end{array}" text="Array[[{@ , a, (@ ], [c]]" xml:id="p2.m5"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">{</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">(</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">c</XMTok></XMCell></XMRow></XMArray></XMath></Math></p>"##,
  ]
    .into_iter()
    .map(latexml::util::test::normalize_markup)
    .collect();
  assert!(
    paragraphs == expected,
    "--- found:\n{}\n--- expected:\n{}",
    paragraphs.join("\n"),
    expected.join("\n")
  );
}
