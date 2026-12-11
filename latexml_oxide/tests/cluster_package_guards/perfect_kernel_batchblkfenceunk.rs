//! Red/green guards for batch BLKFENCEUNK: the edge trims of a cell and of a paragraph (Perl trimNodeWhitespace,
//! `Document::trim_node_whitespace`) stop at a formula, as TeX's `\unskip` and paragraph end remove only a trailing
//! glue node (tex.web §1105, §816). They emptied the strut of a stretchy fence the formula ends with, printed
//! "UNKNOWN" (2310.17416 eq. (1), ar5iv issue 473), and the edge spaces of a `\text` in it (OD #1294; Perl alike,
//! KNOWN_PERL_ERRORS #1443). Each asserts whole formulas.
use super::perfect_kernel_batch57::{RAW, assert_elements_with};

/// A blkarray block in an `align` (numbered) and in an `align*` cell (`{(cc)}`): the closing fence `\lx@blkarray@fences`
/// draws is the cell's last token, and its strut keeps its space in the cell's formula and in the equation's. Repros
/// kernel-alignment/blkarray_block_in_align_keeps_its_strut, blkarray_parenthesized_block_in_align_star_keeps_its_strut.
#[test]
fn blkarray_block_in_an_align_cell_keeps_its_strut() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/kernel-alignment/blkarray_block_in_align_keeps_its_strut.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[
      (
        "Math",
        "S0.E1.m2",
        r##"<Math tex="\displaystyle\Gamma=\begin{array}[]{cc}g_{1}&amp;g_{2}\\&#10;\rho_{1}&amp;\rho_{2}\\&#10;\end{array}" text="Gamma = Array[[, g _ 1, g _ 2, ], [[@ , rho _ 1, rho _ 2, ]@ ]]" xml:id="S0.E1.m2"><XMath><XMApp><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok name="Gamma" role="UNKNOWN">Γ</XMTok><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" role="UNKNOWN">g</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMCell><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" role="UNKNOWN">g</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">[</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" name="rho" role="UNKNOWN">ρ</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMCell><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" name="rho" role="UNKNOWN">ρ</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">]</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMApp></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.E1.m1",
        r##"<Math mode="inline" tex="\displaystyle\Gamma=\begin{array}[]{cc}g_{1}&amp;g_{2}\\&#10;\rho_{1}&amp;\rho_{2}\\&#10;\end{array}" text="Gamma = Array[[, g _ 1, g _ 2, ], [[@ , rho _ 1, rho _ 2, ]@ ]]" xml:id="S0.E1.m1"><XMath><XMApp><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok name="Gamma" role="UNKNOWN">Γ</XMTok><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" role="UNKNOWN">g</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMCell><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" role="UNKNOWN">g</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">[</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" name="rho" role="UNKNOWN">ρ</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMCell><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" name="rho" role="UNKNOWN">ρ</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">]</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMApp></XMath></Math>"##,
      ),
    ],
  );
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/kernel-alignment/blkarray_parenthesized_block_in_align_star_keeps_its_strut.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[
      (
        "Math",
        "S0.Ex1.m3",
        r##"<Math tex="\displaystyle x=\begin{array}[]{cc}a&amp;b\\&#10;1&amp;2\\&#10;\end{array}" text="x = Array[[, a, b, ], [(@ , 1, 2, )@ ]]" xml:id="S0.Ex1.m3"><XMath><XMApp><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">b</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMApp></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.Ex1.m2",
        r##"<Math mode="inline" tex="\displaystyle=\begin{array}[]{cc}a&amp;b\\&#10;1&amp;2\\&#10;\end{array}" text="absent = Array[[, a, b, ], [(@ , 1, 2, )@ ]]" xml:id="S0.Ex1.m2"><XMath><XMApp><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok meaning="absent"/><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">b</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMApp></XMath></Math>"##,
      ),
    ],
  );
}

/// plain's `\bordermatrix` in a text cell: its `)` ends the formula, the cell trim emptied its strut (Perl alike,
/// KNOWN_PERL_ERRORS #1443). Repro kernel-alignment/bordermatrix_in_a_tabular_cell_keeps_its_strut.
#[test]
fn bordermatrix_in_a_tabular_cell_keeps_its_strut() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/kernel-alignment/bordermatrix_in_a_tabular_cell_keeps_its_strut.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[(
      "Math",
      "p1.m1",
      r##"<Math mode="inline" tex="\bordermatrix{&amp;x&amp;y\cr a&amp;1&amp;2\cr}" text="Array[[, , x, y, ], [a, (@ , 1, 2, )@ ]]" xml:id="p1.m1"><XMath><XMArray><XMRow><XMCell/><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">y</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="1"><XMWrap height="8.4pt" yoffset="-1.7pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="1"><XMWrap height="8.4pt" yoffset="-1.7pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMath></Math>"##,
    )],
  );
}

