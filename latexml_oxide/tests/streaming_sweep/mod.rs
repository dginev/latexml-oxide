//! Shared driver for the forced-streaming corpus sweep
//! (`114_streaming_*.rs` — one test BINARY per fixture suite, deliberately).
//!
//! One process cannot sweep every suite: each conversion leaves ~24 MB of
//! unreclaimable libxml2 parser-dictionary residue (see
//! `reset_thread_engine`'s docs — the engine itself IS freed), so ~500
//! conversions accrete ~12 GB of dead RSS and the process-wide fuse then
//! fails whichever conversions are in flight with phantom
//! `Timeout/MemoryBudget` fatals (the cargo-test-rss-fuse gotcha, at sweep
//! scale). Splitting per suite keeps each process a few GB under the cap.
#![allow(dead_code)]

use latexml::{
  converter::Converter,
  util::test::{check_table, fixtures},
};
use latexml_core::common::{Config, OutputFormat};

/// A suite's binding dispatcher. A plain `fn` pointer, not an `Rc`, because it
/// crosses into the conversion thread — the `Rc` is built on the far side.
pub type DispatchFn = fn(&str) -> Option<latexml_core::common::error::Result<()>>;

/// One conversion in a fresh thread. Returns (xml, its `Error:` + `Fatal:` count).
pub fn convert(source: &str, streaming: Option<usize>) -> (String, usize) {
  convert_with(source, streaming, latexml_contrib::dispatch)
}

/// `convert`, with the suite's own binding dispatcher. A fixture whose
/// bindings are a TEST helper rather than a contrib entry (grouping's
/// `scopemacro.latexml`) degrades under the plain contrib dispatcher, and a
/// degraded fixture proves nothing about streaming.
pub fn convert_with(
  source: &str,
  streaming: Option<usize>,
  dispatch: DispatchFn,
) -> (String, usize) {
  convert_preloaded(source, streaming, dispatch, None)
}

/// [`convert_with`], with `preload` (the CLI's `--preload`): ar5iv.sty, under which a document's own raw class is
/// loaded (without it the class falls back to OmniBus, its title page and stores unread).
pub fn convert_preloaded(
  source: &str,
  streaming: Option<usize>,
  dispatch: DispatchFn,
  preload: Option<Vec<String>>,
) -> (String, usize) {
  let source = source.to_string();
  std::thread::Builder::new()
    .stack_size(64 * 1024 * 1024)
    .spawn(move || {
      latexml::util::test::init_test_rss_cap();
      let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
      let cfg = Config {
        format: OutputFormat::XML,
        streaming,
        // The contrib dispatcher the binaries install (see cluster/mod.rs):
        // without it, contrib-provided bindings resolve to nothing here while
        // working in production, and a fixture needing one degrades — in
        // MODE-DEPENDENT shapes, which reads as a phantom streaming
        // divergence (witness omnibus_natbib_bbl_sideload: 101 errors, an
        // empty eager doc, a partial streamed one).
        extra_bindings_dispatch: Some(std::rc::Rc::new(dispatch)),
        preload,
        ..Config::default()
      };
      let mut c = Converter::from_config(cfg);
      c.initialize_session().expect("initialize");
      let r = c.convert(source.clone());
      // Errors and Fatals both: a swept fixture must convert cleanly.
      let outcome = (
        r.result.unwrap_or_default(),
        latexml::util::test::error_count(&r.log) + r.log.matches("Fatal:").count(),
      );
      // Free this thread's engine before it exits: per-thread statics
      // run no destructors, so WITHOUT this every conversion leaks its engine
      // (~110 MB) and a few hundred sweep conversions trip the process-wide
      // RSS fuse — surfacing as phantom `Timeout/MemoryBudget` fatals in
      // whichever conversions are in flight (the cargo-test-rss-fuse gotcha).
      latexml_core::reset_thread_engine();
      outcome
    })
    .expect("spawn conversion thread")
    .join()
    .expect("conversion thread panicked")
}

pub fn sweep_dir(dir: &str) { sweep_dir_with(dir, latexml_contrib::dispatch) }

pub fn sweep_dir_with(dir: &str, dispatch: DispatchFn) { sweep_dir_shard_with(dir, 0, 1, dispatch) }

/// As [`sweep_dir`], but sweeps only the fixtures at `index % nshards == shard`
/// (in sorted order). Splitting an over-large suite across several test BINARIES
/// keeps each process's cumulative libxml2 residue well under the RSS fuse (see the
/// module docs). `cluster_regressions` (174 fixtures ≈ 8.3 GB residue) needs this and
/// is swept in two shards; the smaller suites call [`sweep_dir`] (shard 0 of 1 = all).
pub fn sweep_dir_shard(dir: &str, shard: usize, nshards: usize) {
  sweep_dir_shard_with(dir, shard, nshards, latexml_contrib::dispatch)
}

