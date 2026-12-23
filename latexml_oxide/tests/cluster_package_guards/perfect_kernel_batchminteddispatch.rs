//! Red/green guards for batch MINTEDDISPATCH: the minted binding's version-dependent commands are per-version internals
//! (`\lx@minted@…@vII`/`@vIII`) that one dispatch on the loaded minted's date makes the public names
//! (OXIDIZED_DESIGN_DIVERGENCES #157). Each runs beside a stand-in `minted.sty` that provides only minted 2.9's or
//! 3.7.0's name and date, so the result does not follow the host's TeX Live year. Repros under
//! `tools/perfect_kernel/repros/listings-algorithms/minted_2_9/` and `minted_3_7/`.
use latexml::util::test::{assert_element, check_requirements, convert_files_with, element_count};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchlstescapeleak::lines_and_paragraphs,
};

/// minted 2.9's stand-in `minted.sty` (its name and date only).
pub(super) const MINTED_2_9: &str =
  include_str!("../../../tools/perfect_kernel/repros/listings-algorithms/minted_2_9/minted.sty");
/// minted 3.7.0's stand-in `minted.sty` (its name and date only).
pub(super) const MINTED_3_7: &str =
  include_str!("../../../tools/perfect_kernel/repros/listings-algorithms/minted_3_7/minted.sty");

/// `tex` converted beside the stand-in `minted.sty` `minted`; `None` (skipped) without fvextra, which the binding loads.
pub(super) fn convert_beside(tex: &str, minted: &str) -> Option<(String, String)> {
  if !check_requirements(&["fvextra.sty"]) {
    return None;
  }
  Some(convert_files_with(
    tex,
    &[("minted.sty", minted)],
    Some("ar5iv.sty"),
  ))
}

/// The listing `p1.1` holding the python lines `lines`, each `<listingline>` as listings draws it (unnumbered).
fn python_listing(data: &str, lines: &[&str]) -> String {
  let mut out = format!(
    "<listing class=\"ltx_lst_language_python ltx_lstlisting\" data=\"{data}\" dataencoding=\"base64\" \
     datamimetype=\"text/plain\" xml:id=\"p1.1\">"
  );
  for line in lines {
    out.push_str("\n      ");
    out.push_str(line);
  }
  out.push_str("\n    </listing>");
  out
}

/// minted 2 dedents the lines before `firstline` and the shown ones apart (minted2.sty:950-954): "x = 1" flush left.
/// No-regression (the brief's pair of `minted_v3_autogobble_dedents_the_whole_body`, same input): minted 2's rule was
/// the binding's for every version.
#[test]
fn minted_v2_autogobble_dedents_the_shown_lines() {
  let Some((log, xml)) = convert_beside(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/minted_2_9/minted_v2_autogobble_dedents_the_shown_lines.tex"
    ),
    MINTED_2_9,
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    &python_listing(V2_DATA, &V2_LINES),
  );
}

const V2_DATA: &str = "ZGVmIGYoKToKeCA9IDEKeSA9IDI=";
const V2_LINES: [&str; 2] = [
  r#"<listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">1</text></listingline>"#,
  r#"<listingline xml:id="lstnumberx2"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.1">y</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text font="typewriter" xml:id="lstnumberx2.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.4"> </text><text font="typewriter" xml:id="lstnumberx2.5">2</text></listingline>"#,
];

/// minted 3 dedents the whole body before fancyvrb cuts (latexminted command_highlight.py:353-356; fvextra.sty:1639-1643
/// `VerbatimBuffer`): the shown lines keep the indent `def f():` sets. RED on MAIN1368: "x = 1", "y = 2" flush left
/// (row MINTEDAUTOGOBBLEV3).
#[test]
fn minted_v3_autogobble_dedents_the_whole_body() {
  let Some((log, xml)) = convert_beside(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/minted_3_7/minted_v3_autogobble_dedents_the_whole_body.tex"
    ),
    MINTED_3_7,
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    &python_listing("ZGVmIGYoKToKICAgIHggPSAxCiAgICB5ID0gMg==", &[
      r#"<listingline xml:id="lstnumberx1"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.1">    </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.2">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.3"> </text><text font="typewriter" xml:id="lstnumberx1.4">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.5"> </text><text font="typewriter" xml:id="lstnumberx1.6">1</text></listingline>"#,
      r#"<listingline xml:id="lstnumberx2"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.1">    </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.2">y</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.3"> </text><text font="typewriter" xml:id="lstnumberx2.4">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.5"> </text><text font="typewriter" xml:id="lstnumberx2.6">2</text></listingline>"#,
    ]),
  );
}

