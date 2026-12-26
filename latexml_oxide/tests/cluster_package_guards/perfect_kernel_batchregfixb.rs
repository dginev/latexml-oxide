//! REGFIXB (v0.8.0 per-paper check, the largest regression cluster): an `\halign` that `\lastbox` took is a box
//! (tex.web §1080), so put back in a paragraph or a box it ends none. Its `before_construct` closed the enclosing
//! `ltx:p`, the table left the `\vphantom` it was copied into, and the box capture around it closed out of order —
//! easytable/easybmat's `\@easy@buildbox` peel, reached since 68q's `\unvbox` splice (34adb486865): ~250 arXiv papers
//! (1705.10408, 2002.06044, 2109.00258, 2106.13444, 1710.10243).
use latexml::util::test::kpse_has;

use super::{
  perfect_kernel_batch46::{convert, error_count, warning_count},
  perfect_kernel_batch57::{RAW, assert_elements},
};

fn para(id: &'static str, markup: &'static str) -> (&'static str, &'static str, &'static str) {
  ("para", id, markup)
}

/// boxes-groups/lastbox_halign_is_a_box: the `\halign` taken straight off its box's list (p1) and off a list
/// `\unvbox` spliced (p2-p6), then copied into a `\vphantom` in a `\vbox` (p1, p2; the two Errors), into bold text in
/// a paragraph of a `\vbox` (p3: the cell keeps the font it was set in), into a math `\vbox`'s phantom (p5), and put
/// by `\box` on a `\vbox`'s vertical list (p6).
#[test]
fn lastbox_halign_is_a_box() {
  assert_elements(
    include_str!("../../../tools/perfect_kernel/repros/boxes-groups/lastbox_halign_is_a_box.tex"),
    RAW,
    (0, 0),
    &[
      para(
        "p1",
        r##"<para xml:id="p1"><p>[h]<inline-block><p><text class="ltx_phantom ltx_vphantom"><tabular vattach="bottom"><tr><td align="left" class="ltx_nopad_l ltx_nopad_r">a</td></tr></tabular></text></p></inline-block>One.</p></para>"##,
      ),
      para(
        "p2",
        r##"<para xml:id="p2"><p><inline-block><p><text class="ltx_phantom ltx_vphantom"><tabular vattach="bottom"><tr><td align="left" class="ltx_nopad_l ltx_nopad_r">b</td></tr></tabular></text></p></inline-block>Two.</p></para>"##,
      ),
      para(
        "p3",
        r##"<para class="ltx_noindent" vattach="bottom" xml:id="p3"><p><text font="bold">x<tabular vattach="bottom"><tr><td align="left" class="ltx_nopad_l ltx_nopad_r"><text font="medium">c</text></td></tr></tabular></text></p></para>"##,
      ),
      para("p4", r##"<para xml:id="p4"><p>Three.</p></para>"##),
      para(
        "p5",
        r##"<para xml:id="p5"><p><Math mode="inline" tex="\left(\vbox{\vphantom{\halign{#\cr d\cr}}}\right)" text="Array[[[d]]]" xml:id="p5.m1"><XMath><XMDual><XMRef idref="p5.m1.1"/><XMWrap><XMTok role="OPEN" stretchy="true">(</XMTok><XMArray class="ltx_phantom ltx_vphantom" vattach="bottom" xml:id="p5.m1.1"><XMRow><XMCell align="left" class="ltx_nopad_l ltx_nopad_r"><XMText>d</XMText></XMCell></XMRow></XMArray><XMTok role="CLOSE" stretchy="true">)</XMTok></XMWrap></XMDual></XMath></Math> Four.</p></para>"##,
      ),
      para(
        "p6",
        r##"<para xml:id="p6"><tabular vattach="bottom"><tr><td align="left" class="ltx_nopad_l ltx_nopad_r">e</td></tr></tabular></para>"##,
      ),
      para("p7", r##"<para xml:id="p7"><p>Five.</p></para>"##),
    ],
  );
}

/// package-bindings/easytable_easybmat_lastbox_peel: the real packages (the witnesses' shapes, a `{TAB}` and a
/// `{BMAT}` in math), which take the `\halign` apart with `\lastbox` and set every cell as a box of its own
/// (easy.sty:330-365): each cell once in its `\vphantom` (hidden) and once shown, in order, in no table of ours.
#[test]
fn easytable_easybmat_lastbox_peel() {
  if !kpse_has("easytable.sty") || !kpse_has("easybmat.sty") {
    latexml::util::test::skip_this("easytable.sty or easybmat.sty is not in this TeX Live");
    return;
  }
  let (log, xml) = convert(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/easytable_easybmat_lastbox_peel.tex"
    ),
    true,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let hidden: Vec<String> = xml
    .split(r##"<text class="ltx_phantom ltx_vphantom""##)
    .skip(1)
    .map(|cell| {
      let body = &cell[cell.find('>').map_or(0, |at| at + 1)..];
      let end = body.find("</text>").unwrap_or(body.len());
      let (hidden, after) = (&body[..end], &body[(end + 7).min(body.len())..]);
      let text = |cell: &str| match cell.split_once(r#" text=""#) {
        Some((_, math)) if cell.trim_start().starts_with("<Math") => {
          math.split('"').next().unwrap_or("").to_string()
        },
        _ => cell.split('<').next().unwrap_or("").trim().to_string(),
      };
      format!("{} {}", text(hidden), text(after))
    })
    .collect();
  assert_eq!(
    hidden,
    ["a a", "b b", "c c", "d d", "e e", "f f", "g g", "h h"],
    "{xml}"
  );
  assert_eq!(xml.matches("<tabular").count(), 0, "{xml}");
}
