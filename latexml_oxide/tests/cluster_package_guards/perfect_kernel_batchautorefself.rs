//! Guards for AUTOREFSELF: a `\<type>autorefname` (or the `\<type>name` hyperref falls back to) whose own definition
//! names itself — a template's `\renewcommand{\subsectionautorefname}{\sectionsize\sf \subsectionautorefname}` — is
//! not run in the autoref tag every target builds, where pdflatex never expands it unless an `\autoref` prints it
//! (hyperref.sty:8211-8268): a Fatal at the first `\subsection` before (witnesses 2205.00761, 2103.03515, 2408.15153,
//! 1807.07417, 2208.01343). A reference that prints such a name, on which pdflatex never ends, gives one Error. One
//! guard per code path: the tag at a target (`autoref_tag_with_name`), its held Error at an `\autoref`, the kernel's
//! name-noun test (`is_name_noun`, the role-less and typerefnum tags), xr's imported labels (`external_autoref_text`);
//! and one no-regression guard for the template's other, non-self-naming line. Round 1: the alias walk
//! (`names_itself`, the binding's item alias, a user alias, a `\let` copy, a two-name cycle; `is_name_noun`'s mirror), one
//! no-regression guard for hyperref's own aliases, and a mention read unexpanded (`\noexpand`, `\gdef`), which ends.
//! Round 2: a declined `\<type>name` errs where a caption or title prints it, a held typerefnum where a reference shows
//! it; a `\let` copy's redefined original is another macro.
use latexml::util::test::{
  assert_element, convert_files_with, convert_with, normalize_markup, xml_elements,
};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// The `supp.aux` of package-bindings/xr_external_cref_autoref (pdflatex's, for a document with hyperref and cleveref).
const SUPP_AUX: &str = r"\relax
\newlabel{sec:sa}{{\mbox  {II-A}}{1}{Sub}{subsection.2.1}{}}
\newlabel{sec:sa@cref}{{[subsection][1][2]\mbox  {II-A}}{[1][1][]1}{}{}{}}
";

/// `want` with its `&#160;` the no-break space the XML carries.
fn nb(want: &str) -> String { want.replace("&#160;", "\u{a0}") }

const SUBSECTION_WITHOUT_NAME: &str = r#"<subsection inlist="toc" labels="LABEL:ss" xml:id="S1.SS1"><tags><tag>1.1</tag><tag role="autoref">&#160;1.1<text xml:id="S1.SS1.1"/></tag><tag role="refnum">1.1</tag><tag role="typerefnum">§1.1</tag></tags><title><tag close=". ">1.1</tag>Sub</title><toctitle><tag close=" ">1.1</tag>Sub</toctitle><para xml:id="S1.SS1.p1"><p xml:id="S1.SS1.p1.1">More text.</p></para></subsection>"#;

/// The probe: `\renewcommand{\subsectionautorefname}{\sf \subsectionautorefname}` and no `\autoref`. pdflatex 0 errors,
/// "1. One Text one. 1.1. Sub. More text. 2. Two See 1.1. Last words."; the subsection's autoref tag keeps the number
/// alone. The same through a `\DeclareRobustCommand` name, whose inner macro names it. Red (main cbb4cba440f): Fatal at the
/// first `\subsection` (`Timeout`/`Stomach:MemoryBudget`), "Last words." lost. Repro
/// cross-references/autoref_self_named_name_is_not_run.
#[test]
fn self_named_autoref_name_is_not_run_at_its_targets() {
  let tex = repro!("cross-references/autoref_self_named_name_is_not_run.tex");
  let robust = tex.replace(
    r"\renewcommand{\subsectionautorefname}{\sf \subsectionautorefname}",
    r"\DeclareRobustCommand\subsectionautorefname{\sf\subsectionautorefname}",
  );
  assert_ne!(robust, tex);
  for source in [tex, robust.as_str()] {
    let (log, xml) = convert_with(source, Some(PRELOAD));
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_element(
      &xml,
      "subsection",
      &["xml:id=\"S1.SS1\""],
      &nb(SUBSECTION_WITHOUT_NAME),
    );
    assert_element(
      &xml,
      "p",
      &["xml:id=\"S2.p1.1\""],
      r#"<p xml:id="S2.p1.1">See <ref labelref="LABEL:ss"/>. Last words.</p>"#,
    );
  }
}

