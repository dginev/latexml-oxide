## Closes

  - The census classes TEXTARGINMATH (but tipa's accent in a formula and `\clipbox`), HBOXALPH, KWSPACE, SUBSTACKBODY and
    SUBARRAYARG of the fatal triage of 2026-12-22, which had no row here. Guards: the repros of `index-bib/`, `fonts-nfss/`,
    `package-bindings/`, `boxes-groups/`, `amstex/`, `expansion-primitives/`, `class-bindings/` and `kernel-alignment/`
    with status `GREEN (FATTEXTMATH)`.

## Rows

v0.8.1:

  - TIPAACCMATH — [errors] FATAL: a T3 accent on a formula inside a formula, `$\textroundcap{$x$}$` with tipa in an OT1
    document, loses the accent and closes the formula (1108.1912): `sect08.rs` `\UseTextAccent` returns the bare argument
    in math. Fix: with a formula in the argument (`holds_formula`), build the accent as in text, in an
    `\hbox`; the witness then converts with 0 errors; 1
  - CLIPBOXPST — [errors] FATAL: `pstricks_support_sty.rs` defines `\clipbox`, which TeX Live's pstricks does not, so
    trimclip's `\newcommand\clipbox` is refused and `S^{1 \clipbox{0 0 0 0}{$x$}}` closes the formula (2512.19790). Fix:
    drop that definition; the witness then converts with 0 errors; 1
  - ADJBOXENVMATH — [errors] FATAL: `{adjustbox}` in a formula: `adjustbox_sty.rs` puts a `\par` before every environment
    form (2306.01527). Fix: none in math mode; the witness then converts with 0 errors; 1

v0.8.2:

  - ARRAYBOXDISPLAY — [errors] `$$…$$` in a `\parbox` in a math `array` cell is read as two empty formulas: 1 Error, pdflatex
    clean (`$\begin{array}{c}\parbox{1in}{c $$d_1$$ e}\end{array}$`); `\lx@dollar@in@hbox@math` is the pattern; 1
  - NOMENCLALIGN — [errors] `\nomenclature{$F$}{f & g}` in an `align` with a `\\` in a second entry: 12 Errors and the rest of
    the align lost; pdflatex clean while the list is not printed; 1
  - ACCENTENSURE — [text] an accent on a formula that is no literal `$`: `\'{\ensuremath{P}}`, `\'{\(x\)}` and a macro holding
    either print their dollars, "$́P$", without a message (`text_box_args.rs` `holds_shift_in_macro`); pdflatex sets Ṕ. And
    `\'{\LaTeX$x$}`, `\'{\ldots$x$}` put the mark on the x (`accent_head`: a constructor without arguments sets nothing);
    no paper in 1,163; 0

## Notes

- No defect: an author's `$` straight in `\mathllap`, `\mathrlap`, `\mathclap` or `\cramped` (`$a\mathllap{u $y$ v}b$`) is
  invalid in TeX for each of the four; in an `\mbox` there it is clean.
- `\so{u $y$ v}` (soul) and `\accentset{u $y$ v}{b}` (accents) in a formula still err on the `$`; no arXiv witness.
- A binding whose real command sets an argument in an `\hbox` declares it by the parameter type (`HBoxArgContents` for text,
  `HBoxMathContents` for `\hbox{$…$}`) or digests stored list entries with `digest_stored_entry`
  (`latexml_engine/src/text_box_args.rs`).
