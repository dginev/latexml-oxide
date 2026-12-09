## Rows

v0.8.1:

  - STYLEALIGNAMP — the required `InScriptStyle` arguments (`\overset`/`\underset`, the amsmath and mathtools
    x-arrows' `{…}`, `\adjustlimits`) and the plain `{}` second argument of `\overset` are digested at the cell's
    alignment count, though TeX braces them (amsmath `\ext@arrow`, `\overset` → `\limits^{#1}`):
    `\begin{align} a \overset{\ifx&&x\fi}{=} b &= 0 \end{align}` 9 Errors (pdflatex 0, Perl 8), the same with
    `\xrightarrow{\ifx&&x\fi}`. Fix: OD #1266's `begin_style_argument` on those types; needs its own A/B (scripts).
    `OptionalInScriptStyle` stays as it is: a `]`-delimited argument is read at the cell's brace level, so TeX errs
    too (`\sqrt[\ifx&&3\fi]{x}`, `\xrightarrow[\ifx&&u\fi]{v}` in `align`: pdflatex 14); 1
  - BRACECRSILENT — a `\\` read inside a braced group of an amsmath cell is dropped silently where TeX errs ("Missing }
    inserted", tex.web §1128 `align_error`): `\begin{align} \frac{a \\ b}{c} &= d \\ e &= f \end{align}` 0 Errors,
    0 Warnings since OD #1266 (was 14; pdflatex 101, Perl 9), the fraction and both rows kept; `{a \\ b}` in `align`
    0 Errors before and after (pdflatex 4); `{array}` cell 0 (pdflatex 20). A `\cr` there errs (`\frac{a \cr b}{c}` in
    an array: 3 Errors; pdflatex 101). Fix: raise TeX's Error at a `\\` met at a nonzero align count; 1
  - ABSORBFONT — math `tex=` reversions and spacing paddings take the font in force when the math is built, after the
    end of input, not when it was digested: a size change before `\end{document}` turns every earlier math `\quad` /
    `\qquad` into `\hskip 10.00002pt` / `\hskip 20.00003pt` (gluing the next letter: `ptb`) and rescales `\,`
    padding. `\documentclass{article}\usepackage{amsmath}\begin{document} Text $a\qquad b\quad c$ and
    \[ x \qquad y \] \footnotesize end \end{document}` → `tex="a\hskip 20.00003ptb\hskip 10.00002ptc"`; Perl the
    same. Witness: 2008.11631 (`\footnotesize` before `\printbibliography`; 74 `\qquad` → 0, `rpadding` 1.7pt →
    1.3pt once OD #1266 removed the error groups that used to undo the size); 2

v0.8.2:

  - FMSELFREADER — a self-calling author reader under `\author` (agn_authors.sty:43/:69-90
    `\@authors@readnextauthorchar`) loses the first author (1912.08447, 2008.11631, 2406.19914): emit.rs:3604 cuts
    declarations where a recursive macro reads past (`content.rs:99 reads_past` judges by static arity). Fix:
    rehearsal-recorded top-level read positions; HARD; 3

## Notes

- A brace-less `&` read as a `\frac` argument (`\begin{align} a\frac1&=2 \end{align}`): 0 Errors before and after,
  pdflatex 12 ("Argument of \frac has an extra }"), Perl 9.
- accents.sty sets an accent in an inner `\ialign` (accents.sty:131-135), so TeX errs on an `&` there in any math:
  `\[ \underaccent{\ifx&&\bar\fi}{z} = w \]` pdflatex 76, ours 0 (base and head).

## Closes

- FRACALIGNAMP: an `&` a `\frac`/`\dfrac`/`\tfrac`/`\cfrac`/`\genfrac` argument or an amscd arrow label reads
  (`\ifx&#1&`) is a character in an alignment cell (OD #1266, KNOWN_PERL_ERRORS #1419; 2008.11631). Guard: the rows
  of `alignment-bindings/fraction_argument_ampersand_ends_no_cell.tex`.
