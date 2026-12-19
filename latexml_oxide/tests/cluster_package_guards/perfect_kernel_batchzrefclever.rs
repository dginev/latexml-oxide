//! Red/green guards for ZREFCLEVER: zref-clever's `\zcref` names its target's type and number (latexml-oxide issue
//! 1343), where it printed zref's "??" — zref's label data exists only after an `.aux` round trip LaTeXML does not
//! make.
//! The binding (latexml_contrib `zref_clever_sty.rs`, OXIDIZED_DESIGN_DIVERGENCES #1309) puts the names on the labelled
//! object when it is labelled and leaves the reference to post, as cleveref's binding does. Each guard converts a
//! repro under `tools/perfect_kernel/repros/cross-references/`, pins the diagnostics of both stages by count, asserts
//! the rendered paragraph's whole text and, as a backstop, the target's tags and the references whole. Witnesses
//! 2607.04828, 2601.16039, 2603.12258, 2604.09135.
use std::path::{Path, PathBuf};

use latexml::util::test::{
  convert_bytes_files_then, current_test_name, kpse_text, skip, xml_element,
};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch64zf::post_logged,
};

/// The core log, the core XML, the HTML page and the post log of `tex` converted under ar5iv.
fn render(tex: &str) -> (String, String, String, String) { render_with(tex, &[]) }

/// [`render`] with `files` beside the document: a zref-clever version's own files, found before the TeX tree's.
fn render_with(tex: &str, files: &[(&str, &[u8])]) -> (String, String, String, String) {
  let (log, xml, (html, post_log)) = convert_bytes_files_then(
    tex.as_bytes(),
    files,
    Some("ar5iv.sty"),
    |xml, source_dir| post_logged(xml, source_dir.to_str().expect("a UTF-8 path")),
  );
  (log, xml, html, post_log)
}

/// Whether the TeX tree's zref-clever is 0.4.0 or later, declaring its `labelhook` switch, the guards on it then
/// running; else the test is skipped visibly: before 0.4.0 the binding steps aside and pdflatex prints "??" (OD #1309).
fn tree_zref_clever_0_4() -> bool {
  let declares_labelhook = |sty: String| sty.contains(r"\bool_new:N \l__zrefclever_labelhook_bool");
  if kpse_text("zref-clever.sty").is_some_and(declares_labelhook) {
    return true;
  }
  skip(
    &current_test_name(),
    "the TeX tree has no zref-clever 0.4.0 or later (no labelhook: the binding steps aside)",
  );
  false
}

/// The rendered text of the HTML paragraph `<p id="{id}" …>`: its markup dropped, its entities read.
fn paragraph_text(html: &str, id: &str) -> String {
  let open = format!("<p id=\"{id}\"");
  let start = html
    .find(&open)
    .unwrap_or_else(|| panic!("no paragraph {id} in\n{html}"));
  let body = &html[start..];
  let body =
    &body[body.find('>').expect("an open tag") + 1..body.find("</p>").expect("a closed paragraph")];
  let mut text = String::new();
  let mut in_tag = false;
  for c in body.chars() {
    match c {
      '<' => in_tag = true,
      '>' => in_tag = false,
      _ if !in_tag => text.push(c),
      _ => {},
    }
  }
  text
    .replace("&nbsp;", "\u{a0}")
    .replace("&#160;", "\u{a0}")
    .replace("&amp;", "&")
}

/// Both stages clean, the paragraph's rendered text.
fn clean_paragraph(tex: &str, id: &str) -> (String, String) {
  let (log, xml, html, post_log) = render(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    (error_count(&post_log), warning_count(&post_log)),
    (0, 0),
    "{post_log}"
  );
  (paragraph_text(&html, id), xml)
}