/// Two `\autoref{ss}` to the self-named subsection: pdflatex never ends at the first. Ours: one Error, the held
/// name's (`recursion`, raised once the tag is printed), no Fatal; the references print the number alone and the text
/// after them is kept. Red (main cbb4cba440f): Fatal at the first `\subsection`. Repro
/// cross-references/autoref_self_named_name_errs_where_printed.
#[test]
fn self_named_autoref_name_errs_once_where_printed() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_self_named_name_errs_where_printed.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_eq!(
    log
      .matches("Error:recursion:\\subsectionautorefname \\subsectionautorefname names itself")
      .count(),
    1,
    "{log}"
  );
  assert_element(
    &xml,
    "subsection",
    &["xml:id=\"S1.SS1\""],
    &nb(SUBSECTION_WITHOUT_NAME),
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S2.p1.1\""],
    r#"<p xml:id="S2.p1.1">See <ref labelref="LABEL:ss"/>. And <ref class="ltx_refmacro_autoref" labelref="LABEL:ss" show="autoref"/> and <ref class="ltx_refmacro_autoref" labelref="LABEL:ss" show="autoref"/>. Last words.</p>"#,
  );
}

/// No-regression (the brief's guard (b)): the template's other line, `\renewcommand{\subsubsectionautorefname}
/// {\sectionautorefname}`, names another name, not itself, and still prints it: pdflatex "And section 2.0.1."; a name
/// naming itself only inside a conditional (`\ifx\relax\relax Sub\else\subsectionautorefname\fi`) ends and is run:
/// "And Sub 1.1." (`names_unconditionally`; a draft that read every self-mention printed " 1.1" and erred). Passes on
/// main cbb4cba440f. Repro cross-references/autoref_non_self_naming_name_prints.
#[test]
fn non_self_naming_autoref_name_still_prints() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_non_self_naming_name_prints.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "subsection",
    &["xml:id=\"S1.SS1\""],
    &nb(
      r#"<subsection inlist="toc" labels="LABEL:ss" xml:id="S1.SS1"><tags><tag>1.1</tag><tag role="autoref">Sub&#160;1.1<text xml:id="S1.SS1.1"/></tag><tag role="refnum">1.1</tag><tag role="typerefnum">§1.1</tag></tags><title><tag close=". ">1.1</tag>Sub</title><toctitle><tag close=" ">1.1</tag>Sub</toctitle><para xml:id="S1.SS1.p1"><p xml:id="S1.SS1.p1.1">More text.</p></para></subsection>"#,
    ),
  );
  assert_element(
    &xml,
    "subsubsection",
    &["xml:id=\"S2.SS0.SSS1\""],
    &nb(
      r#"<subsubsection inlist="toc" labels="LABEL:sss" xml:id="S2.SS0.SSS1"><tags><tag>2.0.1</tag><tag role="autoref">section&#160;2.0.1<text xml:id="S2.SS0.SSS1.1"/></tag><tag role="refnum">2.0.1</tag><tag role="typerefnum">§2.0.1</tag></tags><title><tag close=". ">2.0.1</tag>Deep</title><toctitle><tag close=" ">2.0.1</tag>Deep</toctitle><para xml:id="S2.SS0.SSS1.p1"><p xml:id="S2.SS0.SSS1.p1.1">And <ref class="ltx_refmacro_autoref" labelref="LABEL:sss" show="autoref"/>. Last words.</p></para></subsubsection>"#,
    ),
  );
}

