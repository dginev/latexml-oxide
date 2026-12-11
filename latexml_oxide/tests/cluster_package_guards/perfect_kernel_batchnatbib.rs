//! Red/green guards for batch NATBIB: natbib's apalike label `\bibitem[Maes, 1995]{maes}` (no `(year)`) split at its
//! first `, ` into author and year, as natbib.sty:1005-1012 `\NAT@apalk` does, where Perl took the trailing digits as
//! the year ("(Maes,, 1995)", KNOWN_PERL_ERRORS #1332, OXIDIZED_DESIGN_DIVERGENCES #1161). Each guard converts its repro
//! under `tools/perfect_kernel/repros/index-bib/` to HTML with no Error or Warning and asserts the paragraph whole,
//! against pdflatex. Witness 2505.11584.
use latexml::util::test::assert_element;

use super::perfect_kernel_batch78j::{html_of, html_of_with};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// The bare label's split (`\NAT@bare` → `\NAT@apalk`): a year with a suffix, two authors, "et al.", a braced author
/// holding its own `, `, a whole-braced label, a braced `(` before `, <year>` or `(year)` (2605.20003); the `(year)`
/// label as before; `\citealp`/`\citeauthor`/`\citeyear`/`\citeyearpar`/`\citealt`; and `\citet*`/`\citep*`, whose
/// full authors are empty (they printed the label). Red (MAIN999): "(Maes,, 1995)", "Maes, (1995)", "(Maes, 1995a, )",
/// "Maes, 1995 (1995)", "(Group et al., 2011, EBCTCG)". Repro index-bib/natbib_apalike_label_splits_at_comma.
#[test]
fn natbib_apalike_label_splits_at_comma() {
  let html = html_of(repro!("index-bib/natbib_apalike_label_splits_at_comma.tex"));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">A <cite class="ltx_cite ltx_citemacro_citep">(Maes, <a href="#bib.bib1" title="" class="ltx_ref">1995</a>)</cite>, <cite class="ltx_cite ltx_citemacro_citet">Maes (<a href="#bib.bib1" title="" class="ltx_ref">1995</a>)</cite>. B <cite class="ltx_cite ltx_citemacro_citep">(Maes, <a href="#bib.bib2" title="" class="ltx_ref">1995a</a>)</cite>, <cite class="ltx_cite ltx_citemacro_citet">Maes (<a href="#bib.bib2" title="" class="ltx_ref">1995a</a>)</cite>. C <cite class="ltx_cite ltx_citemacro_citep">(Smith and Jones, <a href="#bib.bib3" title="" class="ltx_ref">2001</a>)</cite>, <cite class="ltx_cite ltx_citemacro_citet">Smith and Jones (<a href="#bib.bib3" title="" class="ltx_ref">2001</a>)</cite>. D <cite class="ltx_cite ltx_citemacro_citep">(Smith et al., <a href="#bib.bib4" title="" class="ltx_ref">2001</a>)</cite>, <cite class="ltx_cite ltx_citemacro_citet">Smith et al. (<a href="#bib.bib4" title="" class="ltx_ref">2001</a>)</cite>.
E <cite class="ltx_cite ltx_citemacro_citep">(Maes, <a href="#bib.bib5" title="" class="ltx_ref">1995</a>)</cite>, <cite class="ltx_cite ltx_citemacro_citet">Maes (<a href="#bib.bib5" title="" class="ltx_ref">1995</a>)</cite>. F <cite class="ltx_cite ltx_citemacro_citep">Maes, <a href="#bib.bib1" title="" class="ltx_ref">1995</a></cite>; <cite class="ltx_cite ltx_citemacro_citeauthor"><a href="#bib.bib1" title="" class="ltx_ref">Maes</a></cite>; <cite class="ltx_cite ltx_citemacro_citeyear"><a href="#bib.bib1" title="" class="ltx_ref">1995</a></cite>; <cite class="ltx_cite ltx_citemacro_citeyearpar">(<a href="#bib.bib1" title="" class="ltx_ref">1995</a>)</cite>;
<cite class="ltx_cite ltx_citemacro_citet">Maes <a href="#bib.bib1" title="" class="ltx_ref">1995</a></cite>. G <cite class="ltx_cite ltx_citemacro_citep">(Smith, Jones, <a href="#bib.bib6" title="" class="ltx_ref">2002</a>)</cite>, <cite class="ltx_cite ltx_citemacro_citet">Smith, Jones (<a href="#bib.bib6" title="" class="ltx_ref">2002</a>)</cite>; <cite class="ltx_cite ltx_citemacro_citep">(Maes, <a href="#bib.bib7" title="" class="ltx_ref">1996</a>)</cite>. H <cite class="ltx_cite ltx_citemacro_citet">Maes (<a href="#bib.bib1" title="" class="ltx_ref">1995</a>)</cite>; <cite class="ltx_cite ltx_citemacro_citep">(Maes, <a href="#bib.bib1" title="" class="ltx_ref">1995</a>)</cite>. I <cite class="ltx_cite ltx_citemacro_citep">(Group (EBCTCG) et al., <a href="#bib.bib8" title="" class="ltx_ref">2011</a>)</cite>,
<cite class="ltx_cite ltx_citemacro_citet">Group (EBCTCG) et al. (<a href="#bib.bib8" title="" class="ltx_ref">2011</a>)</cite>; <cite class="ltx_cite ltx_citemacro_citep">(Group (EBCTCG) et al., <a href="#bib.bib9" title="" class="ltx_ref">2012</a>)</cite>, <cite class="ltx_cite ltx_citemacro_citet">Group (EBCTCG) et al. (<a href="#bib.bib9" title="" class="ltx_ref">2012</a>)</cite>.</p>"##,
  );
}

