//! Red/green guards for batch AASREPLACED: AASTeX 6.x's edit marks `\added`, `\deleted`, `\replaced` and `\explain`
//! read as the class reads them (aastex63.cls:5859-6052; aastex6/61/62/631 alike): each with an optional `[id]`, and,
//! unless the class option `trackchanges` sets `\iftrack` (:253-254), `\added` gives its text, `\replaced{old}{new}`
//! the new text, `\deleted` and `\explain` nothing; under it AASTeX 7's `\added` is bold text (aastex701.cls:12470-12517).
//! Only the 6+ classes define them, so under emulateapj a paper's own definitions stand. Every input is pdflatex-checked
//! with the papers' own class copies.
use latexml::util::test::{assert_element, convert_files_with, xml_element};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Each form in running text, math and a tabular cell (pdflatex 0 `!`, "R NEWR NEWS R. D D. A ADDA ADDB ADDC A. E E.
/// M x − yz. N P R S Y N. T BB CC T."). Red (main): each read one argument, so `\replaced` printed the old and the new
/// text, `\deleted` and `\explain` their text, an `[id]` was printed ("R OLDRNEWR [r1]OLDSNEWS R."). Witnesses
/// 2301.07039, 1805.08820. Repro class-bindings/aastex63_edit_marks_read_as_the_class.
#[test]
fn aastex6_edit_marks_print_what_the_class_prints() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/aastex63_edit_marks_read_as_the_class.tex"
  );
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">R NEWR NEWS R.</p>",
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p2.1\""],
    "<p xml:id=\"p2.1\">D   D.</p>",
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p3.1\""],
    "<p xml:id=\"p3.1\">A ADDA ADDB ADDC A.</p>",
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p4.1\""],
    "<p xml:id=\"p4.1\">E   E.</p>",
  );
  assert!(
    xml_element(&xml, "Math", &["tex=\"x-yz\""]).is_some(),
    "{xml}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p6.1\""],
    "<p xml:id=\"p6.1\">N P R S Y N.</p>",
  );
  assert_element(
    &xml,
    "tr",
    &["xml:id=\"p7.1.1.1\""],
    "<tr xml:id=\"p7.1.1.1\"><td align=\"center\" xml:id=\"p7.1.1.1.1\">BB</td>\
     <td align=\"center\" xml:id=\"p7.1.1.1.2\">CC</td></tr>",
  );
}

/// `\replaced{1 & 2 \\ 3 & 4 \\}{5 & 6 \\ 7 & 8 \\}` then `\hline` in a deluxetable (pdflatex 0 `!`: rows 5/6, 7/8,
/// 9/10, the rule above 9/10). Red (main): 6 Errors ("Missing } inserted" in the `{new}` group left behind, then
/// `\noalign cannot be used here`) and rows 1-10. Witness 2301.07039. Repro
/// class-bindings/aastex63_replaced_rows_in_deluxetable.
#[test]
fn aastex6_replaced_rows_in_a_deluxetable() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/aastex63_replaced_rows_in_deluxetable.tex"
  );
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "tbody",
    &[],
    "<tbody>\
     <tr xml:id=\"S0.T1.2.2\"><td align=\"center\" border=\"t\" xml:id=\"S0.T1.2.2.1\">5</td>\
     <td align=\"center\" border=\"t\" xml:id=\"S0.T1.2.2.2\">6</td></tr>\
     <tr xml:id=\"S0.T1.2.3\"><td align=\"center\" xml:id=\"S0.T1.2.3.1\">7</td>\
     <td align=\"center\" xml:id=\"S0.T1.2.3.2\">8</td></tr>\
     <tr xml:id=\"S0.T1.2.4\"><td align=\"center\" border=\"b t\" xml:id=\"S0.T1.2.4.1\">9</td>\
     <td align=\"center\" border=\"b t\" xml:id=\"S0.T1.2.4.2\">10</td></tr>\
     </tbody>",
  );
}

/// A mark's text comes out bare, so `\added{\section{…} … \subsection{…} …}` and `\replaced{\section{old}…}{\section{new}
/// …}` keep whole sections, with no wrapper for a `\section` to close (pdflatex 0 `!`: "1. SNEW Para one. Para two.
/// 1.1. SSUB Para three. 2. SREP New para. New para two. After."). Red (main): the old section "SOLD Old para." kept
/// too. Witness 2110.12098 (`\added{\section{Model Limitations} …}`). Repro class-bindings/aastex63_added_spans_sections.
#[test]
fn aastex6_edit_marks_span_sections() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/aastex63_added_spans_sections.tex"
  );
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(xml.matches("<section ").count(), 2, "{xml}");
  assert_element(
    &xml,
    "section",
    &["xml:id=\"S1\""],
    "<section inlist=\"toc\" xml:id=\"S1\"><tags><tag>1</tag>\
     <tag role=\"autoref\">section\u{a0}1<text xml:id=\"S1.1\"/></tag><tag role=\"refnum\">1</tag>\
     <tag role=\"typerefnum\">§1</tag></tags><title><tag close=\" \">1</tag>SNEW</title>\
     <para xml:id=\"S1.p1\"><p xml:id=\"S1.p1.1\">Para one.</p></para>\
     <para xml:id=\"S1.p2\"><p xml:id=\"S1.p2.1\">Para two.</p></para>\
     <subsection inlist=\"toc\" xml:id=\"S1.SS1\"><tags><tag>1.1</tag>\
     <tag role=\"autoref\">subsection\u{a0}1.1<text xml:id=\"S1.SS1.1\"/></tag><tag role=\"refnum\">1.1</tag>\
     <tag role=\"typerefnum\">§1.1</tag></tags><title><tag close=\" \">1.1</tag>SSUB</title>\
     <para xml:id=\"S1.SS1.p1\"><p xml:id=\"S1.SS1.p1.1\">Para three.</p></para></subsection></section>",
  );
  // The old section is gone: the second is the new one, whole.
  assert_element(
    &xml,
    "section",
    &["xml:id=\"S2\""],
    "<section inlist=\"toc\" xml:id=\"S2\"><tags><tag>2</tag>\
     <tag role=\"autoref\">section\u{a0}2<text xml:id=\"S2.1\"/></tag><tag role=\"refnum\">2</tag>\
     <tag role=\"typerefnum\">§2</tag></tags><title><tag close=\" \">2</tag>SREP</title>\
     <para xml:id=\"S2.p1\"><p xml:id=\"S2.p1.1\">New para.</p></para>\
     <para xml:id=\"S2.p2\"><p xml:id=\"S2.p2.1\">New para two.</p></para>\
     <para xml:id=\"S2.p3\"><p xml:id=\"S2.p3.1\">After.</p></para></section>",
  );
}

