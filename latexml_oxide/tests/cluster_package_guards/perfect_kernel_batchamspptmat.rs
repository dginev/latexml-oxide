//! Red/green guards for AMSPPTMAT: an amsppt document run without `--preload` keeps AMS-TeX's `\matrix … \endmatrix`
//! family (amstex.tex:512-552). Read as LaTeX, it loads the LaTeX pool; loaded after amsmath's (by the amsfonts
//! binding's `\DeclareSymbolFont`), the latex dump overwrote them with latex.ltx:15632-15638's (math0312174). Repro
//! `tools/perfect_kernel/repros/amstex/amsppt_matrix_without_preload.tex`.
use super::perfect_kernel_batch46::{error_count, warning_count};

const REPRO: &str =
  include_str!("../../../tools/perfect_kernel/repros/amstex/amsppt_matrix_without_preload.tex");
const TEXT: &str = "text=\"fragments@(matrix@(Array[[X, Y], [Z, W]]), matrix@(Array[[a, b], [c, d]]), f = \
                    cases@(1, x &gt; 0, 0, [else]))\"";

/// The repro without and with the arXiv preload; the same body under `\documentstyle{amsppt}` alone (the class route
/// loads the AmSTeX pool, `tex_job.rs`); and a plain AMS-TeX document (`\input amstex`, no style: no LaTeX pool, a
/// no-regression row). Each: no Error or Warning, the three arrays' 12 cells, the formula read as three arrays. After
/// `\input amstex` the `\documentstyle` is AMS-TeX's (its class PI), which the late LaTeX pool had replaced by LaTeX's.
/// The class route's PI is not checked: Perl emits it there (TeX.pool.ltxml:60-65 re-emits `\documentstyle`), Rust
/// does not yet (`tex_job.rs` returns no tokens) — row R AMSPPTCLASSPI.
#[test]
fn amsppt_matrix_without_preload() {
  let body = REPRO.split_once("\\document\n").unwrap().1;
  let no_style = format!("\\input amstex\n{}", body.replace("\\enddocument", "\\bye"));
  let class_route = format!("\\documentstyle{{amsppt}}\n\\document\n{body}");
  for (tex, preload, amstex_style) in [
    (REPRO, None, Some(true)),
    (REPRO, Some("ar5iv.sty"), Some(true)),
    (class_route.as_str(), None, None),
    (no_style.as_str(), None, Some(false)),
  ] {
    let (log, xml) = latexml::util::test::convert_with(tex, preload);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{preload:?}\n{tex}\n{log}"
    );
    assert_eq!(
      (
        xml.matches("<XMArray").count(),
        xml.matches("<XMCell").count()
      ),
      (3, 12),
      "{preload:?}\n{tex}\n{xml}"
    );
    assert_eq!(xml.matches(TEXT).count(), 1, "{preload:?}\n{tex}\n{xml}");
    if let Some(amstex_style) = amstex_style {
      assert_eq!(
        xml.contains("<?latexml class=\"amsppt\" amstex=\"true\"?>"),
        amstex_style,
        "{preload:?}\n{tex}\n{xml}"
      );
    }
  }
}
