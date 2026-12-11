//! Guards for AMSNONUMLABEL: a `\label` on an amsmath align-family row left untagged (`\nonumber`, `\notag`, a
//! starred environment) names the next tagged row of the display, as amsmath does: `\label@in@display` keeps the key in
//! `\df@label` (amsmath.sty:1230-1236) and `\make@display@tag` makes the label in the next row `\math@cr@@@align` tags
//! (:1240-1252, :1833-1843). A second `\label` before a tag errs "Multiple \label's" and loses the first; a key no
//! tagged row takes is lost (pdflatex `??`). OXIDIZED_DESIGN_DIVERGENCES #813. Each guard converts its repro under
//! `tools/perfect_kernel/repros/cross-references/` to HTML (the reference text is the post cross-referencer's) and
//! asserts the Error and Warning counts and the referencing paragraph whole: its links name the tagged row's id and
//! number. The guards marked no-regression pin the forms whose labels the change leaves alone (`{gather}`,
//! `{multline}`, `{split}` in `{equation}`, the kernel's `{eqnarray}`). Witness 2208.01343.
use latexml::util::test::assert_element;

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
  std::fs::read_to_string(workdir.path().join("t.html")).expect("read t.html")
}

/// A reference `<a>` to `#target` printing `text`, with its tooltip `title`.
fn link(target: &str, title: &str, text: &str) -> String {
  format!(
    r##"<a href="#{target}" title="{title}" class="ltx_ref"><span class="ltx_text ltx_ref_tag">{text}</span></a>"##
  )
}

/// The paragraph `S2.p1.1` holding the references, whole.
fn assert_see(html: &str, body: &str) {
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
  let html = html_of(repro!("amsmath_align_two_labels_lose_the_first.tex"), 1, 0);
  assert_see(&html, &link("S2.E1", "In 2 Two", "1"));
}

/// `{align*}` tags no row and the `{equation}` after it clears `\df@label`: the label is lost, `\ref` undefined
/// (pdflatex "See ??", "Reference `e' undefined"; the post's Warning "Missing Target for Label"). Red (MAIN1210T):
/// the section's "2".
#[test]
fn align_star_label_is_lost() {
  let html = html_of(repro!("amsmath_align_star_label_is_lost.tex"), 0, 1);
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