/// A `\<type>name` naming itself. The autoref tag of an amsthm claim falls back to `\def\claimname{\sf\claimname}`
/// and leaves it out, its Error held for the `\autoref{c}` on which pdflatex never ends; the kernel's role-less and
/// typerefnum tags of `\refstepcounter{foo}` do not take `\def\fooname{\sf\fooname}` for a name (`is_name_noun`),
/// where LaTeX never prints it. One Error, no Fatal, the claim and the text after the references kept. Red
/// (main cbb4cba440f): Fatal at the claim; with `is_name_noun` alone reverted, Fatal at `\refstepcounter{foo}`. Repro
/// cross-references/autoref_self_named_counter_name.
#[test]
fn self_named_counter_name_is_no_name() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_self_named_counter_name.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_eq!(
    log
      .matches("Error:recursion:\\claimname \\claimname names itself")
      .count(),
    1,
    "{log}"
  );
  assert_element(
    &xml,
    "theorem",
    &["labels=\"LABEL:c\""],
    &nb(
      r#"<theorem class="ltx_theorem_claim" inlist="thm theorem:claim" labels="LABEL:c" xml:id="Thmclaim1"><tags><tag>Claim 1</tag><tag role="autoref">&#160;1<text xml:id="Thmclaim1.1"/></tag><tag role="refnum">1</tag><tag role="typerefnum">Claim 1</tag></tags><title class="ltx_runin"><tag><text font="bold" xml:id="Thmclaim1.2">Claim 1</text></tag><text font="bold" xml:id="Thmclaim1.3">.</text></title><para xml:id="Thmclaim1.p1"><p xml:id="Thmclaim1.p1.1"><text font="italic" xml:id="Thmclaim1.p1.1.1">A claim.</text></p></para></theorem>"#,
    ),
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S2.p1.1\""],
    r#"<p xml:id="S2.p1.1">See <ref labelref="LABEL:c"/>. And <ref class="ltx_refmacro_autoref" labelref="LABEL:c" show="autoref"/>. X Last words.</p>"#,
  );
}

/// An `\autoref` to a label xr imported, its type's name naming itself: pdflatex never ends there. One Error, no
/// Fatal; the reference prints the number alone, "Last words." kept (`external_autoref_text`). Red (main cbb4cba440f): Fatal
/// at the `\autoref`. Repro package-bindings/xr_external_autoref_self_named.
#[test]
fn xr_autoref_to_self_named_name_errs() {
  let (log, xml) = convert_files_with(
    repro!("package-bindings/xr_external_autoref_self_named.tex"),
    &[("supp.aux", SUPP_AUX)],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(
    log.contains("Error:recursion:\\subsectionautorefname"),
    "{log}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    &nb(
      r#"<p xml:id="p1.1">See <ref class="ltx_refmacro_autoref ltx_ref_external" labelref="LABEL:S-sec:sa" show="autoref">&#160;<text xml:id="p1.1.1">II-A</text></ref>. Last words.</p>"#,
    ),
  );
}

/// Every autoref tag of `xml`, whole, in document order.
fn autoref_tags(xml: &str) -> Vec<String> { xml_elements(xml, "tag", &["role=\"autoref\""]) }

/// The autoref tags `want`, as `autoref_tags` returns them: each `(text, xml:id)`.
fn tags(want: &[(&str, &str)]) -> Vec<String> {
  want
    .iter()
    .map(|(text, id)| {
      normalize_markup(&nb(&format!(
        r#"<tag role="autoref">{text}<text xml:id="{id}"/></tag>"#
      )))
    })
    .collect()
}

/// An item's autoref tag reads the binding's `\enumiautorefname`, an alias of `\itemautorefname` (Perl
/// hyperref.sty.ltxml:390-393), which names itself: pdflatex 0 errors, "See 1. Last words." (`\ref` only). Ours: the
/// item's tag the number alone, no Error, every paragraph kept. Red (main cbb4cba440f and round 0, which checked one level):
/// Fatal Stomach:MemoryBudget at the item. Repro cross-references/autoref_item_name_through_binding_alias.
#[test]
fn item_name_through_binding_alias_is_not_run() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_item_name_through_binding_alias.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    autoref_tags(&xml),
    tags(&[
      ("section&#160;1", "S1.1"),
      ("&#160;1", "S1.I1.i1.1"),
      ("section&#160;2", "S2.1")
    ]),
    "{xml}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S2.p1.1\""],
    r#"<p xml:id="S2.p1.1">See <ref labelref="LABEL:i"/>. Last words.</p>"#,
  );
}

/// `\subsectionautorefname` is an alias of `\sectionautorefname`, which names itself: pdflatex 0 errors, "See 1.1. Last
/// words.". Ours: every autoref tag the number alone, no Error. Red (main cbb4cba440f and round 0): Fatal at the first
/// `\section`. Repro cross-references/autoref_name_alias_into_self_loop.
#[test]
fn name_aliasing_a_self_named_name_is_not_run() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_name_alias_into_self_loop.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    autoref_tags(&xml),
    tags(&[
      ("&#160;1", "S1.1"),
      ("&#160;1.1", "S1.SS1.1"),
      ("&#160;2", "S2.1")
    ]),
    "{xml}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S2.p1.1\""],
    r#"<p xml:id="S2.p1.1">See <ref labelref="LABEL:ss"/>. Last words.</p>"#,
  );
}

