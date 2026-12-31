## Rows

v0.8.2:

  - TLTAGS — [diagnostics] tag the `thread_local!` cells `// tl: …` and shrink
    `tools/lint_thread_locals_baseline.txt` (343 entries; `python3 -I tools/lint_thread_locals.py --list` names the
    108 a reset-path function already names); comment-only, after rc3's cut-off; 2
  - PREDICTEDCLOSEDRESET — [engine] `PREDICTED_CLOSED` (`definition/conditional.rs:291`) holds a token from
    `note_predicted_closed` until the next if-frame and is not reset between conversions: one line in
    `reset_conversion_state`, with the argument for it; 1
  - INTARRAYSDEAD — [cleanup] `INTARRAYS` and its helpers (`latexml_package/src/package/expl3_lua.rs:12`) are dead
    code: every definition that used them is commented out; 1
  - DEMOTEFATALSUNSET — [cleanup] `set_demote_fatals` (`latexml_core/src/common/error.rs:145`) has no caller in any
    crate's `src`, `bin` or tests, so `DEMOTE_FATALS` is always false; 1
  - PROPDIGESTEDPANIC — [engine] `prop_digested!` panics on a string property (`binding/def/macros.rs:297`): a binding
    that stores a string under a key a constructor reads as digested ends the conversion; 1
  - GETARGUNWRAP — [diagnostics] 13 `.get_arg(N).unwrap()`/`.expect(` sites: a fourth ratchet baseline beside
    `tools/lint_prop_unwrap.py`; 1
  - CLASSTOKENTYPE — [engine] a typed class token for `Document::add_class` (the advisor's study), which would
    retire `tools/lint_class_tokens.sh`'s 54 hand-built entries; 2

## Notes

- Three shrink-only ratchets run in `tools/lint.sh` (step 1c''), each with a self-test (1i) and `LINT_ROOT`:
  `tools/lint_thread_locals.py` (tags `// tl: conversion(<reset_fn>)`, `process`, `guard`, `test` on the line above a
  cell's `static`), `tools/lint_class_tokens.sh`, `tools/lint_prop_unwrap.py`.
- Baselines: `tools/lint_thread_locals_baseline.txt`, `tools/lint_class_tokens_baseline.txt`,
  `tools/lint_prop_unwrap_baseline.txt`; after a rebase `python3 -I tools/lint_thread_locals.py --bless`,
  `tools/lint_class_tokens.sh --bless` (reasons kept), `python3 -I tools/lint_prop_unwrap.py --bless`.

## Closes

- RATCHETLINTS3 — the three lints, their baselines and self-tests; `whatsit.rs` and `binding/def/traits.rs` read the
  `font` property without `unwrap` (guards `whatsit::tests::sizing_a_whatsit_without_a_font_property_uses_the_current_font`,
  `a_literal_string_sizer_without_a_font_property_uses_the_current_font`).
