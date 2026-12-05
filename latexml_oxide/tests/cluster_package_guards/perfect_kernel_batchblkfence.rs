//! Red/green guards for batch BLKFENCE round 2: blkarray's block delimiters drawn as fence columns
//! (`blkarray_sty.rs`, OXIDIZED_DESIGN_DIVERGENCES #771) — a `block*` ignores them, a null delimiter draws none, a
//! nested `block` splits them, the fence cells meet spans, rules and struts — and a fence alone in a cell,
//! `\bordermatrix`'s too, leaves its formula parsed (#1218). Each asserts the whole formula.
use super::perfect_kernel_batch57::{RAW, assert_elements_with};

/// blkarray.sty:896-922: a `block*`'s `\Left`/`\Right` are `\BA@left@warn`/`\BA@right@warn`: no fence, no label, a
/// warning each, as pdflatex prints. Repro alignment-bindings/blkarray_block_star_ignores_its_delimiters.
#[test]
fn blkarray_block_star_ignores_its_delimiters() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_block_star_ignores_its_delimiters.tex"
    ),
    RAW,
    (0, 2),
    &["Left delimiter, (, ignored", "Right delimiter, ], ignored"],
    &[(
      "Math",
      "S0.Ex1.m1",
      r##"<Math mode="display" tex="\begin{array}[]{ccc}x&amp;1&amp;2\\&#10;y&amp;3&amp;4\\&#10;\end{array}" text="Array[[x, 1, 2], [y, 3, 4]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">y</XMTok></XMCell><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
    )],
  );
}

/// `\Left{lab}{.}` and `\Right{.}{bal}` are `\left.`, the null delimiter: the label prints, no fence. An empty one is
/// TeX's "Missing delimiter (. inserted)" (tex.web §1161), the kernel's Warning, recovered as the null delimiter.
/// Repros alignment-bindings/blkarray_null_delimiter_keeps_its_label, blkarray_empty_delimiter_warns.
#[test]
fn blkarray_null_delimiter_keeps_its_label() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_null_delimiter_keeps_its_label.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[(
      "Math",
      "S0.Ex1.m1",
      r##"<Math mode="display" tex="\begin{array}[]{ccc}x&amp;1&amp;2\\&#10;y&amp;3&amp;4\\&#10;z&amp;5&amp;6\\&#10;\end{array}" text="Array[[x, [lab], 1, 2, )@ ], [y, 3, 4], [z, (@ , 5, 6, [bal]]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMText>lab</XMText></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">y</XMTok></XMCell><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">z</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="5" role="NUMBER">5</XMTok></XMCell><XMCell align="center"><XMTok meaning="6" role="NUMBER">6</XMTok></XMCell><XMCell class="ltx_nopad"><XMText>bal</XMText></XMCell></XMRow></XMArray></XMath></Math>"##,
    )],
  );
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_empty_delimiter_warns.tex"
    ),
    RAW,
    (0, 2),
    &[
      "Missing delimiter (. inserted)",
      "Missing delimiter (. inserted)",
    ],
    &[(
      "Math",
      "S0.Ex1.m1",
      r##"<Math mode="display" tex="\begin{array}[]{ccc}x&amp;1&amp;2\\&#10;y&amp;3&amp;4\\&#10;\end{array}" text="Array[[x, [lab], 1, 2, [bal]], [y, 3, 4]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMText>lab</XMText></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMText>bal</XMText></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">y</XMTok></XMCell><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
    )],
  );
}

/// A fence alone in a cell (an XMWrap of one stretchy OPEN/CLOSE and its strut, a side label beside it) is not parsed:
/// the formula is not `ltx_math_unparsed`, blkarray's (2310.17416, 1811.08417, 2307.13112, 1509.06333) nor
/// `\bordermatrix`'s (1811.10792; Perl's is unparsed, OD #1218). Repro
/// math-parse/fence_alone_in_a_cell_leaves_the_formula_parsed.
#[test]
fn fence_alone_in_a_cell_leaves_the_formula_parsed() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/math-parse/fence_alone_in_a_cell_leaves_the_formula_parsed.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[
      (
        "Math",
        "S0.Ex1.m1",
        r##"<Math mode="display" tex="\begin{array}[]{ccc}&amp;a&amp;b\\&#10;x&amp;a+b&amp;\sin x\\&#10;y&amp;3&amp;4\\&#10;\end{array}" text="Array[[, , a, b, ], [x, M, a + b, sine@(x), )@ ], [y, 3, 4]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell/><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">b</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMTok font="italic" role="UNKNOWN">M</XMTok><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMApp><XMTok meaning="plus" role="ADDOP">+</XMTok><XMTok font="italic" role="UNKNOWN">a</XMTok><XMTok font="italic" role="UNKNOWN">b</XMTok></XMApp></XMCell><XMCell align="center"><XMApp><XMTok meaning="sine" role="TRIGFUNCTION">sin</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok></XMApp></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">y</XMTok></XMCell><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.Ex2.m1",
        r##"<Math mode="display" tex="\bordermatrix{&amp;a&amp;b\cr x&amp;1&amp;2\cr y&amp;3&amp;4\cr}" text="Array[[, , a, b, ], [x, (@ , 1, 2, )@ ], [y, 3, 4]]" xml:id="S0.Ex2.m1"><XMath><XMArray><XMRow><XMCell/><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">b</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-6.0pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="13.0pt" height="13.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-6.0pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="13.0pt" height="13.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">y</XMTok></XMCell><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
    ],
  );
}

