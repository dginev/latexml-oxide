## Rows

Residuals found by AMSNONUMLABEL's probes; each is the same on main (MAIN1210T) unless the row says otherwise.

v0.8.1:

  - AMSLABELCARRY — [binding] amsmath keeps a label no tagged row of an align-family display took in `\df@label` until
    the next `\mathdisplay` (`{equation}`, `{equation*}`, `\[`; amsmath.sty:2799-2800, :2813-2819) clears it, so the
    next align-family, `{gather}` or `{multline}` display's first tagged row takes it, and a label of that display errs
    "Multiple \label's" (`\begin{align*} x&=1 \label{a} \end{align*}\begin{gather} c=d \end{gather}`: pdflatex 1;
    `\begin{align*}…\label{c}\end{align*}\begin{align} c&=d \label{d}\end{align}`: 1 `!`, c lost, d 1). Ours loses
    the label at the display's end (`??`, main the section's number) and errs only within one display. Census (30k
    sample): 252 papers leave a label in an `{align*}`/`{flalign*}`/`{alignat*}`; the next display is `{align*}` in 87,
    `{equation}` 68, `\[` 45, `{align}` 34, `{equation*}` 29, `$$` 27, none 11. Fix shape: the group's close stashes
    the waiting key, the next amsmath display's first tagged row (gather: first row) takes it, `\mathdisplay` clears
    it; 2

LONG_TAIL:

  - AMSTAGNONUMBER — [binding] `\tag{U}\nonumber` (in that order) in an `{align}` row drops the tag: amsmath's
    `\nonumber` is only `\global\@eqnswfalse` and `\tag@in@align` already set `\iftag@` (amsmath.sty:1253-1263), so
    pdflatex prints "(U)" and a label there names U; ours prints the next row's number. Repro:
    `\documentclass{article}\usepackage{amsmath}\begin{document}\begin{align} x &= 1 \label{b}\tag*{U}\nonumber \\ y &= 2
    \end{align} \ref{b}\end{document}` (pdflatex "U"; ours 1). The `{equation}` form is done (sect07.rs
    `\lx@equation@nonumber`, `AMS_EQUATION`); 1
  - GATHERNNLABEL — [binding] a `\label` on a `\nonumber` row of `{gather}` names the step current where the display
    started (the cell group restored `\@currentlabel`: the section's), ours prints the next row's number:
    `\section{One}\begin{gather} x = 1 \\ y = 2 \label{a5}\nonumber \\ z = 3 \end{gather} See \ref{a5}.`:
    pdflatex "See 1.", ours "See 2."; 1
  - CREFLABELALIGN — [binding] cleveref's `\label[equation]{b1}` in an `{align}` row warns "Unexpected text after the
    value in an argument of \lx@eqnarray@label ('equation')" and the label names the row; pdflatex prints `??` for
    `\ref{b1}` and `\cref{b1}`. Repro: `\usepackage{amsmath,hyperref,cleveref}` +
    `\begin{align} x &= 1 \label[equation]{b1}\nonumber \\ y &= 2 \end{align} \ref{b1}`; 1

## Closes

  - AMSNONUMLABEL (a `\label` on an align-family `\nonumber`/`\notag` row names the next tagged row; two labels before a
    tag err "Multiple \label's"; a label no later row takes is lost, `??`; OXIDIZED_DESIGN_DIVERGENCES #813; guards
    `perfect_kernel_batchamsnonumlabel`)