/// One label, a reference after it: the section takes zref-clever's names for its type and its number as tags, the
/// reference shows them ("section 1"; was "??"). Issue 1343's own document. Repro
/// cross-references/zref_clever_single_names_the_type.
#[test]
fn zref_clever_single_names_the_type() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (text, xml) = clean_paragraph(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_single_names_the_type.tex"
    ),
    "S1.p1.1",
  );
  assert_eq!(text, "See section\u{a0}1.");
  assert_eq!(
    xml_element(&xml, "tags", &[]).as_deref(),
    Some(
      "<tags><tag>1</tag><tag role=\"autoref\">section\u{a0}1<text xml:id=\"S1.1\"/></tag><tag role=\"refnum\">1</tag><tag role=\"typerefnum\">§1</tag><tag role=\"zcname\">section</tag><tag role=\"zcnames\">sections</tag><tag role=\"zcnamecap\">Section</tag><tag role=\"zcnamescap\">Sections</tag><tag role=\"zcnamelc\">section</tag><tag role=\"zcnameslc\">sections</tag><tag role=\"zcnum\">1</tag><tag role=\"zctype\">section</tag></tags>"
    ),
    "{xml}"
  );
  assert_eq!(
    xml_element(&xml, "ref", &[]).as_deref(),
    Some("<ref labelref=\"LABEL:sec:a\" show=\"zcname~zcnum|refnum\"/>"),
    "{xml}"
  );
}

/// References before their labels resolve (the names are the target's, filled in by post); a list names its type in
/// the plural, its numbers joined by the language's `pairsep`; `S` capitalises; an equation's number sits in its
/// `refbounds-first-sg`, "(1)". Repro cross-references/zref_clever_forward_list_and_capfirst.
#[test]
fn zref_clever_forward_list_and_capfirst() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (text, _) = clean_paragraph(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_forward_list_and_capfirst.tex"
    ),
    "p1.1",
  );
  assert_eq!(
    text,
    "See sections\u{a0}1 and\u{a0}2 and Equation\u{a0}(1)."
  );
}

/// The type is the one zref-clever records at the label (`zc@type`), which an environment hook's `countertype`
/// sets (a lemma on the theorem counter is a lemma); the type's `cap`, the reference's `nocap`, `noname`. Repro
/// cross-references/zref_clever_countertype_cap_nocap_noname.
#[test]
fn zref_clever_countertype_cap_nocap_noname() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (text, _) = clean_paragraph(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_countertype_cap_nocap_noname.tex"
    ),
    "p1.1",
  );
  assert_eq!(text, "By Lemma\u{a0}2, lemma\u{a0}2, 2.");
}

/// `\zcpageref` is `\zcref` (no pages here, as `\cpageref` is `\cref`); an undefined label is the kernel's missing
/// target, as `\ref`'s: one post Warning, the label shown. Repro
/// cross-references/zref_clever_pageref_and_undefined_label.
#[test]
fn zref_clever_pageref_and_undefined_label() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (log, _, html, post_log) = render(include_str!(
    "../../../tools/perfect_kernel/repros/cross-references/zref_clever_pageref_and_undefined_label.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    (error_count(&post_log), warning_count(&post_log)),
    (0, 1),
    "{post_log}"
  );
  assert_eq!(
    post_log
      .lines()
      .filter(|line| line.starts_with("Warning:expected:ids Missing Target for Label"))
      .count(),
    1,
    "{post_log}"
  );
  assert_eq!(
    paragraph_text(&html, "S1.p1.1"),
    "P section\u{a0}1; U LABEL:nope."
  );
}

/// A type's own names (`\zcRefTypeSetup`) come before the language's; under `abbrev` the reference names the type by
/// its `-ab` name, under `S` (`noabbrevfirst`) by its full capitalised one. Repro
/// cross-references/zref_clever_type_names_and_abbrev.
#[test]
fn zref_clever_type_names_and_abbrev() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (text, _) = clean_paragraph(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_type_names_and_abbrev.tex"
    ),
    "S1.p1.1",
  );
  assert_eq!(
    text,
    "See sec.\u{a0}1, Sec.\u{a0}1, fig.\u{a0}1 and Figure\u{a0}1."
  );
}

/// A language whose names are per declension variant and capitalised (german: `N-Name-sg`, `allcaps`). Repro
/// cross-references/zref_clever_language_variant_names.
#[test]
fn zref_clever_language_variant_names() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (text, _) = clean_paragraph(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_language_variant_names.tex"
    ),
    "S2.p1.1",
  );
  assert_eq!(
    text,
    "Siehe Abschnitt\u{a0}1 und Abschnitte\u{a0}1 und\u{a0}2."
  );
}

