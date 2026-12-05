## Rows

- v0.8.2:
  - FONTENCUSEFONT — fontenc should apply `\usefont{\encodingdefault}{\familydefault}{\seriesdefault}{\shapedefault}`
    as fontenc.sty:116 does: a pending family, series, shape or size before `\usepackage[T1]{fontenc}` stays pending
    in ours where TeX resets it (or applies the size). Evidence probes `scratch_revFONTENCPICK_r3/tex/q09`, `f08`,
    `f15`, `f17`, `scratch_revFONTENCPICK_r4/tex/r01`, `r04`, `r05`, `r08`, `r09` (a pending `\fontsize{12}{14}`:
    `\font@name` is the 12pt name while `\the\font` stays 10pt); once it lands, `pickup_font`'s `define` split can go; 2
  - FONTENCTFM — the `\T1/…` names load cmr10/cmbx10 where pdflatex loads ecrm1000/ecbx1000 (and ecrm1200 → cmr10):
    `\usepackage[T1]{fontenc}` then `\fontname\font`; 1

## Notes

- FONTENC12PT: under `[12pt]` the body font and size after fontenc (probe `scratch_revFONTENCPICK/q04_12pt.tex`).
- PICKUPSTANDINS: two other `pickup_font` stand-ins to audit against `\pickup@font`: `amsmath_sty.rs:2952`,
  `latex_constructs_rust_only.rs:1260`. KNOWN_PERL_ERRORS #477 could name fontenc.sty.ltxml's missing pickup too.