/// Fixtures that should be excluded from the generic streaming sweep.
///
/// These fall into two categories:
/// 1. Intentional error fixtures designed to verify compiler error handling,
///    diagnostic recovery, or `makeError` markers in dedicated unit tests
///    (e.g., `INTENTIONALLY_FAILING` or `convert_expecting_errors`). Running
///    them here spams stderr with expected errors and tests nothing about
///    streaming equivalence.
/// 2. Fixtures requiring non-default CLI flags or custom preloads (such as
///    `--includestyles` or `ar5iv.sty`) not provided by the generic streaming
///    sweep runner, causing intentional undefined macros/classes if run plain.
const EXCLUDED_FIXTURES: &[&str] = &[
  // tests/structure: intentional error fixture for makeError (<ltx:ERROR class='undefined'>)
  "undefined_env.tex",
  // tests/digestion: deliberate malformed read content in exists.data (unbalanced brace)
  "io.tex",
  // tests/expansion: deliberate self-recursion error (\def\cs{\protect\cs})
  "protect_self_ref.tex",
  // tests/cluster_regressions: intentional EOF truncation error while scanning \url
  "url_eof_no_panic.tex",
  // tests/cluster_regressions: intentional unknown mathversion error
  "mathversion_unknown_version_errors.tex",
  // tests/cluster_regressions: needs ar5iv.sty's localrawclasses to raw-load subdirdispatch/localjournal.cls
  "subdir_cls_rawloaded.tex",
  // tests/cluster_regressions: requires --includestyles / ar5iv.sty preload for subdirdispatch
  "subdir_sty_not_shadowed.tex",
  // tests/cluster_regressions: intentional runaway `comment` environment (no whole-line
  // \end{comment}), asserted by 06_cluster_bibliography's comment_midline_end_runs_to_eof_like_pdflatex
  "comment_midline_end.tex",
  // tests/cluster_regressions: raw-class frontmatter stores, converted by their guards under
  // `[rawstyles,rawclasses]latexml.sty`; plain, the class falls back to OmniBus (\recdate,
  // \pubinfo undefined)
  "jpsj2_stores_frontmatter.tex",
  "ptptex_inst_store_frontmatter.tex",
  // tests/cluster_regressions: biblatex's own errors on purpose, pinned by 06_cluster_bibliography's
  // biblatex_category_declaration_errors and biblatex_repeated_filter_keys_and
  // tests/cluster_regressions: a biber `.bbl` and a `{thebibliography}` keep TeX's errors on purpose (only a `.bib`
  // field is lenient, OD 1335), counted by 06_cluster_bibliography's bib_field_* guards and
  // displays_in_a_biber_bbl_leave_the_entry_whole
  "bib_field_data_biber_bbl.tex",
  "bib_field_displays_biber_bbl.tex",
  "bib_field_data_in_thebibliography.tex",
  "biblatex_category_errors.tex",
  "biblatex_filter_repeated_keys.tex",
  // tests/cluster_regressions: `\PackageError`s in `.bbl` titles on purpose, counted by 06_cluster_bibliography's
  // biblatex_hidden_list_holds_only_unprinted_entries and biblatex_category_list_builds_only_selected_entries
  "biblatex_filtered_entries_digested_once.tex",
  "biblatex_filtered_out_entries_errors.tex",
  "biblatex_category_list_digests_selected.tex",
];

/// Fixtures whose streamed output differs from the eager one by a documented divergence — the one exception besides
/// OXIDIZED_DESIGN_DIVERGENCES #456 (`114_streaming_structure`) to the `--streaming` byte-identity, keyed by the
/// fixture's directory and name: each is converted both ways, both conversions error-free, and the outputs are compared
/// with the divergent elements stripped; a test of its own asserts the divergence. `verb_in_index.tex`: an `\index`
/// entry of an index never printed is typeset in a streamed conversion only, whose fragment yield digests the pending
/// entries as Perl does (OXIDIZED_DESIGN_DIVERGENCES #738; asserted by
/// `114_streaming_cluster_regressions::streaming_yield_typesets_pending_index_entries`): its outputs are compared
/// without their `<indexmark>`s. `biblatex_category_filter_timing.tex`: a list filtered by a category is decided once
/// the document is digested, which a streamed conversion does at a fragment's yield — before a later `\addtocategory` (OXIDIZED_DESIGN
/// _DIVERGENCES #762; asserted by `114_streaming_cluster_regressions::streaming_builds_a_category_list_when_absorbed`):
/// its outputs are compared without their `<bibliography>`s. `biblatex_category_lists_in_newrefsection.tex` is the same
/// divergence: its `\addtocategory` follows the first refsection's category lists.
pub const STREAMING_DIVERGENT_FIXTURES: &[(&str, &str)] = &[
  ("cluster_regressions/verb_in_index.tex", "indexmark"),
  (
    "cluster_regressions/biblatex_category_filter_timing.tex",
    "bibliography",
  ),
  (
    "cluster_regressions/biblatex_category_lists_in_newrefsection.tex",
    "bibliography",
  ),
];

