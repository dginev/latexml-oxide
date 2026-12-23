//! Citation labels filled in by the post cross-referencer from each bibref's
//! `show` pattern — Perl `CrossRef::make_bibcite` (CrossRef.pm:498-644). The
//! bibliography and the links are built by the post stage, so every guard
//! converts to HTML: in one process (`--dest t.html`) and through the split
//! post session the corpus uses (`t.tex → t.xml`, then `--whatsin=xml t.xml`).
use std::process::Command;

use super::perfect_kernel_batch46::{error_count, warning_count};

const RAW: &str = "--preload=[rawstyles,rawclasses]latexml.sty";

const CROSSREF_TEX: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_crossref.tex");
const CROSSREF_BIB: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_crossref.bib");
const NATBIB_TEX: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_natbib.tex");
const NATBIB_BIB: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_natbib.bib");
const NUMBERS_TEX: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_natbib_numbers.tex");
const SUPER_TEX: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_natbib_super.tex");
const NUMBERS_BIB: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_natbib_numbers.bib");
const ONCE_TEX: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_biblatex_bbl_once.tex");
const ONCE_BBL: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_biblatex_bbl_once.bbl");
const BIBLATEX_TEX: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_biblatex_bbl.tex");
const BIBLATEX_BBL: &str =
  include_str!("../../../tools/perfect_kernel/repros/index-bib/bibref_show_biblatex_bbl.bbl");

/// Convert `t.tex` (with side `files`) to HTML in one process. Returns
/// (ANSI-stripped stderr, HTML).
fn convert_html(tex: &str, files: &[(&str, &str)]) -> (String, String) {
  convert_html_with(tex, files, RAW)
}

/// [`convert_html`] under `preload` (a `--preload=…` argument).
pub(super) fn convert_html_with(
  tex: &str,
  files: &[(&str, &str)],
  preload: &str,
) -> (String, String) {
  convert_source_html("t.tex", tex, files, preload)
}

/// [`convert_html_with`] of a source file `name` (a `.tex`, or a `.bib` converted on its own).
fn convert_source_html(
  name: &str,
  source: &str,
  files: &[(&str, &str)],
  preload: &str,
) -> (String, String) {
  let bin = env!("CARGO_BIN_EXE_latexml_oxide");
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join(name), source).expect("write the source");
  for (name, content) in files {
    std::fs::write(workdir.path().join(name), content).expect("write side file");
  }
  let output = Command::new(bin)
    .args([
      name,
      "--dest",
      "t.html",
      "--nocomments",
      "--timeout=110",
      preload,
    ])
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  let html = std::fs::read_to_string(workdir.path().join("t.html")).unwrap_or_default();
  (stderr, html)
}

/// Convert `t.tex` to core XML, then post-process that XML alone to HTML in a
/// second process (`--whatsin=xml`, post_sweep.sh's split). Returns the
/// (ANSI-stripped) stderr of both runs and the HTML.
fn convert_split_html(tex: &str, files: &[(&str, &str)]) -> (String, String) {
  convert_split_source_html("t.tex", tex, files)
}

/// [`convert_split_html`] of a source file `name` (a `.tex`, or a `.bib` converted on its own); a `.xml` is taken
/// for the core XML (another converter's), which is post-processed alone.
fn convert_split_source_html(name: &str, source: &str, files: &[(&str, &str)]) -> (String, String) {
  let bin = env!("CARGO_BIN_EXE_latexml_oxide");
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join(name), source).expect("write the source");
  for (name, content) in files {
    std::fs::write(workdir.path().join(name), content).expect("write side file");
  }
  let mut stderr = String::new();
  let xml = if name.ends_with(".xml") {
    name
  } else {
    let core = Command::new(bin)
      .args([
        name,
        "--dest",
        "t.xml",
        "--nocomments",
        "--timeout=110",
        RAW,
      ])
      .current_dir(workdir.path())
      .output()
      .expect("spawn core");
    stderr.push_str(&String::from_utf8_lossy(&core.stderr));
    "t.xml"
  };
  let post = Command::new(bin)
    .args(["--whatsin=xml", xml, "--dest", "p.html", "--timeout=110"])
    .current_dir(workdir.path())
    .output()
    .expect("spawn post");
  stderr.push_str(&String::from_utf8_lossy(&post.stderr));
  let html = std::fs::read_to_string(workdir.path().join("p.html")).unwrap_or_default();
  (stderr.replace('\u{1b}', ""), html)
}

