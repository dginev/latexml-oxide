//! Guards for AMSNONUMLABEL: a `\label` on an amsmath align-family row left untagged (`\nonumber`, `\notag`, a
//! starred environment) names the next tagged row of the display, as amsmath does: `\label@in@display` keeps the key in
//! `\df@label` (amsmath.sty:1230-1236) and `\make@display@tag` makes the label in the next row `\math@cr@@@align` tags
//! (:1240-1252, :1833-1843). A second `\label` before a tag errs "Multiple \label's" and loses the first; a key no
//! tagged row takes stays in the global `\df@label` for the next display's tag (align family, `{gather}`,
//! `{multline}`) until `{equation}`, `{equation*}` or `\[` empties it (pdflatex `??`): AMSLABELCARRY.
//! OXIDIZED_DESIGN_DIVERGENCES #813. Each guard converts its repro under
//! `tools/perfect_kernel/repros/cross-references/` to HTML (the reference text is the post cross-referencer's) and
//! asserts the Error and Warning counts and the referencing paragraph whole: its links name the tagged row's id and
//! number. The guards marked no-regression pin the forms whose labels the change leaves alone (`{gather}`,
//! `{multline}`, `{split}` in `{equation}`, the kernel's `{eqnarray}`). Witness 2208.01343.
use latexml::util::test::{assert_element, element_count, xml_element};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/cross-references/",
      $path
    ))
  };
}

/// Convert `tex` to HTML in a directory of its own with the ar5iv preload: the HTML, its Error and Warning counts
/// asserted.
fn html_of(tex: &str, errors: usize, warnings: usize) -> String {
  html_and_log_of(tex, errors, warnings).0
}

/// [`html_of`], with the conversion's log.
pub(super) fn html_and_log_of(tex: &str, errors: usize, warnings: usize) -> (String, String) {
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), tex).expect("write t.tex");
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "t.tex",
      "--dest",
      "t.html",
      "--nocomments",
      "--timeout=170",
      "--preload=ar5iv.sty",
    ])
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!(
    (error_count(&log), warning_count(&log)),
    (errors, warnings),
    "{log}"
  );
  let html = std::fs::read_to_string(workdir.path().join("t.html")).expect("read t.html");
  (html, log)
}

/// The log's Error and Warning lines (each its first line, whole), in order, are exactly `expected`.
pub(super) fn assert_diagnostics(log: &str, expected: &[&str]) {
  let found: Vec<&str> = log
    .lines()
    .filter(|line| line.starts_with("Error:") || line.starts_with("Warning:"))
    .collect();
  assert_eq!(found, expected, "{log}");
}

