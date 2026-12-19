## Closes

  - STREAMLOOPFATAL (R35KEEP root B): streamed, a loop-limit Fatal kept its unfinished levels and wrote the cheap
    partial (no pass 2, no finalize, `_` attributes; 2611.40339 under the CLI's `--max-memory=8192`); it now drops
    them and finishes the absorbed fragments; the cheap partial is the memory budget's and the deadline's (OD #1326);
    guard `perfect_kernel_batchstreamloopfatal::a_streamed_loop_fatal_finishes_what_was_absorbed`
  - STREAMLOOPFATAL r1 (review P1, P2, S1): a kept document left the math parser's resource latch set after a
    `Timeout:Recursion` (streamed: no document) and after a fragment's or the eager build's Fatal; one helper takes it
    in every arm that finishes (OD #1326); guards
    `perfect_kernel_batchstreamloopfatal::a_streamed_recursion_fatal_finishes_a_rejected_formula`,
    `core_interface::tests::a_kept_document_takes_the_math_parsers_latch`
  - STREAMLOOPFATAL r2 (review B1): a kept document's spent token limit tripped again in the finishing phases, and a
    streamed `Timeout:TokenLimit` before a formula the parser's first reading rejected wrote 0 bytes; the helper gives
    a spent token limit its budget afresh, the limit kept (OD #1326); guards
    `perfect_kernel_batchstreamloopfatal::a_streamed_loop_fatal_finishes_what_was_absorbed` (rejected formula added),
    `gullet::token_limit_tests::a_renewed_token_limit_reads_its_budget_again_and_ends_there`

## Rows

v0.8.2:

  - FINISHFATALDOC (from STREAMLOOPFATAL's final review) — [engine] a Fatal raised while a kept document's rewrites
    or math parsing run discards the whole document (0 bytes, streamed and eager), where the partial was already
    built: a loop that both the body and a `\lxDeclare[replace=…]` re-enter, streamed under the token limit, wrote
    1,830 bytes on main and writes 0 now; a rewrite's loop alone writes 0 on both; fix: keep what was built, or fall
    back to the partial output, when the finishing phases raise; same class: a constructor's after-build digestion,
    math-parse semantics that expand (`get_xmarg_id`); synthetic; 1
  - IFLIMITSPENT (from STREAMLOOPFATAL's final review) — [engine] the finishing phases refresh the conditional limit
    only when the Fatal's category is `IfLimit` (`core_interface.rs`), the token limit whenever it is spent: a Rhai
    binding that catches `Timeout:IfLimit` and raises its own Fatal leaves the conditional limit spent, and the first
    conditional of the finishing phases raises it again (`conditional.rs` `if_limit`); fix: test spent-ness
    (`if_limit() > 0 && if_count() >= if_limit()`); suspected by reading, not probed; 1
  - STREAMBUILDLOOP (from STREAMLOOPFATAL r2) — [probe] a loop raised during a fragment's or the eager build (not its
    digestion) has no probe; the build arms' latch take and token-budget renewal are verified by reading only
    (OD #1326); 1
