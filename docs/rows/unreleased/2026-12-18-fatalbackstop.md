## Closes

  - BINDINGCATCHFATAL (on pk/SIUNITXFATAL's rows fragment, not yet on main: a binding that discards the `Err` of an
    expansion or digestion let a resource Fatal's reading go on; the kernel backstop stops it at the raise, whatever
    the site: `error::record_last_fatal` stashes it, the next step that reads the input raises it; probed through
    color_sty.rs:535, sect11.rs:1243, siunitx's unit reader, listings' `let _ = digest(..)` and a Rhai `try`/`catch`;
    the other six sites share the raise and were not reached by a pdflatex-valid loop)
  - DEPOSITRUNAWAY (this fragment's row: a runaway limit in the title-page deposit run ended the document): the
    deposit, the class `\maketitle` replay, the refused class setter's replay, the `{titlepage}` class `\title` run and
    a storing class command's sealed run drop a runaway of their own, caught or not, as the title-page check does
    (`sect05.rs` `TitleRunStart`, user ruling 2026-12-18); guard
    `perfect_kernel_batchfatalbackstop::a_title_page_runs_runaway_is_its_own`

## Rows

v0.8.2:

  - RUNFATALLATCH — [kernel] pre-existing (the earlier `errors > 0 → discard` path did the same): a resource Fatal
    that is not a runaway limit (the deadline, the memory budget), caught inside a title-page run (`sect05.rs`
    `TitleRunStart`) that then returns `Ok`, is dropped with the run's diagnostics, but `restore_diagnostic_gates` (error.rs:537-560)
    leaves `RESOURCE_FATAL_SEEN` set, so every later Error is muted until the budget fires again at the next check
    (review REV_FATALBACKSTOP_r1 Q1, by reading; no pdflatex-valid probe). Fix shape: restore the latch with the hold's
    discard, or keep such a Fatal; synthetic; 1