/// The label list read as `\seq_set_from_clist:Nn` reads it: an item's one brace group stripped (2603.12258's
/// `\cref{{par:touch}}` through `\newcommand{\cref}[1]{\zcref{#1}}`), spaces trimmed. Repro
/// cross-references/zref_clever_braced_label_items.
#[test]
fn zref_clever_braced_label_items() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (text, _) = clean_paragraph(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_braced_label_items.tex"
    ),
    "S2.p1.1",
  );
  assert_eq!(text, "See section\u{a0}1 and sections\u{a0}1 and\u{a0}2.");
}

/// `\@currentcounter` where latex.ltx sets it and LaTeXML stepped the counter elsewhere: after a float's caption that
/// follows its sub-floats (the float's counter was stepped in the first sub-float's group; latex.ltx:17391-17396), in a
/// footnote's text, in a `\footnotetext` and in a minipage's footnote (`\@mpfn`; latex.ltx:17664, :16350), and the
/// section's again after the note. Each `[...]` is `\@currentcounter` printed there, in source order (was `[section]`
/// throughout). Repro cross-references/currentcounter_in_footnotes_and_parent_captions.
#[test]
fn currentcounter_in_footnotes_and_parent_captions() {
  let (log, xml, _, post_log) = render(include_str!(
    "../../../tools/perfect_kernel/repros/cross-references/currentcounter_in_footnotes_and_parent_captions.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    (error_count(&post_log), warning_count(&post_log)),
    (0, 0),
    "{post_log}"
  );
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  let text: String = doc
    .descendants()
    .filter(|node| node.is_text())
    .filter_map(|node| node.text())
    .collect();
  let counters: Vec<&str> = text
    .split('[')
    .skip(1)
    .filter_map(|piece| piece.split_once(']').map(|(counter, _)| counter))
    .collect();
  assert_eq!(
    counters,
    [
      "figure",
      "table",
      "section",
      "footnote",
      "footnote",
      "section",
      "mpfootnote"
    ],
    "{xml}"
  );
}

/// A label after a float's caption that follows its sub-floats, and one in a footnote's text, name the float's type
/// and the footnote's (`\@currentcounter` there, which zref-clever's `zc@type` reads), where they named the section
/// (2604.12359's `\zcref` to a figure of two subfigures printed "Section 3"). Repro
/// cross-references/zref_clever_type_of_parent_float_and_footnote.
#[test]
fn zref_clever_type_of_parent_float_and_footnote() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (text, _) = clean_paragraph(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_type_of_parent_float_and_footnote.tex"
    ),
    "S1.p2.1",
  );
  assert_eq!(
    text,
    "See figure\u{a0}1, figure\u{a0}1b, table\u{a0}1, table\u{a0}2, table\u{a0}2a, section\u{a0}1, \
     footnote\u{a0}1,\nfootnote\u{a0}a."
  );
}

/// A label the kernel puts on an object zref-clever has already named (a raw `\refstepcounter` of an unnamed counter in
/// section 1, of a named one in section 2) leaves the object's names as its first label gave them; it replaced them
/// ("1", "problem 2"). Repro cross-references/zref_clever_second_label_keeps_names.
#[test]
fn zref_clever_second_label_keeps_names() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (text, _) = clean_paragraph(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_second_label_keeps_names.tex"
    ),
    "S2.p2.1",
  );
  assert_eq!(text, "See section\u{a0}1, section\u{a0}1, section\u{a0}2.");
}

/// A list names each run of references to one type once, in the plural for several, joined within a type by
/// `pairsep`/`listsep`/`lastsep` and between types by `tpairsep`/`tlistsep`/`tlastsep`; `S` capitalises the first
/// type alone; `noref` names each run, `noname` numbers it; a formula holding the call reverts to it (was
/// `\lx@zcref{…}`). 2604.12359's "Table 3 and Figures 3, 4 and 5" (was "Tables 3, 3, 4 and 5"). Repro
/// cross-references/zref_clever_list_names_each_run.
#[test]
fn zref_clever_list_names_each_run() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (text, xml) = clean_paragraph(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_list_names_each_run.tex"
    ),
    "S1.p1.1",
  );
  assert_eq!(
    text,
    "A table\u{a0}1 and\u{a0}figures\u{a0}1, 3 and\u{a0}5. B Section\u{a0}1 and\u{a0}figure\u{a0}1. C \
     figure\u{a0}1, table\u{a0}1, and\u{a0}figure\u{a0}3.\nD figures and\u{a0}table. E 1 and\u{a0}1 \
     and\u{a0}3. F y=by\u{a0}figures\u{a0}1\u{a0}and\u{a0}3."
  );
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  let tex: Vec<&str> = doc
    .descendants()
    .filter(|node| node.has_tag_name("Math"))
    .filter_map(|node| node.attribute("tex"))
    .collect();
  assert_eq!(tex, [r"y=\mbox{by \zcref{fig:a,fig:c}}"], "{xml}");
}

