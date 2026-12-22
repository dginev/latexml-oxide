## Closes

- NESTPARSE (1805.03107: rc 134 after 24,560 parses, now 1,130 in 3 s; 2505.20009: rc 137, now 7 s): a formula in a
  formula's text box is parsed once, and again only while another reading could change it (OXIDIZED_DESIGN_DIVERGENCES
  #1198); a memory stop during math parsing is a Fatal with the document, at 80 % of the ceiling, read at every formula,
  in the CLI and in `cortex_worker`, and asks for no rerun under `--streaming` (#1326). Guards
  `perfect_kernel_batchnestparse`, `core_interface::math_stop::tests`,
  `stomach::memory_cap_tests::math_parsing_has_four_fifths_of_a_known_ceiling`. LXOOM keeps its other half, the build of
  1111.1264.

## Rows

v0.8.1:

  - TIMEBUDGET — [reliability] past `--timeout` the watchdog ends the process with its Fatal and no document (OD #1326):
    142 of 180 papers that end so had their document built. Stop math parsing, then image conversion, in time to write it; 3

v0.8.2:

  - RESTARTMUTE — [streaming] LOW: when the CLI refuses the rerun after a memory stop (the released memory is still above
    the fuse), its `Error:streaming:restart` is never printed: the Fatal before it mutes later Errors
    (`resource_fatal_latched`, error.rs `errors_ignored_after_fatal`); 1
  - KLUDGEGROW — [math] LOW: each reading of a failed `)+)(` before an array adds an invisible times to it
    (`$\sqrt{\hbox{on $)+)(\begin{array}{c}c\end{array}$}}$`, one more in each enclosing formula, up to three); Perl leaves
    it as it stands; repro `math-parse/nested_formulas_are_read_once` row H; 1
  - NESTUNPARSED — [math] LOW: a nested formula that failed to parse is flagged `ltx_math_unparsed` only when no enclosing
    parse copied it (`failed_xmath_ids` knows it by node); Perl flags it wherever it stands (MathParser.pm:300-303); repro
    `math-parse/nested_formulas_are_read_once` row C; 1
  - MATHRERUN — [math] LOW: a memory stop in math parsing keeps the document with formulas unparsed, although a rerun
    under `--streaming` can sometimes read them all (12 sections of a 1,500-term sum at `--max-memory=1600`); 1
  - WATERMARKFATAL — [streaming] LOW: a build stopped at the restart watermark prints `Fatal:Timeout:StreamingRestart`
    where `stomach.rs` documents an Info; 1
  - TWOFATALS — [streaming] LOW: a streamed run whose digestion and then its build both reach the memory limit logs the
    Fatal twice; 1
