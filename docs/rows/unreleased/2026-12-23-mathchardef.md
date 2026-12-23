## Rows

v0.8.2:

  - MATHCHARDEFFAM — [math] a class-7 `\mathchardef` takes the family of its definition, not of its use: closed by this batch; 3
  - CMMIBOT1 — [math] a font named directly in a family, `\textfont\bgfam=\tenbg {\fam\bgfam\mathchar"711B}` with cmmib10, is read as OT1: œ
    for a bold σ (hep-ph9311379), ﬀ for a bold α (1106.3657); `cmmib` names no encoding in `font.rs`:200; with MATHGLYPH; 1

LONG_TAIL:

  - MATHCALCLASS7 — [math] `\mathcal{\G}` with `\mathchardef\G="7100` prints Γ; TeX reads slot 00 of cmsy, a minus. No paper found; an
    OMS rule must not turn `\mathcal{a}` into ⊣; 1
  - MATHBOLDGREEK — [math] `\mathbold{\T}` with `\mathchardef\T="7112` prints θ without the bold: `Font::specialize` drops an alphabet's
    series for lowercase Greek; no paper found; 1

## Closes

  - MATHCHARDEFFAM
  - CHARDEFMATHCHARDEF