/// Under the class option `trackchanges` the marks print as the class prints them (pdflatex with aastex631.cls, 0 `!`:
/// "(Replaced: OLDW replaced with: NEWW); (Replaced: [r1] OLDXreplaced with: NEWX); (Added: ADDW); (Added: [a1] ADDX);
/// (Deleted: DELW); (Deleted: [d1] DELX) ; [Explanation of change: WHYW] ; [Explanation of change: WHYX (e1)] ."), the
/// old text struck out. Red (main): the option unread, every mark its first argument. Repro
/// class-bindings/aastex631_trackchanges_prints_the_marks.
#[test]
fn aastex6_trackchanges_prints_the_marks() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/aastex631_trackchanges_prints_the_marks.tex"
  );
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let bold = "color=\"#000000\" font=\"bold\"";
  let sout = "class=\"ltx_ulem_sout\"";
  let expected = format!(
    "<p xml:id=\"p1.1\">Text <text {bold} xml:id=\"p1.1.1\">(Replaced: <text {sout} xml:id=\"p1.1.1.1\">OLDW</text> \
     </text><text color=\"#000000\" xml:id=\"p1.1.2\">replaced with:</text> <text {bold} xml:id=\"p1.1.3\">NEWW)</text>; \
     <text {bold} xml:id=\"p1.1.4\">(Replaced: [r1] <text {sout} xml:id=\"p1.1.4.1\">OLDX</text></text>\
     <text color=\"#000000\" xml:id=\"p1.1.5\">replaced with:</text> <text {bold} xml:id=\"p1.1.6\">NEWX)</text>; \
     <text {bold} xml:id=\"p1.1.7\">(Added: ADDW)</text>; <text {bold} xml:id=\"p1.1.8\">(Added: [a1] ADDX)</text>; \
     <text {bold} xml:id=\"p1.1.9\">(Deleted: <text {sout} xml:id=\"p1.1.9.1\">DELW</text>)</text>; \
     <text {bold} xml:id=\"p1.1.10\">(Deleted: [d1] <text {sout} xml:id=\"p1.1.10.1\">DELX</text>) </text>;  \
     <text color=\"#000000\" font=\"bold italic\" xml:id=\"p1.1.11\"> [Explanation of change: WHYW] </text>;  \
     <text color=\"#000000\" font=\"bold italic\" xml:id=\"p1.1.12\"> [Explanation of change: WHYX (e1)] </text>.</p>"
  );
  assert_element(&xml, "p", &["xml:id=\"p1.1\""], &expected);
}

/// AASTeX 7 under `trackchanges` prints `\added`'s text in bold, `[id] text` (aastex701.cls:12470-12517; pdflatex with TL
/// 2025's aastex701.cls, 0 `!`: "Text ADDW and [a1] ADDX here. [Explanation of change: WHYW] ."), not aastex631.cls's
/// "(Added: …)". Red (round 0): "Text (Added: ADDW) and (Added: [a1] ADDX) here.". Repro
/// class-bindings/aastex701_trackchanges_added_prints_in_bold.
#[test]
fn aastex7_trackchanges_added_prints_in_bold() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/aastex701_trackchanges_added_prints_in_bold.tex"
  );
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">Text <text color=\"#000000\" font=\"bold\" xml:id=\"p1.1.1\">ADDW</text> and \
     <text color=\"#000000\" font=\"bold\" xml:id=\"p1.1.2\">[a1] ADDX</text> here.</p>",
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p2.1\""],
    "<p xml:id=\"p2.1\"><text color=\"#000000\" font=\"bold italic\" xml:id=\"p2.1.1\"> [Explanation of change: \
     WHYW] </text>.</p>",
  );
}

/// emulateapj (and AASTeX 5.x) define none of the four marks, so a paper's own `\newcommand` and `\providecommand` of
/// them stand (pdflatex with TL 2025's emulateapj.cls, 0 `!`: "A ADDW DELW OLDW NEWW B." with DELW and OLDW struck out,
/// "C (WHYW) C."). Red (round 0): the binding's AASTeX 6 marks won, "A ADDW NEWW B." and "C C.". Repro
/// class-bindings/emulateapj_own_edit_marks_stand.
#[test]
fn emulateapj_own_edit_marks_stand() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/emulateapj_own_edit_marks_stand.tex"
  );
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let sout = "class=\"ltx_ulem_sout\"";
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    &format!(
      "<p xml:id=\"p1.1\">A ADDW <text {sout} xml:id=\"p1.1.1\">DELW</text> \
       <text {sout} xml:id=\"p1.1.2\">OLDW</text> NEWW B.</p>"
    ),
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p2.1\""],
    "<p xml:id=\"p2.1\">C (WHYW) C.</p>",
  );
}
