//! Guards for AMSLABELS: amsmath's "Multiple \label's" (amsmath.sty:1230-1236) errs only where TeX does. A row head's
//! `\label`s stay in source order (Perl TeX_Tables.pool.ltxml:504 `push(@saveleft, …)`), autonum's `\label` empties
//! `\df@label` first (autonum.sty:257-283), and a display empheq typesets ends in `{AmSequation*}`, which empties
//! `\df@label` (empheq.sty:175-187, amsmath.sty:2817). Repros under `tools/perfect_kernel/repros/cross-references/`.
//! Witnesses 2606.01986, 2606.10944, 2606.31769, 2606.06757.
use super::perfect_kernel_batchamsnonumlabel::{
  assert_diagnostics, assert_see, html_and_log_of, link, multiple_labels,
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/cross-references/",
      $path
    ))
  };
}

/// A row head's `\label{}\label{a}`: the empty key is replaced, `a` waits for the row (pdflatex 0 `!`, "See (1) and
/// (2)"). Red (MAIN1399): the head reversed, 1 Error losing `a`.
#[test]
fn align_head_empty_label_keeps_the_next() {
  let (html, log) = html_and_log_of(
    repro!("amsmath_align_head_empty_label_keeps_the_next.tex"),
    0,
    0,
  );
  assert_diagnostics(&log, &[]);
  let (first, second) = (
    link("S2.E1", "In 2 Two", "1"),
    link("S2.E2", "In 2 Two", "2"),
  );
  assert_see(&html, &format!("({first}) and ({second})"));
}

/// Three labels at a row head lose the first two in source order, `d` made on the row (pdflatex 2 `!`, a then c).
/// Red (MAIN1399): the Errors name d then c.
#[test]
fn align_head_three_labels_lose_the_first_two() {
  let (html, log) = html_and_log_of(
    repro!("amsmath_align_head_three_labels_lose_the_first_two.tex"),
    2,
    0,
  );
  assert_diagnostics(&log, &[&multiple_labels("a"), &multiple_labels("c")]);
  assert_see(&html, &format!("({})", link("S2.E1", "In 2 Two", "1")));
}

/// autonum: the second `\label` replaces the first with no Error (pdflatex 0 `!`), on the second row. Red (MAIN1399): 1 Error losing `a`.
#[test]
fn autonum_second_label_replaces_the_first() {
  if !latexml::util::test::check_requirements(&["autonum.sty"]) {
    return;
  }
  let (html, log) = html_and_log_of(
    repro!("amsmath_autonum_second_label_replaces_the_first.tex"),
    0,
    0,
  );
  assert_diagnostics(&log, &[]);
  assert_see(&html, &format!("({})", link("S2.E2", "In 2 Two", "2")));
}

/// empheq `[overload]`: the label an `{align}`'s `\notag` rows leave waiting is lost at the display's end, so the next
/// display's `\label` raises nothing (pdflatex 0 `!`, "See (??), (1)"). Red (MAIN1399): 1 Error losing `a`.
#[test]
fn empheq_overload_display_drops_its_waiting_label() {
  if !latexml::util::test::check_requirements(&["empheq.sty"]) {
    return;
  }
  let (html, log) = html_and_log_of(
    repro!("amsmath_empheq_overload_display_drops_its_waiting_label.tex"),
    0,
    1,
  );
  assert_diagnostics(&log, &[
    "Warning:expected:ids Missing Target for Label: LABEL:a",
  ]);
  let missing = r#"<span class="ltx_ref ltx_missing_label ltx_ref_self">LABEL:a</span>"#;
  assert_see(
    &html,
    &format!("({missing}), ({})", link("S2.E1", "In 2 Two", "1")),
  );
}

/// `{empheq}` itself (no `overload`): the label carried into it, which its `{align*}` does not take, is lost at its
/// end, not made in the next `{align}` (pdflatex "See (??)"). Red (MAIN1399): `a` names the last row "(1)".
#[test]
fn empheq_display_label_is_not_carried() {
  if !latexml::util::test::check_requirements(&["empheq.sty"]) {
    return;
  }
  let (html, log) = html_and_log_of(
    repro!("amsmath_empheq_display_label_is_not_carried.tex"),
    0,
    1,
  );
  assert_diagnostics(&log, &[
    "Warning:expected:ids Missing Target for Label: LABEL:a",
  ]);
  let missing = r#"<span class="ltx_ref ltx_missing_label ltx_ref_self">LABEL:a</span>"#;
  assert_see(&html, &format!("({missing})"));
}