/// The `\citename{Jones et al., }1990` label (natbib.sty:1029 hands name and year to `\NAT@apalk`), and the apalike
/// label in numbers mode, both on the label's other code paths. Red (MAIN999): "Maes, [1]", "Jones et al., [2]", the
/// author "Jones et al.,". Repro index-bib/natbib_citename_label_splits_at_comma.
#[test]
fn natbib_citename_label_splits_at_comma() {
  let html = html_of(repro!(
    "index-bib/natbib_citename_label_splits_at_comma.tex"
  ));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">A <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[<a href="#bib.bib1" title="" class="ltx_ref">1</a>]</cite>, <cite class="ltx_cite ltx_citemacro_citet">Maes [<a href="#bib.bib1" title="" class="ltx_ref">1</a>]</cite>; <cite class="ltx_cite ltx_citemacro_citeauthor"><a href="#bib.bib1" title="" class="ltx_ref">Maes</a></cite>; <cite class="ltx_cite ltx_citemacro_citeyear"><a href="#bib.bib1" title="" class="ltx_ref">1995</a></cite>. B <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[<a href="#bib.bib2" title="" class="ltx_ref">2</a>]</cite>, <cite class="ltx_cite ltx_citemacro_citet">Jones et al. [<a href="#bib.bib2" title="" class="ltx_ref">2</a>]</cite>; <cite class="ltx_cite ltx_citemacro_citeauthor"><a href="#bib.bib2" title="" class="ltx_ref">Jones et al.</a></cite>;
<cite class="ltx_cite ltx_citemacro_citeyear"><a href="#bib.bib2" title="" class="ltx_ref">1990</a></cite>.</p>"##,
  );
}

// NATEXLABNUM: natbib's numbers mode prints no `\natexlab` letter (natbib.sty:645-674).

