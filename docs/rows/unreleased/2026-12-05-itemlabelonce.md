## Rows

v0.8.2:

  - ITEMLABELPERF — a speculative label copy (OD #1250) costs ~215k instructions (+6.69 % on 2000
    `\item[\textbf{…}]`; real papers +0.05-0.09 %); profile first (`kit/perf_profile.sh`, symbolized build). Candidates:
    `save_diagnostic_gates`' clone of the report maps (`common/error.rs` ~543), one speculative run per `\lx@tags` (not
    for description); the journal levers (state.rs ~6981-6988, ~1176-1181) are bounded small; 3
  - MATHTEXTANCHORID — `$a\text{\hypertarget{hx}{X}}$` gives the anchor the math id `p1.m1.1`, so
    `\hyperlink{hx}` points to nothing (pdflatex 0 `!`); base the same, not only in labels; 1

## Notes

- ITEMLABELSUBSCRIPT: `\item[a_b]` holds no command, keeps `\lx@make@tags` (`label_can_act`) and errs twice
  (pdflatex 4 `!`).
- ITEMLABELSTRINGFORM: a `\string` formatter's typerefnum keeps `<ERROR>` (now a counted Warning); a fix changes its
  fonts. Repro `index-bib/item_tag_makelabel_typerefnum` (RED).
- ITEMLABELFALLBACKSTEP: with no assignment journal (a kept title run) the copy still steps the counter: foo=2,
  pdflatex 1.
- ITEMLABELCOPYSTATE: `\item[\stepcounter{foo}\thefoo]` prints label 1 but typerefnum `item 2` (pdflatex 1): the copy
  reads the label's own step; base the same.

## Closes

- ITEMLABELSIDEFX, ITEMLABELANCHOR and OPEN_ROWS "A raw `\item[…]` label is re-digested for the `typerefnum` tag": the
  re-read copy of a label is speculative (OD #1250): counter steps, `\thanks`, `\marginpar`, `\hypertarget` and errors
  act once, a note or anchor nested in a table, `\parbox` or minipage in the label too
  (`index-bib/item_tag_makelabel_typerefnum` 5 → 0 errors, `item_tag_math_cascade_downstream` 2 → 0). Guard rows
  `cross-references/{counter_in_an_item_label_steps_once, anchor_in_an_item_label_is_made_once,
  margin_note_in_an_item_label_is_made_once, anchor_in_an_item_label_of_a_kept_title_run_is_made_once}`,
  `index-bib/item_tag_math_cascade_downstream`.
- ITEMLABELSTRING (counted, not fixed): a copy erring where its label did not raises one counted Warning per label
  (OD #1250; `index-bib/item_tag_makelabel_typerefnum` rows: 0 errors, 5 warnings); the open part is
  ITEMLABELSTRINGFORM.
