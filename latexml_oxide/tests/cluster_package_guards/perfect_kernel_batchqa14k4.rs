//! Guards for QA14 K4 (Bruce Q&A QA14, the length census's cosmetic K4) beyond its guard rows
//! (`class-bindings/*_parindent_*`, `boxes-groups/paragraph_boxes_zero_the_parindent`): a class's `\parindent` is its
//! size file's. OXIDIZED_DESIGN_DIVERGENCES #1238.
use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The extsizes classes take `\parindent` from their own size option's file (size8/9/14/17/20.clo:48-52,
/// size10/11/12.clo:87-91; extbook as extarticle): 12pt, 14pt, 15pt, 17pt or 1.5em of the size's font, 1em in two
/// columns, the last declared size option winning. Each row is pdflatex's value (TL 2025, 0 `!`). Red (QA14K4 round
/// 0): 15.0pt in one column at every size and 10.00002pt in two, the 10pt size file of the base class. 14pt and 20pt
/// (and `[twocolumn,20pt]`) are left out: their em is cmr10's, not cmr12's or cmr17's (`Font::get_metric`, Perl
/// Font.pm; row QA14K4-FONTEM).
#[test]
fn extsizes_parindent_is_the_size_files() {
  let rows = [
    ("[8pt]{extarticle}", "12.0pt"),
    ("[9pt]{extarticle}", "14.0pt"),
    ("[11pt]{extarticle}", "17.0pt"),
    ("[12pt]{extreport}", "17.62482pt"),
    ("[17pt]{extarticle}", "23.77478pt"),
    ("[17pt,8pt]{extbook}", "23.77478pt"),
    ("[twocolumn,9pt]{extarticle}", "9.24994pt"),
    ("[17pt,twocolumn]{extbook}", "15.84985pt"),
  ];
  let mut failed = Vec::new();
  for (class, parindent) in rows {
    let tex = format!(
      "\\documentclass{class}\n\\begin{{document}}\nP=\\the\\parindent.\n\\end{{document}}\n"
    );
    let (log, xml) = convert_with(&tex, Some("ar5iv.sty"));
    let want = format!("<p xml:id=\"p1.1\">P={parindent}.</p>");
    if error_count(&log) != 0 || warning_count(&log) != 0 || !xml.contains(&want) {
      failed.push(format!(
        "{class}: want {want}, E={} W={}\n{xml}",
        error_count(&log),
        warning_count(&log)
      ));
    }
  }
  assert!(failed.is_empty(), "{}", failed.join("\n"));
}
