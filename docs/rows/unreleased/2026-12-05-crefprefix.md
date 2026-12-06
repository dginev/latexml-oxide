## Notes

- CREFPREFIX-SUBEQ: in amsmath `{subequations}` a direct `\cref@constructprefix{equation}` gives the subsection chain
  `[1,1]` where pdflatex gives `[1]`; base the same. Cause: our amsmath locks `\subequations` (amsmath_sty.rs, as Perl
  amsmath.sty.ltxml:765-766), so cleveref's own (cleveref.sty:2921-2930), which puts `equation` in `\cl@parentequation`,
  never runs; the kernel steps inside give `[]` where pdflatex gives `[2]` (repro `cleveref_prefix_subequations`).
- IFXPROTECTED: `\ifx` ignores `\long` and `\protected` (`\def\a{x}\protected\def\c{x}` compare equal; pdflatex
  unequal); Perl `Expandable::equals` the same.

## Closes

- CREFPREFIX: `\cref@constructprefix` native where cleveref's macros are 0.21.4's own (OD #1243; guard
  `perfect_kernel_batchcrefprefix`).
