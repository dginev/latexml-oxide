//! CREFPREFIX: cleveref's `\cref@constructprefix` (cleveref.sty:369-385), which every `\refstepcounter` runs, computed
//! natively for the release it mirrors (`cleveref_sty.rs` `cref_construct_prefix`, OXIDIZED_DESIGN_DIVERGENCES #1243).
//! Each `cross-references/cleveref_prefix_*` repro, converted with the native path on and off
//! (`cleveref_sty::set_native_override`), gives byte-identical XML, error- and warning-free, with the native path
//! proven to have answered (`native_counts`: the raw macros give the same XML, so nothing else would tell), and every
//! paragraph a repro's `has` rows give (pdflatex's prefixes and macro state) is in the XML whole
//! (`pdflatex_paragraphs`).
use latexml_package::package::cleveref_sty::{native_counts, set_native_override};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::text,
  perfect_kernel_batchrefstepcat::paragraph_texts,
};

macro_rules! repro {
  ($name:literal) => {
    (
      $name,
      include_str!(concat!(
        "../../../tools/perfect_kernel/repros/cross-references/",
        $name,
        ".tex"
      )),
    )
  };
}

const PRELOAD: &str = "[rawstyles,rawclasses]latexml.sty";

/// A repro (its name and text) and the calls the native path answers and leaves to the raw macro in it.
type Case = ((&'static str, &'static str), (u64, u64));

/// A conversion with the native `\cref@constructprefix` on or off: its log, its XML, and the calls the native path
/// answered and left to the raw macro (`None`: not installed).
fn convert(tex: &str, native: bool) -> (String, String, Option<(u64, u64)>) {
  latexml::util::test::convert_with_setup_then(
    tex,
    Some(PRELOAD),
    move || set_native_override(Some(native)),
    |_| native_counts(),
  )
}

/// The text of each `<p …>…</p>` a repro's ``% row:     has `…` `` lines hold: pdflatex's paragraphs, where ours agrees.
fn pdflatex_paragraphs(tex: &str) -> Vec<String> {
  tex
    .lines()
    .filter_map(|line| {
      line
        .strip_prefix("% row:")?
        .trim_start()
        .strip_prefix("has `")?
        .strip_suffix('`')
    })
    .filter_map(|fragment| {
      let body = fragment.strip_prefix("<p")?.strip_suffix("</p>")?;
      let open = body.find('>')?;
      (open == 0 || body.starts_with(' ')).then(|| text(&body[open + 1..]))
    })
    .collect()
}

/// The cleveref.sty of the host tree is the release the native path mirrors (2018/03/27 v0.21.4, every TeX Live since
/// 2018): else the native path is not installed and only the XML comparison holds.
fn tree_has_the_ported_release() -> bool {
  let tex = r"\documentclass{article}
\usepackage{cleveref}
\begin{document}
[\csname ver@cleveref.sty\endcsname]
\end{document}
";
  let (_, xml, _) = convert(tex, true);
  xml.contains("[2018/03/27 v0.21.4 Intelligent cross-referencing]")
}

