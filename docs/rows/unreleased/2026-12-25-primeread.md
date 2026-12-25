## Rows

v0.8.1:

  - THMMACROPATH — [engine] a `{thm}` runs the theorem's own `\thm`/`\endthm` only where the paper changed them; TeX
    always does (latex.ltx `\begin`), so what a document adds to them is lost (17 papers; closes ENDTWICE,
    THMHOOKORDER). First the bare `\thm` must bind its mode in the group `\begin` opened
    (`environment_frame_under_hook_groups`): with a begin hook's group open, the text after its `\endgroup` leaves the
    theorem (rows `macro-state/environment_begin_hook_{groups_close_before_the_end,holds_an_environment}`); 2

LONG_TAIL:

  - TEXTEGROUP — [engine] `\text` (or `\textrm` with amsmath) given an `\egroup` for its argument in a display takes
    in the rest of the document: `\[ g^\bgroup\prime\text\egroup{T} + h \]`, so `g'^\text{T}` too; pdflatex has 3
    errors and a whole page. No use in 20,000 papers; 1

## Closes

  - ETHIOPPRIME (OXIDIZED_DESIGN_DIVERGENCES #1585; rows `math-parse/*prime*`, `*quote*`)

## Notes

  - ETHIOPPRIME: the literal `\_` it named in a formula is TeX's too (latex.ltx:15699).
  - ENDTWICE is cured with THMMACROPATH.