/// minted 2 reads `firstline=\fl` as fancyvrb does, a number after expansion (fancyvrb.sty:159-182), and dedents the
/// shown lines apart: "x = 1" flush left. RED on MAIN1368: "    x = 1" (the macro read as no cut; row
/// MINTEDFIRSTLINEMACRO).
#[test]
fn minted_v2_firstline_macro_dedents_the_shown_lines() {
  let Some((log, xml)) = convert_beside(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/minted_2_9/minted_v2_firstline_macro_dedents_the_shown_lines.tex"
    ),
    MINTED_2_9,
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    &python_listing(V2_DATA, &V2_LINES),
  );
}

/// A minted 2 `\newminted` environment takes no argument (minted2.sty:1157-1167): `[linenos]` on its `\begin` line is
/// text fancyvrb discards with `\FV@BadBeginError` (fancyvrb.sty:365-376), the line kept and not numbered. RED on
/// MAIN1368: 0 errors, the line numbered (minted 3's environment).
#[test]
fn newminted_v2_begin_line_options_err() {
  let Some((log, xml)) = convert_beside(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/minted_2_9/newminted_v2_begin_line_options_err.tex"
    ),
    MINTED_2_9,
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(
    log.contains(
      "FancyVerb Error: Extraneous input `[linenos]' between \\begin{pythoncode}[<key=value>] and line end"
    ),
    "{log}"
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    &python_listing(NM_DATA, &[NM_LINE]),
  );
}

const NM_DATA: &str = "eCA9IDE=";
const NM_LINE: &str = r#"<listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">1</text></listingline>"#;

/// A minted 3 `\newminted` environment reads `[linenos]` on its `\begin` line (minted.sty:1849-1866,
/// `\FVExtraReadOArgBeforeVEnv`): the line numbered. No-regression (the brief's pair of
/// `newminted_v2_begin_line_options_err`, same input).
#[test]
fn newminted_v3_reads_options_on_its_begin_line() {
  let Some((log, xml)) = convert_beside(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/minted_3_7/newminted_v3_reads_options_on_its_begin_line.tex"
    ),
    MINTED_3_7,
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lst_language_python ltx_lst_numbers_left ltx_lstlisting" data="eCA9IDE=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><tags>
          <tag>1</tag>
          <tag role="refnum">1</tag>
          <tag role="typerefnum">line 1</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">1</text></listingline>
    </listing>"##,
  );
}

/// Each version's `\begin{minted}` reader after an escape that leaves a csquotes quote group open (2303.07142): the
/// second listing keeps "For the given job:" as its first line and no FancyVerb Error names it; the paragraphs keep
/// their spaces and break. RED on the pre-merge MINTEDDISPATCH head (before LSTESCAPELEAK, #1377): "FancyVerb Error:
/// Extraneous input `For the given job:'", the line dropped, under both stand-ins. The 6 Errors, the leaked colour and the
/// curly quote are the open group's (row MINTEDESCVERBQUOTES), so the lines are compared, not whole elements; the (6, 2)
/// count and the quote pin move with that row.
#[test]
fn minted_begin_line_after_an_open_escape_group_keeps_the_body() {
  for minted in [MINTED_2_9, MINTED_3_7] {
    let Some((log, xml)) = convert_beside(
      include_str!(
        "../../../tools/perfect_kernel/repros/listings-algorithms/minted_escape_open_quote_keeps_the_line_ends_red.tex"
      ),
      minted,
    ) else {
      return;
    };
    assert_eq!((error_count(&log), warning_count(&log)), (6, 2), "{log}");
    assert!(!log.contains("FancyVerb Error"), "{log}");
    // The second listing's code, whole: "For the given job:\nAnswer: x".
    assert_eq!(
      element_count(&xml, "listing", &[
        "data=\"Rm9yIHRoZSBnaXZlbiBqb2I6CkFuc3dlcjogeA==\""
      ]),
      1,
      "{xml}"
    );
    assert_eq!(
      lines_and_paragraphs(&xml),
      [
        "listingline: a = “x",
        "listingline: For the given job :",
        "listingline: Answer : x",
        "p: After one two [13].",
        "p: Next.",
      ],
      "{xml}"
    );
  }
}

/// `gobble=n` cuts every line, the first and the blank ones too; under a pair in `escapeinside` minted 2 cuts none
/// (1807.03757), minted 3 does. RED on MAIN1500: the first line uncut and the blank one gone, under both.
#[test]
fn minted_gobbles_every_line_by_its_version() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/minted_gobble_and_its_escapeinside.tex"
  );
  for (minted, escaping) in [(MINTED_2_9, "if (z) {"), (MINTED_3_7, "(z) {")] {
    let Some((log, xml)) = convert_beside(tex, minted) else {
      return;
    };
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let lines: Vec<String> = doc
      .descendants()
      .filter(|node| {
        node.has_tag_name((
          doc.root_element().tag_name().namespace().unwrap(),
          "listingline",
        ))
      })
      .map(|line| {
        line
          .descendants()
          .filter(|n| n.is_text())
          .filter_map(|n| n.text())
          .collect()
      })
      .collect();
    assert_eq!(lines, ["if (x) {", "  y;", "bc;", "", "}", escaping]);
  }
}