/// Native and raw give the same document, with the paragraphs the repro's rows give (pdflatex's prefixes: the kernel's
/// steps pass the counter's name in letters, REFSTEPCAT); the native path answers the calls in the table and leaves the
/// rest to the raw macros: a document's own `\cref@resetby` (all of them), a name that is not characters (`\ctr`
/// and `\detokenize` in the direct calls, the six in `protected_name`), an `\afterassignment` pending and a `\cl@`
/// list that is not `\@elt` items (one each in the direct calls).
#[test]
fn native_prefix_matches_the_raw_macros() {
  let ported = tree_has_the_ported_release();
  if !ported {
    latexml::util::test::skip(
      "native_prefix_matches_the_raw_macros (native counts)",
      "the host tree's cleveref.sty is not the release the native path mirrors",
    );
  }
  let cases: [Case; 10] = [
    (repro!("cleveref_prefix_article_sections_equation"), (4, 0)),
    (repro!("cleveref_prefix_report_floats_theorem"), (6, 0)),
    (repro!("cleveref_prefix_subequations"), (6, 0)),
    (repro!("cleveref_prefix_enumerate_levels"), (6, 0)),
    (repro!("cleveref_prefix_subfigure"), (4, 0)),
    (repro!("cleveref_prefix_counterwithin_addtoreset"), (8, 0)),
    (repro!("cleveref_prefix_document_resetby"), (0, 4)),
    (repro!("cleveref_prefix_book_part"), (5, 0)),
    (repro!("cleveref_prefix_direct_call_state"), (16, 4)),
    (repro!("cleveref_prefix_protected_name"), (4, 6)),
  ];
  for ((name, tex), counts) in cases {
    let (log_on, on, answered) = convert(tex, true);
    let paragraphs = paragraph_texts(&on);
    for paragraph in pdflatex_paragraphs(tex) {
      assert!(
        paragraphs.contains(&paragraph),
        "{name}: pdflatex's {paragraph:?} in {paragraphs:?}"
      );
    }
    let (log_off, off, answered_off) = convert(tex, false);
    assert_eq!(answered_off, None, "{name}: the switch");
    if ported {
      assert_eq!(answered, Some(counts), "{name}: the native path's answers");
    }
    for (side, log) in [("native", &log_on), ("raw", &log_off)] {
      assert_eq!(error_count(log), 0, "{name} {side}: {log}");
      assert_eq!(warning_count(log), 0, "{name} {side}: {log}");
    }
    assert_eq!(
      on, off,
      "{name}: native and raw must give byte-identical XML"
    );
  }
}

/// A paper's own cleveref.sty beside it, the host's with `{part}` made `{mysec}` in `\cref@resetby` (cleveref.sty:741,
/// :743) and its version label kept, runs the raw macros: the native path is not installed and `item`, reset by `mysec`,
/// has pdflatex's prefix 2. A copy that changes only the label keeps the release's macros, so the native path answers
/// (`cross-references/cleveref_prefix_edited_copy`).
#[test]
fn edited_copy_runs_the_raw_macros() {
  let Some(path) = latexml_core::util::pathname::kpsewhich(&["cleveref.sty"]) else {
    latexml::util::test::skip(
      "edited_copy_runs_the_raw_macros",
      "no cleveref.sty in the host tree",
    );
    return;
  };
  let release = std::fs::read_to_string(&path).expect("read the host's cleveref.sty");
  let (find_list, find_def) = (r"\cref@isinresetlist{#1}{part}%", r"\def#2{part}%");
  if !tree_has_the_ported_release() || !release.contains(find_list) || !release.contains(find_def) {
    latexml::util::test::skip(
      "edited_copy_runs_the_raw_macros",
      "the host tree's cleveref.sty is not the release the native path mirrors",
    );
    return;
  }
  let edited = release
    .replace(find_list, r"\cref@isinresetlist{#1}{mysec}%")
    .replace(find_def, r"\def#2{mysec}%");
  let relabelled = release.replace(
    r"\def\packageversion{0.21.4}",
    r"\def\packageversion{0.21.5}",
  );
  assert_ne!(relabelled, release, "the version label to change");
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/cross-references/cleveref_prefix_edited_copy.tex"
  );
  for (copy, sty, installed, prefixes, version) in [
    (
      "edited",
      &edited,
      None,
      r"<p>Edited: [2|2|macro:-&gt;2,\@nil |T] [1|1|macro:-&gt;1,\@nil |T]</p>",
      "<p>Version: [2018/03/27 v0.21.4 Intelligent cross-referencing]</p>",
    ),
    (
      "relabelled",
      &relabelled,
      Some((5, 0)),
      r"<p>Edited: [||macro:-&gt;\@nil |F] [1|1|macro:-&gt;1,\@nil |T]</p>",
      "<p>Version: [2018/03/27 v0.21.5 Intelligent cross-referencing]</p>",
    ),
  ] {
    let (log, xml, answered) = latexml::util::test::convert_files_with_setup_then(
      tex,
      &[("cleveref.sty", sty.as_str())],
      Some(PRELOAD),
      || set_native_override(Some(true)),
      |_| native_counts(),
    );
    assert_eq!(error_count(&log), 0, "{copy}: {log}");
    assert_eq!(warning_count(&log), 0, "{copy}: {log}");
    assert_eq!(answered, installed, "{copy}: the native path's answers");
    for para in [prefixes, version] {
      assert!(xml.contains(para), "{copy}: {para} in {xml}");
    }
  }
}
