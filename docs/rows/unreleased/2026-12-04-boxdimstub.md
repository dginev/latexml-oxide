## Rows

- v0.8.1:
  - ALIGNAXISFONT — a middle-aligned tabular's axis comes from the font current at its first measurement
    (`normalize.rs:1043-1061`, as Perl `Alignment.pm:632-636`), not the tabular's own font as in TeX:
    `\resizebox{6cm}{!} {{\footnotesize\T}}` gives ht/dp 86.7/60.8pt against TeX's 84.1/63.4 (so a stated height scales
    wrong); also `\begin{small}\T\end{small}` inside `\resizebox`, a size switch after the tabular,
    `\sbox\B{\footnotesize\T}` (16.75/11.75 against 16.25/12.25), `\makebox[\width]`, `\raisebox{-.5\height}`,
    adjustbox; Perl shares it. Fix: record `axis_font_size` in `Alignment::new` (OD + KPE); 2

## Notes

- BOXRESIZESTARREVERT: `\resizebox*`'s reversion drops its star, so the reverted box scales the height alone (Perl the
  same).
- BOXADJUSTWIDTH: adjustbox ignores `width=2\width` (its binding's own gap).
- BOXFALLBACKREDEF: a Fallback or Borrowed name stays refused after a group-local redefinition
  (`{\def\abst{}}\newcommand{\abst}{A}` under OmniBus); this batch fixes the `Stub` case only.
- BOXRENEWUNDEF: `\renewcommand` of an undefined name never errs, and `\newcommand` of a defined one gives an Info
  where LaTeX errs; Perl the same.
- GSCALEDDROUND: `\Gscale@box@dd`/`@dddd` compute the scale from sizes rounded to 0.1pt (graphics_sty.rs:305-311,
  :325-333): `{2cm}{1cm}` gives 1.99649 for 2.