/// The rendered text of each element of `html` opened by `open` (`<p `, `<li class="ltx_tocentry`), markup dropped,
/// entities read, each whitespace run one space (`~` and a line break alike).
fn element_texts(html: &str, open: &str, close: &str) -> Vec<String> {
  html
    .split(open)
    .skip(1)
    .map(|body| {
      let body = &body[body.find('>').expect("an open tag") + 1..];
      let body = &body[..body.find(close).unwrap_or(body.len())];
      let (mut text, mut in_tag) = (String::new(), false);
      for c in body.chars() {
        match c {
          '<' => in_tag = true,
          '>' => in_tag = false,
          _ if !in_tag => text.push(c),
          _ => {},
        }
      }
      let text = text
        .replace("&nbsp;", " ")
        .replace("&#160;", " ")
        .replace("&amp;", "&");
      text.split_whitespace().collect::<Vec<_>>().join(" ")
    })
    .collect()
}

/// A matrix of reference targets (DG 2026-12-17): both stages clean, and each row `R<kind>: \ref | \autoref | \cref |
/// \zcref` as pdflatex prints it (`expected`, its `|` an em dash as OT1 prints it), cell by cell, but for the `red`
/// cells (row, column), each a named row in the repro's header.
fn assert_matrix(tex: &str, expected: &[&str], red: &[(&str, usize)]) -> String {
  let (log, _, html, post_log) = render(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    (error_count(&post_log), warning_count(&post_log)),
    (0, 0),
    "{post_log}"
  );
  let rows: Vec<String> = element_texts(&html, "<p ", "</p>")
    .into_iter()
    .filter(|text| text.starts_with('R') && text.contains(": "))
    .collect();
  assert_eq!(rows.len(), expected.len(), "{rows:#?}");
  for (row, want) in rows.iter().zip(expected) {
    let name = want.split_once(": ").expect("a row name").0;
    let red_columns: Vec<usize> = red
      .iter()
      .filter(|(r, _)| *r == name)
      .map(|(_, column)| *column)
      .collect();
    if red_columns.is_empty() {
      assert_eq!(row, want);
      continue;
    }
    let (got, want) = (
      row.split(" — ").collect::<Vec<_>>(),
      want.split(" — ").collect::<Vec<_>>(),
    );
    assert_eq!(got.len(), want.len(), "{row}");
    for (column, (got, want)) in got.iter().zip(&want).enumerate() {
      if !red_columns.contains(&column) {
        assert_eq!(got, want, "{name} column {column}: {row}");
      }
    }
  }
  html
}