/// natbib's numbers mode prints no `\natexlab` letter: `\NAT@set@cites` (natbib.sty:645-674) defines `\natexlab##1{}` at
/// begin document, and the `.bbl`'s `\providecommand{\natexlab}[1]{#1}` keeps it. Red (MAIN1317): "First, 2025a."
/// (Perl natbib.sty.ltxml:672 alike). Witness 2511.18538. Repro index-bib/natexlab_numbers_prints_no_letter.
#[test]
fn natexlab_numbers_prints_no_letter() {
  let html = html_of(repro!("index-bib/natexlab_numbers_prints_no_letter.tex"));
  assert_element(
    &html,
    "li",
    &["id=\"bib.bib1\""],
    r##"<li id="bib.bib1" class="ltx_bibitem"><span class="ltx_tag ltx_role_refnum ltx_tag_bibitem">[1]</span>
<span class="ltx_bibblock"> A. Ahmad. First, 2025.

</span></li>"##,
  );
}

/// The `super` option sets `\ifNAT@numbers` too (natbib.sty:244-245): no letter. Red (MAIN1317): "First, 2025a.". The
/// list label "1" (pdflatex "[1]") is a residual outside this mechanism, so the entry's block is asserted. Repro
/// index-bib/natexlab_super_prints_no_letter.
#[test]
fn natexlab_super_prints_no_letter() {
  let html = html_of(repro!("index-bib/natexlab_super_prints_no_letter.tex"));
  assert_element(
    &html,
    "span",
    &["class=\"ltx_bibblock\""],
    r##"<span class="ltx_bibblock"> A. Ahmad. First, 2025.

</span>"##,
  );
}

/// `\setcitestyle{numbers}` in the preamble of an optionless natbib (natbib.sty:320-321): the begin-document
/// `\NAT@set@cites` reads it. Red (MAIN1317): "First, 2025a.". The list label "(1)" (pdflatex "[1]") is a residual
/// outside this mechanism, so the entry's block is asserted. Repro index-bib/natexlab_setcitestyle_numbers_prints_no_letter.
#[test]
fn natexlab_setcitestyle_numbers_prints_no_letter() {
  let html = html_of(repro!(
    "index-bib/natexlab_setcitestyle_numbers_prints_no_letter.tex"
  ));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">(<a href="#bib.bib1" title="" class="ltx_ref">1</a>)</cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">(<a href="#bib.bib2" title="" class="ltx_ref">2</a>)</cite>.</p>"##,
  );
  assert_element(
    &html,
    "span",
    &["class=\"ltx_bibblock\""],
    r##"<span class="ltx_bibblock"> A. Ahmad. First, 2025.

</span>"##,
  );
}

/// `\bibpunct{[}{]}{,}{n}{}{,}` after `\begin{document}` re-runs `\NAT@set@cites` through `\NAT@@setcites`
/// (natbib.sty:301, 347), the path of `\setcitestyle` and `\citestyle` there too. Red (MAIN1317): "First, 2025a.". Repro
/// index-bib/natexlab_bibpunct_in_body_prints_no_letter.
#[test]
fn natexlab_bibpunct_in_body_prints_no_letter() {
  let html = html_of(repro!(
    "index-bib/natexlab_bibpunct_in_body_prints_no_letter.tex"
  ));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[<a href="#bib.bib1" title="" class="ltx_ref">1</a>]</cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[<a href="#bib.bib2" title="" class="ltx_ref">2</a>]</cite>.</p>"##,
  );
  assert_element(
    &html,
    "li",
    &["id=\"bib.bib1\""],
    r##"<li id="bib.bib1" class="ltx_bibitem"><span class="ltx_tag ltx_role_refnum ltx_tag_bibitem">[1]</span>
<span class="ltx_bibblock"> A. Ahmad. First, 2025.

</span></li>"##,
  );
}