/// blkarray.sty:228-233: a `block` nested in a fenced block brackets each section apart; a `block*` is spanned
/// (1811.10792). Repro alignment-bindings/blkarray_nested_block_splits_the_fences.
#[test]
fn blkarray_nested_block_splits_the_fences() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_nested_block_splits_the_fences.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[
      (
        "Math",
        "S0.Ex1.m1",
        r##"<Math mode="display" tex="\begin{array}[]{cc}1&amp;2\\&#10;3&amp;4\\&#10;5&amp;6\\&#10;\end{array}" text="Array[[(@ , 1, 2, )@ ], [, 3, 4, ], [(@ , 5, 6, )@ ]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="5" role="NUMBER">5</XMTok></XMCell><XMCell align="center"><XMTok meaning="6" role="NUMBER">6</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.Ex2.m1",
        r##"<Math mode="display" tex="\begin{array}[]{cc}1&amp;2\\&#10;3&amp;4\\&#10;5&amp;6\\&#10;\end{array}" text="Array[[(@ , 1, 2, )@ ], [3, 4], [5, 6]]" xml:id="S0.Ex2.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad" rowspan="3"><XMWrap height="8.4pt" yoffset="-9.6pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="18.0pt" height="18.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="3"><XMWrap height="8.4pt" yoffset="-9.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="18.0pt" height="18.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell></XMRow><XMRow><XMCell align="center"><XMTok meaning="5" role="NUMBER">5</XMTok></XMCell><XMCell align="center"><XMTok meaning="6" role="NUMBER">6</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
    ],
  );
}

/// The fence cells beside a `\BAmulticolumn` over the gap in the block's first row (the fence starts a row lower), a
/// `\BAhline` frame (the rules run through the fence columns) and a one-row last block (its row's `\BA@strut` depth).
/// Repro alignment-bindings/blkarray_fence_cells_meet_spans_rules_and_struts.
#[test]
fn blkarray_fence_cells_meet_spans_rules_and_struts() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/blkarray_fence_cells_meet_spans_rules_and_struts.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[
      (
        "Math",
        "S0.Ex1.m1",
        r##"<Math mode="display" tex="\begin{array}[]{ccc}\lx@intercol\hfil wide\hfil\lx@intercol&amp;2\\&#10;y&amp;3&amp;4\\&#10;\end{array}" text="Array[[w * i * d * e, 2, )@ ], [y, (@ , 3, 4]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell align="center" colspan="3"><XMApp><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok font="italic" role="UNKNOWN">w</XMTok><XMTok font="italic" role="UNKNOWN">i</XMTok><XMTok font="italic" role="UNKNOWN">d</XMTok><XMTok font="italic" role="UNKNOWN">e</XMTok></XMApp></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">y</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.Ex2.m1",
        r##"<Math mode="display" tex="\begin{array}[]{|c|cc|}\hline\cr a&amp;b&amp;c\\&#10;x&amp;1&amp;2\\&#10;y&amp;3&amp;4\\&#10;\hline\cr\end{array}" text="Array[[, , , , ], [a, , b, c, ], [x, (@ , 1, 2, )@ ], [y, 3, 4]]" xml:id="S0.Ex2.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell border="t"/><XMCell border="t" class="ltx_nopad"/><XMCell border="t"/><XMCell border="t"/><XMCell border="t" class="ltx_nopad"/></XMRow><XMRow><XMCell align="center" border="l r"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok font="italic" role="UNKNOWN">b</XMTok></XMCell><XMCell align="center" border="r"><XMTok font="italic" role="UNKNOWN">c</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell align="center" border="l r"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMCell><XMCell border="b" class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center" border="r"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell border="b" class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center" border="b l r"><XMTok font="italic" role="UNKNOWN">y</XMTok></XMCell><XMCell align="center" border="b"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center" border="b r"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.Ex3.m1",
        r##"<Math mode="display" tex="\begin{array}[]{cc}p&amp;q\\&#10;\end{array}" text="Array[[p, [@ , q, ]@ ]]" xml:id="S0.Ex3.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">p</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">[</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">q</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">]</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
    ],
  );
}
