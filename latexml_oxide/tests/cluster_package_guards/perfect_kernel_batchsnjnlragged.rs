//! Red/green guards for SNJNLRAGGED: sn-jnl.cls redefines `\raggedleft`/`\raggedright` as bare skip settings, without
//! latex.ltx's `\let\\\@centercr`, so a `>{\raggedleft}p{…}` last column's `\\` ends the row.
use super::perfect_kernel_batch57::assert_elements;

/// sn-jnl.cls :442-443 (1802.08831's copy; 2412.01641's :424-425): a ragged last column (`>{…}`, the cell's body, a
/// `\multicolumn`'s) keeps `\\` as the row's end, and the cell its alignment; the kernel's `\raggedleft` merged two
/// rows per table (5 errors here; 76 in 2408.07095). Repro class-bindings/snjnl_ragged_cell_keeps_row_end.
#[test]
fn snjnl_ragged_cell_keeps_row_end() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/snjnl_ragged_cell_keeps_row_end.tex"
  );
  assert_elements(tex, "ar5iv.sty", (0, 0), &[
    (
      "tabular",
      "S1.p1.1.1",
      r#"<tabular class="ltx_guessed_headers" vattach="middle" xml:id="S1.p1.1.1"><thead><tr xml:id="S1.p1.1.1.1"><td align="left" border="tt" thead="column row" xml:id="S1.p1.1.1.1.1">Name</td><td align="left" border="tt" thead="column" vattach="top" xml:id="S1.p1.1.1.1.2"><inline-block vattach="top" width="56.9pt" xml:id="S1.p1.1.1.1.2.1"><p class="ltx_align_right" xml:id="S1.p1.1.1.1.2.1.1">Value</p></inline-block></td></tr></thead><tbody><tr xml:id="S1.p1.1.1.2"><td align="left" border="t" thead="row" xml:id="S1.p1.1.1.2.1">alpha</td><td align="left" border="t" vattach="top" xml:id="S1.p1.1.1.2.2"><inline-block vattach="top" width="56.9pt" xml:id="S1.p1.1.1.2.2.1"><p class="ltx_align_right" xml:id="S1.p1.1.1.2.2.1.1">1.00</p></inline-block></td></tr><tr xml:id="S1.p1.1.1.3"><td align="left" border="b" thead="row" xml:id="S1.p1.1.1.3.1">beta</td><td align="left" border="b" vattach="top" xml:id="S1.p1.1.1.3.2"><inline-block vattach="top" width="56.9pt" xml:id="S1.p1.1.1.3.2.1"><p class="ltx_align_right" xml:id="S1.p1.1.1.3.2.1.1">22.5</p></inline-block></td></tr></tbody></tabular>"#,
    ),
    (
      "tabular",
      "S1.p2.1.1",
      r#"<tabular class="ltx_guessed_headers" vattach="middle" xml:id="S1.p2.1.1"><tbody><tr xml:id="S1.p2.1.1.1"><td align="left" thead="row" xml:id="S1.p2.1.1.1.1">gamma</td><td align="left" vattach="top" xml:id="S1.p2.1.1.1.2"><inline-block vattach="top" width="56.9pt" xml:id="S1.p2.1.1.1.2.1"><p class="ltx_align_left" xml:id="S1.p2.1.1.1.2.1.1">3</p></inline-block></td></tr><tr xml:id="S1.p2.1.1.2"><td align="left" thead="row" xml:id="S1.p2.1.1.2.1">delta</td><td align="left" vattach="top" xml:id="S1.p2.1.1.2.2"><inline-block vattach="top" width="56.9pt" xml:id="S1.p2.1.1.2.2.1"><p class="ltx_align_left" xml:id="S1.p2.1.1.2.2.1.1">4</p></inline-block></td></tr></tbody></tabular>"#,
    ),
    (
      "tabular",
      "S1.p3.1.1",
      r#"<tabular vattach="middle" xml:id="S1.p3.1.1"><tbody><tr xml:id="S1.p3.1.1.1"><td align="left" xml:id="S1.p3.1.1.1.1">eps</td><td align="left" vattach="top" xml:id="S1.p3.1.1.1.2"/></tr><tr xml:id="S1.p3.1.1.2"><td align="left" xml:id="S1.p3.1.1.2.1">zeta</td><td align="left" vattach="top" xml:id="S1.p3.1.1.2.2"><inline-block vattach="top" width="56.9pt" xml:id="S1.p3.1.1.2.2.1"><p class="ltx_align_right" xml:id="S1.p3.1.1.2.2.1.1">6</p></inline-block></td></tr><tr xml:id="S1.p3.1.1.3"><td align="left" xml:id="S1.p3.1.1.3.1">iota</td><td align="left" vattach="top" xml:id="S1.p3.1.1.3.2"><inline-block vattach="top" width="56.9pt" xml:id="S1.p3.1.1.3.2.1"><p class="ltx_align_right" xml:id="S1.p3.1.1.3.2.1.1">9</p></inline-block></td></tr></tbody></tabular>"#,
    ),
    (
      "tabular",
      "S1.p4.1.1",
      r#"<tabular vattach="middle" xml:id="S1.p4.1.1"><tbody><tr xml:id="S1.p4.1.1.1"><td align="left" vattach="top" xml:id="S1.p4.1.1.1.1"><inline-block vattach="top" width="28.5pt" xml:id="S1.p4.1.1.1.1.1"><p class="ltx_align_right" xml:id="S1.p4.1.1.1.1.1.1">eta</p></inline-block></td><td align="left" vattach="top" xml:id="S1.p4.1.1.1.2"><inline-block vattach="top" width="28.5pt" xml:id="S1.p4.1.1.1.2.1"><p class="ltx_align_right" xml:id="S1.p4.1.1.1.2.1.1">7</p></inline-block></td></tr><tr xml:id="S1.p4.1.1.2"><td align="left" vattach="top" xml:id="S1.p4.1.1.2.1"><inline-block vattach="top" width="28.5pt" xml:id="S1.p4.1.1.2.1.1"><p class="ltx_align_right" xml:id="S1.p4.1.1.2.1.1.1">theta</p></inline-block></td><td align="left" vattach="top" xml:id="S1.p4.1.1.2.2"><inline-block vattach="top" width="28.5pt" xml:id="S1.p4.1.1.2.2.1"><p class="ltx_align_right" xml:id="S1.p4.1.1.2.2.1.1">8</p></inline-block></td></tr></tbody></tabular>"#,
    ),
    (
      "para",
      "S1.p6",
      r#"<para class="ltx_align_right" xml:id="S1.p6"><p xml:id="S1.p6.1">Ragged one<break/>ragged two</p></para>"#,
    ),
  ]);
}
