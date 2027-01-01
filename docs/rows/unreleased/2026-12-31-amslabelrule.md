## Rows

v0.8.1:

  - DISPLAYMATHTAG — [math] `\tag` in `{displaymath}` under amsmath prints nothing (lost text, 0 Errors, 0.8.0 the same):
    2003.05642's `(3)`, 1810.07972's three `\qedhere`; 2 of 35,942 papers. It is `\[` (latex.ltx `\def\displaymath{\[}`),
    amsmath's `{equation*}`; ours has no `#tags` and no `before_equation` (sect07.rs `{displaymath}`). Repro
    `cross-references/display_labels_still_wrong.tex` dm1; 1

  - AMSTEX1GATHERSLABEL — [xref] `\slabel` in a `{gather}` row under AMS-LaTeX 1.x names the row above, no Error (1, 2 for 2,
    3; right before AMSLABELRULE): amstex.sty 1.x steps the number before the row (:1391, :1400), and `{gather}` gets no
    `\label` redirect, so `\lx@subequation@label`'s test misses it. Cure: where `amsmath_sty.rs` skips
    `let_display_label()` for `at_once`, a local `Let \lx@subequation@label = \label`. None in 35,942 papers; 1

v0.8.2:

  - SILENTWRONGREF — [xref] amsmath labels that print a wrong number with no Error (equation before is 51, section 2;
    TeX / ours), as in 0.8.0: a `\notag` row of `{gather}` (2 / 52); `{multline*}` or `{multline}` with `\notag`, then
    `{align}` (52 / 2), then `{equation}` (`??` / 2); `x\label{a}\nonumber\\` closing `{align}` (52 / 2); two labels in one
    `{equation}` (an Error and `??` / 52, 52); fleqn, an untagged `\[` (`??` / 2); `{align*}` in a revtex footnote, then
    `{align}` (`??` / 52). `HOSTILE_AMSLABELRULE` section 2; 3
  - NCCEQNARRAY — [binding] nccmath's `{eqnarray}` is amsmath's row code (nccmath.sty:389-418): it takes the waiting label.
    `{align}` with a label on its last `\notag` row, then `{eqnarray}`, then a labelled `{align}`: 1 Error, pdflatex 0.
    Witnesses 2310.06972, 2211.09069, 2312.10116. `\slabel` in its rows prints the
    next row's number (3 for 2); 1
  - REVFNLABEL — [xref] REVTeX sets a `\footnote` in the bibliography, so an `{align*}`'s label in it does not wait for the
    next display of the text: 1 Error, pdflatex 0. Witnesses 1610.02972, 2105.06720, 1711.03289, 2307.06278; 1
  - ASLCLSALIGN — [binding] asl.cls holds its own copy of amsmath, which runs raw: `{align}` labels print 55, 2 for 52,
    53, 0 Errors, 0.8.0 the same (11 papers ship it); 1
  - SLABELMARKUP — [xref] `\renewcommand{\thesubequation}{\theequation\textit{\alph{subequation}}}`: `\slabel` in an
    `{align}` finds no equation of that text and names the row below (2 / 3), as before; so with a tie, `--` or `$'$` in the
    number (elsarticle's `\appendix` with `\theequation` = `\thesection.\arabic{equation}`). No paper seen; 1
  - BREQNROWNUMBER — [xref] a row of `{align}` or `{gather}` that holds a `{dmath*}` in a box loses its number and its
    label (`??` for 1; 2111.04697: 19 formulas, 19 Errors, 0.8.0 the section's letter). The box's `{equation*}` replaces the
    row's tags (`breqn_sty.rs` `define_dmath`, sect07.rs `{equation*}`). With it, breqn's display must not empty the
    waiting label (amsmath_sty.rs `label_kept` leaves the whole package out today); 1
  - AMSTEX1NOTAGLAST — [xref] AMS-LaTeX 1.x steps the number before the row: a label on the last `\notag` row prints the next
    number (53 / 52), one before `\tag` the number (52 / the tag), one in `{multline*}` nothing (empty / 2); 0.8.0 the
    same; 1
  - SUBEQNARRAYLABEL — [binding] `\label` in `{subeqnarray}` names the whole group (subeqnarray.sty's manual: `\label` beside
    `\slabel`); ours names its row, 52a for 52; 0.8.0 the same. `\slabel` on a last `\nonumber` row: 52a for 52b,
    after the display the group for the next letter. Repro `cross-references/display_labels_still_wrong.tex`; 1
  - DFLABELDIGEST — [xref] the count of displays that empty the waiting label moves when a display is built, not when it is
    read: `\savebox{\bb}{\parbox{3cm}{\[ q \]}}` before an `{align}` and `\usebox{\bb}` in its row after a waiting label
    give `??`, `??` for 1, 2 (right before AMSLABELRULE). None in 12,439 papers scanned. Cure: count in
    `ams_mathdisplay_begin`, the count on the `\label` whatsit and the row's end; 1
  - MATHDISPLAYOUTER — [xref] `outer_mathdisplay` takes a `$$` display or a `{multline}` for `{equation}`: an `{align*}`, a `\[` and
    an `{align}` in a `\parbox` of one print 1, 3 for `??`. Cure: mark the displays that run `\mathdisplay@push`; 1
  - NTHMROWNUMBER — [xref] ntheorem `[thmmarks]`: a `{gather}` row that holds a minipage with `\[` loses its number (its label
    prints the section's 2 for 5), as before; BREQNROWNUMBER's family; 1
  - SUBNUMCASESAFTER — [xref] `\slabel` after `{subnumcases}` prints the section's 2 for the group's 6, as before. No paper
    seen; 1
  - MATHENVAMS — [binding] mathenv's `\nonumber` (mathenv.sty:189) leaves amsmath's rows numbered: `{align}` under it
    prints 52, 53 where ours has `??`, 52 and an Error; 1

## Notes

- After AMSLABELRULE, ENVMATHSTUB keeps `{System}`, `{Equation}` and `{MultiLine}` (amsmath's `\equation`, so they empty the
  waiting label at both ends: `{System*}` `??` / 52), EMPHEQLEFTLABEL all of its row, CENTERINGSPLIT too (2104.08258,
  2412.15658 unchanged).
- AMSLABELCURRENT has the cases that need a real `\df@label`: a document emptying it between two displays (1 Error, TeX 0), a
  patched `\math@cr@@@align` (2512.14374, 2609.40113), and `\label@in@display` redefined (2312.16377, 2503.18999).
- `\slabel` in `{multline}` prints 51 in TeX, 52 in ours; in a `\tag` row of `{align}` the next label is stepped (51 / 52).
  No paper seen.

## Closes

- AMSLABELRULE — amstex 1.x labels at once, the emptying by `\[` and `{equation}`, nameref's and subeqnarray's `\slabel`;
  the rest is AMSLABELCURRENT.
