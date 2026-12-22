//! XMREFWALK: an `XMRef` the math parser's id snapshot misses is found through the document's id index
//! (`latexml_core::document::id_index`), not by a walk of the whole document per reference.
use latexml::util::test::{
  convert_files_with_status_streamed, convert_on_one_thread, convert_with, convert_with_then,
};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";
const ROWS: &str = include_str!(
  "../../../tools/perfect_kernel/repros/math-parse/list_subscript_refs_walk_no_document.tex"
);

/// The bound is on the walks, not on time: 31 rows took 248 (2106.10165: 854, 91 % of its math parsing). A debug
/// build also compares each answer of the index with the walk's (`resolve_xmref`).
#[test]
fn aligned_rows_take_no_walk_of_the_document() {
  let (log, xml, walks) = convert_with_then(ROWS, Some(PRELOAD), |_| {
    latexml_math_parser::document_walks()
  });
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(walks, 0, "whole-document walks for 31 rows");
  let read = r#"(sum _ (list@(j, k)))@(A _ (j * k) * d * M)""#;
  let rows: Vec<&str> = xml
    .split(r#" text=""#)
    .filter(|text| text.starts_with("M _ ") || text.starts_with("N ="))
    .filter_map(|text| {
      text
        .split_once(" = ")
        .map(|(_, rhs)| &rhs[..read.len().min(rhs.len())])
    })
    .collect();
  assert_eq!(rows, vec![read; 31], "{xml}");
}

/// The index is one parse's: a streamed document's fragments each have their own, and a second document on the thread
/// is read as it is alone. A guard against a later change: it passes without the index too.
#[test]
fn each_parse_reads_its_own_index() {
  let (_, alone) = convert_with(ROWS, Some(PRELOAD));
  let (log, streamed, ..) = convert_files_with_status_streamed(ROWS, &[], Some(PRELOAD), 1);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(streamed, alone, "streamed, one fragment a body");
  let dir = tempfile::tempdir().expect("a directory");
  let source = dir.path().join("rows.tex");
  std::fs::write(&source, ROWS).expect("the source");
  let source = source.to_string_lossy().into_owned();
  let runs = convert_on_one_thread(vec![source.clone(), source], Some(PRELOAD));
  assert_eq!(runs[1].1, runs[0].1, "the second document on the thread");
}
