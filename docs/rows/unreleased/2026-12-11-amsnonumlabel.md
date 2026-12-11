## Rows

Residuals found by AMSNONUMLABEL's probes; each is the same on main (MAIN1210T) unless the row says otherwise.

v0.8.2:

  - MULTILABELDISPLAY — [binding] amsmath's "Multiple \label's" is not raised in `{equation}`, `{gather}` or
    `{multline}` (two `\label`s before the display's tag: amsmath keeps the second, the first is `??`); ours keeps both,
    0 Errors. Repro: `\begin{equation} a \label{x}\label{y} \end{equation}\begin{gather} a \label{u}\label{v} \\ b
    \end{gather}\begin{multline} a \label{p} \\ b \label{q} \end{multline}` (pdflatex 3 `!`, x u p `??`); 1

LONG_TAIL:

  - EMPTYTAGROW — [binding] a row tagged `\tag*{}` (or `\tag{}`) takes its waiting label (AMSNONUMLABEL round 1), but
    `\ref` prints a number (the section's, "1") or "() ‣ 2" where pdflatex prints nothing: the empty `refnum` tag is
    dropped (`\lx@tag@intags`, `\lx@tags` remove empty elements, tags_refnums.rs), so the post falls back. Repros
    `cross-references/amsmath_align_empty_tag_*` (pdflatex "See [] and []."); 1
  - MULTLINESTARLABEL — [binding] a `{multline*}`'s own `\label` is never made there (`\rendmultline@` skips
    `\make@display@tag` without `\iftag@`, amsmath.sty:2631-2648): it waits in `\df@label` for the next display's tag
    (`\begin{multline*} y \\ = 2 \label{b} \end{multline*}\begin{align} z &= 3 \end{align}`: pdflatex b = 1); ours
    labels the `{multline*}` (the section's number); 1
  - GATHERNNFIRST — [binding] a label carried into a `{gather}` whose first row is `\nonumber` (or a `{gather*}`) is made
    there with `\@currentlabel` the section's (pdflatex "2"); ours prints the next number ("5" for pdflatex's "2" after
    `\setcounter{equation}{4}`, as GATHERNNLABEL); 1
  - AUTOREFDELIMNAME — [binding] a document's `\def\equationautorefname~#1\@empty\@empty\null{(#1\@empty\@empty\null)}`
    (hyperref's `\autoref` passes `<name>~<number>\@empty\@empty\null`) prints "()4.2.5" for every equation `\autoref`
    (48 in 2208.01343), pdflatex "(4.2.5)"; 1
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
    tag err "Multiple \label's"; OXIDIZED_DESIGN_DIVERGENCES #813, KNOWN_PERL_ERRORS #1441; guards
    `perfect_kernel_batchamsnonumlabel`)
  - AMSLABELCARRY (a label no row of its display took goes to the next display's tag: align family, `{gather}`,
    `{multline}`; `{equation}`, `{equation*}`, `\[` empty it; ntheorem `[amsmath,thmmarks]` tags the last row; guards
    `perfect_kernel_batchamsnonumlabel::{align_star_label_*, carried_label_*, ntheorem_thmmarks_*}`)