/// `\let\subsectionautorefname\sectionautorefname` over a self-naming `\sectionautorefname`: the copy shares a body
/// that names the macro it copies, not the copy (`chain_of`). pdflatex 0 errors, "See 1.1. Last words.". Ours: every
/// autoref tag the number alone, no Error. Red (main cbb4cba440f and round 0): Fatal Stomach:MemoryBudget at the first
/// `\section`. Repro cross-references/autoref_name_let_copy_of_self_named.
#[test]
fn let_copy_of_self_named_name_is_not_run() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_name_let_copy_of_self_named.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    autoref_tags(&xml),
    tags(&[
      ("&#160;1", "S1.1"),
      ("&#160;1.1", "S1.SS1.1"),
      ("&#160;2", "S2.1")
    ]),
    "{xml}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S2.p1.1\""],
    r#"<p xml:id="S2.p1.1">See <ref labelref="LABEL:ss"/>. Last words.</p>"#,
  );
}

/// `\def\figureautorefname{\tableautorefname}\def\tableautorefname{\figureautorefname}`: neither names itself, the two
/// loop. pdflatex 0 errors (no `\autoref`). Ours: the figure's autoref tag the number alone, no Error, "Last words."
/// kept. Red (main cbb4cba440f and round 0): Fatal at the figure. Repro
/// cross-references/autoref_name_cycle_through_another_name.
#[test]
fn two_name_cycle_is_not_run() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_name_cycle_through_another_name.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    autoref_tags(&xml),
    tags(&[
      ("section&#160;1", "S1.1"),
      ("subsection&#160;1.1", "S1.SS1.1"),
      ("section&#160;2", "S2.1"),
      ("&#160;1", "S2.F1.1"),
    ]),
    "{xml}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S2.p2.1\""],
    r#"<p xml:id="S2.p2.1">Last words.</p>"#,
  );
}

/// The kernel's name-noun test through an alias: `\def\fooname{\barname}` with `\def\barname{\sf\barname}` is no name
/// (`is_name_noun`), so `\refstepcounter{foo}`'s tags do not run it, and their held Error (`tag_forms`) stays silent:
/// LaTeX never prints `\fooname`. pdflatex 0 errors, "See 1. Last words.". The label's anchor has the
/// counter's number and no name; the section's tags are whole. Red (main cbb4cba440f and round 0): Fatal at `\refstepcounter{foo}`.
/// Repro cross-references/autoref_counter_name_through_alias.
#[test]
fn counter_name_through_alias_is_no_name() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_counter_name_through_alias.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "section",
    &["xml:id=\"S1\""],
    &nb(
      r#"<section inlist="toc" labels="LABEL:s" xml:id="S1"><tags><tag>1</tag><tag role="autoref">section&#160;1<text xml:id="S1.1"/></tag><tag role="refnum">1</tag><tag role="typerefnum">§1</tag></tags><title><tag close=". ">1</tag>One</title><toctitle><tag close=" ">1</tag>One</toctitle><para xml:id="S1.p1"><p xml:id="S1.p1.2">Text one.<anchor labels="LABEL:f" xml:id="S1.p1.1"><tags><tag role="autoref">&#160;1<text xml:id="S1.p1.1.1"/></tag><tag role="refnum">1</tag></tags></anchor></p></para></section>"#,
    ),
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S2.p1.1\""],
    r#"<p xml:id="S2.p1.1">See <ref labelref="LABEL:f"/>. Last words.</p>"#,
  );
}

/// No-regression: hyperref's own aliases `\AMSautorefname` and `\Hfootnoteautorefname` (hyperref.sty:8293-8294) end,
/// so the alias walk leaves them run: pdflatex "See Equation 1 and footnote 1.". Passes on main cbb4cba440f. Repro
/// cross-references/autoref_name_aliases_still_print.
#[test]
fn hyperref_name_aliases_still_print() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_name_aliases_still_print.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    autoref_tags(&xml),
    tags(&[
      ("section&#160;1", "S1.1"),
      ("footnote&#160;1", "footnote1.1"),
      ("Equation&#160;1", "S1.E1.1"),
      ("section&#160;2", "S2.1"),
    ]),
    "{xml}"
  );
}

