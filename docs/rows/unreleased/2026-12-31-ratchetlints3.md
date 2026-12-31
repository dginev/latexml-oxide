## Rows

## Notes

- Three shrink-only ratchets run in `tools/lint.sh` (step 1c'', self-tests 1i): `lint_thread_locals.py`,
  `lint_class_tokens.sh`, `lint_prop_unwrap.py`; each header gives its rule and its blind spots.
- Their baselines (`tools/lint_*_baseline.txt`) are the worklists. On a failure delete the STALE line and fix or tag
  the NEW one; `--bless` only seeds a baseline or serves a merge read by hand.
- TLTAGS: 378 per-thread cells untagged in `tools/lint_thread_locals_baseline.txt` (343 `thread_local!`, 35
  `thread_static!`/`thread_root!`); `--list` shows the 115 a reset-path function names.
- PREDICTEDCLOSEDRESET: `PREDICTED_CLOSED` (`definition/conditional.rs:291`) keeps a token from
  `note_predicted_closed` to the next if-frame; no reset between conversions names it.
- INTARRAYSDEAD: `INTARRAYS` and its helpers (`latexml_package/src/package/expl3_lua.rs:12`) are dead code: every
  definition that used them is commented out.
- DEMOTEFATALSUNSET: `set_demote_fatals` (`latexml_core/src/common/error.rs:145`) has no caller in any crate's `src`,
  `bin` or tests, so `DEMOTE_FATALS` is always false.
- PROPDIGESTEDPANIC: `prop_digested!` panics on a string property (`binding/def/macros.rs:297`); `lint_prop_unwrap.py`
  does not see it.
- GETARGUNWRAP: 13 `.get_arg(N).unwrap()` / `.expect(` sites; a fourth ratchet beside `tools/lint_prop_unwrap.py`
  would list them.
- CLASSTOKENTYPE: 56 hand-built class tokens in `tools/lint_class_tokens_baseline.txt` (62 lines, 6 false positives);
  `class_token` strips non-alphanumerics, so moving a site to it is not mechanical.
- The literal-string sizer (`binding/def/traits.rs:214`) measures its text as a box of the default font; Perl sizes
  the string with the whatsit's font (`Whatsit.pm:261-264`).
- `lint_class_tokens.sh` does not see: a helper whose name ends in an exempt word (`do_replace("ltx_x_", v)`), and an
  XSLT text node split from its `xsl:value-of` by a line break, or followed by `xsl:copy-of` / `xsl:apply-templates`.

## Closes

- RATCHETLINTS3 — the three lints, their baselines and self-tests; `whatsit.rs` and `binding/def/traits.rs` read the
  `font` property without `unwrap` (guards `whatsit::tests::sizing_a_whatsit_without_a_font_property_uses_the_current_font`,
  `a_literal_string_sizer_without_a_font_property_does_not_panic`).
