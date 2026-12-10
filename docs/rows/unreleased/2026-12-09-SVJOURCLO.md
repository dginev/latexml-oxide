## Rows

v0.8.2:

  - SVJOURCLOMORE — svjour journal options no binding answers keep the class's Error and `\stop` (binding class):
    `invmat` (math0503642, math0611089), `manmat` (0807.0619); unseen in the error population: `epjST`, `epj-spec`,
    `epjCONF`, `webconf`, `epj-ND`, `jog`, `arma`; 3
  - SVJOURCLOTWO — two journal options (`[epj,global]`) read both option files: pdflatex errs 8 times on their
    `\newcommand` sizes, the bindings declare no sizes and convert clean (binding class); 1
  - SVJOURCLO3 — a paper's svjour3.cls copy with `[global]`, `[epj]` or `[cmp]` and no `svglobal.clo`/`svepj.clo`/
    `svcmp.clo` finds the binding, so it skips its own `svglov3.clo` fallback (svjour3.cls:118-131), which TeX reads
    (1406.4364; minimal: a svjour3.cls copy with `[global]` or `[epj]` and svglov3.clo beside it, Warning 1 → 0)
    (binding class); 2

## Notes

- svjour1.cls and svjour2.cls copies are svjour.cls renamed (`\ProvidesClass{svjour}` of 1999/03/23 or 2003/04/15,
  the same `\DeclareOption*`): physics0101008, hep-ph0310058, 0712.4224, 1301.5646, 1710.10527 each Error 1 → 0,
  words equal.
- SVJOURCLOCMD: svcmp.clo's `\invthanks`, `\switchtointtoc` and svepj.clo's `\epjabstract` stay unbound (census: 1, 1
  and 0 document uses outside shipped option files).
- SVJOURCLOSCOPE-NEST (binding): the class-option flag stays set inside a package a class loads from its
  `\DeclareOption*` code, so the bindings answer there too; TeX rejects that input ("\RequirePackage or \LoadClass
  in Options Section"), so no legal document reaches it (review probe r2/p/nest).

## Closes

- SVJOURCLO: a paper's svjour.cls copy reading `svepj.clo`, `svcmp.clo` or `svglobal.clo` that neither it nor TeX Live
  ships finds a binding; a shipped file is read as before (OD #1270). Guards `perfect_kernel_batchsvjourclo::*`.