/// Every kind of reference target, each referenced by `\ref`, `\autoref`, `\cref` and `\zcref` side by side, as
/// pdflatex prints them, so a wrong type name shows in one place (DG 2026-12-17): sectioning, appendix, footnotes,
/// equations (align, subequations, gather), floats, sub-floats, a parent float after them, `\captionof`, a nested
/// item, theorems, a listing, an algorithm, a list in a caption copied to the LoF and a mixed list; the report class's
/// part and chapter. Every `\zcref` was "??". RED cells, each a named row: Rpar `\autoref` (AUTOREFUNNUM), Rapp
/// `\cref` (CREFAPPENDIX), Rmpfn `\autoref`/`\cref` (MPFNNAME), Rfntext `\zcref` (ZCFNTEXT), Rlem `\cref`
/// (CREFSHARED), Rprob (ZCRAWSTEP), Rlst `\zcref` (ZCLSTLABEL). Repros cross-references/zref_clever_kinds_matrix,
/// zref_clever_kinds_matrix_report.
#[test]
fn zref_clever_kinds_matrix() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let html = assert_matrix(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_kinds_matrix.tex"
    ),
    &[
      "Rsec: 1 — section 1 — section 1 — section 1.",
      "Rsubsec: 1.1 — subsection 1.1 — section 1.1 — section 1.1.",
      "Rpar: 1.1 — section 1.1 — section 1.1 — section 1.1.",
      "Rapp: A — Appendix A — section A — appendix A.",
      "Rfn: 1 — footnote 1 — footnote 1 — footnote 1.",
      "Rmpfn: a — section a — ?? a — footnote a.",
      "Rfntext: 2 — footnote 2 — footnote 2 — footnote 2.",
      "Req: 1 — Equation 1 — eq. (1) — equation (1).",
      "Ral: 3 — Equation 3 — eq. (3) — equation (3).",
      "Rsubeq: 4b — Equation 4b — eq. (4b) — equation (4b).",
      "Rsubeqp: 4 — Equation 4 — eq. (4) — equation (4).",
      "Rga: 6 — Equation 6 — eq. (6) — equation (6).",
      "Rfig: 1 — Figure 1 — fig. 1 — figure 1.",
      "Rsubfig: 2a — Figure 2a — fig. 2a — figure 2a.",
      "Rparfig: 2 — Figure 2 — fig. 2 — figure 2.",
      "Rtab: 1 — Table 1 — table 1 — table 1.",
      "Rsubtab: 2a — Table 2a — table 2a — table 2a.",
      "Rpartab: 2 — Table 2 — table 2 — table 2.",
      "Rcof: 3 — Figure 3 — fig. 3 — figure 3.",
      "Ritem: 1a — item 1a — item 1a — item 1a.",
      "Rthm: 1 — Theorem 1 — theorem 1 — theorem 1.",
      "Rlem: 2 — Theorem 2 — theorem 2 — theorem 2.",
      "Rprob: 1 — 1 — ?? 1 — problem 1.",
      "Rlst: 1 — Listing 1 — listing 1 — listing 1.",
      "Ralg: 1 — 1 — algorithm 1 — algorithm 1.",
      "Rlof: Parent after section 1 and equation (1).",
      "Rmix: sections 1 and 1.1, equations (1) and (3), figures 1 and 2a, table 1, footnote 1, theorems 1 and 2, and \
       algorithm 1.",
    ],
    &[
      ("Rpar", 1),
      ("Rapp", 2),
      ("Rmpfn", 1),
      ("Rmpfn", 2),
      ("Rfntext", 3),
      ("Rlem", 2),
      ("Rprob", 0),
      ("Rprob", 1),
      ("Rprob", 2),
      ("Rprob", 3),
      ("Rlst", 3),
    ],
  );
  // (the LoF entry of the caption holding a list; the LoF lists the subfigure too, where subcaption's `lofdepth` 1
  // leaves it out)
  let entries = element_texts(
    &html,
    "<li class=\"ltx_tocentry ltx_tocentry_figure",
    "</li>",
  );
  assert!(
    entries
      .iter()
      .any(|entry| entry == "2 Parent after section 1 and equation (1)"),
    "{entries:?}"
  );
  assert_matrix(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_kinds_matrix_report.tex"
    ),
    &[
      "Rpart: I — Part I — part I — part I.",
      "Rchap: 1 — chapter 1 — chapter 1 — chapter 1.",
      "Rsec: 1.1 — section 1.1 — section 1.1 — section 1.1.",
      "Rmix: part I, chapter 1, and section 1.1.",
    ],
    &[],
  );
}

/// A theorem sharing a sibling's counter through thmtools (`\newtheorem{definition}[theorem]` once thmtools is
/// loaded, `\declaretheorem[sibling=…]`, `[numberlike=…]`, `[sharenumber=…]`) or aliascnt's `\newaliascnt` steps its
/// own alias counter, so `\@currentcounter`, zref-clever's type, is the theorem's: "definition 2", where it was
/// "theorem 2" (2604.09135's Definitions, Assumptions and Settings read "Theorem"). A type zref-clever has no name for
/// prints its number (pdflatex "?? 4"; OXIDIZED_DESIGN_DIVERGENCES #1309). Repros
/// cross-references/zref_clever_alias_counter_types, zref_clever_aliascnt_types.
#[test]
fn zref_clever_alias_counter_names_its_theorem() {
  if !tree_zref_clever_0_4() {
    return;
  }
  assert_matrix(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_alias_counter_types.tex"
    ),
    &[
      "Rthm: 1 — Theorem 1 — theorem 1 — theorem 1.",
      "Rdefn: 2 — Definition 2 — definition 2 — definition 2.",
      "Rrem: 3 — Remark 3 — remark 3 — remark 3.",
      "Rasm: 4 — Assumption 4 — Assumption 4 — 4.",
      "Rclm: 5 — Claim 5 — Claim 5 — 5.",
      "Rmix: theorem 1, definition 2, remark 3, and 5.",
    ],
    &[],
  );
  assert_matrix(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_aliascnt_types.tex"
    ),
    &[
      "Rthm: 1 — Theorem 1 — theorem 1 — theorem 1.",
      "Rlem: 2 — 2 — lemma 2 — lemma 2.",
      "Rmix: theorem 1 and lemma 2.",
    ],
    &[],
  );
}