/// The subsection whose autoref tag is "Sub 1.1", the name run (round 1's mention-read-unexpanded guards).
const SUBSECTION_NAMED_SUB: &str = r#"<subsection inlist="toc" labels="LABEL:ss" xml:id="S1.SS1"><tags><tag>1.1</tag><tag role="autoref">Sub&#160;1.1<text xml:id="S1.SS1.1"/></tag><tag role="refnum">1.1</tag><tag role="typerefnum">§1.1</tag></tags><title><tag close=". ">1.1</tag>Sub</title><toctitle><tag close=" ">1.1</tag>Sub</toctitle><para xml:id="S1.SS1.p1"><p xml:id="S1.SS1.p1.1">More text.</p></para></subsection>"#;

/// `\def\subsectionautorefname{Sub\noexpand\subsectionautorefname}`: `\noexpand` reads the mention without expanding
/// it (tex.web §367), so the name ends: pdflatex 0 errors, "See Sub 1.1.". Ours as main cbb4cba440f: the tag "Sub 1.1", no
/// Error. Red (round 0): " 1.1" and Error:recursion. Repro cross-references/autoref_self_mention_read_unexpanded.
#[test]
fn self_mention_after_noexpand_is_no_loop() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_self_mention_read_unexpanded.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "subsection",
    &["xml:id=\"S1.SS1\""],
    &nb(SUBSECTION_NAMED_SUB),
  );
}

/// `\def\subsectionautorefname{\gdef\subsectionautorefname{Subsec.}Sub}`: `\gdef` reads the name it defines without
/// expanding it (get_r_token, tex.web §1215, §1218), so the name ends: pdflatex 0 errors, "See Sub 1.1.". Ours as main cbb4cba440f:
/// the tag "Sub 1.1", no Error. Red (round 0): " 1.1" and Error:recursion. Repro
/// cross-references/autoref_self_redefining_name_prints.
#[test]
fn self_redefining_name_is_no_loop() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_self_redefining_name_prints.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "subsection",
    &["xml:id=\"S1.SS1\""],
    &nb(SUBSECTION_NAMED_SUB),
  );
}

/// How many `Error:recursion` the log raises for `cs` naming itself.
fn self_named_errors(log: &str, cs: &str) -> usize {
  log
    .matches(&format!("Error:recursion:{cs} {cs} names itself"))
    .count()
}

/// Round 2 (review B1): a `\<type>name` the kernel declines for naming itself (`\iflx@namenoun`) errs where its tag
/// prints, as TeX loops there (`\lx@selfnamed`): once per caption. babel's `\addto\captionsenglish{\def\figurename
/// {\figurename}}` and two figures: pdflatex never ends at the first caption. Two Errors, each caption's tag the number
/// alone, the text after kept; the tags at the targets hold theirs (`tag_forms`), shown by no reference. Perl and
/// main cbb4cba440f raise 3 per figure (the role-less and typerefnum tags too, which TeX never typesets). Red (round 0, 1):
/// 0 Errors. Repro cross-references/caption_name_names_itself.
#[test]
fn self_named_caption_name_errs_per_caption() {
  let (log, xml) = convert_with(
    repro!("cross-references/caption_name_names_itself.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert_eq!(self_named_errors(&log, "\\figurename"), 2, "{log}");
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S1.F1\""],
    &nb(
      r#"<figure inlist="lof" labels="LABEL:f" xml:id="S1.F1"><tags><tag>1</tag><tag role="autoref">Figure&#160;1<text xml:id="S1.F1.1"/></tag><tag role="refnum">1</tag></tags><toccaption><tag close=" ">1</tag>C</toccaption><caption><tag close=": ">1</tag>C</caption></figure>"#,
    ),
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S1.p2.1\""],
    r#"<p xml:id="S1.p2.1">See <ref class="ltx_refmacro_autoref" labelref="LABEL:s" show="autoref"/>, <ref labelref="LABEL:f"/> and <ref class="ltx_refmacro_autoref" labelref="LABEL:g" show="autoref"/>. Last words.</p>"#,
  );
}

