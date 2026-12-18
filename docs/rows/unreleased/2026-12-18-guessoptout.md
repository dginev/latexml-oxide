## Rows

Residuals found by GUESSOPTOUT's probes.

LONG_TAIL:

  - GUESSOPTPASS — [binding] under `--preload=ar5iv.sty`, `\PassOptionsToPackage{noguesstabularheaders}{latexml}`
    then `\usepackage{latexml}` (in the document or a class) keeps the guess: options passed after the preload's load
    are LaTeX's ignored ones, where the document's world (no preload) loads latexml.sty with them (pdflatex 0 errors,
    ours plain no thead). `\usepackage[noguesstabularheaders]{latexml}` works (OD 1334). Synthetic; 1
  - LATEXMLREPEATOPTS — [binding] latexml.sty's other per-use options on a repeat load after a preload
    (`mathparserspeculate`, `mathlexemes`, `authorsoneline`, …) are dropped with the option-clash Info, as in Perl;
    only the two tabular-header options got `\lx@repeat@latexml@<opt>` handlers (OD 1334). Synthetic; 1
  - REPEATCLASHSEVERITY — [kernel] a document's own classic package loaded twice with new options,
    `\usepackage{p}\usepackage[alpha]{p}`, is pdflatex's "Option clash" error; ours an Info, Perl silent
    (MAIN1394: "Applying option 'alpha'"), except for the packages that opt in to the Error (`<file>_repeat_clash`:
    natbib, geometry). Synthetic; 1
  - LATEXMLPRELOADOVERRIDE — [decision] `--preload=[noguesstabularheaders]latexml.sty` with the document's
    `\usepackage[guesstabularheaders]{latexml}` guesses (the document's option wins over the operator's; Perl and
    MAIN1394 keep the preload's). OD 1334; DG may revisit. Synthetic; 1
  - LATEXMLGLOBALOPT — [binding] under a latexml.sty preload (ar5iv.sty, `--preload=latexml.sty`),
    `\documentclass[noguesstabularheaders]{article}` with `\usepackage{latexml}` keeps the guess: the document's first
    seen load runs as a repeat and applies only its local options, reading neither `\@classoptionslist` nor
    `\opt@latexml.sty` (pdflatex applies the option, 0 errors; ours without a preload does too). Same mechanism as
    GUESSOPTPASS; fix both together. Synthetic; 1

## Closes

- Issue 1393 (no row): `\usepackage[noguesstabularheaders]{latexml}` under `--preload=ar5iv.sty` (OD 1334; guards
  `perfect_kernel_batchguessoptout`)