/// A list in a section title and in a caption, copied by post to the TOC, the LoF, `\nameref` and a link's tooltip,
/// is settled as the list itself is (one name per run, one separator per slot, a `noref` reference after its run's
/// first gone): it kept every slot's six separators ("section 1 and , and and , , and equation (1)"). Repro
/// cross-references/zref_clever_copied_list_settled.
#[test]
fn zref_clever_copied_list_settled() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (log, _, html, post_log) = render(include_str!(
    "../../../tools/perfect_kernel/repros/cross-references/zref_clever_copied_list_settled.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    (error_count(&post_log), warning_count(&post_log)),
    (0, 0),
    "{post_log}"
  );
  let entries = element_texts(&html, "<li class=\"ltx_tocentry", "</li>");
  assert_eq!(entries, [
    "1 A",
    "2 B and section 1 and equation (1)",
    "1 F after sections 1 and 2 and equation (1); sections"
  ]);
  let paragraphs = element_texts(&html, "<p ", "</p>");
  assert_eq!(
    paragraphs.last().map(String::as_str),
    Some(
      "See F after sections 1 and 2 and equation (1); sections and B and section 1 and equation (1)."
    )
  );
  assert!(
    html.contains("title=\"2 B and section 1 and equation (1)\""),
    "{html}"
  );
}

/// A run is of one type, the label's `zctype` tag, not of one printed name: two types `\zcRefTypeSetup` names alike
/// are two runs ("result 1, result 1, and result 2"; was "results 1, 1 and 2"). Repro
/// cross-references/zref_clever_runs_keyed_by_type.
#[test]
fn zref_clever_runs_keyed_by_type() {
  if !tree_zref_clever_0_4() {
    return;
  }
  let (text, _) = clean_paragraph(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_runs_keyed_by_type.tex"
    ),
    "p1.1",
  );
  assert_eq!(
    text,
    "See result\u{a0}1, result\u{a0}1, and\u{a0}result\u{a0}2."
  );
}

/// The directory of zref-clever's released versions, one folder per tag (`v0.4.3/zref-clever.sty`, …), which the
/// guards on a real old version read. Not in the repo (LPPL; DG 2026-12-17): generate it from the gusbrs/zref-clever
/// tags with `tex zref-clever.ins` (background/SOURCES.md), then run, e.g.
/// `LATEXML_ZREFCLEVER_VERSIONS=$PWD/background/zref-clever-versions cargo nextest run -E 'test(zref_clever_0_4)'`.
const VERSIONS_VAR: &str = "LATEXML_ZREFCLEVER_VERSIONS";