/// The paragraph's trim (`ltx:p`, TeX_Paragraph.pool.ltxml:208) stops at the formula that ends it. Repro
/// paragraph-mode/formula_at_a_paragraph_end_keeps_its_strut.
#[test]
fn formula_at_a_paragraph_end_keeps_its_strut() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/paragraph-mode/formula_at_a_paragraph_end_keeps_its_strut.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[(
      "Math",
      "p1.m1",
      r##"<Math mode="inline" tex="\bordermatrix{&amp;x&amp;y\cr a&amp;1&amp;2\cr}" text="Array[[, , x, y, ], [a, (@ , 1, 2, )@ ]]" xml:id="p1.m1"><XMath><XMArray><XMRow><XMCell/><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">y</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="1"><XMWrap height="8.4pt" yoffset="-1.7pt"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="1"><XMWrap height="8.4pt" yoffset="-1.7pt"><XMTok role="CLOSE" stretchy="true">)</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMath></Math>"##,
    )],
  );
}

/// The left and the right trim stop at a formula: `\text{ if }` keeps both spaces at either edge of a cell. Repro
/// kernel-alignment/text_in_a_formula_keeps_its_spaces_at_a_cell_edge.
#[test]
fn text_in_a_formula_keeps_its_spaces_at_a_cell_edge() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/kernel-alignment/text_in_a_formula_keeps_its_spaces_at_a_cell_edge.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[
      (
        "Math",
        "p1.m1",
        r##"<Math mode="inline" tex="x\text{ if }" text="x * [ if ]" xml:id="p1.m1"><XMath><XMApp><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok><XMText> if </XMText></XMApp></XMath></Math>"##,
      ),
      (
        "Math",
        "p1.m2",
        r##"<Math mode="inline" tex="\text{ if }x" text="[ if ] * x" xml:id="p1.m2"><XMath><XMApp><XMTok meaning="times" role="MULOP">⁢</XMTok><XMText> if </XMText><XMTok font="italic" role="UNKNOWN">x</XMTok></XMApp></XMath></Math>"##,
      ),
    ],
  );
}

/// No-regression (the brief asks it): a blockarray block in an `equation`, a `gather` and `\[ \]` is no cell's last
/// formula; its struts are as before the fix. Repro kernel-alignment/blkarray_block_in_single_formula_displays_unchanged.
#[test]
fn blkarray_block_in_single_formula_displays_unchanged() {
  assert_elements_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/kernel-alignment/blkarray_block_in_single_formula_displays_unchanged.tex"
    ),
    RAW,
    (0, 0),
    &[],
    &[
      (
        "Math",
        "S0.E1.m1",
        r##"<Math mode="display" tex="\Gamma=\begin{array}[]{cc}g_{1}&amp;g_{2}\\&#10;\rho_{1}&amp;\rho_{2}\\&#10;\end{array}" text="Gamma = Array[[, g _ 1, g _ 2, ], [[@ , rho _ 1, rho _ 2, ]@ ]]" xml:id="S0.E1.m1"><XMath><XMApp><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok name="Gamma" role="UNKNOWN">Γ</XMTok><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" role="UNKNOWN">g</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMCell><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" role="UNKNOWN">g</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">[</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" name="rho" role="UNKNOWN">ρ</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMCell><XMCell align="center"><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post5"/><XMTok font="italic" name="rho" role="UNKNOWN">ρ</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">]</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMApp></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.E2.m1",
        r##"<Math mode="display" tex="\displaystyle\begin{array}[]{cc}a&amp;b\\&#10;1&amp;2\\&#10;\end{array}" text="Array[[, a, b, ], [[@ , 1, 2, ]@ ]]" xml:id="S0.E2.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">b</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="OPEN" stretchy="true">[</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad"><XMWrap height="8.4pt" yoffset="2.4pt"><XMTok role="CLOSE" stretchy="true">]</XMTok><XMTok depth="6.0pt" height="6.0pt"> </XMTok></XMWrap></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
      (
        "Math",
        "S0.Ex1.m1",
        r##"<Math mode="display" tex="\begin{array}[]{cc}a&amp;b\\&#10;1&amp;2\\&#10;3&amp;4\\&#10;\end{array}" text="Array[[, a, b, ], [[@ , 1, 2, ]@ ], [3, 4]]" xml:id="S0.Ex1.m1"><XMath><XMArray role="ARRAY" vattach="middle"><XMRow><XMCell class="ltx_nopad"/><XMCell align="center"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMCell><XMCell align="center"><XMTok font="italic" role="UNKNOWN">b</XMTok></XMCell><XMCell class="ltx_nopad"/></XMRow><XMRow><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="OPEN" stretchy="true">[</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell><XMCell align="center"><XMTok meaning="1" role="NUMBER">1</XMTok></XMCell><XMCell align="center"><XMTok meaning="2" role="NUMBER">2</XMTok></XMCell><XMCell class="ltx_nopad" rowspan="2"><XMWrap height="8.4pt" yoffset="-3.6pt"><XMTok role="CLOSE" stretchy="true">]</XMTok><XMTok depth="12.0pt" height="12.0pt"> </XMTok></XMWrap></XMCell></XMRow><XMRow><XMCell align="center"><XMTok meaning="3" role="NUMBER">3</XMTok></XMCell><XMCell align="center"><XMTok meaning="4" role="NUMBER">4</XMTok></XMCell></XMRow></XMArray></XMath></Math>"##,
      ),
    ],
  );
}
