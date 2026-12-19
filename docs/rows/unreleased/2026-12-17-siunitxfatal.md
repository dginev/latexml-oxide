## Rows

v0.8.1:

  - BINDINGCATCHFATAL — [kernel] a binding that discards the `Err` of an expansion or digestion lets a resource Fatal's
    reading go on, with the later Errors muted and no "not recovering" (OD #251's one helper never sees it); siunitx's
    three readers propagate it (SIUNITXFATAL), 8 swallowing sites remain (color_sty.rs:535, :572; nomencl_sty.rs:162;
    bibunits_sty.rs:95; fonts_defs.rs:123; sect11.rs:1243; latex_constructs/mod.rs:5669; keyvals.rs:965), found by a
    single-line grep for an expansion or digestion call whose result ends in `.ok()`/`.unwrap_or*` on the same line,
    each read; chains over several lines uncounted; the kernel backstop (Perl Common/Error.pm:315 yanks the input at
    the raise, eval or not: stash a resource Fatal at `record_last_fatal` for `check_timeout` to re-raise) is ruled
    (DG 2026-12-18) and in progress as FATALBACKSTOP; 3

## Notes

- SIXEXPANDPARTIAL: siunitx's number readers expand partially where Perl's siunitx.sty.ltxml:406, :420 `Expand` in
  full (only the unit reader, :1132, is partial). Unprobed; no witness.