/// Review v17: `\def\figurename{\myfig}\def\myfig{\textbf{F}\figurename}`, a caption name naming itself through an
/// alias (`names_itself`): pdflatex never ends at the caption. One Error, no Fatal, the caption's tag the number alone,
/// "Last words." kept. Red (main cbb4cba440f and round 0): Fatal at the figure; round 1: 0 Errors. Repro
/// cross-references/caption_name_through_alias_cycle.
#[test]
fn caption_name_through_alias_cycle_errs_once() {
  let (log, xml) = convert_with(
    repro!("cross-references/caption_name_through_alias_cycle.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_eq!(self_named_errors(&log, "\\figurename"), 1, "{log}");
  assert_element(
    &xml,
    "figure",
    &["xml:id=\"S0.F1\""],
    r#"<figure inlist="lof" labels="LABEL:f" xml:id="S0.F1"><tags><tag>1</tag><tag role="refnum">1</tag></tags><toccaption><tag close=" ">1</tag>C</toccaption><caption><tag close=": ">1</tag>C</caption></figure>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r#"<p xml:id="p1.1">See <ref labelref="LABEL:f"/>. Last words.</p>"#,
  );
}

/// The title tag's path: `\renewcommand{\chaptername}{\chaptername}` in report, where `\@makechapterhead` prints it
/// and pdflatex never ends. One Error per chapter title, each title's tag the number alone. Red (round 0, 1): 0 Errors.
/// Repro cross-references/chapter_name_names_itself.
#[test]
fn self_named_chapter_name_errs_per_title() {
  let (log, xml) = convert_with(
    repro!("cross-references/chapter_name_names_itself.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert_eq!(self_named_errors(&log, "\\chaptername"), 2, "{log}");
  assert_element(
    &xml,
    "chapter",
    &["xml:id=\"Ch1\""],
    r#"<chapter inlist="toc" labels="LABEL:c" xml:id="Ch1"><tags><tag>1</tag><tag role="refnum">1</tag></tags><title><tag close=" ">1</tag>One</title><para xml:id="Ch1.p1"><p xml:id="Ch1.p1.1">Text one.</p></para></chapter>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"Ch2.p1.1\""],
    r#"<p xml:id="Ch2.p1.1">See <ref labelref="LABEL:c"/>. Last words.</p>"#,
  );
}

/// A held tag of a role no binding holds (`tie_held_tags`): the typerefnum of a figure whose `\figurename` names
/// itself holds its Error at the figure and raises it where ntheorem's `\thref` shows it. Two Errors: the caption's,
/// and the typerefnum's at the `\thref`. Red (main cbb4cba440f): Fatal at the figure; round 0, 1: 0 Errors. Repro
/// cross-references/typerefnum_of_self_named_name_errs_where_shown.
#[test]
fn typerefnum_of_self_named_name_errs_where_shown() {
  let (log, xml) = convert_with(
    repro!("cross-references/typerefnum_of_self_named_name_errs_where_shown.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert_eq!(self_named_errors(&log, "\\figurename"), 2, "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S1.p2.1\""],
    r#"<p xml:id="S1.p2.1">See <ref labelref="LABEL:f" show="typerefnum"/>. Last words.</p>"#,
  );
}

/// Review S1 (v04): `\def\X{\Y}\let\Z\X\def\X{Sec}\def\Y{\X}\def\sectionautorefname{\Z}`. Once `\X` is
/// redefined, `\Z` is no copy of it (`let_original`): the chain `\Z` -> `\Y` -> `\X` ends in "Sec". pdflatex 0 errors,
/// "See Sec 1, subsection 1.1, Figure 1.". Ours: the section's autoref tag "Sec 1", no Error. Red (round 1): " 1" and
/// Error:recursion. Repro cross-references/autoref_name_let_original_redefined.
#[test]
fn let_copy_of_redefined_original_is_another_macro() {
  let (log, xml) = convert_with(
    repro!("cross-references/autoref_name_let_original_redefined.tex"),
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    autoref_tags(&xml),
    tags(&[
      ("Sec&#160;1", "S1.1"),
      ("subsection&#160;1.1", "S1.SS1.1"),
      ("Figure&#160;1", "S1.F1.1"),
    ]),
    "{xml}"
  );
}