/// `xml` without its `<element …>…</element>` (and `<element …/>`) occurrences, and without the blank lines the
/// pretty-printed ones leave.
fn strip_element(xml: &str, element: &str) -> String {
  let open = format!("<{element}");
  let close = format!("</{element}>");
  let mut out = String::with_capacity(xml.len());
  let mut rest = xml;
  while let Some(start) = rest.find(&open) {
    out.push_str(&rest[..start]);
    let tail = &rest[start..];
    let head_end = tail.find('>').map_or(tail.len(), |i| i + 1);
    let end = if tail[..head_end].ends_with("/>") {
      head_end
    } else {
      tail.find(&close).map_or(tail.len(), |i| i + close.len())
    };
    rest = &tail[end..];
  }
  out.push_str(rest);
  out
    .lines()
    .filter(|line| !line.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n")
}

pub fn sweep_dir_shard_with(dir: &str, shard: usize, nshards: usize, dispatch: DispatchFn) {
  let mut fixtures: Vec<_> = std::fs::read_dir(dir)
    .unwrap_or_else(|e| panic!("cannot read {dir}: {e}"))
    .filter_map(|e| e.ok().map(|e| e.path()))
    .filter(|p| {
      p.extension().is_some_and(|x| x == "tex")
        && p
          .file_name()
          .and_then(|n| n.to_str())
          .is_none_or(|name| !EXCLUDED_FIXTURES.contains(&name))
    })
    .collect();
  fixtures.sort();
  assert!(
    !fixtures.is_empty(),
    "{dir}: no fixtures found — wrong path?"
  );
  let mut divergent: Vec<String> = Vec::new();
  for (i, path) in fixtures.into_iter().enumerate() {
    if i % nshards != shard {
      continue;
    }
    let src = path.to_string_lossy().into_owned();
    // The directory's `requires` table, as its `tex_tests!` binary reads it: a fixture the host tree cannot load is
    // skipped visibly.
    let name = path
      .file_stem()
      .map(|n| n.to_string_lossy().into_owned())
      .unwrap_or_default();
    if !check_table(dir, &name, fixtures::table(dir)) {
      continue;
    }
    let (eager_xml, eager_errs) = convert_with(&src, None, dispatch);
    let (streamed_xml, streamed_errs) = convert_with(&src, Some(3), dispatch);
    // A swept fixture converts cleanly: an error means it is degraded here (a missing dispatcher
    // or preload), and a degraded fixture proves nothing about streaming. Intentional-error
    // fixtures are excluded above, and asserted by their own tests.
    if eager_errs != 0 {
      divergent.push(format!(
        "{src}: {eager_errs} error(s) in the eager conversion (exclude it, or give the sweep its dispatcher/preload)"
      ));
      continue;
    }
    if eager_errs != streamed_errs {
      divergent.push(format!(
        "{src}: error count diverges (eager {eager_errs}, streamed {streamed_errs})"
      ));
      continue;
    }
    let key = path
      .iter()
      .rev()
      .take(2)
      .collect::<Vec<_>>()
      .into_iter()
      .rev()
      .map(|part| part.to_string_lossy())
      .collect::<Vec<_>>()
      .join("/");
    let (eager_xml, streamed_xml) = match STREAMING_DIVERGENT_FIXTURES
      .iter()
      .find(|(fixture, _)| *fixture == key)
    {
      Some((_, element)) => (
        strip_element(&eager_xml, element),
        strip_element(&streamed_xml, element),
      ),
      None => (eager_xml, streamed_xml),
    };
    if eager_xml != streamed_xml {
      let byte = eager_xml
        .bytes()
        .zip(streamed_xml.bytes())
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| eager_xml.len().min(streamed_xml.len()));
      let lo = byte.saturating_sub(120);
      divergent.push(format!(
        "{src}: output diverges at byte {byte}\n  eager   …{}…\n  streamed…{}…",
        eager_xml[lo..(byte + 120).min(eager_xml.len())].replace('\n', "\\n"),
        streamed_xml[lo..(byte + 120).min(streamed_xml.len())].replace('\n', "\\n"),
      ));
    }
  }
  assert!(
    divergent.is_empty(),
    "{dir}: {} fixture(s) diverge under streaming:\n{}",
    divergent.len(),
    divergent.join("\n")
  );
}