fn assert_crossref_cites(stderr: &str, html: &str) {
  assert_eq!(error_count(stderr), 0, "{stderr}");
  assert_eq!(warning_count(stderr), 0, "{stderr}");
  // (1) A plain `\cite` shows the refnum; its link carries the entry's title.
  latexml::util::test::assert_element(
    html,
    "p",
    &[r#"class="ltx_p""#],
    r##"<p class="ltx_p">Cite <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bib2" title="One chapter" class="ltx_ref">1</a>]</cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bib1" title="The whole volume" class="ltx_ref">2</a>]</cite>.</p>"##,
  );
  // (2) The bibliography's crossref bibref, `show="title, author"`.
  latexml::util::test::assert_element(
    html,
    "cite",
    &[r#"class="ltx_cite""#],
    r##"<cite class="ltx_cite"><a href="#bib.bib1" title="The whole volume" class="ltx_ref">The whole volume, Editor</a></cite>"##,
  );
}

/// Every citation link carries its entry's title as `title=` (Perl
/// CrossRef.pm:530-539 trims and collapses the bibitem's title tag, :555-557
/// puts it on the ref), and MakeBibliography's crossref bibref
/// (MakeBibliography.pm:639-642, `show => 'title, author'`) prints the parent's
/// title and authors: role words are case-folded with a trailing `s` stripped
/// (:585), `, ` passes through (:639), and the label is one link (:641-643). The
/// Rust fill only knew capitalized natbib keywords, so it printed the number
/// `2` and no title. Same-host Perl 0.8.8 renders both elements byte-identically.
#[test]
fn crossref_bibref_shows_title_and_author_and_links_carry_titles() {
  let files = [("bibref_show_crossref.bib", CROSSREF_BIB)];
  let (stderr, html) = convert_html(CROSSREF_TEX, &files);
  assert_crossref_cites(&stderr, &html);
  let (stderr, html) = convert_split_html(CROSSREF_TEX, &files);
  assert_crossref_cites(&stderr, &html);
}

/// (3) natbib author-year through the same walk: only the year is the link
/// (CrossRef.pm:608), authors and the bibrefphrase delimiters stay outside it,
/// and consecutive entries of the same authors share one author label, a
/// same-year run showing only the suffix (:610-616, "(Smith, 2001a, b)").
/// The whole paragraph is byte-identical to same-host Perl 0.8.8 (the previous
/// Rust linked the whole "Jones and Brown (1999)" and repeated "Smith").
#[test]
fn natbib_authoryear_links_the_year_and_merges_same_authors() {
  let (stderr, html) = convert_html(NATBIB_TEX, &[("bibref_show_natbib.bib", NATBIB_BIB)]);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  latexml::util::test::assert_element(
    &html,
    "p",
    &[r#"class="ltx_p""#],
    r##"<p class="ltx_p">Text <cite class="ltx_cite ltx_citemacro_citet">Jones and Brown (<a href="#bib.bib3" title="Joint work" class="ltx_ref">1999</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citep">(Jones and Brown, <a href="#bib.bib3" title="Joint work" class="ltx_ref">1999</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citep">(Smith, <a href="#bib.bib1" title="First paper" class="ltx_ref">2001a</a>, <a href="#bib.bib2" title="Second paper" class="ltx_ref">b</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citet">Smith (<a href="#bib.bib1" title="First paper" class="ltx_ref">2001a</a>, <a href="#bib.bib2" title="Second paper" class="ltx_ref">b</a>)</cite>
and <cite class="ltx_cite ltx_citemacro_citeauthor"><a href="#bib.bib3" title="Joint work" class="ltx_ref">Jones and Brown</a></cite> and <cite class="ltx_cite ltx_citemacro_citeyear"><a href="#bib.bib3" title="Joint work" class="ltx_ref">1999</a></cite> and <cite class="ltx_cite ltx_citemacro_cite">Jones and Brown (<a href="#bib.bib3" title="Joint work" class="ltx_ref">1999</a>)</cite>.</p>"##,
  );
}

/// natbib prints an entry without a year as its name alone (natbib.sty:530, :560, :588, :594-595): no separator before
/// the year, no bracket round it, no merge into a dated run of its author; an empty `\citeyearpar`, a suffix and "????"
/// stay (KNOWN_PERL_ERRORS #1522). Red on 6d20ae4ba3d: "[Foundation, ]", "Foundation [, p. 2]", "(Smith, 2001, )". The
/// packages that say so keep the date's place, as their pdflatex does: abntex2cite and IJCAI (CONTROL rows), and aclap,
/// which prints each entry whole (red on 6d20ae4ba3d: "(Smith, 2001; )").
#[test]
fn natbib_yearless_entry_prints_its_name_alone() {
  let rows = [
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/natbib_yearless_entry_prints_name_alone.tex"
      ),
      r##"<p class="ltx_p">A <cite class="ltx_cite ltx_citemacro_citep">[<a href="#bib.bib1" title="" class="ltx_ref">Foundation</a>]</cite>; B <cite class="ltx_cite ltx_citemacro_citet"><a href="#bib.bib1" title="" class="ltx_ref">Foundation</a></cite>; C <cite class="ltx_cite ltx_citemacro_citep">[<a href="#bib.bib1" title="" class="ltx_ref">Foundation</a>; Smith, <a href="#bib.bib2" title="" class="ltx_ref">2001</a>]</cite>; D <cite class="ltx_cite ltx_citemacro_citep">[see <a href="#bib.bib1" title="" class="ltx_ref">Foundation</a>, p. 2]</cite>; E <cite class="ltx_cite ltx_citemacro_citet"><a href="#bib.bib1" title="" class="ltx_ref">Foundation</a>, p. 2</cite>; F <cite class="ltx_cite ltx_citemacro_citet"><a href="#bib.bib1" title="" class="ltx_ref">Foundation</a>; Smith [<a href="#bib.bib2" title="" class="ltx_ref">2001</a>]</cite>; G <cite class="ltx_cite ltx_citemacro_citep">[Smith, <a href="#bib.bib2" title="" class="ltx_ref">2001</a>; <a href="#bib.bib3" title="" class="ltx_ref">Smith</a>]</cite>;
H <cite class="ltx_cite ltx_citemacro_citet"><a href="#bib.bib3" title="" class="ltx_ref">Smith</a>; Smith [<a href="#bib.bib2" title="" class="ltx_ref">2001</a>]</cite>; I <cite class="ltx_cite ltx_citemacro_citet">Smith [<a href="#bib.bib2" title="" class="ltx_ref">2001</a>, p. 2]; <a href="#bib.bib1" title="" class="ltx_ref">Foundation</a>, p. 2</cite>; J <cite class="ltx_cite ltx_citemacro_citet"><a href="#bib.bib1" title="" class="ltx_ref">Foundation</a>, (b)</cite>; K <cite class="ltx_cite ltx_citemacro_citeyearpar">[<a href="#bib.bib1" title="" class="ltx_ref"></a>]</cite>; L <cite class="ltx_cite ltx_citemacro_citep">[OpenAI, <a href="#bib.bib4" title="" class="ltx_ref">a</a>, <a href="#bib.bib5" title="" class="ltx_ref">b</a>]</cite>; M <cite class="ltx_cite ltx_citemacro_citep">[Doe, <a href="#bib.bib6" title="" class="ltx_ref">????</a>]</cite>.</p>"##,
    ),
    (
      include_str!("../../../tools/perfect_kernel/repros/index-bib/natbib_yearless_bib_entry.tex"),
      r##"<p class="ltx_p">A <cite class="ltx_cite ltx_citemacro_citep">(<a href="#bib.bib1" title="Downloads" class="ltx_ref">Foundation</a>)</cite>; B <cite class="ltx_cite ltx_citemacro_citet"><a href="#bib.bib1" title="Downloads" class="ltx_ref">Foundation</a></cite>; C <cite class="ltx_cite ltx_citemacro_citep">(<a href="#bib.bib1" title="Downloads" class="ltx_ref">Foundation</a>; Smith, <a href="#bib.bib2" title="First" class="ltx_ref">2001</a>)</cite>; D <cite class="ltx_cite ltx_citemacro_citep">(Smith, <a href="#bib.bib2" title="First" class="ltx_ref">2001</a>; <a href="#bib.bib3" title="Undated" class="ltx_ref">Smith</a>)</cite>; E <cite class="ltx_cite ltx_citemacro_citet"><a href="#bib.bib1" title="Downloads" class="ltx_ref">Foundation</a>, p. 3</cite>.</p>"##,
    ),
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/abntex2cite_yearless_entry_keeps_the_date_slot.tex"
      ),
      r##"<p class="ltx_p">A <cite class="ltx_cite ltx_citemacro_citet">Smith (<a href="#bib.bib1" title="First" class="ltx_ref">2001</a>, <a href="#bib.bib2" title="Undated" class="ltx_ref"></a>)</cite>.</p>"##,
    ),
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/ijcai_yearless_entry_keeps_the_date_slot.tex"
      ),
      r##"<p class="ltx_p">A <cite class="ltx_cite ltx_citemacro_cite">[<a href="#bib.bib1" title="" class="ltx_ref">Foundation, </a>]</cite>; B <cite class="ltx_cite ltx_citemacro_cite">[<a href="#bib.bib1" title="" class="ltx_ref">Foundation, </a>, p. 2]</cite>; C <cite class="ltx_cite ltx_citemacro_cite">[<a href="#bib.bib1" title="" class="ltx_ref">Foundation, </a>; Smith, <a href="#bib.bib2" title="" class="ltx_ref">2001</a>]</cite>; D <cite class="ltx_cite ltx_citemacro_cite">[Smith, <a href="#bib.bib2" title="" class="ltx_ref">2001</a>; <a href="#bib.bib3" title="" class="ltx_ref"></a>]</cite>.</p>"##,
    ),
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/aclap_yearless_entry_keeps_the_date_slot.tex"
      ),
      r##"<p class="ltx_p">A <cite class="ltx_cite ltx_citemacro_cite">(<a href="#bib.bib1" title="" class="ltx_ref">Foundation, </a>)</cite>; B <cite class="ltx_cite ltx_citemacro_citet"><a href="#bib.bib1" title="" class="ltx_ref">Foundation (, p. 2)</a></cite>; C <cite class="ltx_cite ltx_citemacro_cite">(<a href="#bib.bib1" title="" class="ltx_ref">Foundation, </a>; Smith, <a href="#bib.bib2" title="" class="ltx_ref">2001</a>)</cite>; D <cite class="ltx_cite ltx_citemacro_cite">(Smith, <a href="#bib.bib2" title="" class="ltx_ref">2001</a>; <a href="#bib.bib3" title="" class="ltx_ref">Smith, </a>)</cite>.</p>"##,
    ),
  ];
  for (tex, paragraph) in rows {
    let (stderr, html) = convert_html(tex, &[]);
    assert_eq!(
      (error_count(&stderr), warning_count(&stderr)),
      (0, 0),
      "{stderr}"
    );
    latexml::util::test::assert_element(&html, "p", &[r#"class="ltx_p""#], paragraph);
  }
}

/// natbib numbers mode: `\citet`'s `number` role links each number and
/// absorbs the next same-author entry, "Smith [2, 3]" (CrossRef.pm:617-622).
/// An entry with no authors, full authors or key keeps the brackets around its
/// number, the others their names: "Smith [2], [1]" (pdflatex "Smith [2], ano
/// [1]", plainnat's key-prefix label); Perl demotes the whole citation to
/// refnum, "2, 1" (:542; OXIDIZED_DESIGN_DIVERGENCES #786, 78a r2). Otherwise
/// byte-identical to same-host Perl 0.8.8; the tip linked "Smith [2]" per entry.
#[test]
fn natbib_numbers_citet_merges_same_authors() {
  let (stderr, html) = convert_html(NUMBERS_TEX, &[(
    "bibref_show_natbib_numbers.bib",
    NUMBERS_BIB,
  )]);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  latexml::util::test::assert_element(
    &html,
    "p",
    &[r#"class="ltx_p""#],
    r##"<p class="ltx_p">Text <cite class="ltx_cite ltx_citemacro_citet">Smith [<a href="#bib.bib1" title="First paper" class="ltx_ref">2</a>, <a href="#bib.bib2" title="Second paper" class="ltx_ref">3</a>]</cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[<a href="#bib.bib1" title="First paper" class="ltx_ref">2</a>, <a href="#bib.bib2" title="Second paper" class="ltx_ref">3</a>]</cite> and <cite class="ltx_cite ltx_citemacro_citet">Smith [<a href="#bib.bib1" title="First paper" class="ltx_ref">2</a>], [<a href="#bib.bib3" title="Anonymous notes" class="ltx_ref">1</a>]</cite>.</p>"##,
  );
}

/// natbib super mode: the `super` role wraps the number link in `<ltx:sup>`
/// (CrossRef.pm:623-631). Byte-identical to same-host Perl 0.8.8; the tip
/// had no `super` role and printed the literal word ("Smith Super").
#[test]
fn natbib_super_citet_superscripts_the_number() {
  let (stderr, html) = convert_html(SUPER_TEX, &[(
    "bibref_show_natbib_numbers.bib",
    NUMBERS_BIB,
  )]);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  latexml::util::test::assert_element(
    &html,
    "p",
    &[r#"class="ltx_p""#],
    r##"<p class="ltx_p">Text <cite class="ltx_cite ltx_citemacro_citet">Smith <sup class="ltx_sup"><a href="#bib.bib1" title="First paper" class="ltx_ref">1</a></sup>; Smith <sup class="ltx_sup"><a href="#bib.bib2" title="Second paper" class="ltx_ref">2</a></sup></cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep"><sup class="ltx_sup"><a href="#bib.bib1" title="First paper" class="ltx_ref">1</a></sup>; <sup class="ltx_sup"><a href="#bib.bib2" title="Second paper" class="ltx_ref">2</a></sup></cite>.</p>"##,
  );
}

/// A biblatex `.bbl` is read into bibentries and formatted by MakeBibliography
/// (batch 56jc, DIVERGENCES #306), which tags every bibitem with its title
/// (make_bibliography.rs, as MakeBibliography.pm:473-475 does), so the `title`
/// show role of `\citetitle` prints it — Perl CrossRef.pm:554 falls back only
/// to a key tag — and every link carries it as `title=`. The textual cite links
/// only the year, and apa's `\textcite` joins with "and" (apa.cbx:50-55).
#[test]
fn biblatex_bbl_citetitle_shows_the_title() {
  let (stderr, html) = convert_html(BIBLATEX_TEX, &[("t.bbl", BIBLATEX_BBL)]);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  latexml::util::test::assert_element(
    &html,
    "p",
    &[r#"class="ltx_p""#],
    r##"<p class="ltx_p">Title <cite class="ltx_cite ltx_citemacro_citetitle"><a href="#bib.bib1" title="A study of things" class="ltx_ref">A study of things</a></cite>; textual <cite class="ltx_cite ltx_citemacro_citet">Jones and Brown (<a href="#bib.bib2" title="On examples &amp; counterexamples" class="ltx_ref">2019</a>)</cite>.</p>"##,
  );
}

/// The `.bbl` title tag is not a second digest of the field: the `.bbl` reader
/// digests the field once into the bibentry, and MakeBibliography copies the
/// title into the tag (batch 56jc): a bibliography field is digested exactly
/// once (bib_field_digest_once.rs). `\hline` raises
/// `\noalign cannot be used here` on every digest — an undefined macro would
/// heal itself after the first — so a double digest counts 2. `\citetitle`
/// still shows the title (the `\hline` contributes no text).
#[test]
fn biblatex_bbl_title_is_digested_once() {
  let (stderr, html) = convert_html(ONCE_TEX, &[("t.bbl", ONCE_BBL)]);
  let n = stderr.matches("\\noalign cannot be used here").count();
  assert_eq!(n, 1, "the .bbl title was digested {n} times:\n{stderr}");
  assert_eq!(error_count(&stderr), 1, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  latexml::util::test::assert_element(
    &html,
    "p",
    &[r#"class="ltx_p""#],
    r##"<p class="ltx_p">Title <cite class="ltx_cite ltx_citemacro_citetitle"><a href="#bib.bib1" title="A study of things" class="ltx_ref">A study of things</a></cite>.</p>"##,
  );
}

/// The citation's form on its `<cite>` (issue #857, OXIDIZED_DESIGN_DIVERGENCES #307): `ltx_cite_numeric` when every
/// entry printed only its number or label (`[1]`, `[1, Section 7]`, `[Kho00]`, a nameless entry's numeric `\textcite`),
/// none on an author-year or textual citation. natbib's shapes (numbers, super, author-year, a mixed `Smith [2], [1]`)
/// are pinned by the guards above. Red (base main 5e02406406e): no form class on any cite. Repros
/// index-bib/cite_numeric_{thebibliography,biblatex,biblatex_authoryear,natbib_super}.
#[test]
fn cite_numeric_class_rows() {
  const NUM: &str = "ltx_cite ltx_cite_numeric";
  let rows: [(&str, &str, &[&str]); 4] = [
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/cite_numeric_thebibliography.tex"
      ),
      "--preload=ar5iv.sty",
      &[
        r##"<cite class="NUM ltx_citemacro_cite">[<a class="ltx_ref" href="#bib.bib1" title="">1</a>]</cite>"##,
        r##"<cite class="NUM ltx_citemacro_cite">[<a class="ltx_ref" href="#bib.bib1" title="">1</a>, <a class="ltx_ref" href="#bib.bib2" title="">2</a>]</cite>"##,
        r##"<cite class="NUM ltx_citemacro_cite">[<a class="ltx_ref" href="#bib.bib1" title="">1</a>, Section 7]</cite>"##,
        r##"<cite class="NUM ltx_citemacro_cite">[<a class="ltx_ref" href="#bib.bibx1" title="">Kho00</a>]</cite>"##,
      ],
    ),
    (
      include_str!("../../../tools/perfect_kernel/repros/index-bib/cite_numeric_biblatex.tex"),
      "--preload=ar5iv.sty",
      &[
        r##"<cite class="NUM ltx_citemacro_cite">[<a class="ltx_ref" href="#bib.bib1" title="T">1</a>]</cite>"##,
        r##"<cite class="NUM ltx_citemacro_cite">[<a class="ltx_ref" href="#bib.bib1" title="T">1</a>, <a class="ltx_ref" href="#bib.bib2" title="No Author Misc">2</a>]</cite>"##,
        r##"<cite class="ltx_cite ltx_citemacro_citet">Hampe [<a class="ltx_ref" href="#bib.bib1" title="T">1</a>]</cite>"##,
        r##"<cite class="NUM ltx_citemacro_citet">[<a class="ltx_ref" href="#bib.bib2" title="No Author Misc">2</a>]</cite>"##,
      ],
    ),
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/cite_numeric_biblatex_authoryear.tex"
      ),
      "--preload=ar5iv.sty",
      &[
        r##"<cite class="ltx_cite ltx_citemacro_cite">Hampe, <a class="ltx_ref" href="#bib.bib1" title="T">2017</a></cite>"##,
        r##"<cite class="ltx_cite ltx_citemacro_citep">(Hampe, <a class="ltx_ref" href="#bib.bib1" title="T">2017</a>)</cite>"##,
        r##"<cite class="ltx_cite ltx_citemacro_citet">Hampe (<a class="ltx_ref" href="#bib.bib1" title="T">2017</a>)</cite>"##,
      ],
    ),
    // natbib `[super]`: the core sets `\cite{a,b,c}`'s bibref in a `<sup>`, so the class goes on the nearest `ltx:cite`
    // ancestor. Red (8c11e515cce): the `\cite` had no form class.
    (
      include_str!("../../../tools/perfect_kernel/repros/index-bib/cite_numeric_natbib_super.tex"),
      "--preload=ar5iv.sty",
      &[
        r##"<cite class="NUM ltx_citemacro_cite"><sup class="ltx_sup" id="p1.1.1"><a class="ltx_ref" href="#bib.bib1" title="">1</a>–<a class="ltx_ref" href="#bib.bib3" title="">3</a></sup></cite>"##,
        r##"<cite class="NUM ltx_citemacro_citep"><sup class="ltx_sup"><a class="ltx_ref" href="#bib.bib2" title="">2</a></sup></cite>"##,
      ],
    ),
  ];
  for (tex, preload, cites) in rows {
    let (stderr, html) = convert_html_with(tex, &[], preload);
    assert_eq!(
      (error_count(&stderr), warning_count(&stderr)),
      (0, 0),
      "{stderr}"
    );
    let p = latexml::util::test::xml_element(&html, "p", &[r#"class="ltx_p""#])
      .expect("the cites' paragraph");
    // (`xml_element` reserializes the paragraph: `class` comes first)
    let found: Vec<String> = p
      .match_indices("<cite ")
      .map(|(i, _)| p[i..i + p[i..].find("</cite>").unwrap() + 7].to_string())
      .collect();
    let expected: Vec<String> = cites.iter().map(|c| c.replace("NUM", NUM)).collect();
    assert_eq!(found, expected, "{p}");
  }
}

/// A citation with no key keeps its notes (OXIDIZED_DESIGN_DIVERGENCES #1216, witness 2405.17989): a key-less bibref's
/// phrases (`\citet[tnote]{}`), a cite of text alone (`\citep[see][p.~2]{}`, `\citetext`), in the text, a caption and
/// its list-of-figures entry; a note of a symbol (`\citep[][\S]{}`) is a note; a note-less `\citep{}` and `\nocite{}`
/// print nothing and a real key is unchanged. Repros index-bib/cite_empty_key_*.tex.
#[test]
fn key_less_citations_keep_their_notes() {
  // The whole paragraph, the caption and its list-of-figures entry, under the style's brackets (`~` the no-break space).
  let expected = |open: &str, close: &str, real: &str| {
    let cite = |cls: &str, body: &str| {
      format!(r#"<cite class="ltx_cite{cls}">{open}{body}{close}</cite>"#).replace('~', "\u{a0}")
    };
    let real = real.replace('~', "\u{a0}");
    let courtesy = cite(" ltx_citemacro_citep", "Courtesy: , NASA, public domain");
    [
      format!(
        "<p class=\"ltx_p\">Text {}. Also {courtesy} end.\nPost only {} end. Textual {} end. Both {} end.\nBare  end. \
         Nocite  end. Comm {} end.\nSym {} {} {} {} end.\nReal {real} end.</p>",
        cite(" ltx_citemacro_citep", "see , p.~2"),
        cite(" ltx_citemacro_citep", ", only post"),
        cite(" ltx_citemacro_citet", ", tnote"),
        cite(" ltx_citemacro_citet", "a , b"),
        cite("", "priv. comm."),
        cite(" ltx_citemacro_citep", ", §"),
        cite(" ltx_citemacro_citep", ", –"),
        cite(" ltx_citemacro_citep", ", ?"),
        cite(" ltx_citemacro_citep", "§ "),
      ),
      format!(
        r#"<figcaption class="ltx_caption"><span class="ltx_tag ltx_tag_figure">Figure 1: </span>Absorption {courtesy}.</figcaption>"#
      ),
      format!(
        r##"<li class="ltx_tocentry ltx_tocentry_figure"><a href="#S0.F1" title="Figure 1" class="ltx_ref"><span class="ltx_text ltx_ref_title"><span class="ltx_tag ltx_tag_ref">1 </span>Absorption {courtesy}.</span></a></li>"##
      ),
    ]
  };
  let rows = [
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/cite_empty_key_keeps_its_notes.tex"
      ),
      expected(
        "(",
        ")",
        r##"<cite class="ltx_cite ltx_citemacro_citep">(see Alpha, <a href="#bib.bib1" title="" class="ltx_ref">2000</a>, p.~3)</cite>"##,
      ),
    ),
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/cite_empty_key_keeps_its_notes_numbers.tex"
      ),
      expected(
        "[",
        "]",
        r##"<cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[see <a href="#bib.bib1" title="" class="ltx_ref">1</a>, p.~3]</cite>"##,
      ),
    ),
  ];
  for (tex, [para, caption, entry]) in rows {
    let (stderr, html) = convert_html(tex, &[]);
    assert_eq!(
      (error_count(&stderr), warning_count(&stderr)),
      (0, 0),
      "{stderr}"
    );
    latexml::util::test::assert_element(&html, "p", &[r#"class="ltx_p""#], &para);
    latexml::util::test::assert_element(&html, "figcaption", &[], &caption);
    latexml::util::test::assert_element(&html, "li", &["ltx_tocentry_figure"], &entry);
  }
}

/// Each bibliography item's label and title, in the order the page lists them.
fn listed(html: &str) -> Vec<(String, String)> {
  use latexml::util::test::xml_elements;
  let tags = xml_elements(html, "span", &[r#"class="ltx_tag ltx_bib_key"#]);
  let titles = xml_elements(html, "span", &[r#"class="ltx_text ltx_bib_title""#]);
  assert_eq!(tags.len(), titles.len(), "{html}");
  let text = |span: &str| span[span.find('>').unwrap() + 1..span.rfind("</").unwrap()].to_string();
  tags
    .iter()
    .zip(&titles)
    .map(|(t, n)| (text(t), text(n)))
    .collect()
}

/// amsrefs prints each `\bib` where it stands and numbers it in that order (amsrefs.sty:661 `\bib`, :810
/// `\bib@print`), whatever its `sorted` option (:160, which picks the BibTeX style of a `.bib`) or the
/// `\bibliographystyle`; a `.bib` is still sorted as its style says. Red (a34ed6708cc): the inline entries were sorted
/// as a `.bib`'s, Alpha, Mu, Zeta, cited [1] and [3]; under `unsrt`, by first citation. Witness arXiv 2402.14969.
#[test]
fn amsrefs_bib_entries_print_in_source_order() {
  let source_order = |tex: &str| {
    let (stderr, html) = convert_html(tex, &[]);
    assert_eq!(
      (error_count(&stderr), warning_count(&stderr)),
      (0, 0),
      "{stderr}"
    );
    latexml::util::test::assert_element(
      &html,
      "p",
      &[r#"class="ltx_p""#],
      r##"<p class="ltx_p">Cite <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a class="ltx_ref" href="#bib.bib2" title="First by name">2</a>]</cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a class="ltx_ref" href="#bib.bib1" title="Last by name">1</a>]</cite>.</p>"##,
    );
    let want = [
      ("[1]", "Last by name"),
      ("[2]", "First by name"),
      ("[3]", "Middle by name"),
    ];
    assert_eq!(
      listed(&html),
      want.map(|(t, n)| (t.to_string(), n.to_string())),
      "{html}"
    );
  };
  source_order(include_str!(
    "../../../tools/perfect_kernel/repros/index-bib/amsrefs_bib_entries_print_in_source_order.tex"
  ));
  source_order(include_str!(
    "../../../tools/perfect_kernel/repros/index-bib/amsrefs_sorted_option_keeps_source_order.tex"
  ));
}

/// No-regression control for [`amsrefs_bib_entries_print_in_source_order`] (the brief asks for it): a `.bib` listed
/// Zeta, Alpha, Mu prints sorted by author under `plain`, as bibtex's SORT does.
#[test]
fn bib_plain_listing_is_sorted() {
  let files = [(
    "bib_plain_listing_is_sorted.bib",
    include_str!("../../../tools/perfect_kernel/repros/index-bib/bib_plain_listing_is_sorted.bib"),
  )];
  let (stderr, html) = convert_html(
    include_str!("../../../tools/perfect_kernel/repros/index-bib/bib_plain_listing_is_sorted.tex"),
    &files,
  );
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  let want = [
    ("[1]", "First by name"),
    ("[2]", "Middle by name"),
    ("[3]", "Last by name"),
  ];
  assert_eq!(
    listed(&html),
    want.map(|(t, n)| (t.to_string(), n.to_string())),
    "{html}"
  );
}

/// A `.bib` converted on its own is a database, not an inline listing: the BibTeX front end's bibliography
/// (`{bibtex@bibliography}`, unmarked) lists its entries sorted, as BibTeX's SORT would, though they are
/// `ltx:bibentry`s in the document as amsrefs' `\bib`s are. Red (c587b52f3f1): listed in file order Zeta, Alpha, Mu.
#[test]
fn bib_standalone_listing_is_sorted() {
  let (stderr, html) = convert_source_html(
    "t.bib",
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/bib_standalone_listing_is_sorted.bib"
    ),
    &[],
    RAW,
  );
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  let want = [
    ("[1]", "First by name"),
    ("[2]", "Middle by name"),
    ("[3]", "Last by name"),
  ];
  assert_eq!(
    listed(&html),
    want.map(|(t, n)| (t.to_string(), n.to_string())),
    "{html}"
  );
}

/// Perl latexml's XML of [`bib_standalone_listing_is_sorted`]'s `.bib` (its `bib-data` dropped): an unmarked
/// bibliography whose entries stand in file order, Zeta, Alpha, Mu.
const PERL_BIB_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<?latexml RelaxNGSchema="LaTeXML"?>
<document xmlns="http://dlmf.nist.gov/LaTeXML">
  <resource src="LaTeXML.css" type="text/css"/>
  <bibliography citestyle="numbers" xml:id="bib">
    <title/>
    <biblist>
      <bibentry key="Zeta" type="article" xml:id="bib.bib1">
        <bib-name role="author"><surname>Zeta</surname><givenname>Zed</givenname></bib-name>
        <bib-title>Last by name</bib-title>
        <bib-related role="host" type="journal"><bib-title>J. Z</bib-title></bib-related>
        <bib-date role="publication">2001</bib-date>
      </bibentry>
      <bibentry key="Alpha" type="article" xml:id="bib.bib2">
        <bib-name role="author"><surname>Alpha</surname><givenname>Ann</givenname></bib-name>
        <bib-title>First by name</bib-title>
        <bib-related role="host" type="journal"><bib-title>J. A</bib-title></bib-related>
        <bib-date role="publication">2002</bib-date>
      </bibentry>
      <bibentry key="Mu" type="book" xml:id="bib.bib3">
        <bib-name role="author"><surname>Mu</surname><givenname>Max</givenname></bib-name>
        <bib-title>Middle by name</bib-title>
        <bib-publisher>P</bib-publisher>
        <bib-date role="publication">2003</bib-date>
      </bibentry>
    </biblist>
  </bibliography>
</document>
"#;

/// A `.bib`'s XML post-processed alone is a database too, whoever wrote it: Perl's XML (and an older binary's) marks
/// nothing, so only amsrefs' `ltx_bibliography_inline` makes a listing (make_bibliography.rs `inline_listing`). Red
/// (ffc86021a3a, which marked the database instead): Perl's XML listed in file order Zeta, Alpha, Mu. The two-step
/// run of a `.bib` (our own XML, then `--whatsin=xml`) takes the same path.
#[test]
fn bib_xml_listing_is_sorted() {
  let want = [
    ("[1]", "First by name"),
    ("[2]", "Middle by name"),
    ("[3]", "Last by name"),
  ]
  .map(|(t, n)| (t.to_string(), n.to_string()));
  for (name, source) in [
    ("t.xml", PERL_BIB_XML),
    (
      "t.bib",
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/bib_standalone_listing_is_sorted.bib"
      ),
    ),
  ] {
    let (stderr, html) = convert_split_source_html(name, source, &[]);
    assert_eq!(
      (error_count(&stderr), warning_count(&stderr)),
      (0, 0),
      "{name}: {stderr}"
    );
    assert_eq!(listed(&html), want, "{name}: {html}");
  }
}

/// A class's own citation command prints the entry's label or number, linked: `\b@<key>` is filled from the entries'
/// heads, and its phrase is the whole text, also where the entry has no refnum (1710.10044, hep-ph0103281).
#[test]
fn class_cites_print_the_entry_label() {
  let rows = [
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/class_cite_prints_the_entry_label.tex"
      ),
      1,
      r##"<p class="ltx_p">A <a href="#bib.bibx1" title="" class="ltx_ref">Smith and Doe</a> (<a href="#bib.bibx1" title="" class="ltx_ref">2017</a>); <a href="#bib.bibx2" title="" class="ltx_ref">Jones</a>; <a href="#bib.bibx1" title="" class="ltx_ref">Smith and Doe</a>; <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bibx2" title="" class="ltx_ref">Jones</a>]</cite>; <span class="ltx_text ltx_font_bold">?</span>.</p>"##,
    ),
    (
      include_str!(
        "../../../tools/perfect_kernel/repros/index-bib/class_cite_prints_the_entry_number.tex"
      ),
      0,
      r##"<p class="ltx_p">Ref. <a href="#bib.bib1" title="" class="ltx_ref">1</a>,<a href="#bib.bib2" title="" class="ltx_ref">2</a>; <a href="#bib.bib1" title="" class="ltx_ref">1</a><a href="#bib.bib2" title="" class="ltx_ref">2</a>; <math id="p1.m1" class="ltx_Math" alttext="x^{\hbox{\@@bibref{}{a}{}{}}}" display="inline"><msup><mi>x</mi><mtext mathsize="1.000em" scriptlevel="+0"><a href="#bib.bib1" title="" class="ltx_ref">1</a></mtext></msup></math>.</p>"##,
    ),
  ];
  for (tex, warnings, paragraph) in rows {
    let (stderr, html) = convert_html(tex, &[]);
    assert_eq!(
      (error_count(&stderr), warning_count(&stderr)),
      (0, warnings),
      "{stderr}"
    );
    latexml::util::test::assert_element(&html, "p", &[r#"class="ltx_p""#], paragraph);
  }
}

/// The two warnings of a class's own citation, by class: a label its `\bibitem` does not write, a head TeX never ran.
#[test]
fn class_cite_warnings_name_their_class() {
  let (log, _) = latexml::util::test::convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/index-bib/class_cite_label_no_entry_confirms.tex"
    ),
    &[],
    None,
  );
  let warnings = |of: &str| log.matches(&format!("Warning:bibcite:{of}")).count();
  assert_eq!(
    (
      warnings("label The label of \\bibitem{a}"),
      warnings("no_entry \\bibitem{gone}"),
      warning_count(&log)
    ),
    (1, 1, 2),
    "{log}"
  );
}
