## Rows

- v0.8.1:
  - NOTEX-L3BACKEND-ERA — the backend-load gate (`latex_constructs/sect02.rs`) knows only the file names expl3 has used
    since 2020-09 (`l3backend-pdftex.def`, `l3backend-dvips.def`); on an older tree (TL 2019, Ubuntu 20.04's) PDF mode
    loaded `l3backend-pdfmode.def`, so the gate would skip a load the tree can serve and expl3 colour/PDF code would
    err. Fix: gate on a tree being present at all (`find_file("expl3-code.tex")`, as `expl3_layer()` checks), or also
    accept `l3backend-pdfmode.def`. Suspected, no pre-2020-09 tree on this host; CI's oldest (TL 2021) and the
    embedded dump window postdate it; 1
  - NOTEX-L3COLORLEAK — with no TeX tree, raw expl3 colour reaches the missing backend through `\use:c`, which is
    silent, so its argument is typeset: `Before \ExplSyntaxOn \color_select:n {red} \ExplSyntaxOff after.` gives
    "Before 1.0 0.0 0.0after." (pdflatex "Before after."), now with 0 Warnings (NOTEX-L3BACKEND removed the only one).
    Fix: a counted Warning the first time a backend command is used without a backend; 1

## Notes

- NOTEX-EXPL3STY: with no tree, `--preload=expl3.sty` still warns `missing_file:expl3` (on purpose, `expl3_sty.rs`; real LaTeX inputs the file too); belongs with SYNC_STATUS's existing `missing_file:expl3` note.
- NOTEX-CHANGESFOLD: `CHANGES_v0.8.1.md`'s sentence naming the old RED guard and the ungated no-TeX Warning is stale; the next changelog fold drops it.

## Closes

- NOTEX-L3BACKEND
