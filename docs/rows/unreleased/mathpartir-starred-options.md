## Rows

- v0.8.1:
  - MPRSTUB — (replaces the row's text; the starred key-value label and `\mpr@inferrule` are fixed here) the
    mathpartir stub's residuals: a `[…]` right after a row break `\\` is dropped with no Warning where mathpartir
    prints it (`\inferrule{a}{c \\[0,1] d}` → pdflatex "c [0, 1]d"; `mathpartir_sty.rs` `dim_close`; RED
    `package-bindings/mathpartir_row_break_spacing_red`); an empty premise or conclusion draws a fraction where
    mathpartir draws no rule (mathpartir.sty:296-301; suspected, 1909.03523); `\\\\` as two `\quad`s (mathpartir: a
    forced new line, :193-196); the parser cannot read `X \quad \sim Y` (math parked), nor premises joined by
    `\quad`: 2011.10618's rules, raw `\mpr@inferrule…` text before this fix, now draw as fractions and leave 28 more
    formulas unparsed; 2

## Notes

- MPRUSERKEY: a document's own `\define@key{mpr}{k}` key is dropped silently under `\inferrule*` (pdflatex runs it); none outside mathpartir.sty copies in the A/B population.
- MPRNOVAL: `\inferrule*[right]` raises no Error (keyval errs: no value).
- MPRKVSPLIT: `right=a=b` prints `a=b` (keyval keeps `a`).
- MPRSTYLEDEF: `style=` prints a stray "def" in pdflatex (mathpartir.sty:348); we print nothing.
- MPRTIRSTYLE: the stub's `\RightTirName`/`\LeftTirName` hard-code `\textsc` and ignore a redefined `\TirNameStyle` (seen in 2411.02716).
- KVLONESPACE: a one-space keyval value is not trimmed (`tokens.rs:851`, Perl Tokens.pm:151), where keyval.sty trims it; a KNOWN_PERL_ERRORS candidate.
- MPRMISC: `\inferrule*` in text mode raises no PackageError; `vdots=` is dropped; `before=` is not run.