/// Numbers mode's `\citet`/`\citealp`/`\citeyear`/`\citeyearpar`/`\citeauthor` read the label's year with `\natexlab`
/// empty: "Ahmad et al. [1], 2, 2025, [2025], Ahmad et al.." as pdflatex. Red (MAIN1317): "2025a, [2025b]". Repro
/// index-bib/natexlab_numbers_citet_citeyear.
#[test]
fn natexlab_numbers_citet_citeyear() {
  let html = html_of(repro!("index-bib/natexlab_numbers_citet_citeyear.tex"));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_citemacro_citet">Ahmad et al. [<a href="#bib.bib1" title="" class="ltx_ref">1</a>]</cite>, <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep"><a href="#bib.bib2" title="" class="ltx_ref">2</a></cite>, <cite class="ltx_cite ltx_citemacro_citeyear"><a href="#bib.bib1" title="" class="ltx_ref">2025</a></cite>, <cite class="ltx_cite ltx_citemacro_citeyearpar">[<a href="#bib.bib2" title="" class="ltx_ref">2025</a>]</cite>, <cite class="ltx_cite ltx_citemacro_citeauthor"><a href="#bib.bib1" title="" class="ltx_ref">Ahmad et al.</a></cite>.</p>"##,
  );
  assert_element(
    &html,
    "li",
    &["id=\"bib.bib1\""],
    r##"<li id="bib.bib1" class="ltx_bibitem"><span class="ltx_tag ltx_role_refnum ltx_tag_bibitem">[1]</span>
<span class="ltx_bibblock"> A. Ahmad. First, 2025.

</span></li>"##,
  );
}

/// A class that loads natbib in numbers mode itself: elsarticle.cls:1240-1243 (`numbers` unless `authoryear`). Red
/// (MAIN1317): "First, 2025a.". Repro index-bib/natexlab_elsarticle_numbers_prints_no_letter.
#[test]
fn natexlab_elsarticle_numbers_prints_no_letter() {
  let html = html_of(repro!(
    "index-bib/natexlab_elsarticle_numbers_prints_no_letter.tex"
  ));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bib1" title="" class="ltx_ref">1</a>]</cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bib2" title="" class="ltx_ref">2</a>]</cite>.</p>"##,
  );
  assert_element(
    &html,
    "li",
    &["id=\"bib.bib1\""],
    r##"<li id="bib.bib1" class="ltx_bibitem"><span class="ltx_tag ltx_role_refnum ltx_tag_bibitem">[1]</span>
<span class="ltx_bibblock"> A. Ahmad. First, 2025.

</span></li>"##,
  );
}

/// No-regression guard (the brief's): author-year natbib prints the letter everywhere (natbib.sty:672). Repro
/// index-bib/natexlab_authoryear_prints_letter.
#[test]
fn natexlab_authoryear_prints_letter() {
  let html = html_of(repro!("index-bib/natexlab_authoryear_prints_letter.tex"));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_citemacro_citep">(Ahmad et al., <a href="#bib.bib1" title="" class="ltx_ref">2025a</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citet">Ahmad et al. (<a href="#bib.bib2" title="" class="ltx_ref">2025b</a>)</cite>; <cite class="ltx_cite ltx_citemacro_citeyear"><a href="#bib.bib1" title="" class="ltx_ref">2025a</a></cite>.</p>"##,
  );
  assert_element(
    &html,
    "li",
    &["id=\"bib.bib1\""],
    r##"<li id="bib.bib1" class="ltx_bibitem"><span class="ltx_tag ltx_role_refnum ltx_tag_bibitem">Ahmad et al. (2025a)</span>
<span class="ltx_bibblock"> A. Ahmad. First, 2025a.

</span></li>"##,
  );
}

/// No-regression guard (the brief's): without natbib the `.bbl`'s own `\providecommand{\natexlab}[1]{#1}` prints the
/// letter. Repro index-bib/natexlab_without_natbib_prints_letter.
#[test]
fn natexlab_without_natbib_prints_letter() {
  let html = html_of(repro!(
    "index-bib/natexlab_without_natbib_prints_letter.tex"
  ));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bibx1" title="" class="ltx_ref">Ahmad et al.(2025a)</a>]</cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bibx2" title="" class="ltx_ref">Ahmad et al.(2025b)</a>]</cite>.</p>"##,
  );
  assert_element(
    &html,
    "li",
    &["id=\"bib.bibx1\""],
    r##"<li id="bib.bibx1" class="ltx_bibitem"><span class="ltx_tag ltx_tag_bibitem">[Ahmad et al.(2025a)]</span>
<span class="ltx_bibblock"> A. Ahmad. First, 2025a.

</span></li>"##,
  );
}