/// The `files` of zref-clever `tag` from `$LATEXML_ZREFCLEVER_VERSIONS/<tag>/`, else
/// `<workspace>/background/zref-clever-versions/<tag>/`; with neither directory (CI) the test is skipped visibly. A
/// chosen directory missing a file fails the test: it was meant to run.
fn zref_clever_version(tag: &str, files: &[&'static str]) -> Option<Vec<(&'static str, Vec<u8>)>> {
  let root = std::env::var_os(VERSIONS_VAR)
    .filter(|dir| !dir.is_empty())
    .map(PathBuf::from)
    .or_else(|| {
      let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../background/zref-clever-versions");
      dir.is_dir().then_some(dir)
    });
  let Some(root) = root else {
    skip(
      &current_test_name(),
      &format!(
        "no zref-clever {tag} files: set {VERSIONS_VAR}, or generate background/zref-clever-versions \
         (background/SOURCES.md)"
      ),
    );
    return None;
  };
  let dir = root.join(tag);
  Some(
    files
      .iter()
      .map(|&name| {
        let path = dir.join(name);
        let bytes = std::fs::read(&path)
          .unwrap_or_else(|err| panic!("zref-clever {tag}: {}: {err}", path.display()));
        (name, bytes)
      })
      .collect(),
  )
}

/// [`render_with`] beside zref-clever `tag`'s `files` ([`zref_clever_version`]); None when they are not here.
fn render_version(
  tex: &str,
  tag: &str,
  files: &[&'static str],
) -> Option<(String, String, String, String)> {
  let files = zref_clever_version(tag, files)?;
  let files: Vec<(&str, &[u8])> = files
    .iter()
    .map(|(name, bytes)| (*name, bytes.as_slice()))
    .collect();
  Some(render_with(tex, &files))
}

/// The fixture directory of our zref-clever stand-in beside its repro.
macro_rules! zc_fixture {
  ($dir:literal, $file:literal) => {
    include_bytes!(concat!(
      "../../../tools/perfect_kernel/repros/cross-references/",
      $dir,
      "/",
      $file
    ))
  };
}

/// zref-clever 0.4.x (TeX Live 2023, issue 1343's reporter has 0.4.3) names the variant setting
/// `\l__zrefclever_ref_decl_case_tl`, renamed in 0.5.0: the binding reads it under the name the version defines, so the
/// german case-specific names are found (was an Error and "Siehe 1."). The real 0.4.3 `.sty` and `.lang` files
/// ([`VERSIONS_VAR`]; skipped without them) beside the document, read by the raw load as TeX reads them, whatever the
/// TeX tree holds and however often `file/zref-clever.sty/after` runs. Repro
/// cross-references/zref_clever_0_4_variant_name.
#[test]
fn zref_clever_0_4_variant_name() {
  let Some((log, _, html, post_log)) = render_version(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_0_4_variant_name.tex"
    ),
    "v0.4.3",
    &[
      "zref-clever.sty",
      "zref-clever-english.lang",
      "zref-clever-german.lang",
    ],
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    (error_count(&post_log), warning_count(&post_log)),
    (0, 0),
    "{post_log}"
  );
  assert!(!log.contains("Info:bindings:zref-clever"), "{log}");
  assert_eq!(
    paragraph_text(&html, "S2.p1.1"),
    "Siehe Abschnitt\u{a0}1 und Abschnitte\u{a0}1 und\u{a0}2."
  );
}

/// zref-clever 0.4.0-0.4.2 (an updated TeX Live 2023) have the option getters and the language-file loader only as
/// `x` variants; the binding makes the `e` ones it calls from the same functions, so a single reference, a list and an
/// equation's `refbounds` print as pdflatex prints them (without: an Error for each undefined variant). The real 0.4.2
/// files ([`VERSIONS_VAR`]; skipped without them) beside the document. Repro
/// cross-references/zref_clever_0_4_x_variants.
#[test]
fn zref_clever_0_4_x_variants() {
  let Some((log, _, html, post_log)) = render_version(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_0_4_x_variants.tex"
    ),
    "v0.4.2",
    &["zref-clever.sty", "zref-clever-english.lang"],
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    (error_count(&post_log), warning_count(&post_log)),
    (0, 0),
    "{post_log}"
  );
  assert!(!log.contains("Info:bindings:zref-clever"), "{log}");
  assert_eq!(
    paragraph_text(&html, "S2.p1.1"),
    "See section\u{a0}1, sections\u{a0}1 and\u{a0}2, and Equation\u{a0}(1)."
  );
}

