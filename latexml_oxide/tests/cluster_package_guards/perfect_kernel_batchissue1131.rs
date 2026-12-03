//! Red/green guards for user issue 1131: a table colour in a nested tabular colours its own cell or row, and a
//! `\rowcolors` cycle in force outside a cell (a `\multicolumn` one too) does not reach a tabular nested in it.
use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// `tex` converted under ar5iv.sty with 0 errors and 0 warnings, its XML squashed to single spaces.
fn squashed_clean(name: &str, tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(
    (error_count(&log), warning_count(&log)),
    (0, 0),
    "{name}\n{log}"
  );
  xml.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Issue 1131: `\cellcolor`, `\columncolor` and `\rowcolor` colour the nearest cell or row — of a nested tabular, or
/// the cell of a math array — where colortbl.sty.ltxml:67, :79 took the outermost (KNOWN_PERL_ERRORS #1368); the outer
/// rows and cells holding them stay uncoloured.
#[test]
fn nested_tabular_colours_its_own_cell_and_row() {
  let xml = squashed_clean(
    "colortbl_nested_tabular_colours_its_own_cell.tex",
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/colortbl_nested_tabular_colours_its_own_cell.tex"
    ),
  );
  for part in [
    // the issue's MWE: the inner cell, not the outer `p1.1.2.2`
    r##"<tr xml:id="p1.1.2"> <td align="center" xml:id="p1.1.2.1">d</td> <td align="center" xml:id="p1.1.2.2"><tabular vattach="middle" xml:id="p1.1.2.2.1">"##,
    r##"<tr xml:id="p1.1.2.2.1.2"> <td align="center" xml:id="p1.1.2.2.1.2.1">e</td> <td align="center" backgroundcolor="#FF0000" xml:id="p1.1.2.2.1.2.2"><text backgroundcolor="#FF0000" xml:id="p1.1.2.2.1.2.2.1">e</text></td> <td align="center" xml:id="p1.1.2.2.1.2.3">e</td> </tr>"##,
    // `\columncolor` and `\rowcolor` in two nested tabulars of one outer cell
    r##"<tr xml:id="p1.1.3"> <td align="center" xml:id="p1.1.3.1">g</td> <td align="center" xml:id="p1.1.3.2"><tabular vattach="middle" xml:id="p1.1.3.2.1"> <tr xml:id="p1.1.3.2.1.1"> <td align="center" backgroundcolor="#00FF00" xml:id="p1.1.3.2.1.1.1"><text backgroundcolor="#00FF00" xml:id="p1.1.3.2.1.1.1.1">x</text></td> <td align="center" xml:id="p1.1.3.2.1.1.2">y</td> </tr> </tabular><tabular vattach="middle" xml:id="p1.1.3.2.2"> <tr backgroundcolor="#0000FF" xml:id="p1.1.3.2.2.1"> <td align="center" xml:id="p1.1.3.2.2.1.1"><text backgroundcolor="#0000FF" xml:id="p1.1.3.2.2.1.1.1">u</text></td> <td align="center" xml:id="p1.1.3.2.2.1.2"><text backgroundcolor="#0000FF" xml:id="p1.1.3.2.2.1.2.1">v</text></td> </tr> </tabular></td> <td align="center" xml:id="p1.1.3.3">i</td> </tr>"##,
    // a math array's cell
    r##"<tr xml:id="p1.1.4"> <td align="center" xml:id="p1.1.4.1">j</td> <td align="center" xml:id="p1.1.4.2"><Math "##,
    r##"<XMRow xml:id="p1.m1.1.1.1"> <XMCell align="center" xml:id="p1.m1.1.1.1.1"> <XMTok font="italic" role="UNKNOWN">x</XMTok> </XMCell> <XMCell align="center" backgroundcolor="#FF0000" xml:id="p1.m1.1.1.1.2"> <XMTok backgroundcolor="#FF0000" font="italic" role="UNKNOWN">y</XMTok> </XMCell> </XMRow>"##,
  ] {
    assert!(xml.contains(part), "{part}\n{xml}");
  }
}

