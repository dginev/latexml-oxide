## Rows

- v0.8.1:
  - ENDXREDEF-COPY — a raw `\endX` that reaches its float closer through a copy (`\let\my@endfloat\end@float`,
    `\def\endtable{\par Note words.\my@endfloat}`) keeps the built-in end, so "Note words." is lost with 0 messages
    (pdflatex prints it): the closers are matched by name (sect01.rs `raw_float_end`, `FLOAT_CLOSERS`), which also
    raised the token-spelling pin 8 → 9. Fix: match the body's tokens by meaning (`x_equals` against the kernel
    closers), `\let` each match to the built-in end, drop the pin raise and the `state.rs` `pub`. No witness; probe
    `scratch_revENDXREDEF/q9_copy.tex`; 1
  - ENDXREDEF-ENDSTEPS — the built-in end the closer is let to bundles TeX's three end steps (close the float box, run
    the end hook, `\endgroup`): code after the closer runs outside the environment's group
    (`\def\endtable{\end@float\def\foo{LEAK}}` gives "LEAK", pdflatex "ORIG"), and an `env/table/end` hook prints after
    the notes where pdflatex prints it before. No census family does either. Probes `scratch_revENDXREDEF/q1_leak.tex`,
    `q8_hook.tex`; 1
- v0.8.2:
  - ENDXREDEF-BOTHSIDES — a style that redefines both `\X` (`\def\table{\@float{table}}`, `\renewenvironment`) and
    `\endX` still loses its `\endX` work, as in Perl; the census finds 2,947 of 15k papers redefining both sides, mostly
    in bound classes, so a fix needs its own A/B; 2

## Notes

- ENDXREDEF-SVMONO: on a probe, raw svmono `\subfigures` numbering now matches pdflatex ("Figure 0c"; base "2c");
  none of the 8 svmono papers in the A/B changed.
- ENDXREDEF-RED: the RED repro keeps its `_red` name at status GREEN, as the old row cited it.

## Closes

- ENDXREDEF