// NATEXLABNUM round 1.

/// natbib's begin-document `\NAT@set@cites` (natbib.sty:674) joins the begindocument hook under natbib's label, so
/// code lthooks runs after it stands: the document's own `\AtBeginDocument` (top-level, last) after the natbib load
/// (`#`-bearing) and before it (`#`-free), and a raw class's added after its natbib load. A package that empties
/// `\NAT@set@cites` (nmbib.sty:89-95) keeps the `.bbl`'s letter (no-regression row). Red (NATEXLABNUM r0, the binding's
/// private store ran after the L3 hook): "First, 2025." in the first three. Repros
/// index-bib/natexlab_{document_hook_after_natbib,document_hook_before_natbib,class_hook_after_natbib,
/// empty_set_cites_keeps_letter}.
#[test]
fn natexlab_begin_document_hook_order() {
  // (the entry's block: the list label is not this mechanism's, and pdflatex's emptied-`\NAT@set@cites` row cites
  // author-year with no label where ours numbers it "[1]")
  let entry =
    |block: &str| format!("<span class=\"ltx_bibblock\"> A. Ahmad. First, {block}.\n\n</span>");
  let rows = [
    (
      html_of(repro!("index-bib/natexlab_document_hook_after_natbib.tex")),
      entry("2025(a)"),
    ),
    (
      html_of(repro!("index-bib/natexlab_document_hook_before_natbib.tex")),
      entry("2025<span id=\"bib.bib1.2\" class=\"ltx_text ltx_font_bold\">a</span>"),
    ),
    (
      html_of_with(repro!("index-bib/natexlab_class_hook_after_natbib.tex"), &[
        (
          "natexlab_class_hook_after_natbib.cls",
          repro!("index-bib/natexlab_class_hook_after_natbib.cls"),
        ),
      ]),
      entry("2025(a)"),
    ),
    (
      html_of(repro!(
        "index-bib/natexlab_empty_set_cites_keeps_letter.tex"
      )),
      entry("2025a"),
    ),
  ];
  for (html, block) in &rows {
    assert_element(html, "span", &["class=\"ltx_bibblock\""], block);
  }
}

/// A `.bib` database and no `.bbl`: the post stage builds the list, and numbered natbib's `\citeyear` prints no
/// same-author-year letter (natbib.sty:645-674; Perl MakeBibliography.pm:465 adds it in every style). Red (MAIN1317,
/// NATEXLABNUM r0): "2025b". Repro index-bib/natexlab_bib_numbers_citeyear.
#[test]
fn natexlab_bib_numbers_citeyear() {
  let html = html_of_with(repro!("index-bib/natexlab_bib_numbers_citeyear.tex"), &[(
    "natexlab_bib_numbers_citeyear.bib",
    repro!("index-bib/natexlab_bib_numbers_citeyear.bib"),
  )]);
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_citemacro_citet">Ahmad et al. [<a href="#bib.bib1" title="First" class="ltx_ref">1</a>]</cite>, <cite class="ltx_cite ltx_citemacro_citeyear"><a href="#bib.bib2" title="Second" class="ltx_ref">2025</a></cite>.</p>"##,
  );
}

// NATEXLABNUM round 2.

/// The entry's block of each row's first bibliography item.
fn first_block(html: &str, block: &str) {
  assert_element(
    html,
    "span",
    &["class=\"ltx_bibblock\""],
    &format!("<span class=\"ltx_bibblock\"> A. Ahmad. First, {block}.\n\n</span>"),
  );
}