/// Issue 1131's `\rowcolors` sibling: a cycle in force outside a cell does not reach a tabular nested in it, one issued
/// in the cell does (colortbl.sty:35's per-cell `\CT@everycr{}`), and the cycle colours that tabular's own rows.
#[test]
fn rowcolors_cycle_stops_at_a_cell() {
  let xml = squashed_clean(
    "xcolor_rowcolors_stops_at_a_cell.tex",
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/xcolor_rowcolors_stops_at_a_cell.tex"
    ),
  );
  let part = concat!(
    r##"<tbody> <tr backgroundcolor="#FF0000" xml:id="p1.1.1"> <td align="center" thead="row" xml:id="p1.1.1.1"><text backgroundcolor="#FF0000" xml:id="p1.1.1.1.1">a</text></td> <td align="center" xml:id="p1.1.1.2"><tabular vattach="middle" xml:id="p1.1.1.2.1"> <tr xml:id="p1.1.1.2.1.1"> <td align="center" xml:id="p1.1.1.2.1.1.1">x</td> </tr> <tr xml:id="p1.1.1.2.1.2"> <td align="center" xml:id="p1.1.1.2.1.2.1">y</td> </tr> </tabular></td> </tr> "##,
    r##"<tr backgroundcolor="#0000FF" xml:id="p1.1.2"> <td align="center" thead="row" xml:id="p1.1.2.1"><text backgroundcolor="#0000FF" xml:id="p1.1.2.1.1">c</text></td> <td align="center" xml:id="p1.1.2.2"><tabular vattach="middle" xml:id="p1.1.2.2.1"> <tr backgroundcolor="#00FF00" xml:id="p1.1.2.2.1.1"> <td align="center" xml:id="p1.1.2.2.1.1.1"><text backgroundcolor="#00FF00" xml:id="p1.1.2.2.1.1.1.1">p</text></td> </tr> <tr backgroundcolor="#FFFF00" xml:id="p1.1.2.2.1.2"> <td align="center" xml:id="p1.1.2.2.1.2.1"><text backgroundcolor="#FFFF00" xml:id="p1.1.2.2.1.2.1.1">q</text></td> </tr> </tabular></td> </tr> </tbody>"##
  );
  assert!(xml.contains(part), "{part}\n{xml}");
}

/// Issue 1131's `\multicolumn` cell: latex.ltx builds it from its own `\@mkpream`, so it runs a preamble's cell start
/// (colortbl.sty:35's `\CT@everycr{}`, the row colour): the `\rowcolors` cycle stops at it and a `\rowcolor` reaches
/// it. A bare `\omit` cell runs no preamble, so the cycle colours the rows of a tabular nested in it, as pdflatex does.
#[test]
fn rowcolors_cycle_stops_at_a_multicolumn_cell() {
  let xml = squashed_clean(
    "xcolor_rowcolors_stops_at_a_multicolumn_cell.tex",
    include_str!(
      "../../../tools/perfect_kernel/repros/alignment-bindings/xcolor_rowcolors_stops_at_a_multicolumn_cell.tex"
    ),
  );
  for part in [
    // `\rowcolor` over a `\multicolumn` cell: the cell's text carries the row colour, as every other cell's
    r##"<tr backgroundcolor="#0000FF" xml:id="p1.1.2"> <td align="center" colspan="2" xml:id="p1.1.2.1"><text backgroundcolor="#0000FF" xml:id="p1.1.2.1.1">m</text></td> </tr>"##,
    // a tabular in a `\multicolumn` cell under a `\rowcolors`: no cycle of its own, on the outer row's blue
    r##"<tr backgroundcolor="#0000FF" xml:id="p2.1.2"> <td align="center" colspan="2" xml:id="p2.1.2.1"><tabular vattach="middle" xml:id="p2.1.2.1.1"> <tr xml:id="p2.1.2.1.1.1"> <td align="center" xml:id="p2.1.2.1.1.1.1">x</td> </tr> <tr xml:id="p2.1.2.1.1.2"> <td align="center" xml:id="p2.1.2.1.1.2.1">y</td> </tr> </tabular></td> </tr>"##,
    // a tabular in a bare `\omit` cell: cycled red, blue, red
    r##"<tabular vattach="middle" xml:id="p3.1.2.1.1"> <tr backgroundcolor="#FF0000" xml:id="p3.1.2.1.1.1"> <td align="center" xml:id="p3.1.2.1.1.1.1"><text backgroundcolor="#FF0000" xml:id="p3.1.2.1.1.1.1.1">x</text></td> </tr> <tr backgroundcolor="#0000FF" xml:id="p3.1.2.1.1.2"> <td align="center" xml:id="p3.1.2.1.1.2.1"><text backgroundcolor="#0000FF" xml:id="p3.1.2.1.1.2.1.1">y</text></td> </tr> <tr backgroundcolor="#FF0000" xml:id="p3.1.2.1.1.3"> <td align="center" xml:id="p3.1.2.1.1.3.1"><text backgroundcolor="#FF0000" xml:id="p3.1.2.1.1.3.1.1">z</text></td> </tr> </tabular>"##,
  ] {
    assert!(xml.contains(part), "{part}\n{xml}");
  }
}
