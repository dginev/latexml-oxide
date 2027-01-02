## Rows

v0.8.2:

  - BOXEDEVERYMATH — [math] `\boxed{x+y}` in text under a non-empty `\everymath` loses its box and its formula, without an Error or a
    Warning (`\everymath{\displaystyle}`; 0.8.0 and Perl too): `\boxed@text` (amsmath_sty.rs) reads the list as its argument; 1

LONG_TAIL:

  - EVERYDISPLAYHIDDEN — [digestion] `\everydisplay` still runs where the `$` of a paper's own `\equation` cannot be read off its
    code: in another macro, in an argument, one of two in a conditional, `\(` or `\begin{math}`, an own `{equation*}`
    reached by amsmath's `\[`. TeX runs none. No paper known. RED `macro-state/everydisplay_behind_a_helper_or_in_a_branch`; 1
  - EVERYDISPLAYCOPY — [digestion] the code a style file gave `\equation` is kept under that name only: a `\let` copy of it runs
    `\everydisplay` (TeX none), and after `\let\equation\oldeq` puts LaTeX's back the list is left out (TeX once; new with
    EVERYDISPLAY). Cure: `state::carry_document_refusal_records` for `\equation` and `\displaymath`, not `\maketitle` alone. No
    paper known. RED `macro-state/everydisplay_of_a_style_file_equation_copied`; 1
  - EVERYDISPLAYFLEQN — [digestion] `[fleqn]` without amsmath: fleqn.clo's `{equation}`, `{displaymath}` and `\[` open one `$`, so
    TeX runs no `\everydisplay`; ours does. `\documentclass[fleqn]{article}` with a list that reads to `$$`: 1 Error, pdflatex
    none. No paper known; 1
  - EVERYDISPLAYOVERLOAD — [binding] `\usepackage[overload]{empheq}` before a style file with its own `\equation` and `\[` of one `$`:
    empheq overloads at `\begin{document}` (empheq.sty:962-1010), so TeX runs the list; our binding does it at the load, so the
    style's code stands and the list is left out (new with EVERYDISPLAY). The same with `\usepackage{autonum}` after amsmath and
    such a style file (TeX 5 runs). No paper known; 1
  - EVERYMATHOWN — [digestion] TeX runs `\everymath` in an `{equation}` that opens one `$`, ours does not (before EVERYDISPLAY it ran
    `\everydisplay`). The cure needs TeX's order, `\everymath` before the code's `\displaystyle`. No paper known; 1
  - GETKEOUTPUT — [not worth doing] 8 `\@getke` Errors in the nine papers with `camera.sty`: its `\enddocument` runs a copy of
    LaTeX's output routine, and `\@shrinkmost` (:896) twice in one group. No word is lost (cond-mat0002147, cond-mat0309095); 3

## Notes

- Whether `\everydisplay` is inserted is read off the code TeX would run at the `\begin` (`stomach/begin_code.rs`): a `$$` anywhere
  in it, or nothing that tells, runs the list. "Run it wherever TeX executes `$$`" is a dead end: prbplug.sty:414.

## Closes

- EVERYDISPLAYREADER — the list is left out of an own `{equation}` with one `$`: seven of the nine papers with prbplug.sty go from
  a Fatal, one from 48 Errors, to the 8 of GETKEOUTPUT. Guards: the rows of `macro-state/everydisplay_*`.
- TAILLOSSM6M9, item M8 (the shipped `prbplug.sty`) — the same.