/// natbib loaded while the begin-document hook runs (quantumarticle's `[aps]` compatibility mode, quantumarticle_cls.rs's
/// `\AtBeginDocument` load; quantumarticle.cls:1474-1477 `\AtEndPreamble`) runs natbib.sty:674's `\NAT@set@cites` at
/// once, so it is the binding's last statement: no load-time `\natexlab` after it undoes it. Red (NATEXLABNUM r1):
/// `\citeyear` "2025b", "First, 2025a.". Repro index-bib/natexlab_quantumarticle_late_natbib.
#[test]
fn natexlab_quantumarticle_late_natbib() {
  let html = html_of(repro!("index-bib/natexlab_quantumarticle_late_natbib.tex"));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bib1" title="" class="ltx_ref">1</a>]</cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bib2" title="" class="ltx_ref">2</a>]</cite>, <cite class="ltx_cite ltx_citemacro_citeyear"><a href="#bib.bib2" title="" class="ltx_ref">2025</a></cite>.</p>"##,
  );
  first_block(&html, "2025");
}

/// A stand-in's copy (the paper's icml2025.sty, read over the icml binding) whose `\setcitestyle{authoryear,…}`
/// (icml2025.sty:577) follows a passed `numbers`: the `\ifNAT@numbers` the binding's setter lets stands for the document,
/// as its citation style does, so the letter prints (2503.03656). Red (NATEXLABNUM r1): "Ahmad et al. (2025)",
/// "First, 2025.". The second row, no stand-in (the setter in the document's preamble), is a no-regression row (the
/// brief's). Repros index-bib/natexlab_stand_in_copy_setcitestyle (+ `.sty`),
/// index-bib/natexlab_setcitestyle_authoryear_after_numbers.
#[test]
fn natexlab_setcitestyle_authoryear_after_numbers() {
  let html = html_of_with(
    repro!("index-bib/natexlab_stand_in_copy_setcitestyle.tex"),
    &[(
      "icml2025.sty",
      repro!("index-bib/natexlab_stand_in_copy_setcitestyle.sty"),
    )],
  );
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_citemacro_citet">Ahmad et al. (<a href="#bib.bib1" title="" class="ltx_ref">2025a</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citep">(Ahmad et al., <a href="#bib.bib2" title="" class="ltx_ref">2025b</a>)</cite>.</p>"##,
  );
  first_block(&html, "2025a");
  let html = html_of(repro!(
    "index-bib/natexlab_setcitestyle_authoryear_after_numbers.tex"
  ));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_citemacro_citet">Ahmad et al. (<a href="#bib.bib1" title="" class="ltx_ref">2025a</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citet">Ahmad et al. (<a href="#bib.bib2" title="" class="ltx_ref">2025b</a>)</cite>.</p>"##,
  );
  first_block(&html, "2025a");
}

/// Every AAS class cites author-year after its natbib load (aastex.cls 5.2:140-142, aastex631.cls:333-334,
/// emulateapj.cls:194-195 `\@citestyle{aas}`), over the REVTeX binding's numbers: author-year citations, and the letter
/// prints (1310.1926, 2510.16668). Red (NATEXLABNUM r1): "See Ahmad et al. [1] and [2], 2025.", "First, 2025." (MAIN1317
/// the same numbers with the letter). Repro index-bib/natexlab_aas_class_authoryear.
#[test]
fn natexlab_aas_class_authoryear() {
  let html = html_of(repro!("index-bib/natexlab_aas_class_authoryear.tex"));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p id="p1.1" class="ltx_p">See <cite class="ltx_cite ltx_citemacro_citet">Ahmad et al. (<a href="#bib.bib1" title="" class="ltx_ref">2025a</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citep">(Ahmad et al. <a href="#bib.bib2" title="" class="ltx_ref">2025b</a>)</cite>, <cite class="ltx_cite ltx_citemacro_citeyear"><a href="#bib.bib2" title="" class="ltx_ref">2025b</a></cite>.</p>"##,
  );
  first_block(&html, "2025a");
}
