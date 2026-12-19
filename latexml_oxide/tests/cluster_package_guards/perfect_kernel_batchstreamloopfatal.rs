//! STREAMLOOPFATAL (DG 2026-12-18): streamed, a loop-limit Fatal drops the unfinished levels, keeps the fragments
//! already absorbed and finishes them as any document (pass 2, math parsing, finalize); the cheap partial is the memory
//! budget's and the deadline's only (core_interface.rs `stream_pass1`, `takes_the_cheap_partial`; OD #1326).

/// One row per stop: the pushback limit and the token limit after a fragment was absorbed (budget 1: each top-level
/// body a fragment), and the pushback limit in the only step (no yield: the whole body is the unfinished level, as on
/// 2611.40339, whose CLI run streams under `--max-memory=8192`). Each keeps exactly what was absorbed before the step
/// that looped, finished: no `_` bookkeeping attribute, both formulas parsed, nothing read after the loop (the no-yield
/// row keeps nothing, as the eager run of the same loop, OD #251). The second formula's first reading is rejected, so
/// the finishing phases read tokens: with the token limit's budget still spent, they tripped it again and the token
/// row wrote nothing (`take_the_latch_of_a_kept_document`).
#[test]
fn a_streamed_loop_fatal_finishes_what_was_absorbed() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/streaming/loop_fatal_streamed_finishes_what_was_absorbed.tex"
  );
  let rows = [
    (
      "pushback limit",
      "[pushbacklimit=200000]latexml.sty",
      1,
      "Fatal:Timeout:PushbackLimit Pushback limit of 200000 exceeded, infinite loop?",
      "(Timeout/PushbackLimit)",
      &["Before the loop, "][..],
      &[("a+b=c", true), ("a+(b+", true)][..],
    ),
    (
      "token limit",
      "[tokenlimit=3000000]latexml.sty",
      1,
      "Fatal:Timeout:TokenLimit Token limit of 3000000 exceeded, infinite loop?",
      "(Timeout/TokenLimit)",
      &["Before the loop, "][..],
      &[("a+b=c", true), ("a+(b+", true)][..],
    ),
    (
      "no yield",
      "[pushbacklimit=200000]latexml.sty",
      1_000_000,
      "Fatal:Timeout:PushbackLimit Pushback limit of 200000 exceeded, infinite loop?",
      "(Timeout/PushbackLimit)",
      &[][..],
      &[][..],
    ),
  ];
  for (name, preload, budget, fatal, which, paragraphs, formulas) in rows {
    let (log, xml, _, code) =
      latexml::util::test::convert_files_with_status_streamed(tex, &[], Some(preload), budget);
    let diagnostics: Vec<&str> = log
      .lines()
      .filter(|l| l.starts_with("Fatal:") || l.starts_with("Error:") || l.starts_with("Warning:"))
      .collect();
    // (a document nothing was absorbed into is the declaration alone, as the eager run writes it)
    let xml = if xml == "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n" {
      format!("{xml}<document/>")
    } else {
      xml
    };
    let doc = roxmltree::Document::parse(&xml).expect("well-formed");
    let texts: Vec<&str> = doc
      .descendants()
      .filter(|n| n.has_tag_name("p"))
      .filter_map(|n| n.text())
      .collect();
    let internal: Vec<String> = doc
      .descendants()
      .flat_map(|n| n.attributes())
      .filter(|a| a.name().starts_with('_'))
      .map(|a| a.name().to_string())
      .collect();
    // (each formula's tex and whether the parser read it into an application)
    let maths: Vec<(&str, bool)> = doc
      .descendants()
      .filter(|n| n.has_tag_name("Math"))
      .map(|m| {
        (
          m.attribute("tex").unwrap_or(""),
          m.descendants().any(|n| n.has_tag_name("XMApp")),
        )
      })
      .collect();
    assert_eq!(
      (
        diagnostics,
        code,
        texts.as_slice(),
        internal,
        maths.as_slice(),
        xml.contains("After the loop")
      ),
      (
        vec![
          fatal,
          &format!(
            "Warning:recovery:digest_internal digest_internal: resource failure {which} — not recovering"
          ),
          &format!(
            "Warning:internal:core_interface convert_streaming: digestion stopped by a resource fatal {which} — keeping the document built so far"
          ),
        ],
        3,
        paragraphs,
        Vec::<String>::new(),
        formulas,
        false
      ),
      "{name}\n{xml}"
    );
  }
}

/// A Fatal whose document is kept and finished takes the math parser's resource latch (`take_the_latch_of_a_kept_document`,
/// review P1): the cycle guard's `Timeout:Recursion` keeps nothing of its step, but the section absorbed before it is
/// finished, its formulas parsed (left latched, the parser took the Fatal for its own at the second formula's rejected
/// reading and the run wrote no document).
#[test]
fn a_streamed_recursion_fatal_finishes_a_rejected_formula() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/streaming/recursion_fatal_streamed_finishes_a_rejected_formula.tex"
  );
  let (log, xml, _, code) =
    latexml::util::test::convert_files_with_status_streamed(tex, &[], None, 1);
  let diagnostics: Vec<&str> = log
    .lines()
    .filter(|l| l.starts_with("Fatal:") || l.starts_with("Error:") || l.starts_with("Warning:"))
    .collect();
  let doc = roxmltree::Document::parse(&xml).unwrap_or_else(|e| panic!("{e}: {xml:?}"));
  let sections: Vec<Option<&str>> = doc
    .descendants()
    .filter(|n| n.has_tag_name("section"))
    .map(|n| n.attribute(("http://www.w3.org/XML/1998/namespace", "id")))
    .collect();
  let paragraphs: Vec<&str> = doc
    .descendants()
    .filter(|n| n.has_tag_name("p"))
    .filter_map(|n| n.text())
    .collect();
  // (each formula's tex and whether the parser read it into an application)
  let maths: Vec<(&str, bool)> = doc
    .descendants()
    .filter(|n| n.has_tag_name("Math"))
    .map(|m| {
      (
        m.attribute("tex").unwrap_or(""),
        m.descendants().any(|n| n.has_tag_name("XMApp")),
      )
    })
    .collect();
  assert_eq!(
    (
      diagnostics,
      code,
      sections,
      paragraphs,
      maths,
      xml.contains("After the loop")
    ),
    (
      vec![
        "Fatal:Timeout:Recursion Infinite expansion loop: a window of 2 token(s) repeated 100+ times"
      ],
      3,
      vec![Some("S1")],
      vec!["Before the loop, "],
      vec![("a+b=c", true), ("a+(b^{1}+(c+", true)],
      false
    ),
    "{xml}"
  );
}