/// A copy whose date names a later range than its code: the real 0.4.0 (`x` variants only) dated 2023-12-01, 0.4.3's
/// range. The binding makes the `e` variants it calls for every range it binds (an existing one stands), so it prints
/// as pdflatex (was an Error for each, `\__zrefclever_provide_langfile:e` in the text; DG 2026-12-17). The real 0.4.0
/// files ([`VERSIONS_VAR`]; skipped without them), re-dated in memory. Repro cross-references/zref_clever_redated_0_4_0.
#[test]
fn zref_clever_redated_0_4_0_gets_e_variants() {
  let Some(mut files) =
    zref_clever_version("v0.4.0", &["zref-clever.sty", "zref-clever-english.lang"])
  else {
    return;
  };
  let sty = String::from_utf8(std::mem::take(&mut files[0].1)).expect("a UTF-8 zref-clever.sty");
  let provides = r"\ProvidesExplPackage {zref-clever} {2023-06-14} {0.4.0}";
  assert!(
    sty.contains(provides),
    "zref-clever v0.4.0 provides its date as expected"
  );
  files[0].1 = sty
    .replace(
      provides,
      r"\ProvidesExplPackage {zref-clever} {2023-12-01} {0.4.0}",
    )
    .into_bytes();
  let files: Vec<(&str, &[u8])> = files
    .iter()
    .map(|(name, bytes)| (*name, bytes.as_slice()))
    .collect();
  let (log, _, html, post_log) = render_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_redated_0_4_0.tex"
    ),
    &files,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    (error_count(&post_log), warning_count(&post_log)),
    (0, 0),
    "{post_log}"
  );
  assert!(!log.contains("Info:bindings:zref-clever"), "{log}");
  assert_eq!(
    paragraph_text(&html, "S2.p1.1"),
    "See section\u{a0}1, sections\u{a0}1 and\u{a0}2, and Equation\u{a0}(1)."
  );
}

/// zref-clever before 0.4.0 (0.1.0-alpha-0.3.6: TeX Live 2021, 2022, 2023 as first released) has no `labelhook`:
/// `\label` makes no zref label and pdflatex prints "??". The binding steps aside (DG 2026-12-17): the raw package alone,
/// as before the binding ("See ??.", zref's one Warning), and one Info naming the version and what it lacks (was an
/// Error for the undefined switch and "See section 1."). A stand-in for 0.3.6 beside the document. Repro
/// cross-references/zref_clever_0_3/zref_clever_steps_aside_before_0_4.
#[test]
fn zref_clever_steps_aside_before_0_4() {
  let (log, _, html, post_log) = render_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_0_3/zref_clever_steps_aside_before_0_4.tex"
    ),
    &[(
      "zref-clever.sty",
      zc_fixture!("zref_clever_0_3", "zref-clever.sty"),
    )],
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains(
      "Warning:latex:\\GenericWarning LaTeX Warning: Reference `sec:a' on page 1 undefined"
    ),
    "{log}"
  );
  assert_eq!(
    (error_count(&post_log), warning_count(&post_log)),
    (0, 0),
    "{post_log}"
  );
  let infos: Vec<&str> = log
    .lines()
    .filter(|line| line.starts_with("Info:bindings:zref-clever"))
    .collect();
  assert_eq!(
    infos,
    [
      "Info:bindings:zref-clever.sty zref-clever.sty v0.3.6 is interpreted raw, not by its native binding: it has no \\l__zrefclever_labelhook_bool"
    ],
    "{log}"
  );
  assert_eq!(paragraph_text(&html, "S1.p1.1"), "See ??.");
}

/// A shipped copy of zref-clever that provides no date names no version the binding's dispatch knows (`\ver@` empty,
/// date 0 to `\@ifpackagelater`): the binding steps aside, the raw package alone ("See ??.", zref's one Warning), with
/// one Info saying the copy has no date (BM's version dispatch, DG 2026-12-17; OD #1309; was the Info of a version
/// lacking `\l__zrefclever_labelhook_bool`). Our undated stand-in beside the document. Repro
/// cross-references/zref_clever_undated/zref_clever_undated_steps_aside.
#[test]
fn zref_clever_undated_copy_steps_aside() {
  let (log, _, html, post_log) = render_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/cross-references/zref_clever_undated/zref_clever_undated_steps_aside.tex"
    ),
    &[(
      "zref-clever.sty",
      zc_fixture!("zref_clever_undated", "zref-clever.sty"),
    )],
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains(
      "Warning:latex:\\GenericWarning LaTeX Warning: Reference `sec:a' on page 1 undefined"
    ),
    "{log}"
  );
  assert_eq!(
    (error_count(&post_log), warning_count(&post_log)),
    (0, 0),
    "{post_log}"
  );
  let infos: Vec<&str> = log
    .lines()
    .filter(|line| line.starts_with("Info:bindings:zref-clever"))
    .collect();
  assert_eq!(
    infos,
    [
      "Info:bindings:zref-clever.sty zref-clever.sty is interpreted raw, not by its native binding: it has no date"
    ],
    "{log}"
  );
  assert_eq!(paragraph_text(&html, "S1.p1.1"), "See ??.");
}