/// The referencing paragraph `S2.p1.1` links each of `targets` once, and nothing else.
fn assert_link_targets(html: &str, targets: &[&str]) {
  let paragraph = xml_element(html, "p", &[r#"id="S2.p1.1""#]).expect("the paragraph S2.p1.1");
  assert_eq!(
    element_count(&paragraph, "a", &[]),
    targets.len(),
    "{paragraph}"
  );
  for target in targets {
    let href = format!(r##"href="#{target}""##);
    assert_eq!(
      element_count(&paragraph, "a", &[&href]),
      1,
      "{target}: {paragraph}"
    );
  }
}

/// The amsmath Error a display's second waiting `\label` raises, whole.
pub(super) fn multiple_labels(lost: &str) -> String {
  format!(
    "Error:latex:amsmath Package amsmath Error: Multiple \\label's: label '{lost}' will be lost"
  )
}

/// A reference `<a>` to `#target` printing `text`, with its tooltip `title`.
pub(super) fn link(target: &str, title: &str, text: &str) -> String {
  format!(
    r##"<a href="#{target}" title="{title}" class="ltx_ref"><span class="ltx_text ltx_ref_tag">{text}</span></a>"##
  )
}

/// The paragraph `S2.p1.1` holding the references, whole.
pub(super) fn assert_see(html: &str, body: &str) {
  assert_element(
    html,
    "p",
    &[r#"id="S2.p1.1""#],
    &format!(r#"<p id="S2.p1.1" class="ltx_p">See {body}.</p>"#),
  );
}

/// `{align}`: a label on a `\nonumber` first row names the second row's number; `\ref` and `\eqref` link that row
/// (pdflatex "See 1 and (1)"). Red (MAIN1210T): both link the untagged row S2.Ex1.
#[test]
fn align_nonumber_row_label_names_the_next_row() {
  let html = html_of(
    repro!("amsmath_align_nonumber_row_label_names_the_next_row.tex"),
    0,
    0,
  );
  let row = link("S2.E1", "In 2 Two", "1");
  assert_see(&html, &format!("{row} and ({row})"));
}

/// `{align}`: a label on a `\notag` middle row names the row after it (pdflatex "See 2"). Red (MAIN1210T): it links the
/// `\notag` row S2.Ex1.
#[test]
fn align_notag_middle_row_label_names_the_next_row() {
  let html = html_of(
    repro!("amsmath_align_notag_middle_row_label_names_the_next_row.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.E2", "In 2 Two", "2"));
}

/// `{align}`: two labels before a tag err once, "Multiple \label's", and the first is lost (pdflatex one `!`, "See
/// 1"). Red (MAIN1210T): no Error.
#[test]
fn align_two_labels_lose_the_first() {
  let (html, log) = html_and_log_of(repro!("amsmath_align_two_labels_lose_the_first.tex"), 1, 0);
  assert_diagnostics(&log, &[&multiple_labels("c")]);
  assert_see(&html, &link("S2.E1", "In 2 Two", "1"));
}

/// `{align*}` tags no row and the `{equation}` after it empties `\df@label` (`\mathdisplay`, amsmath.sty:2800): the
/// label is lost, `\ref` undefined (pdflatex "See ??", "Reference `e' undefined"; the post's Warning "Missing Target
/// for Label"). Red (MAIN1210T): the section's "2".
#[test]
fn align_star_label_is_lost() {
  let (html, log) = html_and_log_of(repro!("amsmath_align_star_label_is_lost.tex"), 0, 1);
  assert_diagnostics(&log, &[
    "Warning:expected:ids Missing Target for Label: LABEL:e",
  ]);
  assert_see(
    &html,
    r#"<span class="ltx_ref ltx_missing_label ltx_ref_self">LABEL:e</span>"#,
  );
}

/// No-regression: `{gather}` makes the display tag on every row (amsmath.sty:1621-1627), so its labels stay on their
/// rows: a numbered row's names it, a `{gather*}` row's the section (pdflatex "See 1 and 2").
#[test]
fn gather_row_labels_name_their_rows() {
  let html = html_of(
    repro!("amsmath_gather_row_labels_name_their_rows.tex"),
    0,
    0,
  );
  assert_see(
    &html,
    &format!(
      "{} and {}",
      link("S2.E1", "In 2 Two", "1"),
      link("S2.Ex1", "2 Two", "2")
    ),
  );
}

/// `{flalign}`: a label on a `\nonumber` row names the next row (pdflatex "See 1"). Red (MAIN1210T): S2.Ex1.
#[test]
fn flalign_nonumber_row_label_names_the_next_row() {
  let html = html_of(
    repro!("amsmath_flalign_nonumber_row_label_names_the_next_row.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.E1", "In 2 Two", "1"));
}

/// `{alignat}`: a label on a `\nonumber` row names the next row (pdflatex "See 1"). Red (MAIN1210T): S2.Ex1.
#[test]
fn alignat_nonumber_row_label_names_the_next_row() {
  let html = html_of(
    repro!("amsmath_alignat_nonumber_row_label_names_the_next_row.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.E1", "In 2 Two", "1"));
}

/// No-regression: `{multline}` has one number; a label on its first line names it (pdflatex "See 1").
#[test]
fn multline_label_names_its_number() {
  let html = html_of(repro!("amsmath_multline_label_names_its_number.tex"), 0, 0);
  assert_see(&html, &link("S2.E1", "In 2 Two", "1"));
}

/// No-regression: a label in a `{split}` row names the `{equation}` around it (pdflatex "See 1").
#[test]
fn split_row_label_names_the_equation() {
  let html = html_of(
    repro!("amsmath_split_row_label_names_the_equation.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.E1", "In 2 Two", "1"));
}

/// `{subequations}` around an `{align}`: the block's label names the block, a `\nonumber` row's the next row's
/// sub-number (pdflatex "See 1 and 1a"). Red (MAIN1210T): the untagged row S2.E1.x1.
#[test]
fn subequations_align_nonumber_row_label_names_the_next_row() {
  let html = html_of(
    repro!("amsmath_subequations_align_nonumber_row_label_names_the_next_row.tex"),
    0,
    0,
  );
  assert_see(
    &html,
    &format!(
      "{} and {}",
      link("S2.E1", "In 2 Two", "1"),
      link("S2.E1.1", "In 1 ‣ 2 Two", "1a")
    ),
  );
}

/// `{align}`: a label on a `\nonumber` row names the next row's `\tag{T}` (pdflatex "See T"). Red (MAIN1210T): the
/// untagged row S2.Ex1.
#[test]
fn align_nonumber_row_label_names_the_next_tag() {
  let html = html_of(
    repro!("amsmath_align_nonumber_row_label_names_the_next_tag.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.Ex2", "In 2 Two", "T"));
}

/// No-regression, the kernel's `{eqnarray}` (not amsmath): `\@currentlabel` is the pre-advanced counter, so a
/// `\nonumber` row's label names the next number (latex.ltx:15750-15797; pdflatex "See 1").
#[test]
fn eqnarray_nonumber_row_label_names_the_next_number() {
  let html = html_of(
    repro!("eqnarray_nonumber_row_label_names_the_next_number.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.E1", "In 2 Two", "1"));
}

/// hyperref's `\autoref` of a `\nonumber` row's label names the next row's equation (pdflatex "See 1 and Equation 1",
/// `\equationautorefname~1`; the 2208.01343 shape). Red (MAIN1210T): "section 2".
#[test]
fn align_nonumber_row_label_autoref_names_the_equation() {
  let html = html_of(
    repro!("amsmath_align_nonumber_row_label_autoref_names_the_equation.tex"),
    0,
    0,
  );
  assert_see(
    &html,
    &format!(
      r##"{} and <a href="#S2.E1" title="1 ‣ 2 Two" class="ltx_ref ltx_refmacro_autoref"><span class="ltx_text ltx_ref_tag">{}</span></a>"##,
      link("S2.E1", "In 2 Two", "1"),
      "Equation\u{a0}1"
    ),
  );
}

/// AMSLABELCARRY: an `{align*}`'s label waits in the global `\df@label`, which no display end empties, for the next
/// `{align}`'s first tagged row (`\math@cr@@@align`, amsmath.sty:1833-1843; pdflatex "See 1"). Red (MAIN1211): the
/// section's "2" on the `{align*}` row; round 0: lost.
#[test]
fn align_star_label_names_the_next_align_row() {
  let html = html_of(
    repro!("amsmath_align_star_label_names_the_next_align_row.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.E1", "In 2 Two", "1"));
}

/// AMSLABELCARRY: `{gather}` makes the display tag on every row (`\math@cr@@@gather`, amsmath.sty:1621-1627), so its
/// first row takes an `{align*}`'s waiting label (pdflatex "See 1"). Red (MAIN1211): "2"; round 0: lost.
#[test]
fn align_star_label_names_the_next_gather_row() {
  let html = html_of(
    repro!("amsmath_align_star_label_names_the_next_gather_row.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.E1", "In 2 Two", "1"));
}

/// AMSLABELCARRY: a `{multline}`'s one tag takes the waiting label (`\rendmultline@`, amsmath.sty:2631-2648; pdflatex
/// "See 1"). Red (MAIN1211): "2"; round 0: lost.
#[test]
fn align_star_label_names_the_next_multline() {
  let html = html_of(
    repro!("amsmath_align_star_label_names_the_next_multline.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.E1", "In 2 Two", "1"));
}

/// AMSLABELCARRY: amsmath's `\[` (`{equation*}`) empties `\df@label` (amsmath.sty:2800), so the `{align}` after it
/// takes nothing (pdflatex "See ??", "Reference `a' undefined"). Red (MAIN1211): the section's "2".
#[test]
fn align_star_label_bracket_display_clears_it() {
  let (html, log) = html_and_log_of(
    repro!("amsmath_align_star_label_bracket_display_clears_it.tex"),
    0,
    1,
  );
  assert_diagnostics(&log, &[
    "Warning:expected:ids Missing Target for Label: LABEL:a",
  ]);
  assert_see(
    &html,
    r#"<span class="ltx_ref ltx_missing_label ltx_ref_self">LABEL:a</span>"#,
  );
}

/// AMSLABELCARRY: the next `{align}`'s own `\label` meets the carried one, "Multiple \label's" (amsmath.sty:1230-1236;
/// pdflatex one `!`, "See ?? and 1"). Red (MAIN1211) and round 0: no Error.
#[test]
fn align_star_label_meets_the_next_align_label() {
  let (html, log) = html_and_log_of(
    repro!("amsmath_align_star_label_meets_the_next_align_label.tex"),
    1,
    1,
  );
  assert_diagnostics(&log, &[
    &multiple_labels("a"),
    "Warning:expected:ids Missing Target for Label: LABEL:a",
  ]);
  assert_see(
    &html,
    &format!(
      r#"<span class="ltx_ref ltx_missing_label ltx_ref_self">LABEL:a</span> and {}"#,
      link("S2.E1", "In 2 Two", "1")
    ),
  );
}

/// AMSLABELCARRY: a `{gather}` row's and a `{multline}`'s own `\label` meet the carried one (pdflatex two `!`, "See ??,
/// 1, ?? and 3"). Red (MAIN1211) and round 0: no Error.
#[test]
fn carried_label_meets_gather_and_multline_labels() {
  let (html, log) = html_and_log_of(
    repro!("amsmath_carried_label_meets_gather_and_multline_labels.tex"),
    2,
    1,
  );
  assert_diagnostics(&log, &[
    &multiple_labels("a"),
    &multiple_labels("c"),
    "Warning:expected:ids Missing Target for Label: LABEL:a,LABEL:c",
  ]);
  let missing = |key: &str| {
    format!(r#"<span class="ltx_ref ltx_missing_label ltx_ref_self">LABEL:{key}</span>"#)
  };
  assert_see(
    &html,
    &format!(
      "{}, {}, {} and {}",
      missing("a"),
      link("S2.E1", "In 2 Two", "1"),
      missing("c"),
      link("S2.E3", "In 2 Two", "3")
    ),
  );
}

/// AMSLABELCARRY: a `$$` display, `{multline*}` (no tag) and the kernel's `{eqnarray}` leave `\df@label`; the
/// `{align}` after them takes it (pdflatex "See 2"). Red (MAIN1211): the section's "2" on the `{align*}` row S2.Ex1;
/// round 0: lost.
#[test]
fn carried_label_passes_untagged_displays() {
  let html = html_of(
    repro!("amsmath_carried_label_passes_untagged_displays.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.E2", "In 2 Two", "2"));
}

/// ntheorem's `[amsmath,thmmarks]` `\endalign` tags the last row (`\SetOnlyEndMark`, ntheorem.sty:371-387), which
/// makes an `{align*}`'s waiting label there, `\@currentlabel` the section (pdflatex "See 2"; siamart, witness
/// 2506.19332). Red (round 0): lost; round 1 before this: the next `{align}`'s row.
#[test]
fn ntheorem_thmmarks_align_star_label_names_its_last_row() {
  let html = html_of(
    repro!("amsmath_ntheorem_thmmarks_align_star_label_names_its_last_row.tex"),
    0,
    0,
  );
  assert_see(&html, &link("S2.Ex2", "2 Two", "2"));
}

/// `\tag*{}` and `\tag{}` set `\iftag@` (`\tag@in@align`, amsmath.sty:1253-1263): the row takes the waiting label
/// though it prints nothing (pdflatex "See [] and []"). The links only: the printed text (ours "1", "() ‣ 2") is row
/// EMPTYTAGROW. Red (round 0): a links the third row S2.E1; (MAIN1211): a the untagged row S2.Ex1.
#[test]
fn align_empty_tag_row_takes_the_label() {
  let html = html_of(
    repro!("amsmath_align_empty_tag_row_takes_the_label.tex"),
    0,
    0,
  );
  assert_link_targets(&html, &["S2.Ex2", "S2.Ex4"]);
}

/// A `\tag*{}` row's own `\label`, after or before the tag, names that row (pdflatex "See [] and []"). The links only
/// (EMPTYTAGROW). Red (round 0): a lost, b the next row S2.E1.
#[test]
fn align_empty_tag_last_row_takes_its_label() {
  let html = html_of(
    repro!("amsmath_align_empty_tag_last_row_takes_its_label.tex"),
    0,
    0,
  );
  assert_link_targets(&html, &["S2.Ex2", "S2.Ex3"]);
}

/// Round 2: `\tag{B}\notag` keeps the tag (amsmath's `\notag` only clears `\@eqnswfalse`), so that row takes the label
/// the display before left (pdflatex "See B and ??"; witness 1312.1622). Red: round 1 one Error, "Multiple \label's:
/// label 'a' will be lost" (the row's tag dropped, the carried `a` met `b`); MAIN1211 "A and 2", no (B).
#[test]
fn align_tag_notag_row_takes_the_carried_label() {
  let (html, log) = html_and_log_of(
    repro!("amsmath_align_tag_notag_row_takes_the_carried_label.tex"),
    0,
    1,
  );
  assert_diagnostics(&log, &[
    "Warning:expected:ids Missing Target for Label: LABEL:b",
  ]);
  assert_see(
    &html,
    &format!(
      r#"{} and <span class="ltx_ref ltx_missing_label ltx_ref_self">LABEL:b</span>"#,
      link("S2.Ex3", "In 2 Two", "B")
    ),
  );
}

/// Round 2: a trailing `\\` opens a numbered empty last row, which makes the waiting label (amsmath.sty:1240-1252,
/// 1833-1843); normalization prunes that row, so the last kept row takes the label, which never reaches the next
/// display (pdflatex "See 1 and 2"; ours prints the section's "2" and its title, row AMSEMPTYLASTROW). The label on the only row
/// (witness 2606.12409) and on the first of three (witness 1810.05854). Red: round 1 one Error, "Multiple \label's:
/// label 'a' will be lost", in each.
#[test]
fn align_trailing_numbered_row_takes_the_label() {
  for (repro, row) in [
    (
      repro!("amsmath_align_trailing_numbered_row_takes_the_label.tex"),
      "S2.Ex1",
    ),
    (
      repro!("amsmath_align_trailing_numbered_row_takes_the_first_row_label.tex"),
      "S2.Ex3",
    ),
  ] {
    let html = html_of(repro, 0, 0);
    assert_see(
      &html,
      &format!(
        "{} and {}",
        link(row, "2 Two", "2"),
        link("S2.E2", "In 2 Two", "2")
      ),
    );
  }
}

/// Round 2: a class binding's own `{equation}` (aa's, which aadmbook takes; mn2e's, revtex3's alike) empties the label
/// an `{align*}` left, as amsmath's `\mathdisplay` does (amsmath.sty:2800; pdflatex "See ??, 1 and 2"; witness
/// 1408.4895). Red: round 1 one Error, "Multiple \label's: label 'a' will be lost".
#[test]
fn aa_equation_clears_the_carried_label() {
  let (html, log) = html_and_log_of(
    repro!("amsmath_aa_equation_clears_the_carried_label.tex"),
    0,
    1,
  );
  assert_diagnostics(&log, &[
    "Warning:expected:ids Missing Target for Label: LABEL:a",
  ]);
  assert_see(
    &html,
    &format!(
      r#"<span class="ltx_ref ltx_missing_label ltx_ref_self">LABEL:a</span>, {} and {}"#,
      link("S2.E1", "In 2 Two", "1"),
      link("S2.E2", "In 2 Two", "2")
    ),
  );
}

/// Round 3: an `\intertext` or `\noalign{\smallskip}` between the label's row and the pruned numbered empty last row
/// (amsmath.sty:1187-1199, 1833-1843): the nearest real row above takes the label, never the pseudo-row (pdflatex
/// "See 1 and 2"; ours the section's "2", row AMSEMPTYLASTROW). Red: round 2 one Warning, "Missing Target for Label:
/// LABEL:a", in each (the label went to the pseudo-row, which keeps none).
#[test]
fn align_pseudo_row_before_trailing_numbered_row_passes_the_label_up() {
  for repro in [
    repro!("amsmath_align_intertext_before_trailing_row_takes_the_label.tex"),
    repro!("amsmath_align_noalign_before_trailing_row_takes_the_label.tex"),
  ] {
    let html = html_of(repro, 0, 0);
    assert_see(
      &html,
      &format!(
        "{} and {}",
        link("S2.Ex1", "2 Two", "2"),
        link("S2.E2", "In 2 Two", "2")
      ),
    );
  }
}

/// Round 3: under ntheorem's `[amsmath,thmmarks]` the `\nonumber` empty last row after an `\intertext` is tagged
/// (`\SetOnlyEndMark`, ntheorem.sty:371-387) and makes the label; normalization prunes it, so the nearest real row
/// above takes it (pdflatex "See 2 and 1"). Red: round 2 one Warning, "Missing Target for Label: LABEL:a".
#[test]
fn ntheorem_thmmarks_align_intertext_label_names_its_last_row() {
  let html = html_of(
    repro!("amsmath_ntheorem_thmmarks_align_intertext_label_names_its_last_row.tex"),
    0,
    0,
  );
  assert_see(
    &html,
    &format!(
      "{} and {}",
      link("S2.Ex1", "2 Two", "2"),
      link("S2.E1", "In 2 Two", "1")
    ),
  );
}
