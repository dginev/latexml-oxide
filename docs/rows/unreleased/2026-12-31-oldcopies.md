## Rows

v0.8.2:

  - PSYLABELPOS — [graphics] today's pst-plot with `\psaxes[ylabelPos=right]` sets the y labels 10pt too far left (6.5pt from
    the axis, latex 16.5pt; 0.8.0 printed none). Site: the `\or` of `\lx@pst@vlabel`, `pst_plot_tex.rs`. No paper seen; 1
  - EQNLASTEMPTY — [math] `\begin{eqnarray}a&=&b\\\end{eqnarray}`: latex.ltx numbers the empty last row (2); ours steps the
    counter and prints no (2), with or without nccmath, 0.8.0 alike; AMSEMPTYLASTROW is the same for `{align}`. Site:
    `rearrange_eqnarray`; 1

## Notes

- PSAXESRAW: under a paper's own pst-plot.tex of 1997 to v1.04 the axes themselves are PostScript too, so no line is drawn:
  math0107056, math0201306, quant-ph0203105, math0402430, 0804.3199.
- TeX Live's pst-plot97.tex errs in LaTeX with `axesstyle=frame` under today's pstricks; the papers' 1997 copies do not.
